use crate::config::SortField;
use crate::core::fs::entry::FileEntry;
use crate::tui::theme::Theme;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;
use std::collections::HashSet;
use std::path::PathBuf;

/// Column widths
const TAG_COL: usize = 2;
const SIZE_COL: usize = 8;
const DATE_COL: usize = 12;
const PERMS_COL: usize = 10;

pub struct FileTableWidget<'a> {
    pub entries: &'a [FileEntry],
    pub cursor: usize,
    pub scroll: usize,
    pub tagged: &'a HashSet<PathBuf>,
    pub sort_field: SortField,
    pub sort_ascending: bool,
    pub is_active: bool,
    pub theme: &'a Theme,
}

impl<'a> Widget for FileTableWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.height == 0 || area.width == 0 {
            return;
        }

        let width = area.width as usize;

        // Render header row
        self.render_header(area.x, area.y, width, buf);

        // Render entries
        let content_height = (area.height as usize).saturating_sub(1); // minus header
        for i in 0..content_height {
            let entry_idx = self.scroll + i;
            if entry_idx >= self.entries.len() {
                break;
            }

            let entry = &self.entries[entry_idx];
            let is_selected = entry_idx == self.cursor;
            let is_tagged = self.tagged.contains(&entry.path);
            let y = area.y + 1 + i as u16; // +1 for header
            let line = self.build_entry_line(entry, is_selected, is_tagged, width);
            buf.set_line(area.x, y, &line, area.width);
        }
    }
}

impl<'a> FileTableWidget<'a> {
    fn render_header(&self, x: u16, y: u16, width: usize, buf: &mut Buffer) {
        let name_width = width
            .saturating_sub(TAG_COL)
            .saturating_sub(SIZE_COL)
            .saturating_sub(DATE_COL)
            .saturating_sub(PERMS_COL);

        let sort_arrow = if self.sort_ascending { "▲" } else { "▼" };

        let mut spans = Vec::new();

        // Tag column (empty header)
        spans.push(Span::styled("  ", self.theme.file_header));

        // Name column
        let name_label = if self.sort_field == SortField::Name {
            format!("Name {sort_arrow}")
        } else {
            "Name".to_string()
        };
        let name_style = if self.sort_field == SortField::Name {
            self.theme.file_header_active
        } else {
            self.theme.file_header
        };
        spans.push(Span::styled(pad_right(&name_label, name_width), name_style));

        // Size column
        let size_label = if self.sort_field == SortField::Size {
            format!("Size {sort_arrow}")
        } else {
            "Size".to_string()
        };
        let size_style = if self.sort_field == SortField::Size {
            self.theme.file_header_active
        } else {
            self.theme.file_header
        };
        spans.push(Span::styled(pad_left(&size_label, SIZE_COL), size_style));

        // Date column
        let date_label = if self.sort_field == SortField::Date {
            format!("Date {sort_arrow}")
        } else {
            "Date".to_string()
        };
        let date_style = if self.sort_field == SortField::Date {
            self.theme.file_header_active
        } else {
            self.theme.file_header
        };
        spans.push(Span::styled(pad_right(&date_label, DATE_COL), date_style));

        // Perms column
        let perms_style = if self.sort_field == SortField::Extension {
            self.theme.file_header_active
        } else {
            self.theme.file_header
        };
        let perms_label = "Perms".to_string();
        spans.push(Span::styled(
            pad_right(&perms_label, PERMS_COL),
            perms_style,
        ));

        let line = Line::from(spans);
        buf.set_line(x, y, &line, width as u16);
    }

    fn build_entry_line(
        &self,
        entry: &FileEntry,
        is_selected: bool,
        is_tagged: bool,
        width: usize,
    ) -> Line<'static> {
        let name_width = width
            .saturating_sub(TAG_COL)
            .saturating_sub(SIZE_COL)
            .saturating_sub(DATE_COL)
            .saturating_sub(PERMS_COL);

        let mut spans = Vec::new();

        // Tag marker
        let tag_str = if is_tagged { "◆ " } else { "  " };
        let tag_style = if is_tagged {
            self.theme.file_tagged
        } else if is_selected {
            self.selected_style()
        } else {
            self.theme.file_file
        };
        spans.push(Span::styled(tag_str.to_string(), tag_style));

        // Name
        let name_style = if is_selected {
            self.selected_style()
        } else if entry.is_dir {
            self.theme.file_dir
        } else if entry.is_symlink {
            self.theme.file_symlink
        } else {
            self.theme.file_file
        };
        let mut display_name = entry.name.clone();
        if entry.is_dir {
            display_name.push('/');
        }
        if display_name.len() > name_width && name_width > 1 {
            display_name.truncate(name_width - 1);
            display_name.push('…');
        }
        spans.push(Span::styled(
            pad_right(&display_name, name_width),
            name_style,
        ));

        // Size
        let size_str = entry.size_display();
        let size_style = if is_selected {
            self.selected_style()
        } else {
            self.theme.file_size
        };
        spans.push(Span::styled(pad_left(&size_str, SIZE_COL), size_style));

        // Date
        let date_str = entry.date_display();
        let date_style = if is_selected {
            self.selected_style()
        } else {
            self.theme.file_date
        };
        spans.push(Span::styled(
            pad_right(&format!(" {date_str}"), DATE_COL),
            date_style,
        ));

        // Permissions
        let perms_str = entry.permissions.display();
        let perms_style = if is_selected {
            self.selected_style()
        } else {
            self.theme.file_perms
        };
        spans.push(Span::styled(
            pad_right(&format!(" {perms_str}"), PERMS_COL),
            perms_style,
        ));

        Line::from(spans)
    }

    fn selected_style(&self) -> ratatui::style::Style {
        if self.is_active {
            self.theme.file_selected
        } else {
            self.theme.file_selected_inactive
        }
    }
}

fn pad_right(s: &str, width: usize) -> String {
    if s.len() >= width {
        s[..width].to_string()
    } else {
        format!("{s}{}", " ".repeat(width - s.len()))
    }
}

fn pad_left(s: &str, width: usize) -> String {
    if s.len() >= width {
        s[..width].to_string()
    } else {
        format!("{}{s}", " ".repeat(width - s.len()))
    }
}
