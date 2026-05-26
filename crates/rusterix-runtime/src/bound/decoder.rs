use super::{BoundDecoder, decode_stream_blocks, event_decode_error_with_stream_offset};
use crate::decode::{
    self as dispatch, DecodedDataBlockView, DecodedFrnDispatchEntry, ResolvedDispatchCase,
    ResolvedRecordDispatch, ResolvedUapSelector, decode_error_for_invalid_fspec,
    decode_events_in_block_for_descriptor, decode_events_in_block_prefix_for_descriptor,
    decode_view_block_for_descriptor, execute_variable_item_boundary, parse_fspec_frn_list,
    parse_fspec_presence, selector_case_idx_from_value,
};
use crate::{
    BLOCK_HEADER_LEN, Binding, BlockDecodeStats, CodecOptions, DecodeError, DecodeEventSink,
    DecodeReport, EventDecodeError, FRN_MISSING_SENTINEL, MAX_PRESENT_FRNS, StreamDecodeStats,
};
use rusterix_core::{FspecDispatchInvalid, RuntimeSpecDescriptor, SelectorBitSlice};

impl<'spec> BoundDecoder<'spec> {
    pub const fn binding(&self) -> Binding {
        self.binding
    }

    pub(crate) const fn descriptor(&self) -> &'spec RuntimeSpecDescriptor {
        self.resolved.descriptor
    }

    pub const fn options(&self) -> CodecOptions {
        self.options
    }

    pub(crate) fn resolved_uap_cases(&self) -> &[ResolvedDispatchCase] {
        &self.resolved.resolved_uap_cases
    }

    pub(crate) fn resolved_uap_selector(&self) -> Option<&ResolvedUapSelector> {
        self.resolved.resolved_uap_selector.as_ref()
    }

    pub(crate) fn nested_descriptors(&self) -> &[crate::ResolvedNestedDescriptor<'spec>] {
        &self.resolved.nested_descriptors
    }

    pub fn decode_events_in_block<S: DecodeEventSink>(
        &self,
        bytes: &[u8],
        sink: &mut S,
    ) -> Result<usize, EventDecodeError<S::Error>> {
        self.decode_events_in_block_with_report(bytes, sink)
            .map(|outcome| outcome.consumed)
    }

    pub fn decode_events_in_stream<S: DecodeEventSink>(
        &self,
        bytes: &[u8],
        sink: &mut S,
    ) -> Result<StreamDecodeStats, EventDecodeError<S::Error>> {
        decode_stream_blocks(
            bytes,
            |chunk| {
                decode_events_in_block_prefix_for_descriptor(self, chunk, sink)
                    .map(|outcome| outcome.consumed)
            },
            event_decode_error_with_stream_offset,
            |offset| {
                EventDecodeError::Decode(DecodeError::new(
                    "decoder consumed zero bytes",
                    self.binding().category,
                    offset,
                ))
            },
        )
    }

    pub fn decode_events_in_block_with_report<S: DecodeEventSink>(
        &self,
        bytes: &[u8],
        sink: &mut S,
    ) -> Result<BlockDecodeStats, EventDecodeError<S::Error>> {
        decode_events_in_block_for_descriptor(self, bytes, sink)
    }

    pub fn decode_view_block<'data>(
        &self,
        bytes: &'data [u8],
    ) -> Result<DecodedDataBlockView<'spec, 'data>, DecodeError> {
        self.decode_view_block_with_report(bytes)
            .map(|(view, _report)| view)
    }

    pub fn decode_view_block_with_report<'data>(
        &self,
        bytes: &'data [u8],
    ) -> Result<(DecodedDataBlockView<'spec, 'data>, DecodeReport), DecodeError> {
        decode_view_block_for_descriptor(self, bytes)
    }

    #[inline(always)]
    pub(crate) fn nested_descriptor_indexes_for_entry(
        &self,
        entry: &DecodedFrnDispatchEntry,
    ) -> &[u16] {
        self.resolved.nested_descriptor_indexes_for_entry(entry)
    }

    /// Returns the field specs for the given dispatch entries slice.
    ///
    /// In the common single-UAP-case path this is O(1). For multi-case
    /// selectors it scans cases by pointer identity.
    #[inline(always)]
    pub(crate) fn field_specs_for_entries(
        &self,
        entries: &[DecodedFrnDispatchEntry],
    ) -> &[dispatch::DecodedFieldCallbackSpec] {
        for case in self.resolved_uap_cases() {
            if core::ptr::eq(case.decoded_dispatch_entries.as_ref(), entries) {
                return &case.field_specs;
            }
        }
        &[]
    }

    #[inline(always)]
    fn resolve_selector_case_idx(
        &self,
        payload: &[u8],
        record_items_offset: usize,
        present_frns: &[u16; MAX_PRESENT_FRNS],
        present_count: usize,
        cases: &[ResolvedDispatchCase],
        selector: &ResolvedUapSelector,
    ) -> Result<usize, DecodeError> {
        let base_case_idx = usize::from(selector.default_case_idx);
        let base_case = cases.get(base_case_idx).ok_or_else(|| {
            DecodeError::new(
                "UAP selector default case index out of bounds",
                self.descriptor().key.category,
                record_items_offset + BLOCK_HEADER_LEN,
            )
            .with_frn(selector.selector_frn)
            .with_item(selector.selector_item_idx)
        })?;
        let mut cursor = record_items_offset;
        let mut selector_raw = None::<&[u8]>;

        for present_idx in 0..present_count {
            let frn = *present_frns.get(present_idx).ok_or_else(|| {
                DecodeError::new(
                    "present FRN list out of bounds",
                    self.descriptor().key.category,
                    cursor + BLOCK_HEADER_LEN,
                )
            })?;
            if frn > selector.selector_frn {
                break;
            }
            let frn_usize = usize::from(frn);
            let dispatch_idx = *base_case
                .frn_to_dispatch_idx
                .get(frn_usize)
                .ok_or_else(|| {
                    DecodeError::new(
                        "present FRN exceeds UAP case FRN map bounds",
                        self.descriptor().key.category,
                        cursor + BLOCK_HEADER_LEN,
                    )
                    .with_frn(frn)
                })?;
            if dispatch_idx == FRN_MISSING_SENTINEL {
                let invalid = base_case
                    .frn_missing_invalid
                    .get(frn_usize)
                    .copied()
                    .unwrap_or(FspecDispatchInvalid::Undefined);
                return Err(decode_error_for_invalid_fspec(
                    invalid,
                    self.descriptor().key.category,
                    cursor + BLOCK_HEADER_LEN,
                    frn,
                ));
            }
            let entry = base_case
                .decoded_dispatch_entries
                .get(usize::from(dispatch_idx))
                .ok_or_else(|| {
                    DecodeError::new(
                        "present dispatch entry index out of bounds",
                        self.descriptor().key.category,
                        cursor + BLOCK_HEADER_LEN,
                    )
                    .with_frn(frn)
                })?;
            let item_start = cursor;
            let item_end = if entry.variable {
                execute_variable_item_boundary(
                    self.descriptor(),
                    payload,
                    item_start,
                    entry,
                    self.descriptor().key.category,
                )?
            } else {
                item_start
                    .checked_add(entry.fixed_size_bytes)
                    .ok_or_else(|| {
                        DecodeError::new(
                            "item boundary overflow",
                            self.descriptor().key.category,
                            item_start + BLOCK_HEADER_LEN,
                        )
                        .with_frn(entry.frn)
                        .with_item(entry.item_idx)
                    })?
            };
            let raw = payload.get(item_start..item_end).ok_or_else(|| {
                let context = if entry.variable {
                    "variable item bounds exceed payload"
                } else {
                    "truncated fixed-size item"
                };
                DecodeError::new(
                    context,
                    self.descriptor().key.category,
                    item_start + BLOCK_HEADER_LEN,
                )
                .with_frn(entry.frn)
                .with_item(entry.item_idx)
            })?;

            if frn == selector.selector_frn {
                if entry.item_idx != selector.selector_item_idx {
                    return Err(DecodeError::new(
                        "selector FRN does not map to selector item index in UAP base case",
                        self.descriptor().key.category,
                        item_start + BLOCK_HEADER_LEN,
                    )
                    .with_frn(entry.frn)
                    .with_item(entry.item_idx));
                }
                selector_raw = Some(raw);
                break;
            }

            cursor = item_end;
        }

        let selector_raw = selector_raw.ok_or_else(|| {
            DecodeError::new(
                "selector FRN not present in record FSPEC",
                self.descriptor().key.category,
                record_items_offset + BLOCK_HEADER_LEN,
            )
            .with_frn(selector.selector_frn)
            .with_item(selector.selector_item_idx)
        })?;
        let selector_value = SelectorBitSlice::new(
            selector_raw,
            selector.selector_bit_offset,
            selector.selector_bit_len,
        )
        .to_u64()
        .ok_or_else(|| {
            DecodeError::new(
                "failed to extract selector bits from selector item",
                self.descriptor().key.category,
                record_items_offset + BLOCK_HEADER_LEN,
            )
            .with_frn(selector.selector_frn)
            .with_item(selector.selector_item_idx)
        })?;

        Ok(selector_case_idx_from_value(selector, selector_value))
    }

    #[inline(always)]
    #[allow(unsafe_code)]
    pub(crate) fn resolve_record_dispatch<'a>(
        &'a self,
        payload: &[u8],
        record_offset: usize,
        present_dispatch_idxs: &mut [u16; MAX_PRESENT_FRNS],
        present_frns: &mut [u16; MAX_PRESENT_FRNS],
    ) -> Result<ResolvedRecordDispatch<'a>, DecodeError> {
        if self.resolved.resolved_uap_selector.is_some() {
            return self.resolve_record_dispatch_with_selector(
                payload,
                record_offset,
                present_dispatch_idxs,
                present_frns,
            );
        }

        // Fast path: single UAP case, no selector.
        // SAFETY: resolved_uap_cases is validated non-empty at bind time
        // (resolve_uap_cases_and_selector returns Err for empty cases).
        let case = unsafe { self.resolved_uap_cases().get_unchecked(0) };
        let fspec_parse = parse_fspec_presence(
            payload,
            record_offset,
            case.fspec_dispatch_lut,
            self.descriptor().key.category,
            present_dispatch_idxs,
        )?;
        Ok(ResolvedRecordDispatch {
            fspec_len: fspec_parse.len,
            present_count: fspec_parse.present_count,
            decoded_dispatch_entries: case.decoded_dispatch_entries.as_ref(),
        })
    }

    #[cold]
    fn resolve_record_dispatch_with_selector<'a>(
        &'a self,
        payload: &[u8],
        record_offset: usize,
        present_dispatch_idxs: &mut [u16; MAX_PRESENT_FRNS],
        present_frns: &mut [u16; MAX_PRESENT_FRNS],
    ) -> Result<ResolvedRecordDispatch<'a>, DecodeError> {
        let category = self.descriptor().key.category;
        let cases = self.resolved_uap_cases();
        let selector = self.resolved_uap_selector().ok_or_else(|| {
            DecodeError::new(
                "expected UAP selector but none is configured",
                category,
                record_offset + BLOCK_HEADER_LEN,
            )
        })?;
        let max_fspec_bytes = cases
            .iter()
            .map(|case| case.fspec_dispatch_lut.len())
            .max()
            .unwrap_or(0);
        let fspec_parse = parse_fspec_frn_list(
            payload,
            record_offset,
            max_fspec_bytes,
            category,
            present_frns,
        )?;
        let case_idx = self.resolve_selector_case_idx(
            payload,
            record_offset + fspec_parse.len,
            present_frns,
            fspec_parse.present_count,
            cases,
            selector,
        )?;
        let case = cases.get(case_idx).ok_or_else(|| {
            DecodeError::new(
                "resolved UAP case index out of bounds",
                category,
                record_offset + BLOCK_HEADER_LEN,
            )
        })?;
        let case_max_fspec_bytes = case.fspec_dispatch_lut.len();
        if fspec_parse.len > case_max_fspec_bytes {
            return Err(DecodeError::new(
                "FSPEC exceeds resolved UAP case max_fspec_bytes",
                category,
                record_offset + case_max_fspec_bytes + BLOCK_HEADER_LEN,
            ));
        }
        for (present_slot, frn) in present_dispatch_idxs
            .iter_mut()
            .take(fspec_parse.present_count)
            .zip(present_frns.iter().take(fspec_parse.present_count))
        {
            let frn = *frn;
            let frn_usize = usize::from(frn);
            let dispatch_idx = *case.frn_to_dispatch_idx.get(frn_usize).ok_or_else(|| {
                DecodeError::new(
                    "present FRN exceeds UAP case FRN map bounds",
                    category,
                    record_offset + BLOCK_HEADER_LEN,
                )
                .with_frn(frn)
            })?;
            if dispatch_idx == FRN_MISSING_SENTINEL {
                let invalid = case
                    .frn_missing_invalid
                    .get(frn_usize)
                    .copied()
                    .unwrap_or(FspecDispatchInvalid::Undefined);
                return Err(decode_error_for_invalid_fspec(
                    invalid,
                    category,
                    record_offset + BLOCK_HEADER_LEN,
                    frn,
                ));
            }
            *present_slot = dispatch_idx;
        }
        Ok(ResolvedRecordDispatch {
            fspec_len: fspec_parse.len,
            present_count: fspec_parse.present_count,
            decoded_dispatch_entries: case.decoded_dispatch_entries.as_ref(),
        })
    }
}
