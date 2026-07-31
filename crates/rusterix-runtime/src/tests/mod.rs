use super::{
    BLOCK_HEADER_LEN, BindError, Binding, BitSliceView, BoundCodec, BoundDecoder, BoundEncoder,
    BoundRecordDecoder, CodecOptions, DecodeError, DecodeEventSink, DecodedDataBlockView, Edition,
    EventDecodeError, FSPEC_SPARE_UNDEFINED_FRN_CONTEXT, FSPEC_UNDEFINED_FRN_CONTEXT,
    InvalidFspecPolicy, ItemLayout, MAX_PRESENT_FRNS, NestedTypedPolicy, OwnedRawRecordSlots,
    ProfileId, RawRecordBuildError, RawRecordBuilder, RecordLayout, RecordRef, RuntimeRegistry,
    TypedDecodeError, TypedRecordSink, emit_field_callbacks, emit_field_callbacks_for_profile,
    parse_fspec_presence,
};
use rusterix_core::{FspecDispatchInvalid, FspecDispatchRun, SpecKey};
use rusterix_generated::registry::{GeneratedRegistry, REGISTRY};
use rusterix_generated::typed::cat048::cat::v1_32 as typed_cat048;
use rusterix_generated::typed::cat048::r#ref::v1_13 as typed_cat048_ref;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Debug, Default, PartialEq, Eq)]
struct RecordingSink {
    want_fields: bool,
    wanted_runtime_field_ids: Vec<u32>,
    record_starts: Vec<u32>,
    items: Vec<(ProfileId, u16, Vec<u8>)>,
    fields: Vec<(u32, u16, u16, Vec<u8>)>,
    record_ends: Vec<u32>,
}

impl DecodeEventSink for RecordingSink {
    type Error = DecodeError;

    fn wants_field_raw(&self) -> bool {
        self.want_fields
    }

    fn wants_runtime_field(&self, field_id: u32) -> bool {
        self.wanted_runtime_field_ids.is_empty()
            || self.wanted_runtime_field_ids.contains(&field_id)
    }

    fn on_record_start(&mut self, record_idx: u32) -> Result<(), DecodeError> {
        self.record_starts.push(record_idx);
        Ok(())
    }

    fn on_item(&mut self, profile: ProfileId, frn: u16, raw: &'_ [u8]) -> Result<(), DecodeError> {
        self.items.push((profile, frn, raw.to_vec()));
        Ok(())
    }

    fn on_field_raw(&mut self, field_id: u32, bits: BitSliceView<'_>) -> Result<(), DecodeError> {
        self.fields.push((
            field_id,
            bits.bit_offset(),
            bits.bit_len(),
            bits.bytes().to_vec(),
        ));
        Ok(())
    }

    fn on_record_end(&mut self, record_idx: u32) -> Result<(), DecodeError> {
        self.record_ends.push(record_idx);
        Ok(())
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct TypedRecordingSink {
    records: Vec<Vec<(u16, Vec<u8>)>>,
    nested_records: Vec<Vec<(ProfileId, u16, Vec<u8>)>>,
    fail_after_records: Option<usize>,
}

impl<'a> TypedRecordSink<'a> for TypedRecordingSink {
    type Error = &'static str;

    fn on_record(&mut self, record: RecordRef<'_, 'a>) -> Result<(), Self::Error> {
        if let Some(limit) = self.fail_after_records
            && self.records.len() >= limit
        {
            return Err("typed sink rejected record");
        }

        let mut items = Vec::new();
        for frn in 1..=u16::try_from(MAX_PRESENT_FRNS).unwrap_or(0) {
            if let Some(raw) = record.raw_item(frn) {
                items.push((frn, raw.to_vec()));
            }
        }
        let nested_items = record
            .nested_items()
            .map(|item| (item.profile(), item.frn(), item.raw().to_vec()))
            .collect::<Vec<_>>();
        self.records.push(items);
        self.nested_records.push(nested_items);
        Ok(())
    }
}

fn assert_sync<T: Sync>() {}

#[test]
fn bound_decoders_are_sync() {
    assert_sync::<BoundDecoder<'static>>();
    assert_sync::<BoundEncoder<'static>>();
    assert_sync::<BoundRecordDecoder<'static>>();
    assert_sync::<BoundCodec<'static>>();
}

#[test]
fn decode_records_allows_reentrant_decode_calls() {
    struct ReentrantSink<'decoder> {
        decoder: &'decoder BoundRecordDecoder<'static>,
        nested_block: Vec<u8>,
        reentered: bool,
        records: usize,
    }

    impl<'decoder, 'a> TypedRecordSink<'a> for ReentrantSink<'decoder> {
        type Error = &'static str;

        fn on_record(&mut self, _record: RecordRef<'_, 'a>) -> Result<(), Self::Error> {
            self.records += 1;
            if !self.reentered {
                self.reentered = true;
                let mut nested_sink = TypedRecordingSink::default();
                self.decoder
                    .decode_records_in_block(&self.nested_block, &mut nested_sink)
                    .map_err(|_| "reentrant typed decode failed")?;
            }
            Ok(())
        }
    }

    let registry = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = registry
        .record_decoder_with_options(cat048_binding(), CodecOptions::default())
        .expect("typed decoder should bind");
    let block = fixed_block_one_record();
    let mut sink = ReentrantSink {
        decoder: &bound,
        nested_block: block.clone(),
        reentered: false,
        records: 0,
    };

    let consumed = bound
        .decode_records_in_block(&block, &mut sink)
        .expect("outer typed decode should succeed");
    assert_eq!(consumed, block.len());
    assert!(sink.reentered, "typed sink must execute reentrant decode");
    assert_eq!(sink.records, 1);
}

fn cat048_binding() -> Binding {
    Binding::new(48, Edition::new(1, 32))
}

fn cat001_binding() -> Binding {
    Binding::new(1, Edition::new(1, 4))
}

fn cat048_binding_with_ref() -> Binding {
    cat048_binding().with_ref_edition(Edition::new(1, 13))
}

fn cat048_binding_with_missing_ref() -> Binding {
    cat048_binding().with_ref_edition(Edition::new(9, 9))
}

fn cat048_descriptor_key() -> SpecKey {
    SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    }
}

fn descriptor_for_key(key: SpecKey) -> &'static rusterix_core::RuntimeSpecDescriptor {
    REGISTRY
        .descriptors
        .iter()
        .find(|descriptor| descriptor.key == key)
        .expect("descriptor must exist in generated registry")
}

fn assert_bind_parity(runtime: &RuntimeRegistry<'_>, binding: Binding) {
    let decode = runtime.decoder_with_options(binding, CodecOptions::default());
    let encode = runtime.encoder(binding);
    match (decode, encode) {
        (Ok(_), Ok(_)) => {}
        (
            Err(BindError::UnknownBinding(decode_binding)),
            Err(BindError::UnknownBinding(encode_binding)),
        ) => {
            assert_eq!(decode_binding, binding);
            assert_eq!(encode_binding, binding);
        }
        (decode_result, encode_result) => {
            panic!(
                "bind parity mismatch for {binding:?}: decode={decode_result:?}, encode={encode_result:?}"
            );
        }
    }
}

fn fixed_record() -> Vec<u8> {
    vec![0xC0, 0xAA, 0xBB, 0x01, 0x02, 0x03]
}

fn fixed_block_one_record() -> Vec<u8> {
    let mut bytes = vec![48, 0, 9];
    bytes.extend_from_slice(&fixed_record());
    bytes
}

fn fixed_block_two_records() -> Vec<u8> {
    let mut bytes = vec![48, 0, 15];
    bytes.extend_from_slice(&fixed_record());
    bytes.extend_from_slice(&fixed_record());
    bytes
}

fn variable_block_frn3_fx_chain() -> Vec<u8> {
    vec![48, 0, 6, 0x20, 0x81, 0x00]
}

fn variable_block_frn27_len8() -> Vec<u8> {
    vec![48, 0, 10, 0x01, 0x01, 0x01, 0x04, 0x03, 0xAA, 0xBB]
}

fn group_block_frn4() -> Vec<u8> {
    vec![48, 0, 8, 0x10, 0x11, 0x22, 0x33, 0x44]
}

fn truncated_group_block_frn4() -> Vec<u8> {
    vec![48, 0, 7, 0x10, 0x11, 0x22, 0x33]
}

fn compound_block_frn20() -> Vec<u8> {
    vec![48, 0, 9, 0x01, 0x01, 0x04, 0x80, 0x12, 0x34]
}

fn malformed_compound_block_frn20_spare_presence() -> Vec<u8> {
    vec![48, 0, 7, 0x01, 0x01, 0x04, 0x20]
}

fn repetitive_regular_block_frn10() -> Vec<u8> {
    vec![
        48, 0, 22, 0x01, 0x20, 0x02, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x20, 0x21,
        0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
    ]
}

fn malformed_repetitive_regular_block_frn10_bounds() -> Vec<u8> {
    vec![
        48, 0, 14, 0x01, 0x20, 0x02, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
    ]
}

fn repetitive_fx_block_frn16() -> Vec<u8> {
    vec![48, 0, 8, 0x01, 0x01, 0x40, 0x81, 0x00]
}

fn malformed_repetitive_fx_block_frn16_termination() -> Vec<u8> {
    vec![48, 0, 7, 0x01, 0x01, 0x40, 0x81]
}

fn cat001_track_block_frn22() -> Vec<u8> {
    vec![1, 0, 9, 0x41, 0x01, 0x01, 0x80, 0x80, 0x55]
}

fn cat001_plot_case_fspec_overflow_block() -> Vec<u8> {
    vec![1, 0, 9, 0x41, 0x01, 0x01, 0x00, 0x00, 0x00]
}

fn malformed_explicit_block_frn27_len8_zero() -> Vec<u8> {
    vec![48, 0, 8, 0x01, 0x01, 0x01, 0x04, 0x00]
}

fn golden_block_mixed_records() -> Vec<u8> {
    vec![
        48, 0, 25, 0xE1, 0x01, 0x01, 0x04, 0xAA, 0xBB, 0x01, 0x02, 0x03, 0x81, 0x00, 0x03, 0xAA,
        0xBB, 0x21, 0x01, 0x01, 0x04, 0x81, 0x00, 0x02, 0xCC,
    ]
}

fn truncated_fixed_item_block() -> Vec<u8> {
    vec![48, 0, 6, 0x40, 0xAA, 0xBB]
}

fn truncated_variable_fx_block() -> Vec<u8> {
    vec![48, 0, 5, 0x20, 0x81]
}

fn fspec_overflow_block() -> Vec<u8> {
    vec![48, 0, 8, 0x01, 0x01, 0x01, 0x01, 0x01]
}

fn cat_re_block_with_ref_err_payload() -> Vec<u8> {
    vec![
        48, 0, 12, 0x01, 0x01, 0x01, 0x02, 0x05, 0x08, 0xDE, 0xAD, 0xBE,
    ]
}

fn cat_re_block_with_invalid_nested_fspec() -> Vec<u8> {
    vec![
        48, 0, 12, 0x01, 0x01, 0x01, 0x02, 0x05, 0x01, 0xDE, 0xAD, 0xBE,
    ]
}

fn cat_re_block_with_cat_field_1_and_ref_err_payload() -> Vec<u8> {
    vec![
        48, 0, 14, 0x81, 0x01, 0x01, 0x02, 0xAA, 0xBB, 0x05, 0x08, 0xDE, 0xAD, 0xBE,
    ]
}

fn cat_re_block_with_cat_frn5_and_ref_err_payload() -> Vec<u8> {
    static BLOCK: OnceLock<Vec<u8>> = OnceLock::new();
    BLOCK
        .get_or_init(|| {
            let runtime = RuntimeRegistry {
                generated: &REGISTRY,
            };
            let bound = runtime
                .encoder(cat048_binding())
                .expect("CAT048 encoder should bind");
            let descriptor = descriptor_for_key(cat048_descriptor_key());
            let frn5_entry = crate::build_decoded_dispatch_entries(descriptor)
                .expect("CAT048 dispatch table should build")
                .entries
                .into_vec()
                .into_iter()
                .find(|entry| entry.frn == 5)
                .expect("CAT048 FRN 5 should exist");
            assert!(
                !frn5_entry.variable,
                "test expects CAT048 FRN 5 to be fixed-size"
            );

            let mut builder = RawRecordBuilder::new(cat048_binding());
            builder
                .set_item_raw(5, vec![0xA5; frn5_entry.fixed_size_bytes])
                .expect("CAT048 FRN 5 raw should be accepted");
            builder
                .set_item_raw(28, [0x05, 0x08, 0xDE, 0xAD, 0xBE])
                .expect("CAT048 RE raw should be accepted");
            let slots = builder.build_slots();
            bound
                .encode_block_slots(&[slots])
                .expect("CAT048 FRN 5 + RE payload should encode")
        })
        .clone()
}

fn cat_re_block_with_truncated_ref_err_payload() -> Vec<u8> {
    vec![48, 0, 10, 0x01, 0x01, 0x01, 0x02, 0x03, 0x08, 0xDE]
}

fn runtime_ref_field_id(generated_field_id: u32) -> u32 {
    rusterix_core::REF_RUNTIME_FIELD_ID_NAMESPACE_BIT | generated_field_id
}

fn decode_records_success(
    binding: Binding,
    options: CodecOptions,
    bytes: &[u8],
) -> TypedRecordingSink {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(binding, options)
        .expect("typed binding should succeed");
    let mut sink = TypedRecordingSink::default();
    let consumed = bound
        .decode_records_in_block(bytes, &mut sink)
        .expect("typed decode should succeed");
    assert_eq!(consumed, bytes.len());
    sink
}

fn decode_records_decode_error(
    binding: Binding,
    options: CodecOptions,
    bytes: &[u8],
) -> DecodeError {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(binding, options)
        .expect("typed binding should succeed");
    let mut sink = TypedRecordingSink::default();
    match bound
        .decode_records_in_block(bytes, &mut sink)
        .expect_err("malformed typed decode should fail")
    {
        TypedDecodeError::Decode(err) => err,
        TypedDecodeError::Sink(sink_err) => {
            panic!("unexpected sink error variant: {sink_err}");
        }
    }
}

fn with_cat048_typed_record<R>(
    record_items: &[(u16, Vec<u8>)],
    callback: impl FnOnce(typed_cat048::TypedRecordRef<'_>) -> R,
) -> R {
    let mut slots = vec![None; MAX_PRESENT_FRNS + 1];
    for (frn, raw) in record_items {
        let idx = usize::from(*frn);
        if idx < slots.len() {
            slots[idx] = Some(raw.as_slice());
        }
    }
    callback(typed_cat048::TypedRecordRef::new(
        typed_cat048::BINDING,
        &slots,
    ))
}

fn part1_bit(bytes: &[u8], bit_offset: u16) -> u8 {
    let offset = usize::from(bit_offset);
    let byte = bytes[offset / 8];
    let bit_in_byte = offset % 8;
    (byte >> (7 - bit_in_byte)) & 1
}

fn external_sample_data_dir() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("RUSTERIX_EXTERNAL_SAMPLE_DATA_DIR") {
        return Some(PathBuf::from(path));
    }
    None
}

fn parse_external_sample_binding(stem: &str) -> Option<Binding> {
    let bytes = stem.as_bytes();
    if !stem.starts_with("cat") {
        return None;
    }

    let mut idx = 3usize;
    let category_start = idx;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx == category_start || idx + 2 > bytes.len() || &stem[idx..idx + 2] != "ed" {
        return None;
    }
    let category = stem[category_start..idx].parse::<u8>().ok()?;
    idx += 2;

    let major_start = idx;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx == major_start || idx >= bytes.len() || bytes[idx] != b'.' {
        return None;
    }
    let major = stem[major_start..idx].parse::<u8>().ok()?;
    idx += 1;

    let minor_start = idx;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx == minor_start {
        return None;
    }
    let minor = stem[minor_start..idx].parse::<u8>().ok()?;

    Some(Binding::new(category, Edition::new(major, minor)))
}

