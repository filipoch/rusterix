use serde_json::{Map, Value};
use std::collections::BTreeMap;

use crate::discovery::schema_contract_for_profile;
use crate::typed::{build_typed_ir_item, typed_doc_policy, typed_naming_policy};
use crate::{
    CatalogueItem, EXPECTED_CAT_SCHEMA_ROOT_TAG, EXPECTED_REF_SCHEMA_ROOT_TAG,
    FRN_MISSING_SENTINEL, FSPEC_DISPATCH_RUN_MAX_ENTRIES, FxExtent, Invocation, IrField,
    IrFspecDispatchInvalid, IrFspecDispatchRun, IrFspecRun, IrItem, IrUapCase, IrUapSelector,
    IrUapSelectorCase, LocalField, LoweredSpec, PlanAstCompoundSubitem, PlanAstOp, PlanAstProgram,
    RuleAnalysis, SymbolScope, TaggedNode, TypedIrItem, TypedIrSpec,
};

// Keep this aligned with OwnedRawRecordSlots' u64 presence bitmap: slot 0 is
// reserved, leaving FRN 1..=63 and therefore at most 9 root FSPEC bytes.
const MAX_FSPEC_BYTES_SUPPORTED_BY_RAW_RECORD_SLOTS: usize = 9;

// Compound presence maps are decoded into generated local byte arrays, not into
// OwnedRawRecordSlots' FRN presence bitmap.
const MAX_COMPOUND_PRESENCE_MAP_BYTES: u32 = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
enum UapSlot {
    Item(String),
    Spare,
    Rfs,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedUapCase {
    name: String,
    slots: Vec<UapSlot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedUapSelector {
    selector_item_name: String,
    selector_field_token: Option<String>,
    case_mappings: Vec<(u64, String)>,
}

fn extract_uap_item_slots(entries: &[Value], path: &str) -> Result<Vec<UapSlot>, String> {
    let mut slots = Vec::with_capacity(entries.len());
    for (idx, entry) in entries.iter().enumerate() {
        let entry_path = format!("{path}[{idx}]");
        let tagged = expect_tagged(entry, &entry_path)?;
        match tagged.tag {
            "UapItem" => {
                let name_path = format!("{entry_path}.contents");
                let item_name = as_str(tagged.contents, &name_path)?;
                slots.push(UapSlot::Item(item_name.to_string()));
            }
            "UapItemSpare" => slots.push(UapSlot::Spare),
            "UapItemRFS" => slots.push(UapSlot::Rfs),
            other => {
                return Err(format!(
                    "{entry_path}.tag: unsupported UAP entry tag `{other}`"
                ));
            }
        }
    }
    Ok(slots)
}

fn parse_uaps_case(case: &Value, case_path: &str) -> Result<ParsedUapCase, String> {
    let case_entries = as_array(case, case_path)?;
    let case_name = as_str(
        case_entries
            .first()
            .ok_or_else(|| format!("{case_path}: expected case name + UAP entries"))?,
        &format!("{case_path}[0]"),
    )?
    .to_string();
    let case_uap_entries = case_entries
        .get(1)
        .ok_or_else(|| format!("{case_path}: expected case name + UAP entries"))?;
    let case_uap_entries = as_array(case_uap_entries, &format!("{case_path}[1]"))?;
    let slots = extract_uap_item_slots(case_uap_entries, &format!("{case_path}[1]"))?;
    Ok(ParsedUapCase {
        name: case_name,
        slots,
    })
}

fn parse_uaps_cases(cases: &[Value], path: &str) -> Result<Vec<ParsedUapCase>, String> {
    let mut parsed_cases = Vec::with_capacity(cases.len());
    let mut by_name = BTreeMap::<String, usize>::new();
    for (case_idx, case) in cases.iter().enumerate() {
        let case_path = format!("{path}[{case_idx}]");
        let parsed = parse_uaps_case(case, &case_path)?;
        if by_name.insert(parsed.name.clone(), case_idx).is_some() {
            return Err(format!(
                "{case_path}[0]: duplicate UAP case name `{}`",
                parsed.name
            ));
        }
        parsed_cases.push(parsed);
    }
    Ok(parsed_cases)
}

fn parse_uaps_selector(selector: &Value, path: &str) -> Result<ParsedUapSelector, String> {
    let selector_obj = as_object(selector, path)?;
    let selector_item = as_array(
        required_value(selector_obj, "item", &format!("{path}.item"))?,
        &format!("{path}.item"),
    )?;
    let selector_item_name = as_str(
        selector_item
            .first()
            .ok_or_else(|| format!("{path}.item: expected at least one selector item token"))?,
        &format!("{path}.item[0]"),
    )?
    .to_string();
    let selector_field_token = if let Some(token) = selector_item.get(1) {
        Some(as_str(token, &format!("{path}.item[1]"))?.to_string())
    } else {
        None
    };
    if selector_item.len() > 2 {
        return Err(format!(
            "{path}.item: unsupported selector item token arity {}; expected 1 or 2",
            selector_item.len()
        ));
    }

    let selector_cases = as_array(
        required_value(selector_obj, "cases", &format!("{path}.cases"))?,
        &format!("{path}.cases"),
    )?;
    if selector_cases.is_empty() {
        return Err(format!("{path}.cases: expected at least one selector case"));
    }

    let mut case_mappings = Vec::with_capacity(selector_cases.len());
    for (idx, selector_case) in selector_cases.iter().enumerate() {
        let selector_case_path = format!("{path}.cases[{idx}]");
        let entries = as_array(selector_case, &selector_case_path)?;
        if entries.len() != 2 {
            return Err(format!(
                "{selector_case_path}: expected [selector_value, case_name]"
            ));
        }
        let selector_value = entries[0]
            .as_u64()
            .ok_or_else(|| format!("{selector_case_path}[0]: expected unsigned integer"))?;
        let case_name = as_str(&entries[1], &format!("{selector_case_path}[1]"))?.to_string();
        case_mappings.push((selector_value, case_name));
    }

    Ok(ParsedUapSelector {
        selector_item_name,
        selector_field_token,
        case_mappings,
    })
}

fn field_selector_token_matches(field_name: &str, token: &str) -> bool {
    let normalized = field_name.replace('/', ".");
    let needle = token.replace('/', ".");
    normalized.split('.').next_back() == Some(needle.as_str())
}

fn resolve_selector_token_projection(
    typed_items: &[TypedIrItem],
    selector_item_idx: u16,
    selector_item_name: &str,
    field_token: &str,
) -> Result<(u16, u16), String> {
    let typed_item = typed_items
        .get(usize::from(selector_item_idx))
        .ok_or_else(|| {
            "internal error: selector item typed projection index out of bounds".to_string()
        })?;

    let mut matched = None::<(u16, u16)>;
    for field in &typed_item.fields {
        if !field_selector_token_matches(field.path.as_str(), field_token) {
            continue;
        }
        let projection = field.projection.as_ref().ok_or_else(|| {
            format!(
                "selector token `{}` for item `{}` is not directly projectable",
                field_token, selector_item_name
            )
        })?;
        if !projection.steps.is_empty() {
            return Err(format!(
                "selector token `{}` for item `{}` requires non-direct projection steps",
                field_token, selector_item_name
            ));
        }
        let candidate = (projection.bit_offset, projection.bit_len);
        if matched.replace(candidate).is_some() {
            return Err(format!(
                "selector token `{}` for item `{}` is ambiguous",
                field_token, selector_item_name
            ));
        }
    }

    matched.ok_or_else(|| {
        format!(
            "selector token `{}` was not found in item `{}` field set",
            field_token, selector_item_name
        )
    })
}

fn uap_slot_invalid_kind(slot: &UapSlot) -> IrFspecDispatchInvalid {
    match slot {
        UapSlot::Item(_) => IrFspecDispatchInvalid::None,
        UapSlot::Spare => IrFspecDispatchInvalid::Spare,
        UapSlot::Rfs => IrFspecDispatchInvalid::Rfs,
    }
}

fn parse_catalogue_entry(
    by_name: &mut BTreeMap<String, CatalogueItem>,
    obj: &Map<String, Value>,
    entry_path: &str,
    duplicate_label: &str,
) -> Result<String, String> {
    let name_path = format!("{entry_path}.name");
    let name = required_str(obj, "name", &name_path)?.to_string();

    let rule_path = format!("{entry_path}.rule");
    let rule = required_value(obj, "rule", &rule_path)?.clone();
    let title = obj.get("title").and_then(Value::as_str).map(str::to_string);
    let documentation = obj.get("documentation").cloned();

    let inserted = by_name.insert(
        name.clone(),
        CatalogueItem {
            path: entry_path.to_string(),
            rule,
            title,
            documentation,
        },
    );
    if inserted.is_some() {
        return Err(format!("{duplicate_label} `{name}`"));
    }
    Ok(name)
}

pub(crate) fn lower_spec(spec: &Value, invocation: &Invocation) -> Result<LoweredSpec, String> {
    let (expected_root_tag, schema_epoch) = schema_contract_for_profile(invocation.profile)?;

    let root = as_object(spec, "$")?;
    let root_tag = required_str(root, "tag", "$.tag")?;
    if root_tag != expected_root_tag {
        return Err(format!(
            "$.tag: unsupported schema root tag `{root_tag}` (expected `{}`)",
            expected_root_tag
        ));
    }

    let contents = as_object(
        required_value(root, "contents", "$.contents")?,
        "$.contents",
    )?;

    let category = required_u8(contents, "category", "$.contents.category")?;
    if category != invocation.category {
        return Err(format!(
            "$.contents.category: spec category `{category}` does not match requested category `{}`",
            invocation.category
        ));
    }

    let edition = as_object(
        required_value(contents, "edition", "$.contents.edition")?,
        "$.contents.edition",
    )?;
    let edition_major = required_u8(edition, "major", "$.contents.edition.major")?;
    let edition_minor = required_u8(edition, "minor", "$.contents.edition.minor")?;
    if edition_major != invocation.edition_major || edition_minor != invocation.edition_minor {
        return Err(format!(
            "$.contents.edition: spec edition `{}.{}` does not match requested edition `{}.{}`",
            edition_major, edition_minor, invocation.edition_major, invocation.edition_minor
        ));
    }

    let (uap_cases, parsed_uap_selector, catalogue_by_name) = match root_tag {
        EXPECTED_CAT_SCHEMA_ROOT_TAG => {
            let uap_value = required_value(contents, "uap", "$.contents.uap")?;
            let uap_tagged = expect_tagged(uap_value, "$.contents.uap")?;
            let (cases, selector) = if uap_tagged.tag == "Uap" {
                let uap_entries = as_array(uap_tagged.contents, "$.contents.uap.contents")?;
                (
                    vec![ParsedUapCase {
                        name: "default".to_string(),
                        slots: extract_uap_item_slots(uap_entries, "$.contents.uap.contents")?,
                    }],
                    None,
                )
            } else if uap_tagged.tag == "Uaps" {
                let uaps_obj = as_object(uap_tagged.contents, "$.contents.uap.contents")?;
                let cases = as_array(
                    required_value(uaps_obj, "cases", "$.contents.uap.contents.cases")?,
                    "$.contents.uap.contents.cases",
                )?;
                let selector = parse_uaps_selector(
                    required_value(uaps_obj, "selector", "$.contents.uap.contents.selector")?,
                    "$.contents.uap.contents.selector",
                )?;
                (
                    parse_uaps_cases(cases, "$.contents.uap.contents.cases")?,
                    Some(selector),
                )
            } else {
                return Err(format!(
                    "$.contents.uap.tag: unsupported tag `{}` (expected `Uap` or `Uaps`)",
                    uap_tagged.tag
                ));
            };

            let catalogue_entries = as_array(
                required_value(contents, "catalogue", "$.contents.catalogue")?,
                "$.contents.catalogue",
            )?;
            let mut by_name = BTreeMap::<String, CatalogueItem>::new();
            for (idx, entry) in catalogue_entries.iter().enumerate() {
                let entry_path = format!("$.contents.catalogue[{idx}]");
                let obj = as_object(entry, &entry_path)?;
                let _ = parse_catalogue_entry(
                    &mut by_name,
                    obj,
                    &entry_path,
                    "$.contents.catalogue: duplicate catalogue item name",
                )?;
            }
            (cases, selector, by_name)
        }
        EXPECTED_REF_SCHEMA_ROOT_TAG => {
            let item_entries = as_array(
                required_value(contents, "items", "$.contents.items")?,
                "$.contents.items",
            )?;
            let mut item_slots = Vec::with_capacity(item_entries.len());
            let mut by_name = BTreeMap::<String, CatalogueItem>::new();
            for (idx, entry) in item_entries.iter().enumerate() {
                let entry_path = format!("$.contents.items[{idx}]");
                let obj = as_object(entry, &entry_path)?;
                let name = parse_catalogue_entry(
                    &mut by_name,
                    obj,
                    &entry_path,
                    "$.contents.items: duplicate expansion item name",
                )?;
                item_slots.push(UapSlot::Item(name.clone()));
            }
            (
                vec![ParsedUapCase {
                    name: "default".to_string(),
                    slots: item_slots,
                }],
                None,
                by_name,
            )
        }
        _ => {
            return Err(format!(
                "$.tag: unsupported schema root tag `{root_tag}` during lowering"
            ));
        }
    };

    let mut items = Vec::<IrItem>::new();
    let mut fields = Vec::<IrField>::new();
    let mut typed_items = Vec::<TypedIrItem>::new();
    let mut typed_item_symbol_scope = SymbolScope::default();
    let mut item_idx_by_frn_and_name = BTreeMap::<(u16, String), u16>::new();
    let mut next_field_id: u32 = 1;

    for case in &uap_cases {
        for (position, slot) in case.slots.iter().enumerate() {
            let frn = u16::try_from(position + 1).map_err(|_| {
                format!(
                    "UAP case `{}` FRN index {} exceeds u16 capacity",
                    case.name,
                    position + 1
                )
            })?;
            let item_name = match slot {
                UapSlot::Item(name) => name.as_str(),
                UapSlot::Spare | UapSlot::Rfs => continue,
            };
            let key = (frn, item_name.to_string());
            if item_idx_by_frn_and_name.contains_key(&key) {
                continue;
            }
            let catalogue_item = catalogue_by_name.get(item_name).ok_or_else(|| {
                format!(
                    "UAP case `{}` position {} references `{item_name}` but no matching item rule exists",
                    case.name, position
                )
            })?;

            let inner_rule = context_free_inner(
                &catalogue_item.rule,
                &format!("{}.rule", catalogue_item.path),
            )?;
            let item_kind_tag = expect_tagged(
                inner_rule,
                &format!("{}.rule.contents", catalogue_item.path),
            )?
            .tag
            .to_string();
            let analysis = analyze_rule_node(
                inner_rule,
                &format!("I{item_name}"),
                &format!("{}.rule.contents", catalogue_item.path),
            )?;

            let (fixed_size_bytes, variable) = match analysis.fixed_bits {
                Some(bits) => {
                    if bits % 8 != 0 {
                        return Err(format!(
                            "{}.rule.contents: fixed-size item `{item_name}` is not octet-aligned ({bits} bits)",
                            catalogue_item.path
                        ));
                    }
                    let bytes = bits / 8;
                    if bytes > u16::MAX as u32 {
                        return Err(format!(
                            "{}.rule.contents: fixed-size item `{item_name}` exceeds u16 byte capacity ({bytes})",
                            catalogue_item.path
                        ));
                    }
                    (bytes as u16, false)
                }
                None => (0, true),
            };

            let field_offset = fields.len() as u32;
            let mut field_len: u16 = 0;
            if !variable {
                let item_idx_u16 = u16::try_from(items.len())
                    .map_err(|_| "item index exceeds u16 capacity".to_string())?;
                for local_field in &analysis.fields {
                    fields.push(IrField {
                        field_id: next_field_id,
                        item_idx: item_idx_u16,
                        item_name: item_name.to_string(),
                        field_name: local_field.name.clone(),
                        bit_offset: local_field.bit_offset,
                        bit_len: local_field.bit_len,
                    });
                    next_field_id += 1;
                    field_len = field_len
                        .checked_add(1)
                        .ok_or_else(|| "field count exceeds u16 capacity".to_string())?;
                }
            }

            let variable_plan = if variable {
                Some(compile_plan_context_free_ast(
                    &catalogue_item.rule,
                    &format!("{}.rule", catalogue_item.path),
                )?)
            } else {
                None
            };
            let item_idx = u16::try_from(items.len())
                .map_err(|_| "item index exceeds u16 capacity".to_string())?;
            let typed_item = build_typed_ir_item(
                catalogue_item,
                frn,
                item_idx,
                item_name,
                &mut typed_item_symbol_scope,
            )?;

            let item = IrItem {
                frn,
                item_name: item_name.to_string(),
                item_kind_tag,
                fixed_size_bytes,
                variable,
                field_offset,
                field_len,
                variable_plan,
            };

            items.push(item);
            typed_items.push(typed_item);
            item_idx_by_frn_and_name.insert(key, item_idx);
        }
    }

    let mut lowered_uap_cases = Vec::<IrUapCase>::with_capacity(uap_cases.len());
    let mut max_fspec_bytes_usize = 0usize;
    for case in &uap_cases {
        let mut frn_to_item = vec![FRN_MISSING_SENTINEL; case.slots.len() + 1];
        let mut frn_missing_invalid = vec![IrFspecDispatchInvalid::Undefined; case.slots.len() + 1];
        for (position, slot) in case.slots.iter().enumerate() {
            let frn = position + 1;
            frn_missing_invalid[frn] = uap_slot_invalid_kind(slot);
            if let UapSlot::Item(name) = slot {
                let key = (frn as u16, name.clone());
                let item_idx = *item_idx_by_frn_and_name.get(&key).ok_or_else(|| {
                    format!(
                        "internal error: missing item index for UAP case `{}` FRN {} item `{}`",
                        case.name, frn, name
                    )
                })?;
                frn_to_item[frn] = item_idx;
            }
        }

        let case_max_fspec_bytes_usize = case.slots.len().div_ceil(7);
        if case_max_fspec_bytes_usize == 0 {
            return Err(format!(
                "UAP case `{}` FSPEC byte length must be >= 1",
                case.name
            ));
        }
        if case_max_fspec_bytes_usize > MAX_FSPEC_BYTES_SUPPORTED_BY_RAW_RECORD_SLOTS {
            return Err(format!(
                "UAP case `{}` FSPEC byte length {} exceeds supported bound {MAX_FSPEC_BYTES_SUPPORTED_BY_RAW_RECORD_SLOTS}",
                case.name, case_max_fspec_bytes_usize
            ));
        }
        max_fspec_bytes_usize = max_fspec_bytes_usize.max(case_max_fspec_bytes_usize);

        let case_max_fspec_bytes = u8::try_from(case_max_fspec_bytes_usize).map_err(|_| {
            format!(
                "UAP case `{}` FSPEC byte length {} exceeds u8 capacity",
                case.name, case_max_fspec_bytes_usize
            )
        })?;
        let fspec_runs = build_fspec_runs(&items, &frn_to_item, case.slots.len())?;
        let fspec_dispatch_lut = build_fspec_dispatch_lut(
            case_max_fspec_bytes,
            &frn_to_item,
            &frn_missing_invalid,
            &fspec_runs,
        )?;
        lowered_uap_cases.push(IrUapCase {
            name: case.name.clone(),
            frn_to_item,
            frn_missing_invalid,
            fspec_runs,
            fspec_dispatch_lut,
        });
    }
    let default_case = lowered_uap_cases
        .first()
        .ok_or_else(|| "expected at least one lowered UAP case".to_string())?;

    let uap_selector = if let Some(parsed_selector) = parsed_uap_selector {
        let mut selector_frn: Option<u16> = None;
        for case in &uap_cases {
            let mut found_in_case = None::<u16>;
            for (position, slot) in case.slots.iter().enumerate() {
                if let UapSlot::Item(item_name) = slot
                    && item_name == &parsed_selector.selector_item_name
                {
                    let frn = u16::try_from(position + 1).map_err(|_| {
                        format!(
                            "UAP case `{}` selector FRN index {} exceeds u16 capacity",
                            case.name,
                            position + 1
                        )
                    })?;
                    if found_in_case.replace(frn).is_some() {
                        return Err(format!(
                            "UAP case `{}` has duplicate selector item `{}` entries",
                            case.name, parsed_selector.selector_item_name
                        ));
                    }
                }
            }
            let case_selector_frn = found_in_case.ok_or_else(|| {
                format!(
                    "UAP case `{}` does not include selector item `{}`",
                    case.name, parsed_selector.selector_item_name
                )
            })?;
            if let Some(existing_selector_frn) = selector_frn {
                if existing_selector_frn != case_selector_frn {
                    return Err(format!(
                        "UAP selector item `{}` is mapped to different FRNs across cases ({} vs {})",
                        parsed_selector.selector_item_name,
                        existing_selector_frn,
                        case_selector_frn
                    ));
                }
            } else {
                selector_frn = Some(case_selector_frn);
            }
        }
        let selector_frn = selector_frn.ok_or_else(|| {
            "internal error: selector FRN was not resolved for multi-case UAP".to_string()
        })?;
        let selector_idx_usize = usize::from(selector_frn.saturating_sub(1));
        let canonical_slots = &uap_cases[0].slots;
        for (case_idx, case) in uap_cases.iter().enumerate() {
            if case.slots.len() <= selector_idx_usize {
                return Err(format!(
                    "UAP case `{}` shorter than selector FRN {}",
                    case.name, selector_frn
                ));
            }
            for (frn, canonical_slot) in case.slots[..=selector_idx_usize]
                .iter()
                .zip(canonical_slots[..=selector_idx_usize].iter())
            {
                if frn != canonical_slot {
                    return Err(format!(
                        "$.contents.uap.contents.cases[{case_idx}]: selector-aware decoding requires identical FRN mapping up to selector FRN {}",
                        selector_frn
                    ));
                }
            }
        }

        let selector_item_idx = *item_idx_by_frn_and_name
            .get(&(selector_frn, parsed_selector.selector_item_name.clone()))
            .ok_or_else(|| {
                format!(
                    "internal error: missing selector item index for `{}` at FRN {}",
                    parsed_selector.selector_item_name, selector_frn
                )
            })?;
        let selector_item = items
            .get(usize::from(selector_item_idx))
            .ok_or_else(|| "internal error: selector item index out of bounds".to_string())?;
        let (selector_bit_offset, selector_bit_len) = if let Some(field_token) =
            parsed_selector.selector_field_token
        {
            resolve_selector_token_projection(
                &typed_items,
                selector_item_idx,
                parsed_selector.selector_item_name.as_str(),
                field_token.as_str(),
            )?
        } else {
            if selector_item.variable {
                return Err(format!(
                    "selector item `{}` at FRN {} is variable-length and requires a selector field token",
                    parsed_selector.selector_item_name, selector_frn
                ));
            }
            let full_bits = selector_item
                .fixed_size_bytes
                .checked_mul(8)
                .ok_or_else(|| "selector bit width overflow from fixed-size item".to_string())?;
            (0, full_bits)
        };
        if selector_bit_len == 0 {
            return Err(format!(
                "selector item `{}` has zero-width selector bits",
                parsed_selector.selector_item_name
            ));
        }
        if selector_bit_len > 64 {
            return Err(format!(
                "selector item `{}` selector width {} exceeds supported u64 selector width",
                parsed_selector.selector_item_name, selector_bit_len
            ));
        }

        let case_name_to_idx = lowered_uap_cases
            .iter()
            .enumerate()
            .map(|(idx, case)| (case.name.as_str(), idx as u16))
            .collect::<BTreeMap<_, _>>();
        let mut dedup = BTreeMap::<u64, u16>::new();
        for (selector_value, case_name) in parsed_selector.case_mappings {
            let case_idx = *case_name_to_idx.get(case_name.as_str()).ok_or_else(|| {
                format!("selector mapping references unknown UAP case `{case_name}`")
            })?;
            if let Some(existing_case_idx) = dedup.insert(selector_value, case_idx)
                && existing_case_idx != case_idx
            {
                return Err(format!(
                    "selector value {} maps to multiple UAP cases ({}, {})",
                    selector_value, existing_case_idx, case_idx
                ));
            }
        }
        let selector_cases = dedup
            .into_iter()
            .map(|(value, case_idx)| IrUapSelectorCase { value, case_idx })
            .collect::<Vec<_>>();
        Some(IrUapSelector {
            selector_frn,
            selector_item_idx,
            selector_bit_offset,
            selector_bit_len,
            default_case_idx: 0,
            cases: selector_cases,
        })
    } else {
        None
    };

    let max_fspec_bytes = u8::try_from(max_fspec_bytes_usize)
        .map_err(|_| format!("FSPEC byte length {max_fspec_bytes_usize} exceeds u8 capacity"))?;
    let frn_to_item = default_case.frn_to_item.clone();
    let fspec_runs = default_case.fspec_runs.clone();
    let fspec_dispatch_lut = default_case.fspec_dispatch_lut.clone();

    Ok(LoweredSpec {
        spec_path: invocation.spec_path.clone(),
        category,
        edition_major,
        edition_minor,
        profile: invocation.profile,
        schema_epoch: schema_epoch.to_string(),
        max_fspec_bytes,
        items,
        fields,
        frn_to_item,
        fspec_runs,
        fspec_dispatch_lut,
        uap_cases: lowered_uap_cases,
        uap_selector,
        typed: TypedIrSpec {
            naming_policy: typed_naming_policy(),
            doc_policy: typed_doc_policy(),
            items: typed_items,
        },
    })
}

fn build_fspec_runs(
    items: &[IrItem],
    frn_to_item: &[u16],
    frn_count: usize,
) -> Result<Vec<IrFspecRun>, String> {
    let mut runs = Vec::<IrFspecRun>::new();
    for frn in 1..=frn_count {
        let item_idx = *frn_to_item
            .get(frn)
            .ok_or_else(|| "FRN map access out of bounds while building FSPEC runs".to_string())?;
        if item_idx == FRN_MISSING_SENTINEL {
            continue;
        }
        let item = items
            .get(usize::from(item_idx))
            .ok_or_else(|| format!("FSPEC run references item index out of bounds: {item_idx}"))?;
        runs.push(IrFspecRun {
            frn: frn as u16,
            item_idx,
            fixed_size_bytes: item.fixed_size_bytes,
            variable: item.variable,
        });
    }
    Ok(runs)
}

fn build_fspec_dispatch_lut(
    max_fspec_bytes: u8,
    frn_to_item: &[u16],
    frn_missing_invalid: &[IrFspecDispatchInvalid],
    fspec_runs: &[IrFspecRun],
) -> Result<Vec<[IrFspecDispatchRun; 256]>, String> {
    if max_fspec_bytes == 0 {
        return Err("max_fspec_bytes must be >= 1".to_string());
    }
    if usize::from(max_fspec_bytes) > MAX_FSPEC_BYTES_SUPPORTED_BY_RAW_RECORD_SLOTS {
        return Err(format!(
            "max_fspec_bytes {max_fspec_bytes} exceeds supported bound {MAX_FSPEC_BYTES_SUPPORTED_BY_RAW_RECORD_SLOTS}"
        ));
    }
    if frn_missing_invalid.len() != frn_to_item.len() {
        return Err(format!(
            "FRN missing-invalid table length {} does not match FRN_TO_ITEM length {}",
            frn_missing_invalid.len(),
            frn_to_item.len()
        ));
    }

    let mut frn_to_dispatch_idx = vec![FRN_MISSING_SENTINEL; frn_to_item.len()];
    for (dispatch_idx, run) in fspec_runs.iter().enumerate() {
        let dispatch_idx_u16 = u16::try_from(dispatch_idx)
            .map_err(|_| format!("FSPEC dispatch index {dispatch_idx} exceeds u16 capacity"))?;
        let frn_usize = usize::from(run.frn);
        let slot = frn_to_dispatch_idx.get_mut(frn_usize).ok_or_else(|| {
            format!(
                "FSPEC run FRN {} exceeds FRN_TO_ITEM dispatch map bounds",
                run.frn
            )
        })?;
        if *slot != FRN_MISSING_SENTINEL {
            return Err(format!(
                "FSPEC run table contains duplicate FRN {}",
                run.frn
            ));
        }
        *slot = dispatch_idx_u16;
    }

    let mut lut = Vec::<[IrFspecDispatchRun; 256]>::with_capacity(usize::from(max_fspec_bytes));
    for fspec_byte_idx in 0..usize::from(max_fspec_bytes) {
        let mut row = [IrFspecDispatchRun::EMPTY; 256];
        for byte_u16 in 0_u16..=255 {
            let byte = byte_u16 as u8;
            let mut run = IrFspecDispatchRun::EMPTY;

            for bit_idx in 0..FSPEC_DISPATCH_RUN_MAX_ENTRIES {
                let bit_mask = 0x80_u8 >> bit_idx;
                if (byte & bit_mask) == 0 {
                    continue;
                }

                let frn_usize = fspec_byte_idx
                    .checked_mul(7)
                    .and_then(|base| base.checked_add(bit_idx + 1))
                    .ok_or_else(|| "FRN index overflow while building FSPEC LUT".to_string())?;

                let Some(item_idx) = frn_to_item.get(frn_usize).copied() else {
                    run.invalid = IrFspecDispatchInvalid::Undefined;
                    break;
                };
                if item_idx == FRN_MISSING_SENTINEL {
                    let frn = u16::try_from(frn_usize).map_err(|_| {
                        format!("FRN {frn_usize} exceeds u16 capacity while building FSPEC LUT")
                    })?;
                    run.invalid = frn_missing_invalid
                        .get(frn_usize)
                        .copied()
                        .unwrap_or(IrFspecDispatchInvalid::Undefined);
                    run.invalid_frn = frn;
                    break;
                }

                let dispatch_idx = *frn_to_dispatch_idx.get(frn_usize).ok_or_else(|| {
                    format!("FSPEC FRN {frn_usize} dispatch map out of bounds while building LUT")
                })?;
                if dispatch_idx == FRN_MISSING_SENTINEL {
                    return Err(format!(
                        "FSPEC FRN {frn_usize} is present in FRN_TO_ITEM but missing from FSPEC runs"
                    ));
                }

                let run_len = usize::from(run.len);
                if run_len >= run.dispatch_idxs.len() {
                    return Err(format!(
                        "FSPEC dispatch run overflow at fspec_byte_idx={fspec_byte_idx}, byte=0x{byte:02x}"
                    ));
                }
                run.dispatch_idxs[run_len] = dispatch_idx;
                run.len += 1;
            }

            row[usize::from(byte)] = run;
        }
        lut.push(row);
    }

    Ok(lut)
}

pub(crate) fn compile_plan_context_free_ast(
    rule: &Value,
    path: &str,
) -> Result<PlanAstProgram, String> {
    let inner = context_free_inner(rule, path)?;
    compile_plan_rule_node_ast(inner, &format!("{path}.contents"))
}

fn compile_plan_rule_node_ast(node: &Value, path: &str) -> Result<PlanAstProgram, String> {
    let tagged = expect_tagged(node, path)?;
    let op = match tagged.tag {
        "Element" | "Group" => {
            let fixed = analyze_rule_node(node, "", path)?
                .fixed_bits
                .ok_or_else(|| format!("{path}: expected fixed-size rule"))?;
            if fixed % 8 != 0 {
                return Err(format!(
                    "{path}: fixed-size rule uses non-octet-aligned bit size {fixed}"
                ));
            }
            PlanAstOp::TakeN { n_bytes: fixed / 8 }
        }
        "Explicit" => PlanAstOp::TakeLen8,
        "Extended" => compile_extended_plan_ast(tagged.contents, path)?,
        "Repetitive" => compile_repetitive_plan_ast(tagged.contents, &format!("{path}.contents"))?,
        "Compound" => compile_compound_plan_ast(tagged.contents, &format!("{path}.contents"))?,
        other => return Err(format!("{path}.tag: unsupported rule tag `{other}`")),
    };

    Ok(vec![op])
}

/// Lower an `Extended` variation into an FX-chain plan.
///
/// `null` entries mark FX bit positions: the field bits preceding a marker plus
/// the marker itself form one group. Bits trailing the last marker form a final
/// group that carries no FX bit and therefore ends the item.
///
/// The extension size is taken from the last *described* group. A spec that
/// describes only one group says nothing about what a continuation looks like,
/// so that case yields [`FxExtent::Undescribed`] for `specs/decode_overrides.toml`
/// to resolve -- except for a one-octet first part, where one-octet extents are
/// the universal convention in the published documents.
fn compile_extended_plan_ast(contents: &Value, path: &str) -> Result<PlanAstOp, String> {
    let entries = as_array(contents, &format!("{path}.contents"))?;
    if entries.is_empty() {
        return Err(format!("{path}.contents: Extended has empty contents"));
    }

    let mut group_bits = Vec::<u32>::new();
    let mut trailing_bits: u32 = 0;
    let mut pending_bits: u32 = 0;
    let mut saw_shape_entry = false;

    for (idx, entry) in entries.iter().enumerate() {
        let entry_path = format!("{path}.contents[{idx}]");
        if entry.is_null() {
            group_bits.push(pending_bits.saturating_add(1));
            pending_bits = 0;
            continue;
        }
        let entry_tag = expect_tagged(entry, &entry_path)?;
        match entry_tag.tag {
            "Item" | "Spare" => {
                saw_shape_entry = true;
            }
            other => {
                return Err(format!(
                    "{entry_path}.tag: unsupported Extended entry tag `{other}`"
                ));
            }
        }
        pending_bits = pending_bits.saturating_add(extended_entry_bit_size(entry, &entry_path)?);
    }
    trailing_bits = trailing_bits.saturating_add(pending_bits);

    if !saw_shape_entry {
        return Err(format!(
            "{path}.contents: Extended does not contain any Item/Spare entries"
        ));
    }
    if group_bits.is_empty() {
        return Err(format!(
            "{path}.contents: Extended describes no FX bit, so the item has no terminator"
        ));
    }

    let group_bytes = group_bits
        .iter()
        .map(|bits| octet_aligned_bytes(*bits, path, "Extended group"))
        .collect::<Result<Vec<u32>, String>>()?;
    let first_bytes = group_bytes[0];

    let extent = if trailing_bits > 0 {
        if group_bytes.len() > 1 {
            return Err(format!(
                "{path}.contents: Extended mixes {} FX groups with a trailing group carrying no FX bit; unsupported shape",
                group_bytes.len()
            ));
        }
        FxExtent::Tail {
            tail_bytes: octet_aligned_bytes(trailing_bits, path, "Extended trailing group")?,
        }
    } else if group_bytes.len() > 1 {
        // An FX chain continues past the groups the spec spells out, so the
        // extension has to be one repeating size. Every published shape is
        // uniform (all one-octet) or a wider first part followed by one-octet
        // extents; a spec whose extensions disagree cannot be expressed as
        // `first + extent` and must not be silently reduced to its last group.
        let extents = &group_bytes[1..];
        let extent_bytes = extents[0];
        if extents.iter().any(|bytes| *bytes != extent_bytes) {
            return Err(format!(
                "{path}.contents: Extended extension groups differ in size ({extents:?} octets); \
                 an FX chain repeats one extent, so this shape is unsupported"
            ));
        }
        FxExtent::Repeat { extent_bytes }
    } else if first_bytes == 1 {
        // A single one-octet group. The spec does not describe the extension,
        // but every published document makes it one octet, so carry that as a
        // default an override can still correct rather than as a described fact.
        FxExtent::InferredRepeat { extent_bytes: 1 }
    } else {
        FxExtent::Undescribed
    };

    Ok(PlanAstOp::TakeFxChain {
        first_bytes,
        extent,
    })
}

fn extended_entry_bit_size(entry: &Value, entry_path: &str) -> Result<u32, String> {
    let tagged = expect_tagged(entry, entry_path)?;
    if tagged.tag == "Spare" {
        return as_u32(tagged.contents, &format!("{entry_path}.contents"));
    }
    let contents = as_object(tagged.contents, &format!("{entry_path}.contents"))?;
    let rule = required_value(contents, "rule", &format!("{entry_path}.contents.rule"))?;
    let inner = context_free_inner(rule, &format!("{entry_path}.contents.rule"))?;
    analyze_rule_node(inner, "", &format!("{entry_path}.contents.rule.contents"))?
        .fixed_bits
        .ok_or_else(|| format!("{entry_path}.contents.rule: Extended entries must be fixed-size"))
}

fn octet_aligned_bytes(bits: u32, path: &str, label: &str) -> Result<u32, String> {
    if bits == 0 || !bits.is_multiple_of(8) {
        return Err(format!(
            "{path}.contents: {label} spans {bits} bits, which is not a positive whole number of octets"
        ));
    }
    Ok(bits / 8)
}

fn compile_repetitive_plan_ast(contents: &Value, path: &str) -> Result<PlanAstOp, String> {
    let obj = as_object(contents, path)?;
    let type_value = required_value(obj, "type", &format!("{path}.type"))?;
    let type_tagged = expect_tagged(type_value, &format!("{path}.type"))?;
    let variation = required_value(obj, "variation", &format!("{path}.variation"))?;

    match type_tagged.tag {
        "RepetitiveRegular" => {
            let type_obj = as_object(type_tagged.contents, &format!("{path}.type.contents"))?;
            let byte_size = required_u32(
                type_obj,
                "byteSize",
                &format!("{path}.type.contents.byteSize"),
            )?;
            if byte_size != 1 {
                return Err(format!(
                    "{path}.type.contents.byteSize: unsupported value `{byte_size}` for RepetitiveRegular (expected 1 for REP8)"
                ));
            }

            let fixed_bits = analyze_rule_node(variation, "", &format!("{path}.variation"))?
                .fixed_bits
                .ok_or_else(|| {
                    format!("{path}.variation: repetitive variation must be fixed-size")
                })?;
            if fixed_bits % 8 != 0 {
                return Err(format!(
                    "{path}.variation: repetitive variation bit size must be octet-aligned, got {fixed_bits}"
                ));
            }

            let elem_bytes = fixed_bits / 8;
            if elem_bytes == 0 {
                return Err(format!(
                    "{path}.variation: repetitive element size must be at least 1 byte"
                ));
            }

            Ok(PlanAstOp::TakeRep8 { elem_bytes })
        }
        "RepetitiveFx" => {
            let fixed_bits = analyze_rule_node(variation, "", &format!("{path}.variation"))?
                .fixed_bits
                .ok_or_else(|| {
                    format!("{path}.variation: repetitive-fx variation must be fixed-size")
                })?;
            let chunk_bits = fixed_bits.checked_add(1).ok_or_else(|| {
                format!("{path}.variation: repetitive-fx chunk bit size overflow")
            })?;
            if chunk_bits % 8 != 0 {
                return Err(format!(
                    "{path}.variation: repetitive-fx chunk bits must be octet-aligned after FX bit, got {chunk_bits}"
                ));
            }
            let chunk_bytes = chunk_bits / 8;
            if chunk_bytes == 0 {
                return Err(format!(
                    "{path}.variation: repetitive-fx chunk size must be at least 1 byte"
                ));
            }
            Ok(PlanAstOp::TakeFxChain {
                first_bytes: chunk_bytes,
                extent: FxExtent::Repeat {
                    extent_bytes: chunk_bytes,
                },
            })
        }
        other => Err(format!(
            "{path}.type.tag: unsupported Repetitive type tag `{other}`"
        )),
    }
}

fn compile_compound_plan_ast(contents: &Value, path: &str) -> Result<PlanAstOp, String> {
    let subitems = as_array(contents, path)?;
    if subitems.is_empty() {
        return Err(format!("{path}: Compound has empty subitem list"));
    }

    let subitem_count = subitems.len() as u32;
    let max_map_bytes = subitem_count.div_ceil(7).max(1);
    if max_map_bytes > MAX_COMPOUND_PRESENCE_MAP_BYTES {
        return Err(format!(
            "{path}: Compound requires {max_map_bytes} presence-map bytes, exceeds v1 max of {MAX_COMPOUND_PRESENCE_MAP_BYTES}"
        ));
    }

    let mut compiled_subitems = Vec::<PlanAstCompoundSubitem>::with_capacity(subitems.len());
    for (idx, subitem) in subitems.iter().enumerate() {
        let subitem_path = format!("{path}[{idx}]");
        if subitem.is_null() {
            continue;
        }
        let subitem_obj = as_object(subitem, &subitem_path)?;

        let subitem_rule_path = format!("{subitem_path}.rule");
        let subitem_rule = required_value(subitem_obj, "rule", &subitem_rule_path)?;
        let subplan = compile_plan_context_free_ast(subitem_rule, &subitem_rule_path)?;
        if subplan.is_empty() {
            return Err(format!("{subitem_path}: compiled subplan is empty"));
        }

        compiled_subitems.push(PlanAstCompoundSubitem {
            bit_index: idx as u32,
            plan: subplan,
        });
    }

    Ok(PlanAstOp::TakeCompound {
        max_map_bytes,
        subitems: compiled_subitems,
    })
}

pub(crate) fn analyze_rule_node(
    node: &Value,
    field_base: &str,
    path: &str,
) -> Result<RuleAnalysis, String> {
    let tagged = expect_tagged(node, path)?;
    match tagged.tag {
        "Element" => analyze_element(tagged.contents, field_base, path),
        "Group" => analyze_group(tagged.contents, field_base, path),
        "Extended" | "Repetitive" | "Compound" | "Explicit" => Ok(RuleAnalysis {
            fixed_bits: None,
            fields: Vec::new(),
        }),
        other => Err(format!("{path}.tag: unsupported rule tag `{other}`")),
    }
}

fn analyze_element(contents: &Value, field_base: &str, path: &str) -> Result<RuleAnalysis, String> {
    let obj = as_object(contents, &format!("{path}.contents"))?;
    let bit_size = required_u32(obj, "bitSize", &format!("{path}.contents.bitSize"))?;
    if bit_size == 0 {
        return Err(format!("{path}.contents.bitSize: must be > 0"));
    }
    if bit_size > u16::MAX as u32 {
        return Err(format!(
            "{path}.contents.bitSize: bit length {bit_size} exceeds u16 capacity"
        ));
    }

    Ok(RuleAnalysis {
        fixed_bits: Some(bit_size),
        fields: vec![LocalField {
            name: if field_base.is_empty() {
                "field".to_string()
            } else {
                field_base.to_string()
            },
            bit_offset: 0,
            bit_len: bit_size as u16,
        }],
    })
}

fn analyze_group(contents: &Value, field_base: &str, path: &str) -> Result<RuleAnalysis, String> {
    let entries = as_array(contents, &format!("{path}.contents"))?;
    let mut cursor_bits: u32 = 0;
    let mut fields = Vec::<LocalField>::new();

    for (idx, entry) in entries.iter().enumerate() {
        let entry_path = format!("{path}.contents[{idx}]");
        if entry.is_null() {
            continue;
        }
        let entry_obj = as_object(entry, &entry_path)?;

        let (rule_path, child_name_opt, child_rule, spare_bits_opt) = if let Some(tag_value) =
            entry_obj.get("tag")
        {
            let tag = as_str(tag_value, &format!("{entry_path}.tag"))?;
            match tag {
                "Spare" => {
                    let spare_bits = as_u32(
                        required_value(entry_obj, "contents", &format!("{entry_path}.contents"))?,
                        &format!("{entry_path}.contents"),
                    )?;
                    (
                        String::new(),
                        None,
                        required_value(entry_obj, "contents", &format!("{entry_path}.contents"))?,
                        Some(spare_bits),
                    )
                }
                "Item" => {
                    let child_obj = as_object(
                        required_value(entry_obj, "contents", &format!("{entry_path}.contents"))?,
                        &format!("{entry_path}.contents"),
                    )?;
                    let name =
                        required_str(child_obj, "name", &format!("{entry_path}.contents.name"))?;
                    let child_name = if field_base.is_empty() {
                        name.to_string()
                    } else {
                        format!("{field_base}.{name}")
                    };
                    let child_rule =
                        required_value(child_obj, "rule", &format!("{entry_path}.contents.rule"))?;
                    (
                        format!("{entry_path}.contents.rule"),
                        Some(child_name),
                        child_rule,
                        None,
                    )
                }
                other => {
                    return Err(format!(
                        "{entry_path}.tag: unsupported Group entry tag `{other}`"
                    ));
                }
            }
        } else {
            let name = required_str(entry_obj, "name", &format!("{entry_path}.name"))?;
            let child_name = if field_base.is_empty() {
                name.to_string()
            } else {
                format!("{field_base}.{name}")
            };
            let child_rule = required_value(entry_obj, "rule", &format!("{entry_path}.rule"))?;
            (
                format!("{entry_path}.rule"),
                Some(child_name),
                child_rule,
                None,
            )
        };

        if let Some(spare_bits) = spare_bits_opt {
            if spare_bits == 0 {
                return Err(format!("{entry_path}.contents: Spare bit size must be > 0"));
            }
            cursor_bits = cursor_bits
                .checked_add(spare_bits)
                .ok_or_else(|| format!("{entry_path}: bit-size overflow while processing Spare"))?;
            continue;
        }

        let child_name = child_name_opt.ok_or_else(|| {
            format!("{entry_path}: internal error while resolving Group item entry")
        })?;
        let child_inner = context_free_inner(child_rule, &rule_path)?;
        let child_analysis =
            analyze_rule_node(child_inner, &child_name, &format!("{rule_path}.contents"))?;

        let Some(child_bits) = child_analysis.fixed_bits else {
            return Ok(RuleAnalysis {
                fixed_bits: None,
                fields: Vec::new(),
            });
        };

        for child_field in child_analysis.fields {
            let shifted = (child_field.bit_offset as u32)
                .checked_add(cursor_bits)
                .ok_or_else(|| format!("{entry_path}: field bit offset overflow"))?;
            let shifted_u16 = u16::try_from(shifted).map_err(|_| {
                format!("{entry_path}: field bit offset {shifted} exceeds u16 capacity")
            })?;
            fields.push(LocalField {
                name: child_field.name,
                bit_offset: shifted_u16,
                bit_len: child_field.bit_len,
            });
        }

        cursor_bits = cursor_bits
            .checked_add(child_bits)
            .ok_or_else(|| format!("{entry_path}: bit-size overflow while processing Item"))?;
    }

    Ok(RuleAnalysis {
        fixed_bits: Some(cursor_bits),
        fields,
    })
}

pub(crate) fn context_free_inner<'a>(rule: &'a Value, path: &str) -> Result<&'a Value, String> {
    let tagged = expect_tagged(rule, path)?;
    match tagged.tag {
        "ContextFree" => Ok(tagged.contents),
        "Dependent" => dependent_selected_rule(tagged.contents, &format!("{path}.contents")),
        other => Err(format!(
            "{path}.tag: unsupported rule envelope `{other}` (expected `ContextFree` or `Dependent`)"
        )),
    }
}

