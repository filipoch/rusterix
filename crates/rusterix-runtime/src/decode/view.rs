use super::{
    ItemLayout, RecordLayout, for_each_record_dispatch, parse_exact_block_prefix,
    walk_primary_record_items,
};
use crate::{BitSliceView, DecodeError, DecodeReport};
use rusterix_core::{
    ProfileId, RuntimeSpecDescriptor, is_ref_runtime_field_id, profile_runtime_field_id,
    ref_runtime_field_id_to_generated,
};

/// Maximum number of nested descriptors stored inline (avoids heap allocation).
/// Current codegen emits at most 1 coupling per descriptor; the inline path
/// covers any foreseeable growth without a separate heap allocation.
const MAX_INLINE_NESTED: usize = 4;

/// Inline-first storage for nested descriptor references.
///
/// Stores up to [`MAX_INLINE_NESTED`] entries on the stack. Falls back to a
/// heap `Vec` when the count exceeds that — correctness is never sacrificed.
#[derive(Debug)]
pub(crate) enum NestedDescriptorRefs<'spec> {
    Inline {
        buf: [Option<&'spec RuntimeSpecDescriptor>; MAX_INLINE_NESTED],
        len: u8,
    },
    Heap(Vec<&'spec RuntimeSpecDescriptor>),
}

impl<'spec> NestedDescriptorRefs<'spec> {
    pub(crate) fn empty() -> Self {
        Self::Inline {
            buf: [None; MAX_INLINE_NESTED],
            len: 0,
        }
    }

    fn push(&mut self, descriptor: &'spec RuntimeSpecDescriptor) {
        match self {
            Self::Inline { buf, len } => {
                let idx = *len as usize;
                if idx < MAX_INLINE_NESTED {
                    buf[idx] = Some(descriptor);
                    *len += 1;
                } else {
                    // Spill to heap, preserving existing entries.
                    let mut vec: Vec<&'spec RuntimeSpecDescriptor> =
                        Vec::with_capacity(MAX_INLINE_NESTED + 1);
                    for entry in buf.iter().flatten() {
                        vec.push(entry);
                    }
                    vec.push(descriptor);
                    *self = Self::Heap(vec);
                }
            }
            Self::Heap(vec) => vec.push(descriptor),
        }
    }

    fn find_by_profile(&self, profile: ProfileId) -> Option<&'spec RuntimeSpecDescriptor> {
        match self {
            Self::Inline { buf, len } => {
                for entry in buf.iter().take(*len as usize) {
                    if let Some(d) = entry
                        && d.key.profile == profile
                    {
                        return Some(d);
                    }
                }
                None
            }
            Self::Heap(vec) => {
                for &d in vec {
                    if d.key.profile == profile {
                        return Some(d);
                    }
                }
                None
            }
        }
    }
}

/// Borrowed block view with record, item, and field access over decoded data.
#[derive(Debug)]
pub struct DecodedDataBlockView<'spec, 'data> {
    pub(crate) binding: crate::Binding,
    pub(crate) descriptor: &'spec RuntimeSpecDescriptor,
    pub(crate) nested_descriptors: NestedDescriptorRefs<'spec>,
    pub(crate) block: &'data [u8],
    pub(crate) records: Vec<RecordLayout>,
    pub(crate) items: Vec<ItemLayout>,
}

impl<'spec, 'data> DecodedDataBlockView<'spec, 'data> {
    pub const fn binding(&self) -> crate::Binding {
        self.binding
    }

