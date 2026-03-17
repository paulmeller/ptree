pub mod node;

use node::{NodeId, NodeKind, NodeState, TreeNode};
use slotmap::SlotMap;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// A visible row in the flattened tree view
#[derive(Debug, Clone)]
pub struct VisibleNode {
    pub id: NodeId,
    pub depth: u32,
    /// Whether this node is the last child at its depth level (for drawing connectors)
    pub is_last_at_depth: Vec<bool>,
}

pub struct TreeModel {
    pub arena: SlotMap<NodeId, TreeNode>,
    pub root: NodeId,
    /// Index from full path → NodeId for quick lookups (e.g., FS watcher)
    path_index: HashMap<PathBuf, NodeId>,
    /// Cached flattened list of visible nodes; rebuilt on expand/collapse
    visible_cache: Vec<VisibleNode>,
    visible_dirty: bool,
    /// Cached flattened list of visible directory-only nodes (for classic layout)
    visible_cache_dirs: Vec<VisibleNode>,
    visible_dirs_dirty: bool,
}

impl TreeModel {
    /// Create a new tree with a root directory node
    pub fn new(root_path: &Path) -> Self {
        let mut arena = SlotMap::with_key();
        // Root stores the full path as its name, so full_path reconstruction works
        let root_name = OsString::from(root_path.as_os_str());

        let root = arena.insert(TreeNode {
            name: root_name,
            parent: None,
            children: Vec::new(),
            kind: NodeKind::Dir,
            state: NodeState::Unexpanded,
            depth: 0,
            error: None,
        });

        let mut path_index = HashMap::new();
        path_index.insert(root_path.to_path_buf(), root);

        TreeModel {
            arena,
            root,
            path_index,
            visible_cache: Vec::new(),
            visible_dirty: true,
            visible_cache_dirs: Vec::new(),
            visible_dirs_dirty: true,
        }
    }

    /// Get a reference to a node
    pub fn get(&self, id: NodeId) -> Option<&TreeNode> {
        self.arena.get(id)
    }

    /// Get a mutable reference to a node
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut TreeNode> {
        self.arena.get_mut(id)
    }

    /// Reconstruct full path for a node by walking up the parent chain
    pub fn full_path(&self, id: NodeId) -> PathBuf {
        let mut components = Vec::new();
        let mut current = Some(id);
        while let Some(cid) = current {
            if let Some(node) = self.arena.get(cid) {
                components.push(node.name.clone());
                current = node.parent;
            } else {
                break;
            }
        }
        components.reverse();
        let mut path = PathBuf::new();
        // The root node name might be the full root path
        if let Some(first) = components.first() {
            let first_path = PathBuf::from(first);
            if first_path.is_absolute() {
                path = first_path;
                for c in &components[1..] {
                    path.push(c);
                }
                return path;
            }
        }
        for c in &components {
            path.push(c);
        }
        path
    }

    /// Insert children from a directory read. Replaces existing children.
    pub fn set_children(&mut self, parent_id: NodeId, entries: Vec<DirEntryInfo>) {
        // Remove old children from arena and path index
        if let Some(parent) = self.arena.get(parent_id) {
            let old_children = parent.children.clone();
            self.remove_subtree_nodes(&old_children);
        }

        let parent_path = self.full_path(parent_id);
        let parent_depth = self.arena.get(parent_id).map(|n| n.depth).unwrap_or(0);

        let mut child_ids = Vec::with_capacity(entries.len());
        for entry in entries {
            let child_id = self.arena.insert(TreeNode {
                name: entry.name.clone(),
                parent: Some(parent_id),
                children: Vec::new(),
                kind: entry.kind,
                state: if entry.is_dir {
                    NodeState::Unexpanded
                } else {
                    NodeState::Leaf
                },
                depth: parent_depth + 1,
                error: entry.error,
            });
            self.path_index
                .insert(parent_path.join(&entry.name), child_id);
            child_ids.push(child_id);
        }

        if let Some(parent) = self.arena.get_mut(parent_id) {
            parent.children = child_ids;
            parent.state = NodeState::Expanded;
        }
        self.visible_dirty = true;
        self.visible_dirs_dirty = true;
    }

