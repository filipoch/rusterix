use serde_json::Value;

use crate::lowering::{
    analyze_rule_node, as_array, as_object, as_str, as_u32, compile_plan_context_free_ast,
    context_free_inner, dependent_selected_rule, expect_tagged, required_str, required_value,
};
use crate::rust_keywords::is_rust_keyword;
use crate::{
    CatalogueItem, SymbolScope, TypedCollisionStrategy, TypedDependentFallbackMode,
    TypedDependentMeta, TypedDocInput, TypedDocNormalization, TypedDocPolicy, TypedDocSource,
    TypedDocText, TypedIdentifierNormalization, TypedIrField, TypedIrItem, TypedKeywordHandling,
    TypedNamingPolicy, TypedProjectionPlan, TypedProjectionStep, TypedQuantityMeta,
    TypedRuleSelection, TypedSymbolMetadata, TypedVariationFamily,
};

impl SymbolScope {
    pub(crate) fn assign(&mut self, input_name: &str) -> Result<TypedSymbolMetadata, String> {
        let normalized_base = normalize_identifier_input(input_name);
        let counter = self.collisions.entry(normalized_base.clone()).or_insert(0);
        *counter = counter
            .checked_add(1)
            .ok_or_else(|| format!("symbol collision counter overflow for `{normalized_base}`"))?;
        let collision_index = *counter;
        let collision_name = if collision_index == 1 {
            normalized_base.clone()
        } else {
            format!("{normalized_base}_{collision_index}")
        };
        let (final_identifier, keyword_escaped) = escape_rust_keyword(collision_name);

        Ok(TypedSymbolMetadata {
            input_name: input_name.to_string(),
            normalized_base,
            collision_index,
            keyword_escaped,
            final_identifier,
        })
    }
}

pub(crate) fn typed_naming_policy() -> TypedNamingPolicy {
    TypedNamingPolicy {
        identifier_normalization: TypedIdentifierNormalization::AsciiLowerSnake,
        keyword_handling: TypedKeywordHandling::RawIdentifier,
        collision_strategy: TypedCollisionStrategy::NumericSuffix,
    }
}

pub(crate) fn typed_doc_policy() -> TypedDocPolicy {
    TypedDocPolicy {
        source_precedence: [
            TypedDocSource::Title,
            TypedDocSource::Definition,
            TypedDocSource::Description,
            TypedDocSource::Remark,
        ],
        normalization: TypedDocNormalization::TrimAndCollapseWhitespace,
    }
}

pub(crate) fn build_typed_ir_item(
    catalogue_item: &CatalogueItem,
    frn: u16,
    item_idx: u16,
    item_name: &str,
    item_symbol_scope: &mut SymbolScope,
) -> Result<TypedIrItem, String> {
    let rule_path = format!("{}.rule", catalogue_item.path);
    let selection = select_typed_rule(&catalogue_item.rule, &rule_path)?;
    let item_doc = extract_doc_text(
        TypedDocInput {
            title: catalogue_item.title.as_deref(),
            documentation: catalogue_item.documentation.as_ref(),
        },
        &format!("I{item_name}"),
        &catalogue_item.path,
    )?;
    let mut field_scope = SymbolScope::default();
    let mut fields = Vec::<TypedIrField>::new();
    let projection_context = ProjectionContext {
        // Repetitive-regular typed getters are rendered on per-element slices, so the
        // top-level REP8 byte is already stripped by the iterator.
        skip_initial_repetitive_regular_step: selection.family
            == TypedVariationFamily::RepetitiveRegular,
        ..ProjectionContext::default()
    };
    collect_typed_fields_from_node(
        selection.node,
        &format!("I{item_name}"),
        TypedDocInput {
            title: catalogue_item.title.as_deref(),
            documentation: catalogue_item.documentation.as_ref(),
        },
        &format!("{rule_path}.contents"),
        &mut fields,
        &mut field_scope,
        &projection_context,
    )?;

    Ok(TypedIrItem {
        item_idx,
        frn,
        item_name: item_name.to_string(),
        variation: selection.family,
        dependent: selection.dependent,
        doc: item_doc,
        symbol: item_symbol_scope.assign(item_name)?,
        fields,
    })
}

