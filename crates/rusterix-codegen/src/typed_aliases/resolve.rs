use std::collections::BTreeMap;

use crate::{LoweredSpec, TypedIrField, TypedIrItem};

use super::names::{
    canonical_field_path, generated_field_aliases, generated_item_alias,
    typed_normalized_identifier,
};
use super::validate::validate_rule_matches;
use super::{ResolvedTypedAliases, TypedAliasOverrides};

#[derive(Debug, Default)]
struct AppliedItemOverride {
    item_alias: Option<String>,
    item_alias_rule: Option<usize>,
    frn_alias: Option<String>,
    frn_alias_rule: Option<usize>,
    suppress_item_alias_rule: Option<usize>,
    suppress_frn_alias_rule: Option<usize>,
}

#[derive(Debug, Default)]
struct AppliedFieldOverride {
    field_alias: Option<String>,
    field_alias_rule: Option<usize>,
    suppress_field_alias_rule: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AliasSource {
    Explicit,
    Generated,
}

struct FieldAliasRegistries<'a> {
    getter_names: &'a mut BTreeMap<String, String>,
    setter_names: &'a mut BTreeMap<String, String>,
}

struct FieldAliasTarget<'a> {
    lowered: &'a LoweredSpec,
    item: &'a TypedIrItem,
    field: &'a TypedIrField,
}

