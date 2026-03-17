use crate::core::fs::walker::WalkerMsg;
use crate::tui::state::BranchStats;
use crossterm::event::Event as CrosstermEvent;
use std::path::PathBuf;

/// Events that the main loop processes
#[derive(Debug)]
pub enum Event {
    /// Terminal input event (key, mouse, resize)
    Terminal(CrosstermEvent),
    /// Background directory walker result
    Walker(WalkerMsg),
    /// Filesystem change detected by watcher
    FsChange { paths: Vec<PathBuf> },
    /// Branch stats computation completed
    BranchResult { path: PathBuf, stats: BranchStats },
    /// Periodic tick for animations/updates
    Tick,
    /// Agent PTY produced output (already fed into parser)
    AgentOutput,
    /// Agent process exited
    AgentExited,
}
