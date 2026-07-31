use serde_json::Value;

use super::*;
use crate::render::selectors::is_repetitive_projection_step;
use crate::render::typed::docs::{render_doc_attributes, typed_field_doc_text};
use crate::render::typed::naming::{identifier_with_suffix, typed_field_setter_name};

pub(super) fn render_typed_field_getters(
    out: &mut String,
    item: &TypedIrItem,
    ctx: &TypedRenderContext<'_>,
    indent: usize,
) {
    for field in &item.fields {
        render_doc_attributes(out, indent, &typed_field_doc_text(field));
        let field_name = field.symbol.final_identifier.as_str();
        let bits_name = identifier_with_suffix(field_name, "_bits");
        let bit_layout = typed_field_bit_layout(ctx.field_bits_lookup, item.item_idx, &field.path);
        let projection = field.projection.as_ref();
        // These accessors read one item view, so a field reached through a
        // repetition is the first element's. Say so on the accessor: the
        // selector path (`decode`, the TUI) reports every element, and a reader
        // comparing the two would otherwise see them disagree with no
        // explanation.
        if projection.is_some_and(|plan| plan.steps.iter().any(is_repetitive_projection_step)) {
            render_doc_attributes(
                out,
                indent,
                "Reads the first element only; this item repeats. Use a selector \
                 (`selector_project_element_bits`) to reach the others.",
            );
        }
        let scale_bits = typed_field_lsb_scale_bits(field);
        let semantic = typed_field_semantic_value_kind(
            field,
            bit_layout
                .map(|(_, bit_len)| bit_len)
                .or_else(|| projection.map(|plan| plan.bit_len)),
            scale_bits,
        );

        write_indented_line(
            out,
            indent,
            &format!(
                "pub fn {field_name}(&self) -> Option<{}> {{",
                semantic.rust_type()
            ),
        );
        if let Some((bit_offset, bit_len)) = bit_layout {
            render_typed_semantic_from_raw_bits(
                out,
                indent + 1,
                semantic,
                bit_offset,
                bit_len,
                scale_bits,
            );
        } else if projection.is_some() {
            render_typed_semantic_from_bits_getter(
                out,
                indent + 1,
                semantic,
                bits_name.as_str(),
                scale_bits,
            );
        } else {
            write_indented_line(out, indent + 1, "None");
        }
        write_indented_line(out, indent, "}");
        writeln!(out).unwrap();

        for alias in ctx
            .alias_plan
            .field_aliases(item.item_idx, field.path.as_str())
        {
            render_doc_attributes(
                out,
                indent,
                &format!("Semantic alias for [`Self::{field_name}`]."),
            );
            write_indented_line(
                out,
                indent,
                &format!(
                    "pub fn {alias}(&self) -> Option<{}> {{",
                    semantic.rust_type()
                ),
            );
            write_indented_line(out, indent + 1, &format!("self.{field_name}()"));
            write_indented_line(out, indent, "}");
            writeln!(out).unwrap();
        }

        render_doc_attributes(
            out,
            indent,
            &format!("Raw bit-slice accessor for `{field_name}`."),
        );
        write_indented_line(
            out,
            indent,
            &format!("pub fn {bits_name}(&self) -> Option<FieldBitsRef<'a>> {{"),
        );
        if let Some((bit_offset, bit_len)) = bit_layout {
            write_indented_line(
                out,
                indent + 1,
                &format!("field_bits(self.raw, {bit_offset}u16, {bit_len}u16)"),
            );
        } else if let Some(projection) = projection {
            let helper_name = shared_typed_projection_helper_fn_name(
                &projection.steps,
                projection.extended_chain,
            );
            if let Some(helper_alias) = ctx.projection_helper_aliases.get(helper_name.as_str()) {
                write_indented_line(
                    out,
                    indent + 1,
                    &format!(
                        "{helper_alias}(self.raw, 0u32).and_then(|projected| field_bits(projected, {}u16, {}u16))",
                        projection.bit_offset, projection.bit_len
                    ),
                );
            } else {
                render_projected_field_bits_accessor(
                    out,
                    indent + 1,
                    projection,
                    ctx.projection_plan_registry,
                    ctx.projection_plan_aliases,
                );
            }
        } else {
            write_indented_line(out, indent + 1, "None");
        }
        write_indented_line(out, indent, "}");
        writeln!(out).unwrap();
    }
}

