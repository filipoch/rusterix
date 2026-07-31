use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    panic::{self, AssertUnwindSafe},
    path::PathBuf,
    sync::OnceLock,
};

use rusterix_core::{
    BoundaryError, FspecDispatchRun, ProfileId, RuntimeSpecDescriptor, SelectorBitSlice, SpecKey,
};
use rusterix_generated::registry::{GeneratedRegistry, REGISTRY};
use rusterix_runtime::{
    Binding, CodecOptions, Edition, InvalidFspecPolicy, RawRecordBuilder, RuntimeRegistry,
};

const DATA_BLOCK_HEADER_LEN: usize = 3;

static TEST_FSPEC_DISPATCH_LUT_ROW: [FspecDispatchRun; 256] = [FspecDispatchRun::EMPTY; 256];
static TEST_FSPEC_DISPATCH_LUT: [[FspecDispatchRun; 256]; 1] = [TEST_FSPEC_DISPATCH_LUT_ROW];
static TEST_FRN_TO_ITEM: &[u16] = &[ITEM_ABSENT, 0];
static TEST_ITEM_FIELD_OFFSET: &[u32] = &[0];
static TEST_ITEM_FIELD_LEN: &[u16] = &[1];
static TEST_FIELD_IDS: &[u32] = &[1];
static TEST_FIELD_BIT_OFFSETS: &[u16] = &[0];
static TEST_FIELD_BIT_LENS: &[u16] = &[8];
static TEST_SELECTOR_ITEM_TOKENS: &[&str] = &["I001"];
static TEST_SELECTOR_ITEM_DESCRIPTIONS: &[&str] = &["Test Item 001"];
static TEST_SELECTOR_ITEM_DESCRIPTIONS_EMPTY: &[&str] = &[];
static TEST_SELECTOR_ITEM_DESCRIPTIONS_WHITESPACE: &[&str] = &["   "];
static TEST_SELECTOR_ITEM_DESCRIPTIONS_TRIMMED: &[&str] = &["  Item Description  "];
static TEST_SELECTOR_FIELD_TOKENS: &[&str] = &["VAL"];
static TEST_SELECTOR_FIELD_PATHS_VALID: &[&str] = &["I001/VAL"];
static TEST_SELECTOR_FIELD_PATHS_INVALID_ITEM: &[&str] = &["I999/VAL"];
static TEST_SELECTOR_ENTRY_ITEM_INDEX: &[u16] = &[0];
static TEST_SELECTOR_ENTRY_ITEM_TOKENS: &[&str] = &["I001"];
static TEST_SELECTOR_ENTRY_FIELD_TOKENS: &[&str] = &["VAL"];
static TEST_SELECTOR_ENTRY_DESCRIPTIONS: &[&str] = &["Test Field Value"];
static TEST_SELECTOR_ENTRY_DESCRIPTIONS_EMPTY: &[&str] = &[];
static TEST_SELECTOR_ENTRY_DESCRIPTIONS_WHITESPACE: &[&str] = &["   "];
static TEST_SELECTOR_ENTRY_DESCRIPTIONS_TRIMMED: &[&str] = &["  Field Description  "];
static TEST_SELECTOR_ENTRY_RUNTIME_FIELD_IDS: &[u32] = &[1];
static TEST_SELECTOR_ENTRY_ENCODING: &[&str] = &["int"];
static TEST_SELECTOR_ENTRY_SIGNEDNESS: &[&str] = &["unknown"];
static TEST_SELECTOR_ENTRY_UNITS: &[&str] = &[""];
static TEST_SELECTOR_ENTRY_SCALES: &[f64] = &[f64::NAN];
static TEST_SELECTOR_ENTRY_CONSTRAINTS: &[u16] = &[0];
static TEST_SELECTOR_ENTRY_BIT_LEN_HINT: &[u16] = &[8];
static TEST_SELECTOR_ENTRY_REPETITIVE: &[bool] = &[false];
static TEST_SELECTOR_BINDING_ALIASES_VALID: &[&str] = &["CAT250", "CAT250@1.0"];
static TEST_SELECTOR_BINDING_ALIASES_WITH_CUSTOM_ALIAS: &[&str] =
    &["CAT250", "CAT250@1.0", "ALIAS"];
static TEST_SELECTOR_BINDING_ALIASES_EMPTY: &[&str] = &[];
static TEST_EMPTY_U16: &[u16] = &[];
static TEST_EMPTY_BOOL: &[bool] = &[];
static TEST_EMPTY_COUPLINGS: &[rusterix_core::NestedDecodeCoupling] = &[];
static TEST_EMPTY_UAP_CASES: &[rusterix_core::UapCaseDescriptor] = &[];

const fn malformed_test_descriptor(
    selector_binding_aliases: &'static [&'static str],
    selector_item_descriptions: &'static [&'static str],
    selector_field_paths: &'static [&'static str],
    selector_entry_descriptions: &'static [&'static str],
) -> RuntimeSpecDescriptor {
    RuntimeSpecDescriptor {
        key: SpecKey {
            category: 250,
            edition_major: 1,
            edition_minor: 0,
            profile: ProfileId::Cat,
        },
        fspec_dispatch_lut: &TEST_FSPEC_DISPATCH_LUT,
        frn_to_item: TEST_FRN_TO_ITEM,
        fspec_run_frn: TEST_EMPTY_U16,
        fspec_run_item_index: TEST_EMPTY_U16,
        fspec_run_fixed_size_bytes: TEST_EMPTY_U16,
        fspec_run_variable: TEST_EMPTY_BOOL,
        item_field_offset: TEST_ITEM_FIELD_OFFSET,
        item_field_len: TEST_ITEM_FIELD_LEN,
        field_id: TEST_FIELD_IDS,
        field_bit_offset: TEST_FIELD_BIT_OFFSETS,
        field_bit_len: TEST_FIELD_BIT_LENS,
        selector_binding_aliases,
        selector_item_tokens: TEST_SELECTOR_ITEM_TOKENS,
        selector_item_descriptions,
        selector_field_tokens: TEST_SELECTOR_FIELD_TOKENS,
        selector_field_paths,
        selector_entry_item_index: TEST_SELECTOR_ENTRY_ITEM_INDEX,
        selector_entry_item_tokens: TEST_SELECTOR_ENTRY_ITEM_TOKENS,
        selector_entry_field_tokens: TEST_SELECTOR_ENTRY_FIELD_TOKENS,
        selector_entry_paths: selector_field_paths,
        selector_entry_descriptions,
        selector_entry_runtime_field_ids: TEST_SELECTOR_ENTRY_RUNTIME_FIELD_IDS,
        selector_entry_encoding: TEST_SELECTOR_ENTRY_ENCODING,
        selector_entry_signedness: TEST_SELECTOR_ENTRY_SIGNEDNESS,
        selector_entry_units: TEST_SELECTOR_ENTRY_UNITS,
        selector_entry_scales: TEST_SELECTOR_ENTRY_SCALES,
        selector_entry_constraints: TEST_SELECTOR_ENTRY_CONSTRAINTS,
        selector_entry_bit_len_hint: TEST_SELECTOR_ENTRY_BIT_LEN_HINT,
        selector_project_element_bits: noop_selector_project_element_bits,
        selector_entry_repetitive: TEST_SELECTOR_ENTRY_REPETITIVE,
        decode_variable_item_boundary: noop_variable_item_boundary,
        nested_couplings: TEST_EMPTY_COUPLINGS,
        uap_cases: TEST_EMPTY_UAP_CASES,
        uap_selector: None,
    }
}

static MALFORMED_DESCRIPTOR_MISSING_ALIASES: RuntimeSpecDescriptor = malformed_test_descriptor(
    TEST_SELECTOR_BINDING_ALIASES_EMPTY,
    TEST_SELECTOR_ITEM_DESCRIPTIONS,
    TEST_SELECTOR_FIELD_PATHS_VALID,
    TEST_SELECTOR_ENTRY_DESCRIPTIONS,
);
static MALFORMED_DESCRIPTOR_INVALID_FIELD_PATH: RuntimeSpecDescriptor = malformed_test_descriptor(
    TEST_SELECTOR_BINDING_ALIASES_VALID,
    TEST_SELECTOR_ITEM_DESCRIPTIONS,
    TEST_SELECTOR_FIELD_PATHS_INVALID_ITEM,
    TEST_SELECTOR_ENTRY_DESCRIPTIONS,
);
static VALID_DESCRIPTOR_CUSTOM_ALIAS: RuntimeSpecDescriptor = malformed_test_descriptor(
    TEST_SELECTOR_BINDING_ALIASES_WITH_CUSTOM_ALIAS,
    TEST_SELECTOR_ITEM_DESCRIPTIONS,
    TEST_SELECTOR_FIELD_PATHS_VALID,
    TEST_SELECTOR_ENTRY_DESCRIPTIONS,
);
static MALFORMED_DESCRIPTOR_ITEM_DESCRIPTION_LEN_MISMATCH: RuntimeSpecDescriptor =
    malformed_test_descriptor(
        TEST_SELECTOR_BINDING_ALIASES_VALID,
        TEST_SELECTOR_ITEM_DESCRIPTIONS_EMPTY,
        TEST_SELECTOR_FIELD_PATHS_VALID,
        TEST_SELECTOR_ENTRY_DESCRIPTIONS,
    );
static MALFORMED_DESCRIPTOR_ENTRY_DESCRIPTION_LEN_MISMATCH: RuntimeSpecDescriptor =
    malformed_test_descriptor(
        TEST_SELECTOR_BINDING_ALIASES_VALID,
        TEST_SELECTOR_ITEM_DESCRIPTIONS,
        TEST_SELECTOR_FIELD_PATHS_VALID,
        TEST_SELECTOR_ENTRY_DESCRIPTIONS_EMPTY,
    );
static VALID_DESCRIPTOR_TRIMMED_DESCRIPTION_NONE: RuntimeSpecDescriptor = malformed_test_descriptor(
    TEST_SELECTOR_BINDING_ALIASES_VALID,
    TEST_SELECTOR_ITEM_DESCRIPTIONS_WHITESPACE,
    TEST_SELECTOR_FIELD_PATHS_VALID,
    TEST_SELECTOR_ENTRY_DESCRIPTIONS_WHITESPACE,
);
static VALID_DESCRIPTOR_TRIMMED_DESCRIPTION_SOME: RuntimeSpecDescriptor = malformed_test_descriptor(
    TEST_SELECTOR_BINDING_ALIASES_VALID,
    TEST_SELECTOR_ITEM_DESCRIPTIONS_TRIMMED,
    TEST_SELECTOR_FIELD_PATHS_VALID,
    TEST_SELECTOR_ENTRY_DESCRIPTIONS_TRIMMED,
);

static MALFORMED_REGISTRY_MISSING_ALIASES: GeneratedRegistry = GeneratedRegistry {
    descriptors: &[MALFORMED_DESCRIPTOR_MISSING_ALIASES],
    fingerprint_sha256: [0; 32],
    table_format_version: 1,
    source_ref: "unit-test malformed missing aliases",
};
static MALFORMED_REGISTRY_INVALID_FIELD_PATH: GeneratedRegistry = GeneratedRegistry {
    descriptors: &[MALFORMED_DESCRIPTOR_INVALID_FIELD_PATH],
    fingerprint_sha256: [0; 32],
    table_format_version: 1,
    source_ref: "unit-test malformed invalid field path",
};
static MALFORMED_REGISTRY_ITEM_DESCRIPTION_LEN_MISMATCH: GeneratedRegistry = GeneratedRegistry {
    descriptors: &[MALFORMED_DESCRIPTOR_ITEM_DESCRIPTION_LEN_MISMATCH],
    fingerprint_sha256: [0; 32],
    table_format_version: 1,
    source_ref: "unit-test malformed item description len mismatch",
};
static MALFORMED_REGISTRY_ENTRY_DESCRIPTION_LEN_MISMATCH: GeneratedRegistry = GeneratedRegistry {
    descriptors: &[MALFORMED_DESCRIPTOR_ENTRY_DESCRIPTION_LEN_MISMATCH],
    fingerprint_sha256: [0; 32],
    table_format_version: 1,
    source_ref: "unit-test malformed entry description len mismatch",
};
static VALID_REGISTRY_CUSTOM_ALIAS: GeneratedRegistry = GeneratedRegistry {
    descriptors: &[VALID_DESCRIPTOR_CUSTOM_ALIAS],
    fingerprint_sha256: [0; 32],
    table_format_version: 1,
    source_ref: "unit-test valid custom alias",
};
static VALID_REGISTRY_TRIMMED_DESCRIPTION_NONE: GeneratedRegistry = GeneratedRegistry {
    descriptors: &[VALID_DESCRIPTOR_TRIMMED_DESCRIPTION_NONE],
    fingerprint_sha256: [0; 32],
    table_format_version: 1,
    source_ref: "unit-test valid trimmed descriptions none",
};
static VALID_REGISTRY_TRIMMED_DESCRIPTION_SOME: GeneratedRegistry = GeneratedRegistry {
    descriptors: &[VALID_DESCRIPTOR_TRIMMED_DESCRIPTION_SOME],
    fingerprint_sha256: [0; 32],
    table_format_version: 1,
    source_ref: "unit-test valid trimmed descriptions some",
};

fn noop_variable_item_boundary(
    _item_idx: u16,
    _payload: &[u8],
    _cursor: &mut usize,
) -> Result<(), BoundaryError> {
    Ok(())
}

fn noop_selector_project_element_bits<'a>(
    _selector_idx: u16,
    _frn_to_raw_item: &'a [Option<&'a [u8]>],
    _element_idx: u32,
) -> Option<SelectorBitSlice<'a>> {
    None
}

fn sample_binding_with_fields(registry: &MetaRegistry) -> BindingRef {
    registry
        .bindings()
        .iter()
        .copied()
        .find(|binding| {
            let items = registry.items(*binding).unwrap_or(&[]);
            let fields = registry.fields(*binding).unwrap_or(&[]);
            !items.is_empty() && !fields.is_empty()
        })
        .expect("expected at least one binding with fields")
}

fn descriptor_for_binding(binding_meta: &BindingMeta) -> &'static RuntimeSpecDescriptor {
    REGISTRY
        .descriptors
        .iter()
        .find(|descriptor| descriptor.key == binding_meta.key)
        .expect("descriptor for binding should exist")
}

fn frn_for_item_index(descriptor: &RuntimeSpecDescriptor, item_idx: u16) -> Option<u16> {
    for (frn_idx, mapped_item_idx) in descriptor.frn_to_item.iter().copied().enumerate() {
        if frn_idx == 0 || mapped_item_idx != item_idx {
            continue;
        }
        if let Ok(frn) = u16::try_from(frn_idx) {
            return Some(frn);
        }
    }
    for (run_idx, mapped_item_idx) in descriptor.fspec_run_item_index.iter().copied().enumerate() {
        if mapped_item_idx != item_idx {
            continue;
        }
        if let Some(frn) = descriptor.fspec_run_frn.get(run_idx).copied() {
            return Some(frn);
        }
    }
    None
}

fn sample_binding_with_fields_for_profile(
    registry: &MetaRegistry,
    profile: ProfileId,
) -> BindingRef {
    registry
        .bindings()
        .iter()
        .copied()
        .find(|binding| {
            let Some(binding_meta) = registry.binding_meta(*binding) else {
                return false;
            };
            if binding_meta.key.profile != profile {
                return false;
            }
            let fields = registry.fields(*binding).unwrap_or(&[]);
            !fields.is_empty()
        })
        .expect("expected at least one binding with fields for profile")
}

fn two_distinct_bindings_with_fields(registry: &MetaRegistry) -> (BindingRef, BindingRef) {
    let bindings: Vec<BindingRef> = registry
        .bindings()
        .iter()
        .copied()
        .filter(|binding| {
            let fields = registry.fields(*binding).unwrap_or(&[]);
            !fields.is_empty()
        })
        .take(2)
        .collect();
    assert!(
        bindings.len() == 2,
        "expected at least two bindings with fields"
    );
    (bindings[0], bindings[1])
}

fn binding_for_key(registry: &MetaRegistry, key: SpecKey) -> BindingRef {
    try_binding_for_key(registry, key).expect("expected binding for requested key")
}

fn try_binding_for_key(registry: &MetaRegistry, key: SpecKey) -> Option<BindingRef> {
    registry.bindings().iter().copied().find(|binding| {
        registry
            .binding_meta(*binding)
            .is_some_and(|meta| meta.key == key)
    })
}