pub(crate) fn dependent_selected_rule<'a>(
    contents: &'a Value,
    path: &str,
) -> Result<&'a Value, String> {
    let obj = as_object(contents, path)?;

    if let Some(default_rule) = obj.get("default").filter(|value| !value.is_null()) {
        return Ok(default_rule);
    }

    let cases = as_array(
        required_value(obj, "cases", &format!("{path}.cases"))?,
        &format!("{path}.cases"),
    )?;
    let first_case = cases
        .first()
        .ok_or_else(|| format!("{path}.cases: expected at least one case or non-null default"))?;
    let first_case_entries = as_array(first_case, &format!("{path}.cases[0]"))?;
    let branch_rule = first_case_entries
        .get(1)
        .ok_or_else(|| format!("{path}.cases[0]: expected selector + branch rule"))?;
    if branch_rule.is_null() {
        return Err(format!("{path}.cases[0][1]: branch rule must not be null"));
    }
    Ok(branch_rule)
}

pub(crate) fn expect_tagged<'a>(value: &'a Value, path: &str) -> Result<TaggedNode<'a>, String> {
    let obj = as_object(value, path)?;
    let tag = required_str(obj, "tag", &format!("{path}.tag"))?;
    let contents = required_value(obj, "contents", &format!("{path}.contents"))?;
    Ok(TaggedNode { tag, contents })
}

