use super::SemanticRecordPrinter;
use super::render::{field_value_to_json, render_text_field};
use crate::{BindingRef, MetaRegistry, TypedOutputSink};
use rusterix_generated::registry::REGISTRY;
use rusterix_runtime::{Binding, Edition, RuntimeRegistry};

fn fixed_block_one_record() -> Vec<u8> {
    vec![48, 0, 9, 0xC0, 0xAA, 0xBB, 0x01, 0x02, 0x03]
}

#[test]
fn semantic_record_printer_formats_typed_values_for_cat048_block() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("runtime decoder should bind");

    let block = fixed_block_one_record();
    let rendered_block = printer
        .decode_block(&decoder, &block, None)
        .expect("decode_block should succeed");
    let rendered = rendered_block
        .render_text()
        .expect("text rendering should succeed");

    assert_eq!(rendered_block.consumed(), block.len());
    assert!(rendered_block.applied_rules_processed() > 0);
    assert_eq!(
        rendered_block.processed_records(),
        rendered_block.decoded_records()
    );
    assert!(!rendered_block.truncated_by_max_records());
    assert!(rendered.contains("record[0]"));
    assert!(rendered.contains("I010"));
    assert!(rendered.contains("SAC"));
}

#[test]
fn semantic_record_printer_formats_json_for_cat048_block() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("runtime decoder should bind");

    let block = fixed_block_one_record();
    let rendered_block = printer
        .decode_block(&decoder, &block, None)
        .expect("decode_block should succeed");
    let rendered = rendered_block
        .render_json()
        .expect("JSON rendering should succeed");

    assert_eq!(rendered_block.consumed(), block.len());
    assert!(rendered_block.applied_rules_processed() > 0);
    assert_eq!(
        rendered_block.processed_records(),
        rendered_block.decoded_records()
    );
    assert!(!rendered_block.truncated_by_max_records());
    let json: serde_json::Value =
        serde_json::from_str(&rendered).expect("rendered output should be valid JSON");
    let records = json
        .get("records")
        .and_then(serde_json::Value::as_array)
        .expect("JSON output must include records array");
    assert_eq!(records.len(), 1);
    let items = records[0]
        .get("items")
        .and_then(serde_json::Value::as_object)
        .expect("record JSON must include items object");
    assert!(items.contains_key("I010"));
}

#[test]
fn semantic_record_printer_text_limit_can_suppress_rendered_records() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("runtime decoder should bind");

    let block = fixed_block_one_record();
    let rendered_block = printer
        .decode_block(&decoder, &block, Some(0))
        .expect("decode_block should succeed");
    let rendered = rendered_block
        .render_text()
        .expect("text rendering should succeed");

    assert_eq!(rendered_block.consumed(), block.len());
    assert_eq!(rendered_block.applied_rules_processed(), 0);
    assert_eq!(rendered_block.decoded_records(), 1);
    assert_eq!(rendered_block.processed_records(), 0);
    assert_eq!(rendered_block.printed_records(), 0);
    assert!(rendered_block.truncated_by_max_records());
    assert!(rendered.is_empty());
}

#[test]
fn semantic_record_printer_json_limit_can_suppress_rendered_records() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("runtime decoder should bind");

    let block = fixed_block_one_record();
    let rendered_block = printer
        .decode_block(&decoder, &block, Some(0))
        .expect("decode_block should succeed");
    let rendered = rendered_block
        .render_json()
        .expect("JSON rendering should succeed");

    assert_eq!(rendered_block.consumed(), block.len());
    assert_eq!(rendered_block.applied_rules_processed(), 0);
    assert_eq!(rendered_block.decoded_records(), 1);
    assert_eq!(rendered_block.processed_records(), 0);
    assert_eq!(rendered_block.printed_records(), 0);
    assert!(rendered_block.truncated_by_max_records());
    let json: serde_json::Value =
        serde_json::from_str(&rendered).expect("rendered output should be valid JSON");
    let records = json
        .get("records")
        .and_then(serde_json::Value::as_array)
        .expect("JSON output must include records array");
    assert!(records.is_empty());
}

