use crate::tui::event::Event;
use crate::tui::state::BranchStats;
use crossbeam_channel::Sender;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

/// Spawn a background thread that recursively counts files, dirs, and total size
/// under the given directory path. Sends the result as an Event::BranchResult.
pub fn spawn_branch_stats(path: PathBuf, event_tx: Sender<Event>) {
    thread::spawn(move || {
        let total_files = Arc::new(AtomicU64::new(0));
        let total_dirs = Arc::new(AtomicU64::new(0));
        let total_size = Arc::new(AtomicU64::new(0));

        let root_path = Arc::new(path);

        let walker = ignore::WalkBuilder::new(root_path.as_ref())
            .hidden(false) // count all files including hidden
            .git_ignore(false)
            .build_parallel();

        let files = Arc::clone(&total_files);
        let dirs = Arc::clone(&total_dirs);
        let size = Arc::clone(&total_size);

        walker.run(|| {
            let files = Arc::clone(&files);
            let dirs = Arc::clone(&dirs);
            let size = Arc::clone(&size);
            let root = Arc::clone(&root_path);
            Box::new(move |entry| {
                let Ok(entry) = entry else {
                    return ignore::WalkState::Continue;
                };
                // Skip the root directory itself
                if entry.path() == root.as_ref() {
                    return ignore::WalkState::Continue;
                }
                if let Some(ft) = entry.file_type() {
                    if ft.is_dir() {
                        dirs.fetch_add(1, Ordering::Relaxed);
                    } else {
                        files.fetch_add(1, Ordering::Relaxed);
                        if let Ok(meta) = entry.metadata() {
                            size.fetch_add(meta.len(), Ordering::Relaxed);
                        }
                    }
                }
                ignore::WalkState::Continue
            })
        });

        let stats = BranchStats {
            total_files: total_files.load(Ordering::Relaxed),
            total_dirs: total_dirs.load(Ordering::Relaxed),
            total_size: total_size.load(Ordering::Relaxed),
        };

        let result_path = (*root_path).clone();
        let _ = event_tx.send(Event::BranchResult {
            path: result_path,
            stats,
        });
    });
}
