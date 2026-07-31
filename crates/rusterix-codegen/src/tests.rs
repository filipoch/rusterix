use super::*;
use crate::cli::parse_args;
use crate::render::{render_module, render_registry};
use serde_json::json;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
mod test_fixtures {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/support/fixtures.rs"
    ));
}
use test_fixtures::{
    cat_single_item_fixture_spec, cat_two_item_fixture_spec, raw_element_rule,
    ref_single_item_fixture_spec, ref_two_item_fixture_spec, typed_ir_variation_fixture_spec,
};

const EXPECTED_CAT_SPEC_PATH: &str = "specs/cat048-1.32.definition.json";
const EXPECTED_CAT_CATEGORY: u8 = 48;
const EXPECTED_CAT_EDITION_MAJOR: u8 = 1;
const EXPECTED_CAT_EDITION_MINOR: u8 = 32;
const EXPECTED_CAT_PROFILE: InternalProfile = InternalProfile::Cat;
const EXPECTED_REF_SPEC_PATH: &str = "specs/cat048-ref-1.13.definition.json";
const EXPECTED_REF_CATEGORY: u8 = 48;
const EXPECTED_REF_EDITION_MAJOR: u8 = 1;
const EXPECTED_REF_EDITION_MINOR: u8 = 13;
const EXPECTED_REF_PROFILE: InternalProfile = InternalProfile::Ref;

fn repo_workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn missing_cwd() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("current time should be after epoch")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "rusterix-codegen-non-workspace-{}-{nonce}",
        std::process::id()
    ))
}

fn fresh_temp_workspace(name: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("current time should be after epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "rusterix-codegen-{name}-{}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).expect("temporary workspace root should be creatable");
    path
}

fn copy_workspace_file(workspace_root: &Path, relative_path: &str) {
    let source = repo_workspace_root().join(relative_path);
    let target = workspace_root.join(relative_path);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).expect("temporary workspace parent should be creatable");
    }
    std::fs::copy(&source, &target).unwrap_or_else(|err| {
        panic!(
            "failed to copy `{}` into temporary workspace: {err}",
            source.display()
        )
    });
}

fn nested_couplings_const_block<'a>(registry: &'a str, const_name: &str) -> &'a str {
    let marker = format!("const {const_name}: &[NestedDecodeCoupling] = &[");
    let start = registry
        .find(&marker)
        .unwrap_or_else(|| panic!("missing marker: {marker}"));
    let tail = &registry[start..];
    let end = tail
        .find("];")
        .expect("nested coupling const block should terminate with ];")
        + 2;
    &tail[..end]
}

#[test]
fn accepts_help_flag() {
    let args = vec!["--help".to_string()];
    assert!(matches!(parse_args(args.into_iter()), Ok(Command::Help)));
}

#[test]
fn rejects_unknown_flag() {
    let args = vec!["--unknown".to_string(), "x".to_string()];
    let err = parse_args(args.into_iter()).unwrap_err();
    assert!(err.contains("unsupported argument"));
}

#[test]
fn parses_all_categories_flag() {
    let args = vec!["--all-categories".to_string()];
    let parsed = parse_args(args.into_iter()).expect("all-categories mode should parse");
    assert!(matches!(
        parsed,
        Command::GenerateAll { upstream_rev: None }
    ));
}

#[test]
fn rejects_mixed_all_categories_and_single_target_args() {
    let args = vec![
        "--all-categories".to_string(),
        "--spec".to_string(),
        EXPECTED_CAT_SPEC_PATH.to_string(),
    ];
    let err = parse_args(args.into_iter()).unwrap_err();
    assert!(err.contains("cannot be combined"));
}

