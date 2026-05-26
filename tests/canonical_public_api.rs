mod support;

use std::any::TypeId;
use std::convert::Infallible;

use rusterix::binding::BindingParseError;
use rusterix::error::BindError;
use rusterix::options::{CodecOptions, InvalidFspecPolicy};

use support::{
    cat048_binding, cat048_block_with_invalid_nested_fspec, fixed_block_one_record, latest,
};

#[test]
fn codec_target_helpers_bind_codec() {
    let codec = rusterix::untyped::latest(48).expect("CAT048 latest codec should exist");
    assert_eq!(codec.binding(), cat048_binding());

    let codec =
        rusterix::untyped::bind(cat048_binding()).expect("explicit CAT048 binding should succeed");
    assert_eq!(codec.binding(), cat048_binding());

    let codec = rusterix::untyped::bind(
        "CAT048 v1.32"
            .parse()
            .expect("text CAT048 binding should parse"),
    )
    .expect("text CAT048 binding should succeed");
    assert_eq!(codec.binding(), cat048_binding());

    assert_eq!(
        rusterix::untyped::latest(255).expect_err("unknown category should return bind error"),
        BindError::UnknownCategory(255)
    );

    assert_eq!(
        "".parse::<rusterix::binding::Binding>()
            .expect_err("empty text binding should return parse error"),
        BindingParseError::InvalidFormat
    );
    assert_eq!(
        rusterix::untyped::bind(
            "CAT048 v9.9"
                .parse()
                .expect("unknown text binding should still parse"),
        )
        .expect_err("unknown text binding should return bind error"),
        BindError::UnknownBinding(rusterix::binding::Binding::cat(48, 9, 9))
    );
}

#[test]
fn typed_root_reexports_latest_modules_and_frn_namespace() {
    assert_eq!(rusterix::typed::cat048::binding(), cat048_binding());
    assert_eq!(rusterix::typed::cat048::BINDING, cat048_binding());
    assert_eq!(
        rusterix::typed::editions::cat048::v1_32::binding(),
        cat048_binding()
    );
    assert_eq!(
        rusterix::typed::editions::cat048::v1_32::BINDING,
        cat048_binding()
    );
    assert_eq!(
        rusterix::typed::cat048::frn::FRN_DATA_SOURCE_IDENTIFIER,
        rusterix::typed::cat048::spec::FRN_I010
    );
    assert_eq!(
        rusterix::typed::cat048::frn::FRN_MEASURED_POSITION,
        rusterix::typed::cat048::spec::FRN_I040
    );
    assert_eq!(
        rusterix::typed::cat048::frn::FRN_FLIGHT_LEVEL,
        rusterix::typed::cat048::spec::FRN_I090
    );
}

#[test]
fn typed_root_codec_constructor_binds_latest_module() {
    let codec = rusterix::typed::cat048::codec();
    assert_eq!(codec.binding(), cat048_binding());
}

#[test]
fn ref_binding_display_is_concise() {
    assert_eq!(
        rusterix::typed::RefBinding::cat(48, 1, 12).to_string(),
        "CAT048 REF v1.12"
    );
}

#[test]
fn typed_owned_records_are_distinct_per_binding() {
    assert_ne!(
        TypeId::of::<rusterix::typed::cat048::Record>(),
        TypeId::of::<rusterix::typed::cat062::Record>()
    );
    assert_ne!(
        TypeId::of::<rusterix::typed::editions::cat001::v1_2::Record>(),
        TypeId::of::<rusterix::typed::editions::cat001::v1_3::Record>()
    );
}

#[test]
fn deduped_edition_builder_builds_local_record_type() {
    let record: rusterix::typed::editions::cat001::v1_3::Record =
        rusterix::typed::editions::cat001::v1_3::RecordBuilder::new().build();

    assert!(
        record
            .raw_item(rusterix::typed::editions::cat001::v1_3::spec::FRN_I010)
            .is_none()
    );
}

#[test]
fn deduped_edition_owned_record_exposes_direct_getters() {
    let record: rusterix::typed::editions::cat001::v1_3::Record =
        rusterix::typed::editions::cat001::v1_3::RecordBuilder::new().build();

    assert!(record.data_source_identifier().is_none());
}

