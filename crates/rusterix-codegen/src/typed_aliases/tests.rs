use std::path::PathBuf;

use serde_json::json;

use crate::lowering::lower_spec;
use crate::{InternalProfile, Invocation};

use super::names::canonical_field_path;
use super::*;

fn cat_invocation() -> Invocation {
    Invocation {
        spec_path: "specs/test.definition.json".to_string(),
        category: 48,
        edition_major: 1,
        edition_minor: 32,
        profile: InternalProfile::Cat,
        upstream_rev: None,
    }
}

fn raw_content_rule() -> serde_json::Value {
    json!({
        "tag": "ContextFree",
        "contents": {
            "tag": "ContentRaw",
            "contents": []
        }
    })
}

fn raw_element_rule(bit_size: u32) -> serde_json::Value {
    json!({
        "tag": "ContextFree",
        "contents": {
            "tag": "Element",
            "contents": {
                "bitSize": bit_size,
                "rule": raw_content_rule()
            }
        }
    })
}

fn quantity_element_rule(bit_size: u32, unit: &str) -> serde_json::Value {
    json!({
        "tag": "ContextFree",
        "contents": {
            "tag": "Element",
            "contents": {
                "bitSize": bit_size,
                "rule": {
                    "tag": "ContextFree",
                    "contents": {
                        "tag": "ContentQuantity",
                        "contents": {
                            "constraints": [{"tag": "LessThanOrEqualTo", "contents": {"tag": "NumInt", "contents": 100}}],
                            "lsb": {"tag": "NumInt", "contents": 1},
                            "signedness": {"tag": "Unsigned", "contents": []},
                            "unit": unit
                        }
                    }
                }
            }
        }
    })
}

fn typed_alias_fixture_spec() -> serde_json::Value {
    json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Typed alias fixture",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": [
                    {"tag": "UapItem", "contents": "type"},
                    {"tag": "UapItem", "contents": "Type"}
                ]
            },
            "catalogue": [
                {
                    "name": "type",
                    "title": "Fixed Item",
                    "documentation": {"definition": "ignored", "description": null, "remark": null},
                    "rule": quantity_element_rule(8, "s")
                },
                {
                    "name": "Type",
                    "title": "",
                    "documentation": {"definition": "Grouped Item", "description": null, "remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Group",
                            "contents": [
                                {
                                    "tag": "Item",
                                    "contents": {
                                        "name": "type",
                                        "title": "Field title",
                                        "documentation": {"definition": "field-definition", "description": null, "remark": null},
                                        "rule": raw_element_rule(8)
                                    }
                                }
                            ]
                        }
                    }
                }
            ]
        }
    })
}

#[test]
fn generated_aliases_use_titles_and_units() {
    let lowered =
        lower_spec(&typed_alias_fixture_spec(), &cat_invocation()).expect("fixture should lower");
    let aliases =
        resolve_typed_aliases(&lowered, &TypedAliasOverrides::default()).expect("alias plan");
    assert_eq!(aliases.item_aliases(0), &["fixed_item".to_string()]);
    assert_eq!(aliases.item_frn_aliases(0), &["FIXED_ITEM".to_string()]);
}

#[test]
fn long_generated_item_aliases_are_suppressed() {
    let mut spec = typed_alias_fixture_spec();
    spec["contents"]["catalogue"][0]["title"] = json!("Measured Position in Polar Co-ordinates");
    let lowered = lower_spec(&spec, &cat_invocation()).expect("fixture should lower");
    let aliases =
        resolve_typed_aliases(&lowered, &TypedAliasOverrides::default()).expect("alias plan");
    assert!(aliases.item_aliases(0).is_empty());
    assert!(aliases.item_frn_aliases(0).is_empty());
}