#[test]
fn semantic_record_printer_for_binding_rejects_unknown_binding() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let err = SemanticRecordPrinter::for_binding(&meta, BindingRef(u16::MAX))
        .expect_err("unknown binding must fail");
    let message = err.to_string();
    assert!(
        message.contains("unknown binding"),
        "unexpected error message: {message}"
    );
}

#[test]
fn semantic_record_printer_json_value_includes_records_array() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");
    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("runtime decoder should bind");
    let block = fixed_block_one_record();
    let rendered_block = printer
        .decode_block(&decoder, &block, None)
        .expect("decode_block should succeed");

    let json = rendered_block.json_value();
    let records = json
        .get("records")
        .and_then(serde_json::Value::as_array)
        .expect("json_value should include records array");
    assert_eq!(records.len(), 1);
    let records_only = rendered_block.records_array_json_value();
    let records_only = records_only
        .as_array()
        .expect("records_array_json_value should return array");
    assert_eq!(records_only.len(), 1);
}

#[test]
fn semantic_record_printer_render_json_matches_json_value() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");
    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("runtime decoder should bind");
    let block = fixed_block_one_record();
    let rendered_block = printer
        .decode_block(&decoder, &block, None)
        .expect("decode_block should succeed");

    let rendered_json: serde_json::Value = serde_json::from_str(
        &rendered_block
            .render_json()
            .expect("JSON rendering should succeed"),
    )
    .expect("render_json should produce parseable JSON");
    let json_value = rendered_block.json_value();
    assert_eq!(
        rendered_json, json_value,
        "render_json must match json_value envelope shape"
    );
}

#[test]
fn semantic_record_printer_with_options_sets_policy() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding)
        .expect("printer should build")
        .with_options(crate::ApplyOptions {
            policy: crate::ApplyPolicy::BestEffort,
        });

    assert_eq!(
        printer.options().policy,
        crate::ApplyPolicy::BestEffort,
        "with_options should replace apply policy"
    );
}

#[test]
fn semantic_record_printer_json_envelope_with_zero_limit_has_empty_records_array() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");
    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("runtime decoder should bind");
    let block = fixed_block_one_record();
    let rendered_block = printer
        .decode_block(&decoder, &block, Some(0))
        .expect("decode_block should succeed");

    let json = rendered_block.json_value();
    let records = json
        .get("records")
        .and_then(serde_json::Value::as_array)
        .expect("json envelope must include records array");
    assert!(records.is_empty());
}

#[test]
fn semantic_record_printer_default_prefers_semantic_selector_subset() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let selectors = meta
        .list_selectors(binding)
        .expect("selector listing should succeed");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");
    let printer_all = SemanticRecordPrinter::for_binding_all_fields(&meta, binding)
        .expect("all-fields printer should build");

    if selectors.iter().any(|entry| entry.metadata_present)
        && selectors.iter().any(|entry| !entry.metadata_present)
    {
        assert!(
            printer.plan.rules.len() < printer_all.plan.rules.len(),
            "semantic-only default should filter non-semantic selectors"
        );
    } else {
        assert_eq!(printer.plan.rules.len(), printer_all.plan.rules.len());
    }
}

#[test]
fn pretty_sink_rejects_malformed_selector_shape() {
    let mut sink = super::PrettySink::default();
    let err = sink
        .on_typed_value(
            0,
            0,
            "CAT048@1.32/I010",
            "CAT048@1.32/I010",
            &crate::FieldValue::Int(1),
        )
        .expect_err("malformed selector should be rejected");
    assert!(
        err.to_string().contains("invalid selector shape"),
        "unexpected error message: {err}"
    );
}