#[test]
fn deduped_edition_builder_exposes_direct_item_builders() {
    let mut builder = rusterix::typed::editions::cat001::v1_3::RecordBuilder::new();
    builder
        .data_source_identifier()
        .set_sac(0xAA)
        .expect("semantic setter should succeed")
        .set_sic(0xBB)
        .expect("semantic setter should succeed");

    let record: rusterix::typed::editions::cat001::v1_3::Record = builder.build();
    let item = record
        .data_source_identifier()
        .expect("data source identifier should be present");
    assert_eq!(item.sac(), Some(0xAA));
    assert_eq!(item.sic(), Some(0xBB));
}

#[test]
fn codec_and_decode_stream() {
    let codec = rusterix::untyped::bind(cat048_binding()).expect("codec binding should succeed");
    let block = fixed_block_one_record();

    let decoded = codec
        .decode_stream(&block)
        .expect("codec decode should succeed");

    assert_eq!(decoded.binding(), cat048_binding());
    assert_eq!(decoded.consumed(), block.len());
    assert_eq!(decoded.block_count(), 1);
    assert_eq!(decoded.record_count(), 1);

    let first = decoded.records().first().expect("record should exist");
    assert_eq!(first.binding(), cat048_binding());
    assert_eq!(
        first.raw_item(latest::spec::FRN_I010),
        Some(&[0xAA, 0xBB][..])
    );
    assert_eq!(
        first.raw_item(latest::spec::FRN_I140),
        Some(&[0x01, 0x02, 0x03][..])
    );
}

#[test]
fn codec_decode_block_returns_single_block_owned_batch() {
    let codec = rusterix::untyped::bind(cat048_binding()).expect("codec binding should succeed");
    let block = fixed_block_one_record();

    let decoded = codec
        .decode_block(&block)
        .expect("single-block decode should succeed");

    assert_eq!(decoded.binding(), cat048_binding());
    assert_eq!(decoded.consumed(), block.len());
    assert_eq!(decoded.record_count(), 1);
    let first = decoded.records().first().expect("record should exist");
    assert_eq!(first.binding(), cat048_binding());
    assert_eq!(
        first.raw_item(latest::spec::FRN_I010),
        Some(&[0xAA, 0xBB][..])
    );
}

#[test]
fn decoded_batch_exposes_block_framing() {
    let codec = rusterix::untyped::bind(cat048_binding()).expect("codec binding should succeed");
    let block = fixed_block_one_record();
    let mut stream = block.clone();
    stream.extend_from_slice(&block);

    let decoded = codec
        .decode_stream(&stream)
        .expect("stream decode should succeed");

    assert_eq!(decoded.block_count(), 2);
    assert_eq!(decoded.block_record_counts(), &[1, 1]);
    let counts: Vec<_> = decoded
        .blocks()
        .map(|block| {
            assert_eq!(block.binding(), cat048_binding());
            block.record_count()
        })
        .collect();
    assert_eq!(counts, vec![1, 1]);
    assert_eq!((&decoded).into_iter().count(), 2);
}

#[test]
fn reencode_stream_rejects_binding_mismatch() {
    let cat048 = rusterix::untyped::latest(48).expect("CAT048 codec should bind");
    let cat001 = rusterix::untyped::latest(1).expect("CAT001 codec should bind");
    let decoded = cat048
        .decode_stream(&fixed_block_one_record())
        .expect("CAT048 decode should succeed");

    let err = cat001
        .encode_stream(&decoded)
        .expect_err("binding mismatch should fail before encode");
    assert_eq!(err.context(), "decoded stream binding mismatch");
    assert_eq!(err.category(), 1);
}