fn select_typed_rule<'a>(rule: &'a Value, path: &str) -> Result<TypedRuleSelection<'a>, String> {
    let tagged = expect_tagged(rule, path)?;
    match tagged.tag {
        "ContextFree" => {
            let node = unwrap_rule_envelope_to_node(rule, path)?;
            let family = classify_typed_rule_node(node, &format!("{path}.contents"))?;
            Ok(TypedRuleSelection {
                family,
                dependent: None,
                node,
            })
        }
        "Dependent" => {
            let contents_path = format!("{path}.contents");
            let dependent_obj = as_object(tagged.contents, &contents_path)?;
            let has_default_branch = dependent_obj
                .get("default")
                .is_some_and(|value| !value.is_null());
            let case_count = dependent_obj
                .get("cases")
                .map(|value| as_array(value, &format!("{contents_path}.cases")))
                .transpose()?
                .map_or(0, |cases| cases.len());
            let case_count = u16::try_from(case_count)
                .map_err(|_| format!("{contents_path}.cases: case count exceeds u16 capacity"))?;

            let selected_rule = dependent_selected_rule(tagged.contents, &contents_path)?;
            let selected_node =
                unwrap_rule_envelope_to_node(selected_rule, &format!("{contents_path}.selected"))?;
            let selected_family =
                classify_typed_rule_node(selected_node, &format!("{contents_path}.selected"))?;

            Ok(TypedRuleSelection {
                family: TypedVariationFamily::Dependent,
                dependent: Some(TypedDependentMeta {
                    selected_family,
                    case_count,
                    has_default_branch,
                    fallback_mode: TypedDependentFallbackMode::TypedWhenStableRawOpaque,
                }),
                node: selected_node,
            })
        }
        "Element" | "Group" | "Compound" | "Extended" | "Repetitive" | "Explicit" => {
            let family = classify_typed_rule_node(rule, path)?;
            Ok(TypedRuleSelection {
                family,
                dependent: None,
                node: rule,
            })
        }
        other => Err(format!(
            "{path}.tag: unsupported typed rule envelope `{other}` (expected `ContextFree` or `Dependent`)"
        )),
    }
}

fn unwrap_rule_envelope_to_node<'a>(rule: &'a Value, path: &str) -> Result<&'a Value, String> {
    let tagged = expect_tagged(rule, path)?;
    match tagged.tag {
        "ContextFree" => Ok(tagged.contents),
        "Dependent" => {
            let selected = dependent_selected_rule(tagged.contents, &format!("{path}.contents"))?;
            unwrap_rule_envelope_to_node(selected, &format!("{path}.contents.selected"))
        }
        "Element" | "Group" | "Compound" | "Extended" | "Repetitive" | "Explicit" => Ok(rule),
        other => Err(format!(
            "{path}.tag: unsupported rule envelope `{other}` while unwrapping typed node"
        )),
    }
}

fn classify_typed_rule_node(node: &Value, path: &str) -> Result<TypedVariationFamily, String> {
    let tagged = expect_tagged(node, path)?;
    match tagged.tag {
        "Element" => Ok(TypedVariationFamily::Fixed),
        "Group" => Ok(TypedVariationFamily::Group),
        "Compound" => Ok(TypedVariationFamily::Compound),
        "Extended" => Ok(TypedVariationFamily::Extended),
        "Explicit" => Ok(TypedVariationFamily::Explicit),
        "Repetitive" => classify_repetitive_family(tagged.contents, &format!("{path}.contents")),
        other => Err(format!(
            "{path}.tag: unsupported typed variation family for rule tag `{other}`"
        )),
    }
}

fn classify_repetitive_family(
    contents: &Value,
    path: &str,
) -> Result<TypedVariationFamily, String> {
    let obj = as_object(contents, path)?;
    let repetitive_type = expect_tagged(
        required_value(obj, "type", &format!("{path}.type"))?,
        &format!("{path}.type"),
    )?;
    match repetitive_type.tag {
        "RepetitiveRegular" => Ok(TypedVariationFamily::RepetitiveRegular),
        "RepetitiveFx" => Ok(TypedVariationFamily::RepetitiveFx),
        other => Err(format!(
            "{path}.type.tag: unsupported repetitive variation tag `{other}`"
        )),
    }
}

