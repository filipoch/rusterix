//! Keyboard and mouse handling. Maps input events onto [`AppState`] transitions.

use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

use crate::tui::filter::Filter;
use crate::tui::hex;
use crate::tui::state::{AppState, DetailTab, Focus, Overlay, PendingAction, Prompt, PromptKind};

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

    // Ctrl-d / Ctrl-u: half-page jump in the focused pane.
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('d') => {
                page(state, true, true);
                return;
            }
            KeyCode::Char('u') => {
                page(state, false, true);
                return;
            }
            _ => {}
        }
    }

    match key.code {
        KeyCode::Char('q') => state.should_quit = true,
        KeyCode::Char('p') => state.paused = !state.paused,
        KeyCode::PageDown => page(state, true, false),
        KeyCode::PageUp => page(state, false, false),
        KeyCode::Char('v') => state.detail = state.detail.next(),
        KeyCode::Char('L') => state.layout = state.layout.next(),
        KeyCode::Char(']') => state.detail_tab = state.detail_tab.next(),
        KeyCode::Char('[') => state.detail_tab = state.detail_tab.prev(),
        KeyCode::Up | KeyCode::Char('k') => move_up(state),
        KeyCode::Down | KeyCode::Char('j') => move_down(state),
        KeyCode::Tab | KeyCode::Enter => enter_detail(state),
        KeyCode::Esc => state.focus = Focus::Records,
        KeyCode::Char('G') | KeyCode::End => follow_newest(state),
        KeyCode::Char('g') | KeyCode::Home => goto_oldest(state),
        KeyCode::Char('/') => state.prompt = Some(prompt(state, PromptKind::Filter)),
        KeyCode::Char('f') => state.prompt = Some(prompt(state, PromptKind::Search)),
        KeyCode::Char(':') => state.prompt = Some(prompt(state, PromptKind::Goto)),
        KeyCode::Char('n') => state.pending_search = Some(true),
        KeyCode::Char('N') => state.pending_search = Some(false),
        KeyCode::Char('s') => state.pending_action = Some(PendingAction::SaveBlock),
        KeyCode::Char('S') => state.pending_action = Some(PendingAction::SaveVisibleBlocks),
        KeyCode::Char('e') => state.pending_action = Some(PendingAction::ExportVisible),
        KeyCode::Char('?') => state.overlay = Some(Overlay::Help),
        KeyCode::Char('E') => {
            state.detail_tab = DetailTab::Errors;
            state.focus = Focus::Detail;
        }
        KeyCode::Char('C') => {
            state.detail_tab = DetailTab::Stats;
            state.focus = Focus::Detail;
        }
        _ => {}
    }
}

/// Opens a prompt of the given kind. Filter pre-fills the current expression;
/// search and goto start empty.
fn prompt(state: &mut AppState, kind: PromptKind) -> Prompt {
    state.message = None;
    let input = match kind {
        PromptKind::Filter => state.filter.raw.clone(),
        PromptKind::Search | PromptKind::Goto => String::new(),
    };
    Prompt::new(kind, input)
}

fn handle_prompt_key(state: &mut AppState, key: KeyEvent) {
    // Any key other than Tab ends an active completion cycle.
    if !matches!(key.code, KeyCode::Tab)
        && state
            .completion
            .as_ref()
            .is_some_and(|c| c.cycle_idx.is_some())
    {
        state.completion = None;
    }

    match key.code {
        // Esc cancels. Only the filter prompt live-edits the active filter, so
        // only it needs restoring to the expression that was active when it
        // opened. Search/goto never touch the filter, so leave it untouched
        // (restoring their empty `original` would wrongly clear the filter).
        KeyCode::Esc => {
            let restore = state
                .prompt
                .as_ref()
                .filter(|p| p.kind == PromptKind::Filter)
                .map(|p| p.original.clone());
            state.prompt = None;
            state.prompt_dirty = false;
            if let Some(original) = restore {
                let _ = state.set_filter_text(&original);
            }
        }
        KeyCode::Enter => commit_prompt(state),
        // Tab / Right-at-end accept the ghost completion suffix.
        KeyCode::Tab => accept_completion(state),
        KeyCode::Up => state.history_prev(),
        KeyCode::Down => state.history_next(),
        KeyCode::Left => prompt_edit(state, |p| p.left()),
        // Right moves the cursor, or accepts the completion when at the end.
        KeyCode::Right => {
            let at_end = state
                .prompt
                .as_ref()
                .is_some_and(|p| p.cursor == p.input.chars().count());
            if at_end && state.completion.is_some() {
                accept_completion(state);
            } else {
                prompt_edit(state, |p| p.right());
            }
        }
        KeyCode::Home => prompt_edit(state, |p| p.home()),
        KeyCode::End => prompt_edit(state, |p| p.end()),
        KeyCode::Backspace => {
            prompt_edit(state, |p| p.backspace());
            state.prompt_dirty = true;
        }
        KeyCode::Delete => {
            prompt_edit(state, |p| p.delete());
            state.prompt_dirty = true;
        }
        KeyCode::Char(c) => {
            prompt_edit(state, |p| p.insert(c));
            state.prompt_dirty = true;
        }
        _ => {}
    }
}

