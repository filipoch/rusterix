use crate::{BLOCK_HEADER_LEN, DecodeError, MAX_PRESENT_FRNS};
use rusterix_core::{NestedPayloadFraming, ProfileId, RuntimeSpecDescriptor};

mod dispatch;
mod events;
mod nested;
mod typed;
mod view;

pub(crate) use dispatch::{
    DecodedFieldCallbackSpec, DecodedFrnDispatchEntry, ResolvedDispatchCase,
    ResolvedRecordDispatch, ResolvedUapSelector, annotate_decoded_dispatch_entry_nested_metadata,
    build_decoded_dispatch_entries, build_nested_descriptor_lookup, decode_error_for_invalid_fspec,
    execute_variable_item_boundary, parse_fspec_frn_list, parse_fspec_presence,
    resolve_uap_cases_and_selector, selector_case_idx_from_value,
};
pub(crate) use events::{
    decode_events_in_block_for_descriptor, decode_events_in_block_prefix_for_descriptor,
};
#[cfg(test)]
pub(crate) use events::{emit_field_callbacks, emit_field_callbacks_for_profile};
pub(crate) use nested::decode_nested_items;
pub(crate) use typed::{
    TypedBlockDecodeOutcome, decode_records_for_descriptor, decode_records_prefix_for_descriptor,
};
pub use view::DecodedDataBlockView;
#[cfg(test)]
pub(crate) use view::NestedDescriptorRefs;
pub(crate) use view::decode_view_block_for_descriptor;

#[derive(Debug)]
pub(crate) struct ResolvedNestedDescriptor<'spec> {
    pub(crate) trigger_frn: u16,
    pub(crate) trigger_item_idx: u16,
    pub(crate) framing: NestedPayloadFraming,
    pub(crate) descriptor: &'spec RuntimeSpecDescriptor,
    pub(crate) decoded_dispatch_entries: Box<[DecodedFrnDispatchEntry]>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct NestedDescriptorRange {
    start: usize,
    len: usize,
}

pub(crate) type NestedDescriptorLookup = (Box<[NestedDescriptorRange]>, Box<[u16]>);

#[derive(Debug, Clone, Copy)]
pub(crate) struct WalkPresentItemsCtx<'a> {
    descriptor: &'a RuntimeSpecDescriptor,
    decoded_dispatch_entries: &'a [DecodedFrnDispatchEntry],
    category: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RecordLayout {
    pub(crate) item_start: u32,
    pub(crate) item_len: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ItemLayout {
    pub(crate) profile: ProfileId,
    pub(crate) frn: u16,
    pub(crate) item_idx: u16,
    pub(crate) offset: u32,
    pub(crate) len: u16,
}

#[derive(Debug, Clone, Copy)]
struct BlockPrefix<'data> {
    len: usize,
    payload: &'data [u8],
}

fn parse_block_prefix(bytes: &[u8], expected_category: u8) -> Result<BlockPrefix<'_>, DecodeError> {
    if bytes.len() < BLOCK_HEADER_LEN {
        return Err(DecodeError::new(
            "truncated data block header",
            expected_category,
            0,
        ));
    }

    if bytes[0] != expected_category {
        return Err(DecodeError::new("category mismatch", expected_category, 0));
    }

    let block_len = usize::from(u16::from_be_bytes([bytes[1], bytes[2]]));
    if block_len < BLOCK_HEADER_LEN {
        return Err(DecodeError::new(
            "invalid data block length (<3)",
            expected_category,
            1,
        ));
    }

    if bytes.len() < block_len {
        return Err(DecodeError::new(
            "truncated data block payload",
            expected_category,
            bytes.len(),
        ));
    }

    Ok(BlockPrefix {
        len: block_len,
        payload: &bytes[BLOCK_HEADER_LEN..block_len],
    })
}

fn parse_exact_block_prefix(
    bytes: &[u8],
    expected_category: u8,
) -> Result<BlockPrefix<'_>, DecodeError> {
    let block = parse_block_prefix(bytes, expected_category)?;
    if block.len != bytes.len() {
        return Err(DecodeError::new(
            "trailing bytes after single data block",
            expected_category,
            block.len,
        ));
    }
    Ok(block)
}

