//! Save/export actions: write the selected raw block or the visible records.

use std::fmt::Write as _;
use std::io;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::tui::semantic::{self, SemanticEngine};
use crate::tui::state::AppState;

/// Writes the selected record's raw block to `rusterix-block-<idx>.bin`.
/// Returns the path written.
pub fn save_selected_block(state: &AppState) -> io::Result<PathBuf> {
    let handle = state
        .selected_handle()
        .ok_or_else(|| io::Error::other("no record selected"))?;
    let path = PathBuf::from(format!(
        "rusterix-block-{}.bin",
        handle.block.global_block_idx
    ));
    std::fs::write(&path, &handle.block.bytes[..])?;
    Ok(path)
}

/// Exports the visible (filtered) records to a text file. Includes a summary
/// line per record plus its semantic decode when the engine is available.
/// Returns the path written and the number of records exported.
pub fn export_visible(
    state: &AppState,
    engine: Option<&SemanticEngine>,
) -> io::Result<(PathBuf, usize)> {
    if state.visible.is_empty() {
        return Err(io::Error::other("no visible records to export"));
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = PathBuf::from(format!("rusterix-export-{stamp}.txt"));

    let mut out = String::new();
    let _ = writeln!(
        out,
        "# rusterix export: {} records from {}",
        state.visible.len(),
        state.source_label
    );
    if !state.filter.is_empty() {
        let _ = writeln!(out, "# filter: {}", state.filter.raw);
    }
    out.push('\n');

    for handle in &state.visible {
        let meta = handle.meta();
        let src = match (meta.summary.sac, meta.summary.sic) {
            (Some(sac), Some(sic)) => format!("{sac}/{sic}"),
            _ => "-".to_string(),
        };
        let tod = meta
            .summary
            .time_of_day
            .map(|t| format!("{t:.3}"))
            .unwrap_or_else(|| "-".to_string());
        let _ = writeln!(
            out,
            "#{} cat={} sac/sic={} tod={} items={}",
            handle.global_idx,
            handle.block.category,
            src,
            tod,
            meta.items.len()
        );

        if let Some(record) =
            engine.and_then(|e| semantic::record_for(e, &handle.block, handle.record_idx))
        {
            out.push_str(&semantic::record_plaintext(record));
        }
        out.push('\n');
    }

    std::fs::write(&path, out)?;
    Ok((path, state.visible.len()))
}