#[test]
fn context_free_inner_accepts_dependent_default_branch() {
    let rule = json!({
        "tag": "Dependent",
        "contents": {
            "path": [["010"]],
            "cases": [
                [["x"], {"tag": "Element", "contents": {"bitSize": 8, "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}}}]
            ],
            "default": {"tag": "Group", "contents": []}
        }
    });

    let selected = crate::lowering::context_free_inner(&rule, "$.rule")
        .expect("dependent default should select");
    let selected_tag = crate::lowering::expect_tagged(selected, "$.selected")
        .expect("selected branch should be tagged")
        .tag;
    assert_eq!(selected_tag, "Group");
}

#[test]
fn context_free_inner_accepts_dependent_first_case_fallback() {
    let rule = json!({
        "tag": "Dependent",
        "contents": {
            "path": [["010"]],
            "cases": [
                [["x"], {"tag": "Element", "contents": {"bitSize": 8, "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}}}]
            ],
            "default": null
        }
    });

    let selected = crate::lowering::context_free_inner(&rule, "$.rule")
        .expect("dependent case fallback should select");
    let selected_tag = crate::lowering::expect_tagged(selected, "$.selected")
        .expect("selected branch should be tagged")
        .tag;
    assert_eq!(selected_tag, "Element");
}

#[test]
fn enforces_fixed_contract_values() {
    let args = vec![
        "--spec".to_string(),
        "specs/not-supported.json".to_string(),
        "--category".to_string(),
        "48".to_string(),
        "--edition".to_string(),
        "1.32".to_string(),
        "--profile".to_string(),
        "cat".to_string(),
    ];
    let err = parse_args(args.into_iter()).unwrap_err();
    assert!(err.contains("unsupported --spec"));
}

#[test]
fn accepts_ref_contract_values() {
    let args = vec![
        "--spec".to_string(),
        EXPECTED_REF_SPEC_PATH.to_string(),
        "--category".to_string(),
        EXPECTED_REF_CATEGORY.to_string(),
        "--edition".to_string(),
        format!("{EXPECTED_REF_EDITION_MAJOR}.{EXPECTED_REF_EDITION_MINOR}"),
        "--profile".to_string(),
        EXPECTED_REF_PROFILE.as_str().to_string(),
    ];

    let command = parse_args(args.into_iter()).expect("REF tuple should be accepted");
    let Command::Generate { invocation, target } = command else {
        panic!("expected generation command");
    };
    assert_eq!(invocation.spec_path, EXPECTED_REF_SPEC_PATH);
    assert_eq!(invocation.category, EXPECTED_REF_CATEGORY);
    assert_eq!(invocation.edition_major, EXPECTED_REF_EDITION_MAJOR);
    assert_eq!(invocation.edition_minor, EXPECTED_REF_EDITION_MINOR);
    assert_eq!(invocation.profile, EXPECTED_REF_PROFILE);
    assert_eq!(target.spec_path, EXPECTED_REF_SPEC_PATH);
    assert_eq!(target.category, EXPECTED_REF_CATEGORY);
    assert_eq!(target.edition_major, EXPECTED_REF_EDITION_MAJOR);
    assert_eq!(target.edition_minor, EXPECTED_REF_EDITION_MINOR);
    assert_eq!(target.profile, EXPECTED_REF_PROFILE);
}

#[test]
fn rejects_ref_profile_mismatch() {
    let args = vec![
        "--spec".to_string(),
        EXPECTED_REF_SPEC_PATH.to_string(),
        "--category".to_string(),
        EXPECTED_REF_CATEGORY.to_string(),
        "--edition".to_string(),
        format!("{EXPECTED_REF_EDITION_MAJOR}.{EXPECTED_REF_EDITION_MINOR}"),
        "--profile".to_string(),
        EXPECTED_CAT_PROFILE.as_str().to_string(),
    ];
    let err = parse_args(args.into_iter()).unwrap_err();
    assert!(err.contains("unsupported --profile"));
}

#[test]
fn fingerprint_matches_contract_vector() {
    let got = fingerprint_sha256(&[("spec", b"abc")]);
    let expected: [u8; 32] = [
        0xf9, 0xce, 0x6a, 0xfe, 0xbe, 0x3f, 0x33, 0x89, 0x89, 0x9d, 0x8b, 0x6b, 0x3c, 0xca, 0xfd,
        0xc3, 0x9d, 0x0f, 0x0f, 0xf6, 0x5e, 0x34, 0x0a, 0x45, 0x5a, 0xdd, 0xdb, 0x79, 0xbf, 0xf9,
        0xe5, 0x6d,
    ];
    assert_eq!(got, expected);
}

#[test]
fn fingerprint_builder_separates_chunk_boundaries() {
    let mut from_original_paths = FingerprintBuilder::new();
    from_original_paths.update_spec(b"cat");
    from_original_paths.update_spec(b"ref");
    let got_original_paths = from_original_paths.finish();

    let mut from_renamed_paths = FingerprintBuilder::new();
    from_renamed_paths.update_spec(b"catref");
    let got_renamed_paths = from_renamed_paths.finish();

    assert_ne!(got_original_paths, got_renamed_paths);
    assert_eq!(
        got_original_paths,
        fingerprint_sha256(&[("spec", b"cat"), ("spec", b"ref")])
    );
}

#[test]
fn fingerprint_builder_includes_typed_alias_policy() {
    let default_policy = TypedAliasOverrides::default().canonical_fingerprint_bytes();
    let explicit_policy = TypedAliasOverrides::parse_str(
        r#"[[rule]]
match = { profile = "cat", category = 48, frn = 7, item = "040" }
item_alias = "measured_position"
frn_alias = "MEASURED_POSITION"
"#,
    )
    .expect("explicit override TOML should parse")
    .canonical_fingerprint_bytes();

    let mut default_fingerprint = FingerprintBuilder::new();
    default_fingerprint.update_spec(b"cat");
    default_fingerprint.update_typed_alias_policy(&default_policy);

    let mut explicit_fingerprint = FingerprintBuilder::new();
    explicit_fingerprint.update_spec(b"cat");
    explicit_fingerprint.update_typed_alias_policy(&explicit_policy);

    assert_ne!(default_fingerprint.finish(), explicit_fingerprint.finish());
}

#[test]
fn typed_alias_policy_source_ref_tracks_effective_policy() {
    let default_ref = typed_alias_policy_source_ref(
        TYPED_ALIAS_OVERRIDES_PATH,
        &TypedAliasOverrides::default().canonical_fingerprint_bytes(),
    );
    let empty_ref = typed_alias_policy_source_ref(
        TYPED_ALIAS_OVERRIDES_PATH,
        &TypedAliasOverrides::parse_str("")
            .expect("empty override TOML should parse")
            .canonical_fingerprint_bytes(),
    );
    let explicit_ref = typed_alias_policy_source_ref(
        TYPED_ALIAS_OVERRIDES_PATH,
        &TypedAliasOverrides::parse_str(
            r#"[[rule]]
match = { profile = "cat", category = 48, frn = 7, item = "040" }
item_alias = "measured_position"
frn_alias = "MEASURED_POSITION"
"#,
        )
        .expect("explicit override TOML should parse")
        .canonical_fingerprint_bytes(),
    );

    assert_eq!(default_ref, empty_ref);
    assert_ne!(default_ref, explicit_ref);
    assert!(explicit_ref.starts_with(TYPED_ALIAS_OVERRIDES_PATH));
    assert!(explicit_ref.contains(";sha256="));
}

#[test]
fn lowering_builds_deterministic_indexes_for_minimal_spec() {
    let spec = cat_two_item_fixture_spec();

    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered_a = lower_spec(&spec, &invocation).expect("lowering should succeed");
    let lowered_b = lower_spec(&spec, &invocation).expect("lowering should be deterministic");
    assert_eq!(lowered_a, lowered_b);
    assert_eq!(lowered_a.items.len(), 2);
    assert_eq!(lowered_a.frn_to_item, vec![u16::MAX, 0, 1]);
    assert_eq!(lowered_a.items[0].fixed_size_bytes, 1);
    assert!(!lowered_a.items[0].variable);
    assert!(lowered_a.items[1].variable_plan.is_some());
    assert_eq!(lowered_a.fields.len(), 1);
    assert_eq!(lowered_a.fields[0].field_name, "I010.A");
}

#[test]
fn lowering_supports_asterix_expansion_root_for_ref_contract() {
    let spec = ref_two_item_fixture_spec("REF fixture");

    let invocation = Invocation {
        spec_path: EXPECTED_REF_SPEC_PATH.to_string(),
        category: EXPECTED_REF_CATEGORY,
        edition_major: EXPECTED_REF_EDITION_MAJOR,
        edition_minor: EXPECTED_REF_EDITION_MINOR,
        profile: EXPECTED_REF_PROFILE,
        upstream_rev: None,
    };

    let lowered = lower_spec(&spec, &invocation).expect("REF lowering should succeed");
    assert_eq!(lowered.schema_epoch, REF_SCHEMA_EPOCH);
    assert_eq!(lowered.profile, EXPECTED_REF_PROFILE);
    assert_eq!(lowered.items.len(), 2);
    assert_eq!(lowered.frn_to_item, vec![u16::MAX, 0, 1]);
    assert!(!lowered.items[0].variable);
    assert!(lowered.items[1].variable);
}

#[test]
fn typed_ir_variation_family_mapping_is_deterministic() {
    let spec = typed_ir_variation_fixture_spec();
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered_a = lower_spec(&spec, &invocation).expect("typed variation fixture should lower");
    let lowered_b = lower_spec(&spec, &invocation)
        .expect("typed variation fixture should lower deterministically");
    assert_eq!(lowered_a.typed, lowered_b.typed);

    let families: Vec<TypedVariationFamily> = lowered_a
        .typed
        .items
        .iter()
        .map(|item| item.variation)
        .collect();
    assert_eq!(
        families,
        vec![
            TypedVariationFamily::Fixed,
            TypedVariationFamily::Group,
            TypedVariationFamily::Compound,
            TypedVariationFamily::Extended,
            TypedVariationFamily::RepetitiveRegular,
            TypedVariationFamily::RepetitiveFx,
            TypedVariationFamily::Explicit,
            TypedVariationFamily::Dependent
        ]
    );

    let typed_variation_fixed = families.contains(&TypedVariationFamily::Fixed);
    let typed_variation_group = families.contains(&TypedVariationFamily::Group);
    let typed_variation_compound = families.contains(&TypedVariationFamily::Compound);
    let typed_variation_extended = families.contains(&TypedVariationFamily::Extended);
    let typed_variation_repetitive_regular =
        families.contains(&TypedVariationFamily::RepetitiveRegular);
    let typed_variation_repetitive_fx = families.contains(&TypedVariationFamily::RepetitiveFx);
    let typed_variation_explicit = families.contains(&TypedVariationFamily::Explicit);
    let typed_variation_dependent = families.contains(&TypedVariationFamily::Dependent);
    assert!(typed_variation_fixed);
    assert!(typed_variation_group);
    assert!(typed_variation_compound);
    assert!(typed_variation_extended);
    assert!(typed_variation_repetitive_regular);
    assert!(typed_variation_repetitive_fx);
    assert!(typed_variation_explicit);
    assert!(typed_variation_dependent);

    let dependent_meta = lowered_a
        .typed
        .items
        .iter()
        .find(|item| item.item_name == "9DEP")
        .and_then(|item| item.dependent.as_ref())
        .expect("dependent item should carry dependent metadata");
    assert_eq!(dependent_meta.selected_family, TypedVariationFamily::Group);
    assert_eq!(dependent_meta.case_count, 1);
    assert!(dependent_meta.has_default_branch);
    assert_eq!(
        dependent_meta.fallback_mode,
        TypedDependentFallbackMode::TypedWhenStableRawOpaque
    );

    let repetitive_regular_item = lowered_a
        .typed
        .items
        .iter()
        .find(|item| item.item_name == "RRG")
        .expect("repetitive-regular item should exist");
    let repetitive_regular_field = repetitive_regular_item
        .fields
        .iter()
        .find(|field| field.path == "IRRG[]")
        .expect("repetitive-regular field should exist");
    let repetitive_regular_projection = repetitive_regular_field
        .projection
        .as_ref()
        .expect("repetitive-regular field should carry projection metadata");
    assert!(
        repetitive_regular_projection
            .steps
            .iter()
            .all(|step| !matches!(step, TypedProjectionStep::RepetitiveRegularFirst { .. })),
        "top-level repetitive-regular typed projection must not re-enter REP8 on element slices"
    );
}

#[test]
fn typed_ir_doc_and_symbol_metadata_are_stable() {
    let spec = typed_ir_variation_fixture_spec();
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered = lower_spec(&spec, &invocation).expect("typed variation fixture should lower");
    assert_eq!(
        lowered.typed.naming_policy,
        crate::typed::typed_naming_policy()
    );
    assert_eq!(lowered.typed.doc_policy, crate::typed::typed_doc_policy());

    let fixed_item = lowered
        .typed
        .items
        .iter()
        .find(|item| item.item_name == "type")
        .expect("fixed item should exist");
    assert_eq!(fixed_item.doc.source, TypedDocSource::Title);
    assert_eq!(fixed_item.doc.summary, "Fixed Item");
    assert_eq!(fixed_item.doc.text, "Fixed Item\n\nDefinition: ignored");
    assert_eq!(fixed_item.symbol.final_identifier, "r#type");
    assert_eq!(fixed_item.symbol.collision_index, 1);
    assert!(fixed_item.symbol.keyword_escaped);

    let group_item = lowered
        .typed
        .items
        .iter()
        .find(|item| item.item_name == "Type")
        .expect("group item should exist");
    assert_eq!(group_item.doc.source, TypedDocSource::Definition);
    assert_eq!(group_item.doc.text, "Group\ndefinition");
    assert_eq!(group_item.symbol.final_identifier, "type_2");
    assert_eq!(group_item.symbol.collision_index, 2);

    let explicit_item = lowered
        .typed
        .items
        .iter()
        .find(|item| item.item_name == "EXP")
        .expect("explicit item should exist");
    assert_eq!(explicit_item.doc.source, TypedDocSource::Fallback);
    assert_eq!(
        explicit_item.doc.text,
        "No documentation available for IEXP."
    );

    let dep_item = lowered
        .typed
        .items
        .iter()
        .find(|item| item.item_name == "9DEP")
        .expect("dependent item should exist");
    assert_eq!(dep_item.symbol.final_identifier, "i9dep");
    assert_eq!(dep_item.doc.source, TypedDocSource::Description);
    assert_eq!(dep_item.doc.text, "dependent item");

    let fixed_field = fixed_item
        .fields
        .iter()
        .find(|field| field.path == "Itype")
        .expect("fixed element field should be present");
    assert_eq!(fixed_field.doc.source, TypedDocSource::Title);
    assert_eq!(fixed_field.doc.summary, "Fixed Item");
    assert_eq!(fixed_field.doc.text, "Fixed Item\n\nDefinition: ignored");
    assert_eq!(fixed_field.quantity.unit.as_deref(), Some("s"));
    assert_eq!(fixed_field.quantity.signedness.as_deref(), Some("Unsigned"));
    assert_eq!(fixed_field.quantity.string_kind, None);
    assert_eq!(fixed_field.quantity.constraint_count, 1);
    assert!(
        fixed_field
            .quantity
            .lsb
            .as_deref()
            .is_some_and(|value| value.contains("NumInt"))
    );

    let group_field = group_item
        .fields
        .iter()
        .find(|field| field.path == "IType.type")
        .expect("group field should be present");
    assert_eq!(group_field.doc.source, TypedDocSource::Title);
    assert_eq!(group_field.doc.summary, "Field title");
    assert_eq!(
        group_field.doc.text,
        "Field title\n\nDefinition: field-definition"
    );
}

#[test]
fn typed_symbol_scope_normalizes_keywords_and_collisions() {
    let mut scope = SymbolScope::default();
    let first = scope
        .assign("Type")
        .expect("first symbol assignment should succeed");
    let second = scope
        .assign("type")
        .expect("second symbol assignment should succeed");
    let digit_prefixed = scope
        .assign("9-value")
        .expect("digit-prefixed symbol assignment should succeed");
    let gen_keyword = scope
        .assign("gen")
        .expect("reserved keyword assignment should succeed");

    assert_eq!(first.normalized_base, "type");
    assert_eq!(first.final_identifier, "r#type");
    assert_eq!(first.collision_index, 1);
    assert!(first.keyword_escaped);

    assert_eq!(second.normalized_base, "type");
    assert_eq!(second.final_identifier, "type_2");
    assert_eq!(second.collision_index, 2);
    assert!(!second.keyword_escaped);

    assert_eq!(digit_prefixed.normalized_base, "i9_value");
    assert_eq!(digit_prefixed.final_identifier, "i9_value");

    assert_eq!(gen_keyword.normalized_base, "gen");
    assert_eq!(gen_keyword.final_identifier, "r#gen");
    assert!(gen_keyword.keyword_escaped);
}

#[test]
fn lowering_rejects_fspec_lengths_above_supported_bound_without_u8_wrap() {
    let oversize_fspec_bytes = 10usize;
    let uap_entry_count = oversize_fspec_bytes * 7 - 6;
    let mut uap_entries = Vec::with_capacity(uap_entry_count);
    for _ in 0..uap_entry_count {
        uap_entries.push(json!({"tag": "UapItemSpare", "contents": []}));
    }

    let spec = json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Oversized FSPEC fixture",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": uap_entries
            },
            "catalogue": []
        }
    });

    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let err = lower_spec(&spec, &invocation).expect_err("oversized FSPEC should fail");
    assert!(err.contains("FSPEC byte length"));
    assert!(err.contains("exceeds supported bound 9"));
}

fn compound_presence_map_fixture_spec(subitem_count: usize) -> serde_json::Value {
    let mut subitems = Vec::with_capacity(subitem_count);
    for idx in 0..subitem_count {
        subitems.push(json!({
            "name": format!("sub-{idx}"),
            "rule": raw_element_rule(8)
        }));
    }

    json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Compound presence-map fixture",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": [{"tag": "UapItem", "contents": "CMP"}]
            },
            "catalogue": [{
                "name": "CMP",
                "documentation": {"remark": null},
                "rule": {
                    "tag": "ContextFree",
                    "contents": {
                        "tag": "Compound",
                        "contents": subitems
                    }
                }
            }]
        }
    })
}

