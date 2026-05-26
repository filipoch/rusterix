use crate::{
    TypedDocSource, TypedDocText, TypedIrField, TypedIrItem, rust_keywords::is_rust_keyword,
};

pub(super) fn canonical_field_path(path: &str) -> String {
    path.replace('.', "/")
}

pub(crate) fn generated_item_alias(item: &TypedIrItem) -> Option<String> {
    let alias = typed_doc_semantic_alias(&item.doc)?;
    if !generated_alias_is_reasonable(alias.as_str()) {
        return None;
    }
    if typed_normalized_identifier(alias.as_str())
        == typed_normalized_identifier(item.symbol.final_identifier.as_str())
    {
        return None;
    }
    Some(alias)
}

pub(crate) fn generated_field_aliases(
    item: &TypedIrItem,
    field: &TypedIrField,
    item_alias_base: Option<&str>,
) -> Vec<String> {
    let mut aliases = Vec::<String>::new();
    let item_name = typed_normalized_identifier(item.symbol.final_identifier.as_str());
    let field_name = typed_normalized_identifier(field.symbol.final_identifier.as_str());
    let field_title_alias = typed_doc_semantic_alias(&field.doc);

    if let Some(alias) = field_title_alias
        .as_ref()
        .filter(|alias| generated_alias_is_reasonable(alias))
        .filter(|alias| typed_normalized_identifier(alias.as_str()) != field_name)
        .filter(|alias| Some(alias.as_str()) != item_alias_base)
    {
        aliases.push(alias.clone());
    }
    if let Some(unit_alias) = typed_unit_semantic_alias(field.quantity.unit.as_deref()) {
        let field_matches_item =
            field_name == item_name || field_title_alias.as_deref() == item_alias_base;
        if field_matches_item
            && typed_normalized_identifier(unit_alias) != field_name
            && aliases.iter().all(|alias| alias != unit_alias)
        {
            aliases.push(unit_alias.to_string());
        }
    }

    aliases
}

fn generated_alias_is_reasonable(alias: &str) -> bool {
    const MAX_ALIAS_LEN: usize = 40;
    const MAX_ALIAS_SEGMENTS: usize = 5;

    if alias.len() > MAX_ALIAS_LEN {
        return false;
    }

    alias
        .split('_')
        .filter(|segment| !segment.is_empty())
        .count()
        <= MAX_ALIAS_SEGMENTS
}

pub(super) fn typed_doc_semantic_alias(doc: &TypedDocText) -> Option<String> {
    if doc.source != TypedDocSource::Title {
        return None;
    }
    let alias = typed_normalized_identifier(doc.summary.as_str());
    if alias == "value" {
        return None;
    }
    Some(alias)
}

pub(super) fn typed_unit_semantic_alias(unit: Option<&str>) -> Option<&'static str> {
    let unit = unit?.trim().to_ascii_lowercase();
    match unit.as_str() {
        "s" | "sec" | "second" | "seconds" => Some("seconds"),
        "ms" | "millisecond" | "milliseconds" => Some("milliseconds"),
        "us" | "microsecond" | "microseconds" | "µs" | "μs" => Some("microseconds"),
        "ns" | "nanosecond" | "nanoseconds" => Some("nanoseconds"),
        "m" | "meter" | "meters" => Some("meters"),
        "km" | "kilometer" | "kilometers" => Some("kilometers"),
        "ft" | "foot" | "feet" => Some("feet"),
        "nmi" | "nm" => Some("nautical_miles"),
        "deg" | "degree" | "degrees" => Some("degrees"),
        "rad" | "radian" | "radians" => Some("radians"),
        "kt" | "kts" | "knot" | "knots" => Some("knots"),
        _ => None,
    }
}

fn normalize_identifier_input(raw: &str) -> String {
    let mut normalized = String::with_capacity(raw.len());
    let mut previous_underscore = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            normalized.push(ch.to_ascii_lowercase());
            previous_underscore = false;
        } else if !previous_underscore {
            normalized.push('_');
            previous_underscore = true;
        }
    }
    let trimmed = normalized.trim_matches('_');
    if trimmed.is_empty() {
        "value".to_string()
    } else {
        trimmed.to_string()
    }
}

pub(crate) fn typed_normalized_identifier(raw: &str) -> String {
    let mut alias = normalize_identifier_input(raw);
    if alias.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
        alias.insert(0, 'i');
    }
    if is_rust_keyword(alias.as_str()) {
        alias.insert_str(0, "r#");
    }
    alias
}

pub(super) fn typed_normalized_explicit_identifier(raw: &str) -> String {
    let Some(keyword) = raw.strip_prefix("r#") else {
        return typed_normalized_identifier(raw);
    };
    let normalized = normalize_identifier_input(keyword);
    if normalized == keyword && is_rust_keyword(keyword) {
        return raw.to_string();
    }
    typed_normalized_identifier(keyword)
}