pub(crate) fn required_value<'a>(
    obj: &'a Map<String, Value>,
    key: &str,
    path: &str,
) -> Result<&'a Value, String> {
    obj.get(key)
        .ok_or_else(|| format!("{path}: missing required key `{key}`"))
}

pub(crate) fn required_str<'a>(
    obj: &'a Map<String, Value>,
    key: &str,
    path: &str,
) -> Result<&'a str, String> {
    as_str(required_value(obj, key, path)?, path)
}

pub(crate) fn required_u8(obj: &Map<String, Value>, key: &str, path: &str) -> Result<u8, String> {
    let value = as_u32(required_value(obj, key, path)?, path)?;
    u8::try_from(value).map_err(|_| format!("{path}: value `{value}` exceeds u8 range"))
}

pub(crate) fn required_u32(obj: &Map<String, Value>, key: &str, path: &str) -> Result<u32, String> {
    as_u32(required_value(obj, key, path)?, path)
}

pub(crate) fn as_object<'a>(
    value: &'a Value,
    path: &str,
) -> Result<&'a Map<String, Value>, String> {
    value
        .as_object()
        .ok_or_else(|| format!("{path}: expected JSON object"))
}

pub(crate) fn as_array<'a>(value: &'a Value, path: &str) -> Result<&'a [Value], String> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("{path}: expected JSON array"))
}

pub(crate) fn as_str<'a>(value: &'a Value, path: &str) -> Result<&'a str, String> {
    value
        .as_str()
        .ok_or_else(|| format!("{path}: expected JSON string"))
}

pub(crate) fn as_u32(value: &Value, path: &str) -> Result<u32, String> {
    let raw = value
        .as_u64()
        .ok_or_else(|| format!("{path}: expected JSON unsigned integer"))?;
    u32::try_from(raw).map_err(|_| format!("{path}: value `{raw}` exceeds u32 range"))
}