#[inline(always)]
#[allow(unsafe_code)]
fn walk_present_items<'data, E, M, F>(
    ctx: &WalkPresentItemsCtx<'_>,
    payload: &'data [u8],
    cursor: &mut usize,
    present_dispatch_idxs: &[u16; MAX_PRESENT_FRNS],
    present_count: usize,
    mut map_decode_error: M,
    mut on_item: F,
) -> Result<(), E>
where
    M: FnMut(DecodeError) -> E,
    F: FnMut(&DecodedFrnDispatchEntry, &'data [u8], usize) -> Result<(), E>,
{
    debug_assert!(present_count <= present_dispatch_idxs.len());
    let present_dispatch_idxs = &present_dispatch_idxs[..present_count];
    let payload_len = payload.len();
    for &dispatch_idx_u16 in present_dispatch_idxs {
        let dispatch_idx = usize::from(dispatch_idx_u16);
        debug_assert!(dispatch_idx < ctx.decoded_dispatch_entries.len());
        // SAFETY: dispatch indexes are validated during LUT construction in
        // build_decoded_dispatch_entries_for_tables -- every value stored in
        // FspecDispatchRun.dispatch_idxs is bounds-checked against the entry
        // count at bind time.
        let entry = unsafe { ctx.decoded_dispatch_entries.get_unchecked(dispatch_idx) };
        let item_start = *cursor;
        let item_end = if entry.variable {
            dispatch::execute_variable_item_boundary(
                ctx.descriptor,
                payload,
                item_start,
                entry,
                ctx.category,
            )
            .map_err(&mut map_decode_error)?
        } else {
            item_start + entry.fixed_size_bytes
        };
        if item_end > payload_len {
            return Err(map_decode_error(walk_items_bounds_error(
                entry,
                item_start,
                ctx.category,
            )));
        }
        // SAFETY: item_start ≤ item_end ≤ payload_len checked above.
        let raw = unsafe { payload.get_unchecked(item_start..item_end) };
        on_item(entry, raw, item_start)?;
        *cursor = item_end;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn walk_items_bounds_error(
    entry: &DecodedFrnDispatchEntry,
    item_start: usize,
    category: u8,
) -> DecodeError {
    let context = if entry.variable {
        "variable item bounds exceed payload"
    } else {
        "truncated fixed-size item"
    };
    DecodeError::new(context, category, item_start + BLOCK_HEADER_LEN)
        .with_frn(entry.frn)
        .with_item(entry.item_idx)
}

#[derive(Debug, Clone, Copy)]
struct DispatchAtCursor<'a> {
    record_offset: usize,
    present_count: usize,
    decoded_dispatch_entries: &'a [DecodedFrnDispatchEntry],
}

#[inline(always)]
fn resolve_record_dispatch_at_cursor<'a>(
    bound: &'a crate::bound::BoundDecoder<'_>,
    payload: &[u8],
    cursor: &mut usize,
    present_dispatch_idxs: &mut [u16; MAX_PRESENT_FRNS],
    present_frns: &mut [u16; MAX_PRESENT_FRNS],
) -> Result<DispatchAtCursor<'a>, DecodeError> {
    let record_offset = *cursor;
    let dispatch = bound.resolve_record_dispatch(
        payload,
        record_offset,
        present_dispatch_idxs,
        present_frns,
    )?;
    *cursor += dispatch.fspec_len;
    Ok(DispatchAtCursor {
        record_offset,
        present_count: dispatch.present_count,
        decoded_dispatch_entries: dispatch.decoded_dispatch_entries,
    })
}

#[inline(always)]
fn for_each_record_dispatch<'a, E, M, F>(
    bound: &'a crate::bound::BoundDecoder<'_>,
    payload: &[u8],
    present_dispatch_idxs: &mut [u16; MAX_PRESENT_FRNS],
    present_frns: &mut [u16; MAX_PRESENT_FRNS],
    mut map_decode_error: M,
    mut on_record: F,
) -> Result<(), E>
where
    M: FnMut(DecodeError) -> E,
    F: FnMut(DispatchAtCursor<'a>, &mut usize, &[u16; MAX_PRESENT_FRNS]) -> Result<(), E>,
{
    let mut cursor = 0usize;
    while cursor < payload.len() {
        let dispatch = resolve_record_dispatch_at_cursor(
            bound,
            payload,
            &mut cursor,
            present_dispatch_idxs,
            present_frns,
        )
        .map_err(&mut map_decode_error)?;
        on_record(dispatch, &mut cursor, present_dispatch_idxs)?;
    }
    Ok(())
}

#[inline(always)]
fn walk_primary_record_items<'a, 'data, E, M, F>(
    bound: &'a crate::bound::BoundDecoder<'_>,
    dispatch: DispatchAtCursor<'a>,
    payload: &'data [u8],
    cursor: &mut usize,
    present_dispatch_idxs: &[u16; MAX_PRESENT_FRNS],
    mut map_decode_error: M,
    on_item: F,
) -> Result<(), E>
where
    M: FnMut(DecodeError) -> E,
    F: FnMut(&DecodedFrnDispatchEntry, &'data [u8], usize) -> Result<(), E>,
{
    let walk_ctx = WalkPresentItemsCtx {
        descriptor: bound.descriptor(),
        decoded_dispatch_entries: dispatch.decoded_dispatch_entries,
        category: bound.descriptor().key.category,
    };
    walk_present_items(
        &walk_ctx,
        payload,
        cursor,
        present_dispatch_idxs,
        dispatch.present_count,
        &mut map_decode_error,
        on_item,
    )
}