fn extract_blocks_for_category(bytes: &[u8], category: u8, max_blocks: usize) -> Vec<&[u8]> {
    let mut blocks = Vec::new();
    let mut cursor = 0usize;
    while cursor + super::BLOCK_HEADER_LEN <= bytes.len() && blocks.len() < max_blocks {
        if bytes[cursor] != category {
            cursor += 1;
            continue;
        }
        let block_len = usize::from(u16::from_be_bytes([bytes[cursor + 1], bytes[cursor + 2]]));
        if block_len < super::BLOCK_HEADER_LEN || cursor + block_len > bytes.len() {
            cursor += 1;
            continue;
        }
        blocks.push(&bytes[cursor..cursor + block_len]);
        cursor += block_len;
    }
    blocks
}

fn decode_owned_block_without_panic(bound: &super::BoundDecoder<'_>, block: &[u8]) -> bool {
    let events_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut sink = RecordingSink::default();
        bound.decode_events_in_block(block, &mut sink)
    }));
    assert!(
        events_result.is_ok(),
        "decode_events_in_block panicked on sample block"
    );
    let events_ok = matches!(events_result, Ok(Ok(consumed)) if consumed == block.len());

    let view_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        bound.decode_view_block(block)
    }));
    assert!(
        view_result.is_ok(),
        "decode_view_block panicked on sample block"
    );
    let view_ok = matches!(view_result, Ok(Ok(ref view)) if view.block.len() == block.len());

    events_ok && view_ok
}

fn seeded_next_u8(state: &mut u64) -> u8 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 56) as u8
}

fn cat_items_from_owned_record(record: &OwnedRawRecordSlots) -> Vec<(u16, Vec<u8>)> {
    record
        .present_items()
        .map(|(frn, raw)| (frn, raw.to_vec()))
        .collect()
}

fn cat_items_from_view_record(
    view: &DecodedDataBlockView<'_, '_>,
    record_idx: usize,
) -> Vec<(u16, Vec<u8>)> {
    let mut items = Vec::new();
    let Some(item_count) = view.record_item_count(record_idx) else {
        return items;
    };

    for item_pos in 0..item_count {
        let Some((profile, frn, raw)) = view.item_raw_with_profile(record_idx, item_pos) else {
            continue;
        };
        if profile == ProfileId::Cat {
            items.push((frn, raw.to_vec()));
        }
    }

    items
}

fn cat_owned_slots_from_view_record(
    view: &DecodedDataBlockView<'_, '_>,
    record_idx: usize,
) -> OwnedRawRecordSlots {
    let mut max_frn = 0usize;
    let Some(item_count) = view.record_item_count(record_idx) else {
        return vec![None].into();
    };

    for item_pos in 0..item_count {
        let Some((profile, frn, _raw)) = view.item_raw_with_profile(record_idx, item_pos) else {
            continue;
        };
        if profile == ProfileId::Cat {
            max_frn = max_frn.max(usize::from(frn));
        }
    }

    let mut slots = vec![None; max_frn.max(1) + 1];
    for item_pos in 0..item_count {
        let Some((profile, frn, raw)) = view.item_raw_with_profile(record_idx, item_pos) else {
            continue;
        };
        if profile != ProfileId::Cat {
            continue;
        }
        let idx = usize::from(frn);
        if idx >= slots.len() {
            slots.resize(idx + 1, None);
        }
        slots[idx] = Some(raw.to_vec());
    }

    slots.into()
}

fn cat_owned_slots_from_block(
    bound: &super::BoundDecoder<'_>,
    block: &[u8],
) -> Vec<OwnedRawRecordSlots> {
    let view = bound
        .decode_view_block(block)
        .expect("roundtrip source block should decode");
    (0..view.record_count())
        .map(|record_idx| cat_owned_slots_from_view_record(&view, record_idx))
        .collect()
}

fn assert_cat_semantic_records_eq(
    expected: &[OwnedRawRecordSlots],
    decoded: &DecodedDataBlockView<'_, '_>,
) {
    assert_eq!(
        decoded.record_count(),
        expected.len(),
        "record count mismatch after roundtrip"
    );

    for (record_idx, expected_record) in expected.iter().enumerate() {
        let expected_items = cat_items_from_owned_record(expected_record);
        let actual_items = cat_items_from_view_record(decoded, record_idx);
        assert_eq!(
            actual_items, expected_items,
            "CAT semantic mismatch at record {record_idx}"
        );
    }
}

#[test]
fn decoder_accepts_supported_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };

    runtime
        .decoder(cat048_binding())
        .expect("supported binding should bind");
}

#[test]
fn encoder_accepts_supported_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");
    assert_eq!(bound.binding(), cat048_binding());
    assert_eq!(bound.options(), CodecOptions::default());
}

#[test]
fn encoder_rejects_unknown_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let binding = Binding::new(34, Edition::new(1, 0));

    let err = runtime
        .encoder(binding)
        .expect_err("unknown encode binding should fail");
    assert_eq!(err, BindError::UnknownBinding(binding));
}

#[test]
fn encoder_with_options_retains_options() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        invalid_fspec_policy: InvalidFspecPolicy::IgnoreInvalidInNested,
        ..CodecOptions::default()
    };

    let bound = runtime
        .encoder_with_options(cat048_binding(), options)
        .expect("encode binding with options should succeed");
    assert_eq!(bound.options(), options);
}

#[test]
fn encoder_raw_fallback_allows_missing_ref_override_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RawFallback,
        ..CodecOptions::default()
    };

    let bound = runtime
        .encoder_with_options(cat048_binding_with_missing_ref(), options)
        .expect("raw-fallback encoder bind should retain missing nested REF overrides");
    assert_eq!(bound.binding(), cat048_binding_with_missing_ref());
    assert_eq!(bound.options(), options);
}

#[test]
fn encoder_require_typed_rejects_missing_ref_override_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RequireTyped,
        ..CodecOptions::default()
    };

    let err = runtime
        .encoder_with_options(cat048_binding_with_missing_ref(), options)
        .expect_err("RequireTyped encoder bind should reject missing nested REF overrides");
    assert_eq!(
        err,
        BindError::UnknownBinding(cat048_binding_with_missing_ref())
    );
}

#[test]
fn encoder_accepts_explicit_ref_edition_override() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let binding = cat048_binding().with_ref_edition(Edition::new(1, 11));

    let bound = runtime
        .encoder(binding)
        .expect("explicit REF binding should be accepted when descriptor exists");
    assert_eq!(bound.binding(), binding);
}

#[test]
fn encoder_matches_decoder_outcomes_for_generated_cat_bindings_and_ref_overrides() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let mut checked_bindings = 0usize;

    for descriptor in REGISTRY
        .descriptors
        .iter()
        .filter(|descriptor| descriptor.key.profile == ProfileId::Cat)
    {
        let binding = Binding::new(
            descriptor.key.category,
            Edition::new(descriptor.key.edition_major, descriptor.key.edition_minor),
        );
        assert_bind_parity(&runtime, binding);
        checked_bindings += 1;

        for ref_descriptor in REGISTRY.descriptors.iter().filter(|candidate| {
            candidate.key.category == descriptor.key.category
                && candidate.key.profile == ProfileId::Ref
        }) {
            let ref_binding = binding.with_ref_edition(Edition::new(
                ref_descriptor.key.edition_major,
                ref_descriptor.key.edition_minor,
            ));
            assert_bind_parity(&runtime, ref_binding);
            checked_bindings += 1;
        }

        let missing_ref_major = 255u8;
        let missing_ref_minor = descriptor.key.category;
        assert!(
            !REGISTRY.descriptors.iter().any(|candidate| {
                candidate.key.category == descriptor.key.category
                    && candidate.key.profile == ProfileId::Ref
                    && candidate.key.edition_major == missing_ref_major
                    && candidate.key.edition_minor == missing_ref_minor
            }),
            "test precondition violated: generated REF override unexpectedly exists for CAT{} {}.{}",
            descriptor.key.category,
            missing_ref_major,
            missing_ref_minor
        );

        let missing_ref_binding =
            binding.with_ref_edition(Edition::new(missing_ref_major, missing_ref_minor));
        assert_bind_parity(&runtime, missing_ref_binding);
        checked_bindings += 1;
    }

    assert!(
        checked_bindings > 0,
        "expected CAT bindings in generated registry"
    );
}

#[test]
fn encode_owned_block_from_raw_records_empty_input_is_header_only() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let encoded = bound
        .encode_block_from_raw(&[])
        .expect("empty input should encode");
    assert_eq!(encoded, vec![48, 0, 3]);
}

#[test]
fn encode_owned_block_from_raw_records_empty_input_extends_output_in_into_form() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let mut out = vec![0xCA, 0xFE];
    let mut prefix = out.clone();
    bound
        .encode_block_from_raw_into(&[], &mut out)
        .expect("empty input should encode");
    prefix.extend_from_slice(&[48, 0, 3]);
    assert_eq!(out, prefix);
}

#[test]
fn encode_owned_block_from_raw_records_into_is_failure_atomic() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let valid_f0 = [0xAA, 0xBB];
    let mut valid_slots = vec![None; 3];
    valid_slots[1] = Some(valid_f0.as_slice());

    let invalid = [0x00];
    let invalid_slots = [Some(invalid.as_slice())];

    let mut out = vec![0xAA, 0xBB];
    let before = out.clone();
    let err = bound
        .encode_block_from_raw_into(
            &[valid_slots.as_slice(), invalid_slots.as_slice()],
            &mut out,
        )
        .expect_err("slot 0 in second record should fail");
    assert_eq!(out, before);
    assert_eq!(err.record_idx, Some(1));
    assert_eq!(err.context, "slot 0 must be absent");
}

#[test]
fn encode_owned_block_from_owned_records_into_is_failure_atomic() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let valid_slots: OwnedRawRecordSlots = vec![None, Some(vec![0xAA, 0xBB]), None].into();
    let invalid_slots: OwnedRawRecordSlots = vec![Some(vec![0x00])].into();

    let mut out = vec![0xAA, 0xBB];
    let before = out.clone();
    let err = bound
        .encode_block_slots_into(&[valid_slots, invalid_slots], &mut out)
        .expect_err("slot 0 in second record should fail");
    assert_eq!(out, before);
    assert_eq!(err.record_idx, Some(1));
    assert_eq!(err.context, "slot 0 must be absent");
}

#[test]
fn encode_empty_record_uses_single_zero_fspec() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let slots = vec![None, None];
    let encoded = bound
        .encode_block_from_raw(&[slots.as_slice()])
        .expect("single empty record should encode");
    assert_eq!(encoded, vec![48, 0, 4, 0x00]);
}

#[test]
fn encode_owned_block_rejects_missing_slot_zero() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let payload = [0x00];
    let slots = [Some(payload.as_slice())];
    let err = bound
        .encode_block_from_raw(&[slots.as_slice()])
        .expect_err("slot 0 presence should fail");
    assert_eq!(err.record_idx, Some(0));
    assert_eq!(err.frn, Some(0));
    assert_eq!(err.context, "slot 0 must be absent");
}

#[test]
fn encode_fixed_item_length_mismatch_reports_record_context() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let mut slots = vec![None; 3];
    let bad_payload: &[u8] = &[0xFF];
    slots[1] = Some(bad_payload);
    let err = bound
        .encode_block_from_raw(&[slots.as_slice()])
        .expect_err("bad fixed-size item length should fail");
    assert_eq!(err.context, "invalid fixed-size item length");
    assert_eq!(err.record_idx, Some(0));
    assert_eq!(err.frn, Some(1));
}

#[test]
fn encode_variable_item_must_consume_full_payload() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let mut slots = vec![None; 4];
    let extra_var_payload: &[u8] = &[0x81, 0x00, 0xAA];
    slots[3] = Some(extra_var_payload);
    let err = bound
        .encode_block_from_raw(&[slots.as_slice()])
        .expect_err("variable payload mismatch should fail");
    assert_eq!(
        err.context,
        "variable item does not consume entire raw payload"
    );
    assert_eq!(err.record_idx, Some(0));
    assert_eq!(err.frn, Some(3));
}

#[test]
fn encode_owned_block_from_raw_records_into_matches_new_vec_api() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let mut slots = vec![None; 3];
    let frn1 = [0xAA, 0xBB];
    let frn2 = [0x01, 0x02, 0x03];
    slots[1] = Some(frn1.as_slice());
    slots[2] = Some(frn2.as_slice());
    let records = [slots.as_slice()];

    let direct = bound
        .encode_block_from_raw(&records)
        .expect("roundtrip-compatible encoding");
    let mut accumulated = Vec::new();
    bound
        .encode_block_from_raw_into(&records, &mut accumulated)
        .expect("into API should match vec API");
    assert_eq!(accumulated, direct);
}

#[test]
fn encode_fixed_block_roundtrips_via_decoder_and_matches_expected_bytes() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound_encoder = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");
    let bound_decoder = runtime
        .decoder(cat048_binding())
        .expect("supported decode binding should bind");

    let mut slots = vec![None; 3];
    let frn1 = [0xAA, 0xBB];
    let frn2 = [0x01, 0x02, 0x03];
    slots[1] = Some(frn1.as_slice());
    slots[2] = Some(frn2.as_slice());
    let encoded = bound_encoder
        .encode_block_from_raw(&[slots.as_slice()])
        .expect("fixture-style encode should succeed");

    let mut sink = RecordingSink::default();
    let consumed = bound_decoder
        .decode_events_in_block(&encoded, &mut sink)
        .expect("roundtrip decode should succeed");

    assert_eq!(consumed, encoded.len());
    assert_eq!(encoded, fixed_block_one_record());
    assert_eq!(
        sink.items,
        vec![
            (ProfileId::Cat, 1, vec![0xAA, 0xBB]),
            (ProfileId::Cat, 2, vec![0x01, 0x02, 0x03]),
        ]
    );
}

#[test]
fn encode_owned_block_from_raw_records_fails_on_length_overflow() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let payload = [0xAA, 0xBB, 0xCC];
    let template: Vec<Option<&[u8]>> = vec![None, None, Some(payload.as_slice())];
    let mut records = Vec::with_capacity(16384);
    for _ in 0..16384 {
        records.push(template.as_slice());
    }

    let err = bound
        .encode_block_from_raw(&records)
        .expect_err("payload beyond u16::MAX should be rejected");
    assert_eq!(err.context, "encoded block length exceeds u16::MAX");
    assert_eq!(err.offset, 1);
    assert_eq!(err.category, 48);
    assert!(err.record_idx.is_none());
}

#[test]
fn encode_owned_block_from_raw_records_uses_selector_to_resolve_case() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat001_binding())
        .expect("supported encode binding should bind");

    let selector_frn1 = [0x80];
    let track_field = [0x55];
    let mut slots = vec![None; 23];
    slots[2] = Some(selector_frn1.as_slice());
    slots[22] = Some(track_field.as_slice());

    let encoded = bound
        .encode_block_from_raw(&[slots.as_slice()])
        .expect("selector-resolved track case should encode");
    assert_eq!(encoded, cat001_track_block_frn22());
}

#[test]
fn encode_owned_block_from_raw_records_rejects_records_missing_selector_item() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat001_binding())
        .expect("supported encode binding should bind");

    let mut slots = vec![None; 23];
    let track_field = [0x55];
    slots[22] = Some(track_field.as_slice());

    let err = bound
        .encode_block_from_raw(&[slots.as_slice()])
        .expect_err("selector absence should fail");
    assert_eq!(err.context, "selector FRN not present in record slots");
    assert_eq!(err.record_idx, Some(0));
    assert_eq!(err.frn, Some(2));
}

