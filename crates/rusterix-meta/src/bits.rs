use crate::{
    CompiledRule, CompiledTypedRule, FieldEncodingKind, FieldRuleDispatchIndex, FieldSignedness,
    FieldValue, RUNTIME_FIELD_ABSENT, RuleDispatchEntry, SelectorPath, TypedBdsSelectorKind,
    TypedFieldHandle,
};
use rusterix_core::{
    ProfileId, SelectorBitSlice, is_ref_runtime_field_id, ref_runtime_field_id_to_generated,
};
use rusterix_runtime::bds::{
    BdsI250CarrierCategory, BdsSemanticWord, decode_cat062_i380_semantic, decode_i250_semantic,
};
use rusterix_runtime::{BitSliceView, DecodedDataBlockView};

pub(crate) fn build_record_item_slots<'a>(
    view: &DecodedDataBlockView<'_, 'a>,
    record_idx: usize,
    profile: ProfileId,
) -> Vec<Option<&'a [u8]>> {
    let Some(item_count) = view.record_item_count(record_idx) else {
        return Vec::new();
    };
    let mut present_items = Vec::<(u16, &'a [u8])>::with_capacity(item_count);
    let mut max_frn = 0usize;
    for item_pos in 0..item_count {
        let Some((item_profile, frn, raw)) = view.item_raw_with_profile(record_idx, item_pos)
        else {
            continue;
        };
        if item_profile != profile {
            continue;
        }
        max_frn = max_frn.max(usize::from(frn));
        present_items.push((frn, raw));
    }
    let mut slots = vec![None; max_frn.saturating_add(1)];
    for (frn, raw) in present_items {
        if let Some(slot) = slots.get_mut(usize::from(frn))
            && slot.is_none()
        {
            *slot = Some(raw);
        }
    }
    slots
}

