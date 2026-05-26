mod support;

use std::convert::Infallible;

use rusterix::decode::RecordRef;
use rusterix::error::RawRecordBuildError;
use rusterix::options::{CodecOptions, InvalidFspecPolicy, NestedTypedPolicy};
use rusterix::raw::RecordBuilder;

use support::{CountingSink, cat048_binding, fixed_block_one_record, latest, with_alloc_probe};

fn encode_single_record_payload_from_slots(slots: &[Option<Vec<u8>>]) -> Vec<u8> {
    let mut highest_frn = 0usize;
    for (frn_idx, raw) in slots.iter().enumerate().skip(1) {
        if raw.is_some() {
            highest_frn = frn_idx;
        }
    }

    let fspec_len = if highest_frn == 0 {
        1usize
    } else {
        ((highest_frn - 1) / 7) + 1
    };

    let mut payload = vec![0u8; fspec_len];
    for (frn_idx, raw) in slots.iter().enumerate().skip(1) {
        if raw.is_none() {
            continue;
        }
        let bit_idx = frn_idx - 1;
        payload[bit_idx / 7] |= 0x80_u8 >> (bit_idx % 7);
    }

    for octet in payload.iter_mut().take(fspec_len.saturating_sub(1)) {
        *octet |= 0x01;
    }

    for raw in slots.iter().skip(1).flatten() {
        payload.extend_from_slice(raw);
    }

    payload
}

fn frame_len8_payload(payload: &[u8]) -> Vec<u8> {
    let total_len = payload.len() + 1;
    let len = u8::try_from(total_len).expect("nested payload should fit into len8 framing");
    let mut framed = Vec::with_capacity(total_len);
    framed.push(len);
    framed.extend_from_slice(payload);
    framed
}

#[test]
fn typed_projection_cat048_path_compiles() {
    let slots: [Option<&[u8]>; 2] = [None, None];
    let record = latest::RecordRef::new(&slots);
    assert!(record.raw_item(latest::spec::FRN_I010).is_none());
}

#[test]
fn typed_projection_reads_generated_fields_without_new_call() {
    let codec = latest::codec();

    let decoded = codec
        .untyped()
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    let record = decoded.records().first().expect("record should exist");
    let (sac, sic) = codec
        .project_raw(record)
        .map(|typed| {
            (
                typed.data_source_identifier().and_then(|item| item.sac()),
                typed.data_source_identifier().and_then(|item| item.sic()),
            )
        })
        .expect("typed codec projection should match bound category");

    assert_eq!(sac, Some(0xAA));
    assert_eq!(sic, Some(0xBB));
}

#[test]
fn typed_codec_project_reads_generated_fields() {
    let typed_codec = latest::codec();
    let decoded = typed_codec
        .untyped()
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    let record = decoded.records().first().expect("record should exist");

    let (sac, sic) = typed_codec
        .project_raw(record)
        .map(|typed| {
            (
                typed.data_source_identifier().and_then(|item| item.sac()),
                typed.data_source_identifier().and_then(|item| item.sic()),
            )
        })
        .expect("typed codec projection should match bound category");

    assert_eq!(sac, Some(0xAA));
    assert_eq!(sic, Some(0xBB));
}

