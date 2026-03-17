use std::collections::HashSet;
use std::fs;
use std::time::Duration;
use tempfile::TempDir;

// These integration tests exercise the core tree + fs modules against a real filesystem.

#[test]
fn test_read_dir_and_build_tree() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    // Create directory structure
    fs::create_dir(root.join("src")).unwrap();
    fs::create_dir(root.join("docs")).unwrap();
    fs::write(root.join("README.md"), "# Hello").unwrap();
    fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(root.join(".hidden"), "secret").unwrap();

    // Read entries with hidden files shown
    let mut visited = HashSet::new();
    let entries = ptree::core::fs::read_dir_entries(root, true, &mut visited);

    // Should have dirs first, then files, sorted alphabetically
    let names: Vec<_> = entries
        .iter()
        .map(|e| e.name.to_string_lossy().to_string())
        .collect();

    // Dirs come first (docs, src), then files (.hidden, README.md)
    assert_eq!(names, vec!["docs", "src", ".hidden", "README.md"]);

    // Read without hidden
    let mut visited = HashSet::new();
    let entries_no_hidden = ptree::core::fs::read_dir_entries(root, false, &mut visited);
    let names_no_hidden: Vec<_> = entries_no_hidden
        .iter()
        .map(|e| e.name.to_string_lossy().to_string())
        .collect();
    assert_eq!(names_no_hidden, vec!["docs", "src", "README.md"]);
}

#[test]
fn test_tree_with_real_fs() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    fs::create_dir(root.join("alpha")).unwrap();
    fs::create_dir(root.join("beta")).unwrap();
    fs::write(root.join("alpha/file1.txt"), "hello").unwrap();
    fs::write(root.join("file2.txt"), "world").unwrap();

    let mut tree = ptree::core::tree::TreeModel::new(root);
    let root_id = tree.root;

    // Load root directory
    let mut visited = HashSet::new();
    let entries = ptree::core::fs::read_dir_entries(root, true, &mut visited);
    tree.set_children(root_id, entries);

    // Root should be expanded with 3 children
    let root_node = tree.arena.get(root_id).unwrap();
    assert_eq!(root_node.children.len(), 3); // alpha, beta, file2.txt
    assert_eq!(
        root_node.state,
        ptree::core::tree::node::NodeState::Expanded
    );

    // Expand alpha
    let alpha_id = root_node.children[0];
    let alpha_path = tree.full_path(alpha_id);
    let mut visited = HashSet::new();
    let alpha_entries = ptree::core::fs::read_dir_entries(&alpha_path, true, &mut visited);
    tree.set_children(alpha_id, alpha_entries);

    // Alpha should have 1 child
    let alpha_node = tree.arena.get(alpha_id).unwrap();
    assert_eq!(alpha_node.children.len(), 1);

    // Visible nodes should list everything
    let visible = tree.visible_nodes().to_vec();
    assert_eq!(visible.len(), 5); // root, alpha, file1.txt, beta, file2.txt
}

#[test]
#[cfg(unix)]
fn test_symlink_handling() {
    use std::os::unix::fs as unix_fs;

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    fs::create_dir(root.join("real_dir")).unwrap();
    fs::write(root.join("real_dir/file.txt"), "content").unwrap();

    // Create a valid symlink to a directory
    unix_fs::symlink(root.join("real_dir"), root.join("link_to_dir")).unwrap();

    // Create a broken symlink
    unix_fs::symlink("/nonexistent/path", root.join("broken_link")).unwrap();

    let mut visited = HashSet::new();
    let entries = ptree::core::fs::read_dir_entries(root, true, &mut visited);

    // Find the symlink entries
    let link_entry = entries
        .iter()
        .find(|e| e.name.to_string_lossy() == "link_to_dir")
        .unwrap();
    assert!(link_entry.is_dir); // Should be expandable
    assert!(matches!(
        link_entry.kind,
        ptree::core::tree::node::NodeKind::Symlink {
            broken: false,
            is_dir: true,
            ..
        }
    ));

    let broken_entry = entries
        .iter()
        .find(|e| e.name.to_string_lossy() == "broken_link")
        .unwrap();
    assert!(!broken_entry.is_dir);
    assert!(matches!(
        broken_entry.kind,
        ptree::core::tree::node::NodeKind::Symlink { broken: true, .. }
    ));
}

