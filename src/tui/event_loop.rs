use crate::config::SortField;
use crate::core::fs::branch;
use crate::core::fs::walker::{self, WalkerMsg};
use crate::core::tree::ToggleResult;
use crate::tui::action::UiAction;
use crate::tui::event::Event;
use crate::tui::input;
use crate::tui::render;
use crate::tui::state::{AppState, Panel};
use crate::tui::theme::Theme;
use crossbeam_channel::{Receiver, Sender};
use crossterm::event::{Event as CEvent, KeyEventKind};
use ratatui::Terminal;
use std::collections::HashSet;

/// Bundles the channel senders needed by the event loop
pub struct Channels {
    pub walker_tx: Sender<WalkerMsg>,
    pub event_tx: Sender<Event>,
}

pub fn run<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    state: &mut AppState,
    event_rx: Receiver<Event>,
    channels: Channels,
) -> crate::error::Result<()> {
    let theme = Theme::from_choice(state.config.theme);

    // Initial load: expand root directory
    let root_id = state.tree.root;
    let root_path = state.tree.full_path(root_id);
    let mut visited = HashSet::new();
    let entries = crate::core::fs::read_dir_entries(
        &root_path,
        state.config.display.show_hidden,
        &mut visited,
    );
    state.tree.set_children(root_id, entries);

    // Populate initial file list
    state.update_file_list();

    // Initial render
    terminal.draw(|f| render::render(f, state, &theme))?;

    while let Ok(event) = event_rx.recv() {
        let mut needs_render = true;

        match event {
            Event::Terminal(CEvent::Resize(cols, rows)) => {
                state.set_terminal_size(cols, rows);
            }
            Event::Terminal(CEvent::Key(key)) => {
                if key.kind == KeyEventKind::Press {
                    let action = input::handle_key_event(key, state.active_panel);
                    process_action(state, action, &channels);
                } else {
                    needs_render = false;
                }
            }
            Event::Terminal(CEvent::Mouse(mouse)) => {
                let action = input::handle_mouse_event(mouse, &state.layout_geo, state.layout_mode);
                process_action(state, action, &channels);
            }
            Event::Terminal(_) => {
                needs_render = false;
            }
            Event::Walker(msg) => {
                process_walker_msg(state, msg);
            }
            Event::FsChange { paths } => {
                process_fs_change(state, &paths, &channels);
            }
            Event::BranchResult { path, stats } => {
                if state.branch_pending.as_ref() == Some(&path) {
                    state.branch_pending = None;
                }
                state.branch_stats.insert(path, stats);
            }
            Event::Tick => {
                needs_render = false;
            }
        }

        if state.should_quit {
            break;
        }

        if needs_render {
            terminal.draw(|f| render::render(f, state, &theme))?;
        }
    }

    Ok(())
}

