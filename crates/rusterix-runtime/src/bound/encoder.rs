use super::{
    BoundEncoder, encode_error_for_invalid_fspec, validate_nested_payload,
    validate_raw_record_bindings,
};
use crate::decode::{DecodedFrnDispatchEntry, selector_case_idx_from_value};
use crate::error::encode_error_from_decode;
use crate::{
    BLOCK_HEADER_LEN, Binding, CodecOptions, EncodeError, FRN_MISSING_SENTINEL,
    MAX_FSPEC_BYTES_SUPPORTED, MAX_PRESENT_FRNS, OwnedRawRecordSlots, RawRecord, RawRecordSlots,
};
use rusterix_core::{FspecDispatchInvalid, SelectorBitSlice};

const fn build_fspec_byte_lut() -> [u8; 128] {
    let mut lut = [0u8; 128];
    let mut bits = 0usize;
    while bits < 128 {
        let mut byte = 0u8;
        if (bits & 0x01) != 0 {
            byte |= 0x80;
        }
        if (bits & 0x02) != 0 {
            byte |= 0x40;
        }
        if (bits & 0x04) != 0 {
            byte |= 0x20;
        }
        if (bits & 0x08) != 0 {
            byte |= 0x10;
        }
        if (bits & 0x10) != 0 {
            byte |= 0x08;
        }
        if (bits & 0x20) != 0 {
            byte |= 0x04;
        }
        if (bits & 0x40) != 0 {
            byte |= 0x02;
        }
        lut[bits] = byte;
        bits += 1;
    }
    lut
}

const FSPEC_BYTE_LUT: [u8; 128] = build_fspec_byte_lut();

impl<'spec> BoundEncoder<'spec> {
    pub const fn binding(&self) -> Binding {
        self.binding
    }

    pub const fn options(&self) -> CodecOptions {
        self.options
    }

    pub fn encode_block_from_raw<'a>(
        &self,
        records: &[RawRecordSlots<'a>],
    ) -> Result<Vec<u8>, EncodeError> {
        let mut out = Vec::new();
        self.encode_block_from_raw_into(records, &mut out)?;
        Ok(out)
    }

    pub fn encode_block(&self, records: &[RawRecord]) -> Result<Vec<u8>, EncodeError> {
        let mut out = Vec::new();
        self.encode_block_into(records, &mut out)?;
        Ok(out)
    }

    pub fn encode_block_slots(
        &self,
        records: &[OwnedRawRecordSlots],
    ) -> Result<Vec<u8>, EncodeError> {
        let mut out = Vec::new();
        self.encode_block_slots_into(records, &mut out)?;
        Ok(out)
    }

    pub fn encode_block_slot_refs(
        &self,
        records: &[&OwnedRawRecordSlots],
    ) -> Result<Vec<u8>, EncodeError> {
        let mut out = Vec::new();
        self.encode_block_slot_refs_into(records, &mut out)?;
        Ok(out)
    }