fn prompt_edit(state: &mut AppState, f: impl FnOnce(&mut Prompt)) {
    if let Some(prompt) = state.prompt.as_mut() {
        f(prompt);
    }
}

/// Applies the next completion candidate, cycling on repeated presses.
fn accept_completion(state: &mut AppState) {
    let (start, candidate) = match state.completion.as_mut() {
        Some(comp) if !comp.matches.is_empty() => {
            let idx = match comp.cycle_idx {
                None => 0,
                Some(i) => (i + 1) % comp.matches.len(),
            };
            comp.cycle_idx = Some(idx);
            (comp.start, comp.matches[idx].clone())
        }
        _ => return,
    };
    if let Some(prompt) = state.prompt.as_mut() {
        prompt.replace_word(start, &candidate);
    }
    state.prompt_dirty = true;
}

/// Enter: act on the prompt by kind, then close it (or keep it open on error).
fn commit_prompt(state: &mut AppState) {
    let Some((kind, input)) = state.prompt.as_ref().map(|p| (p.kind, p.input.clone())) else {
        return;
    };
    match kind {
        PromptKind::Filter => match state.set_filter_text(&input) {
            Ok(()) => {
                state.remember_filter(&input);
                close_prompt(state);
                state.follow = true;
            }
            Err(err) => state.message = Some(err),
        },
        PromptKind::Search => match Filter::parse(&input) {
            Ok(filter) => {
                state.last_search = Some(filter);
                state.remember_filter(&input);
                state.pending_search = Some(true);
                close_prompt(state);
            }
            Err(err) => state.message = Some(err),
        },
        PromptKind::Goto => match input.trim().parse::<u64>() {
            Ok(idx) => {
                let found = state.goto_global(idx);
                // Close first (it clears any message), then surface the failure
                // so the "not in view" feedback survives.
                close_prompt(state);
                if !found {
                    state.message = Some(format!("record #{idx} is not in view"));
                }
            }
            Err(_) => state.message = Some(format!("invalid record number `{input}`")),
        },
    }
}

fn close_prompt(state: &mut AppState) {
    state.prompt = None;
    state.prompt_dirty = false;
    state.focus = Focus::Records;
    state.message = None;
}

fn enter_detail(state: &mut AppState) {
    state.focus = Focus::Detail;
    state.detail_tab = DetailTab::Inspect;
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
        Focus::Records => records_move(state, false),
        Focus::Detail => detail_move(state, false),
    }
}

fn move_down(state: &mut AppState) {
    match state.focus {
        Focus::Records => records_move(state, true),
        Focus::Detail => detail_move(state, true),
    }
}

/// Moves the record selection one row (independent of focus), used by both
/// keyboard and the mouse wheel.
fn records_move(state: &mut AppState, down: bool) {
    let Some(row) = state.selected_row() else {
        return;
    };
    if down {
        let last = state.visible.len().saturating_sub(1);
        if row < last {
            state.selected_global = state.visible[row + 1].global_idx;
            // Reaching the newest row re-engages follow.
            state.follow = row + 1 == last;
        }
    } else if row > 0 {
        state.selected_global = state.visible[row - 1].global_idx;
        state.follow = false;
    }
}

