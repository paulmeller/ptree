use crate::core::fs;
use crate::core::tree::DirEntryInfo;
use crate::core::tree::node::NodeId;
use crossbeam_channel::Sender;
use std::collections::HashSet;
use std::path::PathBuf;
use std::thread;

/// Messages sent from the background walker to the main thread
#[derive(Debug)]
pub enum WalkerMsg {
    /// Directory children have been loaded
    DirLoaded {
        parent_id: NodeId,
        entries: Vec<DirEntryInfo>,
    },
    /// Error while reading a directory
    DirError {
        parent_id: NodeId,
        path: PathBuf,
        error: String,
    },
}

/// Spawn a background thread to read a directory's contents
pub fn spawn_read_dir(
    path: PathBuf,
    parent_id: NodeId,
    show_hidden: bool,
    sender: Sender<WalkerMsg>,
) {
    thread::spawn(move || {
        let mut visited = HashSet::new();
        let entries = fs::read_dir_entries(&path, show_hidden, &mut visited);
        let _ = sender.send(WalkerMsg::DirLoaded { parent_id, entries });
    });
}