pub(super) fn render_typed_field_setters(
    out: &mut String,
    item: &TypedIrItem,
    field_bits_lookup: &BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    alias_plan: &ResolvedTypedAliases,
    indent: usize,
    frn: u16,
) -> usize {
    let mut setter_count = 0usize;
    for field in &item.fields {
        if field.quantity.string_kind.is_some() {
            continue;
        }
        let Some((bit_offset, bit_len)) =
            typed_field_bit_layout(field_bits_lookup, item.item_idx, &field.path)
        else {
            continue;
        };
        if bit_len == 0 {
            continue;
        }
        let scale_bits = typed_field_lsb_scale_bits(field);
        let semantic = typed_field_semantic_value_kind(field, Some(bit_len), scale_bits);
        let method_name = typed_field_setter_name(field.symbol.final_identifier.as_str());
        let type_name = semantic.rust_type();
        render_doc_attributes(
            out,
            indent,
            &format!("Semantic setter for `{}`.", field.symbol.final_identifier),
        );
        write_indented_line(
            out,
            indent,
            &format!(
                "pub fn {method_name}(&mut self, value: {type_name}) -> Result<&mut Self, TypedEncodeError> {{"
            ),
        );
        write_indented_line(
            out,
            indent + 1,
            &format!(
                "let raw = self.parent.ensure_slot_for_bits({frn}, {bit_offset}u16, {bit_len}u16)"
            ),
        );
        write_indented_line(out, indent + 1, "    ?;");
        match semantic {
            TypedFieldSemanticValueKind::UnsignedU8
            | TypedFieldSemanticValueKind::UnsignedU16
            | TypedFieldSemanticValueKind::UnsignedU32 => {
                write_indented_line(out, indent + 1, "let raw_value = u64::from(value);");
                write_indented_line(
                    out,
                    indent + 1,
                    &format!(
                        "set_bits_u64_checked(raw, {bit_offset}u16, {bit_len}u16, raw_value)?;"
                    ),
                );
                write_indented_line(out, indent + 1, "Ok(self)");
                write_indented_line(out, indent, "}");
            }
            TypedFieldSemanticValueKind::UnsignedU64 => {
                write_indented_line(out, indent + 1, "let raw_value = value;");
                write_indented_line(
                    out,
                    indent + 1,
                    &format!(
                        "set_bits_u64_checked(raw, {bit_offset}u16, {bit_len}u16, raw_value)?;"
                    ),
                );
                write_indented_line(out, indent + 1, "Ok(self)");
                write_indented_line(out, indent, "}");
            }
            // Renders for no field in the current corpus, and that is a property
            // of the specs rather than a gap here: a fixed-layout signed field
            // always carries an LSB scale and so lands in `ScaledF64Signed`,
            // while the plain signed integers (CAT008 I036/I038/I050/I100,
            // CAT009 I030/I080) sit on repetitive element views, which get no
            // setters at all because `ensure_slot_for_bits` addresses an item,
            // not an element. Writing those needs element-aware slots first.
            TypedFieldSemanticValueKind::SignedI8
            | TypedFieldSemanticValueKind::SignedI16
            | TypedFieldSemanticValueKind::SignedI32
            | TypedFieldSemanticValueKind::SignedI64 => {
                write_indented_line(out, indent + 1, "let raw_value = value as i64;");
                write_indented_line(
                    out,
                    indent + 1,
                    &format!(
                        "set_bits_i64_checked(raw, {bit_offset}u16, {bit_len}u16, raw_value)?;"
                    ),
                );
                write_indented_line(out, indent + 1, "Ok(self)");
                write_indented_line(out, indent, "}");
            }
            TypedFieldSemanticValueKind::ScaledF64Unsigned => {
                if let Some(scale_bits) = scale_bits {
                    render_typed_scaled_unsigned_setter_body(
                        out,
                        indent + 1,
                        bit_offset,
                        bit_len,
                        scale_bits,
                    );
                } else {
                    continue;
                }
            }
            TypedFieldSemanticValueKind::ScaledF64Signed => {
                if let Some(scale_bits) = scale_bits {
                    render_typed_scaled_signed_setter_body(
                        out,
                        indent + 1,
                        bit_offset,
                        bit_len,
                        scale_bits,
                    );
                } else {
                    continue;
                }
            }
        }
        for alias in alias_plan.field_aliases(item.item_idx, field.path.as_str()) {
            let alias_name = typed_field_setter_name(alias);
            writeln!(out).unwrap();
            render_doc_attributes(
                out,
                indent,
                &format!("Semantic alias for [`Self::{method_name}`]."),
            );
            write_indented_line(
                out,
                indent,
                &format!(
                    "pub fn {alias_name}(&mut self, value: {type_name}) -> Result<&mut Self, TypedEncodeError> {{"
                ),
            );
            write_indented_line(out, indent + 1, &format!("self.{method_name}(value)"));
            write_indented_line(out, indent, "}");
        }
        setter_count += 1;
    }
    setter_count
}