#[derive(Debug, Clone, Default)]
struct ProjectionContext {
    steps: Vec<TypedProjectionStep>,
    bit_offset_base: u32,
    extended_chain: bool,
    skip_initial_repetitive_regular_step: bool,
}

fn projection_context_with_step(
    context: &ProjectionContext,
    step: TypedProjectionStep,
) -> ProjectionContext {
    let mut next = context.clone();
    next.steps.push(step);
    next.bit_offset_base = 0;
    next.extended_chain = false;
    next.skip_initial_repetitive_regular_step = false;
    next
}

fn projection_context_with_bit_offset(
    context: &ProjectionContext,
    bit_offset_delta: u32,
    extended_chain: bool,
) -> Result<ProjectionContext, String> {
    let mut next = context.clone();
    next.bit_offset_base = next
        .bit_offset_base
        .checked_add(bit_offset_delta)
        .ok_or_else(|| "typed projection bit offset overflow".to_string())?;
    next.extended_chain = extended_chain;
    Ok(next)
}

fn build_projection_plan(
    context: &ProjectionContext,
    bit_len: u16,
) -> Result<Option<TypedProjectionPlan>, String> {
    if bit_len == 0 {
        return Ok(None);
    }
    let bit_offset = u16::try_from(context.bit_offset_base).map_err(|_| {
        format!(
            "typed projection bit offset {} exceeds u16 capacity",
            context.bit_offset_base
        )
    })?;
    Ok(Some(TypedProjectionPlan {
        steps: context.steps.clone(),
        bit_offset,
        bit_len,
        extended_chain: context.extended_chain,
    }))
}

fn require_fixed_rule_bits(rule: &Value, path: &str) -> Result<u32, String> {
    let inner = context_free_inner(rule, path)?;
    let analysis = analyze_rule_node(inner, "", &format!("{path}.contents"))?;
    analysis
        .fixed_bits
        .ok_or_else(|| format!("{path}.contents: typed projection requires fixed-size rule"))
}

#[derive(Debug, Clone, Copy)]
enum NullEntryPolicy {
    Skip,
    ConsumeFxBit,
}

#[derive(Debug, Clone, Copy)]
struct GroupLikeTraversalOptions<'a> {
    group_label: &'a str,
    null_policy: NullEntryPolicy,
    child_extended_chain: bool,
}

fn collect_typed_fields_from_group_like(
    entries: &[Value],
    field_base: &str,
    path: &str,
    out: &mut Vec<TypedIrField>,
    field_scope: &mut SymbolScope,
    context: &ProjectionContext,
    options: GroupLikeTraversalOptions<'_>,
) -> Result<(), String> {
    let mut cursor_bits = 0u32;
    for (idx, entry) in entries.iter().enumerate() {
        let entry_path = format!("{path}.contents[{idx}]");
        if entry.is_null() {
            if matches!(options.null_policy, NullEntryPolicy::ConsumeFxBit) {
                cursor_bits = cursor_bits
                    .checked_add(1)
                    .ok_or_else(|| format!("{entry_path}: typed projection bit offset overflow"))?;
            }
            continue;
        }
        let entry_obj = as_object(entry, &entry_path)?;
        let child_obj = if let Some(tag_value) = entry_obj.get("tag") {
            let tag = as_str(tag_value, &format!("{entry_path}.tag"))?;
            match tag {
                "Item" => as_object(
                    required_value(entry_obj, "contents", &format!("{entry_path}.contents"))?,
                    &format!("{entry_path}.contents"),
                )?,
                "Spare" => {
                    let spare_bits = as_u32(
                        required_value(entry_obj, "contents", &format!("{entry_path}.contents"))?,
                        &format!("{entry_path}.contents"),
                    )?;
                    cursor_bits = cursor_bits.checked_add(spare_bits).ok_or_else(|| {
                        format!("{entry_path}: typed projection bit offset overflow")
                    })?;
                    continue;
                }
                other => {
                    return Err(format!(
                        "{}.tag: unsupported {} entry tag `{other}`",
                        entry_path, options.group_label
                    ));
                }
            }
        } else {
            entry_obj
        };
        let name = required_str(child_obj, "name", &format!("{entry_path}.name"))?;
        let child_rule = required_value(child_obj, "rule", &format!("{entry_path}.rule"))?;
        let child_doc = TypedDocInput {
            title: child_obj.get("title").and_then(Value::as_str),
            documentation: child_obj.get("documentation"),
        };
        let child_base = format!("{field_base}.{name}");
        let selection = select_typed_rule(child_rule, &format!("{entry_path}.rule"))?;
        let child_bits = require_fixed_rule_bits(child_rule, &format!("{entry_path}.rule"))?;
        let child_context =
            projection_context_with_bit_offset(context, cursor_bits, options.child_extended_chain)?;
        collect_typed_fields_from_node(
            selection.node,
            &child_base,
            child_doc,
            &format!("{entry_path}.rule.contents"),
            out,
            field_scope,
            &child_context,
        )?;
        cursor_bits = cursor_bits
            .checked_add(child_bits)
            .ok_or_else(|| format!("{entry_path}: typed projection bit offset overflow"))?;
    }
    Ok(())
}

