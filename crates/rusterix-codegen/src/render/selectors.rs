use super::*;
use std::collections::BTreeSet;

pub(super) const SELECTOR_DESCRIPTION_MAX_LEN: usize = 160;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SelectorBitSource {
    Unavailable,
    WholeItem,
    RepetitiveRegularFirst { elem_bytes: u32 },
    RepetitiveFxFirst { chunk_bytes: u32 },
}

#[derive(Debug, Clone)]
pub(super) struct SelectorEntrySpec {
    pub(super) item_idx: u16,
    pub(super) frn: u16,
    pub(super) item_token: String,
    pub(super) field_token: String,
    pub(super) canonical_path: String,
    pub(super) description: String,
    pub(super) runtime_field_id: u32,
    pub(super) encoding: &'static str,
    pub(super) signedness: &'static str,
    pub(super) unit: String,
    pub(super) scale: f64,
    pub(super) constraints: u16,
    pub(super) bit_len_hint: u16,
    pub(super) source: SelectorBitSource,
    pub(super) projection: Option<TypedProjectionPlan>,
    pub(super) bit_offset: u16,
    pub(super) bit_len: u16,
}

pub(super) fn build_selector_entry_specs(
    lowered: &LoweredSpec,
) -> Result<Vec<SelectorEntrySpec>, String> {
    let mut fixed_path_map = BTreeMap::<(u16, String), (u32, u16, u16)>::new();
    for field in &lowered.fields {
        let item_token = selector_item_token(&field.item_name);
        let canonical_path = selector_field_path(&field.field_name, &item_token);
        fixed_path_map.insert(
            (field.item_idx, canonical_path),
            (field.field_id, field.bit_offset, field.bit_len),
        );
    }

    let mut entries = Vec::new();
    let mut seen_item_paths = BTreeSet::<(u16, String)>::new();
    for item in &lowered.typed.items {
        for field in &item.fields {
            let Some((item_token, field_token, canonical_path)) =
                selector_tokens_from_typed_path(&field.path)
            else {
                continue;
            };
            if !seen_item_paths.insert((item.item_idx, canonical_path.clone())) {
                continue;
            }

            let fixed_layout = fixed_path_map
                .get(&(item.item_idx, canonical_path.clone()))
                .copied();
            let (source, projection, runtime_field_id, bit_offset, bit_len) =
                if let Some((field_id, fixed_bit_offset, fixed_bit_len)) = fixed_layout {
                    let source = selector_source_for_fixed(lowered, item, field);
                    if let Some(source_bit_offset) =
                        selector_source_relative_bit_offset(source, fixed_bit_offset)
                    {
                        (source, None, field_id, source_bit_offset, fixed_bit_len)
                    } else {
                        (SelectorBitSource::Unavailable, None, u32::MAX, 0, 0)
                    }
                } else if let Some(projection) = field.projection.clone() {
                    let projection_bit_offset = projection.bit_offset;
                    let projection_bit_len = projection.bit_len;
                    (
                        selector_source_for_projection(lowered, item),
                        Some(projection),
                        u32::MAX,
                        projection_bit_offset,
                        projection_bit_len,
                    )
                } else {
                    (SelectorBitSource::Unavailable, None, u32::MAX, 0, 0)
                };
            let bit_len_hint = if bit_len > 0 {
                bit_len
            } else {
                field
                    .projection
                    .as_ref()
                    .map_or(0, |projection| projection.bit_len)
            };

            let encoding = selector_encoding_kind(field, bit_len_hint);
            let signedness = selector_signedness_kind(field);
            let unit = field.quantity.unit.clone().unwrap_or_default();
            let scale = typed_field_lsb_scale_factor(field)
                .filter(|value| value.is_finite())
                .unwrap_or(f64::NAN);
            let description = selector_doc_text(&field.doc);

            entries.push(SelectorEntrySpec {
                item_idx: item.item_idx,
                frn: item.frn,
                item_token,
                field_token,
                canonical_path,
                description,
                runtime_field_id,
                encoding,
                signedness,
                unit,
                scale,
                constraints: field.quantity.constraint_count,
                bit_len_hint,
                source,
                projection,
                bit_offset,
                bit_len,
            });
        }
    }

    let max_selector_entries = (u16::MAX as usize) + 1;
    if entries.len() > max_selector_entries {
        return Err(format!(
            "selector entry count {} exceeds supported u16 index capacity {}",
            entries.len(),
            max_selector_entries
        ));
    }

    Ok(entries)
}

