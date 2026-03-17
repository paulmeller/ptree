use crate::core::fs::entry::format_size;
use crate::tui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

pub struct StatusBar<'a> {
    pub dir_count: usize,
    pub file_count: usize,
    pub selected_path: &'a str,
    pub tagged_count: usize,
    pub tagged_size: u64,
    pub total_size: u64,
    pub theme: &'a Theme,
}

impl<'a> Widget for StatusBar<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let total_str = format_size(self.total_size);
        let mut status = format!(
            " {} dirs, {} files ({total_str})",
            self.dir_count, self.file_count,
        );

        if self.tagged_count > 0 {
            let tagged_str = format_size(self.tagged_size);
            status.push_str(&format!(" │ {} tagged ({tagged_str})", self.tagged_count));
        }

        status.push_str(&format!(" │ {}", self.selected_path));

        let width = area.width as usize;
        let padded = if status.len() < width {
            format!("{}{}", status, " ".repeat(width - status.len()))
        } else {
            status[..width].to_string()
        };

        let line = Line::from(vec![Span::styled(padded, self.theme.status_bar)]);
        buf.set_line(area.x, area.y, &line, area.width);
    }
}
