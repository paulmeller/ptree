use crate::config::LayoutMode;
use crate::tui::components::agent_panel::AgentPanel;
use crate::tui::components::command_bar::CommandBar;
use crate::tui::components::file_panel::FilePanel;
use crate::tui::components::status_bar::StatusBar;
use crate::tui::components::title_bar::TitleBar;
use crate::tui::components::tree_panel::TreePanel;
use crate::tui::state::{AppState, Panel};
use crate::tui::theme::Theme;
use crate::tui::widgets::stats_widget::StatsWidget;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

pub fn render(frame: &mut Frame, state: &mut AppState, theme: &Theme) {
    let area = frame.area();

    // Too small check
    if state.too_small {
        let msg = Paragraph::new(vec![
            Line::from(Span::styled("Terminal too small!", theme.too_small)),
            Line::from(Span::raw(format!(
                "Need at least 60x15, got {}x{}",
                state.terminal_size.0, state.terminal_size.1
            ))),
        ]);
        frame.render_widget(msg, area);
        return;
    }

    match state.layout_mode {
        LayoutMode::Modern => render_modern(frame, state, theme),
        LayoutMode::Classic => render_classic(frame, state, theme),
    }
}

fn render_modern(frame: &mut Frame, state: &mut AppState, theme: &Theme) {
    let area = frame.area();

    // Layout: title bar (1) + main area (fill) + status bar (1) + command bar (1)
    let chunks = Layout::vertical([
        Constraint::Length(1), // title bar
        Constraint::Min(1),    // main area (tree + file panel)
        Constraint::Length(1), // status bar
        Constraint::Length(1), // command bar
    ])
    .split(area);

    // Title bar
    let path_display = dunce::canonicalize(&state.root_path)
        .unwrap_or_else(|_| state.root_path.clone())
        .to_string_lossy()
        .to_string();

    let title_bar = TitleBar {
        path: &path_display,
        theme,
        layout_mode: LayoutMode::Modern,
    };
    title_bar.render(chunks[0], frame.buffer_mut());

    let main_area = chunks[1];
    let (cols, _) = state.terminal_size;
    let split_mode = cols >= 80;

    // Ensure visible cache is populated before immutable rendering
    let _ = state.active_visible_nodes();

    if split_mode {
        // Split: tree (30%) | right panel (70%)
        let h_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
            .split(main_area);

        // Set dimensions for scroll calculations
        state.layout_geo.tree_height = h_chunks[0].height as usize;
        state.layout_geo.file_height = h_chunks[1].height as usize;
        state.layout_geo.tree_panel_width = h_chunks[0].width;

        // Tree panel
        let tree_panel = TreePanel { state, theme };
        tree_panel.render(h_chunks[0], frame.buffer_mut());

        // Right panel: agent or file panel
        if state.active_panel == Panel::Agent {
            let agent_panel = AgentPanel { state, theme };
            agent_panel.render(h_chunks[1], frame.buffer_mut());
        } else {
            let file_panel = FilePanel { state, theme };
            file_panel.render(h_chunks[1], frame.buffer_mut());
        }
    } else {
        // Narrow mode: show agent panel full-width when active, otherwise tree-only
        if state.active_panel == Panel::Agent {
            state.layout_geo.tree_height = 0;
            state.layout_geo.tree_panel_width = 0;
            state.layout_geo.file_height = main_area.height as usize;

            let agent_panel = AgentPanel { state, theme };
            agent_panel.render(main_area, frame.buffer_mut());
        } else {
            state.layout_geo.tree_height = main_area.height as usize;
            state.layout_geo.tree_panel_width = main_area.width;
            state.layout_geo.file_height = 0;

            let tree_panel = TreePanel { state, theme };
            tree_panel.render(main_area, frame.buffer_mut());
        }
    }

    // Status bar
    let (dir_count, file_count) = count_children(state);
    let selected_path = state
        .selected_id()
        .map(|id| state.tree.full_path(id).to_string_lossy().to_string())
        .unwrap_or_default();

    let (tagged_count, tagged_size) = state.tagged_summary();
    let total_size: u64 = state.file_entries.iter().map(|e| e.size).sum();

    let status_bar = StatusBar {
        dir_count,
        file_count,
        selected_path: &selected_path,
        tagged_count,
        tagged_size,
        total_size,
        theme,
    };
    status_bar.render(chunks[2], frame.buffer_mut());

    // Command bar
    let command_bar = CommandBar {
        active_panel: state.active_panel,
        theme,
    };
    command_bar.render(chunks[3], frame.buffer_mut());
}

