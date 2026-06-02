//! Keyboard handling. Maps key events onto [`AppState`] transitions.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::tui::state::{AppState, Focus};

/// Applies one key press to the state.
pub fn handle_key(state: &mut AppState, key: KeyEvent) {
    state.message = None;
    match key.code {
        KeyCode::Char('q') => state.should_quit = true,
        KeyCode::Char('p') => {
            state.paused = !state.paused;
        }
        KeyCode::Char('v') => state.detail = state.detail.next(),
        KeyCode::Char('L') => state.layout = state.layout.next(),
        KeyCode::Up | KeyCode::Char('k') => move_up(state),
        KeyCode::Down | KeyCode::Char('j') => move_down(state),
        KeyCode::Tab | KeyCode::Enter => enter_detail(state),
        KeyCode::Esc => state.focus = Focus::Records,
        KeyCode::Char('G') | KeyCode::End => follow_newest(state),
        KeyCode::Char('g') | KeyCode::Home => goto_oldest(state),
        KeyCode::Char('?') => {
            state.message = Some("help overlay arrives in a later milestone".into());
        }
        KeyCode::Char('/') => {
            state.message = Some("filter prompt arrives in milestone 7".into());
        }
        _ => {}
    }
}

fn enter_detail(state: &mut AppState) {
    state.focus = Focus::Detail;
    state.selected_item = 0;
}

fn follow_newest(state: &mut AppState) {
    state.follow = true;
    state.focus = Focus::Records;
    if let Some(last) = state.records.back() {
        state.selected_global = last.global_idx;
    }
}

fn goto_oldest(state: &mut AppState) {
    state.follow = false;
    if let Some(first) = state.records.front() {
        state.selected_global = first.global_idx;
    }
}

fn move_up(state: &mut AppState) {
    match state.focus {
        Focus::Records => {
            if let Some(row) = state.selected_row()
                && row > 0
            {
                state.selected_global = state.records[row - 1].global_idx;
                state.follow = false;
            }
        }
        Focus::Detail => {
            state.selected_item = state.selected_item.saturating_sub(1);
        }
    }
}

fn move_down(state: &mut AppState) {
    match state.focus {
        Focus::Records => {
            if let Some(row) = state.selected_row() {
                let last = state.records.len().saturating_sub(1);
                if row < last {
                    state.selected_global = state.records[row + 1].global_idx;
                    // Reaching the newest row re-engages follow.
                    state.follow = row + 1 == last;
                }
            }
        }
        Focus::Detail => {
            let item_count = state.selected_handle().map_or(0, |h| h.meta().items.len());
            if state.selected_item + 1 < item_count {
                state.selected_item += 1;
            }
        }
    }
}