    pub fn encode_block_from_raw_into(
        &self,
        records: &[RawRecordSlots<'_>],
        out: &mut Vec<u8>,
    ) -> Result<(), EncodeError> {
        self.encode_block_generic_into(
            records,
            out,
            |this, record_idx, record_slots, out, block_start| {
                this.encode_record_from_slot_access(
                    record_idx,
                    record_slots.first().is_some_and(Option::is_some),
                    record_slots
                        .iter()
                        .enumerate()
                        .skip(1)
                        .filter_map(|(frn, raw)| raw.as_deref().map(|raw_item| (frn, raw_item))),
                    |frn| record_slots.get(frn).and_then(Option::as_deref),
                    out,
                    block_start,
                )
            },
        )
    }

    pub fn encode_block_into(
        &self,
        records: &[RawRecord],
        out: &mut Vec<u8>,
    ) -> Result<(), EncodeError> {
        validate_raw_record_bindings(
            self.binding(),
            self.resolved.descriptor,
            records,
            0,
            "record binding mismatch",
        )?;
        self.encode_block_raw_records_into(records, out)
    }

    pub fn encode_block_slots_into(
        &self,
        records: &[OwnedRawRecordSlots],
        out: &mut Vec<u8>,
    ) -> Result<(), EncodeError> {
        let start = out.len();
        let result = (|| -> Result<(), EncodeError> {
            let block_start = out.len();
            out.push(self.binding.category);
            out.push(0);
            out.push(0);

            for (record_idx, record_slots) in records.iter().enumerate() {
                self.encode_record_from_owned_slots(record_idx, record_slots, out, block_start)?;
            }

            let block_len = out.len() - block_start;
            let block_len_u16 = u16::try_from(block_len).map_err(|_| {
                EncodeError::new(
                    "encoded block length exceeds u16::MAX",
                    self.binding.category,
                    1,
                )
            })?;
            out[block_start + 1] = ((block_len_u16 >> 8) & 0xFF) as u8;
            out[block_start + 2] = (block_len_u16 & 0xFF) as u8;
            Ok(())
        })();
        if let Err(err) = result {
            out.truncate(start);
            return Err(err);
        }
        Ok(())
    }

    pub fn encode_block_slot_refs_into(
        &self,
        records: &[&OwnedRawRecordSlots],
        out: &mut Vec<u8>,
    ) -> Result<(), EncodeError> {
        self.encode_block_generic_into(
            records,
            out,
            |this, record_idx, record_slots, out, block_start| {
                this.encode_record_from_owned_slots(record_idx, record_slots, out, block_start)
            },
        )
    }

    fn encode_block_generic_into<T, F>(
        &self,
        records: &[T],
        out: &mut Vec<u8>,
        mut encode_record: F,
    ) -> Result<(), EncodeError>
    where
        F: FnMut(&Self, usize, &T, &mut Vec<u8>, usize) -> Result<(), EncodeError>,
    {
        let start = out.len();
        let result = (|| -> Result<(), EncodeError> {
            let block_start = out.len();
            out.push(self.binding.category);
            out.push(0);
            out.push(0);

            for (record_idx, record_slots) in records.iter().enumerate() {
                encode_record(self, record_idx, record_slots, out, block_start)?;
            }

            let block_len = out.len() - block_start;
            let block_len_u16 = u16::try_from(block_len).map_err(|_| {
                EncodeError::new(
                    "encoded block length exceeds u16::MAX",
                    self.binding.category,
                    1,
                )
            })?;
            out[block_start + 1] = ((block_len_u16 >> 8) & 0xFF) as u8;
            out[block_start + 2] = (block_len_u16 & 0xFF) as u8;
            Ok(())
        })();
        if let Err(err) = result {
            out.truncate(start);
            return Err(err);
        }
        Ok(())
    }

    pub(crate) fn encode_block_raw_records_into(
        &self,
        records: &[RawRecord],
        out: &mut Vec<u8>,
    ) -> Result<(), EncodeError> {
        self.encode_block_generic_into(
            records,
            out,
            |this, record_idx, record, out, block_start| {
                this.encode_record_from_owned_slots(record_idx, record.slots(), out, block_start)
            },
        )
    }

    fn encode_record_from_slot_access<'a, I, F>(
        &self,
        record_idx: usize,
        slot0_present: bool,
        present_slots: I,
        mut raw_by_frn: F,
        out: &mut Vec<u8>,
        block_start: usize,
    ) -> Result<(), EncodeError>
    where
        I: Iterator<Item = (usize, &'a [u8])>,
        F: FnMut(usize) -> Option<&'a [u8]>,
    {
        let category = self.binding.category;
        let record_offset = out.len() - block_start;
        if slot0_present {
            return Err(
                EncodeError::new("slot 0 must be absent", category, record_offset)
                    .with_record(record_idx)
                    .with_frn(0),
            );
        }

        let case_idx = self.resolve_record_case_idx_from_lookup(
            record_idx,
            record_offset - BLOCK_HEADER_LEN,
            &mut raw_by_frn,
        )?;
        let case = self
            .resolved
            .resolved_uap_cases
            .get(case_idx)
            .ok_or_else(|| {
                EncodeError::new(
                    "resolved UAP case index out of bounds",
                    category,
                    record_offset,
                )
                .with_record(record_idx)
            })?;

        let mut fspec = [0_u8; MAX_FSPEC_BYTES_SUPPORTED];
        let mut present_frns = [0_u16; MAX_PRESENT_FRNS];
        let mut present_dispatch_idxs = [0_u16; MAX_PRESENT_FRNS];
        let mut present_count = 0usize;
        let mut highest_fspec_frn = 0u16;
        for (frn_idx, raw_item) in present_slots {
            let frn = u16::try_from(frn_idx).map_err(|_| {
                EncodeError::new("record FRN index exceeds u16", category, record_offset)
                    .with_record(record_idx)
            })?;
            if raw_item.is_empty() {
                return Err(
                    EncodeError::new("empty raw item is invalid", category, record_offset)
                        .with_record(record_idx)
                        .with_frn(frn),
                );
            }
            let frn_usize = usize::from(frn);
            let dispatch_idx = *case.frn_to_dispatch_idx.get(frn_usize).ok_or_else(|| {
                EncodeError::new(
                    "present FRN exceeds resolved UAP case FRN map bounds",
                    category,
                    record_offset,
                )
                .with_record(record_idx)
                .with_frn(frn)
            })?;
            if dispatch_idx == FRN_MISSING_SENTINEL {
                let invalid = case
                    .frn_missing_invalid
                    .get(frn_usize)
                    .copied()
                    .unwrap_or(FspecDispatchInvalid::Undefined);
                return Err(encode_error_for_invalid_fspec(
                    invalid,
                    frn,
                    category,
                    record_offset,
                    record_idx,
                ));
            }
            if present_count >= present_frns.len() {
                return Err(EncodeError::new(
                    "too many present FRNs in record",
                    category,
                    record_offset,
                )
                .with_record(record_idx));
            }
            present_frns[present_count] = frn;
            present_dispatch_idxs[present_count] = dispatch_idx;
            present_count += 1;

            if frn > highest_fspec_frn {
                highest_fspec_frn = frn;
            }
            let byte_idx = (frn_usize - 1) / 7;
            let bit_idx = (frn_usize - 1) % 7;
            let Some(byte) = fspec.get_mut(byte_idx) else {
                return Err(EncodeError::new(
                    "FSPEC exceeds resolved UAP case max_fspec_bytes",
                    category,
                    record_offset,
                )
                .with_record(record_idx)
                .with_frn(frn));
            };
            *byte |= 0x80_u8 >> bit_idx;
        }

        let mut fspec_len = 1usize;
        if present_count > 0 {
            let highest_frn_usize = usize::from(highest_fspec_frn);
            if highest_frn_usize > case.fspec_dispatch_lut.len() * 7 {
                return Err(EncodeError::new(
                    "FSPEC exceeds resolved UAP case max_fspec_bytes",
                    category,
                    record_offset,
                )
                .with_record(record_idx)
                .with_frn(highest_fspec_frn));
            }
            fspec_len = (highest_frn_usize - 1) / 7 + 1;
        }

        for byte in fspec.iter_mut().take(fspec_len.saturating_sub(1)) {
            *byte |= 0x01;
        }
        out.extend_from_slice(&fspec[..fspec_len]);

        for (&frn, &dispatch_idx) in present_frns
            .iter()
            .zip(present_dispatch_idxs.iter())
            .take(present_count)
        {
            let frn_usize = usize::from(frn);
            let entry = case
                .decoded_dispatch_entries
                .get(usize::from(dispatch_idx))
                .ok_or_else(|| {
                    EncodeError::new(
                        "present dispatch entry index out of bounds",
                        category,
                        record_offset,
                    )
                    .with_record(record_idx)
                    .with_frn(frn)
                })?;
            let raw = raw_by_frn(frn_usize).ok_or_else(|| {
                EncodeError::new(
                    "present FRN missing from record during encode emission",
                    category,
                    record_offset,
                )
                .with_record(record_idx)
                .with_frn(frn)
            })?;
            let item_offset = out.len() - block_start - BLOCK_HEADER_LEN;
            if !entry.variable && entry.nested_descriptor_start == entry.nested_descriptor_end {
                if raw.len() != entry.fixed_size_bytes {
                    return Err(EncodeError::new(
                        "invalid fixed-size item length",
                        category,
                        item_offset + BLOCK_HEADER_LEN,
                    )
                    .with_record(record_idx)
                    .with_frn(entry.frn)
                    .with_item(entry.item_idx));
                }
                out.extend_from_slice(raw);
                continue;
            }

            self.encode_item(record_idx, entry, raw, item_offset)?;
            out.extend_from_slice(raw);
        }

        Ok(())
    }

    fn encode_record_from_owned_slots(
        &self,
        record_idx: usize,
        record_slots: &OwnedRawRecordSlots,
        out: &mut Vec<u8>,
        block_start: usize,
    ) -> Result<(), EncodeError> {
        let category = self.binding.category;
        let record_offset = out.len() - block_start;
        let presence = record_slots.presence_bitmap();
        if (presence & 1u64) != 0 {
            return Err(
                EncodeError::new("slot 0 must be absent", category, record_offset)
                    .with_record(record_idx)
                    .with_frn(0),
            );
        }

        let case_idx = if self.resolved.resolved_uap_selector.is_none() {
            0usize
        } else {
            let mut raw_by_frn = |frn| record_slots.get(frn);
            self.resolve_record_case_idx_from_lookup(
                record_idx,
                record_offset - BLOCK_HEADER_LEN,
                &mut raw_by_frn,
            )?
        };
        let case = self
            .resolved
            .resolved_uap_cases
            .get(case_idx)
            .ok_or_else(|| {
                EncodeError::new(
                    "resolved UAP case index out of bounds",
                    category,
                    record_offset,
                )
                .with_record(record_idx)
            })?;

        let max_fspec_bytes = case.fspec_dispatch_lut.len();
        let present_bits = presence & !1u64;
        let present_count = present_bits.count_ones() as usize;
        if present_count > MAX_PRESENT_FRNS {
            return Err(EncodeError::new(
                "too many present FRNs in record",
                category,
                record_offset,
            )
            .with_record(record_idx));
        }

        // Pre-compute exact FSPEC length from bitmap to avoid post-hoc compaction.
        let highest_frn = record_slots.highest_present_frn();
        let fspec_len = if highest_frn == 0 {
            1usize
        } else {
            let h = usize::from(highest_frn);
            if h > max_fspec_bytes * 7 {
                return Err(EncodeError::new(
                    "FSPEC exceeds resolved UAP case max_fspec_bytes",
                    category,
                    record_offset,
                )
                .with_record(record_idx)
                .with_frn(highest_frn));
            }
            (h - 1) / 7 + 1
        };

        // Write exact-size FSPEC placeholder (no excess bytes to compact later).
        let fspec_start = out.len();
        out.resize(fspec_start + fspec_len, 0);

        let mut fspec_bits = present_bits >> 1;
        for i in 0..fspec_len {
            let mut octet = FSPEC_BYTE_LUT[(fspec_bits & 0x7f) as usize];
            if i + 1 != fspec_len {
                octet |= 0x01;
            }
            out[fspec_start + i] = octet;
            fspec_bits >>= 7;
        }

        // Single pass over present slots: validate and immediately emit each
        // item payload. FSPEC bytes were precomputed from the bitmap above.
        for (frn, raw_item) in record_slots.present_items() {
            if raw_item.is_empty() {
                out.truncate(fspec_start);
                return Err(
                    EncodeError::new("empty raw item is invalid", category, record_offset)
                        .with_record(record_idx)
                        .with_frn(frn),
                );
            }

            let frn_usize = usize::from(frn);
            if frn_usize >= case.frn_to_dispatch_idx.len() {
                out.truncate(fspec_start);
                return Err(EncodeError::new(
                    "present FRN exceeds resolved UAP case FRN map bounds",
                    category,
                    record_offset,
                )
                .with_record(record_idx)
                .with_frn(frn));
            }
            let dispatch_idx = case.frn_to_dispatch_idx[frn_usize];
            if dispatch_idx == FRN_MISSING_SENTINEL {
                out.truncate(fspec_start);
                let invalid = case
                    .frn_missing_invalid
                    .get(frn_usize)
                    .copied()
                    .unwrap_or(FspecDispatchInvalid::Undefined);
                return Err(encode_error_for_invalid_fspec(
                    invalid,
                    frn,
                    category,
                    record_offset,
                    record_idx,
                ));
            }

            // Emit item payload immediately.
            let dispatch_idx_usize = usize::from(dispatch_idx);
            let entry = &case.decoded_dispatch_entries[dispatch_idx_usize];
            let item_offset = out.len() - block_start - BLOCK_HEADER_LEN;
            if !entry.variable && entry.nested_descriptor_start == entry.nested_descriptor_end {
                if raw_item.len() != entry.fixed_size_bytes {
                    out.truncate(fspec_start);
                    return Err(EncodeError::new(
                        "invalid fixed-size item length",
                        category,
                        item_offset + BLOCK_HEADER_LEN,
                    )
                    .with_record(record_idx)
                    .with_frn(entry.frn)
                    .with_item(entry.item_idx));
                }
                out.extend_from_slice(raw_item);
                continue;
            }
            if let Err(err) = self.encode_item(record_idx, entry, raw_item, item_offset) {
                out.truncate(fspec_start);
                return Err(err);
            }
            out.extend_from_slice(raw_item);
        }

        Ok(())
    }

    fn resolve_record_case_idx_from_lookup<'a, F>(
        &self,
        record_idx: usize,
        payload_offset: usize,
        raw_by_frn: &mut F,
    ) -> Result<usize, EncodeError>
    where
        F: FnMut(usize) -> Option<&'a [u8]>,
    {
        let selector = match self.resolved.resolved_uap_selector.as_ref() {
            Some(selector) => selector,
            None => return Ok(0),
        };

        let base_case_idx = usize::from(selector.default_case_idx);
        let case = self
            .resolved
            .resolved_uap_cases
            .get(base_case_idx)
            .ok_or_else(|| {
                EncodeError::new(
                    "UAP selector default case index out of bounds",
                    self.binding.category,
                    payload_offset + BLOCK_HEADER_LEN,
                )
                .with_record(record_idx)
            })?;
        let selector_frn = usize::from(selector.selector_frn);
        let dispatch_idx = *case.frn_to_dispatch_idx.get(selector_frn).ok_or_else(|| {
            EncodeError::new(
                "selector FRN exceeds resolved UAP case FRN map bounds",
                self.binding.category,
                payload_offset + BLOCK_HEADER_LEN,
            )
            .with_record(record_idx)
            .with_frn(selector.selector_frn)
        })?;
        if dispatch_idx == FRN_MISSING_SENTINEL {
            let invalid = case
                .frn_missing_invalid
                .get(selector_frn)
                .copied()
                .unwrap_or(FspecDispatchInvalid::Undefined);
            return Err(encode_error_for_invalid_fspec(
                invalid,
                selector.selector_frn,
                self.binding.category,
                payload_offset + BLOCK_HEADER_LEN,
                record_idx,
            ));
        }
        let entry = case
            .decoded_dispatch_entries
            .get(usize::from(dispatch_idx))
            .ok_or_else(|| {
                EncodeError::new(
                    "selector FRN does not map to selector item index in UAP base case",
                    self.binding.category,
                    payload_offset + BLOCK_HEADER_LEN,
                )
                .with_record(record_idx)
                .with_frn(selector.selector_frn)
            })?;
        if entry.item_idx != selector.selector_item_idx {
            return Err(EncodeError::new(
                "selector FRN does not map to selector item index in UAP base case",
                self.binding.category,
                payload_offset + BLOCK_HEADER_LEN,
            )
            .with_record(record_idx)
            .with_frn(selector.selector_frn)
            .with_item(selector.selector_item_idx));
        }

        let raw_selector = raw_by_frn(selector_frn).ok_or_else(|| {
            EncodeError::new(
                "selector FRN not present in record slots",
                self.binding.category,
                payload_offset + BLOCK_HEADER_LEN,
            )
            .with_record(record_idx)
            .with_frn(selector.selector_frn)
            .with_item(selector.selector_item_idx)
        })?;
        let selector_value = SelectorBitSlice::new(
            raw_selector,
            selector.selector_bit_offset,
            selector.selector_bit_len,
        )
        .to_u64()
        .ok_or_else(|| {
            EncodeError::new(
                "failed to extract selector bits from selector item",
                self.binding.category,
                payload_offset + BLOCK_HEADER_LEN,
            )
            .with_record(record_idx)
            .with_frn(selector.selector_frn)
            .with_item(selector.selector_item_idx)
        })?;

        Ok(selector_case_idx_from_value(selector, selector_value))
    }