#[test]
fn typed_projection_record_ref_path_is_allocation_free() {
    let codec = latest::codec();
    let block = fixed_block_one_record();
    let mut measured_alloc_calls = None;

    codec
        .untyped()
        .for_each_record_in_block(&block, |record: RecordRef<'_, '_>| {
            assert_eq!(record.binding(), cat048_binding());
            let warmup = codec
                .project_ref(&record)
                .map(|typed| {
                    (
                        typed.data_source_identifier().and_then(|item| item.sac()),
                        typed.data_source_identifier().and_then(|item| item.sic()),
                    )
                })
                .expect("typed codec projection should match bound category");
            assert_eq!(warmup, (Some(0xAA), Some(0xBB)));

            let (_, alloc_calls) = with_alloc_probe(|| {
                for _ in 0..1024 {
                    let projected = codec
                        .project_ref(&record)
                        .map(|typed| {
                            (
                                typed.data_source_identifier().and_then(|item| item.sac()),
                                typed.data_source_identifier().and_then(|item| item.sic()),
                            )
                        })
                        .expect("typed codec projection should match bound category");
                    assert_eq!(projected, (Some(0xAA), Some(0xBB)));
                }
            });
            measured_alloc_calls = Some(alloc_calls);
            Ok::<(), Infallible>(())
        })
        .expect("record decode should succeed");

    assert_eq!(
        measured_alloc_calls,
        Some(0),
        "TypedCodec::project_ref allocated on RecordRef path"
    );
}

#[test]
fn typed_projection_decoded_owned_record_path_is_allocation_free() {
    let codec = latest::codec();
    let decoded = codec
        .untyped()
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    let record = decoded.records().first().expect("record should exist");

    let warmup = codec
        .project_raw(record)
        .map(|typed| {
            (
                typed.data_source_identifier().and_then(|item| item.sac()),
                typed.data_source_identifier().and_then(|item| item.sic()),
            )
        })
        .expect("typed codec projection should match bound category");
    assert_eq!(warmup, (Some(0xAA), Some(0xBB)));

    let (_, alloc_calls) = with_alloc_probe(|| {
        for _ in 0..1024 {
            let projected = codec
                .project_raw(record)
                .map(|typed| {
                    (
                        typed.data_source_identifier().and_then(|item| item.sac()),
                        typed.data_source_identifier().and_then(|item| item.sic()),
                    )
                })
                .expect("typed codec projection should match bound category");
            assert_eq!(projected, (Some(0xAA), Some(0xBB)));
        }
    });

    assert_eq!(
        alloc_calls, 0,
        "TypedCodec::project_raw allocated on raw::Record path"
    );
}

#[test]
fn decoded_owned_record_owned_raw_access_is_allocation_free() {
    let codec = rusterix::untyped::bind(cat048_binding()).expect("codec binding should succeed");
    let decoded = codec
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    let record = decoded
        .into_iter()
        .next()
        .expect("consuming iterator should yield one record");

    assert_eq!(
        record.raw_item(latest::spec::FRN_I010),
        Some(&[0xAA, 0xBB][..])
    );
    assert_eq!(
        record.raw_item(latest::spec::FRN_I140),
        Some(&[0x01, 0x02, 0x03][..])
    );

    let (_, alloc_calls) = with_alloc_probe(|| {
        for _ in 0..1024 {
            assert_eq!(
                record.raw_item(latest::spec::FRN_I010),
                Some(&[0xAA, 0xBB][..])
            );
            assert_eq!(
                record.raw_item(latest::spec::FRN_I140),
                Some(&[0x01, 0x02, 0x03][..])
            );
        }
    });

    assert_eq!(alloc_calls, 0, "raw::Record raw access allocated");
}

#[test]
fn codec_with_options_forwards_options() {
    let options = CodecOptions::new()
        .with_nested_policy(NestedTypedPolicy::RequireTyped)
        .with_invalid_fspec_policy(InvalidFspecPolicy::IgnoreInvalidInNested);
    let codec = latest::codec_with_options(options);

    assert_eq!(codec.options(), options);
    assert_eq!(codec.options().nested_policy(), options.nested_policy());
    assert_eq!(
        codec.options().invalid_fspec_policy(),
        options.invalid_fspec_policy()
    );
    assert_eq!(
        codec.untyped().record_decoder().options().nested_policy(),
        options.nested_policy()
    );
    assert_eq!(
        codec.untyped().decoder().options().invalid_fspec_policy(),
        options.invalid_fspec_policy()
    );
    assert_eq!(
        codec.untyped().encoder().options().invalid_fspec_policy(),
        options.invalid_fspec_policy()
    );
}