pub(crate) fn resolve_typed_aliases(
    lowered: &LoweredSpec,
    overrides: &TypedAliasOverrides,
) -> Result<ResolvedTypedAliases, String> {
    validate_rule_matches(lowered, overrides)?;

    let item_count = lowered.typed.items.len();
    let mut resolved = ResolvedTypedAliases {
        item_aliases: vec![Vec::new(); item_count],
        item_frn_aliases: vec![Vec::new(); item_count],
        field_aliases: BTreeMap::new(),
        diagnostics: Vec::new(),
    };
    let mut record_methods = BTreeMap::<String, String>::new();
    let mut builder_methods = BTreeMap::<String, String>::new();
    let mut frn_consts = BTreeMap::<String, String>::new();
    let field_bits_lookup = build_field_bits_lookup(lowered);

    register_namespaced(
        &mut builder_methods,
        "new".to_string(),
        "TypedRecordBuilder builtin".to_string(),
        "typed builder methods",
    )?;
    register_namespaced(
        &mut builder_methods,
        "slot_count".to_string(),
        "TypedRecordBuilder builtin".to_string(),
        "typed builder methods",
    )?;
    register_namespaced(
        &mut builder_methods,
        "build".to_string(),
        "TypedRecordBuilder builtin".to_string(),
        "typed builder methods",
    )?;
    register_namespaced(
        &mut builder_methods,
        "raw_item".to_string(),
        "TypedRecordBuilder builtin".to_string(),
        "typed builder methods",
    )?;
    register_namespaced(
        &mut builder_methods,
        "from_provider".to_string(),
        "TypedRecordBuilder builtin".to_string(),
        "typed builder methods",
    )?;

    for item in &lowered.typed.items {
        let getter_name = item.symbol.final_identifier.clone();
        let raw_name = identifier_with_suffix(item.symbol.final_identifier.as_str(), "_raw");
        let frn_name = typed_item_frn_const_name(item);
        let target = item_override_target(lowered, item);
        register_namespaced(
            &mut record_methods,
            getter_name.clone(),
            format!("{target} getter `{getter_name}`"),
            "typed record methods",
        )?;
        register_namespaced(
            &mut record_methods,
            raw_name.clone(),
            format!("{target} raw getter `{raw_name}`"),
            "typed record methods",
        )?;
        register_namespaced(
            &mut builder_methods,
            getter_name.clone(),
            format!("{target} builder accessor `{getter_name}`"),
            "typed builder methods",
        )?;
        register_namespaced(
            &mut frn_consts,
            frn_name.clone(),
            format!("{target} constant `{frn_name}`"),
            "typed FRN constants",
        )?;
    }

    for item in &lowered.typed.items {
        let applied_item = apply_item_overrides(lowered, overrides, item)?;
        let generated_item_alias = generated_item_alias(item);
        let item_alias_base = applied_item
            .item_alias
            .clone()
            .or_else(|| generated_item_alias.clone());
        let item_alias = if applied_item.suppress_item_alias_rule.is_some() {
            None
        } else if let Some(alias) = applied_item.item_alias.clone() {
            Some((alias, AliasSource::Explicit))
        } else {
            generated_item_alias
                .clone()
                .map(|alias| (alias, AliasSource::Generated))
                .filter(|(alias, _)| {
                    typed_normalized_identifier(alias.as_str())
                        != typed_normalized_identifier(item.symbol.final_identifier.as_str())
                })
        };
        let mut accepted_item_alias = None;

        if let Some((alias, source)) = item_alias {
            match try_register_item_alias(
                lowered,
                item,
                &alias,
                source,
                &mut record_methods,
                &mut builder_methods,
            ) {
                Ok(()) => {
                    resolved.item_aliases[usize::from(item.item_idx)].push(alias.clone());
                    accepted_item_alias = Some(alias);
                }
                Err(err) if source == AliasSource::Generated => resolved.diagnostics.push(err),
                Err(err) => return Err(err),
            }
        }
        let frn_alias = if applied_item.suppress_frn_alias_rule.is_some() {
            None
        } else if let Some(alias) = applied_item.frn_alias.clone() {
            Some((alias, AliasSource::Explicit))
        } else {
            accepted_item_alias
                .as_deref()
                .map(item_alias_to_frn_alias)
                .filter(|alias| *alias != typed_item_frn_const_name(item))
                .map(|alias| (alias, AliasSource::Generated))
        };
        if let Some((alias, source)) = frn_alias {
            match try_register_frn_alias(lowered, item, &alias, source, &mut frn_consts) {
                Ok(()) => resolved.item_frn_aliases[usize::from(item.item_idx)].push(alias),
                Err(err) if source == AliasSource::Generated => resolved.diagnostics.push(err),
                Err(err) => return Err(err),
            }
        }

        let mut field_aliases = BTreeMap::<String, Vec<String>>::new();
        let mut getter_names = BTreeMap::<String, String>::new();
        let mut setter_names = BTreeMap::<String, String>::new();
        register_namespaced(
            &mut setter_names,
            "done".to_string(),
            format!("{} builder builtin", item_override_target(lowered, item)),
            "typed field setters",
        )?;
        register_namespaced(
            &mut setter_names,
            "set_raw".to_string(),
            format!("{} builder builtin", item_override_target(lowered, item)),
            "typed field setters",
        )?;
        register_namespaced(
            &mut setter_names,
            "set_nested".to_string(),
            format!("{} builder builtin", item_override_target(lowered, item)),
            "typed field setters",
        )?;
        for field in &item.fields {
            let field_name = field.symbol.final_identifier.clone();
            let bits_name = identifier_with_suffix(field_name.as_str(), "_bits");
            let setter_name = typed_field_setter_name(field_name.as_str());
            let target = field_override_target(lowered, item, field);
            register_namespaced(
                &mut getter_names,
                field_name.clone(),
                format!("{target} getter `{field_name}`"),
                "typed field getters",
            )?;
            register_namespaced(
                &mut getter_names,
                bits_name.clone(),
                format!("{target} bits getter `{bits_name}`"),
                "typed field getters",
            )?;
            if field_has_setter(field_bits_lookup.get(&item.item_idx), field) {
                register_namespaced(
                    &mut setter_names,
                    setter_name.clone(),
                    format!("{target} setter `{setter_name}`"),
                    "typed field setters",
                )?;
            }
        }
        for field in &item.fields {
            let applied_field = apply_field_overrides(lowered, overrides, item, field)?;
            let aliases = if applied_field.suppress_field_alias_rule.is_some() {
                Vec::new()
            } else if let Some(alias) = applied_field.field_alias {
                vec![(alias, AliasSource::Explicit)]
            } else {
                generated_field_aliases(item, field, item_alias_base.as_deref())
                    .into_iter()
                    .map(|alias| (alias, AliasSource::Generated))
                    .collect()
            };
            let mut accepted = Vec::new();
            let has_setter = field_has_setter(field_bits_lookup.get(&item.item_idx), field);
            for (alias, source) in aliases {
                match try_register_field_alias(
                    FieldAliasTarget {
                        lowered,
                        item,
                        field,
                    },
                    &alias,
                    source,
                    has_setter,
                    &mut FieldAliasRegistries {
                        getter_names: &mut getter_names,
                        setter_names: &mut setter_names,
                    },
                ) {
                    Ok(()) => accepted.push(alias),
                    Err(err) if source == AliasSource::Generated => resolved.diagnostics.push(err),
                    Err(err) => return Err(err),
                }
            }
            field_aliases.insert(field.path.clone(), accepted);
        }
        resolved.field_aliases.insert(item.item_idx, field_aliases);
    }

    Ok(resolved)
}

