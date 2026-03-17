use ratatui::Terminal;
use ratatui::backend::TestBackend;
use std::collections::HashSet;
use std::fs;
use tempfile::TempDir;

fn make_test_app(
    tmp: &TempDir,
    cols: u16,
    rows: u16,
) -> (ptree::tui::state::AppState, ptree::tui::theme::Theme) {
    make_test_app_with_layout(tmp, cols, rows, ptree::config::LayoutMode::Modern)
}

fn make_test_app_with_layout(
    tmp: &TempDir,
    cols: u16,
    rows: u16,
    layout: ptree::config::LayoutMode,
) -> (ptree::tui::state::AppState, ptree::tui::theme::Theme) {
    let root = tmp.path();
    let mut config = ptree::config::Config::default();
    config.display.layout = layout;
    let theme = ptree::tui::theme::Theme::from_choice(config.theme);
    let mut state = ptree::tui::state::AppState::new(root.to_path_buf(), config);
    state.set_terminal_size(cols, rows);

    // Load root directory
    let mut visited = HashSet::new();
    let entries = ptree::core::fs::read_dir_entries(root, true, &mut visited);
    state.tree.set_children(state.tree.root, entries);
    state.update_file_list();

    (state, theme)
}

fn create_test_dir() -> TempDir {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("docs")).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(root.join("README.md"), "# Hello world").unwrap();
    fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
    fs::write(root.join("src/lib.rs"), "pub mod foo;").unwrap();
    fs::write(root.join("docs/guide.md"), "Guide content here").unwrap();
    tmp
}

#[test]
fn test_split_pane_layout_renders() {
    let tmp = create_test_dir();
    let (mut state, theme) = make_test_app(&tmp, 120, 30);

    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();

    let buf = terminal.backend().buffer().clone();

    // Verify title bar exists (row 0)
    let row0: String = (0..120)
        .map(|x| buf.cell((x, 0)).unwrap().symbol().to_string())
        .collect::<Vec<_>>()
        .join("");
    assert!(row0.contains("ptree"), "Title bar should contain 'ptree'");

    // In split mode (120 cols >= 80), tree should take ~30% = 36 cols
    // File panel should have content
    // The tree panel width should be set
    assert!(
        state.layout_geo.tree_panel_width > 0,
        "tree_panel_width should be set"
    );
    assert!(
        state.layout_geo.tree_panel_width < 120,
        "tree panel should not take full width"
    );
    assert!(
        state.layout_geo.file_height > 0,
        "file_height should be set in split mode"
    );
}

#[test]
fn test_tree_only_mode_narrow_terminal() {
    let tmp = create_test_dir();
    let (mut state, theme) = make_test_app(&tmp, 60, 20);

    let backend = TestBackend::new(60, 20);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();

    // In narrow mode (60 cols < 80), should be tree-only
    assert_eq!(
        state.layout_geo.tree_panel_width, 60,
        "tree should take full width in narrow mode"
    );
    assert_eq!(
        state.layout_geo.file_height, 0,
        "file_height should be 0 in tree-only mode"
    );
}

#[test]
fn test_file_table_with_entries() {
    let tmp = create_test_dir();
    let (mut state, theme) = make_test_app(&tmp, 120, 30);

    // Navigate to src/ directory
    state.cursor = 2; // src should be third visible node (root, docs, src)
    state.selected = state.tree.visible_nodes().get(2).map(|v| v.id);
    state.update_file_list();

    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();

    // File entries should be populated for the selected directory
    assert!(
        !state.file_entries.is_empty(),
        "file_entries should have content when a dir is selected"
    );
}

#[test]
fn test_tagged_file_rendering() {
    let tmp = create_test_dir();
    let (mut state, theme) = make_test_app(&tmp, 120, 30);

    // Tag some entries
    if !state.file_entries.is_empty() {
        let path = state.file_entries[0].path.clone();
        state.tagged.insert(path);
    }

    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();

    // Verify tagged count is reflected
    let (count, _) = state.tagged_summary();
    assert_eq!(count, 1, "should have 1 tagged file");
}