fn binding_with_ambiguous_canonical_token(registry: &MetaRegistry) -> BindingRef {
    registry
        .bindings()
        .iter()
        .copied()
        .find(|binding| {
            let Some(binding_meta) = registry.binding_meta(*binding) else {
                return false;
            };
            matches!(
                registry.resolve_binding_token(&binding_meta.canonical_token),
                Err(SelectorError::AmbiguousSelector { .. })
            )
        })
        .expect("expected at least one binding with an ambiguous canonical token")
}

fn find_profile_namespace_collision_case(
    registry: &MetaRegistry,
) -> (BindingRef, String, BindingRef, String, u32) {
    let cat_bindings: Vec<BindingRef> = registry
        .bindings()
        .iter()
        .copied()
        .filter(|binding| {
            registry
                .binding_meta(*binding)
                .is_some_and(|meta| meta.key.profile == ProfileId::Cat)
        })
        .collect();
    let ref_bindings: Vec<BindingRef> = registry
        .bindings()
        .iter()
        .copied()
        .filter(|binding| {
            registry
                .binding_meta(*binding)
                .is_some_and(|meta| meta.key.profile == ProfileId::Ref)
        })
        .collect();

    for cat_binding in cat_bindings {
        let Some(cat_fields) = registry.fields(cat_binding) else {
            continue;
        };
        for ref_binding in &ref_bindings {
            let Some(ref_fields) = registry.fields(*ref_binding) else {
                continue;
            };
            for cat_field in cat_fields.iter().filter(|field| field.has_runtime_field) {
                if let Some(ref_field) = ref_fields.iter().find(|ref_field| {
                    ref_field.has_runtime_field
                        && ref_field.generated_field_id == cat_field.generated_field_id
                }) {
                    let cat_selector =
                        format!("{}/{}", cat_field.item_token, cat_field.field_token);
                    let ref_selector =
                        format!("{}/{}", ref_field.item_token, ref_field.field_token);
                    return (
                        cat_binding,
                        cat_selector,
                        *ref_binding,
                        ref_selector,
                        cat_field.generated_field_id,
                    );
                }
            }
        }
    }

    panic!("expected at least one CAT/REF generated_field_id collision")
}

fn binding_with_min_fields(registry: &MetaRegistry, min_fields: usize) -> BindingRef {
    registry
        .bindings()
        .iter()
        .copied()
        .find(|binding| {
            let fields = registry.fields(*binding).unwrap_or(&[]);
            fields
                .iter()
                .filter(|field| field.has_runtime_field)
                .count()
                >= min_fields
        })
        .expect("expected binding with enough fields")
}

fn binding_with_min_fields_for_profile(
    registry: &MetaRegistry,
    profile: ProfileId,
    min_fields: usize,
) -> BindingRef {
    registry
        .bindings()
        .iter()
        .copied()
        .find(|binding| {
            let Some(binding_meta) = registry.binding_meta(*binding) else {
                return false;
            };
            if binding_meta.key.profile != profile {
                return false;
            }
            let fields = registry.fields(*binding).unwrap_or(&[]);
            fields
                .iter()
                .filter(|field| field.has_runtime_field)
                .count()
                >= min_fields
        })
        .expect("expected binding with enough fields for profile")
}

fn first_field_matching(
    registry: &MetaRegistry,
    binding: BindingRef,
    mut predicate: impl FnMut(&FieldMeta) -> bool,
) -> FieldMeta {
    registry
        .fields(binding)
        .expect("fields")
        .iter()
        .find(|field| predicate(field))
        .expect("expected matching field")
        .clone()
}

fn binding_with_self_named_field(registry: &MetaRegistry) -> (BindingRef, FieldMeta) {
    for binding in registry.bindings().iter().copied() {
        let Some(fields) = registry.fields(binding) else {
            continue;
        };
        if let Some(field) = fields
            .iter()
            .find(|field| field.has_runtime_field && field.item_token == field.field_token)
            .cloned()
        {
            return (binding, field);
        }
    }
    panic!("expected at least one binding with self-named field token");
}

fn runtime_registry() -> RuntimeRegistry<'static> {
    RuntimeRegistry::new(&REGISTRY)
}

fn cat048_decode_binding_with_ref() -> Binding {
    Binding::new(48, Edition::new(1, 32)).with_ref_edition(Edition::new(1, 13))
}

fn fixed_block_one_record() -> Vec<u8> {
    vec![48, 0, 9, 0xC0, 0xAA, 0xBB, 0x01, 0x02, 0x03]
}

fn fixed_block_one_record_truncated_item() -> Vec<u8> {
    vec![48, 0, 8, 0xC0, 0xAA, 0xBB, 0x01, 0x02]
}

fn cat048_block_with_i250_single_element(payload56: u64, register_byte: u8) -> Vec<u8> {
    assert!(payload56 <= ((1_u64 << 56) - 1));
    let payload_bytes = payload56.to_be_bytes();
    vec![
        48,
        0,
        14,
        0x01,
        0x20,
        0x01,
        payload_bytes[1],
        payload_bytes[2],
        payload_bytes[3],
        payload_bytes[4],
        payload_bytes[5],
        payload_bytes[6],
        payload_bytes[7],
        register_byte,
    ]
}

fn cat_re_block_with_cat_field_1_and_ref_err_payload() -> Vec<u8> {
    vec![
        48, 0, 14, 0x09, 0x01, 0x01, 0x02, 0xAA, 0xBB, 0x05, 0x08, 0xDE, 0xAD, 0xBE,
    ]
}

fn cat_re_block_with_ref_err_records(records: &[[u8; 3]]) -> Vec<u8> {
    let binding = Binding::new(48, Edition::new(1, 32));
    let runtime = runtime_registry();
    let bound = runtime.encoder(binding).expect("bind CAT048 encoder");
    let mut re_raw = Vec::with_capacity(1 + records.len().saturating_mul(4));
    re_raw.push(u8::try_from(1 + records.len() * 4).expect("RE raw length should fit u8"));
    for record in records {
        re_raw.push(0x08);
        re_raw.extend_from_slice(record);
    }

    let mut builder = RawRecordBuilder::new(binding);
    builder
        .set_item_raw(28, re_raw)
        .expect("CAT048 RE raw should be accepted");
    bound
        .encode_block_slots(&[builder.build_slots()])
        .expect("CAT048 RE payload should encode")
}

fn cat_re_block_with_invalid_nested_fspec() -> Vec<u8> {
    static INVALID_BLOCK: OnceLock<Vec<u8>> = OnceLock::new();
    INVALID_BLOCK
        .get_or_init(|| {
            let runtime = runtime_registry();
            let bound = runtime
                .decoder_with_options(
                    Binding::new(48, Edition::new(1, 32)),
                    CodecOptions::default()
                        .with_invalid_fspec_policy(InvalidFspecPolicy::IgnoreInvalidInNested),
                )
                .expect("lenient nested decode binding should succeed");

            for fspec_byte in 0u8..=u8::MAX {
                if fspec_byte == 0x08 {
                    continue;
                }
                let mut block = vec![
                    48, 0, 12, 0x01, 0x01, 0x01, 0x02, 0x05, 0x08, 0xDE, 0xAD, 0xBE,
                ];
                block[8] = fspec_byte;
                if let Ok((_view, report)) = bound.decode_view_block_with_report(&block)
                    && report.suppressed_nested_invalid_fspec() > 0
                {
                    return block;
                }
            }

            panic!("failed to find nested FSPEC byte that triggers invalid-FSPEC suppression")
        })
        .clone()
}

fn external_sample_data_dir() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("RUSTERIX_SAMPLE_DATA_DIR") {
        return Some(PathBuf::from(path));
    }
    None
}

fn load_external_sample(stem: &str) -> Option<Vec<u8>> {
    let file = external_sample_data_dir()?.join(format!("{stem}.bin"));
    fs::read(file).ok()
}