#[test]
fn test_permission_error_handling() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    // Create a directory we can't read (Unix only)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let no_read = root.join("no_read");
        fs::create_dir(&no_read).unwrap();
        fs::set_permissions(&no_read, fs::Permissions::from_mode(0o000)).unwrap();

        let mut visited = HashSet::new();
        let entries = ptree::core::fs::read_dir_entries(&no_read, true, &mut visited);
        // Should return empty (can't read), not panic
        assert!(entries.is_empty());

        // Cleanup: restore permissions so tempdir can be removed
        fs::set_permissions(&no_read, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn test_config_defaults() {
    let config = ptree::config::Config::default();
    assert_eq!(config.version, 1);
    assert!(config.display.show_hidden);
    assert!(config.display.unicode_tree);
    assert!(config.behavior.use_trash);
    assert_eq!(config.behavior.sort_by, ptree::config::SortField::Name);
    assert_eq!(config.theme, ptree::config::ThemeChoice::Modern);
}

#[test]
fn test_config_parse() {
    let toml_str = r#"
version = 1
theme = "classic"

[display]
show_hidden = false
mouse_support = false

[behavior]
sort_by = "size"
"#;
    let config: ptree::config::Config = toml::from_str(toml_str).unwrap();
    assert!(!config.display.show_hidden);
    assert!(!config.display.mouse_support);
    assert_eq!(config.behavior.sort_by, ptree::config::SortField::Size);
    assert_eq!(config.theme, ptree::config::ThemeChoice::Classic);
}

// ── Phase 2 integration tests ──

#[test]
fn test_read_file_entries_sorting() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    fs::create_dir(root.join("zdir")).unwrap();
    fs::create_dir(root.join("adir")).unwrap();
    fs::write(root.join("big.bin"), vec![0u8; 10_000]).unwrap();
    fs::write(root.join("small.txt"), "hi").unwrap();
    fs::write(root.join("med.rs"), "fn main() {}").unwrap();

    let entries = ptree::core::fs::read_file_entries(root, true);
    assert_eq!(entries.len(), 5);

    // Verify we get correct metadata
    let big = entries.iter().find(|e| e.name == "big.bin").unwrap();
    assert_eq!(big.size, 10_000);
    assert!(!big.is_dir);

    let zdir = entries.iter().find(|e| e.name == "zdir").unwrap();
    assert!(zdir.is_dir);
}

#[test]
fn test_branch_stats_on_known_directory() {
    use crossbeam_channel::bounded;

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    // Create known structure: 2 dirs, 3 files
    fs::create_dir(root.join("sub1")).unwrap();
    fs::create_dir(root.join("sub2")).unwrap();
    fs::write(root.join("file1.txt"), "hello").unwrap(); // 5 bytes
    fs::write(root.join("sub1/file2.txt"), "world!").unwrap(); // 6 bytes
    fs::write(root.join("sub2/file3.txt"), "ab").unwrap(); // 2 bytes

    let (tx, rx) = bounded(16);
    ptree::core::fs::branch::spawn_branch_stats(root.to_path_buf(), tx);

    let event = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    match event {
        ptree::tui::event::Event::BranchResult { path, stats } => {
            assert_eq!(path, root.to_path_buf());
            assert_eq!(stats.total_files, 3);
            assert_eq!(stats.total_dirs, 2);
            assert_eq!(stats.total_size, 13); // 5 + 6 + 2
        }
        _ => panic!("Expected BranchResult event"),
    }
}

#[test]
fn test_config_parse_layout() {
    let toml_classic = r#"
[display]
layout = "classic"
"#;
    let config: ptree::config::Config = toml::from_str(toml_classic).unwrap();
    assert_eq!(config.display.layout, ptree::config::LayoutMode::Classic);

    let toml_modern = r#"
[display]
layout = "modern"
"#;
    let config: ptree::config::Config = toml::from_str(toml_modern).unwrap();
    assert_eq!(config.display.layout, ptree::config::LayoutMode::Modern);

    // Default (no layout field) should be Classic
    let toml_default = r#"
[display]
show_hidden = true
"#;
    let config: ptree::config::Config = toml::from_str(toml_default).unwrap();
    assert_eq!(config.display.layout, ptree::config::LayoutMode::Classic);
}

#[test]
fn test_fs_watcher_detects_creation() {
    use crossbeam_channel::bounded;

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    let (tx, rx) = bounded(64);
    let _watcher = ptree::core::fs::watcher::FsWatcher::new(root, tx);

    // Give watcher time to initialize
    std::thread::sleep(Duration::from_millis(100));

    // Create a file
    fs::write(root.join("new_file.txt"), "created").unwrap();

    // Wait for the debounced event (200ms debounce + margin)
    let event = rx.recv_timeout(Duration::from_secs(3));
    match event {
        Ok(ptree::tui::event::Event::FsChange { paths }) => {
            // At least one path should be related to our new file
            assert!(
                paths.iter().any(|p| {
                    p.to_string_lossy().contains("new_file.txt") || p == &root.to_path_buf()
                }),
                "FsChange should reference new_file.txt or its parent, got: {paths:?}"
            );
        }
        Ok(other) => panic!("Expected FsChange event, got: {other:?}"),
        Err(_) => panic!("Timed out waiting for FS watcher event"),
    }
}