#[test]
fn test_branch_stats_in_tree() {
    let tmp = create_test_dir();
    let (mut state, theme) = make_test_app(&tmp, 120, 30);

    // Add branch stats for root
    let root_path = state.root_path.clone();
    state.branch_stats.insert(
        root_path,
        ptree::tui::state::BranchStats {
            total_files: 42,
            total_dirs: 3,
            total_size: 1_234_567,
        },
    );

    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();

    // The tree should show branch stats on the root node
    let buf = terminal.backend().buffer().clone();
    // Check row 1 (tree panel, first visible node = root)
    let row1: String = (0..state.layout_geo.tree_panel_width)
        .map(|x| buf.cell((x, 1)).unwrap().symbol().to_string())
        .collect::<Vec<_>>()
        .join("");
    assert!(
        row1.contains("42 files") || row1.contains("42"),
        "branch stats should appear in tree: got '{row1}'"
    );
}

#[test]
fn test_empty_directory_display() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    // Create an empty dir
    fs::create_dir(root.join("empty")).unwrap();

    let (mut state, theme) = make_test_app(&tmp, 120, 30);

    // Navigate to empty dir
    // After loading root, "empty" should be in the tree
    // Find the empty dir node
    let visible = state.tree.visible_nodes().to_vec();
    for (i, v) in visible.iter().enumerate() {
        if let Some(node) = state.tree.get(v.id) {
            if node.name.to_string_lossy() == "empty" {
                state.cursor = i;
                state.selected = Some(v.id);
                break;
            }
        }
    }
    // Expand it (it has no children)
    state.tree.set_children(state.selected.unwrap(), vec![]);
    state.update_file_list();

    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();

    // File entries should be empty
    assert!(
        state.file_entries.is_empty(),
        "empty dir should have no file entries"
    );
}

#[test]
fn test_classic_layout_renders() {
    let tmp = create_test_dir();
    let (mut state, theme) =
        make_test_app_with_layout(&tmp, 120, 30, ptree::config::LayoutMode::Classic);

    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();

    // Classic layout should have 3 zones:
    // - upper zone (tree + stats) takes ~50%
    // - separator line
    // - file list at bottom
    assert!(
        state.layout_geo.tree_height > 0,
        "tree_height should be set in classic mode"
    );
    assert!(
        state.layout_geo.file_height > 0,
        "file_height should be set in classic mode"
    );
    assert!(
        state.layout_geo.upper_zone_bottom > 0,
        "upper_zone_bottom should be set"
    );
    // upper_zone_bottom should be roughly in the middle
    assert!(
        state.layout_geo.upper_zone_bottom > 5 && state.layout_geo.upper_zone_bottom < 25,
        "separator should be roughly in the middle, got {}",
        state.layout_geo.upper_zone_bottom
    );
}

#[test]
fn test_classic_tree_dirs_only() {
    let tmp = create_test_dir();
    let (mut state, theme) =
        make_test_app_with_layout(&tmp, 120, 30, ptree::config::LayoutMode::Classic);

    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();

    let buf = terminal.backend().buffer().clone();

    // In classic mode, tree panel should only show directory names (no file names like README.md)
    let tree_width = state.layout_geo.tree_panel_width as u16;
    let mut tree_content = String::new();
    for row in 1..state.layout_geo.upper_zone_bottom {
        for col in 0..tree_width {
            tree_content.push_str(buf.cell((col, row)).unwrap().symbol());
        }
        tree_content.push('\n');
    }
    // README.md is a file — should NOT appear in classic tree
    assert!(
        !tree_content.contains("README.md"),
        "Classic tree should not show files, got:\n{tree_content}"
    );
    // docs/ and src/ are dirs — should appear
    assert!(
        tree_content.contains("docs"),
        "Classic tree should show dirs like 'docs'"
    );
}

#[test]
fn test_layout_toggle_switch() {
    let tmp = create_test_dir();
    let (mut state, theme) =
        make_test_app_with_layout(&tmp, 120, 30, ptree::config::LayoutMode::Classic);

    // Render classic
    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();
    let classic_tree_width = state.layout_geo.tree_panel_width;

    // Toggle to modern
    state.toggle_layout();
    assert_eq!(state.layout_mode, ptree::config::LayoutMode::Modern);

    terminal
        .draw(|f| ptree::tui::render::render(f, &mut state, &theme))
        .unwrap();
    let modern_tree_width = state.layout_geo.tree_panel_width;

    // In 120-col terminal: classic upper tree is 40%, modern is 30%
    // They should be different widths
    assert_ne!(
        classic_tree_width, modern_tree_width,
        "Classic and modern should have different tree panel widths"
    );
}