#[test]
fn codec_exposes_event_and_view_paths() {
    let block = fixed_block_one_record();

    let codec = rusterix::untyped::bind(cat048_binding()).expect("codec binding should succeed");
    let mut sink = CountingSink::default();
    let stats = codec
        .decode_events_in_block(&block, &mut sink)
        .expect("event decode should succeed");
    assert_eq!(stats.consumed(), block.len());
    assert_eq!(sink.records, 1);

    let decoded = codec
        .decode_view_block(&block)
        .expect("view decode should succeed");
    assert_eq!(decoded.binding(), cat048_binding());
    assert_eq!(decoded.record_count(), 1);
}

#[test]
fn typed_decode_error_infallible_into_decode_error() {
    let codec = rusterix::untyped::bind(cat048_binding()).expect("codec binding should succeed");
    let mut malformed = fixed_block_one_record();
    malformed.pop();

    let err = codec
        .for_each_record_in_block(&malformed, |_| Ok::<(), Infallible>(()))
        .expect_err("typed decode should fail for malformed block");

    let decode_err = err.into_decode_error();
    assert_eq!(decode_err.category(), 48);
}

#[test]
fn raw_record_builder_enforces_invariants() {
    let mut builder = RecordBuilder::new(cat048_binding());
    assert!(builder.set_item_raw(0, [0x01]).is_err());
    assert!(builder.set_item_raw(latest::spec::FRN_I010, []).is_err());
    assert!(matches!(
        builder.set_item_raw(64, [0x01]),
        Err(RawRecordBuildError::FrnOutOfRange { frn: 64 })
    ));
    builder
        .set_item_raw(latest::spec::FRN_I010, [0xAA, 0xBB])
        .expect("setting valid raw item should succeed");
    let mut record = builder.build();
    assert_eq!(record.binding(), cat048_binding());
    assert_eq!(record.raw_item(0), None);
    assert_eq!(
        record.raw_item(latest::spec::FRN_I010),
        Some(&[0xAA, 0xBB][..])
    );
    assert!(matches!(
        record.set_item_raw(64, [0x01]),
        Err(RawRecordBuildError::FrnOutOfRange { frn: 64 })
    ));
    record.clear_item(64);
}

#[test]
fn typed_codec_project_returns_error_for_category_mismatch() {
    let typed_codec = latest::codec();
    let other_codec = rusterix::typed::cat062::codec();
    let decoded = typed_codec
        .untyped()
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    let record = decoded.records().first().expect("record should exist");

    assert!(other_codec.project_raw(record).is_err());
}

#[test]
fn typed_projection_rejects_raw_record_with_ref_override_on_cat_only_codec() {
    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(1, 13));
    let raw_codec = rusterix::untyped::bind(binding).expect("codec binding should succeed");
    let typed_codec = latest::codec();
    let decoded = raw_codec
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    let record = decoded.records().first().expect("record should exist");

    assert_eq!(record.binding(), binding);
    let err = match typed_codec.project_raw(record) {
        Ok(_) => panic!("typed projection should reject REF override on CAT-only codec"),
        Err(err) => err,
    };
    assert_eq!(err.expected, cat048_binding());
    assert_eq!(err.actual, binding);
}

#[test]
fn typed_bind_accepts_matching_ref_override() {
    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(1, 13));
    let raw_codec = rusterix::untyped::bind(binding).expect("codec binding should succeed");
    let typed_codec =
        latest::bind(binding).expect("typed bind should accept matching REF override");
    let decoded = raw_codec
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");
    let record = decoded.records().first().expect("record should exist");

    assert_eq!(typed_codec.binding(), binding);
    assert_eq!(
        typed_codec
            .project_raw(record)
            .map(|typed| typed.data_source_identifier().and_then(|item| item.sac()))
            .expect("typed projection should accept exact matching REF binding"),
        Some(0xAA)
    );
}

