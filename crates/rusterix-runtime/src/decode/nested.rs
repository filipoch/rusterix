use super::{
    DecodedFrnDispatchEntry, WalkPresentItemsCtx, parse_fspec_presence, walk_present_items,
};
use crate::{
    BLOCK_HEADER_LEN, CodecOptions, DecodeError, DecodeReport, FRN_MISSING_SENTINEL,
    InvalidFspecPolicy, MAX_PRESENT_FRNS,
};
use rusterix_core::{NestedPayloadFraming, RuntimeSpecDescriptor};

#[inline(always)]
fn nested_payload_block_offset(base_block_offset: usize, local_offset: usize) -> usize {
    base_block_offset.saturating_add(local_offset)
}

fn shift_nested_decode_error(mut err: DecodeError, nested_block_offset: usize) -> DecodeError {
    let delta = nested_block_offset.saturating_sub(BLOCK_HEADER_LEN);
    err.offset = err.offset.saturating_add(delta);
    err
}

fn is_nested_invalid_fspec_error(err: &DecodeError) -> bool {
    matches!(
        err.context,
        crate::FSPEC_UNDEFINED_FRN_CONTEXT
            | crate::FSPEC_SPARE_UNDEFINED_FRN_CONTEXT
            | crate::FSPEC_RFS_FRN_CONTEXT
    )
}

#[derive(Debug, Clone, Copy)]
struct NestedPayloadSplit<'data> {
    block_offset: usize,
    payload: &'data [u8],
}