#[test]
fn reencode_stream_rejects_record_binding_mismatch() {
    let codec = rusterix::untyped::latest(48).expect("CAT048 codec should bind");
    let older_codec = rusterix::untyped::bind(rusterix::binding::Binding::cat(48, 1, 31))
        .expect("older CAT048 codec should bind");
    let mut decoded = codec
        .decode_stream(&fixed_block_one_record())
        .expect("CAT048 decode should succeed");
    let older_record = older_codec
        .decode_stream(&fixed_block_one_record())
        .expect("older CAT048 decode should succeed")
        .into_records()
        .into_iter()
        .next()
        .expect("older record should exist");

    decoded.records_mut()[0] = older_record;

    let err = codec
        .encode_stream(&decoded)
        .expect_err("record binding mismatch should fail before encode");
    assert_eq!(err.context(), "decoded stream record binding mismatch");
    assert_eq!(err.category(), 48);
    assert_eq!(err.record_idx(), Some(0));
}

#[test]
fn typed_codec_uses_untyped_bridge_for_view_decode_and_stream_reencode() {
    let codec = latest::codec();
    let block = fixed_block_one_record();

    let view = codec
        .untyped()
        .decode_view_block(&block)
        .expect("typed codec should expose view decode");
    assert_eq!(view.binding(), cat048_binding());
    assert_eq!(view.record_count(), 1);

    let decoded = codec
        .decode_stream(&block)
        .expect("typed stream decode should succeed");
    let reencoded = codec
        .encode_stream(&decoded)
        .expect("typed stream reencode should succeed");
    assert_eq!(reencoded, block);
}

#[test]
fn codec_encoder_encodes_typed_builder_slots() {
    let codec = latest::codec();

    let mut builder = latest::RecordBuilder::new();
    builder
        .data_source_identifier()
        .set_sac(0xAA)
        .expect("semantic setter should succeed");
    builder
        .data_source_identifier()
        .set_sic(0xBB)
        .expect("semantic setter should succeed");
    builder
        .time_of_day()
        .set_seconds(516.0234375)
        .expect("semantic setter should succeed");

    let encoded = codec
        .encode_block(&[builder.build()])
        .expect("codec encoder should encode");
    assert_eq!(encoded, fixed_block_one_record());
}

#[test]
fn codec_encode_blocks_preserves_block_boundaries() {
    let codec = latest::codec();

    let mut first = latest::RecordBuilder::new();
    first
        .data_source_identifier()
        .set_sac(0xAA)
        .expect("semantic setter should succeed")
        .set_sic(0xBB)
        .expect("semantic setter should succeed");
    first
        .time_of_day()
        .set_seconds(516.0234375)
        .expect("semantic setter should succeed");

    let mut second = latest::RecordBuilder::new();
    second
        .data_source_identifier()
        .set_sac(0x01)
        .expect("semantic setter should succeed")
        .set_sic(0x02)
        .expect("semantic setter should succeed");
    second
        .time_of_day()
        .set_seconds(0.0)
        .expect("semantic setter should succeed");

    let first_block = [first.build()];
    let second_block = [second.build()];
    let encoded = codec
        .encode_blocks(&[&first_block, &second_block])
        .expect("codec should encode multiple caller-provided blocks");

    let decoded = codec
        .decode_stream(&encoded)
        .expect("typed stream decode should succeed");
    assert_eq!(decoded.block_count(), 2);
    assert_eq!(decoded.block_record_counts(), &[1, 1]);
}

#[test]
fn typed_encode_blocks_into_rolls_back_output_on_error() {
    let codec = latest::codec();

    let mut good = latest::RecordBuilder::new();
    good.time_of_day()
        .set_seconds(0.0)
        .expect("semantic setter should succeed");

    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(1, 12));
    let mut mismatched = latest::RecordBuilder::with_binding(binding)
        .expect("typed builder should accept matching CAT+REF binding");
    mismatched
        .time_of_day()
        .set_seconds(1.0)
        .expect("semantic setter should succeed");

    let first_block = [good.build()];
    let second_block = [mismatched.build()];
    let mut out = vec![0xCA, 0xFE];

    let err = codec
        .encode_blocks_into(&[&first_block, &second_block], &mut out)
        .expect_err("later block binding mismatch should fail encode");

    assert_eq!(err.context(), "record binding mismatch");
    assert_eq!(out, vec![0xCA, 0xFE]);
}