#[test]
fn bds_semantic_json_is_structured_object() {
    let word = rusterix_runtime::bds::BdsSemanticWord {
        register: rusterix_runtime::bds::BdsRegisterId::from_register_byte(0x60),
        register_byte: 0x60,
        payload56: 0,
        carrier: rusterix_runtime::bds::BdsCarrierMetadata::comm_b(48),
        semantic: rusterix_runtime::bds::BdsSemanticPayload::Register60(
            rusterix_runtime::bds::Bds60HeadingAndSpeedReport {
                magnetic_heading_raw: Some(-386),
                indicated_airspeed_kt: Some(277),
                mach_raw: Some(199),
                barometric_altitude_rate_ft_min: Some(-160),
                inertial_vertical_velocity_ft_min: None,
            },
        ),
    };
    let json = field_value_to_json(&crate::FieldValue::BdsSemantic(word));

    assert_eq!(
        json["kind"],
        serde_json::Value::String("BDS 6,0".to_owned())
    );
    assert_eq!(
        json["carrier"]["path"],
        serde_json::Value::String("comm_b_data".to_owned())
    );
    assert!(
        json.get("summary").is_none(),
        "summary should be omitted when explicit_fields are present"
    );
    assert!(json["semantic"]["explicit_fields"]["IAS"]["value"].is_number());
    assert!(json["semantic"]["explicit_fields"]["HDG"]["value"].is_number());
    let semantic = json["semantic"]
        .as_object()
        .expect("semantic payload should be object");
    for duplicated_key in [
        "register",
        "heading_deg",
        "ias_kt",
        "mach",
        "baro_rate_ft_min",
        "inertial_rate_ft_min",
    ] {
        assert!(
            !semantic.contains_key(duplicated_key),
            "semantic payload should not duplicate explicit fields for key {duplicated_key}"
        );
    }
}

#[test]
fn bds40_semantic_json_includes_explicit_fields() {
    fn set_bits(payload56: &mut u64, from: u8, to: u8, value: u64) {
        assert!(from >= to);
        let width = (from - to + 1) as u32;
        let mask = (1_u64 << width) - 1;
        let shift = (to - 1) as u32;
        *payload56 &= !(mask << shift);
        *payload56 |= (value & mask) << shift;
    }

    let mut payload56 = 0_u64;
    set_bits(&mut payload56, 56, 56, 1); // MCP_ALT_STATUS
    set_bits(&mut payload56, 55, 44, 0x810); // MCP_ALT -> 33024 ft
    set_bits(&mut payload56, 43, 43, 0); // FMS_ALT_STATUS
    set_bits(&mut payload56, 42, 31, 0x000); // FMS_ALT
    set_bits(&mut payload56, 30, 30, 1); // BP_STATUS
    set_bits(&mut payload56, 29, 18, 2270); // BP -> 227.0 hPa
    set_bits(&mut payload56, 17, 10, 0); // res1
    set_bits(&mut payload56, 9, 9, 0); // MODE_STATUS
    set_bits(&mut payload56, 8, 8, 0); // VNAV
    set_bits(&mut payload56, 7, 7, 0); // ALT_HOLD
    set_bits(&mut payload56, 6, 6, 0); // APP
    set_bits(&mut payload56, 5, 4, 0); // res2
    set_bits(&mut payload56, 3, 3, 0); // TARGET_ALT_STATUS
    set_bits(&mut payload56, 2, 1, 0); // TARGET_ALT_SOURCE

    let word =
        rusterix_runtime::bds::decode_cat048_i250_semantic(Some(payload56), Some(4), Some(0))
            .expect("BDS 4,0 semantic decode should succeed for explicit JSON test");

    let json = field_value_to_json(&crate::FieldValue::BdsSemantic(word));
    let explicit = &json["semantic"]["explicit_fields"];
    assert_eq!(
        explicit["MCP_ALT_STATUS"]["value"],
        serde_json::Value::from(1)
    );
    assert_eq!(
        explicit["MCP_ALT"]["value"],
        serde_json::Value::from(33024.0)
    );
    assert_eq!(
        explicit["BP"]["value"],
        serde_json::Value::Number(
            serde_json::Number::from_f64(227.0).expect("227.0 should be finite")
        )
    );
    assert_eq!(
        explicit["TARGET_ALT_STATUS"]["meaning"],
        serde_json::Value::String("No source information provided".to_owned())
    );
    assert_eq!(
        explicit["BDS"]["value"],
        serde_json::Value::String("40".to_owned())
    );
}

