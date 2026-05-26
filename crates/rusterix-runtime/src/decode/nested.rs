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
            Err(err)
                if options.invalid_fspec_policy == InvalidFspecPolicy::IgnoreInvalidInNested
                    && is_nested_invalid_fspec_error(&err) =>
            {
                report.suppressed_nested_invalid_fspec =
                    report.suppressed_nested_invalid_fspec.saturating_add(1);
                break;
            }
            Err(err) => return Err(map_decode_error(err)),
        };
        cursor += fspec_parse.len;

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