fn collect_typed_fields_from_node(
    node: &Value,
    field_base: &str,
    doc_input: TypedDocInput<'_>,
    path: &str,
    out: &mut Vec<TypedIrField>,
    field_scope: &mut SymbolScope,
    context: &ProjectionContext,
) -> Result<(), String> {
    let tagged = expect_tagged(node, path)?;
    match tagged.tag {
        "Element" => {
            let element_obj = as_object(tagged.contents, &format!("{path}.contents"))?;
            let bit_size = as_u32(
                required_value(element_obj, "bitSize", &format!("{path}.contents.bitSize"))?,
                &format!("{path}.contents.bitSize"),
            )?;
            let bit_len = u16::try_from(bit_size).map_err(|_| {
                format!("{path}.contents.bitSize: bit length {bit_size} exceeds u16 capacity")
            })?;
            let field_doc = extract_doc_text(doc_input, field_base, path)?;
            let symbol_input = field_base
                .rsplit('.')
                .next()
                .filter(|segment| !segment.is_empty())
                .unwrap_or(field_base);
            out.push(TypedIrField {
                path: field_base.to_string(),
                variation: TypedVariationFamily::Fixed,
                doc: field_doc,
                symbol: field_scope.assign(symbol_input)?,
                quantity: extract_quantity_meta_from_element(
                    tagged.contents,
                    &format!("{path}.contents"),
                )?,
                projection: build_projection_plan(context, bit_len)?,
            });
            Ok(())
        }
        "Group" => {
            let entries = as_array(tagged.contents, &format!("{path}.contents"))?;
            collect_typed_fields_from_group_like(
                entries,
                field_base,
                path,
                out,
                field_scope,
                context,
                GroupLikeTraversalOptions {
                    group_label: "Group",
                    null_policy: NullEntryPolicy::Skip,
                    child_extended_chain: context.extended_chain,
                },
            )
        }
        "Extended" => {
            let entries = as_array(tagged.contents, &format!("{path}.contents"))?;
            collect_typed_fields_from_group_like(
                entries,
                field_base,
                path,
                out,
                field_scope,
                context,
                GroupLikeTraversalOptions {
                    group_label: "Extended",
                    null_policy: NullEntryPolicy::ConsumeFxBit,
                    child_extended_chain: true,
                },
            )
        }
        "Compound" => {
            let subitems = as_array(tagged.contents, &format!("{path}.contents"))?;
            let max_map_bytes = (subitems.len() as u32).div_ceil(7).max(1);

            struct CompoundChild<'a> {
                bit_index: u32,
                name: String,
                doc: TypedDocInput<'a>,
                rule: &'a Value,
                rule_path: String,
                contents_path: String,
            }

            let mut children = Vec::<CompoundChild<'_>>::new();
            for (idx, subitem) in subitems.iter().enumerate() {
                if subitem.is_null() {
                    continue;
                }
                let subitem_path = format!("{path}.contents[{idx}]");
                let subitem_obj = as_object(subitem, &subitem_path)?;
                let subitem_name = subitem_obj
                    .get("name")
                    .and_then(Value::as_str)
                    .filter(|name| !name.trim().is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("subitem_{}", idx + 1));
                let child_doc = TypedDocInput {
                    title: subitem_obj.get("title").and_then(Value::as_str),
                    documentation: subitem_obj.get("documentation"),
                };
                let child_rule =
                    required_value(subitem_obj, "rule", &format!("{subitem_path}.rule"))?;
                children.push(CompoundChild {
                    bit_index: idx as u32,
                    name: subitem_name,
                    doc: child_doc,
                    rule: child_rule,
                    rule_path: format!("{subitem_path}.rule"),
                    contents_path: format!("{subitem_path}.rule.contents"),
                });
            }

            for (child_idx, child) in children.iter().enumerate() {
                let selection = select_typed_rule(child.rule, &child.rule_path)?;
                let mut preceding_plans = Vec::with_capacity(child_idx);
                let mut preceding_bit_indices = Vec::with_capacity(child_idx);
                for preceding in &children[..child_idx] {
                    preceding_bit_indices.push(preceding.bit_index);
                    preceding_plans.push(compile_plan_context_free_ast(
                        preceding.rule,
                        &preceding.rule_path,
                    )?);
                }
                let target_plan = compile_plan_context_free_ast(child.rule, &child.rule_path)?;
                let child_context = projection_context_with_step(
                    context,
                    TypedProjectionStep::CompoundSubitem {
                        max_map_bytes,
                        target_bit_index: child.bit_index,
                        preceding_bit_indices,
                        preceding_plans,
                        target_plan,
                    },
                );
                collect_typed_fields_from_node(
                    selection.node,
                    &format!("{field_base}.{}", child.name),
                    child.doc,
                    &child.contents_path,
                    out,
                    field_scope,
                    &child_context,
                )?;
            }
            Ok(())
        }
        "Repetitive" => {
            let repetitive_obj = as_object(tagged.contents, &format!("{path}.contents"))?;
            let repetitive_type = expect_tagged(
                required_value(repetitive_obj, "type", &format!("{path}.contents.type"))?,
                &format!("{path}.contents.type"),
            )?;
            let variation_rule = required_value(
                repetitive_obj,
                "variation",
                &format!("{path}.contents.variation"),
            )?;
            let selection =
                select_typed_rule(variation_rule, &format!("{path}.contents.variation"))?;
            let child_context = match repetitive_type.tag {
                "RepetitiveRegular" => {
                    let type_obj = as_object(
                        repetitive_type.contents,
                        &format!("{path}.contents.type.contents"),
                    )?;
                    let byte_size = as_u32(
                        required_value(
                            type_obj,
                            "byteSize",
                            &format!("{path}.contents.type.contents.byteSize"),
                        )?,
                        &format!("{path}.contents.type.contents.byteSize"),
                    )?;
                    if byte_size != 1 {
                        return Err(format!(
                            "{path}.contents.type.contents.byteSize: unsupported value `{byte_size}` for typed repetitive projection"
                        ));
                    }
                    let fixed_bits = analyze_rule_node(
                        selection.node,
                        "",
                        &format!("{path}.contents.variation.contents"),
                    )?
                    .fixed_bits
                    .ok_or_else(|| {
                        format!(
                            "{path}.contents.variation: typed repetitive projection requires fixed-size variation"
                        )
                    })?;
                    if fixed_bits % 8 != 0 {
                        return Err(format!(
                            "{path}.contents.variation: repetitive variation must be octet-aligned, got {fixed_bits}"
                        ));
                    }
                    if context.skip_initial_repetitive_regular_step {
                        let mut next = context.clone();
                        next.skip_initial_repetitive_regular_step = false;
                        next
                    } else {
                        projection_context_with_step(
                            context,
                            TypedProjectionStep::RepetitiveRegularFirst {
                                elem_bytes: fixed_bits / 8,
                            },
                        )
                    }
                }
                "RepetitiveFx" => {
                    let fixed_bits = analyze_rule_node(
                        selection.node,
                        "",
                        &format!("{path}.contents.variation.contents"),
                    )?
                    .fixed_bits
                    .ok_or_else(|| {
                        format!(
                            "{path}.contents.variation: typed repetitive-fx projection requires fixed-size variation"
                        )
                    })?;
                    let chunk_bits = fixed_bits.checked_add(1).ok_or_else(|| {
                        format!("{path}.contents.variation: repetitive-fx chunk bit-size overflow")
                    })?;
                    if chunk_bits % 8 != 0 {
                        return Err(format!(
                            "{path}.contents.variation: repetitive-fx chunk must be octet-aligned after FX bit, got {chunk_bits}"
                        ));
                    }
                    projection_context_with_step(
                        context,
                        TypedProjectionStep::RepetitiveFxFirst {
                            chunk_bytes: chunk_bits / 8,
                        },
                    )
                }
                other => {
                    return Err(format!(
                        "{path}.contents.type.tag: unsupported repetitive tag `{other}` while collecting typed fields"
                    ));
                }
            };
            collect_typed_fields_from_node(
                selection.node,
                &format!("{field_base}[]"),
                doc_input,
                &format!("{path}.contents.variation.contents"),
                out,
                field_scope,
                &child_context,
            )
        }
        "Explicit" => Ok(()),
        other => Err(format!(
            "{path}.tag: unsupported rule tag `{other}` while collecting typed fields"
        )),
    }
}