fn exact_data_block_at(bytes: &[u8], offset: usize) -> Option<&[u8]> {
    let header = bytes.get(offset..offset.checked_add(DATA_BLOCK_HEADER_LEN)?)?;
    let block_len = usize::from(u16::from_be_bytes([header[1], header[2]]));
    if block_len < DATA_BLOCK_HEADER_LEN {
        return None;
    }
    bytes.get(offset..offset.checked_add(block_len)?)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CapturedValue {
    record_idx: usize,
    rule_idx: usize,
    selector: String,
    target: String,
    bit_offset: u16,
    bit_len: u16,
    packed: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
struct CapturedTypedValue {
    record_idx: usize,
    rule_idx: usize,
    selector: String,
    target: String,
    value: FieldValue,
}

#[derive(Default)]
struct CollectingSink {
    values: Vec<CapturedValue>,
    skips: Vec<(usize, usize, String, String, SkipReason)>,
    starts: Vec<usize>,
    ends: Vec<usize>,
}

impl OutputSink for CollectingSink {
    fn on_record_start(&mut self, record_idx: usize) -> Result<(), ApplyError> {
        self.starts.push(record_idx);
        Ok(())
    }

    fn on_value(
        &mut self,
        record_idx: usize,
        rule_idx: usize,
        selector: &str,
        target: &str,
        bits: rusterix_runtime::BitSliceView<'_>,
    ) -> Result<(), ApplyError> {
        self.values.push(CapturedValue {
            record_idx,
            rule_idx,
            selector: selector.to_owned(),
            target: target.to_owned(),
            bit_offset: bits.bit_offset(),
            bit_len: bits.bit_len(),
            packed: pack_bits_for_assert(bits),
        });
        Ok(())
    }

    fn on_record_end(&mut self, record_idx: usize) -> Result<(), ApplyError> {
        self.ends.push(record_idx);
        Ok(())
    }

    fn on_rule_skip(&mut self, diag: &RuleSkipDiagnostic<'_>) {
        self.skips.push((
            diag.record_idx,
            diag.rule_idx,
            diag.selector.to_owned(),
            diag.target.to_owned(),
            diag.reason,
        ));
    }
}

#[derive(Default)]
struct CollectingTypedSink {
    values: Vec<CapturedTypedValue>,
    skips: Vec<(usize, usize, String, String, SkipReason)>,
    starts: Vec<usize>,
    ends: Vec<usize>,
}

impl TypedOutputSink for CollectingTypedSink {
    fn on_record_start(&mut self, record_idx: usize) -> Result<(), ApplyError> {
        self.starts.push(record_idx);
        Ok(())
    }

    fn on_typed_value(
        &mut self,
        record_idx: usize,
        rule_idx: usize,
        selector: &str,
        target: &str,
        value: &FieldValue,
    ) -> Result<(), ApplyError> {
        self.values.push(CapturedTypedValue {
            record_idx,
            rule_idx,
            selector: selector.to_owned(),
            target: target.to_owned(),
            value: value.clone(),
        });
        Ok(())
    }

    fn on_record_end(&mut self, record_idx: usize) -> Result<(), ApplyError> {
        self.ends.push(record_idx);
        Ok(())
    }

    fn on_rule_skip(&mut self, diag: &RuleSkipDiagnostic<'_>) {
        self.skips.push((
            diag.record_idx,
            diag.rule_idx,
            diag.selector.to_owned(),
            diag.target.to_owned(),
            diag.reason,
        ));
    }
}

// Test-only bit helpers for assertions and sink fixtures.
// These helpers are not canonical conversion logic for production code.
fn bit_is_set_for_assert(bits: rusterix_runtime::BitSliceView<'_>, rel_bit_idx: usize) -> bool {
    let absolute_bit_idx = usize::from(bits.bit_offset()) + rel_bit_idx;
    let byte_idx = absolute_bit_idx / 8;
    let bit_idx_in_byte = absolute_bit_idx % 8;
    let Some(&byte) = bits.bytes().get(byte_idx) else {
        return false;
    };
    ((byte >> (7 - bit_idx_in_byte)) & 1) == 1
}

fn pack_bits_for_assert(bits: rusterix_runtime::BitSliceView<'_>) -> Vec<u8> {
    let bit_len = usize::from(bits.bit_len());
    if bit_len == 0 {
        return Vec::new();
    }
    let mut packed = vec![0u8; bit_len.div_ceil(8)];
    for bit_idx in 0..bit_len {
        if !bit_is_set_for_assert(bits, bit_idx) {
            continue;
        }
        let out_byte = bit_idx / 8;
        let out_bit = bit_idx % 8;
        packed[out_byte] |= 1 << (7 - out_bit);
    }
    packed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SemanticKind {
    Unsigned,
    Hex,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SemanticValue {
    Unsigned(u64),
    Hex(String),
}

#[derive(Default)]
struct ImporterSemanticSink {
    target_kinds: BTreeMap<String, SemanticKind>,
    records: BTreeMap<usize, BTreeMap<String, SemanticValue>>,
}

impl ImporterSemanticSink {
    fn with_target_kinds(target_kinds: &[(&str, SemanticKind)]) -> Self {
        let mut kinds = BTreeMap::new();
        for (target, kind) in target_kinds {
            kinds.insert((*target).to_owned(), *kind);
        }
        Self {
            target_kinds: kinds,
            records: BTreeMap::new(),
        }
    }

    fn record(&self, record_idx: usize) -> Option<&BTreeMap<String, SemanticValue>> {
        self.records.get(&record_idx)
    }
}

impl OutputSink for ImporterSemanticSink {
    fn on_value(
        &mut self,
        record_idx: usize,
        _rule_idx: usize,
        _selector: &str,
        target: &str,
        bits: rusterix_runtime::BitSliceView<'_>,
    ) -> Result<(), ApplyError> {
        let Some(kind) = self.target_kinds.get(target).copied() else {
            return Err(ApplyError::sink(
                "missing importer semantic mapping for target",
            ));
        };
        let value = match kind {
            SemanticKind::Unsigned => SemanticValue::Unsigned(bits_to_u64_for_importer(bits)?),
            SemanticKind::Hex => SemanticValue::Hex(bits_to_hex_for_importer(bits)),
        };
        self.records
            .entry(record_idx)
            .or_default()
            .insert(target.to_owned(), value);
        Ok(())
    }
}

// Example importer-stage conversions for tests only.
fn bits_to_u64_for_importer(bits: rusterix_runtime::BitSliceView<'_>) -> Result<u64, ApplyError> {
    let bit_len = usize::from(bits.bit_len());
    if bit_len > 64 {
        return Err(ApplyError::sink(
            "importer numeric conversion only supports up to 64 bits",
        ));
    }
    let mut value = 0u64;
    for bit_idx in 0..bit_len {
        value <<= 1;
        if bit_is_set_for_assert(bits, bit_idx) {
            value |= 1;
        }
    }
    Ok(value)
}

// Example importer-stage conversions for tests only.
fn bits_to_hex_for_importer(bits: rusterix_runtime::BitSliceView<'_>) -> String {
    let packed = pack_bits_for_assert(bits);
    let mut text = String::with_capacity(packed.len() * 2);
    for byte in packed {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        text.push(HEX[(byte >> 4) as usize] as char);
        text.push(HEX[(byte & 0x0F) as usize] as char);
    }
    text
}

#[test]
fn meta_registry_index_is_deterministic() {
    let first = MetaRegistry::from_generated(&REGISTRY).expect("first index build should work");
    let second = MetaRegistry::from_generated(&REGISTRY).expect("second index build should work");

    assert_eq!(first.bindings(), second.bindings());

    for binding in first.bindings() {
        assert_eq!(first.binding_meta(*binding), second.binding_meta(*binding));
        assert_eq!(first.items(*binding), second.items(*binding));
        assert_eq!(first.fields(*binding), second.fields(*binding));
    }
}

#[test]
fn meta_registry_rejects_malformed_descriptors_without_panicking() {
    let missing_aliases =
        panic::catch_unwind(|| MetaRegistry::from_generated(&MALFORMED_REGISTRY_MISSING_ALIASES))
            .expect("from_generated must not panic for missing aliases")
            .expect_err("missing aliases must fail");
    match missing_aliases {
        MetaError::InvalidDescriptor { reason, .. } => {
            assert_eq!(reason, "selector binding aliases are missing");
        }
        other => panic!("expected InvalidDescriptor, got {other:?}"),
    }

    let invalid_path = panic::catch_unwind(|| {
        MetaRegistry::from_generated(&MALFORMED_REGISTRY_INVALID_FIELD_PATH)
    })
    .expect("from_generated must not panic for invalid field path")
    .expect_err("invalid field path must fail");
    match invalid_path {
        MetaError::InvalidDescriptor { reason, .. } => {
            assert_eq!(
                reason,
                "selector entry field path does not match item token"
            );
        }
        other => panic!("expected InvalidDescriptor, got {other:?}"),
    }

    let item_description_len_mismatch = panic::catch_unwind(|| {
        MetaRegistry::from_generated(&MALFORMED_REGISTRY_ITEM_DESCRIPTION_LEN_MISMATCH)
    })
    .expect("from_generated must not panic for item description len mismatch")
    .expect_err("item description len mismatch must fail");
    match item_description_len_mismatch {
        MetaError::InvalidDescriptor { reason, .. } => {
            assert_eq!(reason, "selector item description length mismatch");
        }
        other => panic!("expected InvalidDescriptor, got {other:?}"),
    }

    let entry_description_len_mismatch = panic::catch_unwind(|| {
        MetaRegistry::from_generated(&MALFORMED_REGISTRY_ENTRY_DESCRIPTION_LEN_MISMATCH)
    })
    .expect("from_generated must not panic for entry description len mismatch")
    .expect_err("entry description len mismatch must fail");
    match entry_description_len_mismatch {
        MetaError::InvalidDescriptor { reason, .. } => {
            assert_eq!(reason, "selector entry metadata length mismatch");
        }
        other => panic!("expected InvalidDescriptor, got {other:?}"),
    }
}

#[test]
fn meta_registry_trims_and_normalizes_selector_descriptions() {
    let none_registry = MetaRegistry::from_generated(&VALID_REGISTRY_TRIMMED_DESCRIPTION_NONE)
        .expect("index build");
    let none_binding = none_registry.bindings()[0];
    let none_item = &none_registry.items(none_binding).expect("items")[0];
    let none_field = &none_registry.fields(none_binding).expect("fields")[0];
    assert_eq!(none_item.description, None);
    assert_eq!(none_field.description, None);

    let some_registry = MetaRegistry::from_generated(&VALID_REGISTRY_TRIMMED_DESCRIPTION_SOME)
        .expect("index build");
    let some_binding = some_registry.bindings()[0];
    let some_item = &some_registry.items(some_binding).expect("items")[0];
    let some_field = &some_registry.fields(some_binding).expect("fields")[0];
    assert_eq!(some_item.description.as_deref(), Some("Item Description"));
    assert_eq!(some_field.description.as_deref(), Some("Field Description"));
}

#[test]
fn selector_path_parser_canonicalizes_absolute_and_relative_paths() {
    let absolute = SelectorPath::parse(" cat048 / i040 / rho ").expect("absolute parse");
    assert_eq!(absolute.binding.as_deref(), Some("CAT048"));
    assert_eq!(absolute.item, "I040");
    assert_eq!(absolute.fields, vec!["RHO".to_owned()]);
    assert_eq!(absolute.canonical(), "CAT048/I040/RHO");

    let absolute_nested =
        SelectorPath::parse(" cat048 / i040 / section / rho ").expect("absolute nested parse");
    assert_eq!(absolute_nested.binding.as_deref(), Some("CAT048"));
    assert_eq!(absolute_nested.item, "I040");
    assert_eq!(
        absolute_nested.fields,
        vec!["SECTION".to_owned(), "RHO".to_owned()]
    );
    assert_eq!(absolute_nested.canonical(), "CAT048/I040/SECTION/RHO");

    let relative = SelectorPath::parse(" i010 / sac ").expect("relative parse");
    assert_eq!(relative.binding, None);
    assert_eq!(relative.item, "I010");
    assert_eq!(relative.fields, vec!["SAC".to_owned()]);
    assert_eq!(relative.canonical(), "I010/SAC");

    let relative_nested =
        SelectorPath::parse(" i040 / section / rho ").expect("relative nested parse");
    assert_eq!(relative_nested.binding, None);
    assert_eq!(relative_nested.item, "I040");
    assert_eq!(
        relative_nested.fields,
        vec!["SECTION".to_owned(), "RHO".to_owned()]
    );
    assert_eq!(relative_nested.canonical(), "I040/SECTION/RHO");
    assert_eq!(relative_nested.field_token(), "SECTION/RHO");
}

#[test]
fn selector_path_parser_rejects_malformed_paths() {
    let err = SelectorPath::parse("CAT048").expect_err("single-segment path must fail");
    assert!(matches!(err, SelectorError::ParseError { .. }));

    let err =
        SelectorPath::parse("CAT048//I040/RHO").expect_err("double slash empty segment must fail");
    assert!(matches!(err, SelectorError::ParseError { .. }));
}

#[test]
fn selector_plan_public_paths_return_errors_without_panicking_on_malformed_input() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let binding = sample_binding_with_fields(&registry);
    let malformed_selectors = [
        "",
        "CAT048",
        "CAT048//I040/RHO",
        "CAT048/I040/RHO$",
        " / / ",
    ];

    for selector in malformed_selectors {
        let parsed = panic::catch_unwind(|| SelectorCompiler::parse(selector))
            .expect("parse must not panic");
        assert!(
            parsed.is_err(),
            "malformed selector should fail parse: '{}'",
            selector
        );

        let compiled =
            panic::catch_unwind(AssertUnwindSafe(|| compiler.compile_str(binding, selector)))
                .expect("compile_str must not panic");
        assert!(
            compiled.is_err(),
            "malformed selector should fail compile_str: '{}'",
            selector
        );

        let plan_compile = panic::catch_unwind(AssertUnwindSafe(|| {
            CompiledExtractionPlan::compile(
                &compiler,
                binding,
                &[RuleSpec {
                    selector: selector.to_owned(),
                    target: "dest/raw".to_owned(),
                }],
            )
        }))
        .expect("plan compile must not panic");
        assert!(
            plan_compile.is_err(),
            "malformed selector should fail plan compile: '{}'",
            selector
        );
    }
}

#[test]
fn binding_lookup_reports_unknown_and_ambiguous_tokens() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");

    let unknown = registry
        .resolve_binding_token("CAT999")
        .expect_err("unknown binding token must fail");
    assert!(matches!(unknown, SelectorError::UnknownBinding { .. }));

    // CAT048 appears in multiple editions and is intentionally ambiguous without version.
    let ambiguous = registry
        .resolve_binding_token("CAT048")
        .expect_err("unqualified CAT048 should be ambiguous");
    match ambiguous {
        SelectorError::AmbiguousSelector { matches, .. } => {
            assert!(matches.len() > 1);
        }
        other => panic!("expected AmbiguousSelector, got {other:?}"),
    }

    let binding = registry.bindings()[0];
    let qualified = registry
        .binding_meta(binding)
        .expect("binding meta")
        .qualified_token
        .clone();
    let resolved = registry
        .resolve_binding_token(&qualified)
        .expect("qualified token must resolve");
    assert_eq!(resolved, binding);

    let binding_meta = registry.binding_meta(binding).expect("binding meta");
    let runtime_binding = Binding::new(
        binding_meta.key.category,
        Edition::new(
            binding_meta.key.edition_major,
            binding_meta.key.edition_minor,
        ),
    );
    let resolved_from_runtime = registry
        .resolve_binding(runtime_binding)
        .expect("runtime binding must resolve");
    assert_eq!(resolved_from_runtime, binding);

    let resolved_with_ref_override = registry
        .resolve_binding(runtime_binding.with_ref_edition(Edition::new(1, 13)))
        .expect("runtime binding with REF override must resolve CAT binding");
    assert_eq!(resolved_with_ref_override, binding);
}

#[test]
fn field_lookup_reports_unknown_item_and_field() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let binding = sample_binding_with_fields(&registry);

    let known_item = registry.items(binding).expect("items")[0].token.clone();
    let known_field = registry
        .fields(binding)
        .expect("fields")
        .iter()
        .find(|field| field.item_token == known_item)
        .expect("field on first item")
        .field_token
        .clone();

    let resolved = registry
        .resolve_field_token(binding, &known_item, &known_field)
        .expect("known item/field must resolve");
    assert_eq!(resolved.item_token, known_item);
    assert_eq!(resolved.field_token, known_field);

    let unknown_item = registry
        .resolve_field_token(binding, "I999", &known_field)
        .expect_err("unknown item must fail");
    assert!(matches!(unknown_item, SelectorError::UnknownItem { .. }));

    let unknown_field = registry
        .resolve_field_token(binding, &known_item, "UNKNOWN")
        .expect_err("unknown field must fail");
    assert!(matches!(unknown_field, SelectorError::UnknownField { .. }));
}

#[test]
fn selector_resolution_for_binding_uses_parser_normalized_tokens() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let binding = sample_binding_with_fields(&registry);
    let field = registry
        .fields(binding)
        .expect("fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("field");
    let selector_text = format!(
        " {}/{} ",
        field.item_token.to_ascii_lowercase(),
        field.field_token.to_ascii_lowercase()
    );
    let selector = SelectorPath::parse(&selector_text).expect("selector parse");
    let resolved = registry
        .resolve_selector_for_binding(binding, &selector)
        .expect("selector resolve");
    assert_eq!(resolved.canonical_path, field.canonical_path);
}

#[test]
fn selector_resolution_supports_non_cat_binding_alias_absolute_path() {
    let registry = MetaRegistry::from_generated(&VALID_REGISTRY_CUSTOM_ALIAS).expect("index build");
    let binding = registry.bindings()[0];
    let selector = SelectorPath::parse(" alias / i001 / val ").expect("selector parse");
    assert_eq!(selector.binding, None);
    assert_eq!(selector.item, "ALIAS");
    assert_eq!(selector.fields, vec!["I001".to_owned(), "VAL".to_owned()]);

    let resolved = registry
        .resolve_selector_for_binding(binding, &selector)
        .expect("custom binding alias should resolve as absolute path");
    assert_eq!(resolved.item_token, "I001");
    assert_eq!(resolved.field_token, "VAL");
    assert_eq!(resolved.canonical_path, "I001/VAL");

    let compiler = SelectorCompiler::new(&registry);
    let compiled = compiler
        .compile_str(binding, "alias/i001/val")
        .expect("compile_str should resolve custom binding alias");
    assert_eq!(compiled.generated_field_id, 1);
    assert_eq!(compiled.runtime_field_id, 1);
}

#[test]
fn absolute_selector_rejects_binding_mismatch() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let (selector_binding, requested_binding) = two_distinct_bindings_with_fields(&registry);
    let field = &registry.fields(requested_binding).expect("fields")[0];
    let selector_binding_token = registry
        .binding_meta(selector_binding)
        .expect("selector binding meta")
        .qualified_token
        .clone();
    let selector_text = format!(
        "{}/{}/{}",
        selector_binding_token, field.item_token, field.field_token
    );
    let selector = SelectorPath::parse(&selector_text).expect("selector parse");
    let err = registry
        .resolve_selector_for_binding(requested_binding, &selector)
        .expect_err("absolute selector binding mismatch must fail");
    match err {
        SelectorError::BindingMismatch {
            expected,
            selector,
            selector_token,
        } => {
            assert_eq!(expected, requested_binding);
            assert_eq!(selector, selector_binding);
            assert_eq!(selector_token, selector_binding_token);
        }
        other => panic!("expected BindingMismatch, got {other:?}"),
    }
}

#[test]
fn runtime_field_ids_follow_runtime_profile_namespacing() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");

    let cat_binding = sample_binding_with_fields_for_profile(&registry, ProfileId::Cat);
    for field in registry
        .fields(cat_binding)
        .expect("cat fields")
        .iter()
        .filter(|field| field.has_runtime_field)
    {
        assert_eq!(field.runtime_field_id, field.generated_field_id);
        assert_eq!(
            field.runtime_field_id & rusterix_core::REF_RUNTIME_FIELD_ID_NAMESPACE_BIT,
            0
        );
    }

    let ref_binding = sample_binding_with_fields_for_profile(&registry, ProfileId::Ref);
    for field in registry
        .fields(ref_binding)
        .expect("ref fields")
        .iter()
        .filter(|field| field.has_runtime_field)
    {
        assert_eq!(
            field.runtime_field_id,
            field.generated_field_id | rusterix_core::REF_RUNTIME_FIELD_ID_NAMESPACE_BIT
        );
        assert_eq!(
            field.runtime_field_id & rusterix_core::REF_RUNTIME_FIELD_ID_NAMESPACE_BIT,
            rusterix_core::REF_RUNTIME_FIELD_ID_NAMESPACE_BIT
        );
    }
}

#[test]
fn metadata_index_uses_generated_selector_tables() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let binding = sample_binding_with_fields(&registry);
    let binding_meta = registry.binding_meta(binding).expect("binding meta");
    let descriptor = descriptor_for_binding(binding_meta);

    let first_item = registry.items(binding).expect("items")[0].token.clone();
    let expected_item = canonical_segment(
        descriptor.selector_item_tokens[0],
        descriptor.selector_item_tokens[0],
    )
    .expect("selector item token should canonicalize");
    assert_eq!(first_item, expected_item);

    let first_field = registry
        .fields(binding)
        .expect("fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("field");
    let field_idx = usize::from(first_field.field_idx);
    let expected_field_token = canonical_field_token(
        descriptor.selector_field_tokens[field_idx],
        descriptor.selector_field_tokens[field_idx],
    )
    .expect("selector field token should canonicalize");
    let expected_field_path = canonical_field_token(
        descriptor.selector_field_paths[field_idx],
        descriptor.selector_field_paths[field_idx],
    )
    .expect("selector field path should canonicalize");
    assert_eq!(first_field.field_token, expected_field_token);
    assert_eq!(first_field.canonical_path, expected_field_path);
}

#[test]
fn generated_selector_paths_roundtrip_through_parser() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    for binding in registry.bindings() {
        let Some(binding_meta) = registry.binding_meta(*binding) else {
            continue;
        };
        let Some(fields) = registry.fields(*binding) else {
            continue;
        };
        for field in fields {
            let relative = SelectorPath::parse(&field.canonical_path)
                .expect("generated relative selector path must parse");
            assert_eq!(relative.binding, None);
            assert_eq!(relative.item, field.item_token);
            assert_eq!(relative.field_token(), field.field_token);

            let absolute_selector_text =
                format!("{}/{}", binding_meta.qualified_token, field.canonical_path);
            let absolute = SelectorPath::parse(&absolute_selector_text)
                .expect("generated absolute selector path must parse");
            let resolved = registry
                .resolve_selector_for_binding(*binding, &absolute)
                .expect("generated absolute selector must resolve");
            assert_eq!(resolved.canonical_path, field.canonical_path);
        }
    }
}

#[test]
fn selector_compiler_parse_compile_and_compile_str_are_coherent() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let binding = sample_binding_with_fields(&registry);
    let field = registry
        .fields(binding)
        .expect("fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("field");

    let selector_text = format!(
        " {}/{} ",
        field.item_token.to_ascii_lowercase(),
        field.field_token.to_ascii_lowercase()
    );
    let parsed = SelectorCompiler::parse(&selector_text).expect("selector parse");
    let compiled = compiler
        .compile(binding, &parsed)
        .expect("compile(parsed) should succeed");
    let compiled_from_str = compiler
        .compile_str(binding, &selector_text)
        .expect("compile_str should succeed");

    assert_eq!(compiled, compiled_from_str);
    assert_eq!(compiled.binding, binding);
    assert_eq!(
        compiled.profile,
        registry.binding_profile(binding).expect("profile")
    );
    assert_eq!(compiled.generated_field_id, field.generated_field_id);
    assert_eq!(compiled.runtime_field_id, field.runtime_field_id);
}

#[test]
fn selector_canonicalizer_returns_binding_qualified_canonical_selector() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let binding = sample_binding_with_fields(&registry);
    let field = registry
        .fields(binding)
        .expect("fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("field")
        .clone();
    let binding_meta = registry.binding_meta(binding).expect("binding meta");
    let canonicalizer = SelectorCanonicalizer::new(&registry);

    let relative = format!(
        " {}/{} ",
        field.item_token.to_ascii_lowercase(),
        field.field_token.to_ascii_lowercase()
    );
    let expected = format!("{}/{}", binding_meta.qualified_token, field.canonical_path);
    assert_eq!(
        canonicalizer
            .canonicalize(binding, &relative)
            .expect("relative selector canonicalization"),
        expected
    );

    let absolute = format!(
        "{}/{}",
        binding_meta.qualified_token.to_ascii_lowercase(),
        field.canonical_path.to_ascii_lowercase()
    );
    assert_eq!(
        canonicalizer
            .canonicalize(binding, &absolute)
            .expect("absolute selector canonicalization"),
        expected
    );
}

