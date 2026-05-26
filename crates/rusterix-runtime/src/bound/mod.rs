use crate::decode::{
    DecodedFrnDispatchEntry, ResolvedDispatchCase, ResolvedNestedDescriptor, ResolvedUapSelector,
    decode_nested_items,
};
use crate::{
    Binding, CodecOptions, DecodeError, DecodeReport, Edition, EncodeError, EventDecodeError,
    FSPEC_RFS_FRN_CONTEXT, FSPEC_SPARE_UNDEFINED_FRN_CONTEXT, FSPEC_UNDEFINED_FRN_CONTEXT,
    ProfileId, RawRecord, StreamDecodeStats, TypedDecodeError,
};
use rusterix_core::{FspecDispatchInvalid, RuntimeSpecDescriptor};

mod decoder;
mod encoder;
mod record_decoder;

#[derive(Debug)]
pub(crate) struct ResolvedBinding<'spec> {
    pub(crate) descriptor: &'spec RuntimeSpecDescriptor,
    pub(crate) resolved_uap_cases: Box<[ResolvedDispatchCase]>,
    pub(crate) resolved_uap_selector: Option<ResolvedUapSelector>,
    pub(crate) nested_descriptors: Box<[ResolvedNestedDescriptor<'spec>]>,
    pub(crate) nested_descriptor_indexes: Box<[u16]>,
}

impl<'spec> ResolvedBinding<'spec> {
    #[inline(always)]
    pub(crate) fn nested_descriptor_indexes_for_entry(
        &self,
        entry: &DecodedFrnDispatchEntry,
    ) -> &[u16] {
        if entry.nested_descriptor_start == entry.nested_descriptor_end {
            return &[];
        }
        self.nested_descriptor_indexes
            .get(entry.nested_descriptor_start..entry.nested_descriptor_end)
            .unwrap_or(&[])
    }
}

#[derive(Debug)]
pub struct BoundDecoder<'spec> {
    pub(crate) binding: Binding,
    pub(crate) resolved: ResolvedBinding<'spec>,
    pub(crate) options: CodecOptions,
}

#[derive(Debug)]
pub struct BoundEncoder<'spec> {
    pub(crate) binding: Binding,
    pub(crate) resolved: ResolvedBinding<'spec>,
    pub(crate) options: CodecOptions,
}

#[derive(Debug)]
pub struct BoundRecordDecoder<'spec> {
    pub(crate) bound: BoundDecoder<'spec>,
    pub(crate) record_frn_upper_bound: u16,
}

pub(crate) fn decode_error_with_stream_offset(mut err: DecodeError, offset: usize) -> DecodeError {
    err.offset = err.offset.saturating_add(offset);
    err
}

fn decode_stream_blocks<'data, E, D, S, Z>(
    bytes: &'data [u8],
    mut decode_block: D,
    mut shift_error: S,
    mut zero_consumed_error: Z,
) -> Result<StreamDecodeStats, E>
where
    D: FnMut(&'data [u8]) -> Result<usize, E>,
    S: FnMut(E, usize) -> E,
    Z: FnMut(usize) -> E,
{
    let mut offset = 0usize;
    let mut blocks = 0usize;
    while offset < bytes.len() {
        let consumed = decode_block(&bytes[offset..]).map_err(|err| shift_error(err, offset))?;
        if consumed == 0 {
            return Err(zero_consumed_error(offset));
        }
        offset += consumed;
        blocks += 1;
    }
    Ok(StreamDecodeStats::new(offset, blocks))
}

fn typed_decode_error_with_stream_offset<SinkError>(
    err: TypedDecodeError<SinkError>,
    offset: usize,
) -> TypedDecodeError<SinkError> {
    match err {
        TypedDecodeError::Decode(err) => {
            TypedDecodeError::Decode(decode_error_with_stream_offset(err, offset))
        }
        TypedDecodeError::Sink(err) => TypedDecodeError::Sink(err),
    }
}

fn event_decode_error_with_stream_offset<SinkError>(
    err: EventDecodeError<SinkError>,
    offset: usize,
) -> EventDecodeError<SinkError> {
    match err {
        EventDecodeError::Decode(err) => {
            EventDecodeError::Decode(decode_error_with_stream_offset(err, offset))
        }
        EventDecodeError::Sink(err) => EventDecodeError::Sink(err),
    }
}

fn encode_error_for_invalid_fspec(
    invalid: FspecDispatchInvalid,
    frn: u16,
    category: u8,
    offset: usize,
    record_idx: usize,
) -> EncodeError {
    match invalid {
        FspecDispatchInvalid::None => {
            EncodeError::new("invalid FRN state for selected case", category, offset)
                .with_record(record_idx)
                .with_frn(frn)
        }
        FspecDispatchInvalid::Undefined => encode_error_for_context(
            FSPEC_UNDEFINED_FRN_CONTEXT,
            category,
            offset,
            record_idx,
            frn,
        ),
        FspecDispatchInvalid::Spare => encode_error_for_context(
            FSPEC_SPARE_UNDEFINED_FRN_CONTEXT,
            category,
            offset,
            record_idx,
            frn,
        ),
        FspecDispatchInvalid::Rfs => {
            encode_error_for_context(FSPEC_RFS_FRN_CONTEXT, category, offset, record_idx, frn)
        }
    }
}

fn encode_error_for_context(
    context: &'static str,
    category: u8,
    offset: usize,
    record_idx: usize,
    frn: u16,
) -> EncodeError {
    EncodeError::new(context, category, offset)
        .with_record(record_idx)
        .with_frn(frn)
}

fn validate_nested_payload(
    nested: &ResolvedNestedDescriptor<'_>,
    category: u8,
    raw: &[u8],
    item_offset: usize,
    options: CodecOptions,
) -> Result<(), DecodeError> {
    let mut report = DecodeReport::default();
    decode_nested_items(
        nested,
        category,
        raw,
        item_offset,
        options,
        &mut report,
        |err| err,
        |_nested_descriptor, _nested_entry, _nested_raw, _offset| Ok(()),
    )?;
    Ok(())
}

fn default_ref_edition(descriptor: &RuntimeSpecDescriptor) -> Option<Edition> {
    let mut default_ref_edition = None;

    for coupling in descriptor.nested_couplings {
        if coupling.nested_key.profile != ProfileId::Ref {
            continue;
        }

        let candidate = Edition::new(
            coupling.nested_key.edition_major,
            coupling.nested_key.edition_minor,
        );
        match default_ref_edition {
            Some(current) if current != candidate => return None,
            Some(_) => {}
            None => default_ref_edition = Some(candidate),
        }
    }

    default_ref_edition
}

pub(crate) fn normalize_binding_for_default_ref(
    binding: Binding,
    descriptor: &RuntimeSpecDescriptor,
) -> Binding {
    if binding.ref_edition.is_none()
        && let Some(default_ref_edition) = default_ref_edition(descriptor)
    {
        return binding.with_ref_edition(default_ref_edition);
    }

    binding
}

pub(crate) fn validate_raw_record_bindings(
    expected_binding: Binding,
    descriptor: &RuntimeSpecDescriptor,
    records: &[RawRecord],
    record_start: usize,
    context: &'static str,
) -> Result<(), EncodeError> {
    let expected_binding = normalize_binding_for_default_ref(expected_binding, descriptor);

    for (record_idx, record) in records.iter().enumerate() {
        let record_binding = normalize_binding_for_default_ref(record.binding(), descriptor);
        if record_binding != expected_binding {
            return Err(EncodeError::new(context, expected_binding.category, 0)
                .with_record(record_start + record_idx));
        }
    }

    Ok(())
}