#[test]
fn bds_tier_a_semantic_json_includes_explicit_fields_for_44_45_50_60() {
    fn set_bits(payload56: &mut u64, from: u8, to: u8, value: u64) {
        assert!(from >= to);
        let width = (from - to + 1) as u32;
        let mask = (1_u64 << width) - 1;
        let shift = (to - 1) as u32;
        *payload56 &= !(mask << shift);
        *payload56 |= (value & mask) << shift;
    }

    let mut payload44 = 0_u64;
    set_bits(&mut payload44, 56, 53, 2);
    set_bits(&mut payload44, 52, 52, 1);
    set_bits(&mut payload44, 51, 43, 120);
    set_bits(&mut payload44, 42, 34, 200);
    set_bits(&mut payload44, 33, 33, 1);
    set_bits(&mut payload44, 32, 23, 0x3F4);
    set_bits(&mut payload44, 22, 22, 1);
    set_bits(&mut payload44, 21, 11, 700);
    set_bits(&mut payload44, 10, 10, 1);
    set_bits(&mut payload44, 9, 8, 2);
    set_bits(&mut payload44, 7, 7, 1);
    set_bits(&mut payload44, 6, 1, 32);
    let word44 =
        rusterix_runtime::bds::decode_cat048_i250_semantic(Some(payload44), Some(4), Some(4))
            .expect("BDS 4,4 semantic decode should succeed");
    let json44 = field_value_to_json(&crate::FieldValue::BdsSemantic(word44));
    assert!(json44["semantic"]["explicit_fields"]["STATUS_WIND"].is_object());

    let mut payload45 = 0_u64;
    set_bits(&mut payload45, 56, 56, 1);
    set_bits(&mut payload45, 55, 54, 3);
    set_bits(&mut payload45, 53, 53, 1);
    set_bits(&mut payload45, 52, 51, 1);
    set_bits(&mut payload45, 50, 50, 1);
    set_bits(&mut payload45, 49, 48, 2);
    set_bits(&mut payload45, 47, 47, 1);
    set_bits(&mut payload45, 46, 45, 1);
    set_bits(&mut payload45, 44, 44, 1);
    set_bits(&mut payload45, 43, 42, 2);
    set_bits(&mut payload45, 41, 41, 1);
    set_bits(&mut payload45, 40, 31, 0x3FC);
    set_bits(&mut payload45, 30, 30, 1);
    set_bits(&mut payload45, 29, 19, 900);
    set_bits(&mut payload45, 18, 18, 1);
    set_bits(&mut payload45, 17, 6, 250);
    let word45 =
        rusterix_runtime::bds::decode_cat048_i250_semantic(Some(payload45), Some(4), Some(5))
            .expect("BDS 4,5 semantic decode should succeed");
    let json45 = field_value_to_json(&crate::FieldValue::BdsSemantic(word45));
    assert!(json45["semantic"]["explicit_fields"]["STATUS_TURBULENCE"].is_object());

    let mut payload50 = 0_u64;
    set_bits(&mut payload50, 56, 56, 1);
    set_bits(&mut payload50, 55, 46, 0x010);
    set_bits(&mut payload50, 45, 45, 1);
    set_bits(&mut payload50, 44, 34, 0x020);
    set_bits(&mut payload50, 33, 33, 1);
    set_bits(&mut payload50, 32, 23, 300);
    set_bits(&mut payload50, 22, 22, 1);
    set_bits(&mut payload50, 21, 12, 0x3F0);
    set_bits(&mut payload50, 11, 11, 1);
    set_bits(&mut payload50, 10, 1, 120);
    let word50 =
        rusterix_runtime::bds::decode_cat048_i250_semantic(Some(payload50), Some(5), Some(0))
            .expect("BDS 5,0 semantic decode should succeed");
    let json50 = field_value_to_json(&crate::FieldValue::BdsSemantic(word50));
    assert!(json50["semantic"]["explicit_fields"]["RA_STATUS"].is_object());

    let mut payload60 = 0_u64;
    set_bits(&mut payload60, 56, 56, 1);
    set_bits(&mut payload60, 55, 45, 180);
    set_bits(&mut payload60, 44, 44, 1);
    set_bits(&mut payload60, 43, 34, 250);
    set_bits(&mut payload60, 33, 33, 1);
    set_bits(&mut payload60, 32, 23, 210);
    set_bits(&mut payload60, 22, 22, 1);
    set_bits(&mut payload60, 21, 12, 0x3F8);
    set_bits(&mut payload60, 11, 11, 1);
    set_bits(&mut payload60, 10, 1, 10);
    let word60 =
        rusterix_runtime::bds::decode_cat048_i250_semantic(Some(payload60), Some(6), Some(0))
            .expect("BDS 6,0 semantic decode should succeed");
    let json60 = field_value_to_json(&crate::FieldValue::BdsSemantic(word60));
    assert!(json60["semantic"]["explicit_fields"]["HDG_STATUS"].is_object());
}