#[test]
fn typed_codec_record_builder_supports_matching_ref_binding() {
    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(1, 12));
    let codec = latest::bind(binding).expect("typed bind should accept matching REF override");
    let mut builder = codec.record_builder();
    let mut nested = rusterix::typed::references::cat048::v1_12::RecordBuilder::new();

    assert_eq!(builder.binding(), binding);
    assert_eq!(
        nested.binding(),
        rusterix::typed::RefBinding::cat(48, 1, 12)
    );

    nested
        .extended_range_report()
        .set_nautical_miles(256.0)
        .expect("nested semantic setter should succeed");
    builder
        .re()
        .set_nested(nested)
        .expect("matching REF edition should be accepted");

    let record = builder.build();
    assert_eq!(record.binding(), binding);
    assert!(
        !codec
            .encode_block(&[record])
            .expect("codec should encode matching nested REF")
            .is_empty()
    );
}

#[test]
fn typed_codec_record_builder_rejects_ref_on_cat_only_binding() {
    let codec = latest::codec();
    let mut builder = codec.record_builder();
    let mut nested = rusterix::typed::references::cat048::v1_12::RecordBuilder::new();

    nested
        .extended_range_report()
        .set_nautical_miles(256.0)
        .expect("nested semantic setter should succeed");

    let err = builder
        .re()
        .set_nested(nested)
        .expect_err("CAT-only builder should reject nested REF");
    assert!(matches!(
        err,
        rusterix::typed::TypedEncodeError::NestedBindingMismatch
    ));
}

#[test]
fn typed_codec_record_builder_rejects_mismatched_ref_edition() {
    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(1, 12));
    let codec = latest::bind(binding).expect("typed bind should accept matching REF override");
    let mut builder = codec.record_builder();
    let mut nested = rusterix::typed::references::cat048::v1_13::RecordBuilder::new();

    nested
        .extended_range_report()
        .set_nautical_miles(256.0)
        .expect("nested semantic setter should succeed");

    let err = builder
        .re()
        .set_nested(nested)
        .expect_err("mismatched REF edition should be rejected");
    assert!(matches!(
        err,
        rusterix::typed::TypedEncodeError::NestedBindingMismatch
    ));
}

#[test]
fn typed_ref_bound_decode_and_projection_preserve_exact_binding() {
    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(1, 12));
    let raw_codec = rusterix::untyped::bind(binding).expect("codec binding should succeed");
    let typed_codec = latest::bind(binding).expect("typed bind should accept REF override");

    let decoded = typed_codec
        .decode_block(&fixed_block_one_record())
        .expect("typed decode should succeed");
    let record = decoded
        .records()
        .first()
        .expect("typed record should exist");
    assert_eq!(record.binding(), binding);
    assert_eq!(record.as_ref().binding(), binding);

    let raw_decoded = raw_codec
        .decode_block(&fixed_block_one_record())
        .expect("raw decode should succeed");
    let raw_record = raw_decoded
        .records()
        .first()
        .expect("raw record should exist");
    let projected_owned = typed_codec
        .project_raw(raw_record)
        .expect("typed projection should preserve REF override");
    assert_eq!(projected_owned.binding(), binding);

    let mut projected_ref_binding = None;
    raw_codec
        .for_each_record_in_block(&fixed_block_one_record(), |raw_record| {
            let projected = typed_codec
                .project_ref(&raw_record)
                .expect("borrowed typed projection should preserve REF override");
            projected_ref_binding = Some(projected.binding());
            assert_eq!(projected.binding(), binding);
            Ok::<(), Infallible>(())
        })
        .expect("record iteration should succeed");
    assert_eq!(projected_ref_binding, Some(binding));
}