fn render_classic(frame: &mut Frame, state: &mut AppState, theme: &Theme) {
    let area = frame.area();

    // Layout: title(1) | upper(50%) | separator(1) | file_list(Min 4) | command(1)
    let chunks = Layout::vertical([
        Constraint::Length(1),      // title bar
        Constraint::Percentage(50), // upper zone (tree + stats)
        Constraint::Length(1),      // horizontal separator
        Constraint::Min(4),         // file list
        Constraint::Length(1),      // command bar
    ])
    .split(area);

    let title_area = chunks[0];
    let upper_area = chunks[1];
    let separator_area = chunks[2];
    let file_area = chunks[3];
    let command_area = chunks[4];

    // Title bar (classic: path left + date right)
    let path_display = dunce::canonicalize(&state.root_path)
        .unwrap_or_else(|_| state.root_path.clone())
        .to_string_lossy()
        .to_string();

    let title_bar = TitleBar {
        path: &path_display,
        theme,
        layout_mode: LayoutMode::Classic,
    };
    title_bar.render(title_area, frame.buffer_mut());

    // Upper zone: tree (fill) | stats (fixed 24 cols)
    let upper_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(20), Constraint::Length(24)])
        .split(upper_area);

    let tree_area = upper_chunks[0];
    let stats_area = upper_chunks[1];

    // Set layout geometry
    state.layout_geo.tree_height = tree_area.height as usize;
    state.layout_geo.tree_panel_width = tree_area.width;
    state.layout_geo.file_height = file_area.height as usize;
    state.layout_geo.upper_zone_bottom = separator_area.y;

    // Ensure visible cache is populated before immutable rendering
    let _ = state.active_visible_nodes();

    // Tree panel (dirs-only with classic margin)
    let tree_panel = TreePanel { state, theme };
    tree_panel.render(tree_area, frame.buffer_mut());

    // Stats widget
    let (dir_count, file_count) = count_children(state);
    let (tagged_count, tagged_size) = state.tagged_summary();
    let total_bytes: u64 = state.file_entries.iter().map(|e| e.size).sum();
    let dir_name = state
        .current_dir
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| {
            state
                .root_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        });

    let stats_widget = StatsWidget {
        dir_count,
        file_count,
        total_bytes,
        tagged_count,
        tagged_bytes: tagged_size,
        dir_name: &dir_name,
        theme,
    };
    stats_widget.render(stats_area, frame.buffer_mut());

    // Horizontal separator
    render_classic_separator(separator_area, frame.buffer_mut(), theme);

    // Lower area: agent panel or file list
    if state.active_panel == Panel::Agent {
        let agent_panel = AgentPanel { state, theme };
        agent_panel.render(file_area, frame.buffer_mut());
    } else {
        // File list (full width, reuse FilePanel without the vertical separator)
        render_classic_file_list(file_area, state, theme, frame.buffer_mut());
    }

    // Command bar
    let command_bar = CommandBar {
        active_panel: state.active_panel,
        theme,
    };
    command_bar.render(command_area, frame.buffer_mut());
}

fn render_classic_separator(area: Rect, buf: &mut ratatui::buffer::Buffer, theme: &Theme) {
    let width = area.width as usize;
    let separator = "─".repeat(width);
    let line = Line::from(Span::styled(separator, theme.classic_separator));
    buf.set_line(area.x, area.y, &line, area.width);
}

fn render_classic_file_list(
    area: Rect,
    state: &AppState,
    theme: &Theme,
    buf: &mut ratatui::buffer::Buffer,
) {
    use crate::tui::state::Panel;
    use crate::tui::widgets::file_table::FileTableWidget;

    if state.file_entries.is_empty() {
        if area.height > 0 && area.width > 2 {
            let msg = Line::from(vec![Span::styled(" Empty directory", theme.file_file)]);
            buf.set_line(area.x, area.y, &msg, area.width);
        }
        return;
    }

    let is_active = state.active_panel == Panel::FileList;
    let widget = FileTableWidget {
        entries: &state.file_entries,
        cursor: state.file_cursor,
        scroll: state.file_scroll,
        tagged: &state.tagged,
        sort_field: state.sort_field,
        sort_ascending: state.sort_ascending,
        is_active,
        theme,
    };
    widget.render(area, buf);
}

fn count_children(state: &AppState) -> (usize, usize) {
    let Some(id) = state.selected_id() else {
        return (0, 0);
    };
    let Some(node) = state.tree.get(id) else {
        return (0, 0);
    };
    let mut dirs = 0;
    let mut files = 0;
    for &child_id in &node.children {
        if let Some(child) = state.tree.get(child_id) {
            if child.is_dir() {
                dirs += 1;
            } else {
                files += 1;
            }
        }
    }
    (dirs, files)
}