#[test]
fn typed_record_builder_into_raw_roundtrip_via_raw_encoder() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding())
        .expect("supported encode binding should bind");

    let mut builder = typed_cat048::TypedRecordBuilder::new();
    builder
        .i010()
        .set_sac(0xAA)
        .expect("semantic setter should succeed")
        .set_sic(0xBB)
        .expect("semantic setter should succeed");
    builder
        .i140()
        .set_i140(516.0234375)
        .expect("semantic setter should succeed");

    let record = builder.build();
    assert!(!record.as_raw().is_present(0));
    let raw = record.into_raw();

    let encoded = bound
        .encode_block_slots(&[raw])
        .expect("explicit raw escape hatch should drive raw encoder");
    assert_eq!(encoded, fixed_block_one_record());
}

#[test]
fn typed_record_builder_re_nested_handoff_roundtrip_via_explicit_raw_encoder() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .encoder(cat048_binding_with_ref())
        .expect("supported CAT+REF encode binding should bind");

    let mut ref_builder = typed_cat048_ref::TypedRecordBuilder::new();
    ref_builder
        .err()
        .set_ierr(57005.7421875)
        .expect("semantic setter should succeed");

    let mut cat_builder = typed_cat048::TypedRecordBuilder::with_binding(
        typed_cat048::BINDING.with_ref_edition(typed_cat048_ref::BINDING.edition),
    );
    cat_builder
        .re()
        .set_nested(ref_builder)
        .expect("nested typed handoff should succeed");
    let raw = cat_builder.build().into_raw();

    let encoded = bound
        .encode_block_slots(&[raw])
        .expect("typed nested handoff should encode after explicit raw conversion");
    assert_eq!(encoded, cat_re_block_with_ref_err_payload());
}

#[test]
fn typed_record_builder_invalid_scaled_value_returns_error() {
    let mut builder = typed_cat048::TypedRecordBuilder::new();
    let err = builder
        .i140()
        .set_i140(f64::INFINITY)
        .expect_err("non-finite scaled values should fail");
    assert_eq!(err, typed_cat048::TypedEncodeError::InvalidScaledValue);
}

#[test]
fn raw_record_builder_rejects_payload_over_u16_max() {
    let mut builder = RawRecordBuilder::new(cat048_binding());
    let raw = vec![0u8; usize::from(u16::MAX) + 1];

    let err = builder
        .set_item_raw(1, &raw)
        .expect_err("oversized raw items should be rejected");

    assert_eq!(err, RawRecordBuildError::RawItemTooLong { len: raw.len() });
}

#[test]
fn typed_record_builder_set_raw_rejects_payload_over_u16_max() {
    let mut builder = typed_cat048::TypedRecordBuilder::new();
    let raw = vec![0u8; usize::from(u16::MAX) + 1];

    let err = builder
        .i120()
        .set_raw(&raw)
        .expect_err("oversized typed raw items should be rejected");

    assert_eq!(
        err,
        typed_cat048::TypedEncodeError::RawItemTooLong { len: raw.len() }
    );
}

#[test]
fn encode_roundtrip_canonical_fixtures_are_byte_equal() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let fixtures = [
        (cat048_binding(), fixed_block_one_record()),
        (cat001_binding(), cat001_track_block_frn22()),
        (
            cat048_binding_with_ref(),
            cat_re_block_with_ref_err_payload(),
        ),
    ];

    for (binding, fixture) in fixtures {
        let bound_decoder = runtime
            .decoder(binding)
            .expect("fixture decode binding should bind");
        let bound_encoder = runtime
            .encoder(binding)
            .expect("fixture encode binding should bind");
        let slots = cat_owned_slots_from_block(&bound_decoder, &fixture);

        let encoded = bound_encoder
            .encode_block_slots(&slots)
            .expect("fixture should roundtrip through encoder");
        assert_eq!(
            encoded, fixture,
            "canonical fixture drift for CAT{}/{}",
            binding.category, binding.edition
        );
    }
}

#[test]
fn external_samples_roundtrip_semantics_for_supported_bindings() {
    let Some(sample_dir) = external_sample_data_dir() else {
        eprintln!(
            "skipping external semantic roundtrip test (RUSTERIX_EXTERNAL_SAMPLE_DATA_DIR not set)"
        );
        return;
    };
    if !sample_dir.is_dir() {
        eprintln!(
            "skipping external semantic roundtrip test (missing dir): {}",
            sample_dir.display()
        );
        return;
    }

    let mut files = fs::read_dir(&sample_dir)
        .unwrap_or_else(|err| panic!("failed to read sample dir {}: {err}", sample_dir.display()))
        .filter_map(|entry| entry.ok().map(|item| item.path()))
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("bin"))
        .collect::<Vec<PathBuf>>();
    files.sort();

    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let mut exercised_bindings = 0usize;
    let mut exercised_blocks = 0usize;

    for path in files {
        if exercised_bindings >= 6 {
            break;
        }

        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        let Some(binding) = parse_external_sample_binding(stem) else {
            continue;
        };
        let Ok(bound_decoder) = runtime.decoder(binding) else {
            continue;
        };
        let Ok(bound_encoder) = runtime.encoder(binding) else {
            continue;
        };

        let bytes = fs::read(&path)
            .unwrap_or_else(|err| panic!("failed to read sample {}: {err}", path.display()));
        let blocks = extract_blocks_for_category(&bytes, binding.category, 4);
        if blocks.is_empty() {
            continue;
        }

        exercised_bindings += 1;
        for block in blocks {
            let expected_slots = cat_owned_slots_from_block(&bound_decoder, block);
            let encoded = bound_encoder
                .encode_block_slots(&expected_slots)
                .expect("decode-derived raw slots should be encodable");
            let decoded = bound_decoder
                .decode_view_block(&encoded)
                .expect("re-encoded block should decode");
            assert_cat_semantic_records_eq(&expected_slots, &decoded);
            exercised_blocks += 1;
        }
    }

    assert!(
        exercised_bindings > 0 && exercised_blocks > 0,
        "no supported external sample bindings exercised for semantic roundtrip in {}",
        sample_dir.display()
    );
}

#[test]
fn encode_roundtrip_fuzz_cat048_raw_slots_semantic_invariant() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound_encoder = runtime
        .encoder(cat048_binding())
        .expect("CAT048 encode binding should bind");
    let bound_decoder = runtime
        .decoder(cat048_binding())
        .expect("CAT048 decode binding should bind");

    let mut seed = 0x7D11_9B42_DA4E_3C19u64;
    for iteration in 0..192usize {
        let mut record: OwnedRawRecordSlots = vec![None; 28].into();

        if (seeded_next_u8(&mut seed) & 1) != 0 {
            record.set_slot(1, &[seeded_next_u8(&mut seed), seeded_next_u8(&mut seed)]);
        }
        if (seeded_next_u8(&mut seed) & 1) != 0 {
            record.set_slot(
                2,
                &[
                    seeded_next_u8(&mut seed),
                    seeded_next_u8(&mut seed),
                    seeded_next_u8(&mut seed),
                ],
            );
        }
        if (seeded_next_u8(&mut seed) & 1) != 0 {
            let fx_len = usize::from((seeded_next_u8(&mut seed) % 3) + 1);
            let mut raw = Vec::with_capacity(fx_len);
            for octet_idx in 0..fx_len {
                let mut octet = seeded_next_u8(&mut seed);
                if octet_idx + 1 == fx_len {
                    octet &= 0xFE;
                } else {
                    octet |= 0x01;
                }
                raw.push(octet);
            }
            record.set_slot(3, &raw);
        }
        if (seeded_next_u8(&mut seed) & 1) != 0 {
            let payload_len = usize::from((seeded_next_u8(&mut seed) % 4) + 1);
            let total_len = payload_len + 1;
            let mut raw = Vec::with_capacity(total_len);
            raw.push(u8::try_from(total_len).expect("len8 payload should fit u8"));
            for _ in 0..payload_len {
                raw.push(seeded_next_u8(&mut seed));
            }
            record.set_slot(27, &raw);
        }

        let expected_items = cat_items_from_owned_record(&record);
        let encoded = bound_encoder
            .encode_block_slots(&[record])
            .expect("generated CAT048 record should encode");
        let decoded = bound_decoder
            .decode_view_block(&encoded)
            .expect("encoded CAT048 fuzz block should decode");

        assert_eq!(decoded.record_count(), 1, "fuzz iteration {iteration}");
        let actual_items = cat_items_from_view_record(&decoded, 0);
        assert_eq!(
            actual_items, expected_items,
            "CAT048 semantic roundtrip drift at iteration {iteration}"
        );
    }
}

#[test]
fn encode_roundtrip_fuzz_cat001_sparse_high_frn_semantic_invariant() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound_encoder = runtime
        .encoder(cat001_binding())
        .expect("CAT001 encode binding should bind");
    let bound_decoder = runtime
        .decoder(cat001_binding())
        .expect("CAT001 decode binding should bind");

    let mut seed = 0xA4E2_6C99_1FB0_552Du64;
    for iteration in 0..96usize {
        let record_count = usize::from((seeded_next_u8(&mut seed) % 6) + 1);
        let mut records = Vec::with_capacity(record_count);
        for _ in 0..record_count {
            let mut slots = vec![None; 23];
            slots[2] = Some(vec![0x80]);
            slots[22] = Some(vec![seeded_next_u8(&mut seed)]);
            records.push(slots.into());
        }

        let encoded = bound_encoder
            .encode_block_slots(&records)
            .expect("generated CAT001 sparse record set should encode");
        let decoded = bound_decoder
            .decode_view_block(&encoded)
            .expect("encoded CAT001 sparse block should decode");
        assert_cat_semantic_records_eq(&records, &decoded);

        assert_eq!(
            decoded.record_count(),
            record_count,
            "CAT001 sparse roundtrip record-count drift at iteration {iteration}"
        );
    }
}

#[test]
fn external_samples_decode_for_supported_bindings() {
    let Some(sample_dir) = external_sample_data_dir() else {
        eprintln!(
            "skipping external sample smoke test (RUSTERIX_EXTERNAL_SAMPLE_DATA_DIR not set)"
        );
        return;
    };
    if !sample_dir.is_dir() {
        eprintln!(
            "skipping external sample smoke test (missing dir): {}",
            sample_dir.display()
        );
        return;
    }

    let mut files = fs::read_dir(&sample_dir)
        .unwrap_or_else(|err| panic!("failed to read sample dir {}: {err}", sample_dir.display()))
        .filter_map(|entry| entry.ok().map(|item| item.path()))
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("bin"))
        .collect::<Vec<PathBuf>>();
    files.sort();

    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let mut supported_files = 0usize;

    for path in files {
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        let Some(binding) = parse_external_sample_binding(stem) else {
            continue;
        };
        let Ok(bound) = runtime.decoder(binding) else {
            continue;
        };
        supported_files += 1;

        let bytes = fs::read(&path)
            .unwrap_or_else(|err| panic!("failed to read sample {}: {err}", path.display()));
        let blocks = extract_blocks_for_category(&bytes, binding.category, 64);
        assert!(
            !blocks.is_empty(),
            "no parseable CAT{} blocks found in {}",
            binding.category,
            path.display()
        );

        let any_success = blocks
            .iter()
            .any(|block| decode_owned_block_without_panic(&bound, block));
        assert!(
            any_success,
            "no successful decode for supported binding CAT{}/{} on sample {}",
            binding.category,
            binding.edition,
            path.display()
        );
    }

    assert!(
        supported_files > 0,
        "no supported external sample bindings discovered in {}",
        sample_dir.display()
    );
}

#[test]
fn decoder_rejects_unknown_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let binding = Binding::new(34, Edition::new(1, 0));

    let err = runtime
        .decoder(binding)
        .expect_err("unknown binding should fail");
    assert_eq!(err, BindError::UnknownBinding(binding));
}

#[test]
fn decoder_rejects_generated_binding_without_runtime_implementation() {
    let binding = Binding::new(34, Edition::new(1, 29));
    let generated = GeneratedRegistry {
        descriptors: &[],
        fingerprint_sha256: [0; 32],
        table_format_version: 1,
        source_ref: "test-only",
    };
    let runtime = RuntimeRegistry {
        generated: &generated,
    };

    let err = runtime
        .decoder(binding)
        .expect_err("bind must fail when runtime descriptor is missing");
    assert_eq!(err, BindError::UnknownBinding(binding));
}

#[test]
fn decoder_reports_generated_descriptor_validation_error() {
    let binding = cat048_binding();
    let mut descriptor = *descriptor_for_key(cat048_descriptor_key());
    descriptor.uap_cases = &[];
    let descriptors = Box::leak(vec![descriptor].into_boxed_slice());
    let generated = GeneratedRegistry {
        descriptors,
        fingerprint_sha256: [0; 32],
        table_format_version: 1,
        source_ref: "test-only",
    };
    let runtime = RuntimeRegistry {
        generated: &generated,
    };

    let err = runtime
        .decoder(binding)
        .expect_err("invalid generated descriptor should fail with descriptor context");

    match err {
        BindError::InvalidDescriptor {
            binding: err_binding,
            error,
        } => {
            assert_eq!(err_binding, binding);
            assert_eq!(error.context(), "no UAP cases are defined");
            assert_eq!(error.category(), binding.category);
        }
        other => panic!("expected invalid descriptor error, got {other:?}"),
    }
}

#[test]
fn decoder_accepts_generated_ref_binding_with_runtime_support() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };

    runtime
        .decoder(cat048_binding_with_ref())
        .expect("generated REF binding should bind");
}

#[test]
fn decoder_accepts_explicit_ref_edition_override() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let binding = cat048_binding().with_ref_edition(Edition::new(1, 11));

    runtime
        .decoder(binding)
        .expect("explicit REF edition should bind when descriptor exists");
}

#[test]
fn decoder_with_options_retains_options() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        invalid_fspec_policy: InvalidFspecPolicy::IgnoreInvalidInNested,
        ..CodecOptions::default()
    };

    let bound = runtime
        .decoder_with_options(cat048_binding(), options)
        .expect("binding with decode options should succeed");
    assert_eq!(bound.options(), options);
}

#[test]
fn decoder_raw_fallback_allows_missing_ref_override_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RawFallback,
        ..CodecOptions::default()
    };

    let bound = runtime
        .decoder_with_options(cat048_binding_with_missing_ref(), options)
        .expect("raw-fallback decoder bind should retain missing nested REF overrides");
    assert_eq!(bound.binding(), cat048_binding_with_missing_ref());
    assert_eq!(bound.options(), options);
}

#[test]
fn decoder_require_typed_rejects_missing_ref_override_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RequireTyped,
        ..CodecOptions::default()
    };

    let err = runtime
        .decoder_with_options(cat048_binding_with_missing_ref(), options)
        .expect_err("RequireTyped decoder bind should reject missing nested REF overrides");
    assert_eq!(
        err,
        BindError::UnknownBinding(cat048_binding_with_missing_ref())
    );
}

#[test]
fn typed_decoder_accepts_supported_binding_and_retains_options() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RequireTyped,
        ..CodecOptions::default()
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding(), options)
        .expect("typed binding should succeed");
    assert_eq!(bound.binding(), cat048_binding());
    assert_eq!(bound.options(), options);
}

#[test]
fn typed_decoder_rejects_unknown_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let binding = Binding::new(34, Edition::new(1, 0));
    let err = runtime
        .record_decoder_with_options(binding, CodecOptions::default())
        .expect_err("unknown typed binding should fail");
    assert_eq!(err, BindError::UnknownBinding(binding));
}

#[test]
fn codec_accepts_supported_binding_and_retains_options() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RequireTyped,
        invalid_fspec_policy: InvalidFspecPolicy::IgnoreInvalidInNested,
    };
    let bound = runtime
        .codec_with_options(cat048_binding(), options)
        .expect("codec binding should succeed");
    assert_eq!(bound.binding(), cat048_binding());
    assert_eq!(bound.options(), options);
}

