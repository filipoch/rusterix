use super::*;

pub(super) fn typed_item_ref_name(item: &TypedIrItem) -> String {
    format!(
        "{}Ref",
        typed_symbol_type_stem(item.symbol.final_identifier.as_str())
    )
}

pub(super) fn typed_item_builder_name(item: &TypedIrItem) -> String {
    format!(
        "{}Builder",
        typed_symbol_type_stem(item.symbol.final_identifier.as_str())
    )
}

pub(super) fn typed_item_editor_name(item: &TypedIrItem) -> String {
    format!(
        "{}Editor",
        typed_symbol_type_stem(item.symbol.final_identifier.as_str())
    )
}

pub(super) fn typed_item_iter_name(item: &TypedIrItem) -> String {
    format!(
        "{}Iter",
        typed_symbol_type_stem(item.symbol.final_identifier.as_str())
    )
}

pub(super) fn typed_item_frn_const_name(item: &TypedIrItem) -> String {
    let symbol = item
        .symbol
        .final_identifier
        .strip_prefix("r#")
        .unwrap_or(item.symbol.final_identifier.as_str());
    format!("FRN_{}", symbol.to_ascii_uppercase())
}

pub(super) fn typed_item_element_ref_name(item: &TypedIrItem) -> String {
    format!(
        "{}ElemRef",
        typed_symbol_type_stem(item.symbol.final_identifier.as_str())
    )
}

pub(super) fn typed_carrier_ref_name(item: &TypedIrItem) -> String {
    match item.variation {
        TypedVariationFamily::RepetitiveRegular | TypedVariationFamily::RepetitiveFx => {
            typed_item_element_ref_name(item)
        }
        _ => typed_item_ref_name(item),
    }
}

fn typed_symbol_type_stem(identifier: &str) -> String {
    let normalized = identifier.strip_prefix("r#").unwrap_or(identifier);
    let mut out = String::new();
    for token in normalized.split('_').filter(|token| !token.is_empty()) {
        let mut token_chars = token.chars().filter(|ch| ch.is_ascii_alphanumeric());
        let Some(first) = token_chars.next() else {
            continue;
        };
        if out.is_empty() && first.is_ascii_digit() {
            out.push('N');
        }
        out.push(first.to_ascii_uppercase());
        for ch in token_chars {
            out.push(ch.to_ascii_lowercase());
        }
    }
    if out.is_empty() {
        "Item".to_string()
    } else {
        out
    }
}

pub(super) fn identifier_with_suffix(identifier: &str, suffix: &str) -> String {
    if let Some(stripped) = identifier.strip_prefix("r#") {
        format!("r#{stripped}{suffix}")
    } else {
        format!("{identifier}{suffix}")
    }
}

pub(super) fn typed_field_setter_name(identifier: &str) -> String {
    let base = identifier.strip_prefix("r#").unwrap_or(identifier);
    format!("set_{base}")
}
