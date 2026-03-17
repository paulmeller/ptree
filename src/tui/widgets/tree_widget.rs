use crate::core::fs::entry::format_size;
use crate::core::tree::VisibleNode;
use crate::core::tree::node::{NodeKind, NodeState};
use crate::tui::state::BranchStats;
use crate::tui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;
use slotmap::SlotMap;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::core::tree::node::{NodeId, TreeNode};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum MarginStyle {
    /// No margin — current modern behavior
    #[default]
    None,
    /// Classic XTree 2-char left margin: `>+`, `> `, ` +`, `  `
    ClassicXTree,
}

/// Renders the directory tree with box-drawing connectors
pub struct TreeWidget<'a> {
    pub nodes: &'a [VisibleNode],
    pub arena: &'a SlotMap<NodeId, TreeNode>,
    pub cursor: usize,
    pub scroll: usize,
    pub is_active: bool,
    pub branch_stats: &'a HashMap<PathBuf, BranchStats>,
    pub branch_pending: Option<&'a PathBuf>,
    pub theme: &'a Theme,
    pub margin_style: MarginStyle,
}

impl<'a> Widget for TreeWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let height = area.height as usize;
        let width = area.width as usize;

        for (i, row) in (0..height).enumerate() {
            let node_index = self.scroll + i;
            if node_index >= self.nodes.len() {
                break;
            }

            let visible = &self.nodes[node_index];
            let Some(node) = self.arena.get(visible.id) else {
                continue;
            };

            let is_selected = node_index == self.cursor;

            // Reconstruct full path for branch stats lookup
            let full_path = if node.is_dir() {
                Some(self.full_path(visible.id))
            } else {
                None
            };

            let stats = full_path.as_ref().and_then(|p| self.branch_stats.get(p));
            let is_pending = full_path
                .as_ref()
                .is_some_and(|p| self.branch_pending == Some(p));

            let line = build_tree_line(
                visible,
                node,
                self.theme,
                is_selected,
                self.is_active,
                width,
                stats,
                is_pending,
                self.margin_style,
            );

            let y = area.y + row as u16;
            buf.set_line(area.x, y, &line, area.width);
        }
    }
}

impl<'a> TreeWidget<'a> {
    fn full_path(&self, id: NodeId) -> PathBuf {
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
}

#[allow(clippy::too_many_arguments)]
fn build_tree_line(
    visible: &VisibleNode,
    node: &TreeNode,
    theme: &Theme,
    is_selected: bool,
    is_active: bool,
    max_width: usize,
    branch_stats: Option<&BranchStats>,
    is_pending: bool,
    margin_style: MarginStyle,
) -> Line<'static> {
    let mut spans = Vec::new();

    let selected_style = if is_active {
        theme.tree_selected
    } else {
        theme.file_selected_inactive
    };

    // Classic XTree margin column
    if margin_style == MarginStyle::ClassicXTree {
        let has_unexpanded =
            node.is_dir() && matches!(node.state, NodeState::Collapsed | NodeState::Unexpanded);
        let marker = match (is_selected, has_unexpanded) {
            (true, true) => ">+",
            (true, false) => "> ",
            (false, true) => " +",
            (false, false) => "  ",
        };
        let marker_style = if is_selected {
            selected_style
        } else {
            theme.classic_dir_marker
        };
        spans.push(Span::styled(marker.to_string(), marker_style));
    }

    // Build tree connectors (skip root level)
    if visible.depth > 0 {
        let mut connector = String::new();
        for d in 1..visible.depth as usize {
            if d < visible.is_last_at_depth.len() && !visible.is_last_at_depth[d] {
                connector.push_str("│  ");
            } else {
                connector.push_str("   ");
            }
        }
        if let Some(&is_last) = visible.is_last_at_depth.last() {
            if is_last {
                connector.push_str("└─ ");
            } else {
                connector.push_str("├─ ");
            }
        }
        if !connector.is_empty() {
            spans.push(Span::styled(connector, theme.tree_connector));
        }
    }

    // Directory expand/collapse indicator (skip in classic mode — replaced by margin)
    if margin_style == MarginStyle::None && node.is_dir() {
        let indicator = match node.state {
            NodeState::Expanded => "[-] ",
            NodeState::Collapsed | NodeState::Unexpanded => "[+] ",
            NodeState::Leaf => "    ",
        };
        spans.push(Span::styled(
            indicator.to_string(),
            if is_selected {
                selected_style
            } else {
                theme.tree_dir
            },
        ));
    }

    // Node name
    let name = node.name.to_string_lossy().to_string();
    let name_style = if is_selected {
        selected_style
    } else if node.error.is_some() {
        theme.tree_error
    } else if node.is_broken_symlink() {
        theme.tree_broken_symlink
    } else if node.is_symlink() {
        theme.tree_symlink
    } else if node.is_dir() {
        theme.tree_dir
    } else {
        theme.tree_file
    };

    let mut display_name = name;

    // Add trailing / for directories
    if node.is_dir() {
        display_name.push('/');
    }

    // Add symlink indicator
    if let NodeKind::Symlink {
        ref target, broken, ..
    } = node.kind
    {
        if broken {
            display_name.push_str(" ⚠");
        } else if let Some(t) = target {
            display_name.push_str(" → ");
            display_name.push_str(&t.to_string_lossy());
        }
    }

    // Add error indicator
    if let Some(ref err) = node.error {
        display_name.push_str(&format!(" [{err}]"));
    }

    // Build branch stats suffix
    let stats_suffix = if is_pending {
        Some((" [counting...]".to_string(), theme.branch_pending))
    } else {
        branch_stats.map(|s| {
            let size_str = format_size(s.total_size);
            (
                format!(
                    " [{} files, {} dirs, {size_str}]",
                    s.total_files, s.total_dirs
                ),
                theme.branch_stats,
            )
        })
    };

    // Truncate if too long
    let current_len: usize = spans.iter().map(|s| s.content.len()).sum();
    let suffix_len = stats_suffix.as_ref().map(|(s, _)| s.len()).unwrap_or(0);
    let available = max_width
        .saturating_sub(current_len)
        .saturating_sub(suffix_len);
    if display_name.len() > available && available > 3 {
        display_name.truncate(available - 1);
        display_name.push('…');
    }

    spans.push(Span::styled(display_name, name_style));

    // Add branch stats suffix
    if let Some((suffix, style)) = stats_suffix {
        spans.push(Span::styled(suffix, style));
    }

    // If selected, fill rest of line with selected background
    if is_selected {
        let used: usize = spans.iter().map(|s| s.content.len()).sum();
        if used < max_width {
            spans.push(Span::styled(" ".repeat(max_width - used), selected_style));
        }
    }

    Line::from(spans)
}
