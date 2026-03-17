use crate::config::AgentCommand;
use crate::tui::event::Event;
use crossbeam_channel::Sender;
use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Result of attempting to spawn an agent
pub enum SpawnResult {
    /// Agent spawned successfully
    Ok(AgentPty),
    /// CLI binary not found in PATH
    NotFound {
        command: AgentCommand,
    },
    /// Other spawn error
    Error(String),
}

/// Holds the PTY subprocess and terminal parser for an embedded agent CLI
pub struct AgentPty {
    master: Box<dyn portable_pty::MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    pub parser: Arc<Mutex<vt100::Parser>>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    pub command: AgentCommand,
}

impl AgentPty {
    /// Check if the CLI binary is available in PATH
    pub fn is_available(command: AgentCommand) -> bool {
        std::process::Command::new("which")
            .arg(command.binary_name())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    /// Spawn the agent CLI in a PTY
    pub fn spawn(
        command: AgentCommand,
        cwd: &Path,
        rows: u16,
        cols: u16,
    ) -> SpawnResult {
        if !Self::is_available(command) {
            return SpawnResult::NotFound { command };
        }

        let pty_system = NativePtySystem::default();
        let pair = match pty_system.openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        }) {
            Ok(pair) => pair,
            Err(e) => return SpawnResult::Error(format!("Failed to open PTY: {e}")),
        };

        let mut cmd = CommandBuilder::new(command.binary_name());
        cmd.cwd(cwd);

        let child = match pair.slave.spawn_command(cmd) {
            Ok(child) => child,
            Err(e) => return SpawnResult::Error(format!("Failed to spawn {}: {e}", command.binary_name())),
        };

        let writer = match pair.master.take_writer() {
            Ok(w) => w,
            Err(e) => return SpawnResult::Error(format!("Failed to get PTY writer: {e}")),
        };

        let parser = Arc::new(Mutex::new(vt100::Parser::new(rows, cols, 0)));

        SpawnResult::Ok(AgentPty {
            master: pair.master,
            writer,
            parser,
            child,
            command,
        })
    }

    /// Start a background thread that reads PTY output and sends events
    pub fn start_reader(&self, event_tx: Sender<Event>) {
        let mut reader = match self.master.try_clone_reader() {
            Ok(r) => r,
            Err(_) => return,
        };
        let parser = Arc::clone(&self.parser);

        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        let _ = event_tx.send(Event::AgentExited);
                        break;
                    }
                    Ok(n) => {
                        if let Ok(mut p) = parser.lock() {
                            p.process(&buf[..n]);
                        }
                        // Signal the UI to re-render
                        let _ = event_tx.send(Event::AgentOutput);
                    }
                    Err(_) => {
                        let _ = event_tx.send(Event::AgentExited);
                        break;
                    }
                }
            }
        });
    }

    /// Write input bytes to the PTY (forward keystrokes)
    pub fn write_input(&mut self, bytes: &[u8]) {
        let _ = self.writer.write_all(bytes);
        let _ = self.writer.flush();
    }

    /// Resize the PTY
    pub fn resize(&self, rows: u16, cols: u16) {
        let _ = self.master.resize(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        });
        if let Ok(mut p) = self.parser.lock() {
            p.set_size(rows, cols);
        }
    }

    /// Check if the child process is still running
    pub fn is_running(&mut self) -> bool {
        self.child.try_wait().ok().flatten().is_none()
    }

    /// Kill the child process
    pub fn shutdown(&mut self) {
        let _ = self.child.kill();
    }
}
