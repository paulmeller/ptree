use crate::tui::state::Panel;
use crate::tui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

pub struct CommandBar<'a> {
    pub active_panel: Panel,
    pub theme: &'a Theme,
}

impl<'a> Widget for CommandBar<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let commands: &[(&str, &str)] = match self.active_panel {
            Panel::Tree => &[
                ("↑↓", "Navigate"),
                ("Enter", "Expand/Collapse"),
                ("←→", "Collapse/Expand"),
                ("Tab", "File panel"),
                ("*", "Log branch"),
                (".", "Hidden"),
                ("F2", "Layout"),
                ("F3", "Agent"),
                ("q", "Quit"),
            ],
            Panel::FileList => &[
                ("↑↓", "Navigate"),
                ("Space", "Tag"),
                ("T", "Tag all"),
                ("U", "Untag all"),
                ("F5-F8", "Sort"),
                ("r", "Reverse"),
                ("Tab", "Tree"),
                ("F2", "Layout"),
                ("F3", "Agent"),
                ("q", "Quit"),
            ],
            Panel::Agent => &[
                ("Esc", "Back"),
                ("F3", "Toggle agent"),
                ("q", "Quit"),
            ],
        };

        let mut spans = Vec::new();
        spans.push(Span::styled(" ", self.theme.command_bar));
        for (i, (key, desc)) in commands.iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled("  ", self.theme.command_bar));
            }
            spans.push(Span::styled(
                key.to_string(),
                self.theme.command_bar.patch(
                    ratatui::style::Style::default().add_modifier(ratatui::style::Modifier::BOLD),
                ),
            ));
            spans.push(Span::styled(format!(":{desc}"), self.theme.command_bar));
        }

        // Pad to fill width
        let used: usize = spans.iter().map(|s| s.content.len()).sum();
        let width = area.width as usize;
        if used < width {
            spans.push(Span::styled(
                " ".repeat(width - used),
                self.theme.command_bar,
            ));
        }

        let line = Line::from(spans);
        buf.set_line(area.x, area.y, &line, area.width);
    }
}