#[test]
fn typed_spec_escape_hatch_still_allows_explicit_nested_raw() {
    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(1, 12));
    let codec = latest::bind(binding).expect("typed bind should accept matching REF override");
    let mut safe_builder = codec.record_builder();
    let mut nested = rusterix::typed::references::cat048::v1_13::RecordBuilder::new();

    nested
        .extended_range_report()
        .set_nautical_miles(256.0)
        .expect("nested semantic setter should succeed");

    let err = safe_builder
        .re()
        .set_nested(nested)
        .expect_err("safe nested setter should reject mismatched REF edition");
    assert!(matches!(
        err,
        rusterix::typed::TypedEncodeError::NestedBindingMismatch
    ));

    let mut raw_nested =
        rusterix::typed::references::cat048::v1_13::spec::TypedRecordBuilder::new();
    raw_nested
        .extended_range_report()
        .set_nautical_miles(256.0)
        .expect("spec nested setter should succeed");
    let nested_payload =
        encode_single_record_payload_from_slots(&raw_nested.build().into_raw().into_vec());
    let framed = frame_len8_payload(&nested_payload);

    let mut explicit_builder = codec.record_builder();
    explicit_builder
        .re()
        .set_raw(&framed)
        .expect("explicit raw escape hatch should accept nested bytes");
    assert!(
        !codec
            .encode_block(&[explicit_builder.build()])
            .expect("explicit raw nested payload should encode")
            .is_empty()
    );
}

#[test]
fn typed_re_raw_escape_hatch_rejects_empty_payloads() {
    let codec = latest::codec();
    let mut builder = codec.record_builder();

    let err = builder
        .re()
        .set_raw([])
        .expect_err("empty RE builder payload should be rejected immediately");
    assert_eq!(err, rusterix::typed::TypedEncodeError::EmptyRawItem);
    assert_eq!(builder.build().raw_item(latest::spec::FRN_RE), None);

    let mut record = codec.record_builder().build();
    record
        .re_mut()
        .set_raw([0x01])
        .expect("non-empty RE editor payload should succeed");

    let err = record
        .re_mut()
        .set_raw([])
        .expect_err("empty RE editor payload should be rejected immediately");
    assert_eq!(err, rusterix::typed::TypedEncodeError::EmptyRawItem);
    assert_eq!(record.raw_item(latest::spec::FRN_RE), Some(&[0x01][..]));
}

#[test]
fn typed_item_raw_setters_reject_empty_payloads_immediately() {
    use rusterix::typed::editions::cat062::v1_20 as cat062_v1_20;

    let mut builder = cat062_v1_20::RecordBuilder::new();

    let err = builder
        .i110()
        .set_raw([])
        .expect_err("empty item builder payload should be rejected immediately");
    assert_eq!(err, rusterix::typed::TypedEncodeError::EmptyRawItem);
    assert_eq!(builder.build().raw_item(cat062_v1_20::spec::FRN_I110), None);

    let mut record = cat062_v1_20::RecordBuilder::new().build();
    record
        .i110_mut()
        .set_raw([0x01])
        .expect("non-empty item editor payload should succeed");

    let err = record
        .i110_mut()
        .set_raw([])
        .expect_err("empty item editor payload should be rejected immediately");
    assert_eq!(err, rusterix::typed::TypedEncodeError::EmptyRawItem);
    assert_eq!(
        record.raw_item(cat062_v1_20::spec::FRN_I110),
        Some(&[0x01][..])
    );
}

#[test]
fn typed_nested_ref_builders_reject_empty_nested_raw_payloads_immediately() {
    use rusterix::typed::editions::cat062::v1_20 as cat062_v1_20;
    use rusterix::typed::references::cat062::v1_3 as cat062_ref_v1_3;

    let binding = cat062_v1_20::binding().with_ref_edition(rusterix::binding::Edition::new(1, 3));
    let parent = cat062_v1_20::RecordBuilder::with_binding(binding)
        .expect("CAT062 v1.20 builder should accept REF v1.3 binding");
    assert_eq!(parent.binding(), binding);

    let mut nested = cat062_ref_v1_3::RecordBuilder::new();
    let err = nested
        .cst()
        .set_raw([])
        .expect_err("empty nested raw item should be rejected before RE framing");

    assert_eq!(err, rusterix::typed::TypedEncodeError::EmptyRawItem);
    assert_eq!(
        nested.build().raw_item(cat062_ref_v1_3::spec::FRN_CST),
        None
    );
}