fn apply_item_overrides(
    lowered: &LoweredSpec,
    overrides: &TypedAliasOverrides,
    item: &TypedIrItem,
) -> Result<AppliedItemOverride, String> {
    let mut applied = AppliedItemOverride::default();
    let target = item_override_target(lowered, item);
    for (idx, rule) in overrides.rules.iter().enumerate() {
        if rule.match_spec.profile != lowered.profile
            || rule.match_spec.category != lowered.category
            || rule.match_spec.frn != item.frn
            || rule.match_spec.field_path.is_some()
        {
            continue;
        }
        if let Some(item_guard) = rule.match_spec.item.as_deref()
            && item.item_name != item_guard
        {
            continue;
        }
        if let Some(alias) = rule.item_alias.as_ref() {
            set_unique_string(
                &mut applied.item_alias,
                &mut applied.item_alias_rule,
                idx,
                alias,
                "item_alias",
                target.as_str(),
            )?;
        }
        if let Some(alias) = rule.frn_alias.as_ref() {
            set_unique_string(
                &mut applied.frn_alias,
                &mut applied.frn_alias_rule,
                idx,
                alias,
                "frn_alias",
                target.as_str(),
            )?;
        }
        if rule.suppress_item_alias {
            set_unique_flag(
                &mut applied.suppress_item_alias_rule,
                idx,
                "suppress_item_alias",
                target.as_str(),
            )?;
        }
        if rule.suppress_frn_alias {
            set_unique_flag(
                &mut applied.suppress_frn_alias_rule,
                idx,
                "suppress_frn_alias",
                target.as_str(),
            )?;
        }
    }
    reject_conflicting_actions(
        applied.item_alias_rule,
        "item_alias",
        applied.suppress_item_alias_rule,
        "suppress_item_alias",
        target.as_str(),
    )?;
    reject_conflicting_actions(
        applied.frn_alias_rule,
        "frn_alias",
        applied.suppress_frn_alias_rule,
        "suppress_frn_alias",
        target.as_str(),
    )?;
    Ok(applied)
}

fn apply_field_overrides(
    lowered: &LoweredSpec,
    overrides: &TypedAliasOverrides,
    item: &TypedIrItem,
    field: &TypedIrField,
) -> Result<AppliedFieldOverride, String> {
    let mut applied = AppliedFieldOverride::default();
    let target = field_override_target(lowered, item, field);
    for (idx, rule) in overrides.rules.iter().enumerate() {
        if rule.match_spec.profile != lowered.profile
            || rule.match_spec.category != lowered.category
            || rule.match_spec.frn != item.frn
        {
            continue;
        }
        let Some(field_path) = rule.match_spec.field_path.as_deref() else {
            continue;
        };
        if let Some(item_guard) = rule.match_spec.item.as_deref()
            && item.item_name != item_guard
        {
            continue;
        }
        if canonical_field_path(field.path.as_str()) != field_path {
            continue;
        }
        if let Some(alias) = rule.field_alias.as_ref() {
            set_unique_string(
                &mut applied.field_alias,
                &mut applied.field_alias_rule,
                idx,
                alias,
                "field_alias",
                target.as_str(),
            )?;
        }
        if rule.suppress_field_alias {
            set_unique_flag(
                &mut applied.suppress_field_alias_rule,
                idx,
                "suppress_field_alias",
                target.as_str(),
            )?;
        }
    }
    reject_conflicting_actions(
        applied.field_alias_rule,
        "field_alias",
        applied.suppress_field_alias_rule,
        "suppress_field_alias",
        target.as_str(),
    )?;
    Ok(applied)
}

