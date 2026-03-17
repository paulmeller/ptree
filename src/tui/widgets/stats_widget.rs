use crate::core::fs::entry::format_size;
use crate::tui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

/// Classic mode right-panel stats display (non-interactive)
pub struct StatsWidget<'a> {
    pub dir_count: usize,
    pub file_count: usize,
    pub total_bytes: u64,
    pub tagged_count: usize,
    pub tagged_bytes: u64,
    pub dir_name: &'a str,
    pub theme: &'a Theme,
}

impl<'a> Widget for StatsWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.height == 0 || area.width < 4 {
            return;
        }

        let width = area.width as usize;
        let lines = self.build_lines(width);

        for (i, line) in lines.into_iter().enumerate() {
            if i >= area.height as usize {
                break;
            }
            buf.set_line(area.x, area.y + i as u16, &line, area.width);
        }
    }
}

impl<'a> StatsWidget<'a> {
    fn build_lines(&self, width: usize) -> Vec<Line<'static>> {
        let mut lines = Vec::new();
        let th = self.theme;

        // Filespec
        lines.push(Line::from(vec![
            Span::styled(" Filespec: ", th.stats_label),
            Span::styled(pad_to("*", width.saturating_sub(11)), th.stats_value),
        ]));

        // Blank
        lines.push(Line::from(Span::styled(" ".repeat(width), th.stats_value)));

        // Logged header
        lines.push(Line::from(Span::styled(
            pad_to(" Logged:", width),
            th.stats_label,
        )));

        // Files count
        let remaining = width.saturating_sub(10);
        lines.push(Line::from(vec![
            Span::styled("   Files: ", th.stats_label),
            Span::styled(
                format!("{:>remaining$}", self.file_count),
                th.stats_value,
            ),
        ]));

        // Dirs count
        lines.push(Line::from(vec![
            Span::styled("   Dirs:  ", th.stats_label),
            Span::styled(
                format!("{:>remaining$}", self.dir_count),
                th.stats_value,
            ),
        ]));

        // Total bytes
        lines.push(Line::from(vec![
            Span::styled("   Bytes: ", th.stats_label),
            Span::styled(
                format!("{:>remaining$}", format_size(self.total_bytes)),
                th.stats_value,
            ),
        ]));

        // Blank
        lines.push(Line::from(Span::styled(" ".repeat(width), th.stats_value)));

        // Tagged header
        lines.push(Line::from(Span::styled(
            pad_to(" Tagged:", width),
            th.stats_label,
        )));

        // Tagged files
        lines.push(Line::from(vec![
            Span::styled("   Files: ", th.stats_label),
            Span::styled(
                format!("{:>remaining$}", self.tagged_count),
                th.stats_value,
            ),
        ]));

        // Tagged bytes
        lines.push(Line::from(vec![
            Span::styled("   Bytes: ", th.stats_label),
            Span::styled(
                format!("{:>remaining$}", format_size(self.tagged_bytes)),
                th.stats_value,
            ),
        ]));

        // Blank
        lines.push(Line::from(Span::styled(" ".repeat(width), th.stats_value)));

        // Dir name
        let dir_display = if self.dir_name.len() > width.saturating_sub(2) {
            let truncated = &self.dir_name[..width.saturating_sub(3)];
            format!(" {truncated}…")
        } else {
            format!(" {}", self.dir_name)
        };
        lines.push(Line::from(Span::styled(
            pad_to(&dir_display, width),
            th.stats_label,
        )));

        lines
    }
}

fn pad_to(s: &str, width: usize) -> String {
    if s.len() >= width {
        s[..width].to_string()
    } else {
        format!("{s}{}", " ".repeat(width - s.len()))
    }
}