    /// Remove nodes recursively from arena and path index
    fn remove_subtree_nodes(&mut self, ids: &[NodeId]) {
        for &id in ids {
            if let Some(node) = self.arena.remove(id) {
                let path = self.full_path_from_components(id, &node);
                self.path_index.remove(&path);
                self.remove_subtree_nodes(&node.children);
            }
        }
    }

    fn full_path_from_components(&self, _id: NodeId, node: &TreeNode) -> PathBuf {
        // For removed nodes we need to walk up from parent
        let mut components = vec![node.name.clone()];
        let mut current = node.parent;
        while let Some(pid) = current {
            if let Some(pnode) = self.arena.get(pid) {
                components.push(pnode.name.clone());
                current = pnode.parent;
            } else {
                break;
            }
        }
        components.reverse();
        let mut path = PathBuf::new();
        if let Some(first) = components.first() {
            let first_path = PathBuf::from(first);
            if first_path.is_absolute() {
                path = first_path;
                for c in &components[1..] {
                    path.push(c);
                }
                return path;
            }
        }
        for c in &components {
            path.push(c);
        }
        path
    }

    /// Expand a directory node (mark as expanded; children should already be loaded)
    pub fn expand(&mut self, id: NodeId) {
        if let Some(node) = self.arena.get_mut(id)
            && node.is_dir()
            && (node.state == NodeState::Collapsed || node.state == NodeState::Unexpanded)
        {
            node.state = NodeState::Expanded;
            self.visible_dirty = true;
            self.visible_dirs_dirty = true;
        }
    }

    /// Collapse a directory node
    pub fn collapse(&mut self, id: NodeId) {
        if let Some(node) = self.arena.get_mut(id)
            && node.state == NodeState::Expanded
        {
            node.state = NodeState::Collapsed;
            self.visible_dirty = true;
            self.visible_dirs_dirty = true;
        }
    }

    /// Toggle expand/collapse. Returns true if the node needs its children loaded.
    pub fn toggle(&mut self, id: NodeId) -> ToggleResult {
        if let Some(node) = self.arena.get(id) {
            match node.state {
                NodeState::Expanded => {
                    self.collapse(id);
                    ToggleResult::Collapsed
                }
                NodeState::Collapsed => {
                    self.expand(id);
                    ToggleResult::Expanded
                }
                NodeState::Unexpanded => {
                    // Need to load children first
                    ToggleResult::NeedsLoad
                }
                NodeState::Leaf => ToggleResult::Leaf,
            }
        } else {
            ToggleResult::Leaf
        }
    }