fn reject_conflicting_actions(
    alias_rule: Option<usize>,
    alias_action: &str,
    suppress_rule: Option<usize>,
    suppress_action: &str,
    target: &str,
) -> Result<(), String> {
    match (alias_rule, suppress_rule) {
        (Some(alias_rule), Some(suppress_rule)) => Err(format!(
            "typed alias override rules[{alias_rule}] and [{suppress_rule}] conflict for {target}; cannot set both `{alias_action}` and `{suppress_action}`"
        )),
        _ => Ok(()),
    }
}

fn set_unique_string(
    slot: &mut Option<String>,
    slot_rule: &mut Option<usize>,
    rule_idx: usize,
    value: &str,
    action: &str,
    target: &str,
) -> Result<(), String> {
    match slot {
        None => {
            *slot = Some(value.to_string());
            *slot_rule = Some(rule_idx);
            Ok(())
        }
        Some(existing) if existing == value => Err(format!(
            "typed alias override rule[{rule_idx}] repeats `{action}` for {target}; already set by rule[{}]",
            slot_rule.unwrap_or(rule_idx)
        )),
        Some(existing) => Err(format!(
            "typed alias override rule[{rule_idx}] conflicts on `{action}` for {target}; existing `{existing}` from rule[{}], new `{value}`",
            slot_rule.unwrap_or(rule_idx)
        )),
    }
}

fn set_unique_flag(
    slot_rule: &mut Option<usize>,
    rule_idx: usize,
    action: &str,
    target: &str,
) -> Result<(), String> {
    if let Some(existing_rule) = *slot_rule {
        return Err(format!(
            "typed alias override rule[{rule_idx}] repeats `{action}` for {target}; already set by rule[{existing_rule}]"
        ));
    }
    *slot_rule = Some(rule_idx);
    Ok(())
}

fn build_field_bits_lookup(lowered: &LoweredSpec) -> BTreeMap<u16, BTreeMap<String, (u16, u16)>> {
    let mut lookup = BTreeMap::<u16, BTreeMap<String, (u16, u16)>>::new();
    for field in &lowered.fields {
        lookup
            .entry(field.item_idx)
            .or_default()
            .insert(field.field_name.clone(), (field.bit_offset, field.bit_len));
    }
    lookup
}

fn field_has_setter(
    field_bits_lookup: Option<&BTreeMap<String, (u16, u16)>>,
    field: &TypedIrField,
) -> bool {
    if field.quantity.string_kind.is_some() {
        return false;
    }
    let Some(field_bits_lookup) = field_bits_lookup else {
        return false;
    };
    let Some((_, bit_len)) = field_bits_lookup.get(&field.path).copied() else {
        return false;
    };
    bit_len != 0
}

fn register_namespaced(
    registry: &mut BTreeMap<String, String>,
    name: String,
    source: String,
    namespace: &str,
) -> Result<(), String> {
    if let Some(previous) = registry.insert(name.clone(), source.clone()) {
        return Err(format!(
            "typed alias collision in {namespace} for `{name}` between {previous} and {source}"
        ));
    }
    Ok(())
}

fn try_register_item_alias(
    lowered: &LoweredSpec,
    item: &TypedIrItem,
    alias: &str,
    source: AliasSource,
    record_methods: &mut BTreeMap<String, String>,
    builder_methods: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    let target = item_override_target(lowered, item);
    let raw_alias = identifier_with_suffix(alias, "_raw");
    let getter_source = format!("{target} semantic getter `{alias}`");
    let raw_source = format!("{target} semantic raw getter `{raw_alias}`");
    let builder_source = format!("{target} semantic builder accessor `{alias}`");
    if let Some(previous) = record_methods.get(alias) {
        return Err(alias_collision_message(
            source,
            "typed record methods",
            alias,
            previous,
            getter_source.as_str(),
        ));
    }
    if let Some(previous) = record_methods.get(raw_alias.as_str()) {
        return Err(alias_collision_message(
            source,
            "typed record methods",
            raw_alias.as_str(),
            previous,
            raw_source.as_str(),
        ));
    }
    if let Some(previous) = builder_methods.get(alias) {
        return Err(alias_collision_message(
            source,
            "typed builder methods",
            alias,
            previous,
            builder_source.as_str(),
        ));
    }
    record_methods.insert(alias.to_string(), getter_source);
    record_methods.insert(raw_alias, raw_source);
    builder_methods.insert(alias.to_string(), builder_source);
    Ok(())
}

