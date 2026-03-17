use crate::tui::state::{AppState, Panel};
use crate::tui::theme::Theme;
use crate::tui::widgets::file_table::FileTableWidget;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

pub struct FilePanel<'a> {
    pub state: &'a AppState,
    pub theme: &'a Theme,
}

impl<'a> FilePanel<'a> {
    pub fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width < 2 || area.height == 0 {
            return;
        }

        // Draw vertical separator at left edge
        for y in area.y..area.y + area.height {
            buf.set_string(area.x, y, "│", self.theme.border);
        }

        // Content area (right of separator)
        let content_area = Rect {
            x: area.x + 1,
            y: area.y,
            width: area.width.saturating_sub(1),
            height: area.height,
        };

        if self.state.file_entries.is_empty() {
            // Show empty message
            if content_area.height > 0 && content_area.width > 2 {
                let msg = Line::from(vec![Span::styled(" Empty directory", self.theme.file_file)]);
                buf.set_line(content_area.x, content_area.y, &msg, content_area.width);
            }
            return;
        }

        let is_active = self.state.active_panel == Panel::FileList;

        let widget = FileTableWidget {
            entries: &self.state.file_entries,
            cursor: self.state.file_cursor,
            scroll: self.state.file_scroll,
            tagged: &self.state.tagged,
            sort_field: self.state.sort_field,
            sort_ascending: self.state.sort_ascending,
            is_active,
            theme: self.theme,
        };
        widget.render(content_area, buf);
    }
}
