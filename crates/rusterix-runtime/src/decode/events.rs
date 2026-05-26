use super::dispatch::DecodedFieldCallbackSpec;
use super::{
    DecodedFrnDispatchEntry, DispatchAtCursor, for_each_record_dispatch, parse_block_prefix,
    parse_exact_block_prefix, walk_primary_record_items,
};
use crate::{
    BLOCK_HEADER_LEN, BitSliceView, BlockDecodeStats, DecodeError, DecodeEventSink, DecodeReport,
    EventDecodeError,
};
use rusterix_core::{ProfileId, RuntimeSpecDescriptor};

#[inline(always)]
fn emit_field_callbacks_with_present_entry<S: DecodeEventSink>(
    sink: &mut S,
    entry: &DecodedFrnDispatchEntry,
    field_specs: &[DecodedFieldCallbackSpec],
    raw: &[u8],
    category: u8,
    item_offset: usize,
) -> Result<(), EventDecodeError<S::Error>> {
    if usize::from(entry.min_item_bytes_for_fields) > raw.len() {
        return Err(EventDecodeError::Decode(
            DecodeError::new(
                "field bit range exceeds item bytes",
                category,
                item_offset + BLOCK_HEADER_LEN,
            )
            .with_frn(entry.frn)
            .with_item(entry.item_idx),
        ));
    }

    let start = entry.field_spec_start as usize;
    let end = start + usize::from(entry.field_spec_len);
    let entry_field_specs = &field_specs[start..end];
    for field_spec in entry_field_specs {
        if !sink.wants_runtime_field(field_spec.runtime_field_id) {
            continue;
        }
        sink.on_field_raw(
            field_spec.runtime_field_id,
            BitSliceView::new(raw, field_spec.bit_offset, field_spec.bit_len),
        )
        .map_err(EventDecodeError::Sink)?;
    }

    Ok(())
}

pub(crate) fn emit_field_callbacks_for_profile<S: DecodeEventSink>(
    sink: &mut S,
    descriptor: &RuntimeSpecDescriptor,
    item_idx: u16,
    frn: u16,
    raw: &[u8],
    category: u8,
    item_offset: usize,
) -> Result<(), EventDecodeError<S::Error>> {
    let item_idx_u16 = item_idx;
    let item_idx = usize::from(item_idx_u16);
    let field_range = super::dispatch::generated_item_field_range(
        descriptor,
        item_idx,
        category,
        item_offset,
        frn,
        item_idx_u16,
    )
    .map_err(EventDecodeError::Decode)?;
    let raw_bits = raw.len().saturating_mul(8);

    for idx in field_range.start..field_range.end {
        let field_spec = super::dispatch::generated_field_spec(
            descriptor,
            idx,
            category,
            item_offset,
            frn,
            item_idx_u16,
        )
        .map_err(EventDecodeError::Decode)?;
        let bit_end = usize::from(field_spec.bit_offset)
            .checked_add(usize::from(field_spec.bit_len))
            .ok_or_else(|| {
                DecodeError::new("field bit range overflow", category, item_offset)
                    .with_frn(frn)
                    .with_item(item_idx_u16)
            })?;
        if bit_end > raw_bits {
            return Err(EventDecodeError::Decode(
                DecodeError::new("field bit range exceeds item bytes", category, item_offset)
                    .with_frn(frn)
                    .with_item(item_idx_u16),
            ));
        }
        let runtime_field_id = super::view::runtime_field_id_for_profile(
            descriptor.key.profile,
            field_spec.field_id,
            category,
            item_offset,
            frn,
            item_idx_u16,
        )
        .map_err(EventDecodeError::Decode)?;
        if !sink.wants_runtime_field(runtime_field_id) {
            continue;
        }

        sink.on_field_raw(
            runtime_field_id,
            BitSliceView::new(raw, field_spec.bit_offset, field_spec.bit_len),
        )
        .map_err(EventDecodeError::Sink)?;
    }

    Ok(())
}

#[cfg(test)]
pub(crate) fn emit_field_callbacks<S: DecodeEventSink>(
    sink: &mut S,
    descriptor: &RuntimeSpecDescriptor,
    item_idx: usize,
    frn: u16,
    raw: &[u8],
    category: u8,
    item_offset: usize,
) -> Result<(), EventDecodeError<S::Error>> {
    let item_idx_u16 = u16::try_from(item_idx).map_err(|_| {
        DecodeError::new(
            "generated item index exceeds u16",
            category,
            item_offset + BLOCK_HEADER_LEN,
        )
        .with_frn(frn)
    })?;
    emit_field_callbacks_for_profile(
        sink,
        descriptor,
        item_idx_u16,
        frn,
        raw,
        category,
        item_offset,
    )
}

#[inline(always)]
fn emit_item_callbacks<S, F, const WANT_FIELDS: bool>(
    sink: &mut S,
    profile: ProfileId,
    frn: u16,
    raw: &[u8],
    emit_fields: F,
) -> Result<(), EventDecodeError<S::Error>>
where
    S: DecodeEventSink,
    F: FnOnce(&mut S) -> Result<(), EventDecodeError<S::Error>>,
{
    sink.on_item(profile, frn, raw)
        .map_err(EventDecodeError::Sink)?;
    if WANT_FIELDS {
        emit_fields(sink)?;
    }
    Ok(())
}