#[test]
fn selector_compiler_compile_lenient_accepts_shorthand_only() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);

    let (self_binding, self_field) = binding_with_self_named_field(&registry);
    let shorthand = self_field.item_token.to_ascii_lowercase();
    assert!(
        compiler.compile_str(self_binding, &shorthand).is_err(),
        "strict compile should reject one-segment shorthand"
    );
    let expanded = format!("{}/{}", self_field.item_token, self_field.field_token);
    let strict_expanded = compiler
        .compile_str(self_binding, &expanded)
        .expect("strict expanded selector compile");
    let lenient_shorthand = compiler
        .compile_lenient(self_binding, &shorthand)
        .expect("lenient one-segment shorthand compile");
    assert_eq!(lenient_shorthand, strict_expanded);

    let self_binding_meta = registry.binding_meta(self_binding).expect("binding meta");
    let absolute_shorthand = format!(
        "{}/{}",
        self_binding_meta.qualified_token.to_ascii_lowercase(),
        self_field.item_token.to_ascii_lowercase()
    );
    assert!(
        compiler
            .compile_str(self_binding, &absolute_shorthand)
            .is_err(),
        "strict compile should reject absolute one-field shorthand"
    );
    let lenient_absolute = compiler
        .compile_lenient(self_binding, &absolute_shorthand)
        .expect("lenient absolute shorthand compile");
    assert_eq!(lenient_absolute, strict_expanded);

    let binding = sample_binding_with_fields(&registry);
    let field = first_field_matching(&registry, binding, |candidate| {
        !candidate.field_token.contains('/')
    });
    let dot_selector = format!(
        "{}.{}",
        field.item_token.to_ascii_lowercase(),
        field.field_token.to_ascii_lowercase()
    );
    assert!(
        compiler.compile_lenient(binding, &dot_selector).is_err(),
        "lenient compile should reject dot notation"
    );
}

#[test]
fn meta_registry_list_selectors_returns_deterministic_canonical_inventory() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let binding = sample_binding_with_fields(&registry);
    let binding_meta = registry.binding_meta(binding).expect("binding meta");
    let fields = registry.fields(binding).expect("fields");

    let first = registry
        .list_selectors(binding)
        .expect("first selector listing");
    let second = registry
        .list_selectors(binding)
        .expect("second selector listing");
    assert_eq!(first, second, "selector listing must be deterministic");
    let mut expected = BTreeMap::<String, bool>::new();
    for field in fields {
        let metadata_present = field.encoding != FieldEncodingKind::RawBits
            || field.signedness != FieldSignedness::Unknown
            || field.unit.is_some()
            || field.scale_bits.is_some()
            || field.constraints > 0
            || field.bit_len_hint > 0;
        expected
            .entry(format!(
                "{}/{}",
                binding_meta.qualified_token, field.canonical_path
            ))
            .and_modify(|present| *present |= metadata_present)
            .or_insert(metadata_present);
    }
    assert_eq!(first.len(), expected.len());

    for entry in first {
        assert_eq!(
            expected.get(&entry.canonical_selector).copied(),
            Some(entry.metadata_present)
        );
    }
}

#[test]
fn selector_compiler_unknown_selector_reports_deterministic_suggestions() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let binding = sample_binding_with_fields(&registry);
    let binding_meta = registry.binding_meta(binding).expect("binding meta");

    let err = compiler
        .compile_str(binding, "i999/zzz")
        .expect_err("unknown selector should fail");
    let rendered = format!("{err}");
    match err {
        SelectorError::UnknownSelector {
            binding: error_binding,
            binding_token,
            selector,
            suggestions,
        } => {
            assert_eq!(error_binding, binding);
            assert_eq!(binding_token, binding_meta.qualified_token);
            assert_eq!(selector, "I999/ZZZ");
            assert!(!suggestions.is_empty(), "suggestions should not be empty");

            let second_err = compiler
                .compile_str(binding, "i999/zzz")
                .expect_err("unknown selector should fail deterministically");
            let second_suggestions = match second_err {
                SelectorError::UnknownSelector { suggestions, .. } => suggestions,
                other => panic!("expected UnknownSelector, got {other:?}"),
            };
            assert_eq!(
                suggestions, second_suggestions,
                "suggestions must be deterministic across calls"
            );

            let listed = registry
                .list_selectors(binding)
                .expect("selector inventory for validation");
            for suggestion in suggestions {
                assert!(
                    listed
                        .iter()
                        .any(|entry| entry.canonical_selector == suggestion),
                    "suggestion must come from canonical selector inventory"
                );
            }
        }
        other => panic!("expected UnknownSelector, got {other:?}"),
    }
    assert!(
        rendered.contains("did you mean"),
        "rendered unknown selector message should include suggestions"
    );
}

#[test]
fn selector_compiler_reports_ambiguous_binding_deterministically() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let binding = binding_with_ambiguous_canonical_token(&registry);
    let binding_meta = registry.binding_meta(binding).expect("binding meta");
    let field = registry
        .fields(binding)
        .expect("fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("field");
    let selector = format!(
        "{}/{}/{}",
        binding_meta.canonical_token, field.item_token, field.field_token
    );

    let err = compiler
        .compile_str(binding, &selector)
        .expect_err("ambiguous canonical binding token should fail");
    match err {
        SelectorError::AmbiguousSelector { token, matches } => {
            assert_eq!(token, binding_meta.canonical_token);
            let mut sorted = matches.clone();
            sorted.sort();
            assert_eq!(matches, sorted, "ambiguous matches must be deterministic");
            assert!(matches.len() > 1);
        }
        other => panic!("expected AmbiguousSelector, got {other:?}"),
    }
}

#[test]
fn selector_compiler_binding_mismatch_reports_canonical_alias_token() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let (selector_binding, requested_binding) = two_distinct_bindings_with_fields(&registry);
    let selector_token = registry
        .binding_meta(selector_binding)
        .expect("selector binding meta")
        .qualified_token
        .to_ascii_lowercase();
    let field = &registry.fields(requested_binding).expect("fields")[0];
    let selector = format!(
        "{}/{}/{}",
        selector_token, field.item_token, field.field_token
    );

    let err = compiler
        .compile_str(requested_binding, &selector)
        .expect_err("binding mismatch should fail");
    match err {
        SelectorError::BindingMismatch {
            expected,
            selector,
            selector_token,
        } => {
            assert_eq!(expected, requested_binding);
            assert_eq!(selector, selector_binding);
            let canonical = registry
                .binding_meta(selector_binding)
                .expect("selector binding meta")
                .qualified_token
                .clone();
            assert_eq!(selector_token, canonical);
        }
        other => panic!("expected BindingMismatch, got {other:?}"),
    }
}

#[test]
fn selector_compiler_field_handle_preserves_profile_namespace_semantics() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let (cat_binding, cat_selector, ref_binding, ref_selector, generated_field_id) =
        find_profile_namespace_collision_case(&registry);

    let cat_handle = compiler
        .compile_str(cat_binding, &cat_selector)
        .expect("cat selector should compile");
    let ref_handle = compiler
        .compile_str(ref_binding, &ref_selector)
        .expect("ref selector should compile");

    assert_eq!(cat_handle.generated_field_id, generated_field_id);
    assert_eq!(ref_handle.generated_field_id, generated_field_id);
    assert_eq!(cat_handle.profile, ProfileId::Cat);
    assert_eq!(ref_handle.profile, ProfileId::Ref);
    assert_eq!(cat_handle.runtime_field_id, generated_field_id);
    assert_eq!(
        ref_handle.runtime_field_id,
        generated_field_id | rusterix_core::REF_RUNTIME_FIELD_ID_NAMESPACE_BIT
    );
    assert_ne!(cat_handle.runtime_field_id, ref_handle.runtime_field_id);
}

#[test]
fn compiled_extraction_plan_compile_is_deterministic_and_sorted() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let binding = binding_with_min_fields(&registry, 3);
    let fields: Vec<&FieldMeta> = registry
        .fields(binding)
        .expect("fields")
        .iter()
        .filter(|field| field.has_runtime_field)
        .collect();

    let rule_a = RuleSpec {
        selector: format!(
            " {}/{} ",
            fields[2].item_token.to_ascii_lowercase(),
            fields[2].field_token.to_ascii_lowercase()
        ),
        target: "zeta/value".to_owned(),
    };
    let rule_b = RuleSpec {
        selector: format!(
            " {}/{} ",
            fields[0].item_token.to_ascii_lowercase(),
            fields[0].field_token.to_ascii_lowercase()
        ),
        target: "alpha/value".to_owned(),
    };
    let rule_c = RuleSpec {
        selector: format!(
            " {}/{} ",
            fields[1].item_token.to_ascii_lowercase(),
            fields[1].field_token.to_ascii_lowercase()
        ),
        target: "beta/value".to_owned(),
    };

    let plan_first = CompiledExtractionPlan::compile(
        &compiler,
        binding,
        &[rule_a.clone(), rule_b.clone(), rule_c.clone()],
    )
    .expect("first compile");
    let plan_second = CompiledExtractionPlan::compile(
        &compiler,
        binding,
        &[rule_a.clone(), rule_b.clone(), rule_c.clone()],
    )
    .expect("second compile");
    assert_eq!(plan_first, plan_second);

    let plan_permuted =
        CompiledExtractionPlan::compile(&compiler, binding, &[rule_c, rule_a, rule_b])
            .expect("permuted compile");

    let projection = |plan: &CompiledExtractionPlan| -> Vec<(String, String, FieldHandle)> {
        plan.rules
            .iter()
            .map(|rule| (rule.target.clone(), rule.selector.clone(), rule.field))
            .collect()
    };

    assert_eq!(projection(&plan_first), projection(&plan_permuted));
    assert_eq!(
        plan_first
            .rules
            .iter()
            .map(|rule| rule.target.clone())
            .collect::<Vec<_>>(),
        vec![
            "ALPHA/VALUE".to_owned(),
            "BETA/VALUE".to_owned(),
            "ZETA/VALUE".to_owned()
        ]
    );
}

#[test]
fn compiled_extraction_plan_precomputes_rules_by_field_id_index() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let binding = binding_with_min_fields(&registry, 2);
    let fields = registry.fields(binding).expect("fields");
    let rules = vec![
        RuleSpec {
            selector: format!("{}/{}", fields[0].item_token, fields[0].field_token),
            target: "target/one".to_owned(),
        },
        RuleSpec {
            selector: format!("{}/{}", fields[1].item_token, fields[1].field_token),
            target: "target/two".to_owned(),
        },
        RuleSpec {
            selector: format!("{}/{}", fields[0].item_token, fields[0].field_token),
            target: "target/three".to_owned(),
        },
    ];
    let plan = CompiledExtractionPlan::compile(&compiler, binding, &rules).expect("compile");

    let mut expected = BTreeMap::<u32, Vec<usize>>::new();
    for (rule_idx, rule) in plan.rules.iter().enumerate() {
        expected
            .entry(rule.field.runtime_field_id)
            .or_default()
            .push(rule_idx);
    }
    for (runtime_field_id, expected_rule_indexes) in expected {
        assert_eq!(
            plan.rules_by_field_id
                .rule_indexes_for_runtime_field_id(runtime_field_id),
            expected_rule_indexes
        );
    }
    assert!(
        plan.rules_by_field_id
            .rule_indexes_for_runtime_field_id(u32::MAX)
            .is_empty()
    );
}

#[test]
fn compiled_typed_extraction_plan_precomputes_bds_selector_kinds() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let rules = [
        RuleSpec {
            selector: "I010/SAC".to_owned(),
            target: "typed/sac".to_owned(),
        },
        RuleSpec {
            selector: "I250/MBDATA".to_owned(),
            target: "typed/bds".to_owned(),
        },
    ];
    let plan = CompiledTypedExtractionPlan::compile(&compiler, binding, &rules)
        .expect("typed plan compile");

    assert_eq!(plan.rules.len(), plan.typed_bds_selector_kinds.len());
    let mut kind_by_selector = BTreeMap::new();
    for (rule, kind) in plan
        .rules
        .iter()
        .zip(plan.typed_bds_selector_kinds.iter().copied())
    {
        kind_by_selector.insert(rule.selector.clone(), kind);
    }
    assert_eq!(
        kind_by_selector.get("I010/SAC"),
        Some(&TypedBdsSelectorKind::None)
    );
    assert_eq!(
        kind_by_selector.get("I250/MBDATA"),
        Some(&TypedBdsSelectorKind::I250(BdsI250CarrierCategory::Cat048))
    );
}

#[test]
fn classify_typed_bds_selector_kind_matches_supported_variants() {
    let i250_selector = SelectorPath::parse("I250/BDSDATA").expect("parse i250 selector");
    assert_eq!(
        classify_typed_bds_selector_kind(48, &i250_selector),
        TypedBdsSelectorKind::I250(BdsI250CarrierCategory::Cat048)
    );
    assert_eq!(
        classify_typed_bds_selector_kind(62, &i250_selector),
        TypedBdsSelectorKind::None
    );

    let i380_selector = SelectorPath::parse("I380/MB").expect("parse i380 selector");
    assert_eq!(
        classify_typed_bds_selector_kind(62, &i380_selector),
        TypedBdsSelectorKind::Cat062I380
    );
    assert_eq!(
        classify_typed_bds_selector_kind(48, &i380_selector),
        TypedBdsSelectorKind::None
    );
}

#[test]
fn compiled_extraction_plan_accepts_rules_without_semantic_projection_checks() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let binding = sample_binding_with_fields(&registry);
    let field = registry
        .fields(binding)
        .expect("fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("field")
        .clone();

    let rule = RuleSpec {
        selector: format!("{}/{}", field.item_token, field.field_token),
        target: "dest/raw".to_owned(),
    };

    let plan = CompiledExtractionPlan::compile(&compiler, binding, &[rule]).expect("compile");
    assert_eq!(plan.rules.len(), 1);
    assert_eq!(
        plan.rules[0].selector,
        format!("{}/{}", field.item_token, field.field_token)
    );
    assert_eq!(plan.rules[0].target, "DEST/RAW");
}

#[test]
fn compiled_extraction_plan_reports_binding_mismatch_for_absolute_selector() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let (selector_binding, requested_binding) = two_distinct_bindings_with_fields(&registry);
    let selector_token = registry
        .binding_meta(selector_binding)
        .expect("selector binding meta")
        .qualified_token
        .to_ascii_lowercase();
    let field = registry.fields(requested_binding).expect("fields")[0].clone();
    let rule = RuleSpec {
        selector: format!(
            "{}/{}/{}",
            selector_token, field.item_token, field.field_token
        ),
        target: "dest/raw".to_owned(),
    };

    let err = CompiledExtractionPlan::compile(&compiler, requested_binding, &[rule])
        .expect_err("absolute selector mismatch should fail");
    match err {
        MetaError::SelectorCompile {
            rule_idx, error, ..
        } => {
            assert_eq!(rule_idx, 0);
            match error {
                SelectorError::BindingMismatch {
                    expected,
                    selector,
                    selector_token,
                } => {
                    assert_eq!(expected, requested_binding);
                    assert_eq!(selector, selector_binding);
                    let canonical = registry
                        .binding_meta(selector_binding)
                        .expect("selector binding meta")
                        .qualified_token
                        .clone();
                    assert_eq!(selector_token, canonical);
                }
                other => panic!("expected BindingMismatch, got {other:?}"),
            }
        }
        other => panic!("expected SelectorCompile, got {other:?}"),
    }
}

#[test]
fn compiled_extraction_plan_unknown_binding_ref_is_no_panic_and_deterministic() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let invalid_binding = BindingRef(u16::MAX);
    let rules = [RuleSpec {
        selector: "I001/VAL".to_owned(),
        target: "dest/value".to_owned(),
    }];

    let err = panic::catch_unwind(AssertUnwindSafe(|| {
        CompiledExtractionPlan::compile(&compiler, invalid_binding, &rules)
    }))
    .expect("compile must not panic")
    .expect_err("invalid binding ref must fail");
    assert_eq!(
        err,
        MetaError::UnknownBindingRef {
            binding: invalid_binding
        }
    );
}