#[test]
fn overrides_replace_generated_item_and_field_aliases() {
    let lowered =
        lower_spec(&typed_alias_fixture_spec(), &cat_invocation()).expect("fixture should lower");
    let item = &lowered.typed.items[0];
    let field_path = lowered.typed.items[1].fields[0].path.clone();
    let canonical_field_path = canonical_field_path(field_path.as_str());
    let overrides = TypedAliasOverrides::parse_str(&format!(
        r#"
[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}" }}
item_alias = "primary_type"
frn_alias = "PRIMARY_TYPE"

[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}", field_path = "{}" }}
field_alias = "first_value"
"#,
        item.frn,
        item.item_name,
        lowered.typed.items[1].frn,
        lowered.typed.items[1].item_name,
        canonical_field_path
    ))
    .expect("override TOML should parse");
    let aliases =
        resolve_typed_aliases(&lowered, &overrides).expect("override aliases should resolve");
    assert_eq!(aliases.item_aliases(0), &["primary_type".to_string()]);
    assert_eq!(aliases.item_frn_aliases(0), &["PRIMARY_TYPE".to_string()]);
    assert_eq!(
        aliases.field_aliases(1, &field_path),
        &["first_value".to_string()]
    );
}

#[test]
fn suppression_can_remove_generated_item_aliases() {
    let lowered =
        lower_spec(&typed_alias_fixture_spec(), &cat_invocation()).expect("fixture should lower");
    let item = &lowered.typed.items[0];
    let overrides = TypedAliasOverrides::parse_str(&format!(
        r#"
[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}" }}
suppress_item_alias = true
suppress_frn_alias = true
"#,
        item.frn, item.item_name
    ))
    .expect("override TOML should parse");
    let aliases =
        resolve_typed_aliases(&lowered, &overrides).expect("suppression aliases should resolve");
    assert!(aliases.item_aliases(0).is_empty());
    assert!(aliases.item_frn_aliases(0).is_empty());
}

#[test]
fn parse_rejects_stage1_edition_keys() {
    let err = TypedAliasOverrides::parse_str(
        r#"
[[rule]]
match = { profile = "cat", category = 48, frn = 1, edition_major = 1 }
item_alias = "x"
"#,
    )
    .expect_err("edition-specific keys must be rejected");
    assert!(err.contains("edition-specific keys"));
}

#[test]
fn collisions_are_reported_instead_of_silently_skipped() {
    let mut spec = typed_alias_fixture_spec();
    let catalogue = spec["contents"]["catalogue"]
        .as_array_mut()
        .expect("fixture catalogue should be an array");
    catalogue[0]["title"] = json!("Shared Alias");
    catalogue[1]["title"] = json!("Shared Alias");
    let lowered = lower_spec(&spec, &cat_invocation()).expect("fixture should lower");
    let aliases = resolve_typed_aliases(&lowered, &TypedAliasOverrides::default())
        .expect("duplicate auto aliases should downgrade to diagnostics");
    assert!(aliases.item_aliases(0).is_empty() || aliases.item_aliases(1).is_empty());
    assert!(
        aliases
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.contains("shared_alias"))
    );
}

#[test]
fn rejected_generated_item_alias_does_not_emit_frn_alias() {
    let mut spec = typed_alias_fixture_spec();
    spec["contents"]["catalogue"][0]["title"] = json!("build");
    let lowered = lower_spec(&spec, &cat_invocation()).expect("fixture should lower");
    let aliases =
        resolve_typed_aliases(&lowered, &TypedAliasOverrides::default()).expect("alias plan");
    assert!(aliases.item_aliases(0).is_empty());
    assert!(aliases.item_frn_aliases(0).is_empty());
    assert!(
        aliases
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.contains("typed builder methods"))
    );
}

#[test]
fn explicit_frn_alias_does_not_require_item_alias() {
    let lowered =
        lower_spec(&typed_alias_fixture_spec(), &cat_invocation()).expect("fixture should lower");
    let item = &lowered.typed.items[0];
    let overrides = TypedAliasOverrides::parse_str(&format!(
        r#"
[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}" }}
suppress_item_alias = true
frn_alias = "PRIMARY_TYPE"
"#,
        item.frn, item.item_name
    ))
    .expect("override TOML should parse");
    let aliases = resolve_typed_aliases(&lowered, &overrides).expect("alias plan");
    assert!(aliases.item_aliases(0).is_empty());
    assert_eq!(aliases.item_frn_aliases(0), &["PRIMARY_TYPE".to_string()]);
}