/// Jumps a (half-)page in the focused pane.
///
/// In the records pane that steps the row cursor. In the detail pane it scrolls
/// the Semantic view by lines rather than stepping the item cursor: an item can
/// render taller than the pane, so paging by items would skip straight past the
/// content the user is trying to read. Where that pane is not on screen — the
/// Hex-only view, the Errors and Stats tabs — there is nothing to scroll, so
/// paging keeps stepping the item cursor as it always did.
fn page(state: &mut AppState, down: bool, half: bool) {
    let scrolls_semantic = state.focus == Focus::Detail && state.semantic_pane_visible();
    let pane_h = match state.focus {
        Focus::Records => state.records_area.get().height.saturating_sub(3) as usize,
        // A page is however much the pane being moved can show at once: the
        // Semantic pane's own inner height when scrolling it, and the detail
        // area otherwise, since that is where the items are listed.
        Focus::Detail if scrolls_semantic => {
            state.semantic_area.get().height.saturating_sub(2) as usize
        }
        Focus::Detail => state.detail_area.get().height.saturating_sub(2) as usize,
    };
    let mut steps = pane_h.max(1);
    if half {
        steps = (steps / 2).max(1);
    }
    if scrolls_semantic {
        semantic_scroll(state, down, steps);
        return;
    }
    for _ in 0..steps {
        match state.focus {
            Focus::Records => records_move(state, down),
            Focus::Detail => detail_move(state, down),
        }
    }
}

/// Moves the item cursor within the selected record. The semantic pane's scroll
/// is anchored to the selection, so moving the cursor drops it and the new item
/// is read from its top.
fn detail_move(state: &mut AppState, down: bool) {
    if down {
        let item_count = state.selected_handle().map_or(0, |h| h.meta().items.len());
        if state.selected_item + 1 < item_count {
            state.selected_item += 1;
        }
    } else {
        state.selected_item = state.selected_item.saturating_sub(1);
    }
}

/// Scrolls the semantic pane by `lines`, clamped to the content drawn last
/// frame so it cannot run past the end.
fn semantic_scroll(state: &mut AppState, down: bool, lines: usize) {
    // Start from where the pane actually sits, which is the auto-scroll until
    // the user has taken it over — so the first notch continues the view rather
    // than jumping back to the top.
    let current = state.semantic_scroll.get();
    let inner = state.semantic_area.get().height.saturating_sub(2) as usize;
    let max_scroll = state.semantic_total_lines.get().saturating_sub(inner);
    state.semantic_scroll_anchor = Some((state.selected_global, state.selected_item));
    state.semantic_scroll_override = if down {
        current.saturating_add(lines).min(max_scroll)
    } else {
        current.saturating_sub(lines)
    };
}

/// Lines moved per wheel notch in the semantic pane.
const WHEEL_LINES: usize = 3;

/// Applies one mouse event: wheel scrolls the pane under the cursor; left-click
/// focuses a pane and selects the clicked record row.
pub fn handle_mouse(state: &mut AppState, mouse: MouseEvent) {
    if state.prompt.is_some() || state.overlay.is_some() {
        return;
    }
    let (col, row) = (mouse.column, mouse.row);
    let in_records = contains(state.records_area.get(), col, row);
    let in_detail = contains(state.detail_area.get(), col, row);

    // The semantic view is the one pane whose content routinely overflows, so
    // pointing at it scrolls its lines; elsewhere in the detail area the wheel
    // keeps stepping the item cursor.
    let in_semantic = contains(state.semantic_area.get(), col, row);

    match mouse.kind {
        MouseEventKind::ScrollDown => {
            if in_semantic {
                semantic_scroll(state, true, WHEEL_LINES);
            } else if in_detail {
                detail_move(state, true);
            } else if in_records {
                records_move(state, true);
            }
        }
        MouseEventKind::ScrollUp => {
            if in_semantic {
                semantic_scroll(state, false, WHEEL_LINES);
            } else if in_detail {
                detail_move(state, false);
            } else if in_records {
                records_move(state, false);
            }
        }
        MouseEventKind::Down(MouseButton::Left) => {
            if on_records_scrollbar(state, col, row) {
                scrollbar_jump(state, row);
            } else if in_records {
                click_record(state, row);
            } else if on_semantic_scrollbar(state, col, row) {
                semantic_scrollbar_jump(state, row);
            } else if in_semantic {
                click_semantic(state, row);
            } else if contains(state.hex_area.get(), col, row) {
                click_hex(state, col, row);
            } else if in_detail {
                state.focus = Focus::Detail;
            }
        }
        // Dragging on either scrollbar scrubs it.
        MouseEventKind::Drag(MouseButton::Left) if on_records_scrollbar(state, col, row) => {
            scrollbar_jump(state, row);
        }
        MouseEventKind::Drag(MouseButton::Left) if on_semantic_scrollbar(state, col, row) => {
            semantic_scrollbar_jump(state, row);
        }
        _ => {}
    }
}