fn try_register_frn_alias(
    lowered: &LoweredSpec,
    item: &TypedIrItem,
    alias: &str,
    source: AliasSource,
    frn_consts: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    let target = item_override_target(lowered, item);
    let const_name = format!("FRN_{alias}");
    let const_source = format!("{target} semantic constant `{const_name}`");
    if let Some(previous) = frn_consts.get(const_name.as_str()) {
        return Err(alias_collision_message(
            source,
            "typed FRN constants",
            const_name.as_str(),
            previous,
            const_source.as_str(),
        ));
    }
    frn_consts.insert(const_name, const_source);
    Ok(())
}

fn try_register_field_alias(
    target: FieldAliasTarget<'_>,
    alias: &str,
    source: AliasSource,
    has_setter: bool,
    registries: &mut FieldAliasRegistries<'_>,
) -> Result<(), String> {
    let target_desc = field_override_target(target.lowered, target.item, target.field);
    let getter_source = format!("{target_desc} semantic getter `{alias}`");
    let setter_alias = typed_field_setter_name(alias);
    let setter_source = format!("{target_desc} semantic setter `{setter_alias}`");
    if let Some(previous) = registries.getter_names.get(alias) {
        return Err(alias_collision_message(
            source,
            "typed field getters",
            alias,
            previous,
            getter_source.as_str(),
        ));
    }
    if has_setter && let Some(previous) = registries.setter_names.get(setter_alias.as_str()) {
        return Err(alias_collision_message(
            source,
            "typed field setters",
            setter_alias.as_str(),
            previous,
            setter_source.as_str(),
        ));
    }
    registries
        .getter_names
        .insert(alias.to_string(), getter_source);
    if has_setter {
        registries.setter_names.insert(setter_alias, setter_source);
    }
    Ok(())
}

fn alias_collision_message(
    source: AliasSource,
    namespace: &str,
    name: &str,
    previous: &str,
    current: &str,
) -> String {
    let detail = format!(
        "typed alias collision in {namespace} for `{name}` between {previous} and {current}"
    );
    match source {
        AliasSource::Explicit => detail,
        AliasSource::Generated => format!("{detail}; auto-generated alias omitted"),
    }
}

fn item_override_target(lowered: &LoweredSpec, item: &TypedIrItem) -> String {
    format!(
        "{} CAT{} FRN {} {}",
        lowered.profile.as_str(),
        lowered.category,
        item.frn,
        item.item_name
    )
}

fn field_override_target(
    lowered: &LoweredSpec,
    item: &TypedIrItem,
    field: &TypedIrField,
) -> String {
    format!(
        "{} CAT{} FRN {} {} field {}",
        lowered.profile.as_str(),
        lowered.category,
        item.frn,
        item.item_name,
        field.path
    )
}

fn item_alias_to_frn_alias(alias: &str) -> String {
    alias
        .strip_prefix("r#")
        .unwrap_or(alias)
        .to_ascii_uppercase()
}

fn typed_item_frn_const_name(item: &TypedIrItem) -> String {
    format!(
        "FRN_{}",
        item_alias_to_frn_alias(item.symbol.final_identifier.as_str())
    )
}

fn identifier_with_suffix(identifier: &str, suffix: &str) -> String {
    format!("{identifier}{suffix}")
}

fn typed_field_setter_name(identifier: &str) -> String {
    format!(
        "set_{}",
        identifier.strip_prefix("r#").unwrap_or(identifier)
    )
}
