use crate::config::LayoutMode;
use crate::tui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

pub struct TitleBar<'a> {
    pub path: &'a str,
    pub theme: &'a Theme,
    pub layout_mode: LayoutMode,
}

impl<'a> Widget for TitleBar<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self.layout_mode {
            LayoutMode::Modern => self.render_modern(area, buf),
            LayoutMode::Classic => self.render_classic(area, buf),
        }
    }
}

impl<'a> TitleBar<'a> {
    fn render_modern(self, area: Rect, buf: &mut Buffer) {
        let title = " ptree ".to_string();
        let path = format!(" {} ", self.path);
        let width = area.width as usize;

        let remaining = width.saturating_sub(title.len() + path.len());
        let padding = "─".repeat(remaining / 2);
        let padding_right = "─".repeat(remaining - remaining / 2);

        let line = Line::from(vec![
            Span::styled("╭─", self.theme.border),
            Span::styled(title, self.theme.title_bar),
            Span::styled(padding, self.theme.border),
            Span::styled(path, self.theme.title_bar),
            Span::styled(padding_right, self.theme.border),
            Span::styled("─╮", self.theme.border),
        ]);

        buf.set_line(area.x, area.y, &line, area.width);
    }

    fn render_classic(self, area: Rect, buf: &mut Buffer) {
        let width = area.width as usize;
        let path = format!(" {} ", self.path);

        // Right side: date/time
        let now = std::time::SystemTime::now();
        let date_str = now
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .map(|d| {
                let secs = d.as_secs();
                let days = secs / 86400;
                let years_approx = 1970 + days / 365;
                let day_of_year = days % 365;
                let month = day_of_year / 30 + 1;
                let day = day_of_year % 30 + 1;
                let time_secs = secs % 86400;
                let hours = time_secs / 3600;
                let mins = (time_secs % 3600) / 60;
                format!(" {years_approx}-{month:02}-{day:02} {hours:02}:{mins:02} ")
            })
            .unwrap_or_default();

        let fill_len = width.saturating_sub(path.len() + date_str.len());
        let fill = " ".repeat(fill_len);

        let line = Line::from(vec![
            Span::styled(path, self.theme.title_bar),
            Span::styled(fill, self.theme.title_bar),
            Span::styled(date_str, self.theme.title_bar),
        ]);

        buf.set_line(area.x, area.y, &line, area.width);
    }
}