fn split_nested_payload(
    framing: NestedPayloadFraming,
    raw: &[u8],
    parent_category: u8,
    item_start: usize,
    trigger_frn: u16,
) -> Result<NestedPayloadSplit<'_>, DecodeError> {
    match framing {
        NestedPayloadFraming::Len8 => {
            let declared_len = *raw.first().ok_or_else(|| {
                DecodeError::new(
                    "nested LEN8 item missing length octet",
                    parent_category,
                    item_start + BLOCK_HEADER_LEN,
                )
                .with_frn(trigger_frn)
            })?;
            if usize::from(declared_len) != raw.len() {
                return Err(DecodeError::new(
                    "nested LEN8 length mismatches item slice",
                    parent_category,
                    item_start + BLOCK_HEADER_LEN,
                )
                .with_frn(trigger_frn));
            }
            let payload_offset = item_start.checked_add(1).ok_or_else(|| {
                DecodeError::new(
                    "nested payload offset overflow",
                    parent_category,
                    item_start + BLOCK_HEADER_LEN,
                )
                .with_frn(trigger_frn)
            })?;
            let payload_block_offset =
                payload_offset
                    .checked_add(BLOCK_HEADER_LEN)
                    .ok_or_else(|| {
                        DecodeError::new(
                            "nested payload offset overflow",
                            parent_category,
                            item_start + BLOCK_HEADER_LEN,
                        )
                        .with_frn(trigger_frn)
                    })?;
            Ok(NestedPayloadSplit {
                payload: &raw[1..],
                block_offset: payload_block_offset,
            })
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn decode_nested_items<'spec, 'data, E, M, F>(
    nested: &super::ResolvedNestedDescriptor<'spec>,
    parent_category: u8,
    raw: &'data [u8],
    item_start: usize,
    options: CodecOptions,
    report: &mut DecodeReport,
    mut map_decode_error: M,
    mut on_item: F,
) -> Result<(), E>
where
    M: FnMut(DecodeError) -> E,
    F: FnMut(&RuntimeSpecDescriptor, &DecodedFrnDispatchEntry, &'data [u8], usize) -> Result<(), E>,
{
    let nested_payload = split_nested_payload(
        nested.framing,
        raw,
        parent_category,
        item_start,
        nested.trigger_frn,
    )
    .map_err(&mut map_decode_error)?;
    let nested_block_offset = nested_payload.block_offset;
    let nested_payload = nested_payload.payload;
    let mut cursor = 0usize;
    let mut present_dispatch_idxs = [FRN_MISSING_SENTINEL; MAX_PRESENT_FRNS];
    let walk_ctx = WalkPresentItemsCtx {
        descriptor: nested.descriptor,
        decoded_dispatch_entries: nested.decoded_dispatch_entries.as_ref(),
        category: parent_category,
    };

    // A Reserved Expansion (RE) / Special Purpose field is length-delimited and
    // may carry one or more expansion records. Decode every complete record the
    // payload contains. Once at least one complete record has been decoded, any
    // remaining bytes that fail to parse as a further record are reserved /
    // unknown padding (e.g. produced by a newer REF edition the decoder does not
    // model yet); under `IgnoreInvalidInNested` we stop and ignore them instead
    // of failing the whole parent record.
    //
    // To decide whether a prospective record is real or trailing padding we must
    // know if it parses *completely* before emitting any of its items. Because
    // `walk_present_items` emits each item as it walks (and, on the event path,
    // can surface a caller sink error), a single emitting pass cannot
    // distinguish three cases that must be handled differently:
    //   * a genuine decode/bounds error on trailing padding -> ignore (lenient),
    //   * a partially-valid phantom record -> must emit nothing,
    //   * a real caller/sink error -> must always propagate.
    //
    // So under the lenient policy we first run a *dry* validation walk with a
    // no-op item callback. The dry walk is instantiated with the concrete
    // `DecodeError` type, so the lenient "ignore trailing bytes" decision wraps
    // only decode errors and never a caller error. The real emitting walk runs
    // afterwards with the generic error type `E`; any error it returns -- decode
    // or sink -- propagates unconditionally and can never be swallowed by the
    // lenient trailing-byte logic.
    let lenient_nested = options.invalid_fspec_policy == InvalidFspecPolicy::IgnoreInvalidInNested;
    let mut decoded_records = 0usize;
    while cursor < nested_payload.len() {
        let record_offset = cursor;
        let fspec_result = parse_fspec_presence(
            nested_payload,
            record_offset,
            nested.descriptor.fspec_dispatch_lut,
            parent_category,
            &mut present_dispatch_idxs,
        )
        .map_err(|err| shift_nested_decode_error(err, nested_block_offset));
        let fspec_parse = match fspec_result {
            Ok(parsed) => parsed,
            Err(err) if lenient_nested && is_nested_invalid_fspec_error(&err) => {
                report.suppressed_nested_invalid_fspec =
                    report.suppressed_nested_invalid_fspec.saturating_add(1);
                break;
            }
            Err(err) => {
                if lenient_nested && decoded_records > 0 {
                    report.ignored_nested_trailing_bytes = report
                        .ignored_nested_trailing_bytes
                        .saturating_add(nested_payload.len().saturating_sub(record_offset));
                    break;
                }
                return Err(map_decode_error(err));
            }
        };
        cursor += fspec_parse.len;

        // Lenient policy: validate the whole prospective record (no emission)
        // before committing to it. A failure here -- after at least one complete
        // record -- means the remainder is reserved/trailing padding and is
        // ignored. With no records yet decoded it remains a hard error.
        if lenient_nested {
            let mut dry_cursor = cursor;
            let dry_result: Result<(), DecodeError> = walk_present_items(
                &walk_ctx,
                nested_payload,
                &mut dry_cursor,
                &present_dispatch_idxs,
                fspec_parse.present_count,
                |err| shift_nested_decode_error(err, nested_block_offset),
                |_entry, _raw, _start| Ok(()),
            );
            if let Err(err) = dry_result {
                if decoded_records > 0 {
                    report.ignored_nested_trailing_bytes = report
                        .ignored_nested_trailing_bytes
                        .saturating_add(nested_payload.len().saturating_sub(record_offset));
                    break;
                }
                return Err(map_decode_error(err));
            }
        }

        // Real emitting walk. The record is already known to parse completely in
        // the lenient case; in the strict case this is the single pass. Any error
        // (decode or caller/sink) propagates unconditionally.
        walk_present_items(
            &walk_ctx,
            nested_payload,
            &mut cursor,
            &present_dispatch_idxs,
            fspec_parse.present_count,
            |err| map_decode_error(shift_nested_decode_error(err, nested_block_offset)),
            |entry, nested_raw, nested_item_start| {
                let absolute_item_offset =
                    nested_payload_block_offset(nested_block_offset, nested_item_start);
                on_item(nested.descriptor, entry, nested_raw, absolute_item_offset)
            },
        )?;
        decoded_records += 1;
    }

    Ok(())
}

#[inline(always)]
pub(crate) fn for_each_nested_item<'spec, 'data, E, M, F>(
    bound: &crate::bound::BoundDecoder<'spec>,
    entry: &DecodedFrnDispatchEntry,
    raw: &'data [u8],
    item_start: usize,
    report: &mut DecodeReport,
    mut map_decode_error: M,
    mut on_nested_item: F,
) -> Result<(), E>
where
    M: FnMut(DecodeError) -> E,
    F: FnMut(&RuntimeSpecDescriptor, &DecodedFrnDispatchEntry, &'data [u8], usize) -> Result<(), E>,
{
    let category = bound.descriptor().key.category;
    for nested_idx in bound.nested_descriptor_indexes_for_entry(entry) {
        let nested = &bound.nested_descriptors()[usize::from(*nested_idx)];
        decode_nested_items(
            nested,
            category,
            raw,
            item_start,
            bound.options(),
            report,
            &mut map_decode_error,
            &mut on_nested_item,
        )?;
    }
    Ok(())
}