#[test]
fn apply_to_view_record_projects_values_and_reports_applied_rules() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let field_one = first_field_matching(&registry, binding, |field| field.runtime_field_id == 1);
    let field_three = first_field_matching(&registry, binding, |field| field.runtime_field_id == 3);
    let rules = vec![
        RuleSpec {
            selector: format!("{}/{}", field_one.item_token, field_one.field_token),
            target: "dest/number".to_owned(),
        },
        RuleSpec {
            selector: format!("{}/{}", field_three.item_token, field_three.field_token),
            target: "dest/hex".to_owned(),
        },
    ];
    let plan = CompiledExtractionPlan::compile(&compiler, binding, &rules).expect("compile plan");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();
    let view = bound
        .decode_view_block(&block)
        .expect("decode sample block");

    let mut sink = CollectingSink::default();
    let report = plan
        .apply_to_view_record(&view, 0, ApplyOptions::default(), &mut sink)
        .expect("apply to record");

    assert_eq!(report.applied_rules, 2);
    assert_eq!(report.skipped_rules, 0);
    assert_eq!(sink.starts, vec![0]);
    assert_eq!(sink.ends, vec![0]);
    assert!(sink.skips.is_empty());
    assert_eq!(sink.values.len(), 2);
    assert_eq!(sink.values[0].record_idx, 0);
    assert_eq!(sink.values[0].rule_idx, plan.rules[0].source_rule_idx);
    assert_eq!(sink.values[0].selector, plan.rules[0].selector);
    assert_eq!(sink.values[0].target, plan.rules[0].target);
    assert_eq!(sink.values[1].record_idx, 0);
    assert_eq!(sink.values[1].rule_idx, plan.rules[1].source_rule_idx);
    assert_eq!(sink.values[1].selector, plan.rules[1].selector);
    assert_eq!(sink.values[1].target, plan.rules[1].target);

    let expected_first_bits = view
        .field_raw(0, plan.rules[0].field.runtime_field_id)
        .expect("field read")
        .expect("field present");
    let expected_second_bits = view
        .field_raw(0, plan.rules[1].field.runtime_field_id)
        .expect("field read")
        .expect("field present");
    assert_eq!(sink.values[0].bit_offset, expected_first_bits.bit_offset());
    assert_eq!(sink.values[0].bit_len, expected_first_bits.bit_len());
    assert_eq!(
        sink.values[0].packed,
        pack_bits_for_assert(expected_first_bits)
    );
    assert_eq!(sink.values[1].bit_offset, expected_second_bits.bit_offset());
    assert_eq!(sink.values[1].bit_len, expected_second_bits.bit_len());
    assert_eq!(
        sink.values[1].packed,
        pack_bits_for_assert(expected_second_bits)
    );
}

#[test]
fn apply_to_view_record_best_effort_counts_sink_errors_as_skips() {
    #[derive(Default)]
    struct FailingSink {
        value_calls: usize,
        skip_calls: usize,
        last_skip_reason: Option<SkipReason>,
    }

    impl OutputSink for FailingSink {
        fn on_value(
            &mut self,
            _record_idx: usize,
            _rule_idx: usize,
            _selector: &str,
            _target: &str,
            _bits: rusterix_runtime::BitSliceView<'_>,
        ) -> Result<(), ApplyError> {
            self.value_calls += 1;
            Err(ApplyError::sink("forced test sink failure"))
        }

        fn on_rule_skip(&mut self, diag: &RuleSkipDiagnostic<'_>) {
            self.skip_calls += 1;
            self.last_skip_reason = Some(diag.reason);
        }
    }

    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let field = first_field_matching(&registry, binding, |candidate| {
        candidate.runtime_field_id == 1
    });
    let plan = CompiledExtractionPlan::compile(
        &compiler,
        binding,
        &[RuleSpec {
            selector: format!("{}/{}", field.item_token, field.field_token),
            target: "dest/value".to_owned(),
        }],
    )
    .expect("compile plan");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();
    let view = bound
        .decode_view_block(&block)
        .expect("decode sample block");

    let mut sink = FailingSink::default();
    let report = plan
        .apply_to_view_record(
            &view,
            0,
            ApplyOptions {
                policy: ApplyPolicy::BestEffort,
            },
            &mut sink,
        )
        .expect("best-effort view apply should continue past sink errors");

    assert_eq!(report.applied_rules, 0);
    assert_eq!(report.skipped_rules, 1);
    assert_eq!(sink.value_calls, 1);
    assert_eq!(sink.skip_calls, 1);
    assert_eq!(sink.last_skip_reason, Some(SkipReason::SinkError));
}

#[test]
fn apply_to_view_record_skips_each_rule_on_unsupported_binding() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let ref_key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 13,
        profile: ProfileId::Ref,
    };
    let ref_binding = binding_for_key(&registry, ref_key);
    let ref_field = registry
        .fields(ref_binding)
        .expect("ref fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("ref field")
        .clone();
    let plan = CompiledExtractionPlan::compile(
        &compiler,
        ref_binding,
        &[RuleSpec {
            selector: format!("{}/{}", ref_field.item_token, ref_field.field_token),
            target: "dest/ref".to_owned(),
        }],
    )
    .expect("compile ref plan");

    let runtime = runtime_registry();
    let cat_decode_binding =
        Binding::new(48, Edition::new(1, 32)).with_ref_edition(Edition::new(1, 11));
    let bound = runtime
        .decoder(cat_decode_binding)
        .expect("bind decoder for CAT048/1.32 with mismatched REF");
    let block = fixed_block_one_record();
    let view = bound
        .decode_view_block(&block)
        .expect("decode sample block");

    let mut sink = CollectingSink::default();
    let report = plan
        .apply_to_view_record(&view, 0, ApplyOptions::default(), &mut sink)
        .expect("apply should not error on unsupported binding");

    assert_eq!(report.applied_rules, 0);
    assert_eq!(report.skipped_rules, 1);
    assert_eq!(sink.starts, vec![0]);
    assert_eq!(sink.ends, vec![0]);
    assert!(sink.values.is_empty());
    assert_eq!(sink.skips.len(), 1);
    assert_eq!(sink.skips[0].0, 0);
    assert_eq!(sink.skips[0].1, plan.rules[0].source_rule_idx);
    assert_eq!(sink.skips[0].2, plan.rules[0].selector);
    assert_eq!(sink.skips[0].3, plan.rules[0].target);
    assert_eq!(
        sink.skips[0].4,
        SkipReason::UnsupportedBinding {
            plan_binding: plan.binding,
            view_binding: cat_decode_binding,
        }
    );
}

#[test]
fn apply_to_view_record_accepts_ref_plan_on_implicit_default_ref_binding() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let ref_key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 13,
        profile: ProfileId::Ref,
    };
    let ref_binding = binding_for_key(&registry, ref_key);
    let ref_field = registry
        .fields(ref_binding)
        .expect("ref fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("ref field")
        .clone();
    let plan = CompiledExtractionPlan::compile(
        &compiler,
        ref_binding,
        &[RuleSpec {
            selector: format!("{}/{}", ref_field.item_token, ref_field.field_token),
            target: "dest/ref".to_owned(),
        }],
    )
    .expect("compile ref plan");

    let runtime = runtime_registry();
    let cat_decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(cat_decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();
    let view = bound
        .decode_view_block(&block)
        .expect("decode sample block");

    let mut sink = CollectingSink::default();
    let report = plan
        .apply_to_view_record(&view, 0, ApplyOptions::default(), &mut sink)
        .expect("apply should accept implicit default REF binding");

    assert_eq!(report.skipped_rules, 0);
    assert!(sink.skips.is_empty());
    assert_eq!(sink.starts, vec![0]);
    assert_eq!(sink.ends, vec![0]);
}

#[test]
fn apply_to_view_record_out_of_range_record_idx_is_no_panic_and_noop() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let field = registry
        .fields(binding)
        .expect("cat fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("cat field")
        .clone();
    let plan = CompiledExtractionPlan::compile(
        &compiler,
        binding,
        &[RuleSpec {
            selector: format!("{}/{}", field.item_token, field.field_token),
            target: "dest/value".to_owned(),
        }],
    )
    .expect("compile plan");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();
    let view = bound
        .decode_view_block(&block)
        .expect("decode sample block");

    let mut sink = CollectingSink::default();
    let report = panic::catch_unwind(AssertUnwindSafe(|| {
        plan.apply_to_view_record(&view, usize::MAX, ApplyOptions::default(), &mut sink)
    }))
    .expect("apply must not panic on out-of-range record index")
    .expect("apply should succeed");

    assert_eq!(report, ApplyReport::default());
    assert!(sink.values.is_empty());
    assert!(sink.skips.is_empty());
    assert_eq!(sink.starts, vec![usize::MAX]);
    assert_eq!(sink.ends, vec![usize::MAX]);
}

#[test]
fn apply_to_view_record_reports_skip_diagnostics_for_each_rule_deterministically() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let ref_binding = binding_with_min_fields_for_profile(&registry, ProfileId::Ref, 2);
    let ref_fields = registry.fields(ref_binding).expect("ref fields");
    let rules = vec![
        RuleSpec {
            selector: format!("{}/{}", ref_fields[1].item_token, ref_fields[1].field_token),
            target: "dest/two".to_owned(),
        },
        RuleSpec {
            selector: format!("{}/{}", ref_fields[0].item_token, ref_fields[0].field_token),
            target: "dest/one".to_owned(),
        },
    ];
    let plan =
        CompiledExtractionPlan::compile(&compiler, ref_binding, &rules).expect("compile ref plan");

    let runtime = runtime_registry();
    let cat_decode_binding =
        Binding::new(48, Edition::new(1, 32)).with_ref_edition(Edition::new(1, 11));
    let bound = runtime
        .decoder(cat_decode_binding)
        .expect("bind decoder for CAT048/1.32 with mismatched REF");
    let block = fixed_block_one_record();
    let view = bound
        .decode_view_block(&block)
        .expect("decode sample block");

    let mut sink = CollectingSink::default();
    let report = panic::catch_unwind(AssertUnwindSafe(|| {
        plan.apply_to_view_record(&view, 0, ApplyOptions::default(), &mut sink)
    }))
    .expect("apply must not panic on unsupported binding")
    .expect("apply should not error on unsupported binding");

    assert_eq!(report.applied_rules, 0);
    assert_eq!(report.skipped_rules, plan.rules.len());
    assert_eq!(sink.starts, vec![0]);
    assert_eq!(sink.ends, vec![0]);
    assert_eq!(sink.values.len(), 0);
    assert_eq!(sink.skips.len(), plan.rules.len());
    for (skip, rule) in sink.skips.iter().zip(plan.rules.iter()) {
        assert_eq!(skip.0, 0);
        assert_eq!(skip.1, rule.source_rule_idx);
        assert_eq!(skip.2, rule.selector);
        assert_eq!(skip.3, rule.target);
        assert_eq!(
            skip.4,
            SkipReason::UnsupportedBinding {
                plan_binding: plan.binding,
                view_binding: cat_decode_binding,
            }
        );
    }
}

#[test]
fn apply_to_events_projects_values_in_decode_order() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let field_one = first_field_matching(&registry, binding, |field| field.runtime_field_id == 1);
    let field_three = first_field_matching(&registry, binding, |field| field.runtime_field_id == 3);
    let rules = vec![
        RuleSpec {
            selector: format!("{}/{}", field_one.item_token, field_one.field_token),
            target: "dest/zeta".to_owned(),
        },
        RuleSpec {
            selector: format!("{}/{}", field_three.item_token, field_three.field_token),
            target: "dest/alpha".to_owned(),
        },
    ];
    let plan = CompiledExtractionPlan::compile(&compiler, binding, &rules).expect("compile plan");
    assert_eq!(plan.rules[0].target, "DEST/ALPHA");
    assert_eq!(plan.rules[1].target, "DEST/ZETA");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();

    let mut sink = CollectingSink::default();
    let (consumed, report) = plan
        .apply_to_events(&bound, &block, ApplyOptions::default(), &mut sink)
        .expect("apply to events");

    assert_eq!(consumed, block.len());
    assert_eq!(report.applied_rules, 2);
    assert_eq!(report.skipped_rules, 0);
    assert_eq!(sink.starts, vec![0]);
    assert_eq!(sink.ends, vec![0]);
    assert_eq!(sink.values.len(), 2);
    assert!(sink.skips.is_empty());
    assert_eq!(sink.values[0].record_idx, 0);
    assert_eq!(sink.values[0].rule_idx, plan.rules[1].source_rule_idx);
    assert_eq!(
        sink.values[0].selector,
        format!("{}/{}", field_one.item_token, field_one.field_token)
    );
    assert_eq!(
        sink.values[1].selector,
        format!("{}/{}", field_three.item_token, field_three.field_token)
    );
    assert_eq!(sink.values[1].rule_idx, plan.rules[0].source_rule_idx);

    let view = bound
        .decode_view_block(&block)
        .expect("decode view for expected values");
    let expected_first = view
        .field_raw(0, field_one.runtime_field_id)
        .expect("field read")
        .expect("field present");
    let expected_second = view
        .field_raw(0, field_three.runtime_field_id)
        .expect("field read")
        .expect("field present");
    assert_eq!(sink.values[0].bit_offset, expected_first.bit_offset());
    assert_eq!(sink.values[0].bit_len, expected_first.bit_len());
    assert_eq!(sink.values[0].packed, pack_bits_for_assert(expected_first));
    assert_eq!(sink.values[1].bit_offset, expected_second.bit_offset());
    assert_eq!(sink.values[1].bit_len, expected_second.bit_len());
    assert_eq!(sink.values[1].packed, pack_bits_for_assert(expected_second));
}

#[test]
fn event_apply_sink_disables_field_callbacks_when_plan_has_no_rules() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let plan = CompiledExtractionPlan::compile(&compiler, binding, &[]).expect("compile");
    assert!(plan.rules.is_empty());

    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let mut out = CollectingSink::default();
    let adapter = RawEventApplyAdapter { plan: &plan };
    let sink = EventApplySink::new(&adapter, decode_binding, ApplyOptions::default(), &mut out);

    assert!(!rusterix_runtime::DecodeEventSink::wants_field_raw(&sink));
    assert!(std::ptr::eq(
        sink.rules_by_field_id,
        &plan.rules_by_field_id
    ));
}

#[test]
fn typed_event_apply_sink_disables_field_callbacks_when_plan_has_no_rules() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let plan = CompiledTypedExtractionPlan::compile(&compiler, binding, &[]).expect("compile");
    assert!(plan.rules.is_empty());
    assert!(!plan.requires_view_apply);

    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let mut out = CollectingTypedSink::default();
    let adapter = TypedEventApplyAdapter { plan: &plan };
    let sink = EventApplySink::new(&adapter, decode_binding, ApplyOptions::default(), &mut out);

    assert!(!rusterix_runtime::DecodeEventSink::wants_field_raw(&sink));
    assert!(std::ptr::eq(
        sink.rules_by_field_id,
        &plan.rules_by_field_id
    ));
}

#[test]
fn apply_to_events_skips_each_rule_on_unsupported_binding_deterministically() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let ref_binding = binding_with_min_fields_for_profile(&registry, ProfileId::Ref, 2);
    let ref_fields = registry.fields(ref_binding).expect("ref fields");
    let rules = vec![
        RuleSpec {
            selector: format!("{}/{}", ref_fields[1].item_token, ref_fields[1].field_token),
            target: "dest/two".to_owned(),
        },
        RuleSpec {
            selector: format!("{}/{}", ref_fields[0].item_token, ref_fields[0].field_token),
            target: "dest/one".to_owned(),
        },
    ];
    let plan =
        CompiledExtractionPlan::compile(&compiler, ref_binding, &rules).expect("compile ref plan");

    let runtime = runtime_registry();
    let cat_decode_binding =
        Binding::new(48, Edition::new(1, 32)).with_ref_edition(Edition::new(1, 11));
    let bound = runtime
        .decoder(cat_decode_binding)
        .expect("bind decoder for CAT048/1.32 with mismatched REF");
    let block = fixed_block_one_record();

    let mut sink = CollectingSink::default();
    let (consumed, report) = plan
        .apply_to_events(&bound, &block, ApplyOptions::default(), &mut sink)
        .expect("apply should not error on unsupported binding");

    assert_eq!(consumed, block.len());
    assert_eq!(report.applied_rules, 0);
    assert_eq!(report.skipped_rules, plan.rules.len());
    assert_eq!(sink.starts, vec![0]);
    assert_eq!(sink.ends, vec![0]);
    assert!(sink.values.is_empty());
    assert_eq!(sink.skips.len(), plan.rules.len());
    for (skip, rule) in sink.skips.iter().zip(plan.rules.iter()) {
        assert_eq!(skip.0, 0);
        assert_eq!(skip.1, rule.source_rule_idx);
        assert_eq!(skip.2, rule.selector);
        assert_eq!(skip.3, rule.target);
        assert_eq!(
            skip.4,
            SkipReason::UnsupportedBinding {
                plan_binding: plan.binding,
                view_binding: cat_decode_binding,
            }
        );
    }
}