    /// Get the parent of a node
    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.arena.get(id).and_then(|n| n.parent)
    }

    /// Look up a node by its full path
    pub fn lookup_path(&self, path: &Path) -> Option<NodeId> {
        self.path_index.get(path).copied()
    }

    /// Get the flat list of visible nodes (rebuilds cache if dirty)
    pub fn visible_nodes(&mut self) -> &[VisibleNode] {
        if self.visible_dirty {
            self.rebuild_visible();
        }
        &self.visible_cache
    }

    /// Get the visible cache without rebuilding (for immutable access).
    /// Call `visible_nodes()` at least once before this to ensure the cache is populated.
    pub fn visible_cache_ref(&self) -> &[VisibleNode] {
        &self.visible_cache
    }

    /// Force rebuild the visible node cache
    fn rebuild_visible(&mut self) {
        self.visible_cache.clear();
        self.flatten_node(self.root, &mut Vec::new());
        self.visible_dirty = false;
    }

    fn flatten_node(&mut self, id: NodeId, is_last_stack: &mut Vec<bool>) {
        // We need to collect info before recursing due to borrow checker
        let (children, state) = {
            let Some(node) = self.arena.get(id) else {
                return;
            };
            (node.children.clone(), node.state)
        };

        self.visible_cache.push(VisibleNode {
            id,
            depth: is_last_stack.len() as u32,
            is_last_at_depth: is_last_stack.clone(),
        });

        if state == NodeState::Expanded {
            let child_count = children.len();
            for (i, &child_id) in children.iter().enumerate() {
                let is_last = i == child_count - 1;
                is_last_stack.push(is_last);
                self.flatten_node(child_id, is_last_stack);
                is_last_stack.pop();
            }
        }
    }

    /// Number of visible nodes
    pub fn visible_count(&mut self) -> usize {
        if self.visible_dirty {
            self.rebuild_visible();
        }
        self.visible_cache.len()
    }

    /// Get the flat list of visible directory-only nodes (rebuilds cache if dirty)
    pub fn visible_nodes_dirs_only(&mut self) -> &[VisibleNode] {
        if self.visible_dirs_dirty {
            self.rebuild_visible_dirs();
        }
        &self.visible_cache_dirs
    }

    /// Get the dirs-only visible cache without rebuilding (for immutable access).
    pub fn visible_cache_dirs_ref(&self) -> &[VisibleNode] {
        &self.visible_cache_dirs
    }

    /// Number of visible directory-only nodes
    pub fn visible_count_dirs_only(&mut self) -> usize {
        if self.visible_dirs_dirty {
            self.rebuild_visible_dirs();
        }
        self.visible_cache_dirs.len()
    }

    /// Rebuild the dirs-only visible cache
    fn rebuild_visible_dirs(&mut self) {
        self.visible_cache_dirs.clear();
        self.flatten_node_dirs_only(self.root, &mut Vec::new());
        self.visible_dirs_dirty = false;
    }

    /// Like `flatten_node()` but only emits directory nodes, computing
    /// `is_last_at_depth` among dir-only siblings.
    fn flatten_node_dirs_only(&mut self, id: NodeId, is_last_stack: &mut Vec<bool>) {
        let (children, state, is_dir) = {
            let Some(node) = self.arena.get(id) else {
                return;
            };
            (node.children.clone(), node.state, node.is_dir())
        };

        if !is_dir {
            return;
        }

        self.visible_cache_dirs.push(VisibleNode {
            id,
            depth: is_last_stack.len() as u32,
            is_last_at_depth: is_last_stack.clone(),
        });

        if state == NodeState::Expanded {
            // Filter to dir-only children for correct is_last computation
            let dir_children: Vec<NodeId> = children
                .iter()
                .filter(|&&cid| self.arena.get(cid).is_some_and(|n| n.is_dir()))
                .copied()
                .collect();
            let dir_count = dir_children.len();
            for (i, child_id) in dir_children.into_iter().enumerate() {
                let is_last = i == dir_count - 1;
                is_last_stack.push(is_last);
                self.flatten_node_dirs_only(child_id, is_last_stack);
                is_last_stack.pop();
            }
        }
    }

    /// Mark visible cache as dirty (e.g., after external tree mutation)
    pub fn mark_dirty(&mut self) {
        self.visible_dirty = true;
        self.visible_dirs_dirty = true;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToggleResult {
    Expanded,
    Collapsed,
    NeedsLoad,
    Leaf,
}

/// Information about a directory entry, used when populating the tree
#[derive(Debug, Clone)]
pub struct DirEntryInfo {
    pub name: OsString,
    pub kind: NodeKind,
    pub is_dir: bool,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn make_test_tree() -> (TreeModel, NodeId) {
        let mut tree = TreeModel::new(Path::new("/test"));

        // Add children to root
        let entries = vec![
            DirEntryInfo {
                name: OsString::from("src"),
                kind: NodeKind::Dir,
                is_dir: true,
                error: None,
            },
            DirEntryInfo {
                name: OsString::from("docs"),
                kind: NodeKind::Dir,
                is_dir: true,
                error: None,
            },
            DirEntryInfo {
                name: OsString::from("README.md"),
                kind: NodeKind::File,
                is_dir: false,
                error: None,
            },
        ];
        let root = tree.root;
        tree.set_children(root, entries);

        // Add children to src/
        let src_id = tree.arena.get(root).unwrap().children[0];
        let src_entries = vec![
            DirEntryInfo {
                name: OsString::from("main.rs"),
                kind: NodeKind::File,
                is_dir: false,
                error: None,
            },
            DirEntryInfo {
                name: OsString::from("lib.rs"),
                kind: NodeKind::File,
                is_dir: false,
                error: None,
            },
        ];
        tree.set_children(src_id, src_entries);

        (tree, root)
    }

    #[test]
    fn test_new_tree() {
        let tree = TreeModel::new(Path::new("/home/user/projects"));
        assert!(tree.arena.get(tree.root).is_some());
        assert_eq!(
            tree.arena.get(tree.root).unwrap().state,
            NodeState::Unexpanded
        );
    }

    #[test]
    fn test_set_children() {
        let (tree, root) = make_test_tree();
        let root_node = tree.arena.get(root).unwrap();
        assert_eq!(root_node.children.len(), 3);
        assert_eq!(root_node.state, NodeState::Expanded);

        // Check first child is "src"
        let src_node = tree.arena.get(root_node.children[0]).unwrap();
        assert_eq!(src_node.name, OsString::from("src"));
        assert!(src_node.is_dir());
    }

    #[test]
    fn test_full_path() {
        let (tree, root) = make_test_tree();
        let root_node = tree.arena.get(root).unwrap();
        let src_id = root_node.children[0];
        let src_node = tree.arena.get(src_id).unwrap();
        let main_id = src_node.children[0];

        assert_eq!(tree.full_path(root), PathBuf::from("/test"));
        assert_eq!(tree.full_path(src_id), PathBuf::from("/test/src"));
        assert_eq!(tree.full_path(main_id), PathBuf::from("/test/src/main.rs"));
    }

    #[test]
    fn test_expand_collapse() {
        let (mut tree, root) = make_test_tree();
        let root_node = tree.arena.get(root).unwrap();
        let src_id = root_node.children[0];

        // src should be expanded (set_children expands)
        assert_eq!(tree.arena.get(src_id).unwrap().state, NodeState::Expanded);

        // Collapse
        tree.collapse(src_id);
        assert_eq!(tree.arena.get(src_id).unwrap().state, NodeState::Collapsed);

        // Expand again
        tree.expand(src_id);
        assert_eq!(tree.arena.get(src_id).unwrap().state, NodeState::Expanded);
    }

    #[test]
    fn test_toggle() {
        let (mut tree, root) = make_test_tree();
        let root_node = tree.arena.get(root).unwrap();
        let src_id = root_node.children[0];
        let readme_id = root_node.children[2];

        // Toggle expanded → collapsed
        assert_eq!(tree.toggle(src_id), ToggleResult::Collapsed);
        assert_eq!(tree.arena.get(src_id).unwrap().state, NodeState::Collapsed);

        // Toggle collapsed → expanded
        assert_eq!(tree.toggle(src_id), ToggleResult::Expanded);

        // Toggle leaf → Leaf
        assert_eq!(tree.toggle(readme_id), ToggleResult::Leaf);
    }

    #[test]
    fn test_visible_nodes_flat() {
        let (mut tree, _root) = make_test_tree();

        let visible = tree.visible_nodes().to_vec();
        // Root (expanded) + src (expanded) + main.rs + lib.rs + docs (expanded, no children) + README.md
        let names: Vec<_> = visible
            .iter()
            .map(|v| {
                tree.arena
                    .get(v.id)
                    .unwrap()
                    .name
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        assert_eq!(
            names,
            vec!["/test", "src", "main.rs", "lib.rs", "docs", "README.md"]
        );
    }

    #[test]
    fn test_visible_nodes_collapsed() {
        let (mut tree, root) = make_test_tree();
        let src_id = tree.arena.get(root).unwrap().children[0];

        // Collapse src
        tree.collapse(src_id);
        let visible = tree.visible_nodes().to_vec();
        let names: Vec<_> = visible
            .iter()
            .map(|v| {
                tree.arena
                    .get(v.id)
                    .unwrap()
                    .name
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        // src's children should not be visible
        assert_eq!(names, vec!["/test", "src", "docs", "README.md"]);
    }

    #[test]
    fn test_depth_tracking() {
        let (mut tree, _root) = make_test_tree();
        let visible = tree.visible_nodes().to_vec();

        // Root is depth 0
        assert_eq!(visible[0].depth, 0);
        // src is depth 1
        assert_eq!(visible[1].depth, 1);
        // main.rs is depth 2
        assert_eq!(visible[2].depth, 2);
    }

    #[test]
    fn test_lookup_path() {
        let (tree, _root) = make_test_tree();
        assert!(tree.lookup_path(Path::new("/test")).is_some());
        assert!(tree.lookup_path(Path::new("/test/src")).is_some());
        assert!(tree.lookup_path(Path::new("/test/src/main.rs")).is_some());
        assert!(tree.lookup_path(Path::new("/nonexistent")).is_none());
    }

    #[test]
    fn test_visible_nodes_dirs_only() {
        let (mut tree, _root) = make_test_tree();

        let dirs_only = tree.visible_nodes_dirs_only().to_vec();
        let names: Vec<_> = dirs_only
            .iter()
            .map(|v| {
                tree.arena
                    .get(v.id)
                    .unwrap()
                    .name
                    .to_string_lossy()
                    .to_string()
            })
            .collect();
        // Only dirs: /test, src, docs (no main.rs, lib.rs, README.md)
        assert_eq!(names, vec!["/test", "src", "docs"]);
    }

    #[test]
    fn test_visible_dirs_only_connectors() {
        let (mut tree, _root) = make_test_tree();

        let dirs_only = tree.visible_nodes_dirs_only().to_vec();
        // Root at depth 0
        assert_eq!(dirs_only[0].depth, 0);
        // src at depth 1
        assert_eq!(dirs_only[1].depth, 1);
        // docs at depth 1 — should be is_last among dir-only siblings
        assert_eq!(dirs_only[2].depth, 1);
        assert_eq!(dirs_only[2].is_last_at_depth.last(), Some(&true));
        // src should NOT be last (docs comes after it among dirs)
        assert_eq!(dirs_only[1].is_last_at_depth.last(), Some(&false));
    }

    #[test]
    fn test_symlink_node() {
        let mut tree = TreeModel::new(Path::new("/test"));
        let root = tree.root;
        let entries = vec![
            DirEntryInfo {
                name: OsString::from("link_to_dir"),
                kind: NodeKind::Symlink {
                    target: Some(OsString::from("/other/dir")),
                    is_dir: true,
                    broken: false,
                },
                is_dir: true,
                error: None,
            },
            DirEntryInfo {
                name: OsString::from("broken_link"),
                kind: NodeKind::Symlink {
                    target: Some(OsString::from("/nowhere")),
                    is_dir: false,
                    broken: true,
                },
                is_dir: false,
                error: None,
            },
        ];
        tree.set_children(root, entries);

        let root_node = tree.arena.get(root).unwrap();
        let link_node = tree.arena.get(root_node.children[0]).unwrap();
        assert!(link_node.is_symlink());
        assert!(link_node.is_dir());
        assert!(!link_node.is_broken_symlink());

        let broken_node = tree.arena.get(root_node.children[1]).unwrap();
        assert!(broken_node.is_broken_symlink());
        assert!(!broken_node.is_dir());
    }
}