fn extract_doc_text(
    doc_input: TypedDocInput<'_>,
    fallback_label: &str,
    path: &str,
) -> Result<TypedDocText, String> {
    let title = doc_input
        .title
        .map(normalize_doc_text)
        .filter(|normalized| !normalized.is_empty());

    let documentation_obj = doc_input
        .documentation
        .filter(|value| !value.is_null())
        .map(|value| as_object(value, &format!("{path}.documentation")))
        .transpose()?;

    let mut non_title_sections = Vec::<(TypedDocSource, String)>::new();
    for (key, source) in [
        ("definition", TypedDocSource::Definition),
        ("description", TypedDocSource::Description),
        ("remark", TypedDocSource::Remark),
    ] {
        let Some(obj) = documentation_obj else {
            break;
        };
        if let Some(value) = obj.get(key) {
            if value.is_null() {
                continue;
            }
            let raw = value.as_str().ok_or_else(|| {
                format!("{path}.documentation.{key}: expected JSON string or null")
            })?;
            let normalized = normalize_doc_text(raw);
            if !normalized.is_empty() {
                non_title_sections.push((source, normalized));
            }
        }
    }

    if let Some(summary) = title.clone() {
        return Ok(TypedDocText {
            source: TypedDocSource::Title,
            summary,
            text: compose_doc_text(title, &non_title_sections),
        });
    }

    if let Some((source, summary)) = non_title_sections.first().cloned() {
        return Ok(TypedDocText {
            source,
            summary: summary.clone(),
            text: compose_doc_text(None, &non_title_sections),
        });
    }

    Ok(TypedDocText {
        source: TypedDocSource::Fallback,
        summary: format!("No documentation available for {fallback_label}."),
        text: format!("No documentation available for {fallback_label}."),
    })
}

