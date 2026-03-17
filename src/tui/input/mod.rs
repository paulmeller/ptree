use crate::config::LayoutMode;
use crate::tui::action::UiAction;
use crate::tui::state::{LayoutGeometry, Panel};
use crossterm::event::{
    Event as CEvent, KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind,
};

/// Map a key event to a UI action, depending on which panel is active
pub fn handle_key_event(key: KeyEvent, panel: Panel) -> UiAction {
    // Global keys (independent of panel)
    match (key.modifiers, key.code) {
        (KeyModifiers::CONTROL, KeyCode::Char('c')) => return UiAction::Quit,
        (KeyModifiers::NONE, KeyCode::Char('q')) => return UiAction::Quit,
        (KeyModifiers::NONE, KeyCode::Tab) => return UiAction::SwitchPanel,
        (KeyModifiers::NONE, KeyCode::Char('.')) => return UiAction::ToggleHidden,
        (KeyModifiers::NONE, KeyCode::F(2)) => return UiAction::ToggleLayout,
        (KeyModifiers::NONE, KeyCode::F(3)) => return UiAction::ToggleAgent,
        _ => {}
    }

    match panel {
        Panel::Tree => handle_tree_key(key),
        Panel::FileList => handle_file_key(key),
        Panel::Agent => handle_agent_key(key),
    }
}

fn handle_tree_key(key: KeyEvent) -> UiAction {
    match (key.modifiers, key.code) {
        (KeyModifiers::NONE, KeyCode::Up) | (KeyModifiers::NONE, KeyCode::Char('k')) => {
            UiAction::TreeUp
        }
        (KeyModifiers::NONE, KeyCode::Down) | (KeyModifiers::NONE, KeyCode::Char('j')) => {
            UiAction::TreeDown
        }
        (KeyModifiers::NONE, KeyCode::Enter) | (KeyModifiers::NONE, KeyCode::Char(' ')) => {
            UiAction::TreeToggle
        }
        (KeyModifiers::NONE, KeyCode::Right) | (KeyModifiers::NONE, KeyCode::Char('l')) => {
            UiAction::TreeExpand
        }
        (KeyModifiers::NONE, KeyCode::Left) | (KeyModifiers::NONE, KeyCode::Char('h')) => {
            UiAction::TreeCollapse
        }
        (KeyModifiers::NONE, KeyCode::Home) => UiAction::TreeHome,
        (KeyModifiers::NONE, KeyCode::End) => UiAction::TreeEnd,
        (KeyModifiers::NONE, KeyCode::PageUp) => UiAction::TreePageUp,
        (KeyModifiers::NONE, KeyCode::PageDown) => UiAction::TreePageDown,
        (KeyModifiers::NONE, KeyCode::Char('*')) => UiAction::LogBranch,
        _ => UiAction::None,
    }
}

fn handle_file_key(key: KeyEvent) -> UiAction {
    match (key.modifiers, key.code) {
        (KeyModifiers::NONE, KeyCode::Up) | (KeyModifiers::NONE, KeyCode::Char('k')) => {
            UiAction::FileUp
        }
        (KeyModifiers::NONE, KeyCode::Down) | (KeyModifiers::NONE, KeyCode::Char('j')) => {
            UiAction::FileDown
        }
        (KeyModifiers::NONE, KeyCode::Home) => UiAction::FileHome,
        (KeyModifiers::NONE, KeyCode::End) => UiAction::FileEnd,
        (KeyModifiers::NONE, KeyCode::PageUp) => UiAction::FilePageUp,
        (KeyModifiers::NONE, KeyCode::PageDown) => UiAction::FilePageDown,
        (KeyModifiers::NONE, KeyCode::Char(' ')) => UiAction::TagCurrent,
        (KeyModifiers::NONE, KeyCode::Enter) => UiAction::None, // no-op for now
        (KeyModifiers::NONE, KeyCode::Left) | (KeyModifiers::NONE, KeyCode::Right) => {
            UiAction::SwitchPanel
        }

        // Sorting keys
        (KeyModifiers::NONE, KeyCode::F(5)) => UiAction::SortByName,
        (KeyModifiers::NONE, KeyCode::F(6)) => UiAction::SortBySize,
        (KeyModifiers::NONE, KeyCode::F(7)) => UiAction::SortByDate,
        (KeyModifiers::NONE, KeyCode::F(8)) => UiAction::SortByExtension,
        (KeyModifiers::NONE, KeyCode::Char('r')) => UiAction::ToggleSortDirection,
        (KeyModifiers::SHIFT, KeyCode::Char('D')) => UiAction::ToggleDirsFirst,

        // Tagging keys
        (KeyModifiers::SHIFT, KeyCode::Char('T')) => UiAction::TagAll,
        (KeyModifiers::SHIFT, KeyCode::Char('U')) => UiAction::UntagAll,
        (KeyModifiers::CONTROL, KeyCode::Char('i')) => UiAction::InvertTags,

        _ => UiAction::None,
    }
}

