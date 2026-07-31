use crate::{FieldId, ProfileId};

/// High-bit namespace marker used for REF runtime field ids.
pub const REF_RUNTIME_FIELD_ID_NAMESPACE_BIT: u32 = 1 << 31;

#[inline(always)]
/// Returns whether a runtime field id belongs to the REF namespace.
pub const fn is_ref_runtime_field_id(field_id: u32) -> bool {
    (field_id & REF_RUNTIME_FIELD_ID_NAMESPACE_BIT) != 0
}

#[inline(always)]
/// Removes the REF namespace bit from a runtime field id.
pub const fn ref_runtime_field_id_to_generated(field_id: u32) -> u32 {
    field_id & !REF_RUNTIME_FIELD_ID_NAMESPACE_BIT
}

#[inline(always)]
/// Maps a generated field id into the CAT or REF runtime namespace.
pub const fn profile_runtime_field_id(profile: ProfileId, generated_field_id: u32) -> Option<u32> {
    match profile {
        ProfileId::Cat => Some(generated_field_id),
        ProfileId::Ref => {
            if is_ref_runtime_field_id(generated_field_id) {
                return None;
            }
            Some(generated_field_id | REF_RUNTIME_FIELD_ID_NAMESPACE_BIT)
        }
    }
}

/// Unique generated key for one CAT or REF edition descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpecKey {
    pub category: u8,
    pub edition_major: u8,
    pub edition_minor: u8,
    pub profile: ProfileId,
}

/// Runtime item framing kind used by generated tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Fixed,
    Variable,
}

/// Hot-path descriptor for one generated CAT or REF binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotCategorySpec {
    pub key: SpecKey,
    pub max_fspec_bytes: u8,
    pub record: HotRecordSpec,
    pub items: &'static [HotItemSpec],
    pub fields: &'static [HotFieldSpec],
    pub frn_to_item: &'static [u16],
    pub fspec_runs: &'static [FspecRun],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FspecDispatchInvalid {
    None = 0,
    Undefined = 1,
    Spare = 2,
    Rfs = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FspecDispatchRun {
    pub len: u8,
    pub dispatch_idxs: [u16; 7],
    pub invalid: FspecDispatchInvalid,
    pub invalid_frn: u16,
}

impl FspecDispatchRun {
    pub const EMPTY: Self = Self {
        len: 0,
        dispatch_idxs: [u16::MAX; 7],
        invalid: FspecDispatchInvalid::None,
        invalid_frn: 0,
    };
}

/// Descriptor for one generated UAP case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UapCaseDescriptor {
    pub name: &'static str,
    pub frn_to_item: &'static [u16],
    pub frn_missing_invalid: &'static [FspecDispatchInvalid],
    pub fspec_run_frn: &'static [u16],
    pub fspec_run_item_index: &'static [u16],
    pub fspec_run_fixed_size_bytes: &'static [u16],
    pub fspec_run_variable: &'static [bool],
    pub fspec_dispatch_lut: &'static [[FspecDispatchRun; 256]],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UapSelectorCaseValue {
    pub value: u64,
    pub case_idx: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UapSelectorDescriptor {
    pub selector_frn: u16,
    pub selector_item_idx: u16,
    pub selector_bit_offset: u16,
    pub selector_bit_len: u16,
    pub default_case_idx: u16,
    pub cases: &'static [UapSelectorCaseValue],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotRecordSpec {
    pub fspec_bit_to_frn: &'static [u16],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotItemSpec {
    pub kind: ItemKind,
    pub fixed_size_bytes: u16,
    pub field_offset: u32,
    pub field_len: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotFieldSpec {
    pub field_id: FieldId,
    pub bit_offset: u16,
    pub bit_len: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FspecRun {
    pub frn: u16,
    pub item_idx: u16,
    pub fixed_size_bytes: u16,
    pub variable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundaryError {
    pub context_key: &'static str,
    pub offset: usize,
}

pub type DecodeVariableItemBoundaryFn =
    fn(item_idx: u16, payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NestedPayloadFraming {
    Len8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NestedDecodeCoupling {
    pub trigger_frn: u16,
    pub trigger_item_idx: u16,
    pub framing: NestedPayloadFraming,
    pub nested_key: SpecKey,
}

/// Borrowed bit range projected from a selector field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectorBitSlice<'a> {
    bytes: &'a [u8],
    bit_offset: u16,
    bit_len: u16,
}

impl<'a> SelectorBitSlice<'a> {
    pub const fn new(bytes: &'a [u8], bit_offset: u16, bit_len: u16) -> Self {
        Self {
            bytes,
            bit_offset,
            bit_len,
        }
    }

    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    pub const fn bit_offset(&self) -> u16 {
        self.bit_offset
    }

    pub const fn bit_len(&self) -> u16 {
        self.bit_len
    }

    #[inline(always)]
    pub fn bit_is_set(self, rel_bit_idx: usize) -> bool {
        if rel_bit_idx >= usize::from(self.bit_len) {
            return false;
        }
        let absolute_bit_idx = usize::from(self.bit_offset) + rel_bit_idx;
        let byte_idx = absolute_bit_idx / 8;
        let bit_idx_in_byte = absolute_bit_idx % 8;
        let Some(&byte) = self.bytes.get(byte_idx) else {
            return false;
        };
        ((byte >> (7 - bit_idx_in_byte)) & 1) == 1
    }

    #[inline(always)]
    pub fn to_u64(self) -> Option<u64> {
        let bit_len = usize::from(self.bit_len);
        if bit_len == 0 || bit_len > 64 {
            return None;
        }
        let available_bits = self.bytes.len().checked_mul(8)?;
        let needed_end = usize::from(self.bit_offset).checked_add(bit_len)?;
        if needed_end > available_bits {
            return None;
        }
        let mut value = 0_u64;
        for bit_idx in 0..bit_len {
            value <<= 1;
            if self.bit_is_set(bit_idx) {
                value |= 1;
            }
        }
        Some(value)
    }
}

/// Projects one selector's bits out of a record's raw items.
///
/// `element_idx` selects which element of a repetitive item to read. Items that
/// do not repeat yield their bits at index 0 and `None` beyond it, so a caller
/// can walk indices until exhaustion without knowing whether the item repeats.
pub type SelectorProjectElementBitsFn = for<'a> fn(
    selector_idx: u16,
    frn_to_raw_item: &'a [Option<&'a [u8]>],
    element_idx: u32,
) -> Option<SelectorBitSlice<'a>>;

/// Full generated descriptor consumed by the runtime and meta layers.
#[derive(Debug, Clone, Copy)]
pub struct RuntimeSpecDescriptor {
    pub key: SpecKey,
    pub fspec_dispatch_lut: &'static [[FspecDispatchRun; 256]],
    pub frn_to_item: &'static [u16],
    pub uap_cases: &'static [UapCaseDescriptor],
    pub uap_selector: Option<UapSelectorDescriptor>,
    pub fspec_run_frn: &'static [u16],
    pub fspec_run_item_index: &'static [u16],
    pub fspec_run_fixed_size_bytes: &'static [u16],
    pub fspec_run_variable: &'static [bool],
    pub item_field_offset: &'static [u32],
    pub item_field_len: &'static [u16],
    pub field_id: &'static [u32],
    pub field_bit_offset: &'static [u16],
    pub field_bit_len: &'static [u16],
    pub selector_binding_aliases: &'static [&'static str],
    pub selector_item_tokens: &'static [&'static str],
    pub selector_item_descriptions: &'static [&'static str],
    pub selector_field_tokens: &'static [&'static str],
    pub selector_field_paths: &'static [&'static str],
    pub selector_entry_item_index: &'static [u16],
    pub selector_entry_item_tokens: &'static [&'static str],
    pub selector_entry_field_tokens: &'static [&'static str],
    pub selector_entry_paths: &'static [&'static str],
    pub selector_entry_descriptions: &'static [&'static str],
    pub selector_entry_runtime_field_ids: &'static [u32],
    pub selector_entry_encoding: &'static [&'static str],
    pub selector_entry_signedness: &'static [&'static str],
    pub selector_entry_units: &'static [&'static str],
    pub selector_entry_scales: &'static [f64],
    pub selector_entry_constraints: &'static [u16],
    pub selector_entry_bit_len_hint: &'static [u16],
    /// Whether each selector's item repeats, i.e. whether an element index is
    /// meaningful for it.
    pub selector_entry_repetitive: &'static [bool],
    pub selector_project_element_bits: SelectorProjectElementBitsFn,
    pub decode_variable_item_boundary: DecodeVariableItemBoundaryFn,
    pub nested_couplings: &'static [NestedDecodeCoupling],
}

