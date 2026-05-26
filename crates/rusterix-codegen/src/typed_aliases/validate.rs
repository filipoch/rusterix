use std::collections::BTreeSet;

use crate::{InternalProfile, LoweredSpec};

use super::names::canonical_field_path;
use super::{TypedAliasOverrides, TypedAliasPolicyScope, TypedAliasRule};

pub(super) fn lowered_target_keys(
    lowered_specs: &[LoweredSpec],
) -> BTreeSet<(InternalProfile, u8)> {
    lowered_specs
        .iter()
        .map(|lowered| (lowered.profile, lowered.category))
        .collect()
}

pub(super) fn validate_rule_scope(
    lowered_specs: &[LoweredSpec],
    rules: &[TypedAliasRule],
    scope: TypedAliasPolicyScope,
) -> Result<(), String> {
    if scope != TypedAliasPolicyScope::RequireFullCoverage {
        return Ok(());
    }
    let targets = lowered_target_keys(lowered_specs);
    for (idx, rule) in rules.iter().enumerate() {
        if targets.contains(&(rule.match_spec.profile, rule.match_spec.category)) {
            continue;
        }
        return Err(format!(
            "typed alias override rule[{idx}] targets {} CAT{} FRN {} but no generated target exists in this run",
            rule.match_spec.profile.as_str(),
            rule.match_spec.category,
            rule.match_spec.frn,
        ));
    }
    Ok(())
}

pub(super) fn validate_rule_matches(
    lowered: &LoweredSpec,
    overrides: &TypedAliasOverrides,
) -> Result<(), String> {
    for (idx, rule) in overrides.rules.iter().enumerate() {
        if rule.match_spec.profile != lowered.profile
            || rule.match_spec.category != lowered.category
        {
            continue;
        }
        let mut matches = 0usize;
        if let Some(field_path) = rule.match_spec.field_path.as_deref() {
            for item in &lowered.typed.items {
                if item.frn != rule.match_spec.frn {
                    continue;
                }
                if let Some(item_guard) = rule.match_spec.item.as_deref()
                    && item.item_name != item_guard
                {
                    continue;
                }
                for field in &item.fields {
                    if canonical_field_path(field.path.as_str()) == field_path {
                        matches += 1;
                    }
                }
            }
            if matches != 1 {
                let item_guard = rule.match_spec.item.as_deref().unwrap_or("<none>");
                return Err(format!(
                    "typed alias override rule[{idx}] matched {matches} fields for {} CAT{} FRN {} item guard `{item_guard}` field `{field_path}`",
                    lowered.profile.as_str(),
                    lowered.category,
                    rule.match_spec.frn,
                ));
            }
            continue;
        }
        for item in &lowered.typed.items {
            if item.frn != rule.match_spec.frn {
                continue;
            }
            if let Some(item_guard) = rule.match_spec.item.as_deref()
                && item.item_name != item_guard
            {
                continue;
            }
            matches += 1;
        }
        if matches != 1 {
            let item_guard = rule.match_spec.item.as_deref().unwrap_or("<none>");
            return Err(format!(
                "typed alias override rule[{idx}] matched {matches} items for {} CAT{} FRN {} item guard `{item_guard}`",
                lowered.profile.as_str(),
                lowered.category,
                rule.match_spec.frn
            ));
        }
    }
    Ok(())
}
