//! Terminal UI for the file and live modes.

mod app;
mod decode;
mod event;
mod export;
mod filter;
mod hex;
mod live;
mod semantic;
mod state;
mod theme;
mod ui;

use crate::asterix::{self, CodecCache};
use crate::cli::{FileCommand, UdpCommand};
use crate::error::{CliError, CliResult};
use crate::source;
use crate::tui::decode::CategoryResolver;
use crate::tui::live::LiveSource;
use crate::tui::state::{AppState, SourceKind};

/// Streams a capture file into the TUI via a background reader thread, so large
/// files open instantly and stream in.
pub fn run_file(cmd: FileCommand) -> CliResult<()> {
    let resolver = resolver_for(&cmd.decode)?;
    let file = std::fs::File::open(&cmd.path).map_err(|source| CliError::Io {
        path: cmd.path.clone(),
        source,
    })?;
    let live = LiveSource::spawn_file(file, resolver);

    let mut state = AppState::new(cmd.path.display().to_string(), cmd.max_records);
    state.source = SourceKind::File;
    state.file_total = std::fs::metadata(&cmd.path).ok().map(|m| m.len());
    let engine = build_engine(&mut state);

    app::run(state, engine, Some(live)).map_err(|e| CliError::Other(format!("terminal error: {e}")))
}

/// Binds a UDP source and launches the TUI with a background reader thread.
pub fn run_udp(cmd: UdpCommand) -> CliResult<()> {
    let resolver = resolver_for(&cmd.decode)?;
    let socket = source::bind_udp(&cmd.addr, &cmd.interface)?;
    let live = LiveSource::spawn_udp(socket, resolver);

    let multicast = source::is_multicast(&cmd.addr).unwrap_or(false);
    let label = if multicast {
        format!("udp {} (mcast via {})", cmd.addr, cmd.interface)
    } else {
        format!("udp {}", cmd.addr)
    };

    let mut state = AppState::new(label, cmd.max_records);
    state.source = SourceKind::Udp;
    let engine = build_engine(&mut state);

    app::run(state, engine, Some(live)).map_err(|e| CliError::Other(format!("terminal error: {e}")))
}

/// Builds the per-block codec resolver from the decode options.
fn resolver_for(opts: &crate::cli::DecodeOpts) -> CliResult<CategoryResolver> {
    Ok(match asterix::resolve_fixed_codec(opts)? {
        Some(codec) => CategoryResolver::Fixed(codec),
        None => CategoryResolver::Auto(CodecCache::new()),
    })
}

/// Builds the semantic engine, recording a fallback message on failure.
fn build_engine(state: &mut AppState) -> Option<semantic::SemanticEngine> {
    match semantic::SemanticEngine::new() {
        Ok(engine) => Some(engine),
        Err(err) => {
            state.message = Some(format!("{err} (hex only)"));
            None
        }
    }
}
