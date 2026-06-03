//! Terminal UI for the file and (later) live modes.

mod app;
mod decode;
mod event;
mod filter;
mod hex;
mod semantic;
mod state;
mod ui;

use std::sync::Arc;

use crate::asterix::{self, CodecCache, Frames, StopReason};
use crate::cli::FileCommand;
use crate::error::{CliError, CliResult};
use crate::source;
use crate::tui::decode::{CategoryResolver, structural_decode};
use crate::tui::state::{AppState, DecodeErrorRow};

/// Loads a capture file into [`AppState`] and launches the TUI.
pub fn run_file(cmd: FileCommand) -> CliResult<()> {
    let bytes = source::read_file(&cmd.path)?;

    let mut resolver = match asterix::resolve_fixed_codec(&cmd.decode)? {
        Some(codec) => CategoryResolver::Fixed(codec),
        None => CategoryResolver::Auto(CodecCache::new()),
    };

    let label = cmd.path.display().to_string();
    let mut state = AppState::new(label, cmd.max_records);

    load_frames(&mut state, &bytes, &mut resolver);

    let engine = match semantic::SemanticEngine::new() {
        Ok(engine) => Some(engine),
        Err(err) => {
            state.message = Some(format!("{err} (hex only)"));
            None
        }
    };

    app::run(state, engine).map_err(|e| CliError::Other(format!("terminal error: {e}")))
}

/// Splits `bytes` into blocks and decodes each structurally into `state`.
fn load_frames(state: &mut AppState, bytes: &[u8], resolver: &mut CategoryResolver) {
    let mut frames = Frames::new(bytes);

    for (block_idx, frame) in frames.by_ref().enumerate() {
        let global_block_idx = block_idx as u64;
        match resolver.codec(frame.category) {
            Some(codec) => match structural_decode(codec, frame, global_block_idx) {
                Ok(entry) => state.push_block(Arc::new(entry)),
                Err(err) => state.push_error(DecodeErrorRow {
                    global_block_idx,
                    category: frame.category,
                    message: err.to_string(),
                }),
            },
            None => state.push_error(DecodeErrorRow {
                global_block_idx,
                category: frame.category,
                message: format!("no codec for category {}", frame.category),
            }),
        }
    }

    match frames.stop_reason() {
        StopReason::Complete => {}
        StopReason::IncompleteTail { remaining } => {
            state.message = Some(format!(
                "warning: {remaining} trailing bytes (incomplete block)"
            ));
        }
        StopReason::Malformed { offset, declared } => {
            state.message = Some(format!(
                "warning: malformed block at offset {offset} (declared length {declared})"
            ));
        }
    }
}