#[test]
fn codec_raw_fallback_allows_missing_ref_override_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RawFallback,
        ..CodecOptions::default()
    };

    let bound = runtime
        .codec_with_options(cat048_binding_with_missing_ref(), options)
        .expect("raw-fallback codec bind should retain missing nested REF overrides");
    assert_eq!(bound.binding(), cat048_binding_with_missing_ref());
    assert_eq!(bound.options(), options);
}

#[test]
fn codec_require_typed_rejects_missing_ref_override_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RequireTyped,
        ..CodecOptions::default()
    };

    let err = runtime
        .codec_with_options(cat048_binding_with_missing_ref(), options)
        .expect_err("RequireTyped codec bind should reject missing nested REF overrides");
    assert_eq!(
        err,
        BindError::UnknownBinding(cat048_binding_with_missing_ref())
    );
}

#[test]
fn codec_rejects_unknown_binding() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let binding = Binding::new(34, Edition::new(1, 0));
    let err = runtime
        .codec(binding)
        .expect_err("unknown codec binding should fail");
    assert_eq!(err, BindError::UnknownBinding(binding));
}

#[test]
fn codec_decode_owned_stream_collects_owned_records_and_supports_projection() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let codec = runtime
        .codec(cat048_binding())
        .expect("codec binding should succeed");
    let decoded = codec
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    assert_eq!(decoded.block_count(), 1);
    assert_eq!(decoded.record_count(), 1);
    let first = decoded.records().first().expect("record should exist");
    assert_eq!(first.raw_item(1), Some(&[0xAA, 0xBB][..]));
    let typed = first.typed_view();
    let projected = typed_cat048::TypedRecordRef::new(typed_cat048::BINDING, typed.slots());
    let (sac, sic) = (
        projected.i010().and_then(|i010| i010.sac()),
        projected.i010().and_then(|i010| i010.sic()),
    );
    assert_eq!(sac, Some(0xAA));
    assert_eq!(sic, Some(0xBB));

    let (typed_sac, typed_sic) = (
        projected.i010().and_then(|i010| i010.sac()),
        projected.i010().and_then(|i010| i010.sic()),
    );
    assert_eq!(typed_sac, Some(0xAA));
    assert_eq!(typed_sic, Some(0xBB));
}

#[test]
fn codec_encode_batch_matches_raw_encoder_output() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let codec = runtime
        .codec(cat048_binding())
        .expect("codec binding should succeed");
    let raw_encoder = runtime
        .encoder(cat048_binding())
        .expect("encoder binding should succeed");
    let bytes = fixed_block_one_record();
    let decoded = codec
        .decode_stream(&bytes)
        .expect("codec decode should succeed");
    let encoded_from_batch = codec
        .encode_decoded(&decoded)
        .expect("codec encode should succeed");
    let encoded_from_raw = raw_encoder
        .encode_block(decoded.records())
        .expect("raw encode should succeed");
    assert_eq!(encoded_from_batch, encoded_from_raw);
}

#[test]
fn codec_encode_block_records_treats_implicit_and_explicit_default_ref_as_equivalent() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let implicit_codec = runtime
        .codec(cat048_binding())
        .expect("implicit default REF codec should bind");
    let explicit_codec = runtime
        .codec(cat048_binding_with_ref())
        .expect("explicit default REF codec should bind");

    let implicit_record = implicit_codec
        .decode_stream(&cat_re_block_with_ref_err_payload())
        .expect("implicit default REF decode should succeed")
        .into_records()
        .into_iter()
        .next()
        .expect("decoded implicit record should exist");
    let explicit_record = explicit_codec
        .decode_stream(&cat_re_block_with_ref_err_payload())
        .expect("explicit default REF decode should succeed")
        .into_records()
        .into_iter()
        .next()
        .expect("decoded explicit record should exist");

    assert_eq!(
        explicit_codec
            .encode_block(&[implicit_record])
            .expect("explicit codec should accept implicit default REF record"),
        cat_re_block_with_ref_err_payload()
    );
    assert_eq!(
        implicit_codec
            .encode_block(&[explicit_record])
            .expect("implicit codec should accept explicit default REF record"),
        cat_re_block_with_ref_err_payload()
    );
}

#[test]
fn codec_encode_batch_rejects_record_binding_mismatch() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let codec = runtime
        .codec(cat048_binding())
        .expect("codec binding should succeed");
    let older_codec = runtime
        .codec(Binding::new(48, Edition::new(1, 31)))
        .expect("older codec binding should succeed");
    let mut decoded = codec
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    let older_record = older_codec
        .decode_stream(&fixed_block_one_record())
        .expect("older codec decode should succeed")
        .into_records()
        .into_iter()
        .next()
        .expect("older record should exist");

    decoded.records_mut()[0] = older_record;

    let err = codec
        .encode_decoded(&decoded)
        .expect_err("record binding mismatch should fail before encode");
    assert_eq!(err.context, "decoded stream record binding mismatch");
    assert_eq!(err.category, cat048_binding().category);
    assert_eq!(err.record_idx, Some(0));
}

#[test]
fn raw_encoder_rejects_record_binding_mismatch() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let codec = runtime
        .codec(cat048_binding())
        .expect("codec binding should succeed");
    let raw_encoder = runtime
        .encoder(cat048_binding())
        .expect("encoder binding should succeed");
    let older_codec = runtime
        .codec(Binding::new(48, Edition::new(1, 31)))
        .expect("older codec binding should succeed");
    let mut decoded = codec
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    let older_record = older_codec
        .decode_stream(&fixed_block_one_record())
        .expect("older codec decode should succeed")
        .into_records()
        .into_iter()
        .next()
        .expect("older record should exist");

    decoded.records_mut()[0] = older_record;

    let err = raw_encoder
        .encode_block(decoded.records())
        .expect_err("record binding mismatch should fail before raw encode");
    assert_eq!(err.context, "record binding mismatch");
    assert_eq!(err.category, cat048_binding().category);
    assert_eq!(err.record_idx, Some(0));
}

#[test]
fn codec_encode_batch_accepts_equivalent_default_ref_record_replacement() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let implicit_codec = runtime
        .codec(cat048_binding())
        .expect("implicit default REF codec should bind");
    let explicit_codec = runtime
        .codec(cat048_binding_with_ref())
        .expect("explicit default REF codec should bind");
    let mut decoded = implicit_codec
        .decode_stream(&cat_re_block_with_ref_err_payload())
        .expect("implicit default REF decode should succeed");
    let replacement = explicit_codec
        .decode_stream(&cat_re_block_with_ref_err_payload())
        .expect("explicit default REF decode should succeed")
        .into_records()
        .into_iter()
        .next()
        .expect("replacement record should exist");

    decoded.records_mut()[0] = replacement;

    assert_eq!(
        implicit_codec
            .encode_decoded(&decoded)
            .expect("equivalent default REF replacement should re-encode"),
        cat_re_block_with_ref_err_payload()
    );
}

#[test]
fn codec_encode_batch_treats_implicit_and_explicit_default_ref_bindings_as_equivalent() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let implicit_codec = runtime
        .codec(cat048_binding())
        .expect("implicit default REF codec should bind");
    let explicit_codec = runtime
        .codec(cat048_binding_with_ref())
        .expect("explicit default REF codec should bind");

    let implicit_decoded = implicit_codec
        .decode_stream(&cat_re_block_with_ref_err_payload())
        .expect("implicit default REF decode should succeed");
    let explicit_decoded = explicit_codec
        .decode_stream(&cat_re_block_with_ref_err_payload())
        .expect("explicit default REF decode should succeed");

    assert_eq!(
        explicit_codec
            .encode_decoded(&implicit_decoded)
            .expect("explicit codec should accept implicit default REF batch"),
        cat_re_block_with_ref_err_payload()
    );
    assert_eq!(
        implicit_codec
            .encode_decoded(&explicit_decoded)
            .expect("implicit codec should accept explicit default REF batch"),
        cat_re_block_with_ref_err_payload()
    );
}

#[test]
fn codec_encode_batch_keeps_empty_decode_empty() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let codec = runtime
        .codec(cat048_binding())
        .expect("codec binding should succeed");

    let decoded = codec
        .decode_stream(&[])
        .expect("empty decode should succeed");
    assert_eq!(decoded.consumed(), 0);
    assert_eq!(decoded.block_count(), 0);
    assert_eq!(decoded.record_count(), 0);

    let encoded = codec
        .encode_decoded(&decoded)
        .expect("empty batch encode should succeed");
    assert!(encoded.is_empty());
}

#[test]
fn codec_encode_batch_preserves_multi_block_framing() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let codec = runtime
        .codec(cat048_binding())
        .expect("codec binding should succeed");
    let mut bytes = fixed_block_one_record();
    bytes.extend_from_slice(&fixed_block_two_records());

    let decoded = codec
        .decode_stream(&bytes)
        .expect("codec decode should succeed");
    assert_eq!(decoded.block_count(), 2);
    assert_eq!(decoded.record_count(), 3);

    let encoded = codec
        .encode_decoded(&decoded)
        .expect("codec encode should preserve decoded framing");
    assert_eq!(encoded, bytes);
}

#[test]
fn decode_owned_stream_reports_stream_relative_offset_for_later_block_error() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let codec = runtime
        .codec(cat048_binding())
        .expect("codec binding should succeed");
    let first = fixed_block_one_record();
    let malformed_second = truncated_fixed_item_block();

    let single_err = codec
        .decode_stream(&malformed_second)
        .expect_err("single malformed block should fail");
    let mut stream = first.clone();
    stream.extend_from_slice(&malformed_second);
    let stream_err = codec
        .decode_stream(&stream)
        .expect_err("second malformed block should fail");

    assert_eq!(stream_err.context, single_err.context);
    assert_eq!(stream_err.category, single_err.category);
    assert_eq!(stream_err.frn, single_err.frn);
    assert_eq!(stream_err.item, single_err.item);
    assert_eq!(stream_err.offset, first.len() + single_err.offset);
}

#[test]
fn decode_events_in_stream_reports_stream_relative_offset_for_later_block_error() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .decoder(cat048_binding())
        .expect("decoder binding should succeed");
    let first = fixed_block_one_record();
    let malformed_second = truncated_fixed_item_block();

    let mut single_sink = RecordingSink::default();
    let single_err = bound
        .decode_events_in_stream(&malformed_second, &mut single_sink)
        .expect_err("single malformed block should fail");
    let mut stream = first.clone();
    stream.extend_from_slice(&malformed_second);
    let mut stream_sink = RecordingSink::default();
    let stream_err = bound
        .decode_events_in_stream(&stream, &mut stream_sink)
        .expect_err("second malformed block should fail");

    assert_eq!(stream_err.context, single_err.context);
    assert_eq!(stream_err.category, single_err.category);
    assert_eq!(stream_err.frn, single_err.frn);
    assert_eq!(stream_err.item, single_err.item);
    assert_eq!(stream_err.offset, first.len() + single_err.offset);
}

#[test]
fn decode_events_in_blocks_reports_stream_relative_offset_for_later_block_error() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding(), CodecOptions::default())
        .expect("typed binding should succeed");
    let first = fixed_block_one_record();
    let malformed_second = truncated_fixed_item_block();

    let mut single_sink = TypedRecordingSink::default();
    let single_err = bound
        .decode_records_in_stream(&malformed_second, &mut single_sink)
        .expect_err("single malformed block should fail");
    let TypedDecodeError::Decode(single_decode) = single_err else {
        panic!("unexpected sink error variant for malformed block");
    };

    let mut stream = first.clone();
    stream.extend_from_slice(&malformed_second);
    let mut stream_sink = TypedRecordingSink::default();
    let stream_err = bound
        .decode_records_in_stream(&stream, &mut stream_sink)
        .expect_err("second malformed block should fail");
    let TypedDecodeError::Decode(stream_decode) = stream_err else {
        panic!("unexpected sink error variant for malformed block");
    };

    assert_eq!(stream_decode.context, single_decode.context);
    assert_eq!(stream_decode.category, single_decode.category);
    assert_eq!(stream_decode.frn, single_decode.frn);
    assert_eq!(stream_decode.item, single_decode.item);
    assert_eq!(stream_decode.offset, first.len() + single_decode.offset);
}

#[test]
fn decode_records_consumes_single_block_and_emits_borrowed_records() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding(), CodecOptions::default())
        .expect("typed binding should succeed");
    let bytes = fixed_block_two_records();
    let mut sink = TypedRecordingSink::default();

    let consumed = bound
        .decode_records_in_block(&bytes, &mut sink)
        .expect("typed decode should succeed");

    assert_eq!(consumed, bytes.len());
    assert_eq!(
        sink.records,
        vec![
            vec![(1, vec![0xAA, 0xBB]), (2, vec![0x01, 0x02, 0x03])],
            vec![(1, vec![0xAA, 0xBB]), (2, vec![0x01, 0x02, 0x03])],
        ]
    );
}

#[test]
fn decode_records_uses_selector_resolved_uap_case_dispatch() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat001_binding(), CodecOptions::default())
        .expect("typed CAT001 binding should succeed");
    let bytes = cat001_track_block_frn22();
    let mut sink = TypedRecordingSink::default();

    let consumed = bound
        .decode_records_in_block(&bytes, &mut sink)
        .expect("typed decode should select CAT001 track UAP case");

    assert_eq!(consumed, bytes.len());
    assert_eq!(sink.records, vec![vec![(2, vec![0x80]), (22, vec![0x55])]]);
}

#[test]
fn decode_records_rejects_selector_case_fspec_overflow() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat001_binding(), CodecOptions::default())
        .expect("typed CAT001 binding should succeed");
    let mut sink = TypedRecordingSink::default();

    let err = bound
        .decode_records_in_block(&cat001_plot_case_fspec_overflow_block(), &mut sink)
        .expect_err("typed decode should reject selector-case FSPEC overflow");
    match err {
        TypedDecodeError::Decode(decode_err) => {
            assert_eq!(
                decode_err.context,
                "FSPEC exceeds resolved UAP case max_fspec_bytes"
            );
            assert_eq!(decode_err.category, 1);
            assert_eq!(decode_err.offset, 6);
        }
        TypedDecodeError::Sink(sink_err) => {
            panic!("unexpected sink error variant: {sink_err}");
        }
    }
}

#[test]
fn decode_records_propagates_sink_error() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding(), CodecOptions::default())
        .expect("typed binding should succeed");
    let mut sink = TypedRecordingSink {
        records: Vec::new(),
        nested_records: Vec::new(),
        fail_after_records: Some(0),
    };

    let err = bound
        .decode_records_in_block(&fixed_block_one_record(), &mut sink)
        .expect_err("typed sink error should propagate");
    assert_eq!(err, TypedDecodeError::Sink("typed sink rejected record"));
}

#[test]
fn decode_records_record_ref_with_typed_projects_typed_constructor() {
    #[derive(Default)]
    struct TypedRefProjectionSink {
        records: Vec<(Option<u8>, Option<u8>)>,
    }

    impl<'a> TypedRecordSink<'a> for TypedRefProjectionSink {
        type Error = &'static str;

        fn on_record(&mut self, record: RecordRef<'_, 'a>) -> Result<(), Self::Error> {
            let typed = record.typed_view();
            let typed = typed_cat048::TypedRecordRef::new(typed_cat048::BINDING, typed.slots());
            let projected = (
                typed.i010().and_then(|i010| i010.sac()),
                typed.i010().and_then(|i010| i010.sic()),
            );
            self.records.push(projected);
            Ok(())
        }
    }

    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding(), CodecOptions::default())
        .expect("typed binding should succeed");
    let bytes = fixed_block_one_record();
    let mut sink = TypedRefProjectionSink::default();

    let consumed = bound
        .decode_records_in_block(&bytes, &mut sink)
        .expect("typed decode should succeed");
    assert_eq!(consumed, bytes.len());
    assert_eq!(sink.records, vec![(Some(0xAA), Some(0xBB))]);
}