#[test]
fn apply_to_events_accepts_ref_plan_on_implicit_default_ref_binding() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let ref_key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 13,
        profile: ProfileId::Ref,
    };
    let ref_binding = binding_for_key(&registry, ref_key);
    let ref_field = registry
        .fields(ref_binding)
        .expect("ref fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("ref field")
        .clone();
    let plan = CompiledExtractionPlan::compile(
        &compiler,
        ref_binding,
        &[RuleSpec {
            selector: format!("{}/{}", ref_field.item_token, ref_field.field_token),
            target: "dest/ref".to_owned(),
        }],
    )
    .expect("compile ref plan");

    let runtime = runtime_registry();
    let cat_decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(cat_decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();

    let mut sink = CollectingSink::default();
    let (consumed, report) = plan
        .apply_to_events(&bound, &block, ApplyOptions::default(), &mut sink)
        .expect("apply should accept implicit default REF binding");

    assert_eq!(consumed, block.len());
    assert_eq!(report.skipped_rules, 0);
    assert!(sink.skips.is_empty());
    assert_eq!(sink.starts, vec![0]);
    assert_eq!(sink.ends, vec![0]);
}

#[test]
fn apply_typed_to_events_matches_view_based_typed_projection_for_runtime_rules() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let rules = vec![
        RuleSpec {
            selector: "I010/SIC".to_owned(),
            target: "typed/sic".to_owned(),
        },
        RuleSpec {
            selector: "I010/SAC".to_owned(),
            target: "typed/sac".to_owned(),
        },
    ];
    let plan = CompiledTypedExtractionPlan::compile(&compiler, binding, &rules)
        .expect("typed plan compile");
    assert!(!plan.requires_view_apply);

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();

    let mut event_sink = CollectingTypedSink::default();
    let (consumed, event_report) = plan
        .apply_typed_to_events(&bound, &block, ApplyOptions::default(), &mut event_sink)
        .expect("typed apply to events");

    let view = bound.decode_view_block(&block).expect("decode view");
    let mut view_sink = CollectingTypedSink::default();
    let mut view_report = ApplyReport::default();
    for record_idx in 0..view.record_count() {
        let report = plan
            .apply_typed(&view, record_idx, ApplyOptions::default(), &mut view_sink)
            .expect("typed apply to view record");
        view_report.applied_rules += report.applied_rules;
        view_report.skipped_rules += report.skipped_rules;
    }

    assert_eq!(consumed, block.len());
    assert_eq!(event_report, view_report);
    assert_eq!(event_sink.starts, view_sink.starts);
    assert_eq!(event_sink.ends, view_sink.ends);
    assert_eq!(event_sink.values, view_sink.values);
    assert_eq!(event_sink.skips, view_sink.skips);
}

#[test]
fn apply_typed_to_events_reports_nested_invalid_fspec_suppression_from_runtime() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let field = first_field_matching(&registry, binding, |candidate| candidate.has_runtime_field);
    let rules = vec![RuleSpec {
        selector: format!("{}/{}", field.item_token, field.field_token),
        target: "typed/value".to_owned(),
    }];
    let plan = CompiledTypedExtractionPlan::compile(&compiler, binding, &rules)
        .expect("typed plan compile");
    assert!(!plan.requires_view_apply);

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder_with_options(
            decode_binding,
            CodecOptions::default()
                .with_invalid_fspec_policy(InvalidFspecPolicy::IgnoreInvalidInNested),
        )
        .expect("bind decoder for CAT048/1.32 with lenient nested FSPEC policy");
    let block = cat_re_block_with_invalid_nested_fspec();

    let mut event_sink = CollectingTypedSink::default();
    let (consumed, report) = plan
        .apply_typed_to_events(&bound, &block, ApplyOptions::default(), &mut event_sink)
        .expect("typed apply to events");
    assert_eq!(consumed, block.len());
    assert_eq!(report.applied_rules, 0);
    assert_eq!(report.skipped_rules, 0);
    assert_eq!(report.suppressed_nested_invalid_fspec, 1);
}

#[test]
fn apply_to_events_malformed_input_is_no_panic_and_returns_decode_error() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let field = registry
        .fields(binding)
        .expect("cat fields")
        .iter()
        .find(|candidate| candidate.has_runtime_field)
        .expect("cat field")
        .clone();
    let plan = CompiledExtractionPlan::compile(
        &compiler,
        binding,
        &[RuleSpec {
            selector: format!("{}/{}", field.item_token, field.field_token),
            target: "dest/value".to_owned(),
        }],
    )
    .expect("compile plan");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let malformed = fixed_block_one_record_truncated_item();
    let mut sink = CollectingSink::default();

    let err = panic::catch_unwind(AssertUnwindSafe(|| {
        plan.apply_to_events(&bound, &malformed, ApplyOptions::default(), &mut sink)
    }))
    .expect("apply_to_events must not panic on malformed input")
    .expect_err("malformed input should fail");
    match err {
        ApplyError::Decode { source } => {
            assert_eq!(source.context(), "truncated fixed-size item");
            assert_eq!(source.category(), 48);
        }
        other => panic!("expected ApplyError::Decode, got {other:?}"),
    }
}

#[test]
fn apply_to_events_policy_controls_sink_error_propagation_without_panicking() {
    #[derive(Default)]
    struct FailingSink {
        value_calls: usize,
        skip_calls: usize,
        last_skip_reason: Option<SkipReason>,
    }

    impl OutputSink for FailingSink {
        fn on_value(
            &mut self,
            _record_idx: usize,
            _rule_idx: usize,
            _selector: &str,
            _target: &str,
            _bits: rusterix_runtime::BitSliceView<'_>,
        ) -> Result<(), ApplyError> {
            self.value_calls += 1;
            Err(ApplyError::sink("forced test sink failure"))
        }

        fn on_rule_skip(&mut self, diag: &RuleSkipDiagnostic<'_>) {
            self.skip_calls += 1;
            self.last_skip_reason = Some(diag.reason);
        }
    }

    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let field_one = first_field_matching(&registry, binding, |field| field.runtime_field_id == 1);
    let plan = CompiledExtractionPlan::compile(
        &compiler,
        binding,
        &[RuleSpec {
            selector: format!("{}/{}", field_one.item_token, field_one.field_token),
            target: "dest/string".to_owned(),
        }],
    )
    .expect("compile plan");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();
    let mut strict_sink = FailingSink::default();

    let err = panic::catch_unwind(AssertUnwindSafe(|| {
        plan.apply_to_events(
            &bound,
            &block,
            ApplyOptions {
                policy: ApplyPolicy::Strict,
            },
            &mut strict_sink,
        )
    }))
    .expect("apply_to_events strict policy must not panic")
    .expect_err("strict policy must return first sink error");
    match err {
        ApplyError::Sink { reason } => {
            assert_eq!(reason, "forced test sink failure");
        }
        other => panic!("expected ApplyError::Sink, got {other:?}"),
    }
    assert!(strict_sink.value_calls > 0);
    assert_eq!(strict_sink.skip_calls, 0);
    assert_eq!(strict_sink.last_skip_reason, None);

    let mut best_effort_sink = FailingSink::default();
    let (consumed, report) = panic::catch_unwind(AssertUnwindSafe(|| {
        plan.apply_to_events(
            &bound,
            &block,
            ApplyOptions {
                policy: ApplyPolicy::BestEffort,
            },
            &mut best_effort_sink,
        )
    }))
    .expect("apply_to_events best-effort policy must not panic")
    .expect("best-effort policy should continue past sink errors");
    assert_eq!(consumed, block.len());
    assert_eq!(report.applied_rules, 0);
    assert_eq!(report.skipped_rules, 1);
    assert!(best_effort_sink.value_calls > 0);
    assert_eq!(best_effort_sink.skip_calls, 1);
    assert_eq!(
        best_effort_sink.last_skip_reason,
        Some(SkipReason::SinkError)
    );
}

#[test]
fn importer_semantic_stage_maps_raw_bits_for_view_apply_outside_meta() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let field_one = first_field_matching(&registry, binding, |field| field.runtime_field_id == 1);
    let field_three = first_field_matching(&registry, binding, |field| field.runtime_field_id == 3);
    let rules = vec![
        RuleSpec {
            selector: format!("{}/{}", field_one.item_token, field_one.field_token),
            target: "import/sac_unsigned".to_owned(),
        },
        RuleSpec {
            selector: format!("{}/{}", field_three.item_token, field_three.field_token),
            target: "import/raw_hex".to_owned(),
        },
    ];
    let plan = CompiledExtractionPlan::compile(&compiler, binding, &rules).expect("compile plan");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();
    let view = bound
        .decode_view_block(&block)
        .expect("decode sample block");

    let mut sink = ImporterSemanticSink::with_target_kinds(&[
        ("IMPORT/SAC_UNSIGNED", SemanticKind::Unsigned),
        ("IMPORT/RAW_HEX", SemanticKind::Hex),
    ]);
    let report = plan
        .apply_to_view_record(&view, 0, ApplyOptions::default(), &mut sink)
        .expect("apply to record");

    assert_eq!(report.applied_rules, 2);
    assert_eq!(report.skipped_rules, 0);

    let record = sink.record(0).expect("record 0 should be mapped");
    assert_eq!(
        record.get("IMPORT/SAC_UNSIGNED"),
        Some(&SemanticValue::Unsigned(0xAA))
    );
    assert_eq!(
        record.get("IMPORT/RAW_HEX"),
        Some(&SemanticValue::Hex("010203".to_owned()))
    );
}

#[test]
fn importer_semantic_stage_maps_raw_bits_for_event_apply_outside_meta() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let field_one = first_field_matching(&registry, binding, |field| field.runtime_field_id == 1);
    let field_three = first_field_matching(&registry, binding, |field| field.runtime_field_id == 3);
    let rules = vec![
        RuleSpec {
            selector: format!("{}/{}", field_one.item_token, field_one.field_token),
            target: "import/sac_unsigned".to_owned(),
        },
        RuleSpec {
            selector: format!("{}/{}", field_three.item_token, field_three.field_token),
            target: "import/raw_hex".to_owned(),
        },
    ];
    let plan = CompiledExtractionPlan::compile(&compiler, binding, &rules).expect("compile plan");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();

    let mut sink = ImporterSemanticSink::with_target_kinds(&[
        ("IMPORT/SAC_UNSIGNED", SemanticKind::Unsigned),
        ("IMPORT/RAW_HEX", SemanticKind::Hex),
    ]);
    let (consumed, report) = plan
        .apply_to_events(&bound, &block, ApplyOptions::default(), &mut sink)
        .expect("apply to events");

    assert_eq!(consumed, block.len());
    assert_eq!(report.applied_rules, 2);
    assert_eq!(report.skipped_rules, 0);

    let record = sink.record(0).expect("record 0 should be mapped");
    assert_eq!(
        record.get("IMPORT/SAC_UNSIGNED"),
        Some(&SemanticValue::Unsigned(0xAA))
    );
    assert_eq!(
        record.get("IMPORT/RAW_HEX"),
        Some(&SemanticValue::Hex("010203".to_owned()))
    );
}

#[test]
fn selector_inventory_includes_cat062_i380_and_repetitive_paths() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let key = SpecKey {
        category: 62,
        edition_major: 1,
        edition_minor: 17,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let binding_meta = registry.binding_meta(binding).expect("binding meta");
    let selectors = registry
        .list_selectors(binding)
        .expect("selector listing should succeed");

    let i380_adr = format!("{}/I380/ADR", binding_meta.qualified_token);
    assert!(
        selectors
            .iter()
            .any(|entry| entry.canonical_selector == i380_adr),
        "CAT062 selector inventory must include I380/ADR"
    );
    assert!(
        selectors
            .iter()
            .any(|entry| entry.canonical_selector.contains("/I510/")),
        "CAT062 selector inventory must include repetitive I510 paths"
    );
}

#[test]
fn selector_metadata_exposes_encoding_signedness_unit_scale_constraints() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let key = SpecKey {
        category: 62,
        edition_major: 1,
        edition_minor: 17,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);

    let i380_adr = registry
        .resolve_field_token(binding, "I380", "ADR")
        .expect("I380/ADR metadata");
    assert_eq!(i380_adr.encoding, FieldEncodingKind::Hex);
    assert!(!i380_adr.has_runtime_field);

    let i245_chr = registry
        .resolve_field_token(binding, "I245", "CHR")
        .expect("I245/CHR metadata");
    assert_eq!(i245_chr.encoding, FieldEncodingKind::Icao6String);
    assert!(i245_chr.has_runtime_field);
    assert!(i245_chr.bit_len_hint > 0);
}

#[test]
fn selector_compiler_typed_accepts_typed_only_selector_while_raw_rejects() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 62,
        edition_major: 1,
        edition_minor: 17,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);

    let raw_err = compiler
        .compile_str(binding, "I380/ADR")
        .expect_err("raw compile must reject typed-only selector");
    assert!(matches!(
        raw_err,
        SelectorError::UnsupportedRawProjection { .. }
    ));

    let typed = compiler
        .compile_typed_str(binding, "I380/ADR")
        .expect("typed compile should accept I380/ADR");
    assert_eq!(typed.encoding, FieldEncodingKind::Hex);
}

#[test]
fn selector_cross_edition_compatibility_is_preserved_for_session_33_categories() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);

    for category in [20_u8, 21, 34, 48, 62, 65] {
        let mut bindings: Vec<BindingRef> = registry
            .bindings()
            .iter()
            .copied()
            .filter(|binding| {
                registry.binding_meta(*binding).is_some_and(|meta| {
                    meta.key.category == category && meta.key.profile == ProfileId::Cat
                })
            })
            .collect();
        bindings.sort_by_key(|binding| {
            let key = registry.binding_meta(*binding).expect("binding meta").key;
            (key.edition_major, key.edition_minor)
        });
        assert!(
            bindings.len() >= 2,
            "category {category} must expose at least two CAT editions for compatibility checks"
        );

        let mut common: Option<BTreeSet<String>> = None;
        for binding in &bindings {
            let paths: BTreeSet<String> = registry
                .fields(*binding)
                .expect("fields")
                .iter()
                .map(|field| field.canonical_path.clone())
                .collect();
            common = Some(match common {
                None => paths,
                Some(acc) => acc.intersection(&paths).cloned().collect(),
            });
        }
        let common_paths = common.expect("common selector set");
        assert!(
            !common_paths.is_empty(),
            "category {category} must retain at least one shared selector across editions"
        );

        for selector in common_paths.iter().take(3) {
            let mut expected_encoding = None::<FieldEncodingKind>;
            for binding in &bindings {
                let typed = compiler
                    .compile_typed_str(*binding, selector)
                    .unwrap_or_else(|err| {
                        panic!(
                            "cross-edition typed compile failed for cat={category} selector={selector}: {err}"
                        )
                    });
                if let Some(encoding) = expected_encoding {
                    assert_eq!(
                        typed.encoding, encoding,
                        "selector {selector} should keep encoding across category {category} editions"
                    );
                } else {
                    expected_encoding = Some(typed.encoding);
                }
            }
        }
    }
}

#[test]
fn generated_cat048_extraction_suite_is_deterministic() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let runtime = runtime_registry();
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let mut runtime_fields: Vec<&FieldMeta> = registry
        .fields(binding)
        .expect("fields")
        .iter()
        .filter(|field| field.has_runtime_field)
        .collect();
    runtime_fields.sort_by_key(|field| field.runtime_field_id);
    assert!(
        !runtime_fields.is_empty(),
        "CAT048 must expose runtime fields for generated extraction"
    );

    let rules: Vec<RuleSpec> = runtime_fields
        .iter()
        .take(2)
        .enumerate()
        .map(|(idx, field)| RuleSpec {
            selector: format!("{}/{}", field.item_token, field.field_token),
            target: format!("generated/48/{idx}"),
        })
        .collect();
    let plan = CompiledExtractionPlan::compile(&compiler, binding, &rules).expect("compile plan");
    let bound = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("bind CAT048 decoder");
    let bytes = fixed_block_one_record();

    fn run_plan_on_all_blocks(
        plan: &CompiledExtractionPlan,
        bound: &rusterix_runtime::BoundDecoder<'_>,
        bytes: &[u8],
    ) -> (usize, usize, u64) {
        let mut sink = CollectingSink::default();
        let mut consumed_total = 0usize;
        let mut applied_total = 0usize;
        let mut cursor = 0usize;
        while cursor < bytes.len() {
            let block = exact_data_block_at(bytes, cursor)
                .unwrap_or_else(|| panic!("invalid generated data block at offset {cursor}"));
            let (consumed, report) = plan
                .apply_to_events(bound, block, ApplyOptions::default(), &mut sink)
                .unwrap_or_else(|err| {
                    panic!("generated apply_to_events failed at offset {cursor}: {err}")
                });
            if consumed == 0 {
                break;
            }
            cursor += consumed;
            consumed_total += consumed;
            applied_total += report.applied_rules;
        }
        let mut digest = 0xcbf2_9ce4_8422_2325_u64;
        for captured in sink.values {
            digest = digest.wrapping_mul(0x100_0000_01b3);
            digest ^= captured.record_idx as u64;
            digest = digest.wrapping_mul(0x100_0000_01b3);
            digest ^= captured.rule_idx as u64;
            digest = digest.wrapping_mul(0x100_0000_01b3);
            digest ^= u64::from(captured.bit_len);
            for byte in captured.packed {
                digest = digest.wrapping_mul(0x100_0000_01b3);
                digest ^= u64::from(byte);
            }
        }
        (consumed_total, applied_total, digest)
    }

    let first = run_plan_on_all_blocks(&plan, &bound, &bytes);
    let second = run_plan_on_all_blocks(&plan, &bound, &bytes);
    assert_eq!(first, second, "generated extraction must be deterministic");
    assert!(first.0 > 0, "generated extraction must consume bytes");
    assert!(
        first.1 > 0,
        "generated extraction must apply at least one rule"
    );
}

