//! Decode-structure facts that the spec format cannot carry.
//!
//! An `Extended` variation in the `.ast.json` schema records the field groups a
//! standard spells out, but not the size of the extension consumed when the FX
//! bit is set past the last described group. Where that matters, the size lives
//! in `specs/decode_overrides.toml`; this module loads it, applies it to lowered
//! specs, and rejects a build that would otherwise have to guess.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use toml::Value;

use crate::model::{
    FxExtent, InternalProfile, LoweredSpec, PlanAstOp, PlanAstProgram, TypedProjectionStep,
};

/// Whether every rule in the file has to match something.
///
/// A targeted single-category run legitimately leaves most rules unused; an
/// all-category run does not, so a rule that matches nothing there is a typo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecodeOverridePolicyScope {
    RelevantOnly,
    RequireFullCoverage,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DecodeOverrides {
    rules: Vec<DecodeOverrideRule>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DecodeOverrideRule {
    profile: InternalProfile,
    category: u8,
    /// Which edition the rule speaks for, or every edition of the category when
    /// absent. Standards do revise an item's extension, and a later edition may
    /// describe one the earlier one left out, so a fact stated for one edition
    /// must be able to say so.
    edition: Option<(u8, u8)>,
    frn: u16,
    item: Option<String>,
    fx_extent_bytes: u32,
}

impl DecodeOverrides {
    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        if !path.is_file() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path)
            .map_err(|err| format!("failed to read `{}`: {err}", path.display()))?;
        Self::parse_str(&text)
            .map_err(|err| format!("decode overrides `{}`: {err}", path.display()))
    }

    pub(crate) fn parse_str(text: &str) -> Result<Self, String> {
        let document = text
            .parse::<Value>()
            .map_err(|err| format!("invalid TOML: {err}"))?;
        let Some(table) = document.as_table() else {
            return Err("top-level TOML value must be a table".to_string());
        };
        for key in table.keys() {
            if key != "rule" {
                return Err(format!("unsupported top-level key `{key}`"));
            }
        }
        let Some(rules_value) = table.get("rule") else {
            return Ok(Self::default());
        };
        let Some(rule_array) = rules_value.as_array() else {
            return Err("`rule` must be an array of tables".to_string());
        };

        let mut rules = Vec::with_capacity(rule_array.len());
        for (idx, entry) in rule_array.iter().enumerate() {
            let Some(rule_table) = entry.as_table() else {
                return Err(format!("rule[{idx}] must be a table"));
            };
            rules.push(parse_rule(rule_table, idx)?);
        }

        for (idx, rule) in rules.iter().enumerate() {
            if let Some(earlier) = rules[..idx]
                .iter()
                .position(|other| other.matches_item_key(rule))
            {
                return Err(format!(
                    "rule[{idx}] targets the same item as rule[{earlier}]"
                ));
            }
        }

        Ok(Self { rules })
    }

    /// Fill in every [`FxExtent::Undescribed`] in `lowered`, recording which
    /// rules were used.
    ///
    /// Fails when an item still has no described extension after the rules are
    /// applied: guessing one would silently mis-parse continuations, which is
    /// the class of bug this file exists to prevent.
    pub(crate) fn apply(
        &self,
        lowered: &mut LoweredSpec,
        applied: &mut BTreeSet<usize>,
    ) -> Result<(), String> {
        let profile = lowered.profile;
        let category = lowered.category;
        let edition = (lowered.edition_major, lowered.edition_minor);
        let spec_path = lowered.spec_path.clone();
        // Scoped to this spec so the checks below stay independent of the order
        // editions happen to be lowered in.
        let mut applied_here = BTreeSet::<usize>::new();

        // FRN -> width, so the typed projection plans below can be patched with
        // the same value the decode plan got.
        let mut resolved_by_frn = BTreeMap::<u16, u32>::new();

        for item in &mut lowered.items {
            let Some(plan) = item.variable_plan.as_mut() else {
                continue;
            };
            let undescribed = count_undescribed_extents(plan);
            let inferred = count_inferred_extents(plan);
            if undescribed == 0 && inferred == 0 {
                continue;
            }

            let matched = self.rules.iter().enumerate().find(|(_, rule)| {
                rule.applies_to(profile, category, edition) && rule.frn == item.frn
            });

            let Some((rule_idx, rule)) = matched else {
                if undescribed > 0 {
                    return Err(format!(
                        "`{spec_path}` item I{} (FRN {}) is an extended item whose first part is \
                         {} octets, and the spec does not describe its extension. Add a rule to \
                         specs/decode_overrides.toml giving `fx_extent_bytes` from the standard.",
                        item.item_name,
                        item.frn,
                        plan_first_bytes(plan).unwrap_or(0),
                    ));
                }
                // One-octet extents, the documented default. Settle it here so
                // nothing downstream has to know the width was inferred.
                if let Some(extent_bytes) = normalize_inferred_extents(plan) {
                    resolved_by_frn.insert(item.frn, extent_bytes);
                }
                continue;
            };

            if let Some(guard) = rule.item.as_deref()
                && guard != item.item_name
            {
                return Err(format!(
                    "specs/decode_overrides.toml rule for category {category} FRN {} names item \
                     `{guard}`, but that FRN is item `{}` in `{spec_path}`",
                    item.frn, item.item_name,
                ));
            }

            // Rules address an item by FRN, so one rule carries one width. An
            // item with two open chains — a compound holding two extended
            // subitems — would have that single width stamped onto both, and the
            // documents already disagree between items (I008/100 extends by one
            // octet, I032/050 by three), so assuming they agree here is the kind
            // of guess this file exists to prevent.
            let open = undescribed + inferred;
            if open > 1 {
                return Err(format!(
                    "`{spec_path}` item I{} (FRN {}) has {open} extended chains whose extension the \
                     spec does not describe, and a rule supplies one `fx_extent_bytes` for the \
                     whole item. Per-subitem widths are not expressible yet; do not assume they \
                     match.",
                    item.item_name, item.frn,
                ));
            }

            resolve_open_extents(plan, rule.fx_extent_bytes);
            resolved_by_frn.insert(item.frn, rule.fx_extent_bytes);
            applied_here.insert(rule_idx);
        }

        // The typed layer compiles its own copies of these plans into
        // `CompoundSubitem` steps, so patching `variable_plan` alone would leave
        // them `Undescribed` — which renders as a zero-width chain that returns
        // `None` at runtime, silently dropping every field after it.
        for item in &mut lowered.typed.items {
            let extent_bytes = resolved_by_frn.get(&item.frn).copied();
            for field in &mut item.fields {
                let Some(projection) = field.projection.as_mut() else {
                    continue;
                };
                for step in &mut projection.steps {
                    let TypedProjectionStep::CompoundSubitem {
                        preceding_plans,
                        target_plan,
                        ..
                    } = step
                    else {
                        continue;
                    };
                    let plans = preceding_plans
                        .iter_mut()
                        .chain(std::iter::once(target_plan));
                    for plan in plans {
                        if count_undescribed_extents(plan) + count_inferred_extents(plan) == 0 {
                            continue;
                        }
                        let Some(extent_bytes) = extent_bytes else {
                            return Err(format!(
                                "`{spec_path}` typed projection for `{}` (FRN {}) has an extended \
                                 chain with no described extension. Add a rule to \
                                 specs/decode_overrides.toml giving `fx_extent_bytes`.",
                                field.path, item.frn,
                            ));
                        };
                        resolve_open_extents(plan, extent_bytes);
                    }
                }
            }
        }

        // A rule aimed at an item the spec already describes would silently
        // diverge from the document, so treat it as an authoring error.
        for (rule_idx, rule) in self.rules.iter().enumerate() {
            if !rule.applies_to(profile, category, edition) || applied_here.contains(&rule_idx) {
                continue;
            }
            let Some(item) = lowered.items.iter().find(|item| item.frn == rule.frn) else {
                continue;
            };
            return Err(format!(
                "specs/decode_overrides.toml rule for category {category} FRN {} (item `{}`) is \
                 unnecessary: `{spec_path}` already describes that item's extension. If only some \
                 editions need it, add `edition` to the rule's `match`.",
                rule.frn, item.item_name,
            ));
        }

        applied.extend(applied_here);
        Ok(())
    }

    pub(crate) fn canonical_fingerprint_bytes(
        &self,
        applied: &BTreeSet<usize>,
        scope: DecodeOverridePolicyScope,
    ) -> Result<Vec<u8>, String> {
        if scope == DecodeOverridePolicyScope::RequireFullCoverage
            && let Some(idx) = (0..self.rules.len()).find(|idx| !applied.contains(idx))
        {
            let rule = &self.rules[idx];
            return Err(format!(
                "specs/decode_overrides.toml rule[{idx}] (category {}, FRN {}) matched no \
                 generated item",
                rule.category, rule.frn,
            ));
        }

        // Sorted by content, not by position in the file: reordering rules does
        // not change what they mean, so it must not change the fingerprint and
        // force a regeneration that produces identical output.
        let mut lines = applied
            .iter()
            .filter_map(|idx| self.rules.get(*idx))
            .map(|rule| {
                let edition = match rule.edition {
                    Some((major, minor)) => format!("{major}.{minor}"),
                    None => "*".to_string(),
                };
                format!(
                    "{}:{}:{}:{}:{}",
                    rule.profile.as_str(),
                    rule.category,
                    edition,
                    rule.frn,
                    rule.fx_extent_bytes,
                )
            })
            .collect::<Vec<_>>();
        lines.sort_unstable();

        let mut out = String::from("decode_overrides-v2\n");
        for line in lines {
            out.push_str(&line);
            out.push('\n');
        }
        Ok(out.into_bytes())
    }
}