#[test]
fn bds_tier_b_semantic_json_includes_explicit_fields_for_supported_registers() {
    let payload56 = 0x01_02_03_04_05_06_07_u64;
    let cases = [
        (1_u8, 0_u8, "CONTROL_FLAGS"),
        (1_u8, 7_u8, "SUMMARY_FLAGS"),
        (2_u8, 0_u8, "ID1_CODE"),
        (3_u8, 0_u8, "ARA"),
        (3_u8, 1_u8, "THREAT_TYPE"),
        (6_u8, 1_u8, "EMERGENCY_STATE"),
        (6_u8, 2_u8, "MODE_FLAGS"),
        (6_u8, 5_u8, "CAPABILITY_FLAGS"),
    ];

    for (major, minor, explicit_key) in cases {
        let word = rusterix_runtime::bds::decode_cat048_i250_semantic(
            Some(payload56),
            Some(major),
            Some(minor),
        )
        .expect("Tier-B semantic decode should succeed");
        let json = field_value_to_json(&crate::FieldValue::BdsSemantic(word));
        assert!(
            json["semantic"]["explicit_fields"][explicit_key].is_object(),
            "explicit field {explicit_key} should exist for BDS {major},{minor}"
        );
    }
}

#[test]
fn bds_text_expansion_avoids_summary_duplication_when_explicit_fields_exist() {
    fn set_bits(payload56: &mut u64, from: u8, to: u8, value: u64) {
        assert!(from >= to);
        let width = (from - to + 1) as u32;
        let mask = (1_u64 << width) - 1;
        let shift = (to - 1) as u32;
        *payload56 &= !(mask << shift);
        *payload56 |= (value & mask) << shift;
    }

    let mut payload60 = 0_u64;
    set_bits(&mut payload60, 56, 56, 1);
    set_bits(&mut payload60, 55, 45, 180);
    set_bits(&mut payload60, 44, 44, 1);
    set_bits(&mut payload60, 43, 34, 250);
    set_bits(&mut payload60, 33, 33, 1);
    set_bits(&mut payload60, 32, 23, 210);
    set_bits(&mut payload60, 22, 22, 1);
    set_bits(&mut payload60, 21, 12, 0x3F8);
    set_bits(&mut payload60, 11, 11, 1);
    set_bits(&mut payload60, 10, 1, 10);

    let word =
        rusterix_runtime::bds::decode_cat048_i250_semantic(Some(payload60), Some(6), Some(0))
            .expect("BDS 6,0 semantic decode should succeed");
    let mut rendered = String::new();
    render_text_field(
        &mut rendered,
        "MBDATA",
        &crate::FieldValue::BdsSemantic(word),
    )
    .expect("BDS text rendering should succeed");

    assert!(rendered.contains("MBDATA: BDS 6,0"));
    assert!(!rendered.contains("heading_deg="));
    assert!(rendered.contains("HDG_STATUS (Heading Status): 1 Valid"));
}