#[test]
fn typed_projection_emits_bds_semantic_for_i250_mbdata_selector() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let plan = CompiledTypedExtractionPlan::compile(
        &compiler,
        binding,
        &[RuleSpec {
            selector: "I250/MBDATA".to_owned(),
            target: "typed/bds".to_owned(),
        }],
    )
    .expect("typed plan compile");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = cat048_block_with_i250_single_element(0, 0x40);
    let view = bound
        .decode_view_block(&block)
        .expect("decode i250 sample block");

    let mut sink = CollectingTypedSink::default();
    let report = plan
        .apply_typed(&view, 0, ApplyOptions::default(), &mut sink)
        .expect("typed apply should succeed");

    assert_eq!(report.applied_rules, 1);
    assert_eq!(report.skipped_rules, 0);
    assert_eq!(sink.values.len(), 1);
    match &sink.values[0].value {
        FieldValue::BdsSemantic(word) => {
            assert_eq!(word.register_byte, 0x40);
            assert_eq!(word.carrier.category, 48);
            assert_eq!(
                word.carrier.path,
                rusterix_runtime::bds::BdsCarrierPath::CommBData
            );
            assert!(matches!(
                word.semantic,
                rusterix_runtime::bds::BdsSemanticPayload::Register40(_)
            ));
        }
        other => panic!("expected BdsSemantic field value, got {other:?}"),
    }
}

#[test]
fn bds_typed_projection_preserves_raw_contract_for_i250_mbdata_selector() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let rules = [RuleSpec {
        selector: "I250/MBDATA".to_owned(),
        target: "typed/bds".to_owned(),
    }];
    let raw_err = CompiledExtractionPlan::compile(&compiler, binding, &rules)
        .expect_err("raw plan compile should reject typed-only selector");
    assert!(matches!(
        raw_err,
        MetaError::SelectorCompile {
            error: SelectorError::UnsupportedRawProjection { .. },
            ..
        }
    ));
    let typed_plan = CompiledTypedExtractionPlan::compile(&compiler, binding, &rules)
        .expect("typed plan compile");

    let payload56 = 0x01_02_03_04_05_06_07_u64;
    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = cat048_block_with_i250_single_element(payload56, 0x40);
    let view = bound
        .decode_view_block(&block)
        .expect("decode i250 sample block");

    let mut typed_sink = CollectingTypedSink::default();
    let typed_report = typed_plan
        .apply_typed(&view, 0, ApplyOptions::default(), &mut typed_sink)
        .expect("typed apply should succeed");
    assert_eq!(typed_report.applied_rules, 1);
    assert_eq!(typed_report.skipped_rules, 0);
    assert_eq!(typed_sink.values.len(), 1);
    match &typed_sink.values[0].value {
        FieldValue::BdsSemantic(word) => {
            assert_eq!(word.payload56, payload56);
            assert_eq!(word.register_byte, 0x40);
            assert_eq!(word.carrier.category, 48);
            assert_eq!(
                word.carrier.path,
                rusterix_runtime::bds::BdsCarrierPath::CommBData
            );
        }
        other => panic!("expected BdsSemantic field value, got {other:?}"),
    }
}

#[test]
fn typed_projection_emits_bds_semantic_for_cat062_i380_bdsdata_selector() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let runtime = runtime_registry();

    let candidates = [
        ("cat062ed1.17", 1u8, 17u8),
        ("cat062ed1.16", 1u8, 16u8),
        ("cat062ed1.12", 1u8, 12u8),
    ];

    let mut found: Option<rusterix_runtime::bds::BdsSemanticWord> = None;
    let mut any_sample = false;
    let mut any_binding = false;
    for (stem, edition_major, edition_minor) in candidates {
        let Some(bytes) = load_external_sample(stem) else {
            continue;
        };
        any_sample = true;
        let key = SpecKey {
            category: 62,
            edition_major,
            edition_minor,
            profile: ProfileId::Cat,
        };
        let Some(binding) = try_binding_for_key(&registry, key) else {
            continue;
        };
        any_binding = true;
        let selector = ["I380/BDSDATA", "I380/MB"]
            .into_iter()
            .find_map(|candidate| {
                CompiledTypedExtractionPlan::compile(
                    &compiler,
                    binding,
                    &[RuleSpec {
                        selector: candidate.to_owned(),
                        target: "typed/bds".to_owned(),
                    }],
                )
                .ok()
                .map(|plan| (candidate, plan))
            });
        let Some((_selector, plan)) = selector else {
            continue;
        };
        let decode_binding = Binding::new(62, Edition::new(edition_major, edition_minor));
        let Ok(bound) = runtime.decoder(decode_binding) else {
            continue;
        };

        let mut cursor = 0usize;
        while cursor < bytes.len() {
            let Some(block) = exact_data_block_at(&bytes, cursor) else {
                break;
            };
            let Ok(view) = bound.decode_view_block(block) else {
                break;
            };
            for record_idx in 0..view.record_count() {
                let mut sink = CollectingTypedSink::default();
                plan.apply_typed(&view, record_idx, ApplyOptions::default(), &mut sink)
                    .expect("typed apply on CAT062 sample");
                for value in sink.values {
                    if let FieldValue::BdsSemantic(word) = value.value {
                        found = Some(word);
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            let consumed = view.block().len();
            if consumed == 0 {
                break;
            }
            cursor += consumed;
            if found.is_some() {
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }

    if !any_sample {
        eprintln!("skipping CAT062 BDS typed semantic test (missing external sample data)");
        return;
    }
    if !any_binding {
        eprintln!("skipping CAT062 BDS typed semantic test (no compatible binding)");
        return;
    }
    let Some(word) = found else {
        eprintln!(
            "skipping CAT062 BDS typed semantic test (no I380/BDSDATA or I380/MB occurrence)"
        );
        return;
    };
    assert_eq!(word.carrier.category, 62);
    assert_eq!(
        word.carrier.path,
        rusterix_runtime::bds::BdsCarrierPath::Cat062I380
    );
    assert!(
        rusterix_runtime::bds::is_supported_bds_register(word.register),
        "typed BDS semantic value should map to supported register set"
    );
}

#[test]
fn typed_projection_apply_projects_fixed_values_without_manual_glue() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let plan = CompiledTypedExtractionPlan::compile(
        &compiler,
        binding,
        &[RuleSpec {
            selector: "I010/SAC".to_owned(),
            target: "typed/sac".to_owned(),
        }],
    )
    .expect("typed plan compile");

    let runtime = runtime_registry();
    let decode_binding = Binding::new(48, Edition::new(1, 32));
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();
    let view = bound
        .decode_view_block(&block)
        .expect("decode sample block");

    let mut sink = CollectingTypedSink::default();
    let report = plan
        .apply_typed(&view, 0, ApplyOptions::default(), &mut sink)
        .expect("typed apply should succeed");
    assert_eq!(report.applied_rules, 1);
    assert_eq!(report.skipped_rules, 0);
    assert_eq!(sink.values.len(), 1);
    assert_eq!(sink.values[0].target, "TYPED/SAC");
    assert_eq!(sink.values[0].value, FieldValue::Int(0xAA));
}

#[test]
fn selector_project_bits_preserves_fixed_slice_contract_and_none_behavior() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let binding_meta = registry
        .binding_meta(binding)
        .expect("binding metadata should exist");
    let descriptor = descriptor_for_binding(binding_meta);

    let runtime = runtime_registry();
    let bound = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("bind decoder for CAT048/1.32");
    let block = fixed_block_one_record();
    let view = bound
        .decode_view_block(&block)
        .expect("decode sample block");

    let sac_handle = compiler
        .compile_typed_str(binding, "I010/SAC")
        .expect("compile I010/SAC");
    let sac_item_idx = *descriptor
        .selector_entry_item_index
        .get(usize::from(sac_handle.selector_idx))
        .expect("selector entry item index for I010/SAC");
    let sac_frn = frn_for_item_index(descriptor, sac_item_idx).expect("FRN for I010/SAC");
    let sac_raw = view
        .item_raw_by_frn(0, ProfileId::Cat, sac_frn)
        .expect("raw I010 item should be present");
    let mut slots = vec![None; descriptor.frn_to_item.len()];
    slots[usize::from(sac_frn)] = Some(sac_raw);
    let projected = descriptor
        .project_selector_bits(sac_handle.selector_idx, &slots)
        .expect("fixed selector projection should succeed");
    let expected = selector_bits_from_runtime_bits(
        view.field_raw(0, sac_handle.runtime_field_id)
            .expect("runtime SAC field read")
            .expect("runtime SAC field should be present"),
    );
    assert_eq!(projected.bytes(), expected.bytes());
    assert_eq!(projected.bit_offset(), expected.bit_offset());
    assert_eq!(projected.bit_len(), expected.bit_len());

    let missing_slots = vec![None; descriptor.frn_to_item.len()];
    assert!(
        descriptor
            .project_selector_bits(sac_handle.selector_idx, &missing_slots)
            .is_none(),
        "missing selector input must return None"
    );

    let sic_handle = compiler
        .compile_typed_str(binding, "I010/SIC")
        .expect("compile I010/SIC");
    let mut truncated_slots = vec![None; descriptor.frn_to_item.len()];
    truncated_slots[usize::from(sac_frn)] = Some(&[0xAA][..]);
    assert!(
        descriptor
            .project_selector_bits(sic_handle.selector_idx, &truncated_slots)
            .is_none(),
        "truncated selector input must return None"
    );
}

#[test]
fn selector_project_bits_projects_compound_whole_item_selector_bits() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 62,
        edition_major: 1,
        edition_minor: 17,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let binding_meta = registry
        .binding_meta(binding)
        .expect("binding metadata should exist");
    let descriptor = descriptor_for_binding(binding_meta);
    let adr_handle = compiler
        .compile_typed_str(binding, "I380/ADR")
        .expect("compile I380/ADR");
    let adr_item_idx = *descriptor
        .selector_entry_item_index
        .get(usize::from(adr_handle.selector_idx))
        .expect("selector entry item index for I380/ADR");
    let adr_frn = frn_for_item_index(descriptor, adr_item_idx).expect("FRN for I380/ADR");

    let adr_raw = [0x80, 0x12, 0x34, 0x56];

    let mut slots = vec![None; descriptor.frn_to_item.len()];
    slots[usize::from(adr_frn)] = Some(adr_raw.as_slice());
    let projected = descriptor
        .project_selector_bits(adr_handle.selector_idx, &slots)
        .expect("compound selector projection should succeed");
    assert_eq!(
        field_value_from_bits(projected, &adr_handle),
        FieldValue::Hex("123456".to_owned())
    );

    let mut truncated_slots = vec![None; descriptor.frn_to_item.len()];
    truncated_slots[usize::from(adr_frn)] = Some(&adr_raw[..3]);
    assert!(
        descriptor
            .project_selector_bits(adr_handle.selector_idx, &truncated_slots)
            .is_none(),
        "truncated compound selector input must return None"
    );
}

#[test]
fn selector_project_bits_projects_repetitive_first_element_selector_bits() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let binding_meta = registry
        .binding_meta(binding)
        .expect("binding metadata should exist");
    let descriptor = descriptor_for_binding(binding_meta);
    let bds1_handle = compiler
        .compile_typed_str(binding, "I250/BDS1")
        .expect("compile I250/BDS1");
    let bds1_item_idx = *descriptor
        .selector_entry_item_index
        .get(usize::from(bds1_handle.selector_idx))
        .expect("selector entry item index for I250/BDS1");
    let bds1_frn = frn_for_item_index(descriptor, bds1_item_idx).expect("FRN for I250/BDS1");

    let runtime = runtime_registry();
    let decoder = runtime
        .decoder(Binding::new(48, Edition::new(1, 32)))
        .expect("bind decoder for CAT048/1.32");
    let block = cat048_block_with_i250_single_element(0, 0x40);
    let view = decoder
        .decode_view_block(&block)
        .expect("decode CAT048 block with I250");
    let bds1_raw = view
        .item_raw_by_frn(0, ProfileId::Cat, bds1_frn)
        .expect("raw I250 item should be present");

    let mut slots = vec![None; descriptor.frn_to_item.len()];
    slots[usize::from(bds1_frn)] = Some(bds1_raw);
    let projected = descriptor
        .project_selector_bits(bds1_handle.selector_idx, &slots)
        .expect("repetitive first-element selector projection should succeed");
    assert_eq!(
        field_value_from_bits(projected, &bds1_handle),
        FieldValue::Int(4)
    );

    let mut truncated_slots = vec![None; descriptor.frn_to_item.len()];
    truncated_slots[usize::from(bds1_frn)] = Some(&bds1_raw[..8]);
    assert!(
        descriptor
            .project_selector_bits(bds1_handle.selector_idx, &truncated_slots)
            .is_none(),
        "truncated repetitive selector input must return None"
    );
}

#[test]
fn typed_projection_disambiguates_cat_ref_frn_collision_for_view_and_fallback_apply() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: ProfileId::Cat,
    };
    let binding = binding_for_key(&registry, key);
    let mode3a_handle = compiler
        .compile_typed_str(binding, "I070/MODE3A")
        .expect("compile I070/MODE3A");
    assert_ne!(mode3a_handle.runtime_field_id, RUNTIME_FIELD_ABSENT);

    let mut plan = CompiledTypedExtractionPlan::compile(
        &compiler,
        binding,
        &[RuleSpec {
            selector: "I070/MODE3A".to_owned(),
            target: "typed/mode3a".to_owned(),
        }],
    )
    .expect("typed plan compile");
    assert!(!plan.requires_view_apply);

    let runtime = runtime_registry();
    let decode_binding = cat048_decode_binding_with_ref();
    let bound = runtime
        .decoder(decode_binding)
        .expect("bind decoder for CAT048/1.32 with REF");
    let block = cat_re_block_with_cat_field_1_and_ref_err_payload();
    let view = bound
        .decode_view_block(&block)
        .expect("decode CAT+REF view");
    let item_count = view
        .record_item_count(0)
        .expect("expected one decoded CAT+REF record");

    let mut cat_frn5 = None::<Vec<u8>>;
    let mut ref_frn5 = None::<Vec<u8>>;
    let mut max_frn = 0usize;
    let mut legacy_pairs = Vec::with_capacity(item_count);
    for item_pos in 0..item_count {
        let (profile, frn, raw) = view
            .item_raw_with_profile(0, item_pos)
            .expect("record item should be accessible");
        if frn == 5 {
            match profile {
                ProfileId::Cat => cat_frn5 = Some(raw.to_vec()),
                ProfileId::Ref => ref_frn5 = Some(raw.to_vec()),
            }
        }
        max_frn = max_frn.max(usize::from(frn));
        legacy_pairs.push((frn, raw));
    }
    assert_eq!(cat_frn5.as_deref(), Some(&[0xAA, 0xBB][..]));
    assert_eq!(ref_frn5.as_deref(), Some(&[0xDE, 0xAD, 0xBE][..]));

    let mut legacy_slots = vec![None; max_frn.saturating_add(1)];
    for (frn, raw) in legacy_pairs {
        legacy_slots[usize::from(frn)] = Some(raw);
    }
    assert_eq!(
        legacy_slots.get(5).and_then(|entry| *entry),
        Some(&[0xDE, 0xAD, 0xBE][..])
    );

    let expected_bits = view
        .field_raw(0, mode3a_handle.runtime_field_id)
        .expect("read CAT MODE3A bits")
        .expect("CAT MODE3A should be present");
    let expected_value = field_value_from_bits(
        selector_bits_from_runtime_bits(expected_bits),
        &mode3a_handle,
    );

    let legacy_bits =
        (plan.selector_project_element_bits)(mode3a_handle.selector_idx, &legacy_slots, 0)
            .expect("legacy FRN-only slots should still project bits");
    let legacy_value = field_value_from_bits(legacy_bits, &mode3a_handle);
    assert_ne!(
        legacy_value, expected_value,
        "legacy FRN-only slot collapse would read nested REF bytes for CAT MODE3A"
    );

    let mut view_sink = CollectingTypedSink::default();
    let view_report = plan
        .apply_typed(&view, 0, ApplyOptions::default(), &mut view_sink)
        .expect("typed apply on view");
    assert_eq!(view_report.applied_rules, 1);
    assert_eq!(view_report.skipped_rules, 0);
    let view_mode3a = view_sink
        .values
        .iter()
        .find(|captured| captured.target == "TYPED/MODE3A")
        .expect("view apply should emit MODE3A");
    assert_eq!(view_mode3a.value, expected_value);

    plan.requires_view_apply = true;
    let mut event_sink = CollectingTypedSink::default();
    let (consumed, event_report) = plan
        .apply_typed_to_events(&bound, &block, ApplyOptions::default(), &mut event_sink)
        .expect("typed apply_to_events fallback path");
    assert_eq!(consumed, block.len());
    assert_eq!(event_report.applied_rules, 1);
    assert_eq!(event_report.skipped_rules, 0);
    let event_mode3a = event_sink
        .values
        .iter()
        .find(|captured| captured.target == "TYPED/MODE3A")
        .expect("fallback apply should emit MODE3A");
    assert_eq!(event_mode3a.value, expected_value);
}