#[test]
fn lowering_keeps_compound_presence_map_bound_independent_from_fspec_bound() {
    let spec = compound_presence_map_fixture_spec(64);
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered = lower_spec(&spec, &invocation).expect("10-byte compound map should lower");
    assert_eq!(lowered.max_fspec_bytes, 1);

    let plan = lowered.items[0]
        .variable_plan
        .as_ref()
        .expect("compound item should have a variable plan");
    let PlanAstOp::TakeCompound {
        max_map_bytes,
        subitems,
    } = &plan[0]
    else {
        panic!("compound item should lower to TakeCompound");
    };
    assert_eq!(*max_map_bytes, 10);
    assert_eq!(subitems.len(), 64);
}

#[test]
fn lowering_rejects_compound_presence_maps_above_compound_bound() {
    let spec = compound_presence_map_fixture_spec(225);
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let err = lower_spec(&spec, &invocation).expect_err("33-byte compound map should fail");
    assert!(err.contains("Compound requires 33 presence-map bytes"));
    assert!(err.contains("exceeds v1 max of 32"));
}

#[test]
fn lowering_rejects_uaps_with_case_specific_frn_mappings() {
    let spec = json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Uaps mismatch",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uaps",
                "contents": {
                    "cases": [
                        [
                            "mode-a",
                            [
                                {"tag": "UapItem", "contents": "001"},
                                {"tag": "UapItem", "contents": "010"}
                            ]
                        ],
                        [
                            "mode-b",
                            [
                                {"tag": "UapItemSpare", "contents": []},
                                {"tag": "UapItem", "contents": "010"}
                            ]
                        ]
                    ],
                    "selector": {
                        "item": ["010"],
                        "cases": [
                            [0, "mode-a"],
                            [1, "mode-b"]
                        ]
                    }
                }
            },
            "catalogue": [
                {
                    "name": "001",
                    "documentation": {"remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Element",
                            "contents": {
                                "bitSize": 8,
                                "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}
                            }
                        }
                    }
                },
                {
                    "name": "010",
                    "documentation": {"remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Element",
                            "contents": {
                                "bitSize": 8,
                                "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}
                            }
                        }
                    }
                }
            ]
        }
    });
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let err = lower_spec(&spec, &invocation).expect_err("case-specific UAP should fail");
    assert!(
        err.contains("selector-aware decoding requires identical FRN mapping up to selector FRN")
    );
}