#[test]
fn decode_records_in_block_rejects_trailing_bytes() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding(), CodecOptions::default())
        .expect("typed binding should succeed");
    let block_len = fixed_block_one_record().len();
    let mut bytes = fixed_block_one_record();
    bytes.push(0xFF);
    let mut sink = TypedRecordingSink::default();

    let err = bound
        .decode_records_in_block(&bytes, &mut sink)
        .expect_err("single-block record decode should reject trailing bytes");

    match err {
        TypedDecodeError::Decode(err) => {
            assert_eq!(err.context, "trailing bytes after single data block");
            assert_eq!(err.offset, block_len);
        }
        TypedDecodeError::Sink(_) => panic!("unexpected sink error"),
    }
}

#[test]
fn decode_records_reports_malformed_decode_errors() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding(), CodecOptions::default())
        .expect("typed binding should succeed");
    let mut sink = TypedRecordingSink::default();

    let err = bound
        .decode_records_in_block(&truncated_fixed_item_block(), &mut sink)
        .expect_err("malformed typed decode should fail");
    match err {
        TypedDecodeError::Decode(decode_err) => {
            assert_eq!(decode_err.context, "truncated fixed-size item");
            assert_eq!(decode_err.category, 48);
            assert_eq!(decode_err.frn, Some(2));
        }
        TypedDecodeError::Sink(sink_err) => {
            panic!("unexpected sink error variant: {sink_err}");
        }
    }
}

#[test]
fn decode_records_keeps_options_in_bound_state() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RequireTyped,
        ..CodecOptions::default()
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding(), options)
        .expect("typed binding should succeed");
    assert_eq!(bound.options(), options);

    let mut sink = TypedRecordingSink::default();
    let consumed = bound
        .decode_records_in_block(&fixed_block_one_record(), &mut sink)
        .expect("typed decode should succeed when no nested-coupled item is present");
    assert_eq!(consumed, fixed_block_one_record().len());
    assert_eq!(
        sink.records,
        vec![vec![(1, vec![0xAA, 0xBB]), (2, vec![0x01, 0x02, 0x03])]]
    );
}

#[test]
fn decode_records_decodes_nested_items_when_coupling_exists() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding_with_ref(), CodecOptions::default())
        .expect("typed binding with REF override should succeed");
    let mut sink = TypedRecordingSink::default();

    let consumed = bound
        .decode_records_in_block(&cat_re_block_with_ref_err_payload(), &mut sink)
        .expect("typed nested decode should succeed");

    assert_eq!(consumed, cat_re_block_with_ref_err_payload().len());
    assert_eq!(
        sink.records,
        vec![vec![(28, vec![0x05, 0x08, 0xDE, 0xAD, 0xBE])]]
    );
    assert_eq!(
        sink.nested_records,
        vec![vec![(ProfileId::Ref, 5, vec![0xDE, 0xAD, 0xBE])]]
    );
}

#[test]
fn decode_records_nested_invalid_fspec_strict_mode_errors() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding_with_ref(), CodecOptions::default())
        .expect("typed binding with REF override should succeed");
    let mut sink = TypedRecordingSink::default();
    let err = bound
        .decode_records_in_block(&cat_re_block_with_invalid_nested_fspec(), &mut sink)
        .expect_err("strict typed mode should fail on nested invalid FSPEC");
    match err {
        TypedDecodeError::Decode(decode_err) => {
            assert!(
                decode_err.context == FSPEC_UNDEFINED_FRN_CONTEXT
                    || decode_err.context == FSPEC_SPARE_UNDEFINED_FRN_CONTEXT
            );
        }
        TypedDecodeError::Sink(sink_err) => {
            panic!("unexpected sink error variant: {sink_err}");
        }
    }
}

#[test]
fn decode_records_nested_invalid_fspec_lenient_mode_suppresses_and_reports() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let options = CodecOptions {
        nested_policy: NestedTypedPolicy::RawFallback,
        invalid_fspec_policy: InvalidFspecPolicy::IgnoreInvalidInNested,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding_with_ref(), options)
        .expect("typed binding with REF override should succeed");
    let block = cat_re_block_with_invalid_nested_fspec();
    let mut sink = TypedRecordingSink::default();
    let stats = bound
        .decode_records_in_block_with_report(&block, &mut sink)
        .expect("lenient typed mode should continue after nested invalid FSPEC");
    assert_eq!(stats.consumed, block.len());
    assert_eq!(stats.report.suppressed_nested_invalid_fspec, 1);
    assert_eq!(sink.records, vec![vec![(28, block[7..].to_vec())]]);
    assert_eq!(sink.nested_records, vec![vec![]]);
}

#[test]
fn decode_records_raw_fallback_allows_missing_nested_typed_coupling() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(
            cat048_binding_with_missing_ref(),
            CodecOptions {
                nested_policy: NestedTypedPolicy::RawFallback,
                ..CodecOptions::default()
            },
        )
        .expect("typed binding should retain unresolved nested couplings for fallback mode");
    let mut sink = TypedRecordingSink::default();

    let consumed = bound
        .decode_records_in_block(&cat_re_block_with_ref_err_payload(), &mut sink)
        .expect("raw fallback should allow decode when typed coupling is unavailable");

    assert_eq!(consumed, cat_re_block_with_ref_err_payload().len());
    assert_eq!(
        sink.records,
        vec![vec![(28, vec![0x05, 0x08, 0xDE, 0xAD, 0xBE])]]
    );
    assert_eq!(sink.nested_records, vec![vec![]]);
}

#[test]
fn decode_records_require_typed_fails_when_nested_coupling_is_missing() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(
            cat048_binding_with_missing_ref(),
            CodecOptions {
                nested_policy: NestedTypedPolicy::RequireTyped,
                ..CodecOptions::default()
            },
        )
        .expect("typed binding should succeed and defer missing-coupling failure to decode");
    let mut sink = TypedRecordingSink::default();

    let err = bound
        .decode_records_in_block(&cat_re_block_with_ref_err_payload(), &mut sink)
        .expect_err("RequireTyped policy should fail when typed nested coupling is missing");
    match err {
        TypedDecodeError::Decode(decode_err) => {
            assert_eq!(
                decode_err.context,
                "typed nested coupling unavailable for item"
            );
            assert_eq!(decode_err.category, 48);
            assert_eq!(decode_err.frn, Some(28));
        }
        TypedDecodeError::Sink(sink_err) => {
            panic!("unexpected sink error variant: {sink_err}");
        }
    }
}

#[test]
fn typed_variation_fixed_positive_and_malformed_paths() {
    let sink = decode_records_success(
        cat048_binding(),
        CodecOptions::default(),
        &fixed_block_one_record(),
    );
    assert_eq!(sink.records.len(), 1);

    with_cat048_typed_record(&sink.records[0], |record| {
        let n010 = record.i010().expect("FRN1 should be present");
        let sac = n010.sac().expect("SAC field should decode");
        let sic = n010.sic().expect("SIC field should decode");
        assert_eq!(sac, 0xAA);
        assert_eq!(sic, 0xBB);
        let sac_bits = n010.sac_bits().expect("SAC bits should decode");
        let sic_bits = n010.sic_bits().expect("SIC bits should decode");
        assert_eq!(sac_bits.bytes(), &[0xAA, 0xBB]);
        assert_eq!(sac_bits.bit_offset(), 0);
        assert_eq!(sac_bits.bit_len(), 8);
        assert_eq!(sic_bits.bytes(), &[0xAA, 0xBB]);
        assert_eq!(sic_bits.bit_offset(), 8);
        assert_eq!(sic_bits.bit_len(), 8);
    });

    let err = decode_records_decode_error(
        cat048_binding(),
        CodecOptions::default(),
        &truncated_fixed_item_block(),
    );
    assert_eq!(err.context, "truncated fixed-size item");
    assert_eq!(err.frn, Some(2));
}

#[test]
fn typed_variation_group_positive_and_malformed_paths() {
    let sink = decode_records_success(
        cat048_binding(),
        CodecOptions::default(),
        &group_block_frn4(),
    );
    assert_eq!(sink.records, vec![vec![(4, vec![0x11, 0x22, 0x33, 0x44])]]);

    with_cat048_typed_record(&sink.records[0], |record| {
        let n040 = record.i040().expect("FRN4 should be present");
        let rho = n040.rho().expect("RHO field should decode");
        let theta = n040.theta().expect("THETA field should decode");
        assert!(rho.is_finite());
        assert!(theta.is_finite());
        let rho_bits = n040.rho_bits().expect("RHO bits should decode");
        let theta_bits = n040.theta_bits().expect("THETA bits should decode");
        assert_eq!(rho_bits.bytes(), &[0x11, 0x22, 0x33, 0x44]);
        assert_eq!(rho_bits.bit_offset(), 0);
        assert_eq!(rho_bits.bit_len(), 16);
        assert_eq!(theta_bits.bytes(), &[0x11, 0x22, 0x33, 0x44]);
        assert_eq!(theta_bits.bit_offset(), 16);
        assert_eq!(theta_bits.bit_len(), 16);
    });

    let err = decode_records_decode_error(
        cat048_binding(),
        CodecOptions::default(),
        &truncated_group_block_frn4(),
    );
    assert_eq!(err.context, "truncated fixed-size item");
    assert_eq!(err.frn, Some(4));
}

#[test]
fn typed_variation_compound_positive_and_malformed_paths() {
    let sink = decode_records_success(
        cat048_binding(),
        CodecOptions::default(),
        &compound_block_frn20(),
    );
    assert_eq!(sink.records, vec![vec![(20, vec![0x80, 0x12, 0x34])]]);

    with_cat048_typed_record(&sink.records[0], |record| {
        let n120 = record.i120().expect("FRN20 should be present");
        assert_eq!(n120.raw(), &[0x80, 0x12, 0x34]);
        let cal = n120.cal().expect("compound projected field should decode");
        assert_eq!(cal, -460.0);
        let cal_bits = n120
            .cal_bits()
            .expect("compound projected raw bits should decode");
        assert_eq!(cal_bits.bytes(), &[0x12, 0x34]);
        assert_eq!(cal_bits.bit_offset(), 6);
        assert_eq!(cal_bits.bit_len(), 10);
    });

    let err = decode_records_decode_error(
        cat048_binding(),
        CodecOptions::default(),
        &malformed_compound_block_frn20_spare_presence(),
    );
    assert_eq!(
        err.context,
        "compound presence bit set without subitem entry"
    );
    assert_eq!(err.frn, Some(20));
}

#[test]
fn typed_variation_extended_positive_and_malformed_paths() {
    let sink = decode_records_success(
        cat048_binding(),
        CodecOptions::default(),
        &variable_block_frn3_fx_chain(),
    );
    assert_eq!(sink.records, vec![vec![(3, vec![0x81, 0x00])]]);

    with_cat048_typed_record(&sink.records[0], |record| {
        let n020 = record.i020().expect("FRN3 should be present");
        assert_eq!(n020.raw(), &[0x81, 0x00]);
        assert_eq!(
            n020.typ(),
            Some(4),
            "extended projected accessor should decode deterministic value"
        );
        let typ_bits = n020
            .typ_bits()
            .expect("extended projected raw bits should decode");
        assert_eq!(typ_bits.bytes(), &[0x81, 0x00]);
        assert_eq!(typ_bits.bit_offset(), 0);
        assert_eq!(typ_bits.bit_len(), 3);
    });

    let err = decode_records_decode_error(
        cat048_binding(),
        CodecOptions::default(),
        &truncated_variable_fx_block(),
    );
    assert_eq!(err.context, "TAKE_FX_CHAIN exceeds payload bounds");
    assert_eq!(err.frn, Some(3));
}

#[test]
fn typed_variation_repetitive_regular_positive_and_malformed_paths() {
    let sink = decode_records_success(
        cat048_binding(),
        CodecOptions::default(),
        &repetitive_regular_block_frn10(),
    );
    assert_eq!(
        sink.records,
        vec![vec![(
            10,
            vec![
                0x02, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x20, 0x21, 0x22, 0x23, 0x24,
                0x25, 0x26, 0x27,
            ],
        )]]
    );

    with_cat048_typed_record(&sink.records[0], |record| {
        let mut iter = record.i250().expect("FRN10 should be present");
        assert_eq!(
            iter.next().expect("first repetitive element").raw(),
            &[0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17]
        );
        assert_eq!(
            iter.next().expect("second repetitive element").raw(),
            &[0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27]
        );
        assert!(
            iter.next().is_none(),
            "iterator should stop after REP8 element count"
        );
    });

    let err = decode_records_decode_error(
        cat048_binding(),
        CodecOptions::default(),
        &malformed_repetitive_regular_block_frn10_bounds(),
    );
    assert_eq!(err.context, "TAKE_REP8 exceeds payload bounds");
    assert_eq!(err.frn, Some(10));
}

#[test]
fn typed_variation_repetitive_fx_positive_and_malformed_paths() {
    let sink = decode_records_success(
        cat048_binding(),
        CodecOptions::default(),
        &repetitive_fx_block_frn16(),
    );
    assert_eq!(sink.records, vec![vec![(16, vec![0x81, 0x00])]]);

    with_cat048_typed_record(&sink.records[0], |record| {
        let mut iter = record.i030().expect("FRN16 should be present");
        assert_eq!(iter.next().expect("first FX element").raw(), &[0x81]);
        assert_eq!(iter.next().expect("second FX element").raw(), &[0x00]);
        assert!(
            iter.next().is_none(),
            "FX iterator should terminate cleanly"
        );
    });

    let err = decode_records_decode_error(
        cat048_binding(),
        CodecOptions::default(),
        &malformed_repetitive_fx_block_frn16_termination(),
    );
    assert_eq!(err.context, "TAKE_FX_CHAIN exceeds payload bounds");
    assert_eq!(err.frn, Some(16));
}

#[test]
fn typed_variation_explicit_positive_and_policy_paths() {
    let typed_sink = decode_records_success(
        cat048_binding_with_ref(),
        CodecOptions::default(),
        &cat_re_block_with_ref_err_payload(),
    );
    assert_eq!(
        typed_sink.records,
        vec![vec![(28, vec![0x05, 0x08, 0xDE, 0xAD, 0xBE])]]
    );
    assert_eq!(
        typed_sink.nested_records,
        vec![vec![(ProfileId::Ref, 5, vec![0xDE, 0xAD, 0xBE])]]
    );
    with_cat048_typed_record(&typed_sink.records[0], |record| {
        assert_eq!(
            record
                .re()
                .expect("FRN28 explicit item should be present")
                .raw(),
            &[0x05, 0x08, 0xDE, 0xAD, 0xBE]
        );
    });

    let fallback_sink = decode_records_success(
        cat048_binding_with_missing_ref(),
        CodecOptions {
            nested_policy: NestedTypedPolicy::RawFallback,
            ..CodecOptions::default()
        },
        &cat_re_block_with_ref_err_payload(),
    );
    assert_eq!(
        fallback_sink.records,
        vec![vec![(28, vec![0x05, 0x08, 0xDE, 0xAD, 0xBE])]]
    );
    assert_eq!(fallback_sink.nested_records, vec![vec![]]);

    let require_typed_err = decode_records_decode_error(
        cat048_binding_with_missing_ref(),
        CodecOptions {
            nested_policy: NestedTypedPolicy::RequireTyped,
            ..CodecOptions::default()
        },
        &cat_re_block_with_ref_err_payload(),
    );
    assert_eq!(
        require_typed_err.context,
        "typed nested coupling unavailable for item"
    );
    assert_eq!(require_typed_err.frn, Some(28));

    let len8_err = decode_records_decode_error(
        cat048_binding(),
        CodecOptions::default(),
        &malformed_explicit_block_frn27_len8_zero(),
    );
    assert_eq!(len8_err.context, "TAKE_LEN8 length octet is zero");
    assert_eq!(len8_err.frn, Some(27));
}