    pub const fn block(&self) -> &'data [u8] {
        self.block
    }

    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    pub fn record_item_count(&self, record_idx: usize) -> Option<usize> {
        let layout = self.records.get(record_idx)?;
        Some(usize::from(layout.item_len))
    }

    pub fn item_raw(&self, record_idx: usize, item_pos: usize) -> Option<(u16, &'data [u8])> {
        let (_, frn, raw) = self.item_raw_with_profile(record_idx, item_pos)?;
        Some((frn, raw))
    }

    pub fn item_raw_with_profile(
        &self,
        record_idx: usize,
        item_pos: usize,
    ) -> Option<(ProfileId, u16, &'data [u8])> {
        let range = self.record_item_range(record_idx)?;
        let layout = self.items.get(range.start + item_pos)?;
        let raw = self.item_slice(layout)?;
        Some((layout.profile, layout.frn, raw))
    }

    pub fn item_raw_by_frn(
        &self,
        record_idx: usize,
        profile: ProfileId,
        frn: u16,
    ) -> Option<&'data [u8]> {
        let range = self.record_item_range(record_idx)?;
        for layout in &self.items[range] {
            if layout.profile == profile && layout.frn == frn {
                return self.item_slice(layout);
            }
        }
        None
    }

    pub fn field_raw(
        &self,
        record_idx: usize,
        field_id: u32,
    ) -> Result<Option<BitSliceView<'data>>, DecodeError> {
        let Some(range) = self.record_item_range(record_idx) else {
            return Ok(None);
        };

        let record_items = &self.items[range];
        if is_ref_runtime_field_id(field_id) {
            return self.find_field_raw_in_profile(
                record_items,
                ProfileId::Ref,
                ref_runtime_field_id_to_generated(field_id),
            );
        }

        if self.binding.ref_edition.is_some() {
            if let Some(bits) =
                self.find_field_raw_in_profile(record_items, ProfileId::Cat, field_id)?
            {
                return Ok(Some(bits));
            }
            if let Some(bits) =
                self.find_field_raw_in_profile(record_items, ProfileId::Ref, field_id)?
            {
                return Ok(Some(bits));
            }
            return Ok(None);
        }

        if let Some(bits) =
            self.find_field_raw_in_profile(record_items, ProfileId::Cat, field_id)?
        {
            return Ok(Some(bits));
        }

        Ok(None)
    }

    fn find_field_raw_in_profile(
        &self,
        layouts: &[ItemLayout],
        profile: ProfileId,
        field_id: u32,
    ) -> Result<Option<BitSliceView<'data>>, DecodeError> {
        let Some(descriptor) = self.descriptor_for_profile(profile) else {
            return Ok(None);
        };

        for layout in layouts {
            if layout.profile != profile {
                continue;
            }
            let item_idx = usize::from(layout.item_idx);
            let item_offset = usize::try_from(layout.offset).unwrap_or(0);
            let field_range = super::dispatch::generated_item_field_range(
                descriptor,
                item_idx,
                self.binding.category,
                item_offset,
                layout.frn,
                layout.item_idx,
            )?;

            for idx in field_range.start..field_range.end {
                let field_spec = super::dispatch::generated_field_spec(
                    descriptor,
                    idx,
                    self.binding.category,
                    item_offset,
                    layout.frn,
                    layout.item_idx,
                )?;
                if field_spec.field_id != field_id {
                    continue;
                }

                let raw = self.item_slice(layout).ok_or_else(|| {
                    DecodeError::new(
                        "item view points outside decoded block",
                        self.binding.category,
                        item_offset,
                    )
                    .with_frn(layout.frn)
                    .with_item(layout.item_idx)
                })?;

                let bit_end = usize::from(field_spec.bit_offset)
                    .checked_add(usize::from(field_spec.bit_len))
                    .ok_or_else(|| {
                        DecodeError::new(
                            "field bit range overflow",
                            self.binding.category,
                            item_offset,
                        )
                        .with_frn(layout.frn)
                        .with_item(layout.item_idx)
                    })?;

                if bit_end > raw.len() * 8 {
                    return Err(DecodeError::new(
                        "field bit range exceeds item slice",
                        self.binding.category,
                        item_offset,
                    )
                    .with_frn(layout.frn)
                    .with_item(layout.item_idx));
                }

                return Ok(Some(BitSliceView::new(
                    raw,
                    field_spec.bit_offset,
                    field_spec.bit_len,
                )));
            }
        }

        Ok(None)
    }

    fn record_item_range(&self, record_idx: usize) -> Option<std::ops::Range<usize>> {
        let layout = self.records.get(record_idx)?;
        let start = usize::try_from(layout.item_start).ok()?;
        let end = start.checked_add(usize::from(layout.item_len))?;
        Some(start..end)
    }

    fn item_slice(&self, layout: &ItemLayout) -> Option<&'data [u8]> {
        let start = usize::try_from(layout.offset).ok()?;
        let end = start.checked_add(usize::from(layout.len))?;
        self.block.get(start..end)
    }

    fn descriptor_for_profile(&self, profile: ProfileId) -> Option<&'spec RuntimeSpecDescriptor> {
        if self.descriptor.key.profile == profile {
            return Some(self.descriptor);
        }
        self.nested_descriptors.find_by_profile(profile)
    }
}

#[inline(always)]
pub(super) fn runtime_field_id_for_profile(
    profile: ProfileId,
    generated_field_id: u32,
    category: u8,
    item_offset: usize,
    frn: u16,
    item_idx_u16: u16,
) -> Result<u32, DecodeError> {
    profile_runtime_field_id(profile, generated_field_id).ok_or_else(|| {
        DecodeError::new(
            "generated REF field_id collides with runtime namespace bit",
            category,
            item_offset,
        )
        .with_frn(frn)
        .with_item(item_idx_u16)
    })
}