pub(super) fn build_typed_field_setter_method_specs(
    item: &TypedIrItem,
    field_bits_lookup: &BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    alias_plan: &ResolvedTypedAliases,
) -> (Vec<TypedBuilderHelperMethodSpec>, usize) {
    let mut methods = Vec::new();
    let mut setter_count = 0usize;

    for field in &item.fields {
        if field.quantity.string_kind.is_some() {
            continue;
        }
        let Some((_, bit_len)) =
            typed_field_bit_layout(field_bits_lookup, item.item_idx, &field.path)
        else {
            continue;
        };
        if bit_len == 0 {
            continue;
        }
        let scale_bits = typed_field_lsb_scale_bits(field);
        let semantic = typed_field_semantic_value_kind(field, Some(bit_len), scale_bits);
        let method_name = typed_field_setter_name(field.symbol.final_identifier.as_str());
        let type_name = semantic.rust_type();
        methods.push(TypedBuilderHelperMethodSpec {
            docs: render_doc_attributes_block(&format!(
                "Semantic setter for `{}`.",
                field.symbol.final_identifier
            )),
            signature: format!(
                "    pub fn {method_name}(&mut self, value: {type_name}) -> Result<&mut Self, TypedEncodeError> {{"
            ),
            name: method_name.clone(),
            args: vec!["value".to_string()],
            nested_builder_target_output_path: None,
        });

        for alias in alias_plan.field_aliases(item.item_idx, field.path.as_str()) {
            let alias_name = typed_field_setter_name(alias);
            methods.push(TypedBuilderHelperMethodSpec {
                docs: render_doc_attributes_block(&format!(
                    "Semantic alias for [`Self::{method_name}`]."
                )),
                signature: format!(
                    "    pub fn {alias_name}(&mut self, value: {type_name}) -> Result<&mut Self, TypedEncodeError> {{"
                ),
                name: alias_name,
                args: vec!["value".to_string()],
                nested_builder_target_output_path: None,
            });
        }

        setter_count += 1;
    }

    (methods, setter_count)
}

fn render_doc_attributes_block(text: &str) -> String {
    let mut out = String::new();
    render_doc_attributes(&mut out, 0, text);
    out
}

fn render_typed_scaled_unsigned_setter_body(
    out: &mut String,
    indent: usize,
    bit_offset: u16,
    bit_len: u16,
    scale_bits: u64,
) {
    write_indented_line(
        out,
        indent,
        &format!("let scale = f64::from_bits({scale_bits}u64);"),
    );
    write_indented_line(
        out,
        indent,
        "let raw_value = scaled_f64_to_u64_exact(value, scale)?;",
    );
    write_indented_line(
        out,
        indent,
        &format!("set_bits_u64_checked(raw, {bit_offset}u16, {bit_len}u16, raw_value)?;"),
    );
    write_indented_line(out, indent, "Ok(self)");
    write_indented_line(out, indent, "}");
}

fn render_typed_scaled_signed_setter_body(
    out: &mut String,
    indent: usize,
    bit_offset: u16,
    bit_len: u16,
    scale_bits: u64,
) {
    write_indented_line(
        out,
        indent,
        &format!("let scale = f64::from_bits({scale_bits}u64);"),
    );
    write_indented_line(
        out,
        indent,
        "let raw_value = scaled_f64_to_i64_exact(value, scale)?;",
    );
    write_indented_line(
        out,
        indent,
        &format!("set_bits_i64_checked(raw, {bit_offset}u16, {bit_len}u16, raw_value)?;"),
    );
    write_indented_line(out, indent, "Ok(self)");
    write_indented_line(out, indent, "}");
}