#[test]
fn typed_variation_dependent_typed_raw_and_malformed_branch_paths() {
    let typed_sink = decode_records_success(
        cat048_binding_with_ref(),
        CodecOptions::default(),
        &cat_re_block_with_ref_err_payload(),
    );
    assert_eq!(
        typed_sink.nested_records,
        vec![vec![(ProfileId::Ref, 5, vec![0xDE, 0xAD, 0xBE])]]
    );

    let raw_fallback_sink = decode_records_success(
        cat048_binding_with_missing_ref(),
        CodecOptions {
            nested_policy: NestedTypedPolicy::RawFallback,
            ..CodecOptions::default()
        },
        &cat_re_block_with_ref_err_payload(),
    );
    assert_eq!(raw_fallback_sink.nested_records, vec![vec![]]);
    assert_eq!(typed_sink.records, raw_fallback_sink.records);

    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .record_decoder_with_options(cat048_binding_with_ref(), CodecOptions::default())
        .expect("typed binding with REF override should succeed");
    let mut sink = TypedRecordingSink::default();
    let malformed_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        bound.decode_records_in_block(&cat_re_block_with_truncated_ref_err_payload(), &mut sink)
    }));
    assert!(
        malformed_result.is_ok(),
        "typed decode should not panic on malformed dependent-like branch"
    );
    match malformed_result
        .expect("panic is handled above")
        .expect_err("malformed dependent-like branch should return decode error")
    {
        TypedDecodeError::Decode(err) => {
            assert_eq!(err.context, "truncated fixed-size item");
            assert_eq!(err.frn, Some(5));
        }
        TypedDecodeError::Sink(sink_err) => {
            panic!("unexpected sink error variant: {sink_err}");
        }
    }
}

#[test]
fn edition_parsing_uses_single_version_string() {
    assert_eq!("1.32".parse::<Edition>().unwrap(), Edition::new(1, 32));
    assert!("1".parse::<Edition>().is_err());
    assert!("1.x".parse::<Edition>().is_err());
}

#[test]
fn binding_parsing_accepts_display_and_slash_syntax() {
    let cat_only = Binding::new(48, Edition::new(1, 32));
    let with_ref = cat_only.with_ref_edition(Edition::new(1, 13));

    assert_eq!("CAT048/1.32".parse::<Binding>().unwrap(), cat_only);
    assert_eq!("CAT048 v1.32".parse::<Binding>().unwrap(), cat_only);
    assert_eq!("CAT048/1.32 REF/1.13".parse::<Binding>().unwrap(), with_ref);
    assert_eq!(
        "CAT048 v1.32 REF v1.13".parse::<Binding>().unwrap(),
        with_ref
    );

    assert_eq!(cat_only.to_string().parse::<Binding>().unwrap(), cat_only);
    assert_eq!(with_ref.to_string().parse::<Binding>().unwrap(), with_ref);
}

#[test]
fn decode_events_in_block_ref_binding_decodes_cat_records_without_re() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .decoder(cat048_binding_with_ref())
        .expect("REF binding should bind");
    let mut sink = RecordingSink::default();

    let consumed = bound
        .decode_events_in_block(&fixed_block_one_record(), &mut sink)
        .expect("REF binding should decode CAT path");
    assert_eq!(consumed, 9);
    assert_eq!(sink.record_starts, vec![0]);
    assert_eq!(sink.record_ends, vec![0]);
    assert_eq!(
        sink.items,
        vec![
            (ProfileId::Cat, 1, vec![0xAA, 0xBB]),
            (ProfileId::Cat, 2, vec![0x01, 0x02, 0x03]),
        ]
    );
}

#[test]
fn decode_events_in_block_consumes_single_block_and_emits_callbacks() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let bytes = fixed_block_one_record();

    let mut sink = RecordingSink::default();
    let consumed = bound.decode_events_in_block(&bytes, &mut sink).unwrap();

    assert_eq!(consumed, bytes.len());
    assert_eq!(sink.record_starts, vec![0]);
    assert_eq!(sink.record_ends, vec![0]);
    assert_eq!(
        sink.items,
        vec![
            (ProfileId::Cat, 1, vec![0xAA, 0xBB]),
            (ProfileId::Cat, 2, vec![0x01, 0x02, 0x03]),
        ]
    );
    assert!(sink.fields.is_empty());
}

#[test]
fn decode_events_in_block_rejects_trailing_bytes() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let block_len = fixed_block_one_record().len();
    let mut bytes = fixed_block_one_record();
    bytes.extend_from_slice(&[0xFF, 0xEE, 0xDD]);

    let err = bound
        .decode_events_in_block(&bytes, &mut RecordingSink::default())
        .expect_err("single-block event decode should reject trailing bytes");

    match err {
        EventDecodeError::Decode(err) => {
            assert_eq!(err.context, "trailing bytes after single data block");
            assert_eq!(err.offset, block_len);
        }
        EventDecodeError::Sink(_) => panic!("unexpected sink error"),
    }
}

#[test]
fn decode_events_in_block_wants_field_raw_gate_controls_emission() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let mut sink = RecordingSink {
        want_fields: true,
        ..Default::default()
    };

    bound
        .decode_events_in_block(&fixed_block_one_record(), &mut sink)
        .unwrap();

    assert_eq!(sink.fields.len(), 3);
    assert_eq!(sink.fields[0], (1, 0, 8, vec![0xAA, 0xBB]));
    assert_eq!(sink.fields[1], (2, 8, 8, vec![0xAA, 0xBB]));
    assert_eq!(sink.fields[2], (3, 0, 24, vec![0x01, 0x02, 0x03]));
}

#[test]
fn decode_events_in_block_runtime_field_filter_controls_primary_emission() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let mut sink = RecordingSink {
        want_fields: true,
        wanted_runtime_field_ids: vec![1, 3],
        ..Default::default()
    };

    bound
        .decode_events_in_block(&fixed_block_one_record(), &mut sink)
        .unwrap();

    assert_eq!(
        sink.fields,
        vec![
            (1, 0, 8, vec![0xAA, 0xBB]),
            (3, 0, 24, vec![0x01, 0x02, 0x03]),
        ]
    );
}

#[test]
fn emit_field_callbacks_validates_bounds_before_runtime_filter() {
    let descriptor = descriptor_for_key(cat048_descriptor_key());
    let mut sink = RecordingSink {
        want_fields: true,
        wanted_runtime_field_ids: vec![999],
        ..Default::default()
    };
    let err =
        emit_field_callbacks_for_profile(&mut sink, descriptor, 0, 1, &[], 48, BLOCK_HEADER_LEN)
            .expect_err("bounds check should run even when the runtime field is filtered");
    assert_eq!(err.context, "field bit range exceeds item bytes");
    assert_eq!(err.frn, Some(1));
    assert!(sink.fields.is_empty());
}

#[test]
fn decode_events_in_block_loops_records_until_block_end() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let mut sink = RecordingSink::default();
    let consumed = bound
        .decode_events_in_block(&fixed_block_two_records(), &mut sink)
        .unwrap();

    assert_eq!(consumed, 15);
    assert_eq!(sink.record_starts, vec![0, 1]);
    assert_eq!(sink.record_ends, vec![0, 1]);
    assert_eq!(sink.items.len(), 4);
}

#[test]
fn decode_events_in_block_variable_fx_chain_item_is_emitted() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let mut sink = RecordingSink::default();
    let consumed = bound
        .decode_events_in_block(&variable_block_frn3_fx_chain(), &mut sink)
        .unwrap();

    assert_eq!(consumed, 6);
    assert_eq!(sink.record_starts, vec![0]);
    assert_eq!(sink.record_ends, vec![0]);
    assert_eq!(sink.items, vec![(ProfileId::Cat, 3, vec![0x81, 0x00])]);
}

#[test]
fn decode_events_in_block_variable_len8_item_is_emitted() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let mut sink = RecordingSink::default();
    let consumed = bound
        .decode_events_in_block(&variable_block_frn27_len8(), &mut sink)
        .unwrap();

    assert_eq!(consumed, 10);
    assert_eq!(
        sink.items,
        vec![(ProfileId::Cat, 27, vec![0x03, 0xAA, 0xBB])]
    );
}

#[test]
fn decode_events_in_block_cat_profile_decodes_nested_re_items_by_default() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let mut sink = RecordingSink::default();

    let consumed = bound
        .decode_events_in_block(&cat_re_block_with_ref_err_payload(), &mut sink)
        .unwrap();

    assert_eq!(consumed, 12);
    assert_eq!(
        sink.items,
        vec![
            (ProfileId::Cat, 28, vec![0x05, 0x08, 0xDE, 0xAD, 0xBE]),
            (ProfileId::Ref, 5, vec![0xDE, 0xAD, 0xBE]),
        ]
    );
    assert!(sink.fields.is_empty());
}

#[test]
fn decode_events_in_block_raw_fallback_missing_ref_override_preserves_re_payload_as_cat_raw() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .decoder_with_options(
            cat048_binding_with_missing_ref(),
            CodecOptions {
                nested_policy: NestedTypedPolicy::RawFallback,
                ..CodecOptions::default()
            },
        )
        .expect("raw fallback decoder bind should succeed for unresolved REF override");
    let mut sink = RecordingSink {
        want_fields: true,
        ..Default::default()
    };

    let consumed = bound
        .decode_events_in_block(&cat_re_block_with_ref_err_payload(), &mut sink)
        .expect("raw fallback event decode should preserve unresolved RE payload");

    assert_eq!(consumed, cat_re_block_with_ref_err_payload().len());
    assert_eq!(
        sink.items,
        vec![(ProfileId::Cat, 28, vec![0x05, 0x08, 0xDE, 0xAD, 0xBE])]
    );
    assert!(sink.fields.is_empty());
}

#[test]
fn decode_events_in_block_item_callbacks_include_profile_for_nested_frn_collisions() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let mut sink = RecordingSink::default();

    let consumed = bound
        .decode_events_in_block(&cat_re_block_with_cat_frn5_and_ref_err_payload(), &mut sink)
        .unwrap();

    assert_eq!(
        consumed,
        cat_re_block_with_cat_frn5_and_ref_err_payload().len()
    );
    assert_eq!(sink.items.len(), 3);
    assert_eq!(sink.items[0].0, ProfileId::Cat);
    assert_eq!(sink.items[0].1, 5);
    assert_eq!(
        sink.items[1],
        (ProfileId::Cat, 28, vec![0x05, 0x08, 0xDE, 0xAD, 0xBE])
    );
    assert_eq!(sink.items[2], (ProfileId::Ref, 5, vec![0xDE, 0xAD, 0xBE]));
}

#[test]
fn decode_events_in_block_nested_invalid_fspec_strict_mode_errors() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let mut sink = RecordingSink::default();
    let err = bound
        .decode_events_in_block(&cat_re_block_with_invalid_nested_fspec(), &mut sink)
        .expect_err("strict mode should fail on nested invalid FSPEC");
    assert!(
        err.context == FSPEC_UNDEFINED_FRN_CONTEXT
            || err.context == FSPEC_SPARE_UNDEFINED_FRN_CONTEXT
    );
}

#[test]
fn decode_events_in_block_nested_invalid_fspec_lenient_mode_suppresses_and_reports() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .decoder_with_options(
            cat048_binding(),
            CodecOptions {
                invalid_fspec_policy: InvalidFspecPolicy::IgnoreInvalidInNested,
                ..CodecOptions::default()
            },
        )
        .unwrap();
    let block = cat_re_block_with_invalid_nested_fspec();
    let mut sink = RecordingSink::default();
    let stats = bound
        .decode_events_in_block_with_report(&block, &mut sink)
        .expect("lenient mode should continue after nested invalid FSPEC");
    assert_eq!(stats.consumed, block.len());
    assert_eq!(stats.report.suppressed_nested_invalid_fspec, 1);
    assert_eq!(sink.items, vec![(ProfileId::Cat, 28, block[7..].to_vec())]);
}

#[test]
fn decode_view_block_nested_invalid_fspec_lenient_mode_suppresses_and_reports() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .decoder_with_options(
            cat048_binding(),
            CodecOptions {
                invalid_fspec_policy: InvalidFspecPolicy::IgnoreInvalidInNested,
                ..CodecOptions::default()
            },
        )
        .unwrap();
    let bytes = cat_re_block_with_invalid_nested_fspec();
    let (view, report) = bound
        .decode_view_block_with_report(&bytes)
        .expect("lenient mode should keep decoding view");
    assert_eq!(view.record_count(), 1);
    assert_eq!(view.record_item_count(0), Some(1));
    assert_eq!(
        view.item_raw_by_frn(0, ProfileId::Cat, 28),
        Some(&bytes[7..])
    );
    assert_eq!(report.suppressed_nested_invalid_fspec, 1);
}

#[test]
fn decode_events_in_block_ref_profile_decodes_nested_re_items_and_fields() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding_with_ref()).unwrap();
    let mut sink = RecordingSink {
        want_fields: true,
        ..Default::default()
    };

    let consumed = bound
        .decode_events_in_block(&cat_re_block_with_ref_err_payload(), &mut sink)
        .unwrap();

    assert_eq!(consumed, 12);
    assert_eq!(
        sink.items,
        vec![
            (ProfileId::Cat, 28, vec![0x05, 0x08, 0xDE, 0xAD, 0xBE]),
            (ProfileId::Ref, 5, vec![0xDE, 0xAD, 0xBE]),
        ]
    );
    assert_eq!(
        sink.fields,
        vec![(runtime_ref_field_id(1), 0, 24, vec![0xDE, 0xAD, 0xBE])]
    );
}

#[test]
fn decode_events_in_block_ref_profile_namespaces_nested_ref_field_ids_when_cat_and_ref_collide() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding_with_ref()).unwrap();
    let mut sink = RecordingSink {
        want_fields: true,
        ..Default::default()
    };

    let consumed = bound
        .decode_events_in_block(
            &cat_re_block_with_cat_field_1_and_ref_err_payload(),
            &mut sink,
        )
        .unwrap();

    assert_eq!(consumed, 14);
    assert_eq!(
        sink.fields,
        vec![
            (1, 0, 8, vec![0xAA, 0xBB]),
            (2, 8, 8, vec![0xAA, 0xBB]),
            (runtime_ref_field_id(1), 0, 24, vec![0xDE, 0xAD, 0xBE]),
        ]
    );
}

#[test]
fn decode_events_in_block_cat_profile_namespaces_nested_ref_field_ids_when_cat_and_ref_collide() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let mut sink = RecordingSink {
        want_fields: true,
        ..Default::default()
    };

    let consumed = bound
        .decode_events_in_block(
            &cat_re_block_with_cat_field_1_and_ref_err_payload(),
            &mut sink,
        )
        .unwrap();

    assert_eq!(consumed, 14);
    assert_eq!(
        sink.fields,
        vec![
            (1, 0, 8, vec![0xAA, 0xBB]),
            (2, 8, 8, vec![0xAA, 0xBB]),
            (runtime_ref_field_id(1), 0, 24, vec![0xDE, 0xAD, 0xBE]),
        ]
    );
}

#[test]
fn decode_view_block_returns_block_prefix_and_item_field_access() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let bytes = fixed_block_one_record();

    let view = bound.decode_view_block(&bytes).unwrap();
    assert_eq!(view.block, bytes.as_slice());
    assert_eq!(view.record_count(), 1);
    assert_eq!(view.record_item_count(0), Some(2));
    assert_eq!(
        view.item_raw_by_frn(0, ProfileId::Cat, 1),
        Some(&[0xAA, 0xBB][..])
    );
    assert_eq!(
        view.item_raw_by_frn(0, ProfileId::Cat, 2),
        Some(&[0x01, 0x02, 0x03][..])
    );

    let field_1 = view.field_raw(0, 1).unwrap().expect("field 1 should exist");
    assert_eq!(field_1.bit_offset(), 0);
    assert_eq!(field_1.bit_len(), 8);
    assert_eq!(field_1.bytes(), &[0xAA, 0xBB]);

    let field_3 = view.field_raw(0, 3).unwrap().expect("field 3 should exist");
    assert_eq!(field_3.bit_offset(), 0);
    assert_eq!(field_3.bit_len(), 24);
    assert_eq!(field_3.bytes(), &[0x01, 0x02, 0x03]);

    assert!(view.field_raw(0, 999).unwrap().is_none());
}