#[test]
fn untyped_bind_accepts_unavailable_ref_override_in_raw_fallback_mode() {
    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(9, 9));
    let options = CodecOptions::default().with_nested_policy(NestedTypedPolicy::RawFallback);
    let codec = rusterix::untyped::bind_with_options(binding, options)
        .expect("raw fallback untyped bind should accept unresolved REF override");
    assert_eq!(codec.binding(), binding);
}

#[test]
fn typed_bind_raw_fallback_accepts_unavailable_ref_override() {
    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(9, 9));
    let slots: [Option<&[u8]>; 2] = [None, None];
    let options = CodecOptions::default().with_nested_policy(NestedTypedPolicy::RawFallback);
    let codec = latest::bind_with_options(binding, options)
        .expect("raw fallback typed bind should accept unresolved REF override");

    assert_eq!(codec.binding(), binding);
    assert_eq!(codec.record_builder().binding(), binding);
    assert_eq!(
        latest::RecordBuilder::with_binding(binding)
            .expect("typed builder should honor raw fallback binding")
            .binding(),
        binding
    );
    assert_eq!(
        latest::RecordRef::with_binding(binding, &slots)
            .expect("typed record ref should honor raw fallback binding")
            .binding(),
        binding
    );
}

#[test]
fn typed_bind_require_typed_rejects_unavailable_ref_override() {
    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(9, 9));
    let options = CodecOptions::default().with_nested_policy(NestedTypedPolicy::RequireTyped);

    assert_eq!(
        latest::bind_with_options(binding, options)
            .expect_err("RequireTyped typed bind should reject unresolved REF override"),
        rusterix::error::BindError::UnknownBinding(binding)
    );
}

#[test]
fn typed_owned_record_reads_generated_fields() {
    let codec = latest::codec();
    let decoded = codec
        .decode_block(&fixed_block_one_record())
        .expect("typed block decode should succeed");
    let record = decoded
        .records()
        .first()
        .expect("typed record should exist");

    assert_eq!(
        record.data_source_identifier().and_then(|item| item.sac()),
        Some(0xAA)
    );
    assert_eq!(
        record.time_of_day().and_then(|item| item.seconds()),
        Some(516.0234375)
    );
}

#[test]
fn decoded_stream_consuming_iterator_exposes_record_helpers() {
    let codec = rusterix::untyped::bind(cat048_binding()).expect("codec binding should succeed");
    let decoded = codec
        .decode_stream(&fixed_block_one_record())
        .expect("codec decode should succeed");

    let mut iter = decoded.into_iter();
    let record = iter.next().expect("record should exist");
    assert_eq!(record.category(), 48);
    assert_eq!(
        record.raw_item(latest::spec::FRN_I010),
        Some(&[0xAA, 0xBB][..])
    );
    let typed_codec = latest::codec();
    let sac = typed_codec
        .project_raw(&record)
        .map(|typed| typed.data_source_identifier().and_then(|item| item.sac()))
        .expect("typed codec projection should match bound category");
    assert_eq!(sac, Some(0xAA));
    assert!(iter.next().is_none());
}

#[test]
fn alloc_probe_nested_scope_keeps_outer_probe_active() {
    let (inner_calls, outer_calls) = {
        let (inner_calls, outer_calls) = with_alloc_probe(|| {
            std::hint::black_box(Box::new(1u8));
            let (_, inner_calls) = with_alloc_probe(|| {
                std::hint::black_box(Box::new(2u8));
            });
            std::hint::black_box(Box::new(3u8));
            inner_calls
        });
        (inner_calls, outer_calls)
    };

    assert!(inner_calls > 0, "inner probe should observe allocation");
    assert!(
        outer_calls > inner_calls,
        "outer probe should stay active after the nested probe returns"
    );
}
