use std::fmt::Write as _;

use crate::LoweredSpec;

use super::validate::{lowered_target_keys, validate_rule_matches, validate_rule_scope};
use super::{TypedAliasOverrides, TypedAliasPolicyScope, TypedAliasRule};

type CanonicalRuleSortKey<'a> = (
    &'static str,
    u8,
    u16,
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a str>,
    bool,
    bool,
    bool,
);

impl TypedAliasOverrides {
    #[cfg(test)]
    pub(crate) fn canonical_fingerprint_bytes(&self) -> Vec<u8> {
        let mut rules = self.rules.iter().collect::<Vec<_>>();
        sort_rules_for_fingerprint(&mut rules);
        canonical_fingerprint_bytes_for_rules(rules)
    }

    pub(crate) fn canonical_fingerprint_bytes_for_targets(
        &self,
        lowered_specs: &[LoweredSpec],
        scope: TypedAliasPolicyScope,
    ) -> Result<Vec<u8>, String> {
        validate_rule_scope(lowered_specs, &self.rules, scope)?;
        for lowered in lowered_specs {
            validate_rule_matches(lowered, self)?;
        }
        Ok(canonical_fingerprint_bytes_for_rules(
            self.sorted_rules_for_targets(lowered_specs),
        ))
    }

    fn sorted_rules_for_targets(&self, lowered_specs: &[LoweredSpec]) -> Vec<&TypedAliasRule> {
        let targets = lowered_target_keys(lowered_specs);
        let mut rules = self
            .rules
            .iter()
            .filter(|rule| targets.contains(&(rule.match_spec.profile, rule.match_spec.category)))
            .collect::<Vec<_>>();
        sort_rules_for_fingerprint(&mut rules);
        rules
    }
}

fn canonical_fingerprint_bytes_for_rules(rules: Vec<&TypedAliasRule>) -> Vec<u8> {
    let mut out = String::from("typed_alias_overrides-v1\n");
    for rule in rules {
        write_fingerprint_rule(&mut out, rule);
    }
    out.into_bytes()
}

fn write_fingerprint_rule(out: &mut String, rule: &TypedAliasRule) {
    out.push_str("[[rule]]\n");
    writeln!(out, "match.profile={:?}", rule.match_spec.profile.as_str()).unwrap();
    writeln!(out, "match.category={}", rule.match_spec.category).unwrap();
    writeln!(out, "match.frn={}", rule.match_spec.frn).unwrap();
    if let Some(item) = rule.match_spec.item.as_ref() {
        writeln!(out, "match.item={item:?}").unwrap();
    }
    if let Some(field_path) = rule.match_spec.field_path.as_ref() {
        writeln!(out, "match.field_path={field_path:?}").unwrap();
    }
    if let Some(item_alias) = rule.item_alias.as_ref() {
        writeln!(out, "item_alias={item_alias:?}").unwrap();
    }
    if let Some(field_alias) = rule.field_alias.as_ref() {
        writeln!(out, "field_alias={field_alias:?}").unwrap();
    }
    if let Some(frn_alias) = rule.frn_alias.as_ref() {
        writeln!(out, "frn_alias={frn_alias:?}").unwrap();
    }
    if rule.suppress_item_alias {
        out.push_str("suppress_item_alias=true\n");
    }
    if rule.suppress_field_alias {
        out.push_str("suppress_field_alias=true\n");
    }
    if rule.suppress_frn_alias {
        out.push_str("suppress_frn_alias=true\n");
    }
}

fn sort_rules_for_fingerprint(rules: &mut Vec<&TypedAliasRule>) {
    rules.sort_by(|left, right| canonical_rule_sort_key(left).cmp(&canonical_rule_sort_key(right)));
}

fn canonical_rule_sort_key(rule: &TypedAliasRule) -> CanonicalRuleSortKey<'_> {
    (
        rule.match_spec.profile.as_str(),
        rule.match_spec.category,
        rule.match_spec.frn,
        rule.match_spec.item.as_deref(),
        rule.match_spec.field_path.as_deref(),
        rule.item_alias.as_deref(),
        rule.field_alias.as_deref(),
        rule.frn_alias.as_deref(),
        rule.suppress_item_alias,
        rule.suppress_field_alias,
        rule.suppress_frn_alias,
    )
}