/// Whether (col,row) is on the semantic pane's scrollbar (drawn only when the
/// tree overflows the pane).
fn on_semantic_scrollbar(state: &AppState, col: u16, row: u16) -> bool {
    let area = state.semantic_area.get();
    let view_h = area.height.saturating_sub(2) as usize;
    if state.semantic_total_lines.get() <= view_h || area.width == 0 {
        return false;
    }
    let track_top = area.y + 1;
    let track_bottom = area.y + area.height.saturating_sub(1);
    col == area.x + area.width - 1 && row >= track_top && row < track_bottom
}

/// Scrolls the semantic pane proportionally to a scrollbar position.
fn semantic_scrollbar_jump(state: &mut AppState, row: u16) {
    let area = state.semantic_area.get();
    let view_h = area.height.saturating_sub(2) as usize;
    let max_offset = state.semantic_total_lines.get().saturating_sub(view_h);
    if max_offset == 0 {
        return;
    }
    let track_top = area.y + 1;
    let track_h = area.height.saturating_sub(2).max(1);
    let rel = row.saturating_sub(track_top).min(track_h - 1) as f64;
    let frac = rel / (track_h - 1).max(1) as f64;
    state.focus = Focus::Detail;
    state.semantic_scroll_anchor = Some((state.selected_global, state.selected_item));
    state.semantic_scroll_override = (max_offset as f64 * frac).round() as usize;
}

/// Whether (col,row) is on the records scrollbar (rightmost column, when shown).
fn on_records_scrollbar(state: &AppState, col: u16, row: u16) -> bool {
    let area = state.records_area.get();
    let view_h = area.height.saturating_sub(3) as usize;
    if state.visible.len() <= view_h || area.width == 0 {
        return false; // no scrollbar drawn
    }
    let track_top = area.y + 1;
    let track_bottom = area.y + area.height.saturating_sub(1);
    col == area.x + area.width - 1 && row >= track_top && row < track_bottom
}

/// Jumps the record selection proportionally to a scrollbar position.
fn scrollbar_jump(state: &mut AppState, row: u16) {
    let total = state.visible.len();
    if total == 0 {
        return;
    }
    let area = state.records_area.get();
    let track_top = area.y + 1;
    let track_h = area.height.saturating_sub(2).max(1);
    let rel = row.saturating_sub(track_top).min(track_h - 1) as f64;
    let frac = rel / (track_h - 1).max(1) as f64;
    let target = ((total - 1) as f64 * frac).round() as usize;
    state.selected_global = state.visible[target].global_idx;
    state.focus = Focus::Records;
    state.follow = target == total - 1;
}

/// Selects the item whose byte was clicked in the hex pane, focusing Detail.
fn click_hex(state: &mut AppState, col: u16, row: u16) {
    state.focus = Focus::Detail;
    let area = state.hex_area.get();
    let (row_start, col_start) = (area.y + 1, area.x + 1);
    if row < row_start || col < col_start {
        return;
    }
    let line = (row - row_start) as usize;
    let col_in = (col - col_start) as usize;
    if col_in < hex::ROW_PREFIX {
        return;
    }
    let byte_in_row = (col_in - hex::ROW_PREFIX) / hex::BYTE_STRIDE;
    if byte_in_row >= hex::BYTES_PER_ROW {
        return; // clicked in the ascii gutter
    }
    let offset = state.hex_start.get() + line * hex::BYTES_PER_ROW + byte_in_row;
    let idx = state.selected_handle().and_then(|h| {
        h.meta().items.iter().position(|i| {
            let s = i.off as usize;
            offset >= s && offset < s + i.len as usize
        })
    });
    if let Some(idx) = idx {
        state.selected_item = idx;
    }
}

/// Selects the item (FRN) under `row` in the semantic pane and focuses Detail.
fn click_semantic(state: &mut AppState, row: u16) {
    state.focus = Focus::Detail;
    let area = state.semantic_area.get();
    let content_start = area.y + 1; // skip the top border
    if row < content_start {
        return;
    }
    let line = state.semantic_scroll.get() + (row - content_start) as usize;
    if let Some(Some(item)) = state.semantic_line_items.borrow().get(line).copied() {
        state.selected_item = item;
    }
}

/// Selects the record row under `row` (screen coordinate) and focuses Records.
fn click_record(state: &mut AppState, row: u16) {
    let area = state.records_area.get();
    // Data starts after the top border (1) and the header (1).
    let data_start = area.y + 2;
    if row < data_start {
        return;
    }
    let target = state.records_offset.get() + (row - data_start) as usize;
    if target < state.visible.len() {
        let global = state.visible[target].global_idx;
        // Clicking the already-selected row (while Records is focused) dives in.
        if state.focus == Focus::Records && state.selected_global == global {
            state.focus = Focus::Detail;
            state.detail_tab = DetailTab::Inspect;
            state.selected_item = 0;
        } else {
            state.selected_global = global;
            state.focus = Focus::Records;
            state.follow = target == state.visible.len() - 1;
        }
    }
}

