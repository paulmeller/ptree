use crate::config::{Config, LayoutMode, SortField};
use crate::core::fs::entry::FileEntry;
use crate::core::tree::TreeModel;
use crate::core::tree::VisibleNode;
use crate::core::tree::node::NodeId;
use crate::tui::agent::AgentPty;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Panel {
    #[default]
    Tree,
    FileList,
    Agent,
}

#[derive(Debug, Clone, Default)]
pub struct BranchStats {
    pub total_files: u64,
    pub total_dirs: u64,
    pub total_size: u64,
}

#[derive(Debug, Clone, Default)]
pub struct LayoutGeometry {
    pub tree_panel_width: u16,
    pub tree_height: usize,
    pub file_height: usize,
    /// Classic mode: row where upper zone ends (for mouse routing)
    pub upper_zone_bottom: u16,
}

/// The single source of truth for all application state
pub struct AppState {
    pub tree: TreeModel,
    pub root_path: PathBuf,
    pub config: Config,

    /// Currently selected node in the tree
    pub selected: Option<NodeId>,
    /// Index into visible_nodes for the selected node
    pub cursor: usize,
    /// Scroll offset for the tree view
    pub tree_scroll: usize,

    /// File panel entries for the current directory
    pub file_entries: Vec<FileEntry>,
    /// File panel cursor position
    pub file_cursor: usize,
    /// File panel scroll offset
    pub file_scroll: usize,

    /// Which panel has focus
    pub active_panel: Panel,
    /// Directory currently shown in the file panel
    pub current_dir: Option<PathBuf>,

    /// Sort settings
    pub sort_field: SortField,
    pub sort_ascending: bool,
    pub sort_dirs_first: bool,

    /// Tagged file paths (persist across directory changes)
    pub tagged: HashSet<PathBuf>,

    /// Cached log branch results
    pub branch_stats: HashMap<PathBuf, BranchStats>,
    /// Directory currently being counted
    pub branch_pending: Option<PathBuf>,

    /// Layout dimensions computed during render
    pub layout_geo: LayoutGeometry,

    /// Current layout mode (Classic or Modern)
    pub layout_mode: LayoutMode,

    /// Whether we should quit
    pub should_quit: bool,
    /// Terminal dimensions
    pub terminal_size: (u16, u16),
    /// Whether terminal is too small
    pub too_small: bool,

    /// Agent PTY (Claude Code / OpenCode) — None when not running
    pub agent_pty: Option<AgentPty>,
    /// Error message from last agent spawn attempt (e.g., CLI not found)
    pub agent_error: Option<String>,
}

impl AppState {
    pub fn new(root_path: PathBuf, config: Config) -> Self {
        let tree = TreeModel::new(&root_path);
        let root = tree.root;
        let sort_field = config.behavior.sort_by;
        let sort_dirs_first = config.behavior.sort_dirs_first;
        let layout_mode = config.display.layout;
        Self {
            tree,
            root_path,
            config,
            selected: Some(root),
            cursor: 0,
            tree_scroll: 0,
            file_entries: Vec::new(),
            file_cursor: 0,
            file_scroll: 0,
            active_panel: Panel::default(),
            current_dir: None,
            sort_field,
            sort_ascending: true,
            sort_dirs_first,
            tagged: HashSet::new(),
            branch_stats: HashMap::new(),
            branch_pending: None,
            layout_geo: LayoutGeometry {
                tree_height: 20,
                file_height: 20,
                tree_panel_width: 0,
                upper_zone_bottom: 0,
            },
            layout_mode,
            should_quit: false,
            terminal_size: (80, 24),
            too_small: false,
            agent_pty: None,
            agent_error: None,
        }
    }

    // ── Active visible nodes (layout-aware) ──

    /// Returns the appropriate visible node list based on layout mode.
    /// Classic mode: dirs-only list. Modern mode: full list.
    pub fn active_visible_nodes(&mut self) -> &[VisibleNode] {
        match self.layout_mode {
            LayoutMode::Classic => self.tree.visible_nodes_dirs_only(),
            LayoutMode::Modern => self.tree.visible_nodes(),
        }
    }

