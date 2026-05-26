use super::{NestedDescriptorLookup, NestedDescriptorRange, ResolvedNestedDescriptor};
use crate::{
    BLOCK_HEADER_LEN, DecodeError, FRN_MISSING_SENTINEL, FSPEC_RFS_FRN_CONTEXT,
    FSPEC_SPARE_UNDEFINED_FRN_CONTEXT, FSPEC_UNDEFINED_FRN_CONTEXT, MAX_FSPEC_BYTES_SUPPORTED,
    MAX_PRESENT_FRNS,
};
use rusterix_core::{
    FspecDispatchInvalid, FspecDispatchRun, RuntimeSpecDescriptor, UapCaseDescriptor,
    UapSelectorDescriptor,
};

#[inline(always)]
pub(crate) fn decode_error_for_invalid_fspec(
    invalid: FspecDispatchInvalid,
    category: u8,
    offset: usize,
    frn: u16,
) -> DecodeError {
    match invalid {
        FspecDispatchInvalid::None => {
            DecodeError::new("invalid FSPEC dispatch run state", category, offset)
        }
        FspecDispatchInvalid::Undefined => {
            DecodeError::new(FSPEC_UNDEFINED_FRN_CONTEXT, category, offset).with_frn(frn)
        }
        FspecDispatchInvalid::Spare => {
            DecodeError::new(FSPEC_SPARE_UNDEFINED_FRN_CONTEXT, category, offset).with_frn(frn)
        }
        FspecDispatchInvalid::Rfs => {
            DecodeError::new(FSPEC_RFS_FRN_CONTEXT, category, offset).with_frn(frn)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FspecParse {
    pub(crate) len: usize,
    pub(crate) present_count: usize,
}

#[inline(always)]
pub(crate) fn parse_fspec_frn_list(
    payload: &[u8],
    record_offset: usize,
    max_fspec_bytes: usize,
    category: u8,
    present_frns: &mut [u16; MAX_PRESENT_FRNS],
) -> Result<FspecParse, DecodeError> {
    if max_fspec_bytes == 0 || max_fspec_bytes > MAX_FSPEC_BYTES_SUPPORTED {
        return Err(DecodeError::new(
            "unsupported generated max_fspec_bytes",
            category,
            record_offset + BLOCK_HEADER_LEN,
        ));
    }

    let mut cursor = record_offset;
    let mut fspec_byte_idx = 0usize;
    let mut present_count = 0usize;

    loop {
        if fspec_byte_idx >= max_fspec_bytes {
            return Err(DecodeError::new(
                "FSPEC exceeds generated max_fspec_bytes",
                category,
                cursor + BLOCK_HEADER_LEN,
            ));
        }
        let byte = *payload.get(cursor).ok_or_else(|| {
            DecodeError::new("truncated FSPEC", category, cursor + BLOCK_HEADER_LEN)
        })?;
        for bit_idx in 0..7 {
            let mask = 0x80_u8 >> bit_idx;
            if (byte & mask) == 0 {
                continue;
            }
            if present_count >= present_frns.len() {
                return Err(DecodeError::new(
                    "present FRN list overflow",
                    category,
                    cursor + BLOCK_HEADER_LEN,
                ));
            }
            let frn = fspec_byte_idx
                .checked_mul(7)
                .and_then(|base| base.checked_add(bit_idx + 1))
                .ok_or_else(|| {
                    DecodeError::new("FSPEC FRN overflow", category, cursor + BLOCK_HEADER_LEN)
                })?;
            let frn_u16 = u16::try_from(frn).map_err(|_| {
                DecodeError::new(
                    "FSPEC FRN exceeds u16 capacity",
                    category,
                    cursor + BLOCK_HEADER_LEN,
                )
            })?;
            present_frns[present_count] = frn_u16;
            present_count += 1;
        }
        cursor += 1;
        fspec_byte_idx += 1;
        if (byte & 0x01) == 0 {
            break;
        }
    }

    Ok(FspecParse {
        len: cursor - record_offset,
        present_count,
    })
}

#[inline(always)]
pub(crate) fn selector_case_idx_from_value(
    selector: &ResolvedUapSelector,
    selector_value: u64,
) -> usize {
    for mapping in selector.cases.iter() {
        if mapping.value == selector_value {
            return usize::from(mapping.case_idx);
        }
    }
    usize::from(selector.default_case_idx)
}

#[inline(always)]
#[allow(unsafe_code)]
pub(crate) fn parse_fspec_presence(
    payload: &[u8],
    record_offset: usize,
    fspec_dispatch_lut: &[[FspecDispatchRun; 256]],
    category: u8,
    present_dispatch_idxs: &mut [u16; MAX_PRESENT_FRNS],
) -> Result<FspecParse, DecodeError> {
    let max_fspec_bytes = fspec_dispatch_lut.len();
    if max_fspec_bytes == 0 || max_fspec_bytes > MAX_FSPEC_BYTES_SUPPORTED {
        return Err(DecodeError::new(
            "unsupported generated max_fspec_bytes",
            category,
            record_offset + BLOCK_HEADER_LEN,
        ));
    }

    let mut cursor = record_offset;
    let mut fspec_byte_idx = 0usize;
    let mut present_count = 0usize;

    loop {
        if fspec_byte_idx >= max_fspec_bytes {
            return Err(DecodeError::new(
                "FSPEC exceeds generated max_fspec_bytes",
                category,
                cursor + BLOCK_HEADER_LEN,
            ));
        }

        if cursor >= payload.len() {
            return Err(DecodeError::new(
                "truncated FSPEC",
                category,
                cursor + BLOCK_HEADER_LEN,
            ));
        }

        // SAFETY: cursor < payload.len() checked above.
        let byte = unsafe { *payload.get_unchecked(cursor) };

        // SAFETY: fspec_byte_idx < max_fspec_bytes == fspec_dispatch_lut.len()
        // checked by the loop guard above.
        let row = unsafe { fspec_dispatch_lut.get_unchecked(fspec_byte_idx) };
        let run = &row[usize::from(byte)];

        if run.invalid != FspecDispatchInvalid::None {
            return Err(fspec_invalid_error(run, category, cursor));
        }

        let run_len = usize::from(run.len);
        // present_count < MAX_PRESENT_FRNS and run_len <= 7, no overflow.
        let present_end = present_count + run_len;
        if present_end > present_dispatch_idxs.len() {
            return Err(DecodeError::new(
                "present FRN list overflow",
                category,
                cursor + BLOCK_HEADER_LEN,
            ));
        }
        // SAFETY: present_end <= present_dispatch_idxs.len() (MAX_PRESENT_FRNS)
        // checked above, and run_len <= 7 <= dispatch_idxs.len().
        unsafe {
            let src = run.dispatch_idxs.as_ptr();
            let dst = present_dispatch_idxs.as_mut_ptr().add(present_count);
            // Always copy all 7 dispatch_idxs with a compile-time constant
            // size so LLVM emits inline MOV stores instead of calling
            // memcpy@GLIBC (which has PLT + prologue overhead for tiny
            // copies).  The fixed-7 write may touch up to 6 slots past
            // present_end; the guard ensures they stay within the array.
            // Fallback for the rare case where present_count > len - 7.
            if present_count + 7 <= present_dispatch_idxs.len() {
                core::ptr::copy_nonoverlapping(src, dst, 7);
            } else {
                core::ptr::copy_nonoverlapping(src, dst, run_len);
            }
        }
        present_count = present_end;

        cursor += 1;
        fspec_byte_idx += 1;

        if (byte & 0x01) == 0 {
            break;
        }
    }

    Ok(FspecParse {
        len: cursor - record_offset,
        present_count,
    })
}

#[cold]
#[inline(never)]
fn fspec_invalid_error(run: &FspecDispatchRun, category: u8, cursor: usize) -> DecodeError {
    match run.invalid {
        FspecDispatchInvalid::None => DecodeError::new(
            "invalid FSPEC dispatch run state",
            category,
            cursor + BLOCK_HEADER_LEN,
        ),
        FspecDispatchInvalid::Undefined => DecodeError::new(
            FSPEC_UNDEFINED_FRN_CONTEXT,
            category,
            cursor + BLOCK_HEADER_LEN,
        ),
        FspecDispatchInvalid::Spare => DecodeError::new(
            FSPEC_SPARE_UNDEFINED_FRN_CONTEXT,
            category,
            cursor + BLOCK_HEADER_LEN,
        )
        .with_frn(run.invalid_frn),
        FspecDispatchInvalid::Rfs => {
            DecodeError::new(FSPEC_RFS_FRN_CONTEXT, category, cursor + BLOCK_HEADER_LEN)
                .with_frn(run.invalid_frn)
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DecodedFieldCallbackSpec {
    pub(crate) runtime_field_id: u32,
    pub(crate) bit_offset: u16,
    pub(crate) bit_len: u16,
}

/// Hot dispatch entry for the inner decode loop (40 bytes).
///
/// The hot-loop fields (`fixed_size_bytes`, `variable`) are native `usize` /
/// `bool` to avoid zero-extension or bitfield overhead.  The compiler picks
/// a non-power-of-2 stride that naturally avoids L1 cache-set aliasing.
///
/// Field specs are stored in a flat sidecar array per dispatch case; each
/// entry references its slice via `field_spec_start` / `field_spec_len`.
#[derive(Debug)]
pub(crate) struct DecodedFrnDispatchEntry {
    pub(crate) frn: u16,
    pub(crate) item_idx: u16,
    pub(crate) fixed_size_bytes: usize,
    pub(crate) variable: bool,
    pub(crate) nested_descriptor_start: usize,
    pub(crate) nested_descriptor_end: usize,
    pub(crate) has_unresolved_nested: bool,
    pub(crate) field_spec_start: u32,
    pub(crate) field_spec_len: u16,
    pub(crate) min_item_bytes_for_fields: u16,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ResolvedRecordDispatch<'a> {
    pub(crate) fspec_len: usize,
    pub(crate) present_count: usize,
    pub(crate) decoded_dispatch_entries: &'a [DecodedFrnDispatchEntry],
}

#[derive(Debug)]
struct ItemFieldSpecs {
    start: u32,
    len: u16,
    min_item_bytes_for_fields: u16,
}

#[derive(Clone, Copy)]
struct DispatchTablesRef<'a> {
    frn_to_item: &'a [u16],
    fspec_run_frn: &'a [u16],
    fspec_run_item_index: &'a [u16],
    fspec_run_fixed_size_bytes: &'a [u16],
    fspec_run_variable: &'a [bool],
    fspec_dispatch_lut: &'a [[FspecDispatchRun; 256]],
}

#[derive(Debug, Clone, Copy)]
struct SelectorCaseMapping {
    value: u64,
    case_idx: u16,
}

#[derive(Debug)]
pub(crate) struct ResolvedUapSelector {
    pub(crate) selector_frn: u16,
    pub(crate) selector_item_idx: u16,
    pub(crate) selector_bit_offset: u16,
    pub(crate) selector_bit_len: u16,
    pub(crate) default_case_idx: u16,
    cases: Box<[SelectorCaseMapping]>,
}

#[derive(Debug)]
pub(crate) struct ResolvedDispatchCase {
    pub(crate) frn_to_dispatch_idx: Box<[u16]>,
    pub(crate) frn_missing_invalid: Box<[FspecDispatchInvalid]>,
    pub(crate) decoded_dispatch_entries: Box<[DecodedFrnDispatchEntry]>,
    pub(crate) field_specs: Box<[DecodedFieldCallbackSpec]>,
    pub(crate) fspec_dispatch_lut: &'static [[FspecDispatchRun; 256]],
}

#[derive(Debug)]
pub(crate) struct ResolvedUapCasesAndSelector {
    pub(crate) cases: Box<[ResolvedDispatchCase]>,
    pub(crate) selector: Option<ResolvedUapSelector>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FieldRange {
    pub(super) start: usize,
    pub(super) end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct GeneratedFieldSpec {
    pub(super) field_id: u32,
    pub(super) bit_offset: u16,
    pub(super) bit_len: u16,
}

pub(super) fn generated_item_field_range(
    descriptor: &RuntimeSpecDescriptor,
    item_idx: usize,
    category: u8,
    item_offset: usize,
    frn: u16,
    item_idx_u16: u16,
) -> Result<FieldRange, DecodeError> {
    let field_start_u32 = *descriptor.item_field_offset.get(item_idx).ok_or_else(|| {
        DecodeError::new(
            "item field-offset table out of bounds",
            category,
            item_offset,
        )
        .with_frn(frn)
        .with_item(item_idx_u16)
    })?;
    let field_start = usize::try_from(field_start_u32).map_err(|_| {
        DecodeError::new(
            "generated field offset does not fit usize",
            category,
            item_offset,
        )
        .with_frn(frn)
        .with_item(item_idx_u16)
    })?;
    let field_len = usize::from(*descriptor.item_field_len.get(item_idx).ok_or_else(|| {
        DecodeError::new(
            "item field-length table out of bounds",
            category,
            item_offset,
        )
        .with_frn(frn)
        .with_item(item_idx_u16)
    })?);
    let field_end = field_start.checked_add(field_len).ok_or_else(|| {
        DecodeError::new("item field range overflow", category, item_offset)
            .with_frn(frn)
            .with_item(item_idx_u16)
    })?;
    Ok(FieldRange {
        start: field_start,
        end: field_end,
    })
}

pub(crate) fn generated_field_spec(
    descriptor: &RuntimeSpecDescriptor,
    field_idx: usize,
    category: u8,
    item_offset: usize,
    frn: u16,
    item_idx_u16: u16,
) -> Result<GeneratedFieldSpec, DecodeError> {
    let field_id = *descriptor.field_id.get(field_idx).ok_or_else(|| {
        DecodeError::new("field-id table out of bounds", category, item_offset)
            .with_frn(frn)
            .with_item(item_idx_u16)
    })?;
    let bit_offset = *descriptor.field_bit_offset.get(field_idx).ok_or_else(|| {
        DecodeError::new(
            "field bit-offset table out of bounds",
            category,
            item_offset,
        )
        .with_frn(frn)
        .with_item(item_idx_u16)
    })?;
    let bit_len = *descriptor.field_bit_len.get(field_idx).ok_or_else(|| {
        DecodeError::new(
            "field bit-length table out of bounds",
            category,
            item_offset,
        )
        .with_frn(frn)
        .with_item(item_idx_u16)
    })?;
    Ok(GeneratedFieldSpec {
        field_id,
        bit_offset,
        bit_len,
    })
}

fn build_item_field_specs(
    descriptor: &RuntimeSpecDescriptor,
    item_idx: usize,
    item_idx_u16: u16,
    frn: u16,
    flat_specs: &mut Vec<DecodedFieldCallbackSpec>,
) -> Result<ItemFieldSpecs, DecodeError> {
    let field_range = generated_item_field_range(
        descriptor,
        item_idx,
        descriptor.key.category,
        BLOCK_HEADER_LEN,
        frn,
        item_idx_u16,
    )?;
    let field_count = field_range.end.saturating_sub(field_range.start);
    let start = u32::try_from(flat_specs.len()).map_err(|_| {
        DecodeError::new(
            "flat field spec index exceeds u32",
            descriptor.key.category,
            BLOCK_HEADER_LEN,
        )
        .with_frn(frn)
        .with_item(item_idx_u16)
    })?;
    let len = u16::try_from(field_count).map_err(|_| {
        DecodeError::new(
            "item field count exceeds u16",
            descriptor.key.category,
            BLOCK_HEADER_LEN,
        )
        .with_frn(frn)
        .with_item(item_idx_u16)
    })?;
    let mut max_field_bit_end = 0_u32;
    for field_idx in field_range.start..field_range.end {
        let field_spec = generated_field_spec(
            descriptor,
            field_idx,
            descriptor.key.category,
            BLOCK_HEADER_LEN,
            frn,
            item_idx_u16,
        )?;
        let runtime_field_id = super::view::runtime_field_id_for_profile(
            descriptor.key.profile,
            field_spec.field_id,
            descriptor.key.category,
            BLOCK_HEADER_LEN,
            frn,
            item_idx_u16,
        )?;
        let bit_end = u32::from(field_spec.bit_offset)
            .checked_add(u32::from(field_spec.bit_len))
            .ok_or_else(|| {
                DecodeError::new(
                    "field bit range overflow",
                    descriptor.key.category,
                    BLOCK_HEADER_LEN,
                )
                .with_frn(frn)
                .with_item(item_idx_u16)
            })?;
        max_field_bit_end = max_field_bit_end.max(bit_end);
        flat_specs.push(DecodedFieldCallbackSpec {
            runtime_field_id,
            bit_offset: field_spec.bit_offset,
            bit_len: field_spec.bit_len,
        });
    }
    let min_item_bytes_for_fields = max_field_bit_end.div_ceil(8) as u16;
    Ok(ItemFieldSpecs {
        start,
        len,
        min_item_bytes_for_fields,
    })
}

pub(crate) struct DecodedDispatchBuild {
    pub(crate) entries: Box<[DecodedFrnDispatchEntry]>,
    pub(crate) field_specs: Box<[DecodedFieldCallbackSpec]>,
}

fn build_decoded_dispatch_entries_for_tables(
    descriptor: &RuntimeSpecDescriptor,
    tables: DispatchTablesRef<'_>,
) -> Result<DecodedDispatchBuild, DecodeError> {
    let run_count = tables.fspec_run_frn.len();
    if tables.fspec_run_item_index.len() != run_count
        || tables.fspec_run_fixed_size_bytes.len() != run_count
        || tables.fspec_run_variable.len() != run_count
    {
        return Err(DecodeError::new(
            "generated FSPEC run tables have mismatched lengths",
            descriptor.key.category,
            BLOCK_HEADER_LEN,
        ));
    }

    let mut entries = Vec::<DecodedFrnDispatchEntry>::with_capacity(run_count);
    let mut flat_field_specs = Vec::<DecodedFieldCallbackSpec>::new();
    let mut frn_to_dispatch_idx = vec![FRN_MISSING_SENTINEL; tables.frn_to_item.len()];

    for run_idx in 0..run_count {
        let run_idx_u16 = u16::try_from(run_idx).map_err(|_| {
            DecodeError::new(
                "generated FSPEC run index exceeds u16",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
        })?;

        let frn = *tables.fspec_run_frn.get(run_idx).ok_or_else(|| {
            DecodeError::new(
                "FSPEC run FRN table out of bounds",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
        })?;
        if frn == 0 {
            return Err(DecodeError::new(
                "FSPEC run FRN must be >= 1",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            ));
        }
        let frn_usize = usize::from(frn);
        let map_slot = frn_to_dispatch_idx.get_mut(frn_usize).ok_or_else(|| {
            DecodeError::new(
                "FSPEC run FRN exceeds FRN dispatch map bounds",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(frn)
        })?;
        if *map_slot != FRN_MISSING_SENTINEL {
            return Err(DecodeError::new(
                "FSPEC run table contains duplicate FRN entry",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(frn));
        }

        let item_idx_u16 = *tables.fspec_run_item_index.get(run_idx).ok_or_else(|| {
            DecodeError::new(
                "FSPEC run item-index table out of bounds",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(frn)
        })?;
        let expected_item_idx = *tables.frn_to_item.get(frn_usize).ok_or_else(|| {
            DecodeError::new(
                "FSPEC run FRN exceeds FRN_TO_ITEM map bounds",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(frn)
        })?;
        if expected_item_idx == FRN_MISSING_SENTINEL {
            return Err(DecodeError::new(
                "FSPEC run references spare/undefined FRN",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(frn));
        }
        if expected_item_idx != item_idx_u16 {
            return Err(DecodeError::new(
                "FSPEC run item index mismatches FRN_TO_ITEM mapping",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(frn)
            .with_item(item_idx_u16));
        }
        *map_slot = run_idx_u16;

        let item_idx = usize::from(item_idx_u16);
        let fixed_size_bytes = usize::from(
            *tables
                .fspec_run_fixed_size_bytes
                .get(run_idx)
                .ok_or_else(|| {
                    DecodeError::new(
                        "FSPEC run fixed-size table out of bounds",
                        descriptor.key.category,
                        BLOCK_HEADER_LEN,
                    )
                    .with_frn(frn)
                    .with_item(item_idx_u16)
                })?,
        );
        let is_variable = *tables.fspec_run_variable.get(run_idx).ok_or_else(|| {
            DecodeError::new(
                "FSPEC run variable table out of bounds",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(frn)
            .with_item(item_idx_u16)
        })?;
        let field_specs = build_item_field_specs(
            descriptor,
            item_idx,
            item_idx_u16,
            frn,
            &mut flat_field_specs,
        )?;

        entries.push(DecodedFrnDispatchEntry {
            frn,
            item_idx: item_idx_u16,
            fixed_size_bytes,
            variable: is_variable,
            has_unresolved_nested: false,
            nested_descriptor_start: 0,
            nested_descriptor_end: 0,
            field_spec_start: field_specs.start,
            field_spec_len: field_specs.len,
            min_item_bytes_for_fields: field_specs.min_item_bytes_for_fields,
        });
    }

    let fspec_dispatch_lut = tables.fspec_dispatch_lut;
    if fspec_dispatch_lut.is_empty() || fspec_dispatch_lut.len() > MAX_FSPEC_BYTES_SUPPORTED {
        return Err(DecodeError::new(
            "unsupported generated max_fspec_bytes",
            descriptor.key.category,
            BLOCK_HEADER_LEN,
        ));
    }
    for row in fspec_dispatch_lut.iter() {
        for run in row.iter() {
            let run_len = usize::from(run.len);
            if run_len > run.dispatch_idxs.len() {
                return Err(DecodeError::new(
                    "generated FSPEC dispatch run length exceeds bounds",
                    descriptor.key.category,
                    BLOCK_HEADER_LEN,
                ));
            }
            if run.invalid != FspecDispatchInvalid::None {
                continue;
            }
            for dispatch_idx in &run.dispatch_idxs[..run_len] {
                if usize::from(*dispatch_idx) >= entries.len() {
                    return Err(DecodeError::new(
                        "generated FSPEC dispatch entry out of bounds",
                        descriptor.key.category,
                        BLOCK_HEADER_LEN,
                    )
                    .with_item(*dispatch_idx));
                }
            }
        }
    }

    Ok(DecodedDispatchBuild {
        entries: entries.into_boxed_slice(),
        field_specs: flat_field_specs.into_boxed_slice(),
    })
}

pub(crate) fn build_decoded_dispatch_entries(
    descriptor: &RuntimeSpecDescriptor,
) -> Result<DecodedDispatchBuild, DecodeError> {
    build_decoded_dispatch_entries_for_tables(
        descriptor,
        DispatchTablesRef {
            frn_to_item: descriptor.frn_to_item,
            fspec_run_frn: descriptor.fspec_run_frn,
            fspec_run_item_index: descriptor.fspec_run_item_index,
            fspec_run_fixed_size_bytes: descriptor.fspec_run_fixed_size_bytes,
            fspec_run_variable: descriptor.fspec_run_variable,
            fspec_dispatch_lut: descriptor.fspec_dispatch_lut,
        },
    )
}

fn build_frn_to_dispatch_idx_map(
    category: u8,
    frn_to_item_len: usize,
    decoded_dispatch_entries: &[DecodedFrnDispatchEntry],
) -> Result<Box<[u16]>, DecodeError> {
    let mut frn_to_dispatch_idx = vec![FRN_MISSING_SENTINEL; frn_to_item_len];
    for (dispatch_idx, entry) in decoded_dispatch_entries.iter().enumerate() {
        let dispatch_idx_u16 = u16::try_from(dispatch_idx).map_err(|_| {
            DecodeError::new(
                "decoded dispatch index exceeds u16 capacity",
                category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(entry.frn)
            .with_item(entry.item_idx)
        })?;
        let frn_usize = usize::from(entry.frn);
        let slot = frn_to_dispatch_idx.get_mut(frn_usize).ok_or_else(|| {
            DecodeError::new(
                "decoded dispatch FRN exceeds FRN map bounds",
                category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(entry.frn)
            .with_item(entry.item_idx)
        })?;
        if *slot != FRN_MISSING_SENTINEL {
            return Err(DecodeError::new(
                "decoded dispatch table contains duplicate FRN",
                category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(entry.frn)
            .with_item(entry.item_idx));
        }
        *slot = dispatch_idx_u16;
    }
    Ok(frn_to_dispatch_idx.into_boxed_slice())
}

fn build_resolved_dispatch_case(
    descriptor: &RuntimeSpecDescriptor,
    case: &UapCaseDescriptor,
) -> Result<ResolvedDispatchCase, DecodeError> {
    if case.frn_missing_invalid.len() != case.frn_to_item.len() {
        return Err(DecodeError::new(
            "UAP case FRN missing-invalid table length mismatches FRN_TO_ITEM",
            descriptor.key.category,
            BLOCK_HEADER_LEN,
        ));
    }
    let build = build_decoded_dispatch_entries_for_tables(
        descriptor,
        DispatchTablesRef {
            frn_to_item: case.frn_to_item,
            fspec_run_frn: case.fspec_run_frn,
            fspec_run_item_index: case.fspec_run_item_index,
            fspec_run_fixed_size_bytes: case.fspec_run_fixed_size_bytes,
            fspec_run_variable: case.fspec_run_variable,
            fspec_dispatch_lut: case.fspec_dispatch_lut,
        },
    )?;
    let frn_to_dispatch_idx = build_frn_to_dispatch_idx_map(
        descriptor.key.category,
        case.frn_to_item.len(),
        build.entries.as_ref(),
    )?;
    Ok(ResolvedDispatchCase {
        frn_to_dispatch_idx,
        frn_missing_invalid: case.frn_missing_invalid.to_vec().into_boxed_slice(),
        decoded_dispatch_entries: build.entries,
        field_specs: build.field_specs,
        fspec_dispatch_lut: case.fspec_dispatch_lut,
    })
}

fn build_resolved_uap_selector(
    descriptor: &RuntimeSpecDescriptor,
    selector: UapSelectorDescriptor,
    case_count: usize,
) -> Result<ResolvedUapSelector, DecodeError> {
    if selector.selector_bit_len == 0 || selector.selector_bit_len > 64 {
        return Err(DecodeError::new(
            "UAP selector bit length must be in 1..=64",
            descriptor.key.category,
            BLOCK_HEADER_LEN,
        )
        .with_frn(selector.selector_frn)
        .with_item(selector.selector_item_idx));
    }
    if usize::from(selector.default_case_idx) >= case_count {
        return Err(DecodeError::new(
            "UAP selector default case index out of bounds",
            descriptor.key.category,
            BLOCK_HEADER_LEN,
        )
        .with_frn(selector.selector_frn)
        .with_item(selector.selector_item_idx));
    }
    let mut cases = Vec::<SelectorCaseMapping>::with_capacity(selector.cases.len());
    for case in selector.cases {
        if usize::from(case.case_idx) >= case_count {
            return Err(DecodeError::new(
                "UAP selector case index out of bounds",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(selector.selector_frn)
            .with_item(selector.selector_item_idx));
        }
        cases.push(SelectorCaseMapping {
            value: case.value,
            case_idx: case.case_idx,
        });
    }
    cases.sort_by_key(|case| (case.value, case.case_idx));

    Ok(ResolvedUapSelector {
        selector_frn: selector.selector_frn,
        selector_item_idx: selector.selector_item_idx,
        selector_bit_offset: selector.selector_bit_offset,
        selector_bit_len: selector.selector_bit_len,
        default_case_idx: selector.default_case_idx,
        cases: cases.into_boxed_slice(),
    })
}

pub(crate) fn resolve_uap_cases_and_selector(
    descriptor: &RuntimeSpecDescriptor,
) -> Result<ResolvedUapCasesAndSelector, DecodeError> {
    if descriptor.uap_cases.is_empty() {
        return Err(DecodeError::new(
            "no UAP cases are defined",
            descriptor.key.category,
            BLOCK_HEADER_LEN,
        ));
    }

    let mut resolved_cases = Vec::<ResolvedDispatchCase>::with_capacity(descriptor.uap_cases.len());
    for case in descriptor.uap_cases {
        resolved_cases.push(build_resolved_dispatch_case(descriptor, case)?);
    }
    let resolved_selector = if let Some(selector) = descriptor.uap_selector {
        Some(build_resolved_uap_selector(
            descriptor,
            selector,
            resolved_cases.len(),
        )?)
    } else {
        if resolved_cases.len() > 1 {
            return Err(DecodeError::new(
                "multiple UAP cases require a selector descriptor",
                descriptor.key.category,
                BLOCK_HEADER_LEN,
            ));
        }
        None
    };
    Ok(ResolvedUapCasesAndSelector {
        cases: resolved_cases.into_boxed_slice(),
        selector: resolved_selector,
    })
}

pub(crate) fn build_nested_descriptor_lookup(
    descriptor: &RuntimeSpecDescriptor,
    decoded_dispatch_entries: &[DecodedFrnDispatchEntry],
    nested_descriptors: &[ResolvedNestedDescriptor<'_>],
) -> Result<NestedDescriptorLookup, DecodeError> {
    let category = descriptor.key.category;
    let item_idx_cap = decoded_dispatch_entries
        .iter()
        .map(|entry| usize::from(entry.item_idx))
        .max()
        .map_or(0, |max_item_idx| max_item_idx + 1);

    let mut frn_by_item_idx = vec![FRN_MISSING_SENTINEL; item_idx_cap];
    for entry in decoded_dispatch_entries {
        let idx = usize::from(entry.item_idx);
        let Some(frn_slot) = frn_by_item_idx.get_mut(idx) else {
            return Err(DecodeError::new(
                "decoded dispatch item index out of lookup bounds",
                category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(entry.frn)
            .with_item(entry.item_idx));
        };
        if *frn_slot != FRN_MISSING_SENTINEL && *frn_slot != entry.frn {
            return Err(DecodeError::new(
                "duplicate decoded dispatch item index maps to different FRNs",
                category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(entry.frn)
            .with_item(entry.item_idx));
        }
        *frn_slot = entry.frn;
    }

    let mut grouped_nested_idxs = vec![Vec::<u16>::new(); item_idx_cap];
    for (nested_idx, nested) in nested_descriptors.iter().enumerate() {
        let trigger_item_idx = usize::from(nested.trigger_item_idx);
        let expected_frn = *frn_by_item_idx.get(trigger_item_idx).ok_or_else(|| {
            DecodeError::new(
                "nested trigger item index out of bounds",
                category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(nested.trigger_frn)
            .with_item(nested.trigger_item_idx)
        })?;
        if expected_frn == FRN_MISSING_SENTINEL {
            return Err(DecodeError::new(
                "nested trigger item index is not present in dispatch entries",
                category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(nested.trigger_frn)
            .with_item(nested.trigger_item_idx));
        }
        if expected_frn != nested.trigger_frn {
            return Err(DecodeError::new(
                "nested trigger FRN mismatches trigger item index",
                category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(nested.trigger_frn)
            .with_item(nested.trigger_item_idx));
        }

        let nested_idx_u16 = u16::try_from(nested_idx).map_err(|_| {
            DecodeError::new(
                "nested descriptor index does not fit u16",
                category,
                BLOCK_HEADER_LEN,
            )
            .with_frn(nested.trigger_frn)
            .with_item(nested.trigger_item_idx)
        })?;
        grouped_nested_idxs[trigger_item_idx].push(nested_idx_u16);
    }

    let mut ranges = Vec::with_capacity(grouped_nested_idxs.len());
    let mut flat_nested_indexes = Vec::<u16>::new();
    for grouped in grouped_nested_idxs {
        let start = flat_nested_indexes.len();
        flat_nested_indexes.extend(grouped);
        ranges.push(NestedDescriptorRange {
            start,
            len: flat_nested_indexes.len() - start,
        });
    }

    Ok((
        ranges.into_boxed_slice(),
        flat_nested_indexes.into_boxed_slice(),
    ))
}

pub(crate) fn annotate_decoded_dispatch_entry_nested_metadata(
    decoded_dispatch_entries: &mut [DecodedFrnDispatchEntry],
    nested_descriptor_ranges_by_item_idx: &[NestedDescriptorRange],
    unresolved_nested_by_item_idx: Option<&[bool]>,
    category: u8,
) -> Result<(), DecodeError> {
    for entry in decoded_dispatch_entries {
        let item_idx = usize::from(entry.item_idx);
        if let Some(range) = nested_descriptor_ranges_by_item_idx.get(item_idx) {
            let end = range.start.checked_add(range.len).ok_or_else(|| {
                DecodeError::new(
                    "nested descriptor range overflow",
                    category,
                    BLOCK_HEADER_LEN,
                )
                .with_frn(entry.frn)
                .with_item(entry.item_idx)
            })?;
            entry.nested_descriptor_start = range.start;
            entry.nested_descriptor_end = end;
        } else {
            entry.nested_descriptor_start = 0;
            entry.nested_descriptor_end = 0;
        }
        entry.has_unresolved_nested = unresolved_nested_by_item_idx
            .and_then(|flags| flags.get(item_idx))
            .copied()
            .unwrap_or(false);
    }
    Ok(())
}

#[inline(always)]
pub(crate) fn execute_variable_item_boundary(
    descriptor: &RuntimeSpecDescriptor,
    payload: &[u8],
    item_start: usize,
    entry: &DecodedFrnDispatchEntry,
    category: u8,
) -> Result<usize, DecodeError> {
    let mut variable_cursor = item_start;
    (descriptor.decode_variable_item_boundary)(entry.item_idx, payload, &mut variable_cursor)
        .map_err(|err| {
            DecodeError::new(err.context_key, category, err.offset + BLOCK_HEADER_LEN)
                .with_frn(entry.frn)
                .with_item(entry.item_idx)
        })?;
    if variable_cursor <= item_start || variable_cursor > payload.len() {
        return Err(variable_boundary_error(
            entry,
            category,
            item_start,
            variable_cursor,
            payload.len(),
        ));
    }
    Ok(variable_cursor)
}

#[cold]
#[inline(never)]
fn variable_boundary_error(
    entry: &DecodedFrnDispatchEntry,
    category: u8,
    item_start: usize,
    variable_cursor: usize,
    payload_len: usize,
) -> DecodeError {
    let context = if variable_cursor == item_start {
        "variable item boundary consumed zero bytes"
    } else if variable_cursor < item_start {
        "variable item boundary moved backwards"
    } else {
        debug_assert!(variable_cursor > payload_len);
        "variable item boundary exceeds payload"
    };
    DecodeError::new(context, category, item_start + BLOCK_HEADER_LEN)
        .with_frn(entry.frn)
        .with_item(entry.item_idx)
}
