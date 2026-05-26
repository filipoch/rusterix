use rusterix_generated::typed::{
    Binding as GeneratedBinding, Edition as GeneratedEdition, RefBinding as GeneratedRefBinding,
};

use crate::typed::TypedEncodeError;

/// Binding for a typed reference-edition payload used inside Reserved Expansion Fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefBinding {
    /// ASTERIX category carrying the nested REF payload.
    pub category: u8,
    /// Exact reference edition carried by the nested REF payload.
    pub edition: crate::binding::Edition,
}

impl RefBinding {
    /// Creates a new reference-edition binding.
    pub const fn new(category: u8, edition: crate::binding::Edition) -> Self {
        Self { category, edition }
    }

    /// Convenience constructor from category plus `<major>.<minor>` edition numbers.
    pub const fn cat(category: u8, edition_major: u8, edition_minor: u8) -> Self {
        Self::new(
            category,
            crate::binding::Edition::new(edition_major, edition_minor),
        )
    }
}

impl core::fmt::Display for RefBinding {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "CAT{:03} REF v{}", self.category, self.edition)
    }
}

pub(crate) const fn binding_from_generated(binding: GeneratedBinding) -> crate::binding::Binding {
    let mut runtime = crate::binding::Binding::new(
        binding.category,
        crate::binding::Edition::new(binding.edition.major, binding.edition.minor),
    );
    if let Some(ref_edition) = binding.ref_edition {
        runtime = runtime.with_ref_edition(crate::binding::Edition::new(
            ref_edition.major,
            ref_edition.minor,
        ));
    }
    runtime
}

pub(crate) const fn ref_binding_from_generated(binding: GeneratedRefBinding) -> RefBinding {
    RefBinding::new(
        binding.category,
        crate::binding::Edition::new(binding.edition.major, binding.edition.minor),
    )
}

pub(crate) const fn binding_to_generated(binding: crate::binding::Binding) -> GeneratedBinding {
    let mut generated = GeneratedBinding::new(
        binding.category,
        GeneratedEdition::new(binding.edition.major(), binding.edition.minor()),
    );
    if let Some(ref_edition) = binding.ref_edition {
        generated = generated.with_ref_edition(GeneratedEdition::new(
            ref_edition.major(),
            ref_edition.minor(),
        ));
    }
    generated
}

pub(crate) const fn ref_binding_to_generated(binding: RefBinding) -> GeneratedRefBinding {
    GeneratedRefBinding::new(
        binding.category,
        GeneratedEdition::new(binding.edition.major(), binding.edition.minor()),
    )
}

fn encode_single_record_payload_from_slots(
    slots: &crate::raw::slots::Owned,
) -> Result<Vec<u8>, TypedEncodeError> {
    let highest_frn = usize::from(slots.highest_present_frn());

    let fspec_len = if highest_frn == 0 {
        1usize
    } else {
        ((highest_frn - 1) / 7) + 1
    };

    let mut payload = vec![0u8; fspec_len];

    // Single pass: set FSPEC bits and validate, then emit data.
    for (frn, raw) in slots.present_items() {
        if raw.is_empty() {
            return Err(TypedEncodeError::EmptyRawItem);
        }
        let frn_idx = usize::from(frn);
        let bit_idx = frn_idx - 1;
        payload[bit_idx / 7] |= 0x80_u8 >> (bit_idx % 7);
    }

    for octet in payload.iter_mut().take(fspec_len.saturating_sub(1)) {
        *octet |= 0x01;
    }

    for (_frn, raw) in slots.present_items() {
        payload.extend_from_slice(raw);
    }

    Ok(payload)
}

fn frame_len8_payload(payload: &[u8]) -> Result<Vec<u8>, TypedEncodeError> {
    let total_len = payload
        .len()
        .checked_add(1)
        .ok_or(TypedEncodeError::NestedPayloadTooLong)?;
    let len = u8::try_from(total_len).map_err(|_| TypedEncodeError::NestedPayloadTooLong)?;
    let mut framed = Vec::with_capacity(total_len);
    framed.push(len);
    framed.extend_from_slice(payload);
    Ok(framed)
}

pub(crate) fn encode_nested_ref_item<Nested>(
    parent_binding: crate::binding::Binding,
    nested: Nested,
) -> Result<Vec<u8>, TypedEncodeError>
where
    Nested: crate::typed::__private::TypedRefPayload,
{
    let nested_binding = nested.ref_binding();
    if parent_binding.category != nested_binding.category
        || parent_binding.ref_edition != Some(nested_binding.edition)
    {
        return Err(TypedEncodeError::NestedBindingMismatch);
    }

    let nested_slots = nested.into_raw_slots();
    let nested_payload = encode_single_record_payload_from_slots(&nested_slots)?;
    frame_len8_payload(&nested_payload)
}

pub(crate) fn validate_raw_item_len(len: usize) -> Result<(), TypedEncodeError> {
    if len > usize::from(u16::MAX) {
        return Err(TypedEncodeError::RawItemTooLong { len });
    }
    Ok(())
}

pub(crate) fn set_raw_item(
    slots: &mut crate::raw::slots::Owned,
    frn: u16,
    raw: impl AsRef<[u8]>,
) -> Result<(), TypedEncodeError> {
    if frn == 0 {
        return Ok(());
    }
    let raw = raw.as_ref();
    validate_raw_item_len(raw.len())?;
    slots.set_slot(usize::from(frn), raw);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::encode_single_record_payload_from_slots;
    use crate::typed::TypedEncodeError;

    #[test]
    fn nested_payload_encoding_rejects_empty_raw_slots() {
        let slots: crate::raw::slots::Owned = vec![None, Some(Vec::new())].into();

        let err = encode_single_record_payload_from_slots(&slots)
            .expect_err("empty nested raw item should be rejected before framing");

        assert_eq!(err, TypedEncodeError::EmptyRawItem);
    }
}