#[test]
fn decode_view_block_variable_item_is_accessible() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let bytes = variable_block_frn3_fx_chain();
    let view = bound.decode_view_block(&bytes).unwrap();
    assert_eq!(view.block, &bytes[..]);
    assert_eq!(view.record_count(), 1);
    assert_eq!(view.record_item_count(0), Some(1));
    assert_eq!(
        view.item_raw_by_frn(0, ProfileId::Cat, 3),
        Some(&[0x81, 0x00][..])
    );
    assert!(view.field_raw(0, 12).unwrap().is_none());
}

#[test]
fn decode_view_block_ref_profile_exposes_nested_re_items_and_fields() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding_with_ref()).unwrap();
    let bytes = cat_re_block_with_ref_err_payload();

    let view = bound.decode_view_block(&bytes).unwrap();
    assert_eq!(view.block, &bytes[..12]);
    assert_eq!(view.record_count(), 1);
    assert_eq!(view.record_item_count(0), Some(2));
    assert_eq!(
        view.item_raw(0, 0),
        Some((28, &[0x05, 0x08, 0xDE, 0xAD, 0xBE][..]))
    );
    assert_eq!(view.item_raw(0, 1), Some((5, &[0xDE, 0xAD, 0xBE][..])));

    let field = view
        .field_raw(0, 1)
        .unwrap()
        .expect("REF ERR field should exist");
    assert_eq!(field.bit_offset(), 0);
    assert_eq!(field.bit_len(), 24);
    assert_eq!(field.bytes(), &[0xDE, 0xAD, 0xBE]);

    let qualified_ref = view
        .field_raw(0, runtime_ref_field_id(1))
        .unwrap()
        .expect("qualified REF ERR field should exist");
    assert_eq!(qualified_ref.bit_offset(), 0);
    assert_eq!(qualified_ref.bit_len(), 24);
    assert_eq!(qualified_ref.bytes(), &[0xDE, 0xAD, 0xBE]);
}

#[test]
fn decode_view_block_raw_fallback_missing_ref_override_keeps_only_cat_re_item() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .decoder_with_options(
            cat048_binding_with_missing_ref(),
            CodecOptions {
                nested_policy: NestedTypedPolicy::RawFallback,
                ..CodecOptions::default()
            },
        )
        .expect("raw fallback decoder bind should succeed for unresolved REF override");
    let bytes = cat_re_block_with_ref_err_payload();

    let view = bound
        .decode_view_block(&bytes)
        .expect("raw fallback view decode should preserve unresolved RE payload");
    assert_eq!(view.record_count(), 1);
    assert_eq!(view.record_item_count(0), Some(1));
    assert_eq!(
        view.item_raw_by_frn(0, ProfileId::Cat, 28),
        Some(&[0x05, 0x08, 0xDE, 0xAD, 0xBE][..])
    );
    assert_eq!(view.item_raw_by_frn(0, ProfileId::Ref, 5), None);
    assert!(
        view.field_raw(0, runtime_ref_field_id(1))
            .unwrap()
            .is_none()
    );
}

#[test]
fn decode_view_block_rejects_trailing_bytes() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let block_len = fixed_block_one_record().len();
    let mut bytes = fixed_block_one_record();
    bytes.extend_from_slice(&[0xAA, 0xAA]);

    let err = bound
        .decode_view_block(&bytes)
        .expect_err("single-block view decode should reject trailing bytes");

    assert_eq!(err.context, "trailing bytes after single data block");
    assert_eq!(err.offset, block_len);
}

#[test]
fn decode_view_block_item_raw_by_frn_disambiguates_nested_profile_collisions() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding_with_ref()).unwrap();
    let bytes = cat_re_block_with_cat_frn5_and_ref_err_payload();

    let view = bound.decode_view_block(&bytes).unwrap();
    assert_eq!(view.record_count(), 1);
    assert_eq!(view.record_item_count(0), Some(3));
    assert_eq!(
        view.item_raw_by_frn(0, ProfileId::Cat, 5),
        Some(&[0xA5, 0xA5][..])
    );
    assert_eq!(
        view.item_raw_by_frn(0, ProfileId::Ref, 5),
        Some(&[0xDE, 0xAD, 0xBE][..])
    );
}

#[test]
fn decode_view_block_ref_profile_prefers_cat_field_ids_and_accepts_qualified_ref_field_ids() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding_with_ref()).unwrap();
    let bytes = cat_re_block_with_cat_field_1_and_ref_err_payload();

    let view = bound.decode_view_block(&bytes).unwrap();
    assert_eq!(view.record_count(), 1);
    assert_eq!(view.record_item_count(0), Some(3));

    let cat_field = view
        .field_raw(0, 1)
        .unwrap()
        .expect("CAT field 1 should be selected on unqualified collision");
    assert_eq!(cat_field.bit_offset(), 0);
    assert_eq!(cat_field.bit_len(), 8);
    assert_eq!(cat_field.bytes(), &[0xAA, 0xBB]);

    let qualified_ref = view
        .field_raw(0, runtime_ref_field_id(1))
        .unwrap()
        .expect("qualified REF field 1 should be selectable");
    assert_eq!(qualified_ref.bit_offset(), 0);
    assert_eq!(qualified_ref.bit_len(), 24);
    assert_eq!(qualified_ref.bytes(), &[0xDE, 0xAD, 0xBE]);
}

#[test]
fn decode_view_block_cat_profile_accepts_qualified_ref_field_ids_after_default_ref_expansion() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let bytes = cat_re_block_with_ref_err_payload();

    let view = bound.decode_view_block(&bytes).unwrap();
    assert_eq!(view.record_count(), 1);
    assert_eq!(view.record_item_count(0), Some(2));
    assert_eq!(
        view.item_raw(0, 0),
        Some((28, &[0x05, 0x08, 0xDE, 0xAD, 0xBE][..]))
    );
    assert_eq!(view.item_raw(0, 1), Some((5, &[0xDE, 0xAD, 0xBE][..])));

    assert!(
        view.field_raw(0, 1).unwrap().is_none(),
        "unqualified field IDs stay CAT-only for CAT profile"
    );

    let qualified_ref = view
        .field_raw(0, runtime_ref_field_id(1))
        .unwrap()
        .expect("qualified REF field should be selectable");
    assert_eq!(qualified_ref.bit_offset(), 0);
    assert_eq!(qualified_ref.bit_len(), 24);
    assert_eq!(qualified_ref.bytes(), &[0xDE, 0xAD, 0xBE]);
}

#[test]
fn decode_ref_profile_reports_nested_re_payload_errors() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding_with_ref()).unwrap();
    let bytes = cat_re_block_with_truncated_ref_err_payload();

    let events_err = bound
        .decode_events_in_block(&bytes, &mut RecordingSink::default())
        .unwrap_err();
    let view_err = bound.decode_view_block(&bytes).unwrap_err();

    assert_eq!(events_err.context, "truncated fixed-size item");
    assert_eq!(events_err.category, 48);
    assert_eq!(events_err.offset, 9);
    assert_eq!(events_err.frn, Some(5));
    assert_eq!(events_err.item, Some(4));
    assert_eq!(view_err, events_err);
}

#[test]
fn golden_decode_events_in_block_matches_expected_callbacks_across_fixed_and_variable_paths() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let bytes = golden_block_mixed_records();

    let mut sink_a = RecordingSink {
        want_fields: true,
        ..Default::default()
    };
    let mut sink_b = RecordingSink {
        want_fields: true,
        ..Default::default()
    };

    let consumed_a = bound.decode_events_in_block(&bytes, &mut sink_a).unwrap();
    let consumed_b = bound.decode_events_in_block(&bytes, &mut sink_b).unwrap();

    assert_eq!(consumed_a, 25);
    assert_eq!(consumed_b, 25);
    assert_eq!(sink_a, sink_b);
    assert_eq!(sink_a.record_starts, vec![0, 1]);
    assert_eq!(sink_a.record_ends, vec![0, 1]);
    assert_eq!(
        sink_a.items,
        vec![
            (ProfileId::Cat, 1, vec![0xAA, 0xBB]),
            (ProfileId::Cat, 2, vec![0x01, 0x02, 0x03]),
            (ProfileId::Cat, 3, vec![0x81, 0x00]),
            (ProfileId::Cat, 27, vec![0x03, 0xAA, 0xBB]),
            (ProfileId::Cat, 3, vec![0x81, 0x00]),
            (ProfileId::Cat, 27, vec![0x02, 0xCC]),
        ]
    );
    assert_eq!(
        sink_a.fields,
        vec![
            (1, 0, 8, vec![0xAA, 0xBB]),
            (2, 8, 8, vec![0xAA, 0xBB]),
            (3, 0, 24, vec![0x01, 0x02, 0x03]),
        ]
    );
}

#[test]
fn golden_decode_view_block_matches_expected_record_item_and_field_access() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let bytes = golden_block_mixed_records();

    let view = bound.decode_view_block(&bytes).unwrap();
    assert_eq!(view.block, &bytes[..25]);
    assert_eq!(view.record_count(), 2);
    assert_eq!(view.record_item_count(0), Some(4));
    assert_eq!(view.record_item_count(1), Some(2));
    assert_eq!(view.item_raw(0, 0), Some((1, &[0xAA, 0xBB][..])));
    assert_eq!(view.item_raw(0, 1), Some((2, &[0x01, 0x02, 0x03][..])));
    assert_eq!(view.item_raw(0, 2), Some((3, &[0x81, 0x00][..])));
    assert_eq!(view.item_raw(0, 3), Some((27, &[0x03, 0xAA, 0xBB][..])));
    assert_eq!(view.item_raw(1, 0), Some((3, &[0x81, 0x00][..])));
    assert_eq!(view.item_raw(1, 1), Some((27, &[0x02, 0xCC][..])));
    assert_eq!(view.item_raw_by_frn(1, ProfileId::Cat, 1), None);

    let field_1 = view.field_raw(0, 1).unwrap().expect("field 1 should exist");
    assert_eq!(field_1.bit_offset(), 0);
    assert_eq!(field_1.bit_len(), 8);
    assert_eq!(field_1.bytes(), &[0xAA, 0xBB]);

    let field_2 = view.field_raw(0, 2).unwrap().expect("field 2 should exist");
    assert_eq!(field_2.bit_offset(), 8);
    assert_eq!(field_2.bit_len(), 8);
    assert_eq!(field_2.bytes(), &[0xAA, 0xBB]);

    let field_3 = view.field_raw(0, 3).unwrap().expect("field 3 should exist");
    assert_eq!(field_3.bit_offset(), 0);
    assert_eq!(field_3.bit_len(), 24);
    assert_eq!(field_3.bytes(), &[0x01, 0x02, 0x03]);
    assert!(view.field_raw(1, 1).unwrap().is_none());
}

#[test]
fn malformed_decode_errors_include_context_for_fixed_and_variable_item_failures() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let fixed_err_events = bound
        .decode_events_in_block(&truncated_fixed_item_block(), &mut RecordingSink::default())
        .unwrap_err();
    let fixed_err_view = bound
        .decode_view_block(&truncated_fixed_item_block())
        .unwrap_err();
    assert_eq!(fixed_err_events.context, "truncated fixed-size item");
    assert_eq!(fixed_err_events.offset, 4);
    assert_eq!(fixed_err_events.category, 48);
    assert_eq!(fixed_err_events.frn, Some(2));
    assert_eq!(fixed_err_events.item, Some(1));
    assert_eq!(fixed_err_view, fixed_err_events);

    let variable_err_events = bound
        .decode_events_in_block(
            &truncated_variable_fx_block(),
            &mut RecordingSink::default(),
        )
        .unwrap_err();
    let variable_err_view = bound
        .decode_view_block(&truncated_variable_fx_block())
        .unwrap_err();
    assert_eq!(
        variable_err_events.context,
        "TAKE_FX_CHAIN exceeds payload bounds"
    );
    assert_eq!(variable_err_events.offset, 5);
    assert_eq!(variable_err_events.category, 48);
    assert_eq!(variable_err_events.frn, Some(3));
    assert_eq!(variable_err_events.item, Some(2));
    assert_eq!(variable_err_view, variable_err_events);
}

#[test]
fn malformed_decode_errors_include_context_for_fspec_overflow() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();

    let events_err = bound
        .decode_events_in_block(&fspec_overflow_block(), &mut RecordingSink::default())
        .unwrap_err();
    let view_err = bound
        .decode_view_block(&fspec_overflow_block())
        .unwrap_err();

    assert_eq!(
        events_err.context,
        "FSPEC exceeds generated max_fspec_bytes"
    );
    assert_eq!(events_err.offset, 7);
    assert_eq!(events_err.category, 48);
    assert_eq!(events_err.frn, None);
    assert_eq!(events_err.item, None);
    assert_eq!(view_err, events_err);
}

#[test]
fn malformed_decode_errors_include_context_for_selector_case_fspec_overflow() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat001_binding()).unwrap();
    let block = cat001_plot_case_fspec_overflow_block();

    let events_err = bound
        .decode_events_in_block(&block, &mut RecordingSink::default())
        .unwrap_err();
    let view_err = bound.decode_view_block(&block).unwrap_err();

    assert_eq!(
        events_err.context,
        "FSPEC exceeds resolved UAP case max_fspec_bytes"
    );
    assert_eq!(events_err.offset, 6);
    assert_eq!(events_err.category, 1);
    assert_eq!(events_err.frn, None);
    assert_eq!(events_err.item, None);
    assert_eq!(view_err, events_err);
}

#[test]
fn public_decode_paths_do_not_panic_on_malformed_inputs() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let malformed = vec![
        vec![48, 0],
        vec![47, 0, 3],
        truncated_fixed_item_block(),
        truncated_variable_fx_block(),
        fspec_overflow_block(),
    ];

    for bytes in malformed {
        let decode_events_in_block_result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut sink = RecordingSink::default();
                let _ = bound.decode_events_in_block(&bytes, &mut sink);
            }));
        assert!(decode_events_in_block_result.is_ok());

        let decode_view_block_result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = bound.decode_view_block(&bytes);
            }));
        assert!(decode_view_block_result.is_ok());
    }
}

#[test]
fn decode_view_block_field_raw_handles_invalid_item_index_without_panic() {
    let view = DecodedDataBlockView {
        binding: cat048_binding(),
        descriptor: descriptor_for_key(cat048_descriptor_key()),
        nested_descriptors: crate::decode::NestedDescriptorRefs::empty(),
        block: &[48, 0, 3],
        records: vec![RecordLayout {
            item_start: 0,
            item_len: 1,
        }],
        items: vec![ItemLayout {
            profile: ProfileId::Cat,
            frn: 1,
            item_idx: u16::MAX,
            offset: 3,
            len: 0,
        }],
    };

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| view.field_raw(0, 1)));
    assert!(result.is_ok());
    let err = result.unwrap().unwrap_err();
    assert_eq!(err.context, "item field-offset table out of bounds");
    assert_eq!(err.frn, Some(1));
    assert_eq!(err.item, Some(u16::MAX));
}

#[test]
fn emit_field_callbacks_handles_invalid_item_index_without_panic() {
    let mut sink = RecordingSink {
        want_fields: true,
        ..Default::default()
    };
    let invalid_item_idx = descriptor_for_key(cat048_descriptor_key())
        .item_field_offset
        .len();

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        emit_field_callbacks(
            &mut sink,
            descriptor_for_key(cat048_descriptor_key()),
            invalid_item_idx,
            1,
            &[0x00],
            48,
            0,
        )
    }));
    assert!(result.is_ok());
    let err = result.unwrap().unwrap_err();
    assert_eq!(err.context, "item field-offset table out of bounds");
    assert_eq!(err.frn, Some(1));
}