#[test]
fn lowering_marks_uap_rfs_slots_with_explicit_rfs_invalid_kind() {
    let spec = json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Uap RFS",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": [
                    {"tag": "UapItemRFS", "contents": []}
                ]
            },
            "catalogue": []
        }
    });
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered = lower_spec(&spec, &invocation).expect("RFS slot should lower");
    let run = lowered.fspec_dispatch_lut[0][usize::from(0x80_u8)];
    assert_eq!(run.invalid, IrFspecDispatchInvalid::Rfs);
    assert_eq!(run.invalid_frn, 1);
}

#[test]
fn rendered_module_and_registry_are_byte_identical_for_same_input() {
    let spec = cat_single_item_fixture_spec("Render fixture");

    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered_a = lower_spec(&spec, &invocation).expect("lowering should succeed");
    let lowered_b = lower_spec(&spec, &invocation).expect("lowering should remain stable");
    let module_a = render_module(&lowered_a).expect("module render should succeed");
    let module_b = render_module(&lowered_b).expect("module render should remain stable");
    assert_eq!(module_a, module_b);
    assert!(module_a.contains("pub const SELECTOR_ITEM_TOKEN: &[&str] = &["));
    assert!(module_a.contains("pub const SELECTOR_FIELD_TOKEN: &[&str] = &["));
    assert!(module_a.contains("pub const SELECTOR_FIELD_PATH: &[&str] = &["));
    assert!(module_a.contains("I010/I010"));

    let spec_bytes = serde_json::to_vec(&spec).expect("fixture should serialize");
    let fingerprint = fingerprint_sha256(&[("spec", &spec_bytes)]);
    let source_ref = format!(
        "{EXPECTED_CAT_SPEC_PATH};schema={CAT_SCHEMA_EPOCH};upstream=unknown|{}",
        typed_alias_policy_source_ref(
            TYPED_ALIAS_OVERRIDES_PATH,
            &TypedAliasOverrides::default().canonical_fingerprint_bytes()
        )
    );
    let registry_a = render_registry(std::slice::from_ref(&lowered_a), fingerprint, &source_ref)
        .expect("registry render should succeed");
    let registry_b = render_registry(std::slice::from_ref(&lowered_b), fingerprint, &source_ref)
        .expect("registry render should remain stable");
    assert_eq!(registry_a, registry_b);
    assert!(registry_a.contains("selector_binding_aliases"));
    assert!(registry_a.contains("selector_item_tokens"));
    assert!(registry_a.contains("selector_field_tokens"));
    assert!(registry_a.contains("selector_field_paths"));
}

#[test]
fn rendered_typed_module_is_byte_identical_and_contains_expected_access_patterns() {
    let spec = typed_ir_variation_fixture_spec();
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered_a = lower_spec(&spec, &invocation).expect("typed render fixture should lower");
    let lowered_b =
        lower_spec(&spec, &invocation).expect("typed render fixture should lower again");
    let typed_a = crate::render::render_typed_module(&lowered_a);
    let typed_b = crate::render::render_typed_module(&lowered_b);
    assert_eq!(typed_a, typed_b);

    assert!(typed_a.contains("pub struct TypedRecordBuilder"));
    assert!(typed_a.contains("impl TypedRecordBuilder"));
    assert!(typed_a.contains("pub struct TypedRecord {"));
    assert!(typed_a.contains("pub fn as_ref(&self) -> TypedRecordRef<'_>"));
    assert!(typed_a.contains("impl TypedRecord {"));
    assert!(typed_a.contains("self.as_ref().r#type()"));
    assert!(typed_a.contains("self.as_ref().type_2()"));
    assert!(typed_a.contains("pub fn r#type_mut(&mut self) -> TypeEditor<'_>"));
    assert!(typed_a.contains("pub fn type_2_mut(&mut self) -> Type2Editor<'_>"));
    assert!(typed_a.contains("pub struct TypeEditor<'a>"));
    assert!(!typed_a.contains("pub fn done(self) -> &'a mut TypedRecord"));
    assert!(typed_a.contains("impl crate::typed::TypedRecordProvider for TypedRecord"));
    assert!(!typed_a.contains("pub use crate::typed::TypedRecord;"));
    assert!(typed_a.contains(
        "pub const BINDING: crate::typed::Binding = crate::typed::Binding::cat(48, 1, 32);"
    ));
    assert!(typed_a.contains("pub const FRN_TYPE: u16 = 1;"));
    assert!(typed_a.contains("pub const FRN_TYPE_2: u16 = 2;"));
    assert!(typed_a.contains("pub const FRN_CMP: u16 = 3;"));
    assert!(typed_a.contains("pub const SLOT_COUNT: usize"));
    assert!(typed_a.contains("pub const fn slot_count()"));
    assert!(typed_a.contains("pub fn new() -> Self"));
    assert!(typed_a.contains("Result<&mut Self, TypedEncodeError>"));
    assert!(typed_a.contains("pub struct TypedRecordRef<'a>"));
    assert!(typed_a.contains("pub fn raw_item(&self, frn: u16) -> Option<&'a [u8]>"));
    assert!(typed_a.contains("pub fn r#type(&self) -> Option<TypeRef<'a>>"));
    assert!(typed_a.contains("pub fn type_2(&self) -> Option<Type2Ref<'a>>"));
    assert!(typed_a.contains(
        "pub fn set_itype(&mut self, value: f64) -> Result<&mut Self, TypedEncodeError>"
    ));
    assert!(typed_a.contains("pub fn rrg(&self) -> Option<RrgIter<'a>>"));
    assert!(typed_a.contains("pub fn rfx(&self) -> Option<RfxIter<'a>>"));
    assert!(!typed_a.contains("pub fn done(self) -> &'a mut TypedRecordBuilder"));
    assert!(!typed_a.contains("pub fn set_frn_raw(&mut self, frn: u16"));
    assert!(!typed_a.contains("pub fn set_type_raw"));
    assert!(!typed_a.contains("pub fn set_type_2_raw"));
    let type_builder_impl = typed_a
        .split("impl<'a> TypeBuilder<'a> {")
        .nth(1)
        .and_then(|tail| tail.split("\n}\n\n#[derive(Debug)]").next())
        .expect("TypeBuilder impl should be rendered");
    assert!(!type_builder_impl.contains("pub fn set_raw("));
    assert!(typed_a.contains("impl<'a> ExpBuilder<'a> {"));
    assert!(typed_a.contains("self.parent.set_frn_raw_internal(7, raw)?;"));
    assert!(typed_a.contains("return Err(TypedEncodeError::EmptyRawItem);"));
    assert!(typed_a.contains("return Err(TypedEncodeError::RawItemTooLong { len: raw.len() });"));
    assert!(typed_a.contains("pub fn exp_raw(&self) -> Option<&'a [u8]>"));
    assert!(typed_a.contains("No documentation available for IEXP."));
    assert!(typed_a.contains("use crate::shared::typed::{"));
    assert!(!typed_a.contains("#[allow(unused_imports)]"));
    assert!(!typed_a.contains("#[allow(dead_code)]"));
    assert!(typed_a.contains("bits_to_u64"));
    assert!(typed_a.contains("set_bits_u64_checked"));
    assert!(!typed_a.contains("bits_to_i64"));
    assert!(!typed_a.contains("set_bits_i64_checked"));
    assert!(typed_a.contains("TypedEncodeError"));
    assert!(typed_a.contains(
        "pub use crate::shared::typed::{FieldBitsRef, OwnedRawRecordSlots, TypedEncodeError};"
    ));
    assert!(typed_a.contains("pub fn itype(&self) -> Option<f64>"));
    assert!(typed_a.contains("pub fn itype_bits(&self) -> Option<FieldBitsRef<'a>>"));
    assert!(typed_a.contains("pub struct RrgIter<'a>"));
    assert!(typed_a.contains("pub struct RfxIter<'a>"));
    assert!(!typed_a.contains("projection_repetitive_regular_first"));
    assert!(!typed_a.contains("projected = projection_repetitive_regular_first(projected"));
}