/// A repetitive item must surface every element, not just the first.
///
/// The block is the CAT008 datagram from a real capture whose I036 carries 30
/// cartesian vectors; before repetitions were projected, only element 0 reached
/// the output and nothing said the other 29 existed.
#[test]
fn semantic_record_printer_projects_every_element_of_a_repetitive_item() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT008@1.3")
        .expect("CAT008@1.3 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(8, Edition::new(1, 3)))
        .expect("runtime decoder should bind");

    // FSPEC f0 -> FRN 1,2,3,4. I036 is `1e` (30) repetitions of X/Y/LENGTH.
    let mut block = vec![0x08, 0x00, 0x00, 0xF0, 0x30, 0x83, 0x02, 0x18, 30];
    for element in 0..30u8 {
        block.extend_from_slice(&[element, 100 + element, 1 + element]);
    }
    let len = u16::try_from(block.len()).expect("test block fits u16");
    block[1..3].copy_from_slice(&len.to_be_bytes());

    let rendered = printer
        .decode_block(&decoder, &block, None)
        .expect("decode_block should succeed");
    let record = &rendered.records()[0];
    let fields = record.items.get("I036").expect("I036 should be projected");

    let elements: std::collections::BTreeSet<u32> =
        fields.iter().filter_map(|field| field.element).collect();
    assert_eq!(elements.len(), 30, "every repetition should be projected");
    assert_eq!(elements.iter().copied().min(), Some(0));
    assert_eq!(elements.iter().copied().max(), Some(29));

    // Values must track the element, not repeat element 0's.
    for element in 0..30u32 {
        let x = fields
            .iter()
            .find(|field| field.element == Some(element) && field.field == "X")
            .unwrap_or_else(|| panic!("element {element} should carry X"));
        assert_eq!(
            format!("{:?}", x.value),
            format!("Int({element})"),
            "X of element {element}"
        );
    }

    // Fields of one element stay together rather than being grouped by field.
    let order: Vec<Option<u32>> = fields.iter().map(|field| field.element).collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(order, sorted, "fields should be grouped by element");

    let text = rendered
        .render_text()
        .expect("text rendering should succeed");
    assert!(text.contains("I036  (30 elements)"), "text:\n{text}");
    assert!(text.contains("    [29]"), "text:\n{text}");

    // Non-repetitive items keep carrying no element index at all.
    let sac = record.items.get("I010").expect("I010 should be projected");
    assert!(sac.iter().all(|field| field.element.is_none()));
}

/// An FX-chained repetitive item must yield every chunk, not just the first.
///
/// Unlike a REP-counted item, the count is implicit in the FX bits, and the
/// repetitive step lives in the projection plan rather than in the selector's
/// bit source — a shape the first repetition fix collapsed to element 0.
#[test]
fn semantic_record_printer_projects_every_chunk_of_an_fx_repetitive_item() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("runtime decoder should bind");

    // FSPEC 01 01 40 -> FRN 16 = I048/030, an FX chain of one-octet chunks.
    // Values 1, 2, 3, 2 with FX set on all but the last.
    let mut block = vec![0x30, 0x00, 0x00, 0x01, 0x01, 0x40, 0x03, 0x05, 0x07, 0x04];
    let len = u16::try_from(block.len()).expect("test block fits u16");
    block[1..3].copy_from_slice(&len.to_be_bytes());

    let rendered = printer
        .decode_block(&decoder, &block, None)
        .expect("decode_block should succeed");
    let fields = rendered.records()[0]
        .items
        .get("I030")
        .expect("I030 should be projected");

    let values: Vec<(Option<u32>, String)> = fields
        .iter()
        .map(|field| (field.element, format!("{:?}", field.value)))
        .collect();
    assert_eq!(
        values,
        vec![
            (Some(0), "Int(1)".to_string()),
            (Some(1), "Int(2)".to_string()),
            (Some(2), "Int(3)".to_string()),
            (Some(3), "Int(2)".to_string()),
        ],
        "every FX chunk should surface with its own value"
    );
}