#[test]
fn typed_projection_preserves_first_nested_ref_record_in_multi_record_re_payload() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let ref_key = SpecKey {
        category: 48,
        edition_major: 1,
        edition_minor: 13,
        profile: ProfileId::Ref,
    };
    let ref_binding = binding_for_key(&registry, ref_key);
    let ref_field = first_field_matching(&registry, ref_binding, |field| {
        field.has_runtime_field && field.generated_field_id == 1
    });
    let selector = format!("{}/{}", ref_field.item_token, ref_field.field_token);
    let plan = CompiledTypedExtractionPlan::compile(
        &compiler,
        ref_binding,
        &[RuleSpec {
            selector,
            target: "typed/ref".to_owned(),
        }],
    )
    .expect("typed plan compile");

    let runtime = runtime_registry();
    let bound = runtime
        .decoder(cat048_decode_binding_with_ref())
        .expect("bind decoder for CAT048/1.32 with REF");
    let first_block = cat_re_block_with_ref_err_records(&[[0x11, 0x22, 0x33]]);
    let second_block = cat_re_block_with_ref_err_records(&[[0x44, 0x55, 0x66]]);
    let multi_block = cat_re_block_with_ref_err_records(&[[0x11, 0x22, 0x33], [0x44, 0x55, 0x66]]);

    let multi_view = bound
        .decode_view_block(&multi_block)
        .expect("decode multi-record CAT+REF view");
    assert_eq!(multi_view.record_item_count(0), Some(3));
    assert_eq!(
        multi_view.item_raw_by_frn(0, ProfileId::Ref, 5),
        Some(&[0x11, 0x22, 0x33][..])
    );
    let multi_bits = multi_view
        .field_raw(0, ref_field.runtime_field_id)
        .expect("read REF field bits")
        .expect("REF field should be present");
    assert_eq!(multi_bits.bytes(), &[0x11, 0x22, 0x33]);

    let project_value = |block: &[u8]| {
        let view = bound
            .decode_view_block(block)
            .expect("decode CAT+REF view for typed projection");
        let mut sink = CollectingTypedSink::default();
        let report = plan
            .apply_typed(&view, 0, ApplyOptions::default(), &mut sink)
            .expect("typed apply on view");
        assert_eq!(report.applied_rules, 1);
        assert_eq!(report.skipped_rules, 0);
        sink.values
            .iter()
            .find(|captured| captured.target == "TYPED/REF")
            .expect("typed apply should emit REF field")
            .value
            .clone()
    };

    let first_value = project_value(&first_block);
    let second_value = project_value(&second_block);
    let multi_value = project_value(&multi_block);

    assert_eq!(multi_value, first_value);
    assert_ne!(multi_value, second_value);
}

#[test]
fn importer_style_typed_projection_decodes_icao6_and_compound_without_local_glue() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);
    let runtime = runtime_registry();

    let candidates = [
        ("cat062ed1.17", 1u8, 17u8),
        ("cat062ed1.16", 1u8, 16u8),
        ("cat062ed1.12", 1u8, 12u8),
    ];
    let mut found_icao: Option<FieldValue> = None;
    let mut found_compound_adr: Option<FieldValue> = None;
    let mut any_sample = false;
    let mut any_compatible_candidate = false;

    for (stem, edition_major, edition_minor) in candidates {
        let Some(bytes) = load_external_sample(stem) else {
            continue;
        };
        any_sample = true;

        let key = SpecKey {
            category: 62,
            edition_major,
            edition_minor,
            profile: ProfileId::Cat,
        };
        let Some(binding) = try_binding_for_key(&registry, key) else {
            continue;
        };
        let typed_plan = CompiledTypedExtractionPlan::compile(
            &compiler,
            binding,
            &[
                RuleSpec {
                    selector: "I245/CHR".to_owned(),
                    target: "import/icao6".to_owned(),
                },
                RuleSpec {
                    selector: "I380/ADR".to_owned(),
                    target: "import/i380_adr".to_owned(),
                },
            ],
        )
        .expect("typed plan compile for CAT062 sample");

        let decode_binding = Binding::new(62, Edition::new(edition_major, edition_minor));
        let Ok(bound) = runtime.decoder(decode_binding) else {
            continue;
        };
        any_compatible_candidate = true;

        let mut sink = CollectingTypedSink::default();
        let mut offset = 0usize;
        while offset < bytes.len() {
            let Some(block) = exact_data_block_at(&bytes, offset) else {
                break;
            };
            let view = match bound.decode_view_block(block) {
                Ok(view) => view,
                Err(_) => break,
            };
            for record_idx in 0..view.record_count() {
                typed_plan
                    .apply_typed(&view, record_idx, ApplyOptions::default(), &mut sink)
                    .expect("typed apply over CAT062 sample record");
            }
            let consumed = view.block().len();
            if consumed == 0 {
                break;
            }
            offset += consumed;
        }

        for captured in &sink.values {
            if captured.target == "IMPORT/ICAO6" && found_icao.is_none() {
                found_icao = Some(captured.value.clone());
            }
            if captured.target == "IMPORT/I380_ADR" && found_compound_adr.is_none() {
                found_compound_adr = Some(captured.value.clone());
            }
        }
        if found_icao.is_some() && found_compound_adr.is_some() {
            break;
        }
    }

    if !any_sample {
        eprintln!("skipping CAT062 typed projection importer test (missing external sample data)");
        return;
    }
    if !any_compatible_candidate {
        eprintln!(
            "skipping CAT062 typed projection importer test (no matching sample/binding edition)"
        );
        return;
    }

    let Some(icao_value) = found_icao else {
        eprintln!(
            "skipping CAT062 typed projection importer test (no I245/CHR occurrence in samples)"
        );
        return;
    };
    match icao_value {
        FieldValue::Icao6String(value) => {
            assert!(
                !value.is_empty(),
                "typed projection should decode non-empty ICAO six-bit text"
            );
        }
        other => panic!("expected ICAO six-bit string value, got {other:?}"),
    }

    let Some(compound_value) = found_compound_adr else {
        eprintln!(
            "skipping CAT062 typed projection importer test (no I380/ADR occurrence in samples)"
        );
        return;
    };
    match compound_value {
        FieldValue::Hex(value) => {
            assert!(
                !value.is_empty() && value.chars().all(|ch| ch.is_ascii_hexdigit()),
                "typed projection should decode I380/ADR as hex string"
            );
        }
        other => panic!("expected I380/ADR hex value, got {other:?}"),
    }
}

#[test]
fn typed_projection_projects_extended_report_flag_selectors_for_known_bindings() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);

    struct SelectorCase {
        key: SpecKey,
        selector: &'static str,
    }

    let cases = [
        SelectorCase {
            key: SpecKey {
                category: 20,
                edition_major: 1,
                edition_minor: 10,
                profile: ProfileId::Cat,
            },
            selector: "I020/SSR",
        },
        SelectorCase {
            key: SpecKey {
                category: 20,
                edition_major: 1,
                edition_minor: 10,
                profile: ProfileId::Cat,
            },
            selector: "I020/MS",
        },
        SelectorCase {
            key: SpecKey {
                category: 20,
                edition_major: 1,
                edition_minor: 10,
                profile: ProfileId::Cat,
            },
            selector: "I020/RAB",
        },
        SelectorCase {
            key: SpecKey {
                category: 20,
                edition_major: 1,
                edition_minor: 10,
                profile: ProfileId::Cat,
            },
            selector: "I020/SPI",
        },
        SelectorCase {
            key: SpecKey {
                category: 20,
                edition_major: 1,
                edition_minor: 10,
                profile: ProfileId::Cat,
            },
            selector: "I020/SIM",
        },
        SelectorCase {
            key: SpecKey {
                category: 20,
                edition_major: 1,
                edition_minor: 10,
                profile: ProfileId::Cat,
            },
            selector: "I020/TST",
        },
        SelectorCase {
            key: SpecKey {
                category: 48,
                edition_major: 1,
                edition_minor: 30,
                profile: ProfileId::Cat,
            },
            selector: "I020/TYP",
        },
        SelectorCase {
            key: SpecKey {
                category: 48,
                edition_major: 1,
                edition_minor: 30,
                profile: ProfileId::Cat,
            },
            selector: "I020/SIM",
        },
        SelectorCase {
            key: SpecKey {
                category: 48,
                edition_major: 1,
                edition_minor: 30,
                profile: ProfileId::Cat,
            },
            selector: "I020/SPI",
        },
        SelectorCase {
            key: SpecKey {
                category: 48,
                edition_major: 1,
                edition_minor: 30,
                profile: ProfileId::Cat,
            },
            selector: "I020/RAB",
        },
        SelectorCase {
            key: SpecKey {
                category: 48,
                edition_major: 1,
                edition_minor: 30,
                profile: ProfileId::Cat,
            },
            selector: "I020/TST",
        },
        SelectorCase {
            key: SpecKey {
                category: 62,
                edition_major: 1,
                edition_minor: 17,
                profile: ProfileId::Cat,
            },
            selector: "I080/SPI",
        },
        SelectorCase {
            key: SpecKey {
                category: 62,
                edition_major: 1,
                edition_minor: 17,
                profile: ProfileId::Cat,
            },
            selector: "I080/SIM",
        },
        SelectorCase {
            key: SpecKey {
                category: 21,
                edition_major: 2,
                edition_minor: 4,
                profile: ProfileId::Cat,
            },
            selector: "I040/RAB",
        },
        SelectorCase {
            key: SpecKey {
                category: 21,
                edition_major: 2,
                edition_minor: 4,
                profile: ProfileId::Cat,
            },
            selector: "I040/SIM",
        },
        SelectorCase {
            key: SpecKey {
                category: 21,
                edition_major: 2,
                edition_minor: 4,
                profile: ProfileId::Cat,
            },
            selector: "I040/TST",
        },
        SelectorCase {
            key: SpecKey {
                category: 21,
                edition_major: 2,
                edition_minor: 4,
                profile: ProfileId::Cat,
            },
            selector: "I200/SS",
        },
    ];

    let raw_item = [0xFFu8; 16];
    for case in cases {
        let binding = binding_for_key(&registry, case.key);
        let binding_meta = registry
            .binding_meta(binding)
            .expect("binding metadata should exist");
        let descriptor = descriptor_for_binding(binding_meta);
        let handle = compiler
            .compile_typed_str(binding, case.selector)
            .unwrap_or_else(|err| panic!("compile_typed_str failed for {}: {err}", case.selector));
        let selector_idx = usize::from(handle.selector_idx);
        let item_idx = *descriptor
            .selector_entry_item_index
            .get(selector_idx)
            .unwrap_or_else(|| {
                panic!(
                    "selector entry item index missing for selector {} at idx {}",
                    case.selector, selector_idx
                )
            });
        let frn = frn_for_item_index(descriptor, item_idx).unwrap_or_else(|| {
            panic!(
                "FRN mapping missing for selector {} item_idx {}",
                case.selector, item_idx
            )
        });
        let mut slots = vec![None; descriptor.frn_to_item.len()];
        slots[usize::from(frn)] = Some(raw_item.as_slice());
        let bits = descriptor
            .project_selector_bits(handle.selector_idx, &slots)
            .unwrap_or_else(|| panic!("selector_project_bits returned None for {}", case.selector));
        assert!(
            bits.bit_len() > 0,
            "projected bit length must be non-zero for {}",
            case.selector
        );
        if handle.bit_len_hint > 0 {
            assert_eq!(
                bits.bit_len(),
                handle.bit_len_hint,
                "projected bit length should match typed bit_len_hint for {}",
                case.selector
            );
        }
        let value = field_value_from_bits(bits, &handle);
        let truthy = match value {
            FieldValue::Bool(flag) => flag,
            FieldValue::Int(num) => num != 0,
            FieldValue::Float(num) => num != 0.0,
            _ => false,
        };
        assert!(truthy, "expected truthy typed value for {}", case.selector);
    }
}

#[test]
fn typed_projection_decodes_wrapped_unsigned_fl_as_signed_two_complement() {
    let handle = TypedFieldHandle {
        binding: BindingRef(0),
        profile: ProfileId::Cat,
        selector_idx: 0,
        runtime_field_id: RUNTIME_FIELD_ABSENT,
        encoding: FieldEncodingKind::Float,
        signedness: FieldSignedness::Unsigned,
        unit: Some("FL".to_owned()),
        scale_bits: Some(0.25f64.to_bits()),
        constraints: 0,
        bit_len_hint: 14,
    };
    let raw = [0xFF, 0xFC];
    let value = field_value_from_bits(SelectorBitSlice::new(&raw, 0, 14), &handle);
    assert_eq!(value, FieldValue::Float(-0.25));
}

#[test]
fn typed_projection_marks_empty_icao6_payload_as_missing_value() {
    let handle = TypedFieldHandle {
        binding: BindingRef(0),
        profile: ProfileId::Cat,
        selector_idx: 0,
        runtime_field_id: RUNTIME_FIELD_ABSENT,
        encoding: FieldEncodingKind::Icao6String,
        signedness: FieldSignedness::Unknown,
        unit: None,
        scale_bits: None,
        constraints: 0,
        bit_len_hint: 48,
    };
    let raw = [0u8; 6];
    let value = field_value_from_bits(SelectorBitSlice::new(&raw, 0, 48), &handle);
    assert_eq!(value, FieldValue::Icao6String(String::new()));
    assert!(typed_value_is_empty_icao6(&value));
}

#[test]
fn selector_metadata_marks_common_target_identification_paths_as_icao6() {
    let registry = MetaRegistry::from_generated(&REGISTRY).expect("index build");
    let compiler = SelectorCompiler::new(&registry);

    let cases = [
        (
            SpecKey {
                category: 48,
                edition_major: 1,
                edition_minor: 32,
                profile: ProfileId::Cat,
            },
            "I240/I240",
        ),
        (
            SpecKey {
                category: 21,
                edition_major: 2,
                edition_minor: 7,
                profile: ProfileId::Cat,
            },
            "I170/I170",
        ),
        (
            SpecKey {
                category: 62,
                edition_major: 1,
                edition_minor: 21,
                profile: ProfileId::Cat,
            },
            "I380/ID",
        ),
    ];

    for (key, selector) in cases {
        let binding = binding_for_key(&registry, key);
        let handle = compiler
            .compile_typed_str(binding, selector)
            .unwrap_or_else(|err| panic!("compile_typed_str failed for {selector}: {err}"));
        assert_eq!(
            handle.encoding,
            FieldEncodingKind::Icao6String,
            "selector {selector} should decode as ICAO six-bit string"
        );
    }
}
