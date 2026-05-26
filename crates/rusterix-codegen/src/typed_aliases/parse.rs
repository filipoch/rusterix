use std::fs;
use std::path::Path;

use toml::Value;

use super::names::typed_normalized_explicit_identifier;
use super::{TypedAliasMatch, TypedAliasOverrides, TypedAliasRule};
use crate::InternalProfile;

impl TypedAliasOverrides {
    pub(crate) fn load(path: &Path) -> Result<Self, String> {
        if !path.is_file() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path)
            .map_err(|err| format!("failed to read `{}`: {err}", path.display()))?;
        Self::parse_str(&text)
            .map_err(|err| format!("typed alias overrides `{}`: {err}", path.display()))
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
        Ok(Self { rules })
    }
}

fn parse_rule(
    rule_table: &toml::map::Map<String, Value>,
    idx: usize,
) -> Result<TypedAliasRule, String> {
    for key in rule_table.keys() {
        if !matches!(
            key.as_str(),
            "match"
                | "item_alias"
                | "field_alias"
                | "frn_alias"
                | "suppress_item_alias"
                | "suppress_field_alias"
                | "suppress_frn_alias"
        ) {
            return Err(format!("rule[{idx}] has unsupported key `{key}`"));
        }
    }
    let match_spec = parse_match(rule_table.get("match"), idx)?;
    let item_alias = parse_optional_identifier(rule_table.get("item_alias"), idx, "item_alias")?;
    let field_alias = parse_optional_identifier(rule_table.get("field_alias"), idx, "field_alias")?;
    let frn_alias = parse_optional_frn_alias(rule_table.get("frn_alias"), idx)?;
    let suppress_item_alias = parse_bool(
        rule_table.get("suppress_item_alias"),
        idx,
        "suppress_item_alias",
    )?;
    let suppress_field_alias = parse_bool(
        rule_table.get("suppress_field_alias"),
        idx,
        "suppress_field_alias",
    )?;
    let suppress_frn_alias = parse_bool(
        rule_table.get("suppress_frn_alias"),
        idx,
        "suppress_frn_alias",
    )?;

    if item_alias.is_some() && suppress_item_alias {
        return Err(format!(
            "rule[{idx}] cannot set both `item_alias` and `suppress_item_alias`"
        ));
    }
    if field_alias.is_some() && suppress_field_alias {
        return Err(format!(
            "rule[{idx}] cannot set both `field_alias` and `suppress_field_alias`"
        ));
    }
    if frn_alias.is_some() && suppress_frn_alias {
        return Err(format!(
            "rule[{idx}] cannot set both `frn_alias` and `suppress_frn_alias`"
        ));
    }

    let has_action = item_alias.is_some()
        || field_alias.is_some()
        || frn_alias.is_some()
        || suppress_item_alias
        || suppress_field_alias
        || suppress_frn_alias;
    if !has_action {
        return Err(format!("rule[{idx}] must specify at least one action"));
    }

    if match_spec.field_path.is_some() {
        if item_alias.is_some() || frn_alias.is_some() || suppress_item_alias || suppress_frn_alias
        {
            return Err(format!(
                "rule[{idx}] field-level overrides may only use `field_alias` or `suppress_field_alias`"
            ));
        }
    } else if field_alias.is_some() || suppress_field_alias {
        return Err(format!(
            "rule[{idx}] item-level overrides may not use `field_alias` or `suppress_field_alias`"
        ));
    }

    Ok(TypedAliasRule {
        match_spec,
        item_alias,
        field_alias,
        frn_alias,
        suppress_item_alias,
        suppress_field_alias,
        suppress_frn_alias,
    })
}

