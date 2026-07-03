//! Save/export actions: write the selected raw block or the visible records.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, BufWriter};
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

/// Writes the visible (filtered) raw blocks to `rusterix-blocks-<stamp>.bin`.
///
/// The visible set is record-based, so a multi-record block can appear more than
/// once. Write each block only once to keep the binary stream valid.
/// Returns the path written and the number of blocks saved.
pub fn save_visible_blocks(state: &AppState) -> io::Result<(PathBuf, usize)> {
    if state.visible.is_empty() {
        return Err(io::Error::other("no visible records to save"));
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = PathBuf::from(format!("rusterix-blocks-{stamp}.bin"));

    let file = File::create(&path)?;
    let writer = BufWriter::new(file);
    let count = write_visible_blocks(state, writer)?;

    Ok((path, count))
}

fn write_visible_blocks<W: io::Write>(state: &AppState, mut writer: W) -> io::Result<usize> {
    let mut seen = BTreeSet::new();
    let mut count = 0usize;

    for handle in &state.visible {
        if seen.insert(handle.block.global_block_idx) {
            writer.write_all(&handle.block.bytes)?;
            count += 1;
        }
    }
    writer.flush()?;

    Ok(count)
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

#[cfg(test)]
mod tests {
    use std::sync::{Arc, OnceLock};

    use rusterix::binding::Binding;

    use super::*;
    use crate::tui::state::{BlockEntry, RecordMeta, SummaryFields};

    fn block(global_block_idx: u64, bytes: &[u8], record_count: usize) -> Arc<BlockEntry> {
        Arc::new(BlockEntry {
            global_block_idx,
            bytes: Arc::from(bytes.to_vec()),
            category: 48,
            binding: Binding::cat(48, 1, 32),
            records: (0..record_count)
                .map(|_| RecordMeta {
                    items: Vec::new(),
                    summary: SummaryFields::default(),
                })
                .collect(),
            semantic: OnceLock::new(),
        })
    }

    #[test]
    fn write_visible_blocks_deduplicates_multi_record_blocks() {
        let mut state = AppState::new("test".to_string(), 100, None);
        state.push_block(block(0, &[48, 0, 3], 2));
        state.push_block(block(1, &[48, 0, 4, 1], 1));
        state.refilter(None);

        let mut out = Vec::new();
        let count = write_visible_blocks(&state, &mut out).expect("write visible blocks");

        assert_eq!(count, 2);
        assert_eq!(out, vec![48, 0, 3, 48, 0, 4, 1]);
    }
}
