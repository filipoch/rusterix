//! Structural decode: turn framed blocks into [`BlockEntry`] values.
//!
//! This is the hot path (one `decode_view_block` pass per block). Item bytes
//! are never copied; only offsets are recorded in [`ItemRef`]. A handful of
//! summary fields are hand-extracted for the table without invoking the field
//! engine.

use std::sync::{Arc, OnceLock};

use rusterix::decode::ProfileId;
use rusterix::untyped::Codec;

use crate::asterix::{self, CodecCache, Frame};
use crate::tui::state::{BlockEntry, ItemRef, RecordMeta, SummaryFields};

/// Resolves the codec to use for a block's category.
pub enum CategoryResolver {
    /// One forced codec for every block (`--cat <n>` / `--binding`).
    Fixed(Codec),
    /// Per-category codecs resolved from byte 0 (`--cat auto`).
    Auto(CodecCache),
}

impl CategoryResolver {
    /// Returns the codec for `category`, or `None` if it cannot be bound.
    pub fn codec(&mut self, category: u8) -> Option<&Codec> {
        match self {
            CategoryResolver::Fixed(codec) => Some(codec),
            CategoryResolver::Auto(cache) => cache.get(category).as_ref(),
        }
    }
}

/// Structurally decodes one framed block into a [`BlockEntry`].
///
/// The returned entry's `global_block_idx` is left at 0; the caller assigns the
/// real, monotonic index once it commits the block (so an index isn't consumed
/// for a block that fails to decode, and resync error rows can't collide with
/// it). See [`crate::tui::live::frame_and_resync`].
pub fn structural_decode(
    codec: &Codec,
    frame: Frame<'_>,
) -> Result<BlockEntry, rusterix::error::DecodeError> {
    let view = codec.decode_view_block(frame.bytes)?;
    let block_start = frame.bytes.as_ptr() as usize;
    let bytes: Arc<[u8]> = Arc::from(frame.bytes);

    let mut records = Vec::with_capacity(view.record_count());
    for record_idx in 0..view.record_count() {
        let item_count = view.record_item_count(record_idx).unwrap_or(0);
        let mut items = Vec::with_capacity(item_count);
        for item_pos in 0..item_count {
            if let Some((profile, frn, raw)) = view.item_raw_with_profile(record_idx, item_pos) {
                // Offset is relative to the block start, so it is valid against
                // the freshly-copied `bytes` Arc as well.
                let off = (raw.as_ptr() as usize - block_start) as u32;
                items.push(ItemRef {
                    profile,
                    frn,
                    off,
                    len: raw.len() as u16,
                });
            }
        }
        let summary = extract_summary(frame.category, &items, &bytes);
        records.push(RecordMeta { items, summary });
    }

    Ok(BlockEntry {
        global_block_idx: 0, // assigned by the caller on commit
        bytes,
        category: frame.category,
        binding: codec.binding(),
        records,
        semantic: OnceLock::new(),
    })
}

/// Hand-extracts a few table fields directly from raw item bytes.
///
/// FRN 1 is the Data Source Identifier (SAC, SIC) in the common categories.
/// Time of Day lives in a category-specific FRN as a 3-byte value in units of
/// 1/128 s. See [`crate::asterix`] for the shared heuristic.
fn extract_summary(category: u8, items: &[ItemRef], block: &[u8]) -> SummaryFields {
    let mut summary = SummaryFields::default();

    let find = |frn: u16| {
        items
            .iter()
            .find(|i| i.frn == frn && matches!(i.profile, ProfileId::Cat))
    };

    if let Some(item) = find(asterix::FRN_DATA_SOURCE_ID)
        && let Some((sac, sic)) = asterix::source_id(item.slice(block))
    {
        summary.sac = Some(sac);
        summary.sic = Some(sic);
    }

    if let Some(frn) = asterix::tod_frn(category)
        && let Some(item) = find(frn)
    {
        summary.time_of_day = asterix::time_of_day_secs(item.slice(block));
    }

    summary
}