/// A repetitive item nested inside a compound must yield every element too.
///
/// Its projection plan is `compound subitem -> repetition`, so the element index
/// has to reach past the compound step rather than stopping at the item.
#[test]
fn semantic_record_printer_projects_every_element_of_a_compound_nested_repetition() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT011@1.3")
        .expect("CAT011@1.3 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(11, Edition::new(1, 3)))
        .expect("runtime decoder should bind");

    // FSPEC 01 01 02 -> FRN 21 = I011/390, a compound. Its presence map `01 08`
    // selects subitem 11 (TOD), itself REP-counted with four-octet elements.
    // TYP occupies the top five bits of each element: 3, 5, then 1.
    let mut block = vec![
        0x0B, 0x00, 0x00, 0x01, 0x01, 0x02, 0x01, 0x08, 0x03, 0x18, 0x00, 0x00, 0x00, 0x28, 0x00,
        0x00, 0x00, 0x08, 0x00, 0x00, 0x00,
    ];
    let len = u16::try_from(block.len()).expect("test block fits u16");
    block[1..3].copy_from_slice(&len.to_be_bytes());

    let rendered = printer
        .decode_block(&decoder, &block, None)
        .expect("decode_block should succeed");
    let fields = rendered.records()[0]
        .items
        .get("I390")
        .expect("I390 should be projected");

    let types: Vec<(Option<u32>, String)> = fields
        .iter()
        .filter(|field| field.field == "TOD/TYP")
        .map(|field| (field.element, format!("{:?}", field.value)))
        .collect();
    assert_eq!(
        types,
        vec![
            (Some(0), "Int(3)".to_string()),
            (Some(1), "Int(5)".to_string()),
            (Some(2), "Int(1)".to_string()),
        ],
        "every element of the nested repetition should surface"
    );
}

/// A compound that merely *contains* a repetition does not itself repeat, so it
/// must not be headed as an N-element list.
///
/// Its own fields carry no element and belong to the item, not to any element;
/// counting `max(element)+1` across all of them would describe the whole
/// compound as repeating.
#[test]
fn semantic_record_printer_does_not_call_a_compound_a_repetition() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT011@1.3")
        .expect("CAT011@1.3 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(11, Edition::new(1, 3)))
        .expect("runtime decoder should bind");

    // I011/390's presence map `05 08` selects subitem 5 (WTC, one octet, does
    // not repeat) and subitem 11 (TOD, REP-counted with three elements).
    let mut block = vec![
        0x0B, 0x00, 0x00, 0x01, 0x01, 0x02, 0x05, 0x08, 0x4C, 0x03, 0x18, 0x00, 0x00, 0x00, 0x28,
        0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00,
    ];
    let len = u16::try_from(block.len()).expect("test block fits u16");
    block[1..3].copy_from_slice(&len.to_be_bytes());

    let rendered = printer
        .decode_block(&decoder, &block, None)
        .expect("decode_block should succeed");
    let fields = rendered.records()[0]
        .items
        .get("I390")
        .expect("I390 should be projected");

    // Both parts are present: the compound's own field and all three elements.
    assert!(
        fields
            .iter()
            .any(|field| field.field == "WTC" && field.element.is_none()),
        "the compound's own field should carry no element"
    );
    assert_eq!(
        fields
            .iter()
            .filter(|field| field.field == "TOD/TYP")
            .count(),
        3,
        "the nested repetition should still yield every element"
    );

    let text = rendered
        .render_text()
        .expect("text rendering should succeed");
    assert!(
        text.contains("  I390\n"),
        "the compound should head plainly, got:\n{text}"
    );
    assert!(
        !text.contains("I390  (3 element"),
        "the compound must not be headed as a 3-element list, got:\n{text}"
    );
    // The repeating part is still grouped element by element.
    assert!(text.contains("    [2]"), "text:\n{text}");
}

