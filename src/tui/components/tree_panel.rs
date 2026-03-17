use crate::config::LayoutMode;
use crate::tui::state::AppState;
use crate::tui::theme::Theme;
use crate::tui::widgets::tree_widget::{MarginStyle, TreeWidget};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::super::state::Panel;

pub struct TreePanel<'a> {
    pub state: &'a AppState,
    pub theme: &'a Theme,
}

impl<'a> TreePanel<'a> {
    pub fn render(self, area: Rect, buf: &mut Buffer) {
        let (visible, margin_style) = match self.state.layout_mode {
            LayoutMode::Classic => (
                self.state.tree.visible_cache_dirs_ref(),
                MarginStyle::ClassicXTree,
            ),
            LayoutMode::Modern => (self.state.tree.visible_cache_ref(), MarginStyle::None),
        };
        let is_active = self.state.active_panel == Panel::Tree;
        let widget = TreeWidget {
            nodes: visible,
            arena: &self.state.tree.arena,
            cursor: self.state.cursor,
            scroll: self.state.tree_scroll,
            is_active,
            branch_stats: &self.state.branch_stats,
            branch_pending: self.state.branch_pending.as_ref(),
            theme: self.theme,
            margin_style,
        };
        widget.render(area, buf);
    }
}