#[test]
fn bitslice_view_part1_offsets_follow_octet_bit_order() {
    let bytes = [0b1000_0001, 0b0100_0000];
    let view = BitSliceView::new(&bytes, 0, 10);
    assert_eq!(view.bit_offset(), 0);
    assert_eq!(view.bit_len(), 10);
    assert_eq!(part1_bit(view.bytes(), 0), 1);
    assert_eq!(part1_bit(view.bytes(), 7), 1);
    assert_eq!(part1_bit(view.bytes(), 8), 0);
    assert_eq!(part1_bit(view.bytes(), 9), 1);
}

#[test]
fn decoded_field_offsets_progress_in_part1_order() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime.decoder(cat048_binding()).unwrap();
    let mut sink = RecordingSink {
        want_fields: true,
        ..Default::default()
    };

    bound
        .decode_events_in_block(&fixed_block_one_record(), &mut sink)
        .expect("fixed block should decode");

    let first_field = &sink.fields[0];
    let second_field = &sink.fields[1];
    assert_eq!(first_field.1, 0);
    assert_eq!(second_field.1, 8);
    assert_eq!(part1_bit(&first_field.3, 7), 0);
    assert_eq!(part1_bit(&second_field.3, 8), 1);
}

#[test]
fn fspec_parser_errors_on_spare_undefined_frn() {
    let payload = [0x40];
    let mut row = [FspecDispatchRun::EMPTY; 256];
    row[usize::from(0x40_u8)] = FspecDispatchRun {
        len: 0,
        dispatch_idxs: [u16::MAX; 7],
        invalid: FspecDispatchInvalid::Spare,
        invalid_frn: 2,
    };
    let fspec_dispatch_lut = [row];
    let mut present_dispatch_idxs = [u16::MAX; MAX_PRESENT_FRNS];

    let err = parse_fspec_presence(
        &payload,
        0,
        &fspec_dispatch_lut,
        48,
        &mut present_dispatch_idxs,
    )
    .unwrap_err();

    assert_eq!(err.context, "FSPEC sets spare/undefined FRN");
    assert_eq!(err.frn, Some(2));
}

// --- OwnedRawRecordSlots MAX_SLOTS boundary tests ---

#[test]
#[should_panic(expected = "MAX_SLOTS")]
fn owned_slots_set_slot_rejects_idx_64() {
    let mut slots = OwnedRawRecordSlots::default();
    slots.set_slot(64, &[0x01]);
}

#[test]
#[should_panic(expected = "u16::MAX")]
fn owned_slots_set_slot_rejects_payload_over_u16_max() {
    let mut slots = OwnedRawRecordSlots::default();
    let raw = vec![0u8; usize::from(u16::MAX) + 1];
    slots.set_slot(1, &raw);
}

#[test]
#[should_panic(expected = "MAX_SLOTS")]
fn owned_slots_ensure_slot_rejects_idx_64() {
    let mut slots = OwnedRawRecordSlots::default();
    let _ = slots.ensure_slot(64, 1);
}

#[test]
#[should_panic(expected = "u16::MAX")]
fn owned_slots_ensure_slot_rejects_payload_over_u16_max() {
    let mut slots = OwnedRawRecordSlots::default();
    let _ = slots.ensure_slot(1, usize::from(u16::MAX) + 1);
}

#[test]
#[should_panic(expected = "MAX_SLOTS")]
fn owned_slots_clear_slot_rejects_idx_64() {
    let mut slots = OwnedRawRecordSlots::default();
    slots.clear_slot(64);
}

#[test]
#[should_panic(expected = "MAX_SLOTS")]
fn owned_slots_with_capacity_rejects_65() {
    let _ = OwnedRawRecordSlots::with_capacity(65, 0);
}

#[test]
#[should_panic(expected = "MAX_SLOTS")]
fn owned_slots_reset_for_reuse_rejects_65() {
    let mut slots = OwnedRawRecordSlots::default();
    slots.reset_for_reuse(65);
}

#[test]
#[should_panic(expected = "MAX_SLOTS")]
fn owned_slots_from_vec_rejects_65_elements() {
    let v: Vec<Option<Vec<u8>>> = vec![None; 65];
    let _slots: OwnedRawRecordSlots = v.into();
}

#[test]
#[should_panic(expected = "u16::MAX")]
fn owned_slots_from_vec_rejects_payload_over_u16_max() {
    let v = vec![None, Some(vec![0u8; usize::from(u16::MAX) + 1])];
    let _slots: OwnedRawRecordSlots = v.into();
}

#[test]
fn owned_slots_set_slot_accepts_idx_63() {
    let mut slots = OwnedRawRecordSlots::default();
    slots.set_slot(63, &[0xFF]);
    assert!(slots.is_present(63));
    assert_eq!(slots.get(63), Some([0xFF].as_slice()));
    assert_eq!(slots.highest_present_frn(), 63);
}

#[test]
fn owned_slots_with_capacity_accepts_64() {
    let slots = OwnedRawRecordSlots::with_capacity(64, 0);
    assert_eq!(slots.slot_count(), 64);
}

#[test]
fn owned_slots_equality_ignores_tombstoned_storage() {
    let mut reused = OwnedRawRecordSlots::default();
    reused.set_slot(1, &[0x01]);
    reused.clear_slot(1);
    reused.set_slot(1, &[0x02]);

    let mut fresh = OwnedRawRecordSlots::default();
    fresh.set_slot(1, &[0x02]);

    assert_eq!(reused, fresh);
}

/// Items whose FX group spans more than one octet must consume the whole group.
///
/// Reading only the first octet leaves the rest of the item in the block, and
/// because records repeat until the block length is consumed, those leftover
/// bytes get reinterpreted as further records. Each vector below therefore
/// checks two things at once: that the item is the size the standard gives it,
/// and that the block still holds exactly one record.
///
/// The extension sizes for I008/100, I009/080 and I032/050 are not derivable
/// from the spec files and come from `specs/decode_overrides.toml`.
#[test]
fn multi_octet_fx_groups_consume_their_whole_item() {
    /// label, binding, block, expected (frn, item length) pairs
    type FxCase = (
        &'static str,
        Binding,
        &'static [u8],
        &'static [(u16, usize)],
    );

    let cases: &[FxCase] = &[
        // Frame 21953 of a real capture: CAT008 SOP message. I008/100 is
        // f(5) R(3) Q(15) FX(1), so three octets, not one.
        (
            "CAT008 I100",
            Binding::new(8, Edition::new(1, 3)),
            &[
                0x08, 0x00, 0x0E, 0xC1, 0xC0, 0x30, 0x83, 0xFE, 0x62, 0x78, 0x94, 0x30, 0x00, 0x00,
            ],
            &[(1, 2), (2, 1), (8, 3), (9, 3)],
        ),
        // I009/080 carries the same f/R/Q first part as I008/100.
        (
            "CAT009 I080",
            Binding::new(9, Edition::new(2, 1)),
            &[0x09, 0x00, 0x09, 0x82, 0x30, 0x83, 0x30, 0x00, 0x00],
            &[(1, 2), (7, 3)],
        ),
        // I023/101 is the one item that describes its extension: a two-octet
        // primary part followed by one-octet extents. FX is set on octet 2 here,
        // so the item runs to three octets.
        (
            "CAT023 I101",
            Binding::new(23, Edition::new(1, 3)),
            &[0x17, 0x00, 0x09, 0x84, 0x30, 0x83, 0x10, 0x01, 0x00],
            &[(1, 2), (6, 3)],
        ),
        // I032/050 extends by three octets where I008/100 extends by one,
        // despite an identical shape in the spec files.
        (
            "CAT032 I050",
            Binding::new(32, Edition::new(1, 2)),
            &[0x20, 0x00, 0x09, 0x82, 0x30, 0x83, 0x00, 0x10, 0x00],
            &[(1, 2), (7, 3)],
        ),
        // The cases above all clear FX in the first part, so they only pin the
        // first group's width. These set it, which is what actually exercises
        // the extension size each override configures. Wireshark is no help
        // here: it reports "Extended end error" on all four, because its own
        // spec files stop at the first group too. The widths come from the
        // EUROCONTROL documents cited in `specs/decode_overrides.toml`.
        (
            "CAT008 I100, FX set: one-octet extension",
            Binding::new(8, Edition::new(1, 3)),
            &[
                0x08, 0x00, 0x0B, 0x81, 0x40, 0x30, 0x83, 0x30, 0x00, 0x01, 0x00,
            ],
            &[(1, 2), (9, 4)],
        ),
        (
            "CAT009 I080, FX set: one-octet extension",
            Binding::new(9, Edition::new(2, 1)),
            &[0x09, 0x00, 0x0A, 0x82, 0x30, 0x83, 0x30, 0x00, 0x01, 0x00],
            &[(1, 2), (7, 4)],
        ),
        // Two chained extensions, the only item whose spec describes its own
        // extension width.
        (
            "CAT023 I101, two one-octet extensions",
            Binding::new(23, Edition::new(1, 3)),
            &[0x17, 0x00, 0x0A, 0x84, 0x30, 0x83, 0x10, 0x01, 0x01, 0x00],
            &[(1, 2), (6, 4)],
        ),
        (
            "CAT032 I050, FX set: three-octet extension",
            Binding::new(32, Edition::new(1, 2)),
            &[
                0x20, 0x00, 0x0C, 0x82, 0x30, 0x83, 0x00, 0x10, 0x01, 0x00, 0x00, 0x00,
            ],
            &[(1, 2), (7, 6)],
        ),
        // One extension only proves the first hop. These chain several, so a
        // width applied to the first extension but not the rest would show up.
        (
            "CAT008 I100, three one-octet extensions",
            Binding::new(8, Edition::new(1, 3)),
            &[
                0x08, 0x00, 0x0D, 0x81, 0x40, 0x30, 0x83, 0x30, 0x00, 0x01, 0x01, 0x01, 0x00,
            ],
            &[(1, 2), (9, 6)],
        ),
        (
            "CAT009 I080, two one-octet extensions",
            Binding::new(9, Edition::new(2, 1)),
            &[
                0x09, 0x00, 0x0B, 0x82, 0x30, 0x83, 0x30, 0x00, 0x01, 0x01, 0x00,
            ],
            &[(1, 2), (7, 5)],
        ),
        // The only three-octet extent in the file, repeated: 3 + 3 + 3 octets.
        (
            "CAT032 I050, two three-octet extensions",
            Binding::new(32, Edition::new(1, 2)),
            &[
                0x20, 0x00, 0x0F, 0x82, 0x30, 0x83, 0x00, 0x10, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00,
                0x00,
            ],
            &[(1, 2), (7, 9)],
        ),
        (
            "CAT023 I101, three one-octet extensions",
            Binding::new(23, Edition::new(1, 3)),
            &[
                0x17, 0x00, 0x0B, 0x84, 0x30, 0x83, 0x10, 0x01, 0x01, 0x01, 0x00,
            ],
            &[(1, 2), (6, 5)],
        ),
    ];

    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };

    for (label, binding, block, expected) in cases {
        let bound = runtime
            .decoder(*binding)
            .unwrap_or_else(|err| panic!("{label}: binding should resolve: {err:?}"));
        let view = bound
            .decode_view_block(block)
            .unwrap_or_else(|err| panic!("{label}: block should decode: {err:?}"));

        assert_eq!(
            view.record_count(),
            1,
            "{label}: leftover bytes were decoded as extra records"
        );

        let actual: Vec<(u16, usize)> = cat_items_from_view_record(&view, 0)
            .into_iter()
            .map(|(frn, raw)| (frn, raw.len()))
            .collect();
        assert_eq!(actual, expected.to_vec(), "{label}: item sizes");
    }
}

/// CAT021 I271 ed. 2.1 ends in a group that carries no FX bit of its own, so
/// the low bit of `LW` must not be read as one. Reading it as FX made decoding
/// depend on the payload: an odd `LW` ran the cursor off the end of the block.
#[test]
fn fx_group_without_terminator_does_not_consume_data_bits_as_fx() {
    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };
    let bound = runtime
        .decoder(Binding::new(21, Edition::new(2, 1)))
        .expect("CAT021 v2.1 binding should resolve");

    // FRN 1 (I021/010) and FRN 37 (I021/271); I271 octet 1 sets FX, so the
    // spare(4)+LW(4) extension octet follows and ends the item.
    for lw in [0x02_u8, 0x03] {
        let block = [
            0x15, 0x00, 0x0D, 0x81, 0x01, 0x01, 0x01, 0x01, 0x40, 0x30, 0x83, 0x01, lw,
        ];
        let view = bound
            .decode_view_block(&block)
            .unwrap_or_else(|err| panic!("LW={lw:#04x}: block should decode: {err:?}"));
        assert_eq!(view.record_count(), 1, "LW={lw:#04x}: record count");

        let actual: Vec<(u16, usize)> = cat_items_from_view_record(&view, 0)
            .into_iter()
            .map(|(frn, raw)| (frn, raw.len()))
            .collect();
        assert_eq!(actual, vec![(1, 2), (37, 2)], "LW={lw:#04x}: item sizes");
    }
}

/// An FX chain that asks for an extension the block cannot supply must be a
/// decode error, not a truncated item or a read past the end.
///
/// The well-formed cases above never exercise `take_fx_chain`'s bounds check for
/// a multi-octet extent, which is the width most likely to overrun: CAT032
/// I050's extension is three octets, so a block one or two octets short is the
/// interesting case, not one octet short.
#[test]
fn an_fx_chain_asking_past_the_block_is_a_decode_error() {
    /// label, binding, block
    type TruncatedFxCase = (&'static str, Binding, &'static [u8]);

    let cases: &[TruncatedFxCase] = &[
        // I032/050: first part sets FX but no extension octet follows at all.
        (
            "CAT032 I050, extension entirely absent",
            Binding::new(32, Edition::new(1, 2)),
            &[0x20, 0x00, 0x09, 0x82, 0x30, 0x83, 0x00, 0x10, 0x01],
        ),
        // Two of the three extension octets present: the boundary check has to
        // reject a partial extent rather than accept a short one.
        (
            "CAT032 I050, extension two octets short",
            Binding::new(32, Edition::new(1, 2)),
            &[0x20, 0x00, 0x0A, 0x82, 0x30, 0x83, 0x00, 0x10, 0x01, 0x00],
        ),
        (
            "CAT032 I050, extension one octet short",
            Binding::new(32, Edition::new(1, 2)),
            &[
                0x20, 0x00, 0x0B, 0x82, 0x30, 0x83, 0x00, 0x10, 0x01, 0x00, 0x00,
            ],
        ),
        // The second extension is the one that runs off the end here, so the
        // check has to hold on later hops too, not just the first.
        (
            "CAT032 I050, second extension truncated",
            Binding::new(32, Edition::new(1, 2)),
            &[
                0x20, 0x00, 0x0E, 0x82, 0x30, 0x83, 0x00, 0x10, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00,
            ],
        ),
        (
            "CAT008 I100, one-octet extension absent",
            Binding::new(8, Edition::new(1, 3)),
            &[0x08, 0x00, 0x0A, 0x81, 0x40, 0x30, 0x83, 0x30, 0x00, 0x01],
        ),
    ];

    let runtime = RuntimeRegistry {
        generated: &REGISTRY,
    };

    for (label, binding, block) in cases {
        let bound = runtime
            .decoder(*binding)
            .unwrap_or_else(|err| panic!("{label}: binding should resolve: {err:?}"));
        let result = bound.decode_view_block(block);
        assert!(
            result.is_err(),
            "{label}: a chain reaching past the block should not decode, got {result:?}"
        );
    }
}