fn selector_tokens_from_typed_path(path: &str) -> Option<(String, String, String)> {
    let mut parts = Vec::<String>::new();
    for segment in path.replace("[]", "").split(['.', '/']) {
        let trimmed = segment.trim();
        if trimmed.is_empty() {
            continue;
        }
        parts.push(trimmed.to_ascii_uppercase());
    }
    if parts.is_empty() {
        return None;
    }

    let mut item_token = parts[0].clone();
    if !item_token.starts_with('I') {
        item_token.insert(0, 'I');
    }
    let field_token = if parts.len() == 1 {
        item_token.clone()
    } else {
        parts[1..].join("/")
    };
    let canonical_path = format!("{item_token}/{field_token}");
    Some((item_token, field_token, canonical_path))
}

fn selector_source_for_fixed(
    lowered: &LoweredSpec,
    item: &TypedIrItem,
    field: &TypedIrField,
) -> SelectorBitSource {
    match item.variation {
        TypedVariationFamily::RepetitiveRegular => {
            selector_item_source(lowered, item).unwrap_or(SelectorBitSource::Unavailable)
        }
        TypedVariationFamily::RepetitiveFx => selector_repetitive_first_source(field)
            .or_else(|| selector_item_source(lowered, item))
            .unwrap_or(SelectorBitSource::Unavailable),
        _ => SelectorBitSource::WholeItem,
    }
}

fn selector_source_for_projection(lowered: &LoweredSpec, item: &TypedIrItem) -> SelectorBitSource {
    match item.variation {
        // The REP8 count octet is stripped before typed fields are collected, so no
        // projection step covers it and the selector has to index elements itself.
        TypedVariationFamily::RepetitiveRegular => {
            selector_item_source(lowered, item).unwrap_or(SelectorBitSource::Unavailable)
        }
        // Every other repetition — a top-level FX chain, or one nested inside a
        // compound — keeps its repetitive step in the projection plan, and the
        // element index is applied there instead.
        _ => SelectorBitSource::WholeItem,
    }
}

pub(super) fn is_repetitive_projection_step(step: &TypedProjectionStep) -> bool {
    matches!(
        step,
        TypedProjectionStep::RepetitiveRegularFirst { .. }
            | TypedProjectionStep::RepetitiveFxFirst { .. }
    )
}

/// Whether an element index means anything for this selector, from either side:
/// the item itself repeats, or the field sits inside a repetition reached through
/// the projection plan.
pub(super) fn selector_entry_is_repetitive(entry: &SelectorEntrySpec) -> bool {
    if matches!(
        entry.source,
        SelectorBitSource::RepetitiveRegularFirst { .. }
            | SelectorBitSource::RepetitiveFxFirst { .. }
    ) {
        return true;
    }
    entry
        .projection
        .as_ref()
        .is_some_and(|projection| projection.steps.iter().any(is_repetitive_projection_step))
}

fn selector_item_source(lowered: &LoweredSpec, item: &TypedIrItem) -> Option<SelectorBitSource> {
    let raw_item = lowered.items.get(usize::from(item.item_idx))?;
    match raw_item.variable_plan.as_deref()? {
        [PlanAstOp::TakeRep8 { elem_bytes }] => Some(SelectorBitSource::RepetitiveRegularFirst {
            elem_bytes: *elem_bytes,
        }),
        [PlanAstOp::TakeFxChain { first_bytes, .. }] => {
            Some(SelectorBitSource::RepetitiveFxFirst {
                chunk_bytes: *first_bytes,
            })
        }
        _ => None,
    }
}

fn selector_repetitive_first_source(field: &TypedIrField) -> Option<SelectorBitSource> {
    let projection = field.projection.as_ref()?;
    match projection.steps.first()? {
        TypedProjectionStep::RepetitiveRegularFirst { elem_bytes } => {
            Some(SelectorBitSource::RepetitiveRegularFirst {
                elem_bytes: *elem_bytes,
            })
        }
        TypedProjectionStep::RepetitiveFxFirst { chunk_bytes } => {
            Some(SelectorBitSource::RepetitiveFxFirst {
                chunk_bytes: *chunk_bytes,
            })
        }
        TypedProjectionStep::CompoundSubitem { .. } => None,
    }
}

fn selector_source_relative_bit_offset(source: SelectorBitSource, bit_offset: u16) -> Option<u16> {
    match source {
        SelectorBitSource::RepetitiveRegularFirst { .. } => bit_offset.checked_sub(8),
        SelectorBitSource::Unavailable
        | SelectorBitSource::WholeItem
        | SelectorBitSource::RepetitiveFxFirst { .. } => Some(bit_offset),
    }
}