impl RuntimeSpecDescriptor {
    /// Projects the first (or only) element of a selector.
    pub fn project_selector_bits<'a>(
        &self,
        selector_idx: u16,
        frn_to_raw_item: &'a [Option<&'a [u8]>],
    ) -> Option<SelectorBitSlice<'a>> {
        (self.selector_project_element_bits)(selector_idx, frn_to_raw_item, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        REF_RUNTIME_FIELD_ID_NAMESPACE_BIT, SelectorBitSlice, is_ref_runtime_field_id,
        profile_runtime_field_id, ref_runtime_field_id_to_generated,
    };
    use crate::ProfileId;

    #[test]
    fn profile_runtime_field_id_namespaces_ref_ids() {
        assert_eq!(profile_runtime_field_id(ProfileId::Cat, 7), Some(7));
        assert_eq!(
            profile_runtime_field_id(ProfileId::Ref, 7),
            Some(REF_RUNTIME_FIELD_ID_NAMESPACE_BIT | 7)
        );
        assert_eq!(
            profile_runtime_field_id(ProfileId::Ref, REF_RUNTIME_FIELD_ID_NAMESPACE_BIT | 7),
            None
        );
    }

    #[test]
    fn ref_runtime_field_helpers_round_trip() {
        let runtime_field_id = REF_RUNTIME_FIELD_ID_NAMESPACE_BIT | 0x1234;
        assert!(is_ref_runtime_field_id(runtime_field_id));
        assert_eq!(ref_runtime_field_id_to_generated(runtime_field_id), 0x1234);
        assert!(!is_ref_runtime_field_id(0x1234));
    }

    #[test]
    fn selector_bit_slice_reads_bits() {
        let bits = SelectorBitSlice::new(&[0b1011_0010, 0b0100_0000], 0, 10);
        assert!(bits.bit_is_set(0));
        assert!(!bits.bit_is_set(1));
        assert!(bits.bit_is_set(2));
        assert_eq!(bits.to_u64(), Some(0b10_1100_1001));
    }

    #[test]
    fn selector_bit_slice_ignores_bits_past_logical_length() {
        let bits = SelectorBitSlice::new(&[0xff], 0, 1);
        assert!(bits.bit_is_set(0));
        assert!(!bits.bit_is_set(7));
    }

    #[test]
    fn selector_bit_slice_rejects_out_of_range_widths() {
        assert_eq!(SelectorBitSlice::new(&[0xff], 0, 0).to_u64(), None);
        assert_eq!(SelectorBitSlice::new(&[0xff], 0, 65).to_u64(), None);
        assert_eq!(SelectorBitSlice::new(&[0xff], 4, 8).to_u64(), None);
    }
}
