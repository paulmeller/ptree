use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::Widget;
use std::sync::{Arc, Mutex};

/// Renders a vt100 terminal screen into a ratatui buffer
pub struct AgentWidget {
    pub parser: Arc<Mutex<vt100::Parser>>,
}

impl Widget for AgentWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let parser = match self.parser.lock() {
            Ok(p) => p,
            Err(_) => return,
        };
        let screen = parser.screen();

        for row in 0..area.height {
            for col in 0..area.width {
                let cell = screen.cell(row, col);
                let Some(cell) = cell else { continue };

                let x = area.x + col;
                let y = area.y + row;
                if x >= area.x + area.width || y >= area.y + area.height {
                    continue;
                }

                let fg = convert_color(cell.fgcolor());
                let bg = convert_color(cell.bgcolor());

                let mut style = Style::default().fg(fg).bg(bg);
                if cell.bold() {
                    style = style.add_modifier(Modifier::BOLD);
                }
                if cell.italic() {
                    style = style.add_modifier(Modifier::ITALIC);
                }
                if cell.underline() {
                    style = style.add_modifier(Modifier::UNDERLINED);
                }
                if cell.inverse() {
                    style = style.add_modifier(Modifier::REVERSED);
                }

                let contents = cell.contents();
                let display = if contents.is_empty() {
                    " ".to_string()
                } else {
                    contents
                };

                buf.set_string(x, y, &display, style);
            }
        }
    }
}

fn convert_color(color: vt100::Color) -> Color {
    match color {
        vt100::Color::Default => Color::Reset,
        vt100::Color::Idx(i) => Color::Indexed(i),
        vt100::Color::Rgb(r, g, b) => Color::Rgb(r, g, b),
    }
}
