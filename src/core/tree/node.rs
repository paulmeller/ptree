use slotmap::new_key_type;
use std::ffi::OsString;

new_key_type! {
    pub struct NodeId;
}

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub name: OsString,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub kind: NodeKind,
    pub state: NodeState,
    pub depth: u32,
    /// Error encountered when trying to read this node (e.g., permission denied)
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Dir,
    File,
    Symlink {
        target: Option<OsString>,
        is_dir: bool,
        broken: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeState {
    /// Directory has not been read yet
    Unexpanded,
    /// Directory is expanded and children are visible
    Expanded,
    /// Directory is collapsed (children loaded but hidden)
    Collapsed,
    /// Not a directory — leaf node
    Leaf,
}

impl TreeNode {
    pub fn is_dir(&self) -> bool {
        matches!(self.kind, NodeKind::Dir)
            || matches!(
                self.kind,
                NodeKind::Symlink {
                    is_dir: true,
                    broken: false,
                    ..
                }
            )
    }

    pub fn is_expandable(&self) -> bool {
        self.is_dir() && self.error.is_none()
    }

    pub fn is_expanded(&self) -> bool {
        self.state == NodeState::Expanded
    }

    pub fn is_symlink(&self) -> bool {
        matches!(self.kind, NodeKind::Symlink { .. })
    }

    pub fn is_broken_symlink(&self) -> bool {
        matches!(self.kind, NodeKind::Symlink { broken: true, .. })
    }

    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
}