#[test]
fn prepared_codegen_renders_expected_artifacts_without_writing_files() {
    let workspace_root = fresh_temp_workspace("prepared-artifacts");
    for relative_path in [
        "specs/cat048-1.32.definition.json",
        "specs/cat048-ref-1.13.definition.json",
        "specs/typed_alias_overrides.toml",
        "specs/decode_overrides.toml",
    ] {
        copy_workspace_file(&workspace_root, relative_path);
    }

    let generation_targets = discover_generation_targets_in_dir(&workspace_root)
        .expect("fixtures should be discoverable");
    let prepared = prepare_codegen(
        &workspace_root,
        generation_targets,
        None,
        TypedAliasPolicyScope::RelevantOnly,
        DecodeOverridePolicyScope::RelevantOnly,
    )
    .expect("prepared codegen should succeed");
    let artifacts = crate::render::render_artifacts(&prepared)
        .expect("prepared codegen should render in-memory artifacts");

    let artifact_paths = artifacts
        .iter()
        .map(|artifact| artifact.path.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(artifact_paths.len(), artifacts.len());
    for expected_path in [
        OUTPUT_GENERATED_LIB_PATH,
        OUTPUT_SHARED_HELPERS_PATH,
        OUTPUT_SHARED_DECODE_PLANS_PATH,
        OUTPUT_SHARED_TYPED_PLANS_PATH,
        OUTPUT_SHARED_TYPED_PROJECTION_HELPERS_PATH,
        OUTPUT_REGISTRY_PATH,
        "crates/rusterix-generated/src/cat048/cat/v1_32/mod.rs",
        "crates/rusterix-generated/src/cat048/ref/v1_13/mod.rs",
        "crates/rusterix-generated/src/typed/cat048/mod.rs",
        "crates/rusterix-generated/src/typed/cat048/cat/v1_32/mod.rs",
        "crates/rusterix-generated/src/typed/cat048/ref/v1_13/mod.rs",
    ] {
        assert!(
            artifact_paths.contains(expected_path),
            "missing generated artifact `{expected_path}`"
        );
    }

    let registry = artifacts
        .iter()
        .find(|artifact| artifact.path == OUTPUT_REGISTRY_PATH)
        .expect("registry artifact should be present");
    assert!(registry.contents.contains("profile: ProfileId::Cat"));
    assert!(registry.contents.contains("profile: ProfileId::Ref"));

    let typed_cat048 = artifacts
        .iter()
        .find(|artifact| {
            artifact.path == "crates/rusterix-generated/src/typed/cat048/cat/v1_32/mod.rs"
        })
        .expect("typed CAT048 artifact should be present");
    assert!(!typed_cat048.contents.contains("#[allow(unused_imports)]"));
    assert!(!typed_cat048.contents.contains("#[allow(dead_code)]"));
}

#[test]
fn rendered_typed_module_keeps_raw_setter_when_semantic_setters_are_partial() {
    let spec = json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Partial setter fixture",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": [{"tag": "UapItem", "contents": "MIX"}]
            },
            "catalogue": [
                {
                    "name": "MIX",
                    "documentation": {"remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Group",
                            "contents": [
                                {
                                    "tag": "Item",
                                    "contents": {
                                        "name": "A",
                                        "rule": {
                                            "tag": "ContextFree",
                                            "contents": {
                                                "tag": "Element",
                                                "contents": {
                                                    "bitSize": 8,
                                                    "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}
                                                }
                                            }
                                        }
                                    }
                                },
                                {
                                    "tag": "Item",
                                    "contents": {
                                        "name": "TXT",
                                        "rule": {
                                            "tag": "ContextFree",
                                            "contents": {
                                                "tag": "Element",
                                                "contents": {
                                                    "bitSize": 8,
                                                    "rule": {
                                                        "tag": "ContextFree",
                                                        "contents": {
                                                            "tag": "ContentString",
                                                            "contents": {"tag": "StringICAO", "contents": []}
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            ]
                        }
                    }
                }
            ]
        }
    });
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };
    let lowered = lower_spec(&spec, &invocation).expect("partial setter fixture should lower");
    let typed = crate::render::render_typed_module(&lowered);
    let mix_builder_impl = typed
        .split("impl<'a> MixBuilder<'a> {")
        .nth(1)
        .and_then(|tail| tail.split("\n}\n\n#[derive(Debug)]").next())
        .expect("MixBuilder impl should be rendered");
    assert!(mix_builder_impl.contains("pub fn set_a(&mut self, value: u8)"));
    assert!(!mix_builder_impl.contains("pub fn set_txt("));
    assert!(mix_builder_impl.contains("pub fn set_raw("));
    assert!(mix_builder_impl.contains("self.parent.set_frn_raw_internal(1, raw)?;"));
}

#[test]
fn rendered_typed_module_keeps_semantic_frns_in_semantic_module_only() {
    let spec = json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Semantic FRN fixture",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": [{"tag": "UapItem", "contents": "140"}]
            },
            "catalogue": [{
                "name": "140",
                "title": "Time of Day",
                "documentation": {
                    "definition": "Measurement of elapsed time since midnight UTC.",
                    "description": null,
                    "remark": "Note: unit is seconds."
                },
                "rule": {
                    "tag": "ContextFree",
                    "contents": {
                        "tag": "Element",
                        "contents": {
                            "bitSize": 24,
                            "rule": {
                                "tag": "ContextFree",
                                "contents": {
                                    "tag": "ContentQuantity",
                                    "contents": {
                                        "constraints": [],
                                        "lsb": {"tag": "NumInt", "contents": 1},
                                        "signedness": {"tag": "Unsigned", "contents": []},
                                        "unit": "s"
                                    }
                                }
                            }
                        }
                    }
                }
            }]
        }
    });
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered = lower_spec(&spec, &invocation).expect("semantic FRN fixture should lower");
    let typed = crate::render::render_typed_module(&lowered);

    assert!(typed.contains("pub const FRN_I140: u16 = 1;"));
    assert!(!typed.contains("pub const FRN_TIME_OF_DAY: u16 = FRN_I140;"));
    assert!(typed.contains("pub mod semantic_frn {"));
    assert!(typed.contains("pub const FRN_TIME_OF_DAY: u16 = super::FRN_I140;"));
}

