use super::*;

/// Render an [`FxExtent`] as the trailing `extent_bytes, tail_bytes` argument
/// pair the generated `take_fx_chain` helpers expect, where a zero means "this
/// kind of continuation does not apply".
fn fx_extent_args(extent: FxExtent) -> String {
    match extent {
        // `DecodeOverrides::apply` normalises `InferredRepeat` into `Repeat`, so
        // it should not reach here; render it the same way regardless, so a path
        // that ever skipped that pass degrades to the documented default rather
        // than to a zero-width chain that decodes nothing.
        FxExtent::Repeat { extent_bytes } | FxExtent::InferredRepeat { extent_bytes } => {
            format!("{extent_bytes}usize, 0usize")
        }
        FxExtent::Tail { tail_bytes } => format!("0usize, {tail_bytes}usize"),
        FxExtent::Undescribed => "0usize, 0usize".to_string(),
    }
}

#[derive(Debug, Clone)]
pub(super) struct ProjectionPlanRegistryEntry {
    pub(super) name: String,
    pub(super) program: PlanAstProgram,
}

pub(super) fn collect_projection_plan_registry(
    lowered: &LoweredSpec,
) -> Vec<ProjectionPlanRegistryEntry> {
    let mut registry = Vec::<ProjectionPlanRegistryEntry>::new();
    for item in &lowered.typed.items {
        for field in &item.fields {
            let Some(projection) = field.projection.as_ref() else {
                continue;
            };
            for step in &projection.steps {
                let TypedProjectionStep::CompoundSubitem {
                    preceding_plans,
                    target_plan,
                    ..
                } = step
                else {
                    continue;
                };
                for plan in preceding_plans {
                    register_projection_program(plan, &mut registry);
                }
                register_projection_program(target_plan, &mut registry);
            }
        }
    }
    registry
}

pub(super) fn register_projection_program(
    program: &PlanAstProgram,
    registry: &mut Vec<ProjectionPlanRegistryEntry>,
) -> String {
    if let Some(existing) = registry.iter().find(|entry| entry.program == *program) {
        return existing.name.clone();
    }

    for op in program {
        if let PlanAstOp::TakeCompound { subitems, .. } = op {
            for subitem in subitems {
                register_projection_program(&subitem.plan, registry);
            }
        }
    }

    let name = shared_typed_projection_plan_fn_name(program);
    registry.push(ProjectionPlanRegistryEntry {
        name: name.clone(),
        program: program.clone(),
    });
    name
}

pub(super) fn projection_program_name<'a>(
    registry: &'a [ProjectionPlanRegistryEntry],
    program: &PlanAstProgram,
) -> Option<&'a str> {
    registry
        .iter()
        .find(|entry| entry.program == *program)
        .map(|entry| entry.name.as_str())
}

pub(super) fn build_projection_plan_aliases(
    registry: &[ProjectionPlanRegistryEntry],
) -> BTreeMap<String, String> {
    let mut names = registry
        .iter()
        .map(|entry| entry.name.clone())
        .collect::<Vec<_>>();
    names.sort_unstable();
    names.dedup();

    names
        .into_iter()
        .enumerate()
        .map(|(idx, name)| (name, format!("pp{idx}")))
        .collect()
}

pub(super) fn build_decode_plan_aliases(
    variable_items: &[(usize, String)],
) -> BTreeMap<String, String> {
    let mut names = variable_items
        .iter()
        .map(|(_, name)| name.clone())
        .collect::<Vec<_>>();
    names.sort_unstable();
    names.dedup();

    names
        .into_iter()
        .enumerate()
        .map(|(idx, name)| (name, format!("dp{idx}")))
        .collect()
}

pub(super) fn build_projection_helper_aliases(lowered: &LoweredSpec) -> BTreeMap<String, String> {
    let mut names = Vec::<String>::new();
    for item in &lowered.typed.items {
        for field in &item.fields {
            let Some(projection) = field.projection.as_ref() else {
                continue;
            };
            names.push(shared_typed_projection_helper_fn_name(
                &projection.steps,
                projection.extended_chain,
            ));
        }
    }

    names.sort_unstable();
    names.dedup();
    names
        .into_iter()
        .enumerate()
        .map(|(idx, name)| (name, format!("ph{idx}")))
        .collect()
}