fn render_typed_semantic_from_raw_bits(
    out: &mut String,
    indent: usize,
    semantic: TypedFieldSemanticValueKind,
    bit_offset: u16,
    bit_len: u16,
    scale_bits: Option<u64>,
) {
    match semantic {
        TypedFieldSemanticValueKind::UnsignedU8 => write_indented_line(
            out,
            indent,
            &format!(
                "bits_to_u64(self.raw, {bit_offset}u16, {bit_len}u16).and_then(|value| u8::try_from(value).ok())"
            ),
        ),
        TypedFieldSemanticValueKind::UnsignedU16 => write_indented_line(
            out,
            indent,
            &format!(
                "bits_to_u64(self.raw, {bit_offset}u16, {bit_len}u16).and_then(|value| u16::try_from(value).ok())"
            ),
        ),
        TypedFieldSemanticValueKind::UnsignedU32 => write_indented_line(
            out,
            indent,
            &format!(
                "bits_to_u64(self.raw, {bit_offset}u16, {bit_len}u16).and_then(|value| u32::try_from(value).ok())"
            ),
        ),
        TypedFieldSemanticValueKind::UnsignedU64 => write_indented_line(
            out,
            indent,
            &format!("bits_to_u64(self.raw, {bit_offset}u16, {bit_len}u16)"),
        ),
        TypedFieldSemanticValueKind::SignedI8 => write_indented_line(
            out,
            indent,
            &format!(
                "bits_to_i64(self.raw, {bit_offset}u16, {bit_len}u16).and_then(|value| i8::try_from(value).ok())"
            ),
        ),
        TypedFieldSemanticValueKind::SignedI16 => write_indented_line(
            out,
            indent,
            &format!(
                "bits_to_i64(self.raw, {bit_offset}u16, {bit_len}u16).and_then(|value| i16::try_from(value).ok())"
            ),
        ),
        TypedFieldSemanticValueKind::SignedI32 => write_indented_line(
            out,
            indent,
            &format!(
                "bits_to_i64(self.raw, {bit_offset}u16, {bit_len}u16).and_then(|value| i32::try_from(value).ok())"
            ),
        ),
        TypedFieldSemanticValueKind::SignedI64 => write_indented_line(
            out,
            indent,
            &format!("bits_to_i64(self.raw, {bit_offset}u16, {bit_len}u16)"),
        ),
        TypedFieldSemanticValueKind::ScaledF64Unsigned => {
            if let Some(bits) = scale_bits {
                write_indented_line(
                    out,
                    indent,
                    &format!(
                        "bits_to_u64(self.raw, {bit_offset}u16, {bit_len}u16).map(|value| (value as f64) * f64::from_bits({bits}u64))"
                    ),
                );
            } else {
                write_indented_line(out, indent, "None");
            }
        }
        TypedFieldSemanticValueKind::ScaledF64Signed => {
            if let Some(bits) = scale_bits {
                write_indented_line(
                    out,
                    indent,
                    &format!(
                        "bits_to_i64(self.raw, {bit_offset}u16, {bit_len}u16).map(|value| (value as f64) * f64::from_bits({bits}u64))"
                    ),
                );
            } else {
                write_indented_line(out, indent, "None");
            }
        }
    }
}