#[test]
fn typed_encode_stream_into_rolls_back_output_on_error() {
    let codec = latest::codec();

    let mut first = latest::RecordBuilder::new();
    first
        .time_of_day()
        .set_seconds(0.0)
        .expect("semantic setter should succeed");

    let mut second = latest::RecordBuilder::new();
    second
        .time_of_day()
        .set_seconds(1.0)
        .expect("semantic setter should succeed");

    let first_block = [first.build()];
    let second_block = [second.build()];
    let encoded = codec
        .encode_blocks(&[&first_block, &second_block])
        .expect("codec should encode valid typed stream");
    let mut decoded = codec
        .decode_stream(&encoded)
        .expect("typed stream decode should succeed");

    let binding = cat048_binding().with_ref_edition(rusterix::binding::Edition::new(1, 12));
    let mut mismatched = latest::RecordBuilder::with_binding(binding)
        .expect("typed builder should accept matching CAT+REF binding");
    mismatched
        .time_of_day()
        .set_seconds(1.0)
        .expect("semantic setter should succeed");
    decoded.records_mut()[1] = mismatched.build();

    let mut out = vec![0xCA, 0xFE];
    let err = codec
        .encode_stream_into(&decoded, &mut out)
        .expect_err("later block binding mismatch should fail stream encode");

    assert_eq!(err.context(), "decoded stream record binding mismatch");
    assert_eq!(out, vec![0xCA, 0xFE]);
}

#[test]
fn typed_record_into_raw_is_explicit_escape_hatch() {
    let codec = latest::codec();

    let mut builder = latest::RecordBuilder::new();
    builder
        .data_source_identifier()
        .set_sac(0xAA)
        .expect("semantic setter should succeed")
        .set_sic(0xBB)
        .expect("semantic setter should succeed");
    builder
        .time_of_day()
        .set_seconds(516.0234375)
        .expect("semantic setter should succeed");

    let record: latest::Record = builder.build();
    let raw = rusterix::raw::Record::new(cat048_binding(), record.into_raw());
    let encoded = codec
        .untyped()
        .encode_block(&[raw])
        .expect("runtime raw encoder should accept explicit raw escape hatch");
    assert_eq!(encoded, fixed_block_one_record());
}

#[test]
fn typed_decoded_block_records_mut_supports_semantic_in_place_rewrite() {
    let codec = latest::codec();
    let mut decoded = codec
        .decode_block(&fixed_block_one_record())
        .expect("typed block decode should succeed");

    decoded
        .records_mut()
        .first_mut()
        .expect("typed record should exist")
        .data_source_identifier_mut()
        .set_sac(0x12)
        .expect("semantic editor setter should succeed")
        .set_sic(0x34)
        .expect("semantic editor setter should succeed")
        .time_of_day_mut()
        .set_seconds(0.0)
        .expect("semantic editor setter should succeed");

    let encoded = codec
        .encode_block(decoded.records())
        .expect("typed block encode should succeed");
    let verified = codec
        .decode_block(&encoded)
        .expect("typed block decode should succeed");
    let first = verified
        .records()
        .first()
        .expect("typed record should exist");

    assert_eq!(
        first.data_source_identifier().and_then(|item| item.sac()),
        Some(0x12)
    );
    assert_eq!(
        first.data_source_identifier().and_then(|item| item.sic()),
        Some(0x34)
    );
    assert_eq!(
        first.time_of_day().and_then(|item| item.seconds()),
        Some(0.0)
    );
}

#[test]
fn typed_decoded_stream_records_mut_supports_semantic_rewrite_and_reencode() {
    let codec = latest::codec();
    let block = fixed_block_one_record();
    let mut stream = block.clone();
    stream.extend_from_slice(&block);

    let mut decoded = codec
        .decode_stream(&stream)
        .expect("typed stream decode should succeed");

    for record in decoded.records_mut() {
        record
            .time_of_day_mut()
            .set_seconds(0.0)
            .expect("semantic editor setter should succeed");
    }

    let encoded = codec
        .encode_stream(&decoded)
        .expect("typed stream encode should succeed");
    let verified = codec
        .decode_stream(&encoded)
        .expect("typed stream decode should succeed");

    assert_eq!(verified.block_record_counts(), &[1, 1]);
    assert_eq!(verified.record_count(), 2);
    assert!(
        verified
            .records()
            .iter()
            .all(|record| record.time_of_day().and_then(|item| item.seconds()) == Some(0.0))
    );
}