impl DecodeOverrideRule {
    /// Whether two rules could both claim one item, which would make the value
    /// used depend on file order.
    fn matches_item_key(&self, other: &Self) -> bool {
        self.profile == other.profile
            && self.category == other.category
            && self.frn == other.frn
            // An unscoped rule covers every edition, so it overlaps anything.
            // Two edition-scoped rules only clash when they name the same one.
            && match (self.edition, other.edition) {
                (Some(left), Some(right)) => left == right,
                _ => true,
            }
    }

    fn applies_to(&self, profile: InternalProfile, category: u8, edition: (u8, u8)) -> bool {
        self.profile == profile
            && self.category == category
            && self.edition.is_none_or(|want| want == edition)
    }
}

fn parse_rule(table: &toml::value::Table, idx: usize) -> Result<DecodeOverrideRule, String> {
    for key in table.keys() {
        match key.as_str() {
            "match" | "fx_extent_bytes" | "source" | "note" => {}
            other => return Err(format!("rule[{idx}]: unsupported key `{other}`")),
        }
    }

    let match_value = table
        .get("match")
        .ok_or_else(|| format!("rule[{idx}]: missing `match`"))?;
    let match_table = match_value
        .as_table()
        .ok_or_else(|| format!("rule[{idx}].match must be a table"))?;
    for key in match_table.keys() {
        match key.as_str() {
            "profile" | "category" | "edition" | "frn" | "item" => {}
            other => return Err(format!("rule[{idx}].match: unsupported key `{other}`")),
        }
    }

    let profile_raw = match_table
        .get("profile")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("rule[{idx}].match.profile must be a string"))?;
    let profile = InternalProfile::parse(profile_raw)
        .map_err(|err| format!("rule[{idx}].match.profile: {err}"))?;

    let category = match_table
        .get("category")
        .and_then(Value::as_integer)
        .and_then(|value| u8::try_from(value).ok())
        .ok_or_else(|| format!("rule[{idx}].match.category must be an integer in 0..=255"))?;

    let edition = match match_table.get("edition") {
        None => None,
        Some(value) => {
            let text = value.as_str().ok_or_else(|| {
                format!("rule[{idx}].match.edition must be a string like \"1.3\"")
            })?;
            Some(parse_edition(text).map_err(|err| format!("rule[{idx}].match.edition: {err}"))?)
        }
    };

    let frn = match_table
        .get("frn")
        .and_then(Value::as_integer)
        .and_then(|value| u16::try_from(value).ok())
        .filter(|frn| *frn > 0)
        .ok_or_else(|| format!("rule[{idx}].match.frn must be a positive integer"))?;

    let item = match match_table.get("item") {
        None => None,
        Some(value) => Some(
            value
                .as_str()
                .ok_or_else(|| format!("rule[{idx}].match.item must be a string"))?
                .to_string(),
        ),
    };

    let fx_extent_bytes = table
        .get("fx_extent_bytes")
        .and_then(Value::as_integer)
        .and_then(|value| u32::try_from(value).ok())
        .filter(|bytes| *bytes > 0)
        .ok_or_else(|| format!("rule[{idx}].fx_extent_bytes must be a positive integer"))?;

    Ok(DecodeOverrideRule {
        profile,
        category,
        edition,
        frn,
        item,
        fx_extent_bytes,
    })
}