fn handle_agent_key(key: KeyEvent) -> UiAction {
    match (key.modifiers, key.code) {
        // Escape returns focus to tree panel (agent keeps running)
        (KeyModifiers::NONE, KeyCode::Esc) => UiAction::SwitchPanel,
        // All other keys are forwarded to the agent PTY
        _ => UiAction::AgentInput { key },
    }
}

pub fn handle_mouse_event(
    mouse: MouseEvent,
    layout_geo: &LayoutGeometry,
    layout_mode: LayoutMode,
) -> UiAction {
    match layout_mode {
        LayoutMode::Classic => handle_mouse_classic(mouse, layout_geo),
        LayoutMode::Modern => handle_mouse_modern(mouse, layout_geo.tree_panel_width),
    }
}

fn handle_mouse_modern(mouse: MouseEvent, tree_panel_width: u16) -> UiAction {
    match mouse.kind {
        MouseEventKind::Down(crossterm::event::MouseButton::Left) => {
            // Title bar is row 0, tree starts at row 1
            if mouse.row < 1 {
                return UiAction::None;
            }
            let row = mouse.row - 1;
            if mouse.column < tree_panel_width {
                UiAction::TreeClick { row }
            } else {
                UiAction::FileClick { row }
            }
        }
        MouseEventKind::ScrollUp => {
            if mouse.column < tree_panel_width {
                UiAction::TreeScroll { delta: -3 }
            } else {
                UiAction::FileScroll { delta: -3 }
            }
        }
        MouseEventKind::ScrollDown => {
            if mouse.column < tree_panel_width {
                UiAction::TreeScroll { delta: 3 }
            } else {
                UiAction::FileScroll { delta: 3 }
            }
        }
        _ => UiAction::None,
    }
}

fn handle_mouse_classic(mouse: MouseEvent, layout_geo: &LayoutGeometry) -> UiAction {
    let title_row = 0;
    let upper_bottom = layout_geo.upper_zone_bottom;
    let tree_width = layout_geo.tree_panel_width;

    match mouse.kind {
        MouseEventKind::Down(crossterm::event::MouseButton::Left) => {
            if mouse.row <= title_row {
                return UiAction::None;
            }
            if mouse.row < upper_bottom && mouse.column < tree_width {
                // Tree panel click
                let row = mouse.row - 1; // -1 for title bar
                UiAction::TreeClick { row }
            } else if mouse.row < upper_bottom {
                // Stats panel - non-interactive
                UiAction::None
            } else if mouse.row == upper_bottom {
                // Separator line
                UiAction::None
            } else {
                // File list area - row relative to file list start
                let file_start = upper_bottom + 1;
                let row = mouse.row.saturating_sub(file_start);
                UiAction::FileClick { row }
            }
        }
        MouseEventKind::ScrollUp => {
            if mouse.row < upper_bottom && mouse.column < tree_width {
                UiAction::TreeScroll { delta: -3 }
            } else if mouse.row > upper_bottom {
                UiAction::FileScroll { delta: -3 }
            } else {
                UiAction::None
            }
        }
        MouseEventKind::ScrollDown => {
            if mouse.row < upper_bottom && mouse.column < tree_width {
                UiAction::TreeScroll { delta: 3 }
            } else if mouse.row > upper_bottom {
                UiAction::FileScroll { delta: 3 }
            } else {
                UiAction::None
            }
        }
        _ => UiAction::None,
    }
}

pub fn map_event(
    event: CEvent,
    panel: Panel,
    layout_geo: &LayoutGeometry,
    layout_mode: LayoutMode,
) -> UiAction {
    match event {
        CEvent::Key(key) => handle_key_event(key, panel),
        CEvent::Mouse(mouse) => handle_mouse_event(mouse, layout_geo, layout_mode),
        _ => UiAction::None,
    }
}
