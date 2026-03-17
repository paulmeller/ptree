use crate::tui::event::Event;
use crossbeam_channel::Sender;
use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// File system watcher that debounces change notifications and sends
/// `Event::FsChange` events.
pub struct FsWatcher {
    _watcher: RecommendedWatcher,
}

impl FsWatcher {
    /// Create a new FS watcher on `root_path`. Debounces events for 200ms
    /// and sends a single `Event::FsChange` with all affected paths.
    pub fn new(root_path: &std::path::Path, event_tx: Sender<Event>) -> Option<Self> {
        let pending: Arc<Mutex<HashSet<PathBuf>>> = Arc::new(Mutex::new(HashSet::new()));

        // Debounce thread: checks pending set every 200ms
        let pending_clone = Arc::clone(&pending);
        let tx = event_tx.clone();
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_millis(200));
                let paths: Vec<PathBuf> = {
                    let mut set = pending_clone.lock().unwrap();
                    if set.is_empty() {
                        continue;
                    }
                    let paths: Vec<PathBuf> = set.drain().collect();
                    paths
                };
                if !paths.is_empty() {
                    let _ = tx.send(Event::FsChange { paths });
                }
            }
        });

        let pending_for_watcher = Arc::clone(&pending);
        let watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
            if let Ok(event) = res {
                let mut set = pending_for_watcher.lock().unwrap();
                for path in event.paths {
                    set.insert(path);
                }
            }
        });

        match watcher {
            Ok(mut w) => {
                if w.watch(root_path, RecursiveMode::Recursive).is_err() {
                    tracing::warn!("Failed to start FS watcher on {}", root_path.display());
                    return None;
                }
                w.configure(Config::default()).ok();
                Some(FsWatcher { _watcher: w })
            }
            Err(e) => {
                tracing::warn!("Failed to create FS watcher: {e}");
                None
            }
        }
    }
}