fn parse_edition(text: &str) -> Result<(u8, u8), String> {
    let (major, minor) = text
        .split_once('.')
        .ok_or_else(|| format!("expected `major.minor`, got `{text}`"))?;
    let major = major
        .parse::<u8>()
        .map_err(|_| format!("major version `{major}` is not an integer in 0..=255"))?;
    let minor = minor
        .parse::<u8>()
        .map_err(|_| format!("minor version `{minor}` is not an integer in 0..=255"))?;
    Ok((major, minor))
}

/// How many separate FX chains in `plan` still have no described extension.
///
/// More than one means a single `fx_extent_bytes` cannot describe the item.
fn count_undescribed_extents(plan: &PlanAstProgram) -> usize {
    count_extents(plan, |extent| *extent == FxExtent::Undescribed)
}

/// How many FX chains in `plan` carry the inferred one-octet default, which a
/// rule may still correct.
fn count_inferred_extents(plan: &PlanAstProgram) -> usize {
    count_extents(plan, |extent| {
        matches!(extent, FxExtent::InferredRepeat { .. })
    })
}

fn count_extents(plan: &PlanAstProgram, predicate: fn(&FxExtent) -> bool) -> usize {
    plan.iter()
        .map(|op| match op {
            PlanAstOp::TakeFxChain { extent, .. } => usize::from(predicate(extent)),
            PlanAstOp::TakeCompound { subitems, .. } => subitems
                .iter()
                .map(|subitem| count_extents(&subitem.plan, predicate))
                .sum(),
            _ => 0,
        })
        .sum()
}