fn process_action(state: &mut AppState, action: UiAction, channels: &Channels) {
    match action {
        UiAction::Quit => state.should_quit = true,

        // Tree navigation
        UiAction::TreeUp => state.cursor_up(),
        UiAction::TreeDown => state.cursor_down(),
        UiAction::TreeHome => state.cursor_home(),
        UiAction::TreeEnd => state.cursor_end(),
        UiAction::TreePageUp => state.page_up(),
        UiAction::TreePageDown => state.page_down(),
        UiAction::TreeToggle => {
            if let Some(id) = state.selected_id()
                && state.tree.toggle(id) == ToggleResult::NeedsLoad
            {
                load_dir(state, id, &channels.walker_tx);
            }
        }
        UiAction::TreeExpand => {
            if let Some(id) = state.selected_id() {
                let node_state = state.tree.get(id).map(|n| n.state);
                match node_state {
                    Some(crate::core::tree::node::NodeState::Unexpanded) => {
                        load_dir(state, id, &channels.walker_tx);
                    }
                    Some(crate::core::tree::node::NodeState::Collapsed) => {
                        state.tree.expand(id);
                    }
                    _ => {}
                }
            }
        }
        UiAction::TreeCollapse => {
            if let Some(id) = state.selected_id() {
                let is_expanded = state.tree.get(id).map(|n| n.is_expanded()).unwrap_or(false);
                if is_expanded {
                    state.tree.collapse(id);
                } else {
                    // Go to parent
                    if let Some(parent) = state.tree.parent(id) {
                        let visible = state.active_visible_nodes();
                        if let Some(pos) = visible.iter().position(|v| v.id == parent) {
                            state.cursor = pos;
                            state.selected = Some(parent);
                            state.update_file_list();
                        }
                    }
                }
            }
        }
        UiAction::TreeClick { row } => {
            state.click_row(row);
            // Also switch focus to tree panel on click
            state.active_panel = Panel::Tree;
        }
        UiAction::TreeScroll { delta } => state.scroll(delta),

        // Panel switching
        UiAction::SwitchPanel => {
            state.active_panel = match state.active_panel {
                Panel::Tree => Panel::FileList,
                Panel::FileList => Panel::Tree,
            };
        }

        // File panel navigation
        UiAction::FileUp => state.file_cursor_up(),
        UiAction::FileDown => state.file_cursor_down(),
        UiAction::FileHome => state.file_cursor_home(),
        UiAction::FileEnd => state.file_cursor_end(),
        UiAction::FilePageUp => state.file_page_up(),
        UiAction::FilePageDown => state.file_page_down(),
        UiAction::FileClick { row } => {
            state.file_click_row(row);
            state.active_panel = Panel::FileList;
        }
        UiAction::FileScroll { delta } => state.file_scroll(delta),

        // Sorting
        UiAction::SortByName => {
            state.sort_field = SortField::Name;
            state.sort_file_entries();
        }
        UiAction::SortBySize => {
            state.sort_field = SortField::Size;
            state.sort_file_entries();
        }
        UiAction::SortByDate => {
            state.sort_field = SortField::Date;
            state.sort_file_entries();
        }
        UiAction::SortByExtension => {
            state.sort_field = SortField::Extension;
            state.sort_file_entries();
        }
        UiAction::ToggleSortDirection => {
            state.sort_ascending = !state.sort_ascending;
            state.sort_file_entries();
        }
        UiAction::ToggleDirsFirst => {
            state.sort_dirs_first = !state.sort_dirs_first;
            state.sort_file_entries();
        }

        // Tagging
        UiAction::TagCurrent => state.toggle_tag_current(),
        UiAction::TagAll => state.tag_all(),
        UiAction::UntagAll => state.untag_all(),
        UiAction::InvertTags => state.invert_tags(),

        // Log branch
        UiAction::LogBranch => {
            if let Some(id) = state.selected_id() {
                let node = state.tree.get(id);
                if node.is_some_and(|n| n.is_dir()) {
                    let path = state.tree.full_path(id);
                    if !state.branch_stats.contains_key(&path)
                        && state.branch_pending.as_ref() != Some(&path)
                    {
                        state.branch_pending = Some(path.clone());
                        branch::spawn_branch_stats(path, channels.event_tx.clone());
                    }
                }
            }
        }

        // Refresh
        UiAction::Refresh => {
            state.refresh_file_list();
        }

        // Toggle hidden
        UiAction::ToggleHidden => {
            state.config.display.show_hidden = !state.config.display.show_hidden;
            let root_id = state.tree.root;
            load_dir(state, root_id, &channels.walker_tx);
            state.refresh_file_list();
        }

        // Toggle layout mode
        UiAction::ToggleLayout => {
            state.toggle_layout();
        }

        UiAction::None => {}
    }
}

fn load_dir(
    state: &mut AppState,
    node_id: crate::core::tree::node::NodeId,
    walker_tx: &Sender<WalkerMsg>,
) {
    let path = state.tree.full_path(node_id);
    walker::spawn_read_dir(
        path,
        node_id,
        state.config.display.show_hidden,
        walker_tx.clone(),
    );
}

fn process_walker_msg(state: &mut AppState, msg: WalkerMsg) {
    match msg {
        WalkerMsg::DirLoaded { parent_id, entries } => {
            state.tree.set_children(parent_id, entries);
            // Refresh file list if the loaded dir is the current dir
            if let Some(ref current_dir) = state.current_dir {
                let loaded_path = state.tree.full_path(parent_id);
                if &loaded_path == current_dir {
                    state.refresh_file_list();
                }
            }
        }
        WalkerMsg::DirError {
            parent_id,
            path: _,
            error,
        } => {
            if let Some(node) = state.tree.get_mut(parent_id) {
                node.error = Some(error);
            }
        }
    }
}

fn process_fs_change(state: &mut AppState, paths: &[std::path::PathBuf], channels: &Channels) {
    // Collect parent dirs of changed paths
    let mut affected_dirs: HashSet<std::path::PathBuf> = HashSet::new();
    for path in paths {
        if let Some(parent) = path.parent() {
            affected_dirs.insert(parent.to_path_buf());
        }
    }

    // Reload any expanded tree nodes whose directory was affected
    for dir in &affected_dirs {
        if let Some(node_id) = state.tree.lookup_path(dir) {
            let is_expanded = state.tree.get(node_id).is_some_and(|n| n.is_expanded());
            if is_expanded {
                load_dir(state, node_id, &channels.walker_tx);
            }
        }
    }

    // Refresh file list if current_dir is affected
    if let Some(ref current_dir) = state.current_dir
        && affected_dirs.contains(current_dir)
    {
        state.refresh_file_list();
    }
}