/// Two's complement fields must decode negative, not as large positives.
///
/// I008/036's X and Y are `ContentInteger` with `Signed` signedness. Codegen
/// used to read signedness only from `ContentQuantity`, so the sign was dropped
/// and 0xFF read as 255 instead of -1.
#[test]
fn semantic_record_printer_decodes_signed_integer_fields_as_two_complement() {
    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT008@1.3")
        .expect("CAT008@1.3 binding should exist");
    let printer = SemanticRecordPrinter::for_binding(&meta, binding).expect("printer should build");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(8, Edition::new(1, 3)))
        .expect("runtime decoder should bind");

    // One I036 vector per case: X, Y, LENGTH.
    let cases: [([u8; 3], i64, i64, i64); 4] = [
        ([0xFF, 0x80, 0x7F], -1, -128, 127),
        ([0x7F, 0x01, 0x02], 127, 1, 2),
        ([0x80, 0xFF, 0x01], -128, -1, 1),
        ([0x29, 0xEE, 0x01], 41, -18, 1), // element 0 of the captured record
    ];

    for (bytes, want_x, want_y, want_len) in cases {
        let mut block = vec![0x08, 0x00, 0x00, 0xF0, 0x30, 0x83, 0x02, 0x18, 1];
        block.extend_from_slice(&bytes);
        let len = u16::try_from(block.len()).expect("test block fits u16");
        block[1..3].copy_from_slice(&len.to_be_bytes());

        let rendered = printer
            .decode_block(&decoder, &block, None)
            .expect("decode_block should succeed");
        let fields = rendered.records()[0]
            .items
            .get("I036")
            .expect("I036 should be projected");
        let value_of = |name: &str| {
            let field = fields
                .iter()
                .find(|field| field.field == name)
                .unwrap_or_else(|| panic!("{name} should be projected"));
            format!("{:?}", field.value)
        };

        assert_eq!(value_of("X"), format!("Int({want_x})"), "X of {bytes:02X?}");
        assert_eq!(value_of("Y"), format!("Int({want_y})"), "Y of {bytes:02X?}");
        // LENGTH is unsigned and must be unaffected.
        assert_eq!(
            value_of("LENGTH"),
            format!("Int({want_len})"),
            "LENGTH of {bytes:02X?}"
        );
    }
}

/// A sink that only implements `on_typed_value` predates element indexing and
/// cannot tell one element's call from another's — every argument but `element`
/// is identical. Handing it all of them would leave it silently keeping whichever
/// arrived last, so the default delivers only the first.
#[test]
fn an_element_unaware_sink_receives_one_value_per_rule() {
    use crate::{ApplyError, FieldValue};

    #[derive(Default)]
    struct LegacySink {
        seen: Vec<(String, String)>,
    }

    impl TypedOutputSink for LegacySink {
        fn on_typed_value(
            &mut self,
            _record_idx: usize,
            _rule_idx: usize,
            _selector: &str,
            target: &str,
            value: &FieldValue,
        ) -> Result<(), ApplyError> {
            self.seen.push((target.to_string(), format!("{value:?}")));
            Ok(())
        }
    }

    let meta = MetaRegistry::from_generated(&REGISTRY).expect("meta registry should build");
    let binding = meta
        .resolve_binding_token("CAT048@1.32")
        .expect("CAT048@1.32 binding should exist");
    let compiler = crate::SelectorCompiler::new(&meta);
    let rules = [crate::RuleSpec {
        selector: "I030/I030".to_owned(),
        target: "we".to_owned(),
    }];
    let plan = crate::CompiledTypedExtractionPlan::compile(&compiler, binding, &rules)
        .expect("plan should compile");

    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("runtime decoder should bind");

    // I048/030 as a four-chunk FX chain carrying 1, 2, 3, 2.
    let mut block = vec![0x30, 0x00, 0x00, 0x01, 0x01, 0x40, 0x03, 0x05, 0x07, 0x04];
    let len = u16::try_from(block.len()).expect("test block fits u16");
    block[1..3].copy_from_slice(&len.to_be_bytes());

    let mut sink = LegacySink::default();
    let (_, report) = plan
        .apply_typed_to_events(&decoder, &block, crate::ApplyOptions::default(), &mut sink)
        .expect("apply should succeed");

    assert_eq!(
        sink.seen,
        vec![("WE".to_string(), "Int(1)".to_string())],
        "an element-unaware sink sees the first element only"
    );
    // One rule filled four elements, and that is still one applied rule.
    assert_eq!(report.applied_rules, 1, "counted per rule, not per element");
    assert_eq!(report.skipped_rules, 0);
}