#[test]
fn codec_encoder_preserves_empty_block_calls() {
    let codec = rusterix::untyped::bind(cat048_binding()).expect("codec binding should succeed");

    let encoded = codec
        .encode_block(&[])
        .expect("empty block should encode as a header-only block");
    assert_eq!(encoded, vec![48, 0, 3]);

    let mut out = vec![0xCA, 0xFE];
    codec
        .encode_block_into(&[], &mut out)
        .expect("empty block into should encode as a header-only block");
    assert_eq!(out, vec![0xCA, 0xFE, 48, 0, 3]);
}

#[test]
fn codec_builder_supports_intra_item_setter_chaining() {
    let codec = latest::codec();

    let mut builder = latest::RecordBuilder::new();
    builder
        .data_source_identifier()
        .set_sac(0xAA)
        .expect("semantic setter should succeed")
        .set_sic(0xBB)
        .expect("semantic setter should succeed");
    builder
        .time_of_day()
        .set_seconds(0.0)
        .expect("semantic setter should succeed");

    let encoded = codec
        .encode_block(&[builder.build()])
        .expect("codec encoder should encode");
    let decoded = codec
        .decode_stream(&encoded)
        .expect("codec decode should succeed");
    let record = decoded.records().first().expect("record should exist");
    let (sac, sic, i140) = (
        record.data_source_identifier().and_then(|item| item.sac()),
        record.data_source_identifier().and_then(|item| item.sic()),
        record.time_of_day().and_then(|item| item.seconds()),
    );
    assert_eq!(sac, Some(0xAA));
    assert_eq!(sic, Some(0xBB));
    assert_eq!(i140, Some(0.0));
}

#[test]
fn codec_builder_supports_cross_item_chaining_without_done() {
    let codec = latest::codec();

    let mut builder = latest::RecordBuilder::new();
    builder
        .data_source_identifier()
        .set_sac(0xAA)
        .expect("semantic setter should succeed")
        .set_sic(0xBB)
        .expect("semantic setter should succeed")
        .time_of_day()
        .set_seconds(0.0)
        .expect("semantic setter should succeed");

    let encoded = codec
        .encode_block(&[builder.build()])
        .expect("codec encoder should encode");
    let decoded = codec
        .decode_stream(&encoded)
        .expect("codec decode should succeed");
    let record = decoded.records().first().expect("record should exist");
    let (sac, sic, i140) = (
        record.data_source_identifier().and_then(|item| item.sac()),
        record.data_source_identifier().and_then(|item| item.sic()),
        record.time_of_day().and_then(|item| item.seconds()),
    );
    assert_eq!(sac, Some(0xAA));
    assert_eq!(sic, Some(0xBB));
    assert_eq!(i140, Some(0.0));
}

#[test]
fn codec_for_each_record_in_stream() {
    let codec = latest::codec();
    let block = fixed_block_one_record();
    let mut sacs = Vec::new();

    let stats = codec
        .for_each_record_in_stream(&block, |typed| {
            sacs.push(typed.data_source_identifier().and_then(|item| item.sac()));
            Ok::<(), Infallible>(())
        })
        .expect("closure decode should succeed");

    assert_eq!(stats.consumed(), block.len());
    assert_eq!(stats.blocks(), 1);
    assert_eq!(sacs, vec![Some(0xAA)]);
}

#[test]
fn codec_for_each_record_in_block() {
    let codec = latest::codec();
    let block = fixed_block_one_record();
    let mut sacs = Vec::new();

    let stats = codec
        .for_each_record_in_block(&block, |typed| {
            sacs.push(typed.data_source_identifier().and_then(|item| item.sac()));
            Ok::<(), Infallible>(())
        })
        .expect("closure decode should succeed");

    assert_eq!(stats.consumed(), block.len());
    assert_eq!(sacs, vec![Some(0xAA)]);
}