fn compose_doc_text(
    title: Option<String>,
    non_title_sections: &[(TypedDocSource, String)],
) -> String {
    let mut sections = Vec::<String>::new();
    if let Some(title) = title {
        sections.push(title);
        for (source, text) in non_title_sections {
            sections.push(compose_doc_section(*source, text));
        }
        return sections.join("\n\n");
    }

    if non_title_sections.len() <= 1 {
        return non_title_sections
            .first()
            .map(|(_, text)| text.clone())
            .unwrap_or_default();
    }

    for (source, text) in non_title_sections {
        sections.push(compose_doc_section(*source, text));
    }
    sections.join("\n\n")
}

fn compose_doc_section(source: TypedDocSource, text: &str) -> String {
    if matches!(
        source,
        TypedDocSource::Definition | TypedDocSource::Description
    ) && doc_section_text_repeats_heading(source, text)
    {
        return text.to_string();
    }
    format!("{}: {text}", typed_doc_source_heading(source))
}

fn doc_section_text_repeats_heading(source: TypedDocSource, text: &str) -> bool {
    let heading = typed_doc_source_heading(source);
    let Some(prefix) = text.get(..heading.len()) else {
        return false;
    };
    if !prefix.eq_ignore_ascii_case(heading) {
        return false;
    }
    matches!(
        text[heading.len()..].chars().next(),
        None | Some(' ' | ':' | '.' | ',' | ';' | '-' | '(' | '\n')
    )
}

fn normalize_doc_text(raw: &str) -> String {
    let normalized_newlines = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = Vec::<String>::new();
    for line in normalized_newlines.lines() {
        let collapsed = line.split_whitespace().collect::<Vec<_>>().join(" ");
        let trimmed = collapsed.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_string());
        }
    }
    lines.join("\n")
}

