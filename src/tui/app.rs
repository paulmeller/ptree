use crate::config::Config;
use crate::core::fs::walker::WalkerMsg;
use crate::core::fs::watcher::FsWatcher;
use crate::tui::event::Event;
use crate::tui::event_loop::{self, Channels};
use crate::tui::state::AppState;
use crossbeam_channel::{Sender, bounded};
use crossterm::event as ct_event;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

pub struct App {
    state: AppState,
    event_rx: crossbeam_channel::Receiver<Event>,
    walker_tx: Sender<WalkerMsg>,
    event_tx: Sender<Event>,
    _watcher: Option<FsWatcher>,
}

impl App {
    pub fn new(root_path: PathBuf, config: Config) -> Self {
        let (event_tx, event_rx) = bounded::<Event>(256);
        let (walker_tx, walker_rx) = bounded::<WalkerMsg>(256);

        // Spawn crossterm event reader thread
        let tx = event_tx.clone();
        thread::spawn(move || {
            loop {
                match ct_event::poll(Duration::from_millis(100)) {
                    Ok(true) => {
                        if let Ok(event) = ct_event::read()
                            && tx.send(Event::Terminal(event)).is_err()
                        {
                            break;
                        }
                    }
                    Ok(false) => {} // timeout, continue
                    Err(_) => break,
                }
            }
        });

        // Spawn walker message forwarder thread
        let tx = event_tx.clone();
        thread::spawn(move || {
            while let Ok(msg) = walker_rx.recv() {
                if tx.send(Event::Walker(msg)).is_err() {
                    break;
                }
            }
        });

        // Create FS watcher
        let watcher = FsWatcher::new(&root_path, event_tx.clone());

        let state = AppState::new(root_path, config);

        App {
            state,
            event_rx,
            walker_tx,
            event_tx,
            _watcher: watcher,
        }
    }

    pub fn run<B: ratatui::backend::Backend>(
        &mut self,
        terminal: &mut ratatui::Terminal<B>,
    ) -> crate::error::Result<()> {
        // Get initial terminal size
        let size = terminal.size()?;
        self.state.set_terminal_size(size.width, size.height);

        let channels = Channels {
            walker_tx: self.walker_tx.clone(),
            event_tx: self.event_tx.clone(),
        };

        event_loop::run(terminal, &mut self.state, self.event_rx.clone(), channels)
    }
}