#[inline(always)]
fn push_item_layout(
    items: &mut Vec<ItemLayout>,
    profile: ProfileId,
    frn: u16,
    item_idx: u16,
    absolute_offset: usize,
    raw_len: usize,
    category: u8,
) -> Result<(), DecodeError> {
    let offset = u32::try_from(absolute_offset).map_err(|_| {
        DecodeError::new("item offset does not fit u32", category, absolute_offset)
            .with_frn(frn)
            .with_item(item_idx)
    })?;
    let len = u16::try_from(raw_len).map_err(|_| {
        DecodeError::new("item length does not fit u16", category, absolute_offset)
            .with_frn(frn)
            .with_item(item_idx)
    })?;

    items.push(ItemLayout {
        profile,
        frn,
        item_idx,
        offset,
        len,
    });
    Ok(())
}

pub(crate) fn decode_view_block_for_descriptor<'spec, 'data>(
    bound: &crate::bound::BoundDecoder<'spec>,
    bytes: &'data [u8],
) -> Result<(DecodedDataBlockView<'spec, 'data>, DecodeReport), DecodeError> {
    let category = bound.descriptor().key.category;
    let block_prefix = parse_exact_block_prefix(bytes, category)?;
    let payload = block_prefix.payload;

    let mut report = DecodeReport::default();
    let mut present_dispatch_idxs = [crate::FRN_MISSING_SENTINEL; crate::MAX_PRESENT_FRNS];
    let mut present_frns = [0_u16; crate::MAX_PRESENT_FRNS];
    // Heuristic capacity avoids the 0→1→2→4→… realloc chain that dominates
    // wall-time for small-to-medium blocks (profiled at ~17% of view decode).
    // A typical ASTERIX record occupies ≥8 bytes (FSPEC + one fixed item) so
    // `payload.len() / 8` is a safe upper bound; the items-per-record ratio
    // sits around 12 for dense CAT048 traffic.
    let est_records = payload.len() / 8;
    let est_items = est_records.saturating_mul(12);
    let mut records = Vec::with_capacity(est_records);
    let mut items = Vec::with_capacity(est_items);

    for_each_record_dispatch(
        bound,
        payload,
        &mut present_dispatch_idxs,
        &mut present_frns,
        |err| err,
        |dispatch, cursor, present_dispatch_idxs| {
            let record_item_start = items.len();
            walk_primary_record_items(
                bound,
                dispatch,
                payload,
                cursor,
                present_dispatch_idxs,
                |err| err,
                |entry, raw, item_start| {
                    push_item_layout(
                        &mut items,
                        bound.descriptor().key.profile,
                        entry.frn,
                        entry.item_idx,
                        item_start + crate::BLOCK_HEADER_LEN,
                        raw.len(),
                        category,
                    )?;

                    // Skip nested iteration for items without nested
                    // descriptors -- the vast majority of items.
                    if entry.nested_descriptor_start != entry.nested_descriptor_end {
                        super::nested::for_each_nested_item(
                            bound,
                            entry,
                            raw,
                            item_start,
                            &mut report,
                            |err| err,
                            |nested_descriptor, nested_entry, nested_raw, absolute_item_offset| {
                                push_item_layout(
                                    &mut items,
                                    nested_descriptor.key.profile,
                                    nested_entry.frn,
                                    nested_entry.item_idx,
                                    absolute_item_offset,
                                    nested_raw.len(),
                                    category,
                                )?;
                                Ok(())
                            },
                        )?;
                    }

                    Ok(())
                },
            )?;

            let record_item_len = items.len() - record_item_start;
            records.push(RecordLayout {
                item_start: u32::try_from(record_item_start).map_err(|_| {
                    DecodeError::new(
                        "record item-start does not fit u32",
                        category,
                        dispatch.record_offset + crate::BLOCK_HEADER_LEN,
                    )
                })?,
                item_len: u16::try_from(record_item_len).map_err(|_| {
                    DecodeError::new(
                        "record item count does not fit u16",
                        category,
                        dispatch.record_offset + crate::BLOCK_HEADER_LEN,
                    )
                })?,
            });
            Ok(())
        },
    )?;

    let mut nested_descriptors = NestedDescriptorRefs::empty();
    for nested in bound.nested_descriptors() {
        nested_descriptors.push(nested.descriptor);
    }

    Ok((
        DecodedDataBlockView {
            binding: bound.binding(),
            descriptor: bound.descriptor(),
            nested_descriptors,
            block: &bytes[..block_prefix.len],
            records,
            items,
        },
        report,
    ))
}