fn selector_encoding_kind(field: &TypedIrField, bit_len_hint: u16) -> &'static str {
    if let Some(string_kind) = field.quantity.string_kind.as_deref() {
        return match string_kind {
            "StringICAO" => "icao6",
            "StringOctal" => "octal",
            "StringHex" => "hex",
            _ => "raw",
        };
    }

    let doc = field.doc.text.to_ascii_lowercase();
    let path = field.path.to_ascii_lowercase();

    let icao_doc = doc.contains("icao")
        && (doc.contains("6-bit") || doc.contains("six-bit") || doc.contains("six bit"));
    if icao_doc || path.ends_with(".chr") {
        return "icao6";
    }
    if doc.contains("octal") {
        return "octal";
    }
    if doc.contains("hex") || path.ends_with(".adr") {
        return "hex";
    }

    // A lone bit is a flag, unless the spec calls it signed — then it is a
    // one-bit two's complement value holding 0 or -1, and rendering it as
    // true/false would lose the sign. No published spec has one; the ordering
    // is here so that if one appears it does not decode as a flag.
    if bit_len_hint == 1 && field.quantity.signedness.as_deref() != Some("Signed") {
        return "bool";
    }

    if typed_field_lsb_scale_factor(field).is_some() {
        return "float";
    }

    if field.quantity.signedness.is_some() || bit_len_hint > 0 {
        return "int";
    }

    "raw"
}

fn selector_signedness_kind(field: &TypedIrField) -> &'static str {
    match field.quantity.signedness.as_deref() {
        Some("Signed") => "signed",
        Some("Unsigned") => "unsigned",
        _ => "unknown",
    }
}

pub(super) fn selector_doc_text(doc: &TypedDocText) -> String {
    if let Some(summary) = typed_doc_summary(doc) {
        return normalize_selector_description(summary);
    }
    normalize_selector_description(doc.text.as_str())
}

pub(super) fn normalize_selector_description(raw: &str) -> String {
    let compact = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.is_empty() {
        return String::new();
    }
    if compact.len() > SELECTOR_DESCRIPTION_MAX_LEN {
        let mut boundary = SELECTOR_DESCRIPTION_MAX_LEN.saturating_sub(3);
        while !compact.is_char_boundary(boundary) {
            boundary = boundary.saturating_sub(1);
        }
        let mut truncated = compact[..boundary].trim_end().to_string();
        truncated.push_str("...");
        return truncated;
    }
    compact
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TypedQuantityMeta, TypedSymbolMetadata};

    fn test_doc(text: &str) -> TypedDocText {
        TypedDocText {
            source: TypedDocSource::Fallback,
            summary: String::new(),
            text: text.to_owned(),
        }
    }

    fn test_symbol(name: &str) -> TypedSymbolMetadata {
        TypedSymbolMetadata {
            input_name: name.to_owned(),
            normalized_base: name.to_owned(),
            collision_index: 0,
            keyword_escaped: false,
            final_identifier: name.to_owned(),
        }
    }

    fn test_field(path: &str) -> TypedIrField {
        TypedIrField {
            path: path.to_owned(),
            variation: TypedVariationFamily::Fixed,
            doc: test_doc(""),
            symbol: test_symbol("field"),
            quantity: TypedQuantityMeta::default(),
            projection: None,
        }
    }

    #[test]
    fn selector_encoding_kind_preserves_canonical_string_tokens_and_path_heuristics() {
        let mut icao = test_field("I245.CHR");
        icao.quantity.string_kind = Some("StringICAO".to_owned());
        assert_eq!(selector_encoding_kind(&icao, 48), "icao6");

        let mut octal = test_field("I020.MODE3A");
        octal.quantity.string_kind = Some("StringOctal".to_owned());
        assert_eq!(selector_encoding_kind(&octal, 12), "octal");

        let mut hex = test_field("I380.ADR");
        hex.quantity.string_kind = Some("StringHex".to_owned());
        assert_eq!(selector_encoding_kind(&hex, 24), "hex");

        assert_eq!(selector_encoding_kind(&test_field("I245.CHR"), 48), "icao6");
        assert_eq!(selector_encoding_kind(&test_field("I380.ADR"), 24), "hex");
    }

    #[test]
    fn selector_encoding_kind_uses_metadata_classes_for_numeric_fields() {
        let mut scaled = test_field("I040.RHO");
        scaled.quantity.lsb = Some(r#"{"tag":"NumInt","contents":1}"#.to_owned());
        assert_eq!(selector_encoding_kind(&scaled, 16), "float");

        let mut signed = test_field("I020.TYP");
        signed.quantity.signedness = Some("Unsigned".to_owned());
        assert_eq!(selector_encoding_kind(&signed, 8), "int");

        assert_eq!(selector_encoding_kind(&test_field("I020.FX"), 1), "bool");
        assert_eq!(selector_encoding_kind(&test_field("I999.RAW"), 0), "raw");
    }
}
