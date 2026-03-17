use crate::config::ThemeChoice;
use ratatui::style::{Color, Modifier, Style};

pub struct Theme {
    // Tree styles
    pub tree_dir: Style,
    pub tree_file: Style,
    pub tree_symlink: Style,
    pub tree_broken_symlink: Style,
    pub tree_error: Style,
    pub tree_selected: Style,
    pub tree_connector: Style,

    // Chrome
    pub title_bar: Style,
    pub status_bar: Style,
    pub command_bar: Style,
    pub border: Style,
    pub too_small: Style,

    // File panel styles
    pub file_dir: Style,
    pub file_file: Style,
    pub file_symlink: Style,
    pub file_selected: Style,
    pub file_selected_inactive: Style,
    pub file_header: Style,
    pub file_header_active: Style,
    pub file_size: Style,
    pub file_date: Style,
    pub file_perms: Style,
    pub file_tagged: Style,

    // Branch stats
    pub branch_stats: Style,
    pub branch_pending: Style,

    // Classic layout styles
    pub stats_label: Style,
    pub stats_value: Style,
    pub classic_separator: Style,
    pub classic_dir_marker: Style,
}

impl Theme {
    pub fn from_choice(choice: ThemeChoice) -> Self {
        match choice {
            ThemeChoice::Classic => Self::classic(),
            ThemeChoice::Modern => Self::modern(),
            ThemeChoice::HighContrast => Self::high_contrast(),
        }
    }

    fn classic() -> Self {
        Self {
            tree_dir: Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
            tree_file: Style::default().fg(Color::Green),
            tree_symlink: Style::default().fg(Color::Cyan),
            tree_broken_symlink: Style::default().fg(Color::Red),
            tree_error: Style::default().fg(Color::Red),
            tree_selected: Style::default()
                .bg(Color::Green)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
            tree_connector: Style::default().fg(Color::DarkGray),
            title_bar: Style::default()
                .bg(Color::Green)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
            status_bar: Style::default().bg(Color::DarkGray).fg(Color::White),
            command_bar: Style::default().bg(Color::Black).fg(Color::Green),
            border: Style::default().fg(Color::Green),
            too_small: Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),

            file_dir: Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
            file_file: Style::default().fg(Color::Green),
            file_symlink: Style::default().fg(Color::Cyan),
            file_selected: Style::default()
                .bg(Color::Green)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
            file_selected_inactive: Style::default().bg(Color::DarkGray).fg(Color::Green),
            file_header: Style::default()
                .bg(Color::DarkGray)
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
            file_header_active: Style::default()
                .bg(Color::DarkGray)
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            file_size: Style::default().fg(Color::Green),
            file_date: Style::default().fg(Color::Green),
            file_perms: Style::default().fg(Color::DarkGray),
            file_tagged: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),

            branch_stats: Style::default().fg(Color::DarkGray),
            branch_pending: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::DIM),

            stats_label: Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
            stats_value: Style::default().fg(Color::Green),
            classic_separator: Style::default().fg(Color::Green),
            classic_dir_marker: Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        }
    }

    fn modern() -> Self {
        Self {
            tree_dir: Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
            tree_file: Style::default().fg(Color::White),
            tree_symlink: Style::default().fg(Color::Cyan),
            tree_broken_symlink: Style::default().fg(Color::Red).add_modifier(Modifier::DIM),
            tree_error: Style::default().fg(Color::Red),
            tree_selected: Style::default()
                .bg(Color::Rgb(40, 40, 80))
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
            tree_connector: Style::default().fg(Color::DarkGray),
            title_bar: Style::default()
                .bg(Color::Rgb(30, 30, 60))
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
            status_bar: Style::default()
                .bg(Color::Rgb(30, 30, 50))
                .fg(Color::Rgb(180, 180, 200)),
            command_bar: Style::default()
                .bg(Color::Rgb(20, 20, 40))
                .fg(Color::Rgb(120, 120, 180)),
            border: Style::default().fg(Color::Rgb(60, 60, 100)),
            too_small: Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),

            file_dir: Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
            file_file: Style::default().fg(Color::White),
            file_symlink: Style::default().fg(Color::Cyan),
            file_selected: Style::default()
                .bg(Color::Rgb(40, 40, 80))
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
            file_selected_inactive: Style::default()
                .bg(Color::Rgb(30, 30, 50))
                .fg(Color::Rgb(180, 180, 200)),
            file_header: Style::default()
                .bg(Color::Rgb(30, 30, 60))
                .fg(Color::Rgb(160, 160, 200))
                .add_modifier(Modifier::BOLD),
            file_header_active: Style::default()
                .bg(Color::Rgb(30, 30, 60))
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            file_size: Style::default().fg(Color::Rgb(140, 180, 140)),
            file_date: Style::default().fg(Color::Rgb(140, 140, 180)),
            file_perms: Style::default().fg(Color::Rgb(100, 100, 130)),
            file_tagged: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),

            branch_stats: Style::default().fg(Color::Rgb(100, 100, 140)),
            branch_pending: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::DIM),

            stats_label: Style::default()
                .fg(Color::Rgb(160, 160, 200))
                .add_modifier(Modifier::BOLD),
            stats_value: Style::default().fg(Color::Rgb(180, 180, 200)),
            classic_separator: Style::default().fg(Color::Rgb(60, 60, 100)),
            classic_dir_marker: Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        }
    }

    fn high_contrast() -> Self {
        Self {
            tree_dir: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            tree_file: Style::default().fg(Color::White),
            tree_symlink: Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
            tree_broken_symlink: Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            tree_error: Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            tree_selected: Style::default()
                .bg(Color::White)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
            tree_connector: Style::default().fg(Color::White),
            title_bar: Style::default()
                .bg(Color::White)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
            status_bar: Style::default().bg(Color::DarkGray).fg(Color::White),
            command_bar: Style::default().bg(Color::Black).fg(Color::Yellow),
            border: Style::default().fg(Color::White),
            too_small: Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),

            file_dir: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            file_file: Style::default().fg(Color::White),
            file_symlink: Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
            file_selected: Style::default()
                .bg(Color::White)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
            file_selected_inactive: Style::default().bg(Color::DarkGray).fg(Color::White),
            file_header: Style::default()
                .bg(Color::DarkGray)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
            file_header_active: Style::default()
                .bg(Color::DarkGray)
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            file_size: Style::default().fg(Color::White),
            file_date: Style::default().fg(Color::White),
            file_perms: Style::default().fg(Color::DarkGray),
            file_tagged: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),

            branch_stats: Style::default().fg(Color::DarkGray),
            branch_pending: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),

            stats_label: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            stats_value: Style::default().fg(Color::White),
            classic_separator: Style::default().fg(Color::White),
            classic_dir_marker: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        }
    }
}
