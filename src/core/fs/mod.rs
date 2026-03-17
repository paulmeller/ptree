pub mod branch;
pub mod entry;
pub mod walker;
pub mod watcher;

use crate::core::tree::DirEntryInfo;
use crate::core::tree::node::NodeKind;
use entry::{FileEntry, FilePermissions};
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::path::Path;

/// Read a directory and return sorted entries for the tree model.
/// Handles permission errors, symlinks (with cycle detection), and broken symlinks.
pub fn read_dir_entries(
    path: &Path,
    show_hidden: bool,
    visited_inodes: &mut HashSet<u64>,
) -> Vec<DirEntryInfo> {
    let read_dir = match fs::read_dir(path) {
        Ok(rd) => rd,
        Err(e) => {
            tracing::warn!("Failed to read directory {}: {}", path.display(), e);
            return Vec::new();
        }
    };

    let mut entries = Vec::new();
    for entry_result in read_dir {
        let entry = match entry_result {
            Ok(e) => e,
            Err(e) => {
                tracing::warn!("Error reading entry in {}: {}", path.display(), e);
                continue;
            }
        };

        let name = entry.file_name();

        // Skip hidden files if configured
        if !show_hidden && is_hidden(&name) {
            continue;
        }

        let entry_path = entry.path();

        // Check symlink status first (before following)
        let symlink_meta = match fs::symlink_metadata(&entry_path) {
            Ok(m) => m,
            Err(e) => {
                entries.push(DirEntryInfo {
                    name,
                    kind: NodeKind::File,
                    is_dir: false,
                    error: Some(format!("Cannot read metadata: {e}")),
                });
                continue;
            }
        };

        if symlink_meta.file_type().is_symlink() {
            // Handle symlink
            let target = fs::read_link(&entry_path).ok().map(|p| p.into_os_string());
            match fs::metadata(&entry_path) {
                Ok(resolved_meta) => {
                    let is_dir = resolved_meta.is_dir();

                    // Cycle detection for directory symlinks
                    if is_dir {
                        let inode = get_inode(&resolved_meta);
                        if let Some(inode) = inode
                            && !visited_inodes.insert(inode)
                        {
                            entries.push(DirEntryInfo {
                                name,
                                kind: NodeKind::Symlink {
                                    target,
                                    is_dir: true,
                                    broken: false,
                                },
                                is_dir: false, // Don't allow expansion — cycle!
                                error: Some("Symlink cycle detected".to_string()),
                            });
                            continue;
                        }
                    }

                    entries.push(DirEntryInfo {
                        name,
                        kind: NodeKind::Symlink {
                            target,
                            is_dir,
                            broken: false,
                        },
                        is_dir,
                        error: None,
                    });
                }
                Err(_) => {
                    // Broken symlink — target doesn't exist
                    entries.push(DirEntryInfo {
                        name,
                        kind: NodeKind::Symlink {
                            target,
                            is_dir: false,
                            broken: true,
                        },
                        is_dir: false,
                        error: None,
                    });
                }
            }
        } else if symlink_meta.is_dir() {
            entries.push(DirEntryInfo {
                name,
                kind: NodeKind::Dir,
                is_dir: true,
                error: None,
            });
        } else {
            entries.push(DirEntryInfo {
                name,
                kind: NodeKind::File,
                is_dir: false,
                error: None,
            });
        }
    }

    // Sort: directories first, then alphabetically (case-insensitive)
    entries.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then_with(|| {
            let a_name = a.name.to_string_lossy().to_lowercase();
            let b_name = b.name.to_string_lossy().to_lowercase();
            a_name.cmp(&b_name)
        })
    });

    entries
}

/// Read directory entries as FileEntry for the file list panel
pub fn read_file_entries(path: &Path, show_hidden: bool) -> Vec<FileEntry> {
    let read_dir = match fs::read_dir(path) {
        Ok(rd) => rd,
        Err(_) => return Vec::new(),
    };

    let mut entries = Vec::new();
    for entry_result in read_dir {
        let Ok(entry) = entry_result else { continue };
        let name_os = entry.file_name();

        if !show_hidden && is_hidden(&name_os) {
            continue;
        }

        let name = name_os.to_string_lossy().to_string();
        let entry_path = entry.path();
        let meta = match fs::symlink_metadata(&entry_path) {
            Ok(m) => m,
            Err(_) => continue,
        };

        let is_symlink = meta.file_type().is_symlink();
        let (size, is_dir, modified) = if is_symlink {
            match fs::metadata(&entry_path) {
                Ok(resolved) => (resolved.len(), resolved.is_dir(), resolved.modified().ok()),
                Err(_) => (0, false, None),
            }
        } else {
            (meta.len(), meta.is_dir(), meta.modified().ok())
        };

        let permissions = FilePermissions {
            readonly: meta.permissions().readonly(),
            #[cfg(unix)]
            mode: std::os::unix::fs::PermissionsExt::mode(&meta.permissions()),
        };

        entries.push(FileEntry {
            path: entry_path,
            name,
            size,
            modified,
            is_dir,
            is_symlink,
            is_hidden: is_hidden(&name_os),
            permissions,
        });
    }

    entries
}

fn is_hidden(name: &OsString) -> bool {
    name.to_string_lossy().starts_with('.')
}

#[cfg(unix)]
fn get_inode(meta: &fs::Metadata) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    Some(meta.ino())
}

#[cfg(not(unix))]
fn get_inode(_meta: &fs::Metadata) -> Option<u64> {
    None
}