#[test]
fn generated_aliases_escape_gen_keyword() {
    let mut spec = typed_alias_fixture_spec();
    spec["contents"]["catalogue"][0]["title"] = json!("gen");
    let lowered = lower_spec(&spec, &cat_invocation()).expect("fixture should lower");
    let aliases =
        resolve_typed_aliases(&lowered, &TypedAliasOverrides::default()).expect("alias plan");
    assert_eq!(aliases.item_aliases(0), &["r#gen".to_string()]);
    assert_eq!(aliases.item_frn_aliases(0), &["GEN".to_string()]);
}

#[test]
fn generated_aliases_escape_union_keyword() {
    let mut spec = typed_alias_fixture_spec();
    spec["contents"]["catalogue"][0]["title"] = json!("union");
    let lowered = lower_spec(&spec, &cat_invocation()).expect("fixture should lower");
    let aliases =
        resolve_typed_aliases(&lowered, &TypedAliasOverrides::default()).expect("alias plan");
    assert_eq!(aliases.item_aliases(0), &["r#union".to_string()]);
    assert_eq!(aliases.item_frn_aliases(0), &["UNION".to_string()]);
}

#[test]
fn parse_rejects_bare_union_override() {
    let err = TypedAliasOverrides::parse_str(
        r#"
[[rule]]
match = { profile = "cat", category = 48, frn = 1, item = "type" }
item_alias = "union"
"#,
    )
    .expect_err("bare union alias must be rejected");
    assert!(err.contains("try `r#union`"));
}

#[test]
fn parse_accepts_raw_union_override() {
    let lowered =
        lower_spec(&typed_alias_fixture_spec(), &cat_invocation()).expect("fixture should lower");
    let overrides = TypedAliasOverrides::parse_str(
        r#"
[[rule]]
match = { profile = "cat", category = 48, frn = 1, item = "type" }
item_alias = "r#union"
"#,
    )
    .expect("raw keyword alias must parse");
    let aliases = resolve_typed_aliases(&lowered, &overrides).expect("alias plan");
    assert_eq!(aliases.item_aliases(0), &["r#union".to_string()]);
    assert_eq!(aliases.item_frn_aliases(0), &["UNION".to_string()]);
}

#[test]
fn explicit_alias_collisions_fail() {
    let mut spec = typed_alias_fixture_spec();
    spec["contents"]["catalogue"][0]["title"] = json!("Shared Alias");
    spec["contents"]["catalogue"][1]["documentation"]["definition"] = json!("Shared Alias");
    let lowered = lower_spec(&spec, &cat_invocation()).expect("fixture should lower");
    let overrides = TypedAliasOverrides::parse_str(&format!(
        r#"
[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}" }}
item_alias = "shared_alias"
"#,
        lowered.typed.items[1].frn, lowered.typed.items[1].item_name
    ))
    .expect("override TOML should parse");
    let err = resolve_typed_aliases(&lowered, &overrides)
        .expect_err("explicit alias collisions must fail");
    assert!(err.contains("typed alias collision"));
    assert!(err.contains("shared_alias"));
}

#[test]
fn conflicting_item_alias_and_suppression_fail() {
    let lowered =
        lower_spec(&typed_alias_fixture_spec(), &cat_invocation()).expect("fixture should lower");
    let item = &lowered.typed.items[0];
    let overrides = TypedAliasOverrides::parse_str(&format!(
        r#"
[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}" }}
item_alias = "primary_type"

[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}" }}
suppress_item_alias = true
"#,
        item.frn, item.item_name, item.frn, item.item_name
    ))
    .expect("override TOML should parse");
    let err = resolve_typed_aliases(&lowered, &overrides)
        .expect_err("item alias suppression conflict must fail");
    assert!(err.contains("cannot set both `item_alias` and `suppress_item_alias`"));
}

#[test]
fn conflicting_frn_alias_and_suppression_fail() {
    let lowered =
        lower_spec(&typed_alias_fixture_spec(), &cat_invocation()).expect("fixture should lower");
    let item = &lowered.typed.items[0];
    let overrides = TypedAliasOverrides::parse_str(&format!(
        r#"
[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}" }}
frn_alias = "PRIMARY_TYPE"

[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}" }}
suppress_frn_alias = true
"#,
        item.frn, item.item_name, item.frn, item.item_name
    ))
    .expect("override TOML should parse");
    let err = resolve_typed_aliases(&lowered, &overrides)
        .expect_err("frn alias suppression conflict must fail");
    assert!(err.contains("cannot set both `frn_alias` and `suppress_frn_alias`"));
}

