use super::{
    for_each_record_dispatch, parse_block_prefix, parse_exact_block_prefix,
    walk_primary_record_items,
};
use crate::record::{
    TypedDecodeScratch, TypedItemSpan, TypedNestedItemSpan, with_typed_decode_scratch,
};
use crate::{
    BLOCK_HEADER_LEN, BlockDecodeStats, DecodeError, DecodeReport, NestedTypedPolicy, RecordRef,
    TypedDecodeError, TypedRecordSink,
};

#[derive(Debug, Clone, Copy)]
pub(crate) struct TypedBlockDecodeOutcome {
    pub(crate) stats: BlockDecodeStats,
    pub(crate) record_count: usize,
}

pub(crate) fn decode_records_for_descriptor<'spec, 'data, S>(
    bound: &crate::bound::BoundRecordDecoder<'spec>,
    bytes: &'data [u8],
    sink: &mut S,
) -> Result<TypedBlockDecodeOutcome, TypedDecodeError<S::Error>>
where
    S: TypedRecordSink<'data>,
{
    decode_records_for_descriptor_impl(bound, bytes, sink, true)
}

pub(crate) fn decode_records_prefix_for_descriptor<'spec, 'data, S>(
    bound: &crate::bound::BoundRecordDecoder<'spec>,
    bytes: &'data [u8],
    sink: &mut S,
) -> Result<TypedBlockDecodeOutcome, TypedDecodeError<S::Error>>
where
    S: TypedRecordSink<'data>,
{
    decode_records_for_descriptor_impl(bound, bytes, sink, false)
}

fn decode_records_for_descriptor_impl<'spec, 'data, S>(
    bound: &crate::bound::BoundRecordDecoder<'spec>,
    bytes: &'data [u8],
    sink: &mut S,
    exact: bool,
) -> Result<TypedBlockDecodeOutcome, TypedDecodeError<S::Error>>
where
    S: TypedRecordSink<'data>,
{
    let category = bound.decoder().descriptor().key.category;
    let block_prefix = if exact {
        parse_exact_block_prefix(bytes, category)
    } else {
        parse_block_prefix(bytes, category)
    }
    .map_err(TypedDecodeError::from)?;
    let payload = block_prefix.payload;
    with_typed_decode_scratch(|scratch| {
        let TypedDecodeScratch {
            present_dispatch_idxs,
            present_frns,
            frn_to_item_span,
            touched_frn_slots,
            nested_items,
            ..
        } = scratch;
        let mut report = DecodeReport::default();
        let mut record_count = 0usize;

        let record_frn_slice_len = usize::from(bound.record_frn_upper_bound)
            .saturating_add(1)
            .min(frn_to_item_span.len());
        for_each_record_dispatch(
            &bound.bound,
            payload,
            present_dispatch_idxs,
            present_frns,
            TypedDecodeError::from,
            |dispatch, cursor, present_dispatch_idxs| {
                let mut touched_frn_count = 0usize;
                let mut nested_item_count = 0usize;

                let record_result = walk_primary_record_items(
                    &bound.bound,
                    dispatch,
                    payload,
                    cursor,
                    present_dispatch_idxs,
                    |err| err,
                    |entry, raw, item_start| {
                        let frn_idx = usize::from(entry.frn);
                        if frn_idx >= frn_to_item_span.len()
                            || touched_frn_count >= touched_frn_slots.len()
                        {
                            return Err(typed_item_bounds_error(entry, category, item_start));
                        }
                        touched_frn_slots[touched_frn_count] = entry.frn;
                        touched_frn_count += 1;
                        let item_end = item_start + raw.len();
                        debug_assert!(item_end <= payload.len());
                        frn_to_item_span[frn_idx] = TypedItemSpan {
                            start: item_start as u16,
                            end: item_end as u16,
                        };

                        // Skip nested iteration for items without nested
                        // descriptors -- the vast majority of items.
                        if entry.nested_descriptor_start != entry.nested_descriptor_end {
                            super::nested::for_each_nested_item(
                                &bound.bound,
                                entry,
                                raw,
                                item_start,
                                &mut report,
                                |err| err,
                                |nested_descriptor,
                                 nested_entry,
                                 nested_raw,
                                 absolute_item_offset| {
                                    if nested_item_count >= nested_items.len() {
                                        return Err(DecodeError::new(
                                            "typed nested item count exceeds per-record bound",
                                            category,
                                            absolute_item_offset,
                                        )
                                        .with_frn(nested_entry.frn)
                                        .with_item(nested_entry.item_idx));
                                    }
                                    // absolute_item_offset is always ≥ BLOCK_HEADER_LEN
                                    // because it originates from a payload-relative offset
                                    // shifted by BLOCK_HEADER_LEN in the nested decode path.
                                    let nested_item_start = absolute_item_offset - BLOCK_HEADER_LEN;
                                    let nested_item_end = nested_item_start + nested_raw.len();
                                    debug_assert!(nested_item_end <= payload.len());
                                    nested_items[nested_item_count] = TypedNestedItemSpan {
                                        profile: nested_descriptor.key.profile,
                                        frn: nested_entry.frn,
                                        start: nested_item_start as u16,
                                        end: nested_item_end as u16,
                                    };
                                    nested_item_count += 1;
                                    Ok(())
                                },
                            )?;
                        }

                        if entry.has_unresolved_nested {
                            match bound.options().nested_policy() {
                                NestedTypedPolicy::RawFallback => {}
                                NestedTypedPolicy::RequireTyped => {
                                    return Err(DecodeError::new(
                                        "typed nested coupling unavailable for item",
                                        category,
                                        item_start + BLOCK_HEADER_LEN,
                                    )
                                    .with_frn(entry.frn)
                                    .with_item(entry.item_idx));
                                }
                            }
                        }
                        Ok(())
                    },
                )
                .map_err(TypedDecodeError::from)
                .and_then(|()| {
                    sink.on_record(RecordRef::new(
                        bound.binding(),
                        payload,
                        &frn_to_item_span[..record_frn_slice_len],
                        &touched_frn_slots[..touched_frn_count],
                        &nested_items[..nested_item_count],
                    ))
                    .map_err(TypedDecodeError::Sink)
                });

                // Always clear touched spans so the thread-local scratch is
                // clean for the next record (or the next decode call after an
                // error). This is required because raw_item() relies solely
                // on span.is_present() without a binary_search guard.
                for &frn in &touched_frn_slots[..touched_frn_count] {
                    frn_to_item_span[usize::from(frn)] = TypedItemSpan::EMPTY;
                }

                record_result?;
                record_count += 1;
                Ok(())
            },
        )?;
        Ok(TypedBlockDecodeOutcome {
            stats: BlockDecodeStats::new(block_prefix.len, report),
            record_count,
        })
    })
}

#[cold]
#[inline(never)]
fn typed_item_bounds_error(
    entry: &super::DecodedFrnDispatchEntry,
    category: u8,
    item_start: usize,
) -> DecodeError {
    DecodeError::new(
        "typed record FRN or present count exceeds per-record bound",
        category,
        item_start + BLOCK_HEADER_LEN,
    )
    .with_frn(entry.frn)
    .with_item(entry.item_idx)
}
