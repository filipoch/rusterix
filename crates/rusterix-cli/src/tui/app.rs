//! Terminal lifecycle and the event loop.

use std::io;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind,
};
use ratatui::crossterm::execute;

use crate::tui::event::{handle_key, handle_mouse};
use crate::tui::filter::Filter;
use crate::tui::live::LiveSource;
use crate::tui::semantic::SemanticEngine;
use crate::tui::state::{AppState, PendingAction, PromptKind};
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
    let _ = execute!(std::io::stdout(), EnableMouseCapture);
    let result = run_loop(&mut terminal, &mut state, engine.as_ref(), live.as_ref());
    let _ = execute!(std::io::stdout(), DisableMouseCapture);
    ratatui::restore();
    result
}

fn run_loop(
    terminal: &mut DefaultTerminal,
    state: &mut AppState,
    engine: Option<&SemanticEngine>,
    live: Option<&LiveSource>,
) -> io::Result<()> {
    let mut last_refilter = Instant::now();
    let mut last_rate = Instant::now();
    let mut last_ingested = 0u64;
    let mut prompt_dirty_since: Option<Instant> = None;
    while !state.should_quit {
        if let Some(live) = live {
            drain_live(state, live);
        }
        // Debounced live filtering: re-apply the prompt input once typing pauses
        // briefly, so each keystroke doesn't trigger a full (possibly semantic)
        // refilter.
        // Live-apply only the filter prompt; search/goto act on Enter.
        let live_filter = state
            .prompt
            .as_ref()
            .is_some_and(|p| p.kind == PromptKind::Filter);
        if state.prompt_dirty && live_filter {
            let since = *prompt_dirty_since.get_or_insert_with(Instant::now);
            // Cheap filters apply almost immediately; semantic ones (which scan
            // and decode) wait a touch longer so fast typing doesn't thrash.
            let delay = match state.prompt.as_ref().map(|p| Filter::parse(&p.input)) {
                Some(Ok(f)) if f.has_semantic() => 250,
                _ => 50,
            };
            if since.elapsed() >= Duration::from_millis(delay) {
                if let Some(input) = state.prompt.as_ref().map(|p| p.input.clone()) {
                    match state.set_filter_text(&input) {
                        Ok(()) => state.message = None,
                        Err(err) => state.message = Some(err),
                    }
                }
                state.prompt_dirty = false;
                prompt_dirty_since = None;
            }
        } else {
            // Search/goto don't live-apply; drop any pending dirtiness.
            state.prompt_dirty = false;
            prompt_dirty_since = None;
        }
        // Sample records/s once a second for the rate sparkline.
        if last_rate.elapsed() >= Duration::from_secs(1) {
            let delta = state.total_ingested.saturating_sub(last_ingested);
            state.rate_ring.push_back(delta);
            while state.rate_ring.len() > 120 {
                state.rate_ring.pop_front();
            }
            last_ingested = state.total_ingested;
            last_rate = Instant::now();
        }
        if let Some(action) = state.pending_action.take() {
            perform_action(state, engine, action);
        }
        if let Some(forward) = state.pending_search.take() {
            if state.last_search.is_none() {
                state.message = Some("no active search (use f)".into());
            } else if !state.run_search(engine, forward) {
                state.message = Some("no match".into());
            }
        }
        // While paused, the displayed (filtered) view stays frozen even as the
        // ring keeps ingesting. While a file streams in, throttle the (O(ring))
        // refilter so it doesn't dominate the frame; the view still refreshes
        // ~10x/s.
        if state.refilter_needed
            && !state.paused
            && (!state.loading || last_refilter.elapsed() >= Duration::from_millis(100))
        {
            state.refilter(engine);
            last_refilter = Instant::now();
        }
        // Refresh completion candidates (needs the engine). While Tab is
        // actively cycling, preserve the snapshot so the cycle is stable.
        let cycling = state
            .completion
            .as_ref()
            .is_some_and(|c| c.cycle_idx.is_some());
        if state.prompt.is_some() {
            if !cycling {
                state.completion = state.recompute_completion(engine);
            }
        } else {
            state.completion = None;
        }

        terminal.draw(|frame| ui::draw(frame, state, engine))?;

        // Poll fast while a file streams in (keeps the channel drained and the
        // UI responsive), moderately for live UDP, slowly when idle.
        let timeout = if state.loading {
            16
        } else if live.is_some() {
            100
        } else {
            200
        };
        if event::poll(Duration::from_millis(timeout))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => handle_key(state, key),
                Event::Mouse(mouse) => handle_mouse(state, mouse),
                _ => {}
            }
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
        PendingAction::SaveVisibleBlocks => export::save_visible_blocks(state)
            .map(|(path, n)| format!("saved {n} blocks to {}", path.display())),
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
    state.loading = !live.stats.done.load(Ordering::Relaxed);

    // Mirror the pcap de-encapsulation tally for the status display.
    if let Some(pcap) = state.pcap.as_mut() {
        pcap.packets = live.stats.pcap_packets.load(Ordering::Relaxed);
        pcap.non_udp = live.stats.pcap_non_udp.load(Ordering::Relaxed);
        pcap.other_port = live.stats.pcap_other_port.load(Ordering::Relaxed);
        pcap.unsupported_link = live.stats.pcap_unsupported_link.load(Ordering::Relaxed);
        pcap.truncated = live.stats.pcap_truncated.load(Ordering::Relaxed);
    }

    // Drain batches the reader produced. push_block is cheap relative to the
    // reader's decode, so the channel stays small; the cap only bounds a single
    // frame's worst case.
    for _ in 0..10_000 {
        match live.rx.try_recv() {
            Ok(batch) => {
                for block in batch.blocks {
                    state.push_block(block);
                }
                for row in batch.errors {
                    state.push_error(row);
                }
            }
            Err(_) => break,
        }
    }
}