#[test]
fn conflicting_field_alias_and_suppression_fail() {
    let lowered =
        lower_spec(&typed_alias_fixture_spec(), &cat_invocation()).expect("fixture should lower");
    let item = &lowered.typed.items[1];
    let field_path = item.fields[0].path.clone();
    let canonical_field_path = canonical_field_path(field_path.as_str());
    let overrides = TypedAliasOverrides::parse_str(&format!(
        r#"
[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}", field_path = "{}" }}
field_alias = "first_value"

[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "{}", field_path = "{}" }}
suppress_field_alias = true
"#,
        item.frn,
        item.item_name,
        canonical_field_path,
        item.frn,
        item.item_name,
        canonical_field_path
    ))
    .expect("override TOML should parse");
    let err = resolve_typed_aliases(&lowered, &overrides)
        .expect_err("field alias suppression conflict must fail");
    assert!(err.contains("cannot set both `field_alias` and `suppress_field_alias`"));
}

#[test]
fn field_level_item_guard_must_match() {
    let lowered =
        lower_spec(&typed_alias_fixture_spec(), &cat_invocation()).expect("fixture should lower");
    let item = &lowered.typed.items[1];
    let field_path = item.fields[0].path.clone();
    let canonical_field_path = canonical_field_path(field_path.as_str());
    let overrides = TypedAliasOverrides::parse_str(&format!(
        r#"
[[rule]]
match = {{ profile = "cat", category = 48, frn = {}, item = "wrong_item", field_path = "{}" }}
field_alias = "first_value"
"#,
        item.frn, canonical_field_path
    ))
    .expect("override TOML should parse");
    let err = resolve_typed_aliases(&lowered, &overrides)
        .expect_err("field-level item guard mismatch must fail");
    assert!(err.contains("matched 0 fields"));
    assert!(err.contains("item guard `wrong_item`"));
}

#[test]
fn repo_override_file_parses() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../specs/typed_alias_overrides.toml");
    TypedAliasOverrides::load(&path).expect("repo override file should parse");
}

#[test]
fn canonical_fingerprint_bytes_ignore_toml_layout() {
    let compact = TypedAliasOverrides::parse_str(
        r#"[[rule]]
match = { profile = "cat", category = 48, frn = 7, item = "040" }
item_alias = "measured_position"
frn_alias = "MEASURED_POSITION"
"#,
    )
    .expect("compact override TOML should parse");
    let spaced = TypedAliasOverrides::parse_str(
        r#"
[[rule]]
frn_alias = "MEASURED_POSITION"
item_alias = "measured_position"
match = { frn = 7, item = "040", category = 48, profile = "cat" }
"#,
    )
    .expect("reordered override TOML should parse");
    assert_eq!(
        compact.canonical_fingerprint_bytes(),
        spaced.canonical_fingerprint_bytes()
    );
}

#[test]
fn canonical_fingerprint_bytes_ignore_rule_order() {
    let ordered = TypedAliasOverrides::parse_str(
        r#"[[rule]]
match = { profile = "cat", category = 48, frn = 1, item = "010" }
suppress_item_alias = true
suppress_frn_alias = true

[[rule]]
match = { profile = "ref", category = 48, frn = 1, item = "MD5" }
frn_alias = "MESSAGE_DIGEST"
"#,
    )
    .expect("ordered override TOML should parse");
    let reordered = TypedAliasOverrides::parse_str(
        r#"[[rule]]
match = { profile = "ref", category = 48, frn = 1, item = "MD5" }
frn_alias = "MESSAGE_DIGEST"

[[rule]]
match = { profile = "cat", category = 48, frn = 1, item = "010" }
suppress_item_alias = true
suppress_frn_alias = true
"#,
    )
    .expect("reordered override TOML should parse");
    assert_eq!(
        ordered.canonical_fingerprint_bytes(),
        reordered.canonical_fingerprint_bytes()
    );
}

#[test]
fn canonical_fingerprint_bytes_match_default_for_empty_document() {
    let parsed = TypedAliasOverrides::parse_str("").expect("empty override TOML should parse");
    assert_eq!(
        parsed.canonical_fingerprint_bytes(),
        TypedAliasOverrides::default().canonical_fingerprint_bytes()
    );
}
