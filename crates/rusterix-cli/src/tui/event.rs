//! Keyboard handling. Maps key events onto [`AppState`] transitions.

use ratatui::crossterm::event::{KeyCode, KeyEvent};

use crate::tui::filter::Filter;
use crate::tui::state::{AppState, Focus, Overlay, PendingAction, Prompt};

/// Applies one key press to the state.
pub fn handle_key(state: &mut AppState, key: KeyEvent) {
    // While a prompt is open, keystrokes edit it.
    if state.prompt.is_some() {
        handle_prompt_key(state, key);
        return;
    }

    // A modal overlay captures input: quit still works, anything else dismisses.
    if state.overlay.is_some() {
        if matches!(key.code, KeyCode::Char('q')) {
            state.should_quit = true;
        } else {
            state.overlay = None;
        }
        return;
    }

    state.message = None;
    match key.code {
        KeyCode::Char('q') => state.should_quit = true,
        KeyCode::Char('p') => state.paused = !state.paused,
        KeyCode::Char('v') => state.detail = state.detail.next(),
        KeyCode::Char('L') => state.layout = state.layout.next(),
        KeyCode::Up | KeyCode::Char('k') => move_up(state),
        KeyCode::Down | KeyCode::Char('j') => move_down(state),
        KeyCode::Tab | KeyCode::Enter => enter_detail(state),
        KeyCode::Esc => state.focus = Focus::Records,
        KeyCode::Char('G') | KeyCode::End => follow_newest(state),
        KeyCode::Char('g') | KeyCode::Home => goto_oldest(state),
        KeyCode::Char('/') => open_filter_prompt(state),
        KeyCode::Char('s') => state.pending_action = Some(PendingAction::SaveBlock),
        KeyCode::Char('e') => state.pending_action = Some(PendingAction::ExportVisible),
        KeyCode::Char('?') => state.overlay = Some(Overlay::Help),
        KeyCode::Char('E') => state.overlay = Some(Overlay::Errors),
        _ => {}
    }
}

fn open_filter_prompt(state: &mut AppState) {
    state.message = None;
    state.prompt = Some(Prompt {
        label: "filter",
        input: state.filter.raw.clone(),
    });
}

fn handle_prompt_key(state: &mut AppState, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            state.prompt = None;
        }
        KeyCode::Enter => apply_prompt(state),
        KeyCode::Backspace => {
            if let Some(prompt) = state.prompt.as_mut() {
                prompt.input.pop();
            }
        }
        KeyCode::Char(c) => {
            if let Some(prompt) = state.prompt.as_mut() {
                prompt.input.push(c);
            }
        }
        _ => {}
    }
}

fn apply_prompt(state: &mut AppState) {
    let Some(prompt) = state.prompt.as_ref() else {
        return;
    };
    match Filter::parse(&prompt.input) {
        Ok(filter) => {
            state.filter = filter;
            state.prompt = None;
            state.refilter_needed = true;
            // Show results from the newest match.
            state.follow = true;
            state.focus = Focus::Records;
            state.message = None;
        }
        // Keep the prompt open on error so the user can fix it.
        Err(err) => state.message = Some(err),
    }
}

fn enter_detail(state: &mut AppState) {
    state.focus = Focus::Detail;
    state.selected_item = 0;
}

fn follow_newest(state: &mut AppState) {
    state.follow = true;
    state.focus = Focus::Records;
    if let Some(last) = state.visible.last() {
        state.selected_global = last.global_idx;
    }
}

fn goto_oldest(state: &mut AppState) {
    state.follow = false;
    if let Some(first) = state.visible.first() {
        state.selected_global = first.global_idx;
    }
}

fn move_up(state: &mut AppState) {
    match state.focus {
        Focus::Records => {
            if let Some(row) = state.selected_row()
                && row > 0
            {
                state.selected_global = state.visible[row - 1].global_idx;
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
                let last = state.visible.len().saturating_sub(1);
                if row < last {
                    state.selected_global = state.visible[row + 1].global_idx;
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