#[inline(always)]
pub(crate) fn selector_bits_from_runtime_bits(bits: BitSliceView<'_>) -> SelectorBitSlice<'_> {
    SelectorBitSlice::new(bits.bytes(), bits.bit_offset(), bits.bit_len())
}

pub(crate) fn field_value_from_bits(
    bits: SelectorBitSlice<'_>,
    field: &TypedFieldHandle,
) -> FieldValue {
    match field.encoding {
        FieldEncodingKind::Bool => {
            let value = bits_to_u64(bits).is_some_and(|raw| raw != 0);
            FieldValue::Bool(value)
        }
        FieldEncodingKind::Hex => FieldValue::Hex(bits_to_hex(bits)),
        FieldEncodingKind::Icao6String => FieldValue::Icao6String(bits_to_icao6(bits)),
        FieldEncodingKind::OctalString => {
            let Some(value) = bits_to_u64(bits) else {
                return FieldValue::RawBits(pack_selector_bits(bits));
            };
            let width = usize::from(bits.bit_len()).div_ceil(3);
            FieldValue::OctalString(format!("{value:0width$o}"))
        }
        FieldEncodingKind::Float => {
            let scale = field
                .scale_bits
                .map(f64::from_bits)
                .filter(|value| value.is_finite())
                .unwrap_or(1.0);
            let numeric = match field.signedness {
                FieldSignedness::Signed => bits_to_i64(bits).map(|value| value as f64),
                _ if should_decode_as_wrapped_signed_fl(bits, field) => {
                    bits_to_i64_twos_complement(bits).map(|value| value as f64)
                }
                _ => bits_to_u64(bits).map(|value| value as f64),
            };
            match numeric {
                Some(value) => FieldValue::Float(value * scale),
                None => FieldValue::RawBits(pack_selector_bits(bits)),
            }
        }
        FieldEncodingKind::Int => {
            let signed_int = match field.signedness {
                FieldSignedness::Signed => bits_to_i64(bits),
                _ => bits_to_u64(bits).and_then(|value| i64::try_from(value).ok()),
            };
            match signed_int {
                Some(value) => FieldValue::Int(value),
                None => FieldValue::RawBits(pack_selector_bits(bits)),
            }
        }
        FieldEncodingKind::RawBits => FieldValue::RawBits(pack_selector_bits(bits)),
    }
}

pub(crate) fn field_value_from_bits_with_selector(
    bits: SelectorBitSlice<'_>,
    field: &TypedFieldHandle,
    bds_selector_kind: TypedBdsSelectorKind,
) -> FieldValue {
    if let Some(semantic) = decode_bds_semantic_for_selector_kind(bds_selector_kind, bits) {
        return FieldValue::BdsSemantic(semantic);
    }
    field_value_from_bits(bits, field)
}

pub(crate) fn classify_typed_bds_selector_kind(
    category: u8,
    selector: &SelectorPath,
) -> TypedBdsSelectorKind {
    if selector.item == "I380"
        && selector.fields.len() == 1
        && (selector.fields[0] == "BDSDATA" || selector.fields[0] == "MB")
        && category == 62
    {
        return TypedBdsSelectorKind::Cat062I380;
    }
    if selector.item == "I250"
        && selector.fields.len() == 1
        && (selector.fields[0] == "MBDATA"
            || selector.fields[0] == "BDSREGISTER"
            || selector.fields[0] == "BDSDATA")
        && let Some(carrier) = category_to_i250_carrier(category)
    {
        return TypedBdsSelectorKind::I250(carrier);
    }
    TypedBdsSelectorKind::None
}

fn decode_bds_semantic_for_selector_kind(
    bds_selector_kind: TypedBdsSelectorKind,
    bits: SelectorBitSlice<'_>,
) -> Option<BdsSemanticWord> {
    match bds_selector_kind {
        TypedBdsSelectorKind::None => None,
        TypedBdsSelectorKind::Cat062I380 => {
            let word64 = bits_to_u64(bits)?;
            decode_cat062_i380_semantic(Some(word64), None).ok()
        }
        TypedBdsSelectorKind::I250(carrier) => {
            let payload56 = bits_to_u64(bits)?;
            let bds1 = read_selector_u8(bits, 56, 4)?;
            let bds2 = read_selector_u8(bits, 60, 4)?;
            decode_i250_semantic(carrier, Some(payload56), Some(bds1), Some(bds2)).ok()
        }
    }
}

#[inline(always)]
fn read_selector_u8(bits: SelectorBitSlice<'_>, bit_offset: u16, bit_len: u16) -> Option<u8> {
    if bit_len == 0 || bit_len > 8 {
        return None;
    }
    let span = SelectorBitSlice::new(
        bits.bytes(),
        bits.bit_offset().checked_add(bit_offset)?,
        bit_len,
    );
    bits_to_u64(span).and_then(|value| u8::try_from(value).ok())
}

#[inline(always)]
fn category_to_i250_carrier(category: u8) -> Option<BdsI250CarrierCategory> {
    match category {
        7 => Some(BdsI250CarrierCategory::Cat007),
        10 => Some(BdsI250CarrierCategory::Cat010),
        20 => Some(BdsI250CarrierCategory::Cat020),
        48 => Some(BdsI250CarrierCategory::Cat048),
        _ => None,
    }
}

#[inline(always)]
pub(crate) fn typed_value_is_empty_icao6(value: &FieldValue) -> bool {
    matches!(value, FieldValue::Icao6String(text) if text.is_empty())
}

#[inline(always)]
fn should_decode_as_wrapped_signed_fl(
    bits: SelectorBitSlice<'_>,
    field: &TypedFieldHandle,
) -> bool {
    field.unit.as_deref() == Some("FL")
        && field.scale_bits == Some(0.25f64.to_bits())
        && matches!(
            field.signedness,
            FieldSignedness::Unsigned | FieldSignedness::Unknown
        )
        && {
            let width = u32::from(bits.bit_len());
            (2..=64).contains(&width)
        }
}

fn bits_to_i64_twos_complement(bits: SelectorBitSlice<'_>) -> Option<i64> {
    let value = bits_to_u64(bits)?;
    let width = u32::from(bits.bit_len());
    if width == 64 {
        return Some(value as i64);
    }
    if width == 0 {
        return None;
    }
    let sign_bit = 1u64 << (width - 1);
    if (value & sign_bit) == 0 {
        return i64::try_from(value).ok();
    }
    let extend_mask = (!0u64) << width;
    Some((value | extend_mask) as i64)
}

fn pack_selector_bits(bits: SelectorBitSlice<'_>) -> Vec<u8> {
    let bit_len = usize::from(bits.bit_len());
    if bit_len == 0 {
        return Vec::new();
    }
    let mut packed = vec![0u8; bit_len.div_ceil(8)];
    for bit_idx in 0..bit_len {
        if !bits.bit_is_set(bit_idx) {
            continue;
        }
        let out_byte = bit_idx / 8;
        let out_bit = bit_idx % 8;
        packed[out_byte] |= 1 << (7 - out_bit);
    }
    packed
}

fn bits_to_u64(bits: SelectorBitSlice<'_>) -> Option<u64> {
    bits.to_u64()
}

fn bits_to_i64(bits: SelectorBitSlice<'_>) -> Option<i64> {
    let value = bits_to_u64(bits)?;
    let width = u32::from(bits.bit_len());
    if width == 64 {
        return Some(value as i64);
    }
    let sign_bit = 1u64 << (width - 1);
    if (value & sign_bit) == 0 {
        return i64::try_from(value).ok();
    }
    let extend_mask = (!0u64) << width;
    Some((value | extend_mask) as i64)
}

fn bits_to_hex(bits: SelectorBitSlice<'_>) -> String {
    let packed = pack_selector_bits(bits);
    let mut text = String::with_capacity(packed.len() * 2);
    for byte in packed {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        text.push(HEX[(byte >> 4) as usize] as char);
        text.push(HEX[(byte & 0x0F) as usize] as char);
    }
    text
}

fn bits_to_icao6(bits: SelectorBitSlice<'_>) -> String {
    let bit_len = usize::from(bits.bit_len());
    let char_count = bit_len / 6;
    let mut out = String::with_capacity(char_count);
    for char_idx in 0..char_count {
        let mut value = 0u8;
        for bit in 0..6 {
            value <<= 1;
            if bits.bit_is_set(char_idx * 6 + bit) {
                value |= 1;
            }
        }
        let ch = match value {
            1..=26 => (b'A' + (value - 1)) as char,
            48..=57 => (b'0' + (value - 48)) as char,
            32 => ' ',
            _ => ' ',
        };
        out.push(ch);
    }
    out.trim_end().to_owned()
}

#[inline(always)]
fn dispatch_field_key_for_plan(profile: ProfileId, runtime_field_id: u32) -> u32 {
    match profile {
        ProfileId::Cat => runtime_field_id,
        ProfileId::Ref => ref_runtime_field_id_to_generated(runtime_field_id),
    }
}

#[inline(always)]
fn dispatch_field_key_for_lookup(profile: ProfileId, runtime_field_id: u32) -> Option<u32> {
    match profile {
        ProfileId::Cat => Some(runtime_field_id),
        ProfileId::Ref => {
            if !is_ref_runtime_field_id(runtime_field_id) {
                return None;
            }
            Some(ref_runtime_field_id_to_generated(runtime_field_id))
        }
    }
}

pub(crate) fn build_rules_by_field_id(
    profile: ProfileId,
    rules: &[CompiledRule],
) -> FieldRuleDispatchIndex {
    if rules.is_empty() {
        return FieldRuleDispatchIndex {
            profile,
            min_field_key: 0,
            entries: Vec::new(),
        };
    }

    let mut min_field_key = u32::MAX;
    let mut max_field_key = 0u32;
    let mut field_keys = Vec::with_capacity(rules.len());
    for rule in rules {
        let field_key = dispatch_field_key_for_plan(profile, rule.field.runtime_field_id);
        min_field_key = min_field_key.min(field_key);
        max_field_key = max_field_key.max(field_key);
        field_keys.push(field_key);
    }

    let span = (max_field_key - min_field_key) as usize + 1;
    let mut entries = vec![RuleDispatchEntry::Empty; span];
    for (rule_idx, field_key) in field_keys.into_iter().enumerate() {
        let rel_idx = (field_key - min_field_key) as usize;
        match &mut entries[rel_idx] {
            RuleDispatchEntry::Empty => {
                entries[rel_idx] = RuleDispatchEntry::One(rule_idx);
            }
            RuleDispatchEntry::One(existing) => {
                let first = *existing;
                entries[rel_idx] = RuleDispatchEntry::Many(vec![first, rule_idx]);
            }
            RuleDispatchEntry::Many(rule_indexes) => {
                rule_indexes.push(rule_idx);
            }
        }
    }

    FieldRuleDispatchIndex {
        profile,
        min_field_key,
        entries,
    }
}

pub(crate) fn build_typed_rules_by_field_id(
    profile: ProfileId,
    rules: &[CompiledTypedRule],
) -> FieldRuleDispatchIndex {
    if rules.is_empty() {
        return FieldRuleDispatchIndex {
            profile,
            min_field_key: 0,
            entries: Vec::new(),
        };
    }

    let mut min_field_key = u32::MAX;
    let mut max_field_key = 0u32;
    let mut field_keys = Vec::with_capacity(rules.len());
    for rule in rules {
        if rule.field.runtime_field_id == RUNTIME_FIELD_ABSENT {
            field_keys.push(None);
            continue;
        }
        let field_key = dispatch_field_key_for_plan(profile, rule.field.runtime_field_id);
        min_field_key = min_field_key.min(field_key);
        max_field_key = max_field_key.max(field_key);
        field_keys.push(Some(field_key));
    }

    if min_field_key == u32::MAX {
        return FieldRuleDispatchIndex {
            profile,
            min_field_key: 0,
            entries: Vec::new(),
        };
    }

    let span = (max_field_key - min_field_key) as usize + 1;
    let mut entries = vec![RuleDispatchEntry::Empty; span];
    for (rule_idx, field_key) in field_keys.into_iter().enumerate() {
        let Some(field_key) = field_key else {
            continue;
        };
        let rel_idx = (field_key - min_field_key) as usize;
        match &mut entries[rel_idx] {
            RuleDispatchEntry::Empty => {
                entries[rel_idx] = RuleDispatchEntry::One(rule_idx);
            }
            RuleDispatchEntry::One(existing) => {
                let first = *existing;
                entries[rel_idx] = RuleDispatchEntry::Many(vec![first, rule_idx]);
            }
            RuleDispatchEntry::Many(rule_indexes) => {
                rule_indexes.push(rule_idx);
            }
        }
    }

    FieldRuleDispatchIndex {
        profile,
        min_field_key,
        entries,
    }
}

impl FieldRuleDispatchIndex {
    pub(crate) fn dispatch_for_runtime_field_id(
        &self,
        runtime_field_id: u32,
    ) -> Option<crate::RuleDispatch<'_>> {
        let field_key = dispatch_field_key_for_lookup(self.profile, runtime_field_id)?;
        if field_key < self.min_field_key {
            return None;
        }
        let rel_idx = (field_key - self.min_field_key) as usize;
        let entry = self.entries.get(rel_idx)?;
        match entry {
            RuleDispatchEntry::Empty => None,
            RuleDispatchEntry::One(rule_idx) => Some(crate::RuleDispatch::One(*rule_idx)),
            RuleDispatchEntry::Many(rule_indexes) => {
                Some(crate::RuleDispatch::Many(rule_indexes.as_slice()))
            }
        }
    }
}