pub(super) struct RenderPlanCtx {
    pub(super) compound_counter: usize,
}

pub(super) fn write_indented_line(out: &mut String, indent: usize, line: &str) {
    for _ in 0..indent {
        out.push_str("    ");
    }
    out.push_str(line);
    out.push('\n');
}

pub(super) fn render_plan_program(
    out: &mut String,
    program: &[PlanAstOp],
    indent: usize,
    ctx: &mut RenderPlanCtx,
) {
    for op in program {
        match op {
            PlanAstOp::TakeN { n_bytes } => {
                write_indented_line(
                    out,
                    indent,
                    &format!("take_n(payload, cursor, {n_bytes}usize)?;"),
                );
            }
            PlanAstOp::TakeLen8 => {
                write_indented_line(out, indent, "take_len8(payload, cursor)?;");
            }
            PlanAstOp::TakeRep8 { elem_bytes } => {
                write_indented_line(
                    out,
                    indent,
                    &format!("take_rep8(payload, cursor, {elem_bytes}usize)?;"),
                );
            }
            PlanAstOp::TakeFxChain {
                first_bytes,
                extent,
            } => {
                write_indented_line(
                    out,
                    indent,
                    &format!(
                        "take_fx_chain(payload, cursor, {first_bytes}usize, {})?;",
                        fx_extent_args(*extent)
                    ),
                );
            }
            PlanAstOp::TakeCompound {
                max_map_bytes,
                subitems,
            } => {
                render_compound_plan_op(out, *max_map_bytes, subitems, indent, ctx);
            }
        }
    }
}

fn render_compound_plan_op(
    out: &mut String,
    max_map_bytes: u32,
    subitems: &[PlanAstCompoundSubitem],
    indent: usize,
    ctx: &mut RenderPlanCtx,
) {
    let compound_id = ctx.compound_counter;
    ctx.compound_counter += 1;
    let presence_name = format!("compound_presence_{compound_id}");
    let len_name = format!("compound_len_{compound_id}");

    let max_map_usize = max_map_bytes as usize;
    let mut allowed_masks = vec![0_u8; max_map_usize];
    for subitem in subitems {
        let bit_index = subitem.bit_index as usize;
        let byte_idx = bit_index / 7;
        let bit_in_byte = bit_index % 7;
        if byte_idx < max_map_usize {
            allowed_masks[byte_idx] |= 0x80_u8 >> bit_in_byte;
        }
    }

    write_indented_line(
        out,
        indent,
        &format!("let mut {presence_name} = [0_u8; 32];"),
    );
    write_indented_line(out, indent, &format!("let mut {len_name} = 0usize;"));
    write_indented_line(out, indent, "loop {");
    write_indented_line(
        out,
        indent + 1,
        &format!("if {len_name} >= {max_map_usize}usize {{"),
    );
    write_indented_line(
        out,
        indent + 2,
        "return Err(boundary_error(\"TAKE_COMPOUND presence map exceeds max_map_bytes\", *cursor));",
    );
    write_indented_line(out, indent + 1, "}");
    write_indented_line(
        out,
        indent + 1,
        "let octet = *payload.get(*cursor).ok_or_else(|| boundary_error(\"truncated TAKE_COMPOUND presence map\", *cursor))?;",
    );
    write_indented_line(
        out,
        indent + 1,
        "*cursor = cursor.checked_add(1).ok_or_else(|| boundary_error(\"item boundary overflow\", *cursor))?;",
    );
    write_indented_line(
        out,
        indent + 1,
        &format!("let allowed_presence_bits = match {len_name} {{"),
    );
    for (byte_idx, mask) in allowed_masks.iter().copied().enumerate() {
        write_indented_line(out, indent + 2, &format!("{byte_idx} => 0x{mask:02X}u8,"));
    }
    write_indented_line(out, indent + 2, "_ => 0x00u8,");
    write_indented_line(out, indent + 1, "};");
    write_indented_line(out, indent + 1, "let present_bits = octet & 0xFE;");
    write_indented_line(
        out,
        indent + 1,
        "if (present_bits & !allowed_presence_bits) != 0 {",
    );
    write_indented_line(
        out,
        indent + 2,
        "return Err(boundary_error(\"compound presence bit set without subitem entry\", *cursor));",
    );
    write_indented_line(out, indent + 1, "}");
    write_indented_line(
        out,
        indent + 1,
        &format!("{presence_name}[{len_name}] = octet;"),
    );
    write_indented_line(out, indent + 1, &format!("{len_name} += 1;"));
    write_indented_line(out, indent + 1, "if (octet & 0x01) == 0 {");
    write_indented_line(out, indent + 2, "break;");
    write_indented_line(out, indent + 1, "}");
    write_indented_line(out, indent, "}");

    for subitem in subitems {
        let bit_index = subitem.bit_index as usize;
        let byte_idx = bit_index / 7;
        let bit_in_byte = bit_index % 7;
        let bit_mask = 0x80_u8 >> bit_in_byte;
        write_indented_line(
            out,
            indent,
            &format!(
                "if {len_name} > {byte_idx}usize && ({presence_name}[{byte_idx}] & 0x{bit_mask:02X}u8) != 0 {{"
            ),
        );
        render_plan_program(out, &subitem.plan, indent + 1, ctx);
        write_indented_line(out, indent, "}");
    }
}