#[test]
fn rendered_typed_module_docs_present_spec_and_semantic_item_modes() {
    let spec = json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Semantic doc fixture",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": [{"tag": "UapItem", "contents": "140"}]
            },
            "catalogue": [{
                "name": "140",
                "title": "Time of Day",
                "documentation": {
                    "definition": "Measurement of elapsed time since midnight UTC.",
                    "description": null,
                    "remark": "Note: unit is seconds."
                },
                "rule": {
                    "tag": "ContextFree",
                    "contents": {
                        "tag": "Element",
                        "contents": {
                            "bitSize": 24,
                            "rule": {
                                "tag": "ContextFree",
                                "contents": {
                                    "tag": "ContentQuantity",
                                    "contents": {
                                        "constraints": [],
                                        "lsb": {"tag": "NumInt", "contents": 1},
                                        "signedness": {"tag": "Unsigned", "contents": []},
                                        "unit": "s"
                                    }
                                }
                            }
                        }
                    }
                }
            }]
        }
    });
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered = lower_spec(&spec, &invocation).expect("semantic doc fixture should lower");
    let typed = crate::render::render_typed_module(&lowered);

    assert!(typed.contains("macro_rules! __typed_item_doc_0 {"));
    assert_eq!(
        typed
            .matches("Definition: Measurement of elapsed time since midnight UTC.")
            .count(),
        3
    );
    assert_eq!(typed.matches("Remark: Note: unit is seconds.").count(), 3);
    assert!(typed.contains(
        "    __typed_item_doc_0! {\n        #[doc = \"Spec-oriented accessor for item `i140`. Use this when working directly from ASTERIX spec item identifiers. Prefer `time_of_day()` in normal typed application code.\"]"
    ));
    assert!(typed.contains("#[doc(alias = \"time_of_day\")]"));
    assert!(typed.contains(
        "    __typed_item_doc_0! {\n        #[doc = \"Semantic accessor for [`Self::i140`]. Preferred in normal typed application code. Use `i140()` when working directly from ASTERIX spec item identifiers.\"]"
    ));
    assert!(typed.contains("#[doc(alias = \"i140\")]"));
    assert!(typed.contains(
        "    __typed_item_doc_0! {\n        #[doc = \"Spec-oriented builder for item `i140`. Use this when working directly from ASTERIX spec item identifiers. Prefer `time_of_day()` in normal typed application code.\"]"
    ));
    assert!(typed.contains(
        "    __typed_item_doc_0! {\n        #[doc = \"Semantic builder for [`Self::i140`]. Preferred in normal typed application code. Use `i140()` when working directly from ASTERIX spec item identifiers.\"]"
    ));
    assert!(typed.contains(
        "    __typed_item_doc_0! {\n        #[doc = \"Spec-oriented editor for item `i140_mut`. Use this when working directly from ASTERIX spec item identifiers. Prefer `time_of_day_mut()` in normal typed application code.\"]"
    ));
    assert!(typed.contains(
        "    __typed_item_doc_0! {\n        #[doc = \"Semantic editor for [`Self::i140_mut`]. Preferred in normal typed application code. Use `i140_mut()` when working directly from ASTERIX spec item identifiers.\"]"
    ));
}

#[test]
fn extracted_item_docs_combine_title_and_supplemental_sections() {
    let spec = json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Composed doc fixture",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": [{"tag": "UapItem", "contents": "010"}]
            },
            "catalogue": [{
                "name": "010",
                "title": "Data Source Identifier",
                "documentation": {
                    "definition": "Identification of the radar station from which the data is received.",
                    "description": null,
                    "remark": "Note: the up-to-date SAC list is published by EUROCONTROL."
                },
                "rule": {
                    "tag": "ContextFree",
                    "contents": {
                        "tag": "Element",
                        "contents": {
                            "bitSize": 16,
                            "rule": {
                                "tag": "ContextFree",
                                "contents": {
                                    "tag": "ContentQuantity",
                                    "contents": {
                                        "constraints": [],
                                        "lsb": {"tag": "NumInt", "contents": 1},
                                        "signedness": {"tag": "Unsigned", "contents": []},
                                        "unit": "s"
                                    }
                                }
                            }
                        }
                    }
                }
            }]
        }
    });
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let lowered = lower_spec(&spec, &invocation).expect("composed doc fixture should lower");
    let item = lowered
        .typed
        .items
        .iter()
        .find(|item| item.item_name == "010")
        .expect("composed item should exist");

    assert_eq!(item.doc.source, TypedDocSource::Title);
    assert_eq!(item.doc.summary, "Data Source Identifier");
    assert_eq!(
        item.doc.text,
        "Data Source Identifier\n\nDefinition: Identification of the radar station from which the data is received.\n\nRemark: Note: the up-to-date SAC list is published by EUROCONTROL."
    );
}

#[test]
fn render_registry_supports_cat_and_ref_profiles() {
    let cat_spec = cat_single_item_fixture_spec("cat");
    let ref_spec = ref_single_item_fixture_spec("ref");

    let cat_invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };
    let ref_invocation = Invocation {
        spec_path: EXPECTED_REF_SPEC_PATH.to_string(),
        category: EXPECTED_REF_CATEGORY,
        edition_major: EXPECTED_REF_EDITION_MAJOR,
        edition_minor: EXPECTED_REF_EDITION_MINOR,
        profile: EXPECTED_REF_PROFILE,
        upstream_rev: None,
    };
    let cat_lowered = lower_spec(&cat_spec, &cat_invocation).expect("cat lowering should succeed");
    let ref_lowered = lower_spec(&ref_spec, &ref_invocation).expect("ref lowering should succeed");
    let registry = render_registry(&[cat_lowered, ref_lowered], [0; 32], "source-ref")
        .expect("registry render should support CAT+REF profiles");
    assert!(registry.contains("profile: ProfileId::Cat"));
    assert!(registry.contains("profile: ProfileId::Ref"));
    assert!(registry.contains("SELECTOR_BINDING_ALIASES_48_CAT_1_32"));
    assert!(registry.contains("SELECTOR_BINDING_ALIASES_48_REF_1_13"));
    assert!(registry.contains("\"CAT048\""));
    assert!(registry.contains("\"CAT048-REF\""));
}

#[test]
fn render_registry_nested_coupling_uses_descriptor_contract_entry() {
    let mut cat_spec = cat_two_item_fixture_spec();
    cat_spec["contents"]["uap"]["contents"][1]["contents"] = json!("RE");
    cat_spec["contents"]["catalogue"][1]["name"] = json!("RE");
    let ref_spec = ref_single_item_fixture_spec("ref");

    let cat_invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };
    let ref_invocation = Invocation {
        spec_path: EXPECTED_REF_SPEC_PATH.to_string(),
        category: EXPECTED_REF_CATEGORY,
        edition_major: EXPECTED_REF_EDITION_MAJOR,
        edition_minor: EXPECTED_REF_EDITION_MINOR,
        profile: EXPECTED_REF_PROFILE,
        upstream_rev: None,
    };

    let cat_lowered = lower_spec(&cat_spec, &cat_invocation).expect("CAT lowering should succeed");
    let ref_lowered = lower_spec(&ref_spec, &ref_invocation).expect("REF lowering should succeed");
    let mut contract = crate::render::NestedCouplingContract::new();
    contract.insert(
        crate::render::nested_coupling_contract_key_for_lowered(&cat_lowered),
        vec![crate::render::NestedCouplingContractEntry {
            trigger_frn: 2,
            trigger_item_idx: 1,
            framing: crate::render::NestedCouplingContractFraming::Len8,
            nested_category: 48,
            nested_edition_major: 1,
            nested_edition_minor: 13,
            nested_profile: InternalProfile::Ref,
        }],
    );
    let registry = crate::render::render_registry_with_nested_contract(
        &[cat_lowered, ref_lowered],
        &contract,
        [0; 32],
        "source-ref",
    )
    .expect("registry render should succeed");

    let nested_block = nested_couplings_const_block(&registry, "NESTED_COUPLINGS_48_CAT_1_32");
    assert!(nested_block.contains("NestedDecodeCoupling {"));
    assert!(nested_block.contains("trigger_frn: 2"));
    assert!(nested_block.contains("trigger_item_idx: 1"));
    assert!(nested_block.contains("framing: NestedPayloadFraming::Len8"));
    assert!(nested_block.contains("profile: ProfileId::Ref"));
    assert!(nested_block.contains("edition_minor: 13"));
    assert!(!nested_block.contains("edition_minor: 10"));
}