fn typed_doc_source_heading(source: TypedDocSource) -> &'static str {
    match source {
        TypedDocSource::Title => "Title",
        TypedDocSource::Definition => "Definition",
        TypedDocSource::Description => "Description",
        TypedDocSource::Remark => "Remark",
        TypedDocSource::Fallback => "Fallback",
    }
}

fn extract_quantity_meta_from_element(
    contents: &Value,
    path: &str,
) -> Result<TypedQuantityMeta, String> {
    let obj = as_object(contents, path)?;
    let content_rule = required_value(obj, "rule", &format!("{path}.rule"))?;
    let content_node = context_free_inner(content_rule, &format!("{path}.rule"))?;
    let content_tagged = expect_tagged(content_node, &format!("{path}.rule.contents"))?;
    if content_tagged.tag == "ContentString" {
        let string_tagged = expect_tagged(
            content_tagged.contents,
            &format!("{path}.rule.contents.contents"),
        )?;
        return Ok(TypedQuantityMeta {
            string_kind: Some(string_tagged.tag.to_string()),
            ..TypedQuantityMeta::default()
        });
    }
    // `ContentInteger` carries signedness and constraints just like
    // `ContentQuantity`; it simply has no unit or LSB scale. Skipping it here
    // used to drop the sign, so two's complement fields decoded as large
    // positive numbers.
    let is_quantity = content_tagged.tag == "ContentQuantity";
    if !is_quantity && content_tagged.tag != "ContentInteger" {
        return Ok(TypedQuantityMeta::default());
    }

    let quantity_obj = as_object(
        content_tagged.contents,
        &format!("{path}.rule.contents.contents"),
    )?;
    let unit = if is_quantity {
        quantity_obj
            .get("unit")
            .map(|value| {
                value.as_str().map(str::to_string).ok_or_else(|| {
                    format!("{path}.rule.contents.contents.unit: expected JSON string")
                })
            })
            .transpose()?
    } else {
        None
    };
    let lsb = if is_quantity {
        quantity_obj
            .get("lsb")
            .map(|value| {
                serde_json::to_string(value).map_err(|err| {
                    format!(
                        "{path}.rule.contents.contents.lsb: failed to serialize metadata: {err}"
                    )
                })
            })
            .transpose()?
    } else {
        None
    };
    let signedness = quantity_obj
        .get("signedness")
        .map(|value| {
            let tagged =
                expect_tagged(value, &format!("{path}.rule.contents.contents.signedness"))?;
            Ok::<String, String>(tagged.tag.to_string())
        })
        .transpose()?;
    let constraint_count = quantity_obj
        .get("constraints")
        .map(|value| as_array(value, &format!("{path}.rule.contents.contents.constraints")))
        .transpose()?
        .map_or(0, |constraints| constraints.len());
    let constraint_count = u16::try_from(constraint_count).map_err(|_| {
        format!("{path}.rule.contents.contents.constraints: count exceeds u16 capacity")
    })?;

    Ok(TypedQuantityMeta {
        unit,
        lsb,
        signedness,
        string_kind: None,
        constraint_count,
    })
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
    let mut ident = if trimmed.is_empty() {
        "value".to_string()
    } else {
        trimmed.to_string()
    };
    if ident.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
        ident.insert(0, 'i');
    }
    ident
}

fn escape_rust_keyword(mut candidate: String) -> (String, bool) {
    if is_rust_keyword(candidate.as_str()) {
        candidate.insert_str(0, "r#");
        return (candidate, true);
    }
    (candidate, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compose_doc_text_avoids_duplicate_definition_heading() {
        assert_eq!(
            compose_doc_text(
                Some("Message Type".to_string()),
                &[(
                    TypedDocSource::Definition,
                    "Definition of the type of message".to_string(),
                )],
            ),
            "Message Type\n\nDefinition of the type of message"
        );
    }

    #[test]
    fn compose_doc_text_keeps_remark_note_prefix() {
        assert_eq!(
            compose_doc_text(
                Some("Time of Day".to_string()),
                &[(TypedDocSource::Remark, "Note: unit is seconds.".to_string())],
            ),
            "Time of Day\n\nRemark: Note: unit is seconds."
        );
    }
}
