use crate::tui::state::AppState;
use crate::tui::theme::Theme;
use crate::tui::widgets::agent_widget::AgentWidget;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

pub struct AgentPanel<'a> {
    pub state: &'a AppState,
    pub theme: &'a Theme,
}

impl<'a> Widget for AgentPanel<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.height < 2 || area.width < 10 {
            return;
        }

        // If there's an error (CLI not found, spawn failure), show it
        if let Some(ref error) = self.state.agent_error {
            render_error(area, buf, error, self.theme);
            return;
        }

        // If agent is running, render its terminal output
        if let Some(ref agent) = self.state.agent_pty {
            let widget = AgentWidget {
                parser: agent.parser.clone(),
            };
            widget.render(area, buf);
            return;
        }

        // No agent, no error — show instructions
        render_placeholder(area, buf, self.state, self.theme);
    }
}

fn render_error(area: Rect, buf: &mut Buffer, error: &str, theme: &Theme) {
    let style = Style::default().fg(theme.file_file.fg.unwrap_or(ratatui::style::Color::White));
    let error_style = Style::default()
        .fg(ratatui::style::Color::Red)
        .add_modifier(Modifier::BOLD);

    let lines = [
        Line::from(Span::styled("  Agent Error", error_style)),
        Line::from(Span::raw("")),
        Line::from(Span::styled(format!("  {error}"), style)),
        Line::from(Span::raw("")),
        Line::from(Span::styled("  Press F3 to retry, Esc to go back", style)),
    ];

    for (i, line) in lines.iter().enumerate() {
        if i as u16 >= area.height {
            break;
        }
        buf.set_line(area.x, area.y + i as u16, line, area.width);
    }
}

fn render_placeholder(area: Rect, buf: &mut Buffer, state: &AppState, theme: &Theme) {
    let cmd = state.config.agent.command;
    let style = Style::default().fg(theme.file_file.fg.unwrap_or(ratatui::style::Color::White));
    let bold = style.add_modifier(Modifier::BOLD);

    let lines = [
        Line::from(Span::styled(
            format!("  {} Panel", cmd.display_name()),
            bold,
        )),
        Line::from(Span::raw("")),
        Line::from(Span::styled("  Press F3 to launch agent", style)),
        Line::from(Span::styled(
            format!("  CLI: {}", cmd.binary_name()),
            style,
        )),
    ];

    for (i, line) in lines.iter().enumerate() {
        if i as u16 >= area.height {
            break;
        }
        buf.set_line(area.x, area.y + i as u16, line, area.width);
    }
}