fn contains(rect: Rect, col: u16, row: u16) -> bool {
    col >= rect.x && col < rect.x + rect.width && row >= rect.y && row < rect.y + rect.height
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pane 10 rows tall (8 usable) showing 40 lines of content.
    fn state_with_semantic_pane() -> AppState {
        let mut state = AppState::new("test".to_string(), 100, None);
        state.focus = Focus::Detail;
        state.semantic_area.set(Rect {
            x: 0,
            y: 0,
            width: 40,
            height: 10,
        });
        state.semantic_total_lines.set(40);
        state
    }

    /// A repetitive item can render far taller than the pane, so its trailing
    /// elements are only reachable if the pane scrolls by lines.
    #[test]
    fn semantic_pane_scrolls_by_lines_and_stops_at_the_content_end() {
        let mut state = state_with_semantic_pane();
        assert_eq!(
            state.semantic_user_scroll(),
            None,
            "auto-scroll is in charge"
        );

        semantic_scroll(&mut state, true, 5);
        assert_eq!(state.semantic_user_scroll(), Some(5));

        // 40 lines in an 8-row viewport bottoms out at line 32.
        semantic_scroll(&mut state, true, 1000);
        assert_eq!(state.semantic_user_scroll(), Some(32));

        // Scrolling continues from where the pane sits, which the draw records.
        state.semantic_scroll.set(32);
        semantic_scroll(&mut state, false, 10);
        assert_eq!(state.semantic_user_scroll(), Some(22));

        state.semantic_scroll.set(22);
        semantic_scroll(&mut state, false, 1000);
        assert_eq!(state.semantic_user_scroll(), Some(0));
    }

    /// The scroll belongs to one selection. Moving the item cursor or the record
    /// changes what the pane shows, so carrying it over would land the view at an
    /// arbitrary point in unrelated content.
    #[test]
    fn semantic_scroll_is_dropped_when_the_selection_moves() {
        let mut state = state_with_semantic_pane();
        semantic_scroll(&mut state, true, 12);
        assert_eq!(state.semantic_user_scroll(), Some(12));

        state.selected_item += 1;
        assert_eq!(
            state.semantic_user_scroll(),
            None,
            "the new item is read from its top"
        );

        // Nor does it come back when a later scroll is followed by a record move.
        semantic_scroll(&mut state, true, 4);
        assert!(state.semantic_user_scroll().is_some());
        state.selected_global += 1;
        assert_eq!(state.semantic_user_scroll(), None);
    }

    /// Paging in the detail pane scrolls the view; an item taller than the pane
    /// would otherwise be paged straight past.
    #[test]
    fn paging_the_detail_pane_scrolls_lines_rather_than_items() {
        let mut state = state_with_semantic_pane();
        let before = state.selected_item;

        page(&mut state, true, false);
        assert_eq!(
            state.selected_item, before,
            "paging must not move the cursor"
        );
        assert_eq!(
            state.semantic_user_scroll(),
            Some(8),
            "one full pane of lines"
        );

        state.semantic_scroll.set(8);
        page(&mut state, true, true);
        assert_eq!(
            state.semantic_user_scroll(),
            Some(12),
            "half a pane further"
        );
    }

    /// The scrollbar is an absolute control: dragging it to the top must show
    /// line zero and to the bottom the last screenful, whatever the auto-scroll
    /// would have picked.
    #[test]
    fn dragging_the_semantic_scrollbar_positions_the_view_absolutely() {
        let mut state = state_with_semantic_pane();
        // Rightmost column of a 40-wide pane, rows 1..9 are the track.
        assert!(on_semantic_scrollbar(&state, 39, 1));
        assert!(!on_semantic_scrollbar(&state, 38, 1));

        semantic_scrollbar_jump(&mut state, 1);
        assert_eq!(state.semantic_user_scroll(), Some(0), "top of the track");

        semantic_scrollbar_jump(&mut state, 9);
        assert_eq!(
            state.semantic_user_scroll(),
            Some(32),
            "bottom of the track"
        );
    }

    /// No scrollbar is drawn when everything fits, so nothing there is clickable.
    #[test]
    fn semantic_scrollbar_is_absent_when_the_content_fits() {
        let state = state_with_semantic_pane();
        state.semantic_total_lines.set(4);
        assert!(!on_semantic_scrollbar(&state, 39, 1));
    }
}