#[test]
fn render_typed_module_nested_handoff_is_contract_driven() {
    let mut cat_spec = cat_two_item_fixture_spec();
    cat_spec["contents"]["uap"]["contents"][1]["contents"] = json!("RE");
    cat_spec["contents"]["catalogue"][1]["name"] = json!("RE");

    let cat_invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };
    let cat_lowered = lower_spec(&cat_spec, &cat_invocation).expect("CAT lowering should succeed");

    let without_contract = crate::render::render_typed_module(&cat_lowered);
    assert!(!without_contract.contains("pub fn set_nested(&mut self, nested:"));

    let with_contract = crate::render::render_typed_module_with_nested_couplings(
        &cat_lowered,
        &[crate::render::NestedCouplingContractEntry {
            trigger_frn: 2,
            trigger_item_idx: 1,
            framing: crate::render::NestedCouplingContractFraming::Len8,
            nested_category: 48,
            nested_edition_major: 1,
            nested_edition_minor: 13,
            nested_profile: InternalProfile::Ref,
        }],
    );
    assert!(with_contract.contains(
        "pub fn set_nested(&mut self, nested: crate::typed::cat048::r#ref::v1_13::spec::TypedRecordBuilder) -> Result<&mut Self, TypedEncodeError>"
    ));
    assert!(
        with_contract.contains(
            "let nested_payload = encode_single_record_payload_from_slots(&nested_slots)?;"
        )
    );
    assert!(with_contract.contains("let framed = frame_len8_payload(&nested_payload)?;"));
}

#[test]
fn unsupported_schema_tag_reports_path() {
    let spec = json!({"tag": "Unknown", "contents": {}});
    let invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let err = lower_spec(&spec, &invocation).unwrap_err();
    assert!(err.contains("$.tag"));
    assert!(err.contains("unsupported schema root tag"));
}

#[test]
fn resolve_codegen_target_rejects_unsupported_invocation_with_spec_path() {
    use std::time::{SystemTime, UNIX_EPOCH};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("current time should be after epoch")
        .as_nanos();
    let temp_path = std::env::temp_dir().join(format!(
        "rusterix-codegen-invalid-shape-{}-{nonce}.json",
        std::process::id()
    ));

    let invocation = Invocation {
        spec_path: temp_path.to_string_lossy().into_owned(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };

    let err =
        crate::cli::resolve_codegen_target_in_dir(&invocation, repo_workspace_root().as_path())
            .expect_err("unsupported tuple should fail");
    assert!(err.contains(&invocation.spec_path));
    assert!(err.contains("unsupported --spec"));
}

#[test]
fn resolve_codegen_target_matches_requested_tuple() {
    let cat_invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };
    let cat_target =
        crate::cli::resolve_codegen_target_in_dir(&cat_invocation, repo_workspace_root().as_path())
            .expect("CAT invocation should resolve to CAT target");
    assert_eq!(cat_target.spec_path, EXPECTED_CAT_SPEC_PATH);
    assert_eq!(cat_target.profile, EXPECTED_CAT_PROFILE);

    let ref_invocation = Invocation {
        spec_path: EXPECTED_REF_SPEC_PATH.to_string(),
        category: EXPECTED_REF_CATEGORY,
        edition_major: EXPECTED_REF_EDITION_MAJOR,
        edition_minor: EXPECTED_REF_EDITION_MINOR,
        profile: EXPECTED_REF_PROFILE,
        upstream_rev: None,
    };
    let ref_target =
        crate::cli::resolve_codegen_target_in_dir(&ref_invocation, repo_workspace_root().as_path())
            .expect("REF invocation should resolve to REF target");
    assert_eq!(ref_target.spec_path, EXPECTED_REF_SPEC_PATH);
    assert_eq!(ref_target.profile, EXPECTED_REF_PROFILE);
}

#[test]
fn resolve_codegen_target_maps_specs_path_from_non_root_cwd() {
    let non_root_cwd = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

    let target =
        crate::discovery::target_for_spec_path_in_dir(EXPECTED_CAT_SPEC_PATH, &non_root_cwd)
            .expect("target resolution should parse")
            .expect("contract CAT path should produce target");
    let expected = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join(EXPECTED_CAT_SPEC_PATH);
    let expected =
        std::fs::canonicalize(expected).expect("expected contract CAT path should canonicalize");

    assert_eq!(target.spec_source_path, expected);
    assert!(
        target.spec_source_path.is_file(),
        "resolved source path `{}` should exist",
        target.spec_source_path.display()
    );
}

#[test]
fn target_for_spec_path_uses_workspace_fallback_for_missing_cwd() {
    let invalid_cwd = missing_cwd();
    let expected_spec_source =
        std::fs::canonicalize(repo_workspace_root().join(EXPECTED_CAT_SPEC_PATH))
            .expect("expected contract CAT path should canonicalize");
    let absolute_spec_path = expected_spec_source.to_string_lossy().into_owned();

    let target =
        crate::discovery::target_for_spec_path_in_dir(absolute_spec_path.as_str(), &invalid_cwd)
            .expect("missing cwd should still resolve")
            .expect("absolute specs path should resolve");

    assert_eq!(target.spec_path, EXPECTED_CAT_SPEC_PATH);
    assert_eq!(target.spec_source_path, expected_spec_source);
}

#[test]
fn discover_generation_targets_uses_workspace_fallback_for_missing_cwd() {
    let invalid_cwd = missing_cwd();

    let targets = crate::discovery::discover_generation_targets_in_dir(&invalid_cwd)
        .expect("missing cwd should still discover targets");

    assert!(
        targets
            .iter()
            .any(|target| target.spec_path == EXPECTED_CAT_SPEC_PATH),
        "expected CAT fixture target to be discoverable"
    );
}

#[test]
fn target_for_spec_path_uses_workspace_fallback_outside_repo() {
    let outside_cwd = Path::new("/");
    let target = crate::discovery::target_for_spec_path_in_dir(EXPECTED_CAT_SPEC_PATH, outside_cwd)
        .expect("outside-repo cwd should still resolve")
        .expect("specs path should resolve");
    let expected_spec_source =
        std::fs::canonicalize(repo_workspace_root().join(EXPECTED_CAT_SPEC_PATH))
            .expect("expected contract CAT path should canonicalize");

    assert_eq!(target.spec_path, EXPECTED_CAT_SPEC_PATH);
    assert_eq!(target.spec_source_path, expected_spec_source);
}

#[test]
fn resolve_workspace_root_path_uses_workspace_fallback_outside_repo() {
    let resolved = crate::discovery::resolve_workspace_root_path_from_dir(Path::new("/"))
        .expect("outside-repo cwd should still resolve workspace root");
    let resolved =
        std::fs::canonicalize(resolved).expect("resolved workspace root should canonicalize");
    let expected = std::fs::canonicalize(repo_workspace_root())
        .expect("expected workspace root should canonicalize");

    assert_eq!(resolved, expected);
}