#[inline(always)]
fn decode_events_in_block_record_items<S: DecodeEventSink, const WANT_FIELDS: bool>(
    bound: &crate::bound::BoundDecoder<'_>,
    dispatch: DispatchAtCursor<'_>,
    payload: &[u8],
    cursor: &mut usize,
    present_dispatch_idxs: &[u16; crate::MAX_PRESENT_FRNS],
    report: &mut DecodeReport,
    sink: &mut S,
) -> Result<(), EventDecodeError<S::Error>> {
    let category = bound.descriptor().key.category;
    let primary_profile = bound.descriptor().key.profile;
    let field_specs = bound.field_specs_for_entries(dispatch.decoded_dispatch_entries);
    walk_primary_record_items(
        bound,
        dispatch,
        payload,
        cursor,
        present_dispatch_idxs,
        EventDecodeError::Decode,
        |entry, raw, item_start| {
            emit_item_callbacks::<_, _, WANT_FIELDS>(
                sink,
                primary_profile,
                entry.frn,
                raw,
                |sink| {
                    emit_field_callbacks_with_present_entry(
                        sink,
                        entry,
                        field_specs,
                        raw,
                        category,
                        item_start,
                    )
                },
            )?;

            // Skip nested iteration for items without nested descriptors.
            if entry.nested_descriptor_start != entry.nested_descriptor_end {
                super::nested::for_each_nested_item(
                    bound,
                    entry,
                    raw,
                    item_start,
                    report,
                    EventDecodeError::Decode,
                    |nested_descriptor, nested_entry, nested_raw, absolute_item_offset| {
                        emit_item_callbacks::<_, _, WANT_FIELDS>(
                            sink,
                            nested_descriptor.key.profile,
                            nested_entry.frn,
                            nested_raw,
                            |sink| {
                                emit_field_callbacks_for_profile(
                                    sink,
                                    nested_descriptor,
                                    nested_entry.item_idx,
                                    nested_entry.frn,
                                    nested_raw,
                                    category,
                                    absolute_item_offset,
                                )
                            },
                        )?;
                        Ok(())
                    },
                )?;
            }

            Ok(())
        },
    )
}

pub(crate) fn decode_events_in_block_for_descriptor<S: DecodeEventSink>(
    bound: &crate::bound::BoundDecoder<'_>,
    bytes: &[u8],
    sink: &mut S,
) -> Result<BlockDecodeStats, EventDecodeError<S::Error>> {
    decode_events_in_block_for_descriptor_impl(bound, bytes, sink, true)
}

pub(crate) fn decode_events_in_block_prefix_for_descriptor<S: DecodeEventSink>(
    bound: &crate::bound::BoundDecoder<'_>,
    bytes: &[u8],
    sink: &mut S,
) -> Result<BlockDecodeStats, EventDecodeError<S::Error>> {
    decode_events_in_block_for_descriptor_impl(bound, bytes, sink, false)
}

fn decode_events_in_block_for_descriptor_impl<S: DecodeEventSink>(
    bound: &crate::bound::BoundDecoder<'_>,
    bytes: &[u8],
    sink: &mut S,
    exact: bool,
) -> Result<BlockDecodeStats, EventDecodeError<S::Error>> {
    let category = bound.descriptor().key.category;
    let block_prefix = if exact {
        parse_exact_block_prefix(bytes, category)
    } else {
        parse_block_prefix(bytes, category)
    }
    .map_err(EventDecodeError::Decode)?;
    let payload = block_prefix.payload;

    let mut report = DecodeReport::default();
    let wants_fields = sink.wants_field_raw();
    let mut record_idx = 0_u32;
    let mut present_dispatch_idxs = [crate::FRN_MISSING_SENTINEL; crate::MAX_PRESENT_FRNS];
    let mut present_frns = [0_u16; crate::MAX_PRESENT_FRNS];

    for_each_record_dispatch(
        bound,
        payload,
        &mut present_dispatch_idxs,
        &mut present_frns,
        EventDecodeError::Decode,
        |dispatch, cursor, present_dispatch_idxs| {
            sink.on_record_start(record_idx)
                .map_err(EventDecodeError::Sink)?;
            if wants_fields {
                decode_events_in_block_record_items::<_, true>(
                    bound,
                    dispatch,
                    payload,
                    cursor,
                    present_dispatch_idxs,
                    &mut report,
                    sink,
                )?;
            } else {
                decode_events_in_block_record_items::<_, false>(
                    bound,
                    dispatch,
                    payload,
                    cursor,
                    present_dispatch_idxs,
                    &mut report,
                    sink,
                )?;
            }
            sink.on_record_end(record_idx)
                .map_err(EventDecodeError::Sink)?;

            record_idx = record_idx.wrapping_add(1);
            Ok(())
        },
    )?;

    Ok(BlockDecodeStats::new(block_prefix.len, report))
}
