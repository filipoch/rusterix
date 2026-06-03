//! Terminal lifecycle and the event loop.

use std::io;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};

use crate::tui::event::handle_key;
use crate::tui::live::{IngestMsg, LiveSource};
use crate::tui::semantic::SemanticEngine;
use crate::tui::state::{AppState, PendingAction};
use crate::tui::{export, ui};

/// Runs the TUI to completion, restoring the terminal on exit.
///
/// `live` is `Some` in UDP mode; dropping it (on return) stops the reader.
pub fn run(
    mut state: AppState,
    engine: Option<SemanticEngine>,
    live: Option<LiveSource>,
) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run_loop(&mut terminal, &mut state, engine.as_ref(), live.as_ref());
    ratatui::restore();
    result
}

fn run_loop(
    terminal: &mut DefaultTerminal,
    state: &mut AppState,
    engine: Option<&SemanticEngine>,
    live: Option<&LiveSource>,
) -> io::Result<()> {
    while !state.should_quit {
        if let Some(live) = live {
            drain_live(state, live);
        }
        if let Some(action) = state.pending_action.take() {
            perform_action(state, engine, action);
        }
        // While paused, the displayed (filtered) view stays frozen even as the
        // ring keeps ingesting.
        if state.refilter_needed && !state.paused {
            state.refilter(engine);
        }
        terminal.draw(|frame| ui::draw(frame, state, engine))?;

        // Shorter poll in live mode so new data appears promptly.
        let timeout = if live.is_some() { 100 } else { 200 };
        if event::poll(Duration::from_millis(timeout))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            handle_key(state, key);
        }
    }
    Ok(())
}

/// Runs a deferred save/export action, reporting the outcome via the message
/// line.
fn perform_action(state: &mut AppState, engine: Option<&SemanticEngine>, action: PendingAction) {
    let result = match action {
        PendingAction::SaveBlock => {
            export::save_selected_block(state).map(|path| format!("saved {}", path.display()))
        }
        PendingAction::ExportVisible => export::export_visible(state, engine)
            .map(|(path, n)| format!("exported {n} records to {}", path.display())),
    };
    state.message = Some(match result {
        Ok(msg) => msg,
        Err(err) => format!("error: {err}"),
    });
}

/// Drains decoded blocks/errors from the reader into the ring. Ingest continues
/// even while paused (only the display freezes).
fn drain_live(state: &mut AppState, live: &LiveSource) {
    state.live_bytes = live.stats.bytes.load(Ordering::Relaxed);
    state.live_datagrams = live.stats.datagrams.load(Ordering::Relaxed);

    // Bound work per frame so a fast feed cannot starve the UI.
    for _ in 0..10_000 {
        match live.rx.try_recv() {
            Ok(IngestMsg::Block(block)) => state.push_block(block),
            Ok(IngestMsg::Error(row)) => state.push_error(row),
            Err(_) => break,
        }
    }
}