pub(super) struct RenderProjectionPlanCtx {
    pub(super) compound_counter: usize,
}

pub(super) fn render_projection_plan_program(
    out: &mut String,
    program: &[PlanAstOp],
    indent: usize,
    ctx: &mut RenderProjectionPlanCtx,
    projection_plan_registry: &[ProjectionPlanRegistryEntry],
) {
    for op in program {
        match op {
            PlanAstOp::TakeN { n_bytes } => {
                write_indented_line(
                    out,
                    indent,
                    &format!("projection_take_n(payload, cursor, {n_bytes}usize)?;"),
                );
            }
            PlanAstOp::TakeLen8 => {
                write_indented_line(out, indent, "projection_take_len8(payload, cursor)?;");
            }
            PlanAstOp::TakeRep8 { elem_bytes } => {
                write_indented_line(
                    out,
                    indent,
                    &format!("projection_take_rep8(payload, cursor, {elem_bytes}usize)?;"),
                );
            }
            PlanAstOp::TakeFxChain {
                first_bytes,
                extent,
            } => {
                write_indented_line(
                    out,
                    indent,
                    &format!(
                        "projection_take_fx_chain(payload, cursor, {first_bytes}usize, {})?;",
                        fx_extent_args(*extent)
                    ),
                );
            }
            PlanAstOp::TakeCompound {
                max_map_bytes,
                subitems,
            } => {
                render_projection_plan_compound_op(
                    out,
                    *max_map_bytes,
                    subitems,
                    indent,
                    ctx,
                    projection_plan_registry,
                );
            }
        }
    }
}

fn render_projection_plan_compound_op(
    out: &mut String,
    max_map_bytes: u32,
    subitems: &[PlanAstCompoundSubitem],
    indent: usize,
    ctx: &mut RenderProjectionPlanCtx,
    projection_plan_registry: &[ProjectionPlanRegistryEntry],
) {
    let compound_id = ctx.compound_counter;
    ctx.compound_counter += 1;
    let presence_name = format!("projection_compound_presence_{compound_id}");
    let len_name = format!("projection_compound_len_{compound_id}");

    write_indented_line(
        out,
        indent,
        &format!("let mut {presence_name} = [0_u8; 32];"),
    );
    write_indented_line(
        out,
        indent,
        &format!(
            "let {len_name} = projection_take_compound_presence(payload, cursor, {max_map_bytes}usize, &mut {presence_name})?;"
        ),
    );
    for subitem in subitems {
        let Some(subplan_name) = projection_program_name(projection_plan_registry, &subitem.plan)
        else {
            write_indented_line(out, indent, "return None;");
            continue;
        };
        write_indented_line(
            out,
            indent,
            &format!(
                "if projection_compound_bit_set(&{presence_name}[..{len_name}], {}u32) {{",
                subitem.bit_index
            ),
        );
        write_indented_line(
            out,
            indent + 1,
            &format!("{subplan_name}(payload, cursor)?;"),
        );
        write_indented_line(out, indent, "}");
    }
}