    fn encode_item(
        &self,
        record_idx: usize,
        entry: &DecodedFrnDispatchEntry,
        raw: &[u8],
        item_offset: usize,
    ) -> Result<(), EncodeError> {
        let category = self.binding.category;
        if entry.variable {
            let mut cursor = 0usize;
            (self.resolved.descriptor.decode_variable_item_boundary)(
                entry.item_idx,
                raw,
                &mut cursor,
            )
            .map_err(|err| {
                EncodeError::new(
                    "variable item boundary function failed",
                    category,
                    item_offset + BLOCK_HEADER_LEN + err.offset,
                )
                .with_record(record_idx)
                .with_frn(entry.frn)
                .with_item(entry.item_idx)
            })?;
            if cursor == 0 {
                return Err(EncodeError::new(
                    "variable item boundary consumed zero bytes",
                    category,
                    item_offset + BLOCK_HEADER_LEN,
                )
                .with_record(record_idx)
                .with_frn(entry.frn)
                .with_item(entry.item_idx));
            }
            if cursor != raw.len() {
                return Err(EncodeError::new(
                    "variable item does not consume entire raw payload",
                    category,
                    item_offset + BLOCK_HEADER_LEN,
                )
                .with_record(record_idx)
                .with_frn(entry.frn)
                .with_item(entry.item_idx));
            }
        } else if raw.len() != entry.fixed_size_bytes {
            return Err(EncodeError::new(
                "invalid fixed-size item length",
                category,
                item_offset + BLOCK_HEADER_LEN,
            )
            .with_record(record_idx)
            .with_frn(entry.frn)
            .with_item(entry.item_idx));
        }

        if entry.nested_descriptor_start != entry.nested_descriptor_end {
            for nested_idx in self.resolved.nested_descriptor_indexes_for_entry(entry) {
                let nested = self
                    .resolved
                    .nested_descriptors
                    .get(usize::from(*nested_idx))
                    .ok_or_else(|| {
                        EncodeError::new(
                            "invalid nested descriptor index",
                            category,
                            item_offset + BLOCK_HEADER_LEN,
                        )
                        .with_record(record_idx)
                        .with_frn(entry.frn)
                        .with_item(entry.item_idx)
                    })?;
                validate_nested_payload(nested, category, raw, item_offset, self.options)
                    .map_err(|err| encode_error_from_decode(record_idx, err))?;
            }
        }

        Ok(())
    }
}