    /// Number of active visible nodes based on layout mode.
    pub fn active_visible_count(&mut self) -> usize {
        match self.layout_mode {
            LayoutMode::Classic => self.tree.visible_count_dirs_only(),
            LayoutMode::Modern => self.tree.visible_count(),
        }
    }

    /// Immutable access to the active visible cache (call `active_visible_nodes()` first).
    pub fn active_visible_cache_ref(&self) -> &[VisibleNode] {
        match self.layout_mode {
            LayoutMode::Classic => self.tree.visible_cache_dirs_ref(),
            LayoutMode::Modern => self.tree.visible_cache_ref(),
        }
    }

    // ── Tree cursor navigation ──

    pub fn cursor_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.update_selected();
            self.ensure_visible();
        }
    }

    pub fn cursor_down(&mut self) {
        let count = self.active_visible_count();
        if self.cursor + 1 < count {
            self.cursor += 1;
            self.update_selected();
            self.ensure_visible();
        }
    }

    pub fn cursor_home(&mut self) {
        self.cursor = 0;
        self.tree_scroll = 0;
        self.update_selected();
    }

    pub fn cursor_end(&mut self) {
        let count = self.active_visible_count();
        if count > 0 {
            self.cursor = count - 1;
            self.ensure_visible();
            self.update_selected();
        }
    }

    pub fn page_up(&mut self) {
        let page = self.layout_geo.tree_height.saturating_sub(1).max(1);
        self.cursor = self.cursor.saturating_sub(page);
        self.update_selected();
        self.ensure_visible();
    }

    pub fn page_down(&mut self) {
        let count = self.active_visible_count();
        let page = self.layout_geo.tree_height.saturating_sub(1).max(1);
        self.cursor = (self.cursor + page).min(count.saturating_sub(1));
        self.update_selected();
        self.ensure_visible();
    }

    pub fn scroll(&mut self, delta: i16) {
        if delta < 0 {
            self.tree_scroll = self.tree_scroll.saturating_sub((-delta) as usize);
        } else {
            let max_scroll = self
                .active_visible_count()
                .saturating_sub(self.layout_geo.tree_height);
            self.tree_scroll = (self.tree_scroll + delta as usize).min(max_scroll);
        }
    }

    pub fn click_row(&mut self, row: u16) {
        let target = self.tree_scroll + row as usize;
        if target < self.active_visible_count() {
            self.cursor = target;
            self.update_selected();
        }
    }

    pub fn set_terminal_size(&mut self, cols: u16, rows: u16) {
        self.terminal_size = (cols, rows);
        self.too_small = cols < 60 || rows < 15;
    }

    /// Update selected node from cursor position
    fn update_selected(&mut self) {
        let cursor = self.cursor;
        let visible = self.active_visible_nodes();
        self.selected = visible.get(cursor).map(|v| v.id);
        self.update_file_list();
    }

    /// Ensure cursor is within the visible scroll area
    fn ensure_visible(&mut self) {
        if self.cursor < self.tree_scroll {
            self.tree_scroll = self.cursor;
        } else if self.cursor >= self.tree_scroll + self.layout_geo.tree_height {
            self.tree_scroll = self.cursor - self.layout_geo.tree_height + 1;
        }
    }

    pub fn selected_id(&self) -> Option<NodeId> {
        self.selected
    }

    /// Toggle between Classic and Modern layout modes.
    /// Preserves the selected node; snaps to parent dir if a file is selected in Classic mode.
    pub fn toggle_layout(&mut self) {
        let selected_id = self.selected;

        self.layout_mode = match self.layout_mode {
            LayoutMode::Classic => LayoutMode::Modern,
            LayoutMode::Modern => LayoutMode::Classic,
        };

        // Find selected NodeId in the new active list
        if let Some(sel_id) = selected_id {
            // In Classic mode, if a file is selected, snap to parent dir
            let target_id = if self.layout_mode == LayoutMode::Classic {
                let is_dir = self.tree.get(sel_id).is_some_and(|n| n.is_dir());
                if is_dir {
                    sel_id
                } else {
                    self.tree.parent(sel_id).unwrap_or(sel_id)
                }
            } else {
                sel_id
            };

            let nodes = self.active_visible_nodes();
            if let Some(pos) = nodes.iter().position(|v| v.id == target_id) {
                let id = nodes[pos].id;
                self.cursor = pos;
                self.selected = Some(id);
            } else {
                // Fallback: go to root
                let first_id = nodes.first().map(|v| v.id);
                self.cursor = 0;
                self.selected = first_id;
            }
        }

        self.ensure_visible();
        self.update_file_list();
    }

    // ── File panel cursor navigation ──

    pub fn file_cursor_up(&mut self) {
        if self.file_cursor > 0 {
            self.file_cursor -= 1;
            self.ensure_file_visible();
        }
    }

    pub fn file_cursor_down(&mut self) {
        if self.file_cursor + 1 < self.file_entries.len() {
            self.file_cursor += 1;
            self.ensure_file_visible();
        }
    }

    pub fn file_cursor_home(&mut self) {
        self.file_cursor = 0;
        self.file_scroll = 0;
    }

    pub fn file_cursor_end(&mut self) {
        if !self.file_entries.is_empty() {
            self.file_cursor = self.file_entries.len() - 1;
            self.ensure_file_visible();
        }
    }

    pub fn file_page_up(&mut self) {
        let page = self.layout_geo.file_height.saturating_sub(2).max(1); // -2 for header
        self.file_cursor = self.file_cursor.saturating_sub(page);
        self.ensure_file_visible();
    }

    pub fn file_page_down(&mut self) {
        let page = self.layout_geo.file_height.saturating_sub(2).max(1);
        self.file_cursor = (self.file_cursor + page).min(self.file_entries.len().saturating_sub(1));
        self.ensure_file_visible();
    }

    pub fn file_click_row(&mut self, row: u16) {
        // row 0 is the header, so actual entries start at row 1
        if row == 0 {
            return;
        }
        let target = self.file_scroll + (row as usize - 1);
        if target < self.file_entries.len() {
            self.file_cursor = target;
        }
    }

    pub fn file_scroll(&mut self, delta: i16) {
        if delta < 0 {
            self.file_scroll = self.file_scroll.saturating_sub((-delta) as usize);
        } else {
            let content_height = self.layout_geo.file_height.saturating_sub(1); // -1 for header
            let max_scroll = self.file_entries.len().saturating_sub(content_height);
            self.file_scroll = (self.file_scroll + delta as usize).min(max_scroll);
        }
    }

    fn ensure_file_visible(&mut self) {
        let content_height = self.layout_geo.file_height.saturating_sub(1); // -1 for header
        if content_height == 0 {
            return;
        }
        if self.file_cursor < self.file_scroll {
            self.file_scroll = self.file_cursor;
        } else if self.file_cursor >= self.file_scroll + content_height {
            self.file_scroll = self.file_cursor - content_height + 1;
        }
    }

    // ── File list management ──

    /// Determine the directory to show in the file panel based on tree selection
    fn resolve_current_dir(&self) -> Option<PathBuf> {
        let id = self.selected?;
        let node = self.tree.get(id)?;
        let path = self.tree.full_path(id);
        if node.is_dir() {
            Some(path)
        } else {
            path.parent().map(|p| p.to_path_buf())
        }
    }

    /// Reload the file list for the current directory
    pub fn update_file_list(&mut self) {
        let dir = self.resolve_current_dir();
        if dir == self.current_dir {
            return; // No change
        }
        self.current_dir = dir.clone();
        if let Some(ref dir) = dir {
            self.file_entries =
                crate::core::fs::read_file_entries(dir, self.config.display.show_hidden);
            self.sort_file_entries();
        } else {
            self.file_entries.clear();
        }
        // Clamp cursor
        if self.file_entries.is_empty() {
            self.file_cursor = 0;
            self.file_scroll = 0;
        } else {
            self.file_cursor = self.file_cursor.min(self.file_entries.len() - 1);
        }
    }

    /// Force refresh file list (e.g., after FS change or hidden toggle)
    pub fn refresh_file_list(&mut self) {
        // Force reload by clearing current_dir
        self.current_dir = None;
        self.update_file_list();
    }

    /// Sort file entries by current sort settings
    pub fn sort_file_entries(&mut self) {
        let sort_field = self.sort_field;
        let ascending = self.sort_ascending;
        let dirs_first = self.sort_dirs_first;

        self.file_entries.sort_by(|a, b| {
            let mut ord = std::cmp::Ordering::Equal;

            if dirs_first {
                ord = b.is_dir.cmp(&a.is_dir); // dirs before files
            }

            if ord == std::cmp::Ordering::Equal {
                ord = match sort_field {
                    SortField::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    SortField::Size => a.size.cmp(&b.size),
                    SortField::Date => a.modified.cmp(&b.modified),
                    SortField::Extension => {
                        let ext_a = std::path::Path::new(&a.name)
                            .extension()
                            .map(|e| e.to_string_lossy().to_lowercase())
                            .unwrap_or_default();
                        let ext_b = std::path::Path::new(&b.name)
                            .extension()
                            .map(|e| e.to_string_lossy().to_lowercase())
                            .unwrap_or_default();
                        ext_a.cmp(&ext_b)
                    }
                };
            }

            if !ascending {
                // Only reverse the non-dirs-first part
                if dirs_first {
                    // dirs_first ordering is always the same, only reverse the field comparison
                    if a.is_dir == b.is_dir {
                        ord = ord.reverse();
                    }
                } else {
                    ord = ord.reverse();
                }
            }

            ord
        });

        // Clamp cursor after sort
        if !self.file_entries.is_empty() {
            self.file_cursor = self.file_cursor.min(self.file_entries.len() - 1);
        }
    }

    // ── Tagging ──

    pub fn toggle_tag_current(&mut self) {
        if let Some(entry) = self.file_entries.get(self.file_cursor) {
            let path = entry.path.clone();
            if !self.tagged.remove(&path) {
                self.tagged.insert(path);
            }
            // XTree behavior: advance cursor after tagging
            if self.file_cursor + 1 < self.file_entries.len() {
                self.file_cursor += 1;
                self.ensure_file_visible();
            }
        }
    }

    pub fn tag_all(&mut self) {
        for entry in &self.file_entries {
            self.tagged.insert(entry.path.clone());
        }
    }

    pub fn untag_all(&mut self) {
        for entry in &self.file_entries {
            self.tagged.remove(&entry.path);
        }
    }

    pub fn invert_tags(&mut self) {
        for entry in &self.file_entries {
            if !self.tagged.remove(&entry.path) {
                self.tagged.insert(entry.path.clone());
            }
        }
    }

    /// Count and sum size of tagged files
    pub fn tagged_summary(&self) -> (usize, u64) {
        let count = self.tagged.len();
        let size: u64 = self
            .file_entries
            .iter()
            .filter(|e| self.tagged.contains(&e.path))
            .map(|e| e.size)
            .sum();
        // Also count tagged entries not in current view
        // For a complete answer we'd need to track sizes globally,
        // but for now we only show what we can compute cheaply.
        (count, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use std::fs;
    use tempfile::TempDir;

    fn make_test_state() -> (AppState, TempDir) {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("alpha")).unwrap();
        fs::create_dir(root.join("beta")).unwrap();
        fs::write(root.join("file_a.txt"), "aaaa").unwrap(); // 4 bytes
        fs::write(root.join("file_b.rs"), "bb").unwrap(); // 2 bytes
        fs::write(root.join("file_c.md"), "ccccccc").unwrap(); // 7 bytes

        let config = Config::default();
        let mut state = AppState::new(root.to_path_buf(), config);
        // Load root so tree is populated
        let mut visited = std::collections::HashSet::new();
        let entries = crate::core::fs::read_dir_entries(root, true, &mut visited);
        state.tree.set_children(state.tree.root, entries);
        // Force file list load
        state.current_dir = None;
        state.update_file_list();
        (state, tmp)
    }

    #[test]
    fn test_sort_by_name() {
        let (mut state, _tmp) = make_test_state();
        state.sort_field = SortField::Name;
        state.sort_ascending = true;
        state.sort_dirs_first = false;
        state.sort_file_entries();
        let names: Vec<_> = state.file_entries.iter().map(|e| &e.name).collect();
        // alphabetical, case-insensitive
        assert_eq!(
            names,
            &["alpha", "beta", "file_a.txt", "file_b.rs", "file_c.md"]
        );
    }

    #[test]
    fn test_sort_by_name_descending() {
        let (mut state, _tmp) = make_test_state();
        state.sort_field = SortField::Name;
        state.sort_ascending = false;
        state.sort_dirs_first = false;
        state.sort_file_entries();
        let names: Vec<_> = state.file_entries.iter().map(|e| &e.name).collect();
        assert_eq!(
            names,
            &["file_c.md", "file_b.rs", "file_a.txt", "beta", "alpha"]
        );
    }

    #[test]
    fn test_sort_dirs_first() {
        let (mut state, _tmp) = make_test_state();
        state.sort_field = SortField::Name;
        state.sort_ascending = true;
        state.sort_dirs_first = true;
        state.sort_file_entries();
        let names: Vec<_> = state.file_entries.iter().map(|e| &e.name).collect();
        assert_eq!(
            names,
            &["alpha", "beta", "file_a.txt", "file_b.rs", "file_c.md"]
        );
    }

    #[test]
    fn test_sort_by_size() {
        let (mut state, _tmp) = make_test_state();
        state.sort_field = SortField::Size;
        state.sort_ascending = true;
        state.sort_dirs_first = false;
        state.sort_file_entries();
        // Dirs have size 0 (or metadata-dependent), files: b=2, a=4, c=7
        let file_names: Vec<_> = state
            .file_entries
            .iter()
            .filter(|e| !e.is_dir)
            .map(|e| &e.name)
            .collect();
        assert_eq!(file_names, &["file_b.rs", "file_a.txt", "file_c.md"]);
    }

    #[test]
    fn test_sort_by_extension() {
        let (mut state, _tmp) = make_test_state();
        state.sort_field = SortField::Extension;
        state.sort_ascending = true;
        state.sort_dirs_first = false;
        state.sort_file_entries();
        // Dirs have no extension (""), files: .md, .rs, .txt
        let file_names: Vec<_> = state
            .file_entries
            .iter()
            .filter(|e| !e.is_dir)
            .map(|e| &e.name)
            .collect();
        assert_eq!(file_names, &["file_c.md", "file_b.rs", "file_a.txt"]);
    }

    #[test]
    fn test_tagging() {
        let (mut state, _tmp) = make_test_state();
        state.file_cursor = 0;

        // Toggle tag on first entry
        let first_path = state.file_entries[0].path.clone();
        state.toggle_tag_current();
        assert!(state.tagged.contains(&first_path));
        // Cursor should have advanced (XTree behavior)
        assert_eq!(state.file_cursor, 1);

        // Toggle again to untag — but cursor is now at 1, so move cursor back
        state.file_cursor = 0;
        state.toggle_tag_current();
        assert!(!state.tagged.contains(&first_path));
    }

    #[test]
    fn test_tag_all_untag_all() {
        let (mut state, _tmp) = make_test_state();
        let count = state.file_entries.len();
        state.tag_all();
        assert_eq!(state.tagged.len(), count);
        state.untag_all();
        assert!(state.tagged.is_empty());
    }

    #[test]
    fn test_invert_tags() {
        let (mut state, _tmp) = make_test_state();
        let count = state.file_entries.len();
        // Tag first two
        let p0 = state.file_entries[0].path.clone();
        let p1 = state.file_entries[1].path.clone();
        state.tagged.insert(p0.clone());
        state.tagged.insert(p1.clone());
        state.invert_tags();
        // First two should be untagged, rest tagged
        assert!(!state.tagged.contains(&p0));
        assert!(!state.tagged.contains(&p1));
        assert_eq!(state.tagged.len(), count - 2);
    }

    #[test]
    fn test_file_cursor_navigation() {
        let (mut state, _tmp) = make_test_state();
        state.layout_geo.file_height = 20;
        let count = state.file_entries.len();

        // Start at 0
        assert_eq!(state.file_cursor, 0);

        // Down
        state.file_cursor_down();
        assert_eq!(state.file_cursor, 1);

        // End
        state.file_cursor_end();
        assert_eq!(state.file_cursor, count - 1);

        // Can't go past end
        state.file_cursor_down();
        assert_eq!(state.file_cursor, count - 1);

        // Home
        state.file_cursor_home();
        assert_eq!(state.file_cursor, 0);

        // Can't go before 0
        state.file_cursor_up();
        assert_eq!(state.file_cursor, 0);
    }

    #[test]
    fn test_file_page_navigation() {
        let (mut state, _tmp) = make_test_state();
        state.layout_geo.file_height = 4; // small so page movement is visible

        state.file_cursor_end();
        let end = state.file_cursor;
        state.file_page_up();
        assert!(state.file_cursor < end);

        state.file_cursor_home();
        state.file_page_down();
        assert!(state.file_cursor > 0);
    }

    #[test]
    fn test_toggle_layout() {
        let (mut state, _tmp) = make_test_state();
        assert_eq!(state.layout_mode, LayoutMode::Classic); // default
        state.toggle_layout();
        assert_eq!(state.layout_mode, LayoutMode::Modern);
        state.toggle_layout();
        assert_eq!(state.layout_mode, LayoutMode::Classic);
    }

    #[test]
    fn test_toggle_layout_snaps_cursor_to_dir() {
        let (mut state, _tmp) = make_test_state();
        // Switch to Modern mode to navigate to a file
        state.layout_mode = LayoutMode::Modern;
        // Navigate to a file node (not a dir) in modern mode
        let count = state.active_visible_count();
        // Find a file node
        let mut file_cursor = None;
        for i in 0..count {
            let nodes = state.active_visible_nodes();
            let id = nodes[i].id;
            if let Some(node) = state.tree.get(id) {
                if !node.is_dir() {
                    file_cursor = Some(i);
                    break;
                }
            }
        }
        if let Some(fc) = file_cursor {
            state.cursor = fc;
            let nodes = state.active_visible_nodes();
            state.selected = Some(nodes[fc].id);

            // Toggle to Classic — should snap to parent dir
            state.toggle_layout();
            assert_eq!(state.layout_mode, LayoutMode::Classic);
            // Selected should be a dir
            if let Some(sel) = state.selected {
                assert!(
                    state.tree.get(sel).unwrap().is_dir(),
                    "Classic mode should snap file selection to parent dir"
                );
            }
        }
    }

    #[test]
    fn test_active_visible_nodes_classic() {
        let (mut state, _tmp) = make_test_state();
        assert_eq!(state.layout_mode, LayoutMode::Classic);
        let ids: Vec<_> = state.active_visible_nodes().iter().map(|v| v.id).collect();
        // Should only contain dirs
        for id in ids {
            assert!(
                state.tree.get(id).unwrap().is_dir(),
                "Classic mode should only show dirs"
            );
        }
    }

    #[test]
    fn test_active_visible_nodes_modern() {
        let (mut state, _tmp) = make_test_state();
        state.layout_mode = LayoutMode::Modern;
        let count = state.active_visible_count();
        // Modern mode should show dirs + files (more than dirs-only)
        state.layout_mode = LayoutMode::Classic;
        let dirs_count = state.active_visible_count();
        assert!(
            count > dirs_count,
            "Modern should have more visible nodes than Classic dirs-only"
        );
    }
}
