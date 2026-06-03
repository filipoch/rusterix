//! Terminal lifecycle and the event loop.

use std::io;
use std::time::Duration;

use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};

use crate::tui::event::handle_key;
use crate::tui::semantic::SemanticEngine;
use crate::tui::state::AppState;
use crate::tui::ui;

/// Runs the TUI to completion, restoring the terminal on exit.
pub fn run(mut state: AppState, engine: Option<SemanticEngine>) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run_loop(&mut terminal, &mut state, engine.as_ref());
    ratatui::restore();
    result
}

fn run_loop(
    terminal: &mut DefaultTerminal,
    state: &mut AppState,
    engine: Option<&SemanticEngine>,
) -> io::Result<()> {
    while !state.should_quit {
        if state.refilter_needed {
            state.refilter(engine);
        }
        terminal.draw(|frame| ui::draw(frame, state, engine))?;

        if event::poll(Duration::from_millis(200))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            handle_key(state, key);
        }
    }
    Ok(())
}