fn render_typed_semantic_from_bits_getter(
    out: &mut String,
    indent: usize,
    semantic: TypedFieldSemanticValueKind,
    bits_name: &str,
    scale_bits: Option<u64>,
) {
    let u64_expr = format!(
        "self.{bits_name}().and_then(|bits| bits_to_u64(bits.bytes(), bits.bit_offset(), bits.bit_len()))"
    );
    let i64_expr = format!(
        "self.{bits_name}().and_then(|bits| bits_to_i64(bits.bytes(), bits.bit_offset(), bits.bit_len()))"
    );
    match semantic {
        TypedFieldSemanticValueKind::UnsignedU8 => write_indented_line(
            out,
            indent,
            &format!("{u64_expr}.and_then(|value| u8::try_from(value).ok())"),
        ),
        TypedFieldSemanticValueKind::UnsignedU16 => write_indented_line(
            out,
            indent,
            &format!("{u64_expr}.and_then(|value| u16::try_from(value).ok())"),
        ),
        TypedFieldSemanticValueKind::UnsignedU32 => write_indented_line(
            out,
            indent,
            &format!("{u64_expr}.and_then(|value| u32::try_from(value).ok())"),
        ),
        TypedFieldSemanticValueKind::UnsignedU64 => write_indented_line(out, indent, &u64_expr),
        TypedFieldSemanticValueKind::SignedI8 => write_indented_line(
            out,
            indent,
            &format!("{i64_expr}.and_then(|value| i8::try_from(value).ok())"),
        ),
        TypedFieldSemanticValueKind::SignedI16 => write_indented_line(
            out,
            indent,
            &format!("{i64_expr}.and_then(|value| i16::try_from(value).ok())"),
        ),
        TypedFieldSemanticValueKind::SignedI32 => write_indented_line(
            out,
            indent,
            &format!("{i64_expr}.and_then(|value| i32::try_from(value).ok())"),
        ),
        TypedFieldSemanticValueKind::SignedI64 => write_indented_line(out, indent, &i64_expr),
        TypedFieldSemanticValueKind::ScaledF64Unsigned => {
            if let Some(bits) = scale_bits {
                write_indented_line(
                    out,
                    indent,
                    &format!("{u64_expr}.map(|value| (value as f64) * f64::from_bits({bits}u64))"),
                );
            } else {
                write_indented_line(out, indent, "None");
            }
        }
        TypedFieldSemanticValueKind::ScaledF64Signed => {
            if let Some(bits) = scale_bits {
                write_indented_line(
                    out,
                    indent,
                    &format!("{i64_expr}.map(|value| (value as f64) * f64::from_bits({bits}u64))"),
                );
            } else {
                write_indented_line(out, indent, "None");
            }
        }
    }
}

fn render_projected_field_bits_accessor(
    out: &mut String,
    indent: usize,
    projection: &TypedProjectionPlan,
    projection_plan_registry: &[ProjectionPlanRegistryEntry],
    projection_plan_aliases: &BTreeMap<String, String>,
) {
    render_projected_slice_steps(
        out,
        indent,
        &projection.steps,
        projection_plan_registry,
        projection_plan_aliases,
    );
    write_indented_line(
        out,
        indent,
        &format!(
            "field_bits(projected, {}u16, {}u16)",
            projection.bit_offset, projection.bit_len
        ),
    );
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CompoundProjectionStep<'a> {
    pub(crate) step_idx: usize,
    pub(crate) max_map_bytes: u32,
    pub(crate) target_bit_index: u32,
    pub(crate) preceding_bit_indices: &'a [u32],
    pub(crate) preceding_plans: &'a [PlanAstProgram],
    pub(crate) target_plan: &'a PlanAstProgram,
}

pub(crate) struct ProjectedCompoundAliasContext<'a> {
    pub(crate) projection_plan_registry: &'a [ProjectionPlanRegistryEntry],
    pub(crate) projection_plan_aliases: &'a BTreeMap<String, String>,
}

fn render_projected_slice_steps(
    out: &mut String,
    indent: usize,
    steps: &[TypedProjectionStep],
    projection_plan_registry: &[ProjectionPlanRegistryEntry],
    projection_plan_aliases: &BTreeMap<String, String>,
) {
    if steps.is_empty() {
        write_indented_line(out, indent, "let projected = self.raw;");
    } else {
        write_indented_line(out, indent, "let mut projected = self.raw;");
    }
    for (step_idx, step) in steps.iter().enumerate() {
        match step {
            TypedProjectionStep::RepetitiveRegularFirst { elem_bytes } => {
                write_indented_line(
                    out,
                    indent,
                    &format!(
                        "projected = projection_repetitive_regular_first(projected, usize::try_from({elem_bytes}u32).ok()?)?;"
                    ),
                );
            }
            TypedProjectionStep::RepetitiveFxFirst { chunk_bytes } => {
                write_indented_line(
                    out,
                    indent,
                    &format!(
                        "projected = projection_repetitive_fx_first(projected, usize::try_from({chunk_bytes}u32).ok()?)?;"
                    ),
                );
            }
            TypedProjectionStep::CompoundSubitem {
                max_map_bytes,
                target_bit_index,
                preceding_bit_indices,
                preceding_plans,
                target_plan,
            } => {
                let compound_step = CompoundProjectionStep {
                    step_idx,
                    max_map_bytes: *max_map_bytes,
                    target_bit_index: *target_bit_index,
                    preceding_bit_indices,
                    preceding_plans,
                    target_plan,
                };
                let alias_ctx = ProjectedCompoundAliasContext {
                    projection_plan_registry,
                    projection_plan_aliases,
                };
                render_projected_compound_step(out, indent, compound_step, &alias_ctx);
            }
        }
    }
}