fn parse_match(value: Option<&Value>, idx: usize) -> Result<TypedAliasMatch, String> {
    let Some(value) = value else {
        return Err(format!("rule[{idx}] is missing `match`"));
    };
    let Some(table) = value.as_table() else {
        return Err(format!("rule[{idx}].match must be a table"));
    };
    for key in table.keys() {
        if !matches!(
            key.as_str(),
            "profile" | "category" | "frn" | "item" | "field_path"
        ) {
            return Err(format!(
                "rule[{idx}].match has unsupported key `{key}`; edition-specific keys are not supported in Stage 1"
            ));
        }
    }
    Ok(TypedAliasMatch {
        profile: InternalProfile::parse(
            table
                .get("profile")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("rule[{idx}].match.profile must be a string"))?,
        )?,
        category: parse_u8(table.get("category"), idx, "category")?,
        frn: parse_u16(table.get("frn"), idx, "frn")?,
        item: table
            .get("item")
            .map(|value| parse_item_guard(value, idx))
            .transpose()?,
        field_path: table
            .get("field_path")
            .map(|value| parse_field_path(value, idx))
            .transpose()?,
    })
}

fn parse_bool(value: Option<&Value>, idx: usize, key: &str) -> Result<bool, String> {
    match value {
        None => Ok(false),
        Some(value) => value
            .as_bool()
            .ok_or_else(|| format!("rule[{idx}].{key} must be a boolean")),
    }
}

fn parse_u8(value: Option<&Value>, idx: usize, key: &str) -> Result<u8, String> {
    let integer = value
        .and_then(Value::as_integer)
        .ok_or_else(|| format!("rule[{idx}].match.{key} must be an integer"))?;
    u8::try_from(integer).map_err(|_| format!("rule[{idx}].match.{key} must fit in `u8`"))
}

fn parse_u16(value: Option<&Value>, idx: usize, key: &str) -> Result<u16, String> {
    let integer = value
        .and_then(Value::as_integer)
        .ok_or_else(|| format!("rule[{idx}].match.{key} must be an integer"))?;
    u16::try_from(integer).map_err(|_| format!("rule[{idx}].match.{key} must fit in `u16`"))
}

fn parse_item_guard(value: &Value, idx: usize) -> Result<String, String> {
    let item = value
        .as_str()
        .ok_or_else(|| format!("rule[{idx}].match.item must be a string"))?
        .trim()
        .to_string();
    if item.is_empty() {
        return Err(format!("rule[{idx}].match.item must not be empty"));
    }
    Ok(item)
}

fn parse_field_path(value: &Value, idx: usize) -> Result<String, String> {
    let field_path = value
        .as_str()
        .ok_or_else(|| format!("rule[{idx}].match.field_path must be a string"))?
        .trim()
        .to_string();
    if field_path.is_empty() {
        return Err(format!("rule[{idx}].match.field_path must not be empty"));
    }
    if !field_path.contains('/') {
        return Err(format!(
            "rule[{idx}].match.field_path must use canonical `Ixxx/...` form"
        ));
    }
    Ok(field_path)
}

fn parse_optional_identifier(
    value: Option<&Value>,
    idx: usize,
    key: &str,
) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let alias = value
        .as_str()
        .ok_or_else(|| format!("rule[{idx}].{key} must be a string"))?
        .trim()
        .to_string();
    if alias.is_empty() {
        return Err(format!("rule[{idx}].{key} must not be empty"));
    }
    let normalized = typed_normalized_explicit_identifier(alias.as_str());
    if normalized != alias {
        return Err(format!(
            "rule[{idx}].{key} must already be a normalized Rust identifier; try `{normalized}`"
        ));
    }
    Ok(Some(alias))
}

fn parse_optional_frn_alias(value: Option<&Value>, idx: usize) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let alias = value
        .as_str()
        .ok_or_else(|| format!("rule[{idx}].frn_alias must be a string"))?
        .trim()
        .to_string();
    if alias.is_empty() {
        return Err(format!("rule[{idx}].frn_alias must not be empty"));
    }
    if alias.starts_with("FRN_") {
        return Err(format!("rule[{idx}].frn_alias must omit the `FRN_` prefix"));
    }
    if !alias
        .chars()
        .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_')
    {
        return Err(format!(
            "rule[{idx}].frn_alias must be uppercase snake case"
        ));
    }
    Ok(Some(alias))
}