#[test]
fn semantic_aliases_are_available_on_latest_cat048() {
    let codec = latest::codec();

    let mut builder = latest::RecordBuilder::new();
    builder
        .data_source_identifier()
        .set_sac(0xAA)
        .expect("semantic setter should succeed")
        .set_sic(0xBB)
        .expect("semantic setter should succeed");
    builder
        .time_of_day()
        .set_seconds(0.0)
        .expect("semantic setter should succeed");

    let encoded = codec
        .encode_block(&[builder.build()])
        .expect("codec encoder should encode");
    let mut times = Vec::new();
    let mut sacs = Vec::new();

    codec
        .for_each_record_in_stream(&encoded, |record| {
            sacs.push(record.data_source_identifier().and_then(|item| item.sac()));
            times.push(record.time_of_day().and_then(|item| item.seconds()));
            Ok::<(), Infallible>(())
        })
        .expect("typed decode should succeed");

    assert_eq!(sacs, vec![Some(0xAA)]);
    assert_eq!(times, vec![Some(0.0)]);
}

#[test]
fn typed_codec_decode_block_returns_owned_typed_records() {
    let codec = latest::codec();
    let decoded = codec
        .decode_block(&fixed_block_one_record())
        .expect("typed block decode should succeed");

    assert_eq!(decoded.binding(), cat048_binding());
    assert_eq!(decoded.record_count(), 1);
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
fn typed_codec_decode_stream_preserves_block_counts() {
    let codec = latest::codec();
    let block = fixed_block_one_record();
    let mut stream = block.clone();
    stream.extend_from_slice(&block);

    let decoded = codec
        .decode_stream(&stream)
        .expect("typed stream decode should succeed");

    assert_eq!(decoded.binding(), cat048_binding());
    assert_eq!(decoded.consumed(), stream.len());
    assert_eq!(decoded.block_count(), 2);
    assert_eq!(decoded.block_record_counts(), &[1, 1]);
    assert_eq!(decoded.record_count(), 2);
    assert_eq!((&decoded).into_iter().count(), 2);
}

#[test]
fn typed_codec_decode_stream_blocks_iterate_records() {
    let codec = latest::codec();
    let block = fixed_block_one_record();
    let mut stream = block.clone();
    stream.extend_from_slice(&block);

    let decoded = codec
        .decode_stream(&stream)
        .expect("typed stream decode should succeed");

    let counts: Vec<_> = decoded
        .blocks()
        .map(|block| {
            assert_eq!(block.binding(), cat048_binding());
            assert_eq!(block.category(), 48);
            block.into_iter().count()
        })
        .collect();
    assert_eq!(counts, vec![1, 1]);
}

#[test]
fn typed_decoded_stream_consuming_iterator_exposes_record_helpers() {
    let codec = latest::codec();
    let decoded = codec
        .decode_stream(&fixed_block_one_record())
        .expect("typed stream decode should succeed");

    let mut iter = decoded.into_iter();
    let record = iter.next().expect("typed record should exist");
    assert_eq!(
        record.data_source_identifier().and_then(|item| item.sac()),
        Some(0xAA)
    );
    assert_eq!(
        record.time_of_day().and_then(|item| item.seconds()),
        Some(516.0234375)
    );
    assert!(iter.next().is_none());
}

#[test]
fn typed_codec_decode_stream_preserves_report() {
    let codec = latest::codec_with_options(
        CodecOptions::default()
            .with_invalid_fspec_policy(InvalidFspecPolicy::IgnoreInvalidInNested),
    );
    let block = cat048_block_with_invalid_nested_fspec();

    let decoded_block = codec
        .decode_block(&block)
        .expect("typed block decode should succeed");
    let decoded_stream = codec
        .decode_stream(&block)
        .expect("typed stream decode should succeed");

    assert_eq!(decoded_stream.report(), decoded_block.report());
    assert!(decoded_stream.report().suppressed_nested_invalid_fspec() > 0);
}