#[test]
fn target_for_spec_path_normalizes_equivalent_specs_path_forms() {
    let workspace_root = repo_workspace_root();
    let non_root_cwd = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

    let dotted_relative = format!("./{EXPECTED_CAT_SPEC_PATH}");
    let relative_target =
        crate::discovery::target_for_spec_path_in_dir(dotted_relative.as_str(), &non_root_cwd)
            .expect("relative target resolution should parse")
            .expect("relative specs path should resolve");

    let absolute_spec_path = std::fs::canonicalize(workspace_root.join(EXPECTED_CAT_SPEC_PATH))
        .expect("absolute specs path should canonicalize");
    let absolute_spec_path = absolute_spec_path.to_string_lossy().into_owned();
    let absolute_target =
        crate::discovery::target_for_spec_path_in_dir(absolute_spec_path.as_str(), &non_root_cwd)
            .expect("absolute target resolution should parse")
            .expect("absolute specs path should resolve");

    assert_eq!(relative_target.spec_path, EXPECTED_CAT_SPEC_PATH);
    assert_eq!(absolute_target.spec_path, EXPECTED_CAT_SPEC_PATH);
    let expected_spec_source = std::fs::canonicalize(workspace_root.join(EXPECTED_CAT_SPEC_PATH))
        .expect("expected contract CAT path should canonicalize");
    assert_eq!(relative_target.spec_source_path, expected_spec_source);
    assert_eq!(absolute_target.spec_source_path, expected_spec_source);
    assert_eq!(
        std::fs::canonicalize(&relative_target.spec_source_path)
            .expect("relative source should canonicalize"),
        std::fs::canonicalize(&absolute_target.spec_source_path)
            .expect("absolute source should canonicalize"),
    );
}

#[test]
fn target_for_spec_path_normalizes_absolute_spec_from_another_workspace() {
    let source_workspace = fresh_temp_workspace("absolute-spec-source-workspace");
    copy_workspace_file(&source_workspace, EXPECTED_CAT_SPEC_PATH);

    let caller_workspace = fresh_temp_workspace("absolute-spec-caller-workspace");
    copy_workspace_file(&caller_workspace, EXPECTED_CAT_SPEC_PATH);
    let caller_cwd = caller_workspace.join("tools/codegen");
    std::fs::create_dir_all(&caller_cwd).expect("caller working directory should be creatable");

    let absolute_spec_path = std::fs::canonicalize(source_workspace.join(EXPECTED_CAT_SPEC_PATH))
        .expect("source workspace spec should canonicalize");
    let absolute_spec_path = absolute_spec_path.to_string_lossy().into_owned();
    let target =
        crate::discovery::target_for_spec_path_in_dir(absolute_spec_path.as_str(), &caller_cwd)
            .expect("absolute target resolution should parse")
            .expect("absolute specs path should resolve");

    assert_eq!(target.spec_path, EXPECTED_CAT_SPEC_PATH);
    assert_eq!(
        target.spec_source_path,
        std::fs::canonicalize(source_workspace.join(EXPECTED_CAT_SPEC_PATH))
            .expect("expected source workspace spec should canonicalize")
    );
}

#[test]
fn parse_args_resolves_requested_cat_target() {
    let cat_invocation = Invocation {
        spec_path: EXPECTED_CAT_SPEC_PATH.to_string(),
        category: EXPECTED_CAT_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: EXPECTED_CAT_PROFILE,
        upstream_rev: None,
    };
    let args = vec![
        "--spec".to_string(),
        cat_invocation.spec_path.clone(),
        "--category".to_string(),
        cat_invocation.category.to_string(),
        "--edition".to_string(),
        format!(
            "{}.{}",
            cat_invocation.edition_major, cat_invocation.edition_minor
        ),
        "--profile".to_string(),
        cat_invocation.profile.as_str().to_string(),
    ];

    let command = crate::cli::parse_args_in_dir(args.into_iter(), repo_workspace_root().as_path())
        .expect("CAT tuple should be accepted");
    let Command::Generate {
        invocation: parsed_invocation,
        target,
    } = command
    else {
        panic!("expected generation command");
    };
    assert_eq!(parsed_invocation.spec_path, cat_invocation.spec_path);
    assert_eq!(parsed_invocation.category, cat_invocation.category);
    assert_eq!(
        parsed_invocation.edition_major,
        cat_invocation.edition_major
    );
    assert_eq!(
        parsed_invocation.edition_minor,
        cat_invocation.edition_minor
    );
    assert_eq!(parsed_invocation.profile, cat_invocation.profile);
    assert_eq!(target.spec_path, cat_invocation.spec_path);
    assert_eq!(target.category, cat_invocation.category);
    assert_eq!(target.edition_major, cat_invocation.edition_major);
    assert_eq!(target.edition_minor, cat_invocation.edition_minor);
    assert_eq!(target.profile, cat_invocation.profile);
}

#[test]
fn targeted_codegen_writes_real_cat048_nested_ref_exports_and_registry() {
    let workspace_root = fresh_temp_workspace("targeted-real-cat048");
    for relative_path in [
        "specs/cat048-1.32.definition.json",
        "specs/cat048-ref-1.13.definition.json",
        "specs/typed_alias_overrides.toml",
    ] {
        copy_workspace_file(&workspace_root, relative_path);
    }
    std::fs::create_dir_all(workspace_root.join("crates/rusterix-generated/src"))
        .expect("generated output root should be creatable");

    crate::run_in_dir(
        vec![
            "--spec".to_string(),
            "specs/cat048-1.32.definition.json".to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.32".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        workspace_root.as_path(),
    )
    .expect("targeted generation should succeed");

    let typed_cat048_mod = std::fs::read_to_string(
        workspace_root.join("crates/rusterix-generated/src/typed/cat048/mod.rs"),
    )
    .expect("typed CAT048 root module should exist");
    assert!(typed_cat048_mod.contains("pub mod cat;"));
    assert!(typed_cat048_mod.contains("pub mod r#ref;"));

    let typed_ref = std::fs::read_to_string(
        workspace_root.join("crates/rusterix-generated/src/typed/cat048/ref/v1_13/mod.rs"),
    )
    .expect("typed CAT048 REF module should exist");
    assert!(typed_ref.contains("pub struct TypedRecordBuilder"));

    let typed_cat048_v1_32 = std::fs::read_to_string(
        workspace_root.join("crates/rusterix-generated/src/typed/cat048/cat/v1_32/mod.rs"),
    )
    .expect("typed CAT048 v1.32 module should exist");
    assert!(typed_cat048_v1_32.contains("pub fn set_nested("));
    assert!(
        typed_cat048_v1_32
            .contains("nested: crate::typed::cat048::r#ref::v1_13::TypedRecordBuilder")
    );
    assert!(typed_cat048_v1_32.contains("TypedEncodeError::NestedBindingMismatch"));

    let registry =
        std::fs::read_to_string(workspace_root.join("crates/rusterix-generated/src/registry.rs"))
            .expect("registry should exist after targeted generation");
    assert!(registry.contains("profile: ProfileId::Ref"));
    assert!(registry.contains("framing: NestedPayloadFraming::Len8"));
    assert!(registry.contains("edition_minor: 13"));
}

#[test]
fn targeted_codegen_rejects_missing_requested_spec_even_when_other_specs_exist() {
    let workspace_root = fresh_temp_workspace("targeted-missing-spec");
    copy_workspace_file(&workspace_root, "specs/cat048-1.32.definition.json");

    let err = crate::run_in_dir(
        vec![
            "--spec".to_string(),
            "specs/cat048-1.31.definition.json".to_string(),
            "--category".to_string(),
            "48".to_string(),
            "--edition".to_string(),
            "1.31".to_string(),
            "--profile".to_string(),
            "cat".to_string(),
        ]
        .into_iter(),
        workspace_root.as_path(),
    )
    .expect_err("missing requested spec should fail targeted generation");

    let err = err.to_string();
    assert!(err.contains("requested --spec"));
    assert!(err.contains("specs/cat048-1.31.definition.json"));
}