pub(crate) fn render_projected_compound_step(
    out: &mut String,
    indent: usize,
    step: CompoundProjectionStep<'_>,
    alias_ctx: &ProjectedCompoundAliasContext<'_>,
) {
    let Some(target_plan_name) =
        projection_program_name(alias_ctx.projection_plan_registry, step.target_plan)
    else {
        write_indented_line(out, indent, "return None;");
        return;
    };
    let Some(target_plan_alias) = alias_ctx
        .projection_plan_aliases
        .get(target_plan_name)
        .map(String::as_str)
    else {
        write_indented_line(out, indent, "return None;");
        return;
    };
    if step.preceding_bit_indices.len() != step.preceding_plans.len() {
        write_indented_line(out, indent, "return None;");
        return;
    }
    let mut preceding_plan_entries = Vec::<(u32, &str)>::with_capacity(step.preceding_plans.len());
    for (bit_index, plan) in step
        .preceding_bit_indices
        .iter()
        .zip(step.preceding_plans.iter())
    {
        let Some(name) = projection_program_name(alias_ctx.projection_plan_registry, plan) else {
            write_indented_line(out, indent, "return None;");
            return;
        };
        let Some(alias) = alias_ctx
            .projection_plan_aliases
            .get(name)
            .map(String::as_str)
        else {
            write_indented_line(out, indent, "return None;");
            return;
        };
        preceding_plan_entries.push((*bit_index, alias));
    }

    let presence_name = format!("compound_presence_{}", step.step_idx);
    let cursor_name = format!("compound_cursor_{}", step.step_idx);
    let map_len_name = format!("compound_map_len_{}", step.step_idx);
    let bit_idx_name = format!("compound_bit_idx_{}", step.step_idx);
    let target_start_name = format!("compound_target_start_{}", step.step_idx);

    write_indented_line(
        out,
        indent,
        &format!("let mut {presence_name} = [0_u8; 32];"),
    );
    write_indented_line(out, indent, &format!("let mut {cursor_name} = 0usize;"));
    write_indented_line(
        out,
        indent,
        &format!(
            "let {map_len_name} = projection_take_compound_presence(projected, &mut {cursor_name}, usize::try_from({}u32).ok()?, &mut {presence_name})?;",
            step.max_map_bytes
        ),
    );
    write_indented_line(
        out,
        indent,
        &format!(
            "if !projection_compound_bit_set(&{presence_name}[..{map_len_name}], {}u32) {{",
            step.target_bit_index
        ),
    );
    write_indented_line(out, indent + 1, "return None;");
    write_indented_line(out, indent, "}");
    if step.target_bit_index > 0 {
        write_indented_line(
            out,
            indent,
            &format!("for {bit_idx_name} in 0..{}u32 {{", step.target_bit_index),
        );
        write_indented_line(
            out,
            indent + 1,
            &format!(
                "if projection_compound_bit_set(&{presence_name}[..{map_len_name}], {bit_idx_name}) {{"
            ),
        );
        if preceding_plan_entries.is_empty() {
            write_indented_line(out, indent + 2, "return None;");
        } else {
            write_indented_line(out, indent + 2, &format!("match {bit_idx_name} {{"));
            for (bit_index, plan_alias) in preceding_plan_entries {
                write_indented_line(
                    out,
                    indent + 3,
                    &format!("{bit_index}u32 => {plan_alias}(projected, &mut {cursor_name})?,"),
                );
            }
            write_indented_line(out, indent + 3, "_ => return None,");
            write_indented_line(out, indent + 2, "}");
        }
        write_indented_line(out, indent + 1, "}");
        write_indented_line(out, indent, "}");
    }
    write_indented_line(
        out,
        indent,
        &format!("let {target_start_name} = {cursor_name};"),
    );
    write_indented_line(
        out,
        indent,
        &format!("{target_plan_alias}(projected, &mut {cursor_name})?;"),
    );
    write_indented_line(
        out,
        indent,
        &format!("projected = projected.get({target_start_name}..{cursor_name})?;"),
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TypedFieldSemanticValueKind {
    UnsignedU8,
    UnsignedU16,
    UnsignedU32,
    UnsignedU64,
    SignedI8,
    SignedI16,
    SignedI32,
    SignedI64,
    ScaledF64Unsigned,
    ScaledF64Signed,
}

impl TypedFieldSemanticValueKind {
    const fn rust_type(self) -> &'static str {
        match self {
            TypedFieldSemanticValueKind::UnsignedU8 => "u8",
            TypedFieldSemanticValueKind::UnsignedU16 => "u16",
            TypedFieldSemanticValueKind::UnsignedU32 => "u32",
            TypedFieldSemanticValueKind::UnsignedU64 => "u64",
            TypedFieldSemanticValueKind::SignedI8 => "i8",
            TypedFieldSemanticValueKind::SignedI16 => "i16",
            TypedFieldSemanticValueKind::SignedI32 => "i32",
            TypedFieldSemanticValueKind::SignedI64 => "i64",
            TypedFieldSemanticValueKind::ScaledF64Unsigned
            | TypedFieldSemanticValueKind::ScaledF64Signed => "f64",
        }
    }
}

fn typed_field_semantic_value_kind(
    field: &TypedIrField,
    bit_len: Option<u16>,
    scale_bits: Option<u64>,
) -> TypedFieldSemanticValueKind {
    let signed = matches!(field.quantity.signedness.as_deref(), Some("Signed"));
    if scale_bits.is_some() {
        return if signed {
            TypedFieldSemanticValueKind::ScaledF64Signed
        } else {
            TypedFieldSemanticValueKind::ScaledF64Unsigned
        };
    }

    let width = bit_len.unwrap_or(64);
    if signed {
        match width {
            0..=8 => TypedFieldSemanticValueKind::SignedI8,
            9..=16 => TypedFieldSemanticValueKind::SignedI16,
            17..=32 => TypedFieldSemanticValueKind::SignedI32,
            _ => TypedFieldSemanticValueKind::SignedI64,
        }
    } else {
        match width {
            0..=8 => TypedFieldSemanticValueKind::UnsignedU8,
            9..=16 => TypedFieldSemanticValueKind::UnsignedU16,
            17..=32 => TypedFieldSemanticValueKind::UnsignedU32,
            _ => TypedFieldSemanticValueKind::UnsignedU64,
        }
    }
}

fn typed_field_bit_layout(
    field_bits_lookup: &BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    item_idx: u16,
    field_path: &str,
) -> Option<(u16, u16)> {
    field_bits_lookup
        .get(&item_idx)
        .and_then(|fields| fields.get(field_path))
        .copied()
}

fn typed_field_lsb_scale_bits(field: &TypedIrField) -> Option<u64> {
    let factor = typed_field_lsb_scale_factor(field)?;
    if !factor.is_finite() {
        return None;
    }
    Some(factor.to_bits())
}

pub(crate) fn typed_field_lsb_scale_factor(field: &TypedIrField) -> Option<f64> {
    let lsb = field.quantity.lsb.as_deref()?;
    let parsed: Value = serde_json::from_str(lsb).ok()?;
    eval_quantity_scalar(&parsed)
}

fn eval_quantity_scalar(value: &Value) -> Option<f64> {
    let tagged = expect_tagged(value, "lsb").ok()?;
    match tagged.tag {
        "NumInt" => tagged.contents.as_i64().map(|v| v as f64),
        "NumDiv" => {
            let obj = tagged.contents.as_object()?;
            let numerator = eval_quantity_scalar(obj.get("numerator")?)?;
            let denominator = eval_quantity_scalar(obj.get("denominator")?)?;
            if denominator == 0.0 {
                return None;
            }
            Some(numerator / denominator)
        }
        "NumPow" => {
            let obj = tagged.contents.as_object()?;
            let base = obj.get("base")?.as_f64()?;
            let exponent_i64 = obj.get("exponent")?.as_i64()?;
            let exponent = i32::try_from(exponent_i64).ok()?;
            Some(base.powi(exponent))
        }
        _ => None,
    }
}