fn plan_first_bytes(plan: &PlanAstProgram) -> Option<u32> {
    plan.iter().find_map(|op| match op {
        PlanAstOp::TakeFxChain {
            first_bytes,
            extent: FxExtent::Undescribed,
        } => Some(*first_bytes),
        PlanAstOp::TakeCompound { subitems, .. } => subitems
            .iter()
            .find_map(|subitem| plan_first_bytes(&subitem.plan)),
        _ => None,
    })
}

/// Settles every chain the spec left open — undescribed or inferred — at
/// `extent_bytes`, which is what a matching rule states.
fn resolve_open_extents(plan: &mut PlanAstProgram, extent_bytes: u32) {
    for op in plan.iter_mut() {
        match op {
            PlanAstOp::TakeFxChain { extent, .. }
                if matches!(
                    extent,
                    FxExtent::Undescribed | FxExtent::InferredRepeat { .. }
                ) =>
            {
                *extent = FxExtent::Repeat { extent_bytes };
            }
            PlanAstOp::TakeCompound { subitems, .. } => {
                for subitem in subitems.iter_mut() {
                    resolve_open_extents(&mut subitem.plan, extent_bytes);
                }
            }
            _ => {}
        }
    }
}

/// Turns the inferred default into a settled `Repeat` without changing its
/// width, so `InferredRepeat` never reaches rendering. Returns the width if any
/// chain carried one.
fn normalize_inferred_extents(plan: &mut PlanAstProgram) -> Option<u32> {
    let mut width = None;
    for op in plan.iter_mut() {
        match op {
            PlanAstOp::TakeFxChain { extent, .. } => {
                if let FxExtent::InferredRepeat { extent_bytes } = *extent {
                    *extent = FxExtent::Repeat { extent_bytes };
                    width = Some(extent_bytes);
                }
            }
            PlanAstOp::TakeCompound { subitems, .. } => {
                for subitem in subitems.iter_mut() {
                    width = normalize_inferred_extents(&mut subitem.plan).or(width);
                }
            }
            _ => {}
        }
    }
    width
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule_toml(edition: Option<&str>, frn: u16, bytes: u32) -> String {
        let edition = match edition {
            Some(edition) => format!(", edition = \"{edition}\""),
            None => String::new(),
        };
        format!(
            "[[rule]]\nmatch = {{ profile = \"cat\", category = 8{edition}, frn = {frn} }}\n\
             fx_extent_bytes = {bytes}\n"
        )
    }

    fn fingerprint(overrides: &DecodeOverrides) -> Vec<u8> {
        let applied = (0..overrides.rules.len()).collect::<BTreeSet<_>>();
        overrides
            .canonical_fingerprint_bytes(&applied, DecodeOverridePolicyScope::RelevantOnly)
            .expect("relevant-only scope should not require coverage")
    }

    /// The rules mean the same thing whichever order they are written in, so the
    /// fingerprint has to agree — otherwise editing the file cosmetically forces
    /// a regeneration that produces byte-identical output.
    #[test]
    fn fingerprint_ignores_the_order_rules_are_written_in() {
        let forwards = DecodeOverrides::parse_str(&format!(
            "{}{}",
            rule_toml(None, 9, 1),
            rule_toml(None, 7, 3)
        ))
        .expect("forwards should parse");
        let backwards = DecodeOverrides::parse_str(&format!(
            "{}{}",
            rule_toml(None, 7, 3),
            rule_toml(None, 9, 1)
        ))
        .expect("backwards should parse");
        assert_eq!(fingerprint(&forwards), fingerprint(&backwards));
    }

    /// The extension width is a fact about one published document, so a rule has
    /// to be able to name the edition it came from.
    #[test]
    fn fingerprint_separates_editions_of_one_item() {
        let unscoped = DecodeOverrides::parse_str(&rule_toml(None, 9, 1)).expect("should parse");
        let scoped =
            DecodeOverrides::parse_str(&rule_toml(Some("1.3"), 9, 1)).expect("should parse");
        assert_ne!(
            fingerprint(&unscoped),
            fingerprint(&scoped),
            "an edition-scoped rule is not the same fact as an unscoped one"
        );
    }

    /// Two rules that could both claim one item make the value depend on file
    /// order, so they are rejected rather than resolved by precedence.
    #[test]
    fn overlapping_rules_for_one_item_are_rejected() {
        let err = DecodeOverrides::parse_str(&format!(
            "{}{}",
            rule_toml(None, 9, 1),
            rule_toml(Some("1.3"), 9, 3)
        ))
        .expect_err("an unscoped rule overlaps every edition-scoped one");
        assert!(err.contains("same item"), "got: {err}");

        let err = DecodeOverrides::parse_str(&format!(
            "{}{}",
            rule_toml(Some("1.3"), 9, 1),
            rule_toml(Some("1.3"), 9, 3)
        ))
        .expect_err("two rules for one edition collide");
        assert!(err.contains("same item"), "got: {err}");
    }

    /// Different editions of the same item are the reason `edition` exists, so
    /// they must coexist.
    #[test]
    fn rules_for_distinct_editions_of_one_item_coexist() {
        let overrides = DecodeOverrides::parse_str(&format!(
            "{}{}",
            rule_toml(Some("1.3"), 9, 1),
            rule_toml(Some("1.4"), 9, 3)
        ))
        .expect("distinct editions should not collide");

        assert!(overrides.rules[0].applies_to(InternalProfile::Cat, 8, (1, 3)));
        assert!(!overrides.rules[0].applies_to(InternalProfile::Cat, 8, (1, 4)));
        assert!(overrides.rules[1].applies_to(InternalProfile::Cat, 8, (1, 4)));
        // An unscoped rule still covers everything.
        let any = DecodeOverrides::parse_str(&rule_toml(None, 9, 1)).expect("should parse");
        assert!(any.rules[0].applies_to(InternalProfile::Cat, 8, (2, 9)));
    }

    #[test]
    fn a_malformed_edition_is_rejected() {
        for bad in ["1", "1.2.3", "x.2", "1.300", ""] {
            let err = DecodeOverrides::parse_str(&rule_toml(Some(bad), 9, 1))
                .expect_err(&format!("`{bad}` should be rejected"));
            assert!(err.contains("edition"), "`{bad}` gave: {err}");
        }
    }
}
