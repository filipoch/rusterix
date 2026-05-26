use super::*;
use crate::typed_aliases::TypedAliasOverrides;

mod bds;
mod docs;
mod fields;
mod items;
mod naming;
mod owned_record;

use bds::render_typed_bds_carrier_impls;
use docs::render_typed_item_doc_macros;
use items::render_typed_item_support;
use naming::typed_item_frn_const_name;
use owned_record::render_owned_record_support;

pub(super) use bds::{typed_item_has_all_fields, typed_item_has_field};
pub(super) use docs::typed_doc_summary;
pub(super) use fields::{CompoundProjectionStep, typed_field_lsb_scale_factor};
#[cfg(test)]
pub(super) use fields::{ProjectedCompoundAliasContext, render_projected_compound_step};

struct TypedRenderContext<'a> {
    lowered: &'a LoweredSpec,
    field_bits_lookup: &'a BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    alias_plan: &'a ResolvedTypedAliases,
    projection_plan_registry: &'a [ProjectionPlanRegistryEntry],
    projection_plan_aliases: &'a BTreeMap<String, String>,
    projection_helper_aliases: &'a BTreeMap<String, String>,
}

struct PreparedTypedRender {
    alias_plan: ResolvedTypedAliases,
    projection_plan_registry: Vec<ProjectionPlanRegistryEntry>,
    projection_plan_aliases: BTreeMap<String, String>,
    projection_helper_aliases: BTreeMap<String, String>,
    field_bits_lookup: BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    typed_slot_count: usize,
}

pub(crate) struct PreparedRenderedTypedModule {
    pub(crate) rendered: String,
    pub(crate) safe_module_spec: TypedSafeModuleSpec,
}

const TYPED_HELPER_IMPORTS: &[&str] = &[
    "bits_to_i64",
    "bits_to_u64",
    "encode_single_record_payload_from_slots",
    "field_bits",
    "frame_len8_payload",
    "projection_compound_bit_set",
    "projection_explicit_body",
    "projection_repetitive_fx_first",
    "projection_repetitive_regular_first",
    "projection_take_compound_presence",
    "projection_take_fx_chain",
    "projection_take_len8",
    "projection_take_n",
    "projection_take_rep8",
    "scaled_f64_to_i64_exact",
    "scaled_f64_to_u64_exact",
    "set_bits_i64_checked",
    "set_bits_u64_checked",
];

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn render_typed_module(lowered: &LoweredSpec) -> String {
    prepare_rendered_typed_module_with_nested_couplings(
        lowered,
        &TypedAliasOverrides::default(),
        &[],
    )
    .expect("default typed alias plan should resolve")
    .rendered
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn render_typed_module_with_nested_couplings(
    lowered: &LoweredSpec,
    nested_couplings: &[NestedCouplingContractEntry],
) -> String {
    prepare_rendered_typed_module_with_nested_couplings(
        lowered,
        &TypedAliasOverrides::default(),
        nested_couplings,
    )
    .expect("default typed alias plan should resolve")
    .rendered
}

pub(crate) fn prepare_rendered_typed_module_with_nested_couplings(
    lowered: &LoweredSpec,
    alias_overrides: &TypedAliasOverrides,
    nested_couplings: &[NestedCouplingContractEntry],
) -> Result<PreparedRenderedTypedModule, String> {
    let prepared = prepare_typed_render(lowered, alias_overrides)?;
    let render_ctx = TypedRenderContext {
        lowered,
        field_bits_lookup: &prepared.field_bits_lookup,
        alias_plan: &prepared.alias_plan,
        projection_plan_registry: &prepared.projection_plan_registry,
        projection_plan_aliases: &prepared.projection_plan_aliases,
        projection_helper_aliases: &prepared.projection_helper_aliases,
    };
    Ok(PreparedRenderedTypedModule {
        rendered: render_typed_module_from_prepared(lowered, &prepared, nested_couplings),
        safe_module_spec: build_typed_safe_module_spec(lowered, &render_ctx, nested_couplings),
    })
}

fn prepare_typed_render(
    lowered: &LoweredSpec,
    alias_overrides: &TypedAliasOverrides,
) -> Result<PreparedTypedRender, String> {
    let projection_plan_registry = collect_projection_plan_registry(lowered);
    let projection_plan_aliases = build_projection_plan_aliases(&projection_plan_registry);
    let projection_helper_aliases = build_projection_helper_aliases(lowered);
    let alias_plan = resolve_typed_aliases(lowered, alias_overrides)?;
    for diagnostic in alias_plan.diagnostics() {
        eprintln!("rusterix-codegen: {diagnostic}");
    }

    Ok(PreparedTypedRender {
        alias_plan,
        projection_plan_registry,
        projection_plan_aliases,
        projection_helper_aliases,
        field_bits_lookup: build_field_bits_lookup(lowered),
        typed_slot_count: usize::from(lowered.max_fspec_bytes).saturating_mul(7) + 1,
    })
}

fn render_typed_module_from_prepared(
    lowered: &LoweredSpec,
    prepared: &PreparedTypedRender,
    nested_couplings: &[NestedCouplingContractEntry],
) -> String {
    let mut item_doc_macros = String::new();
    render_typed_item_doc_macros(&mut item_doc_macros, lowered);

    let render_ctx = TypedRenderContext {
        lowered,
        field_bits_lookup: &prepared.field_bits_lookup,
        alias_plan: &prepared.alias_plan,
        projection_plan_registry: &prepared.projection_plan_registry,
        projection_plan_aliases: &prepared.projection_plan_aliases,
        projection_helper_aliases: &prepared.projection_helper_aliases,
    };

    let mut body = String::new();
    render_typed_module_sections(&mut body, lowered, &render_ctx, nested_couplings, prepared);

    let helper_imports = used_import_names(body.as_str(), TYPED_HELPER_IMPORTS);
    let projection_plan_aliases =
        used_alias_imports(body.as_str(), &prepared.projection_plan_aliases);
    let projection_helper_aliases =
        used_alias_imports(body.as_str(), &prepared.projection_helper_aliases);

    let mut out = String::new();
    render_generated_header(&mut out, lowered, &helper_imports);
    out.push_str(&item_doc_macros);
    render_projection_alias_imports(
        &mut out,
        &projection_plan_aliases,
        &projection_helper_aliases,
    );
    out.push_str(&body);
    out
}

fn build_typed_safe_module_spec(
    lowered: &LoweredSpec,
    render_ctx: &TypedRenderContext<'_>,
    nested_couplings: &[NestedCouplingContractEntry],
) -> TypedSafeModuleSpec {
    TypedSafeModuleSpec {
        typed_record_extra_impls: owned_record::render_typed_record_extra_impls(
            lowered,
            render_ctx.alias_plan,
        ),
        typed_record_builder_entry_impl: items::render_typed_record_builder_entry_impl(render_ctx),
        typed_record_builder_helpers: items::build_typed_record_builder_helper_specs(
            render_ctx,
            nested_couplings,
        ),
        typed_record_editor_helpers: owned_record::build_typed_record_editor_helper_specs(
            lowered,
            render_ctx.field_bits_lookup,
            render_ctx.alias_plan,
            nested_couplings,
        ),
    }
}

fn render_typed_module_sections(
    out: &mut String,
    lowered: &LoweredSpec,
    render_ctx: &TypedRenderContext<'_>,
    nested_couplings: &[NestedCouplingContractEntry],
    prepared: &PreparedTypedRender,
) {
    render_owned_record_support(out, render_ctx, nested_couplings, prepared.typed_slot_count);
    render_binding_constant(out, lowered);
    render_semantic_frn_module(out, lowered, &prepared.alias_plan);
    render_typed_item_support(out, render_ctx, nested_couplings, prepared.typed_slot_count);
    render_typed_bds_carrier_impls(out, lowered);
}

fn build_field_bits_lookup(lowered: &LoweredSpec) -> BTreeMap<u16, BTreeMap<String, (u16, u16)>> {
    let mut field_bits_lookup = BTreeMap::<u16, BTreeMap<String, (u16, u16)>>::new();
    for field in &lowered.fields {
        field_bits_lookup
            .entry(field.item_idx)
            .or_default()
            .insert(field.field_name.clone(), (field.bit_offset, field.bit_len));
    }
    field_bits_lookup
}

fn render_generated_header(out: &mut String, lowered: &LoweredSpec, helper_imports: &[&str]) {
    writeln!(out, "// @generated by rusterix-codegen; DO NOT EDIT.").unwrap();
    writeln!(out, "// source: {}", lowered.spec_path).unwrap();
    writeln!(out, "#![allow(non_camel_case_types)]").unwrap();
    writeln!(out).unwrap();
    if !helper_imports.is_empty() {
        writeln!(
            out,
            "use crate::shared::typed::{{{}}};",
            helper_imports.join(", ")
        )
        .unwrap();
    }
    writeln!(
        out,
        "pub use crate::shared::typed::{{FieldBitsRef, OwnedRawRecordSlots, TypedEncodeError}};"
    )
    .unwrap();
    writeln!(out).unwrap();
}

fn render_binding_constant(out: &mut String, lowered: &LoweredSpec) {
    if lowered.profile == InternalProfile::Cat {
        writeln!(
            out,
            "pub const BINDING: crate::typed::Binding = crate::typed::Binding::cat({}, {}, {});",
            lowered.category, lowered.edition_major, lowered.edition_minor
        )
        .unwrap();
        writeln!(out).unwrap();
    }
}

fn render_semantic_frn_module(
    out: &mut String,
    lowered: &LoweredSpec,
    alias_plan: &ResolvedTypedAliases,
) {
    if lowered.typed.items.is_empty() {
        return;
    }

    for item in &lowered.typed.items {
        let frn_const_name = typed_item_frn_const_name(item);
        writeln!(out, "pub const {frn_const_name}: u16 = {};", item.frn).unwrap();
    }
    let semantic_frn_aliases = lowered
        .typed
        .items
        .iter()
        .flat_map(|item| {
            let frn_const_name = typed_item_frn_const_name(item);
            alias_plan
                .item_frn_aliases(item.item_idx)
                .iter()
                .map(move |alias| (alias, frn_const_name.clone()))
        })
        .collect::<Vec<_>>();
    writeln!(out).unwrap();
    writeln!(out, "#[doc(hidden)]").unwrap();
    writeln!(out, "pub mod semantic_frn {{").unwrap();
    if semantic_frn_aliases.is_empty() {
        writeln!(out, "}}").unwrap();
    } else {
        for (alias, frn_const_name) in semantic_frn_aliases {
            writeln!(
                out,
                "    pub const FRN_{alias}: u16 = super::{frn_const_name};"
            )
            .unwrap();
        }
        writeln!(out, "}}").unwrap();
    }
    writeln!(out).unwrap();
}

fn render_projection_alias_imports(
    out: &mut String,
    projection_plan_aliases: &[(String, String)],
    projection_helper_aliases: &[(String, String)],
) {
    if !projection_plan_aliases.is_empty() {
        writeln!(out, "use crate::shared_typed_plans::{{").unwrap();
        for (plan_name, alias) in projection_plan_aliases {
            writeln!(out, "    {plan_name} as {alias},").unwrap();
        }
        writeln!(out, "}};").unwrap();
        writeln!(out).unwrap();
    }
    if !projection_helper_aliases.is_empty() {
        writeln!(out, "use crate::shared_typed_projection_helpers::{{").unwrap();
        for (helper_name, alias) in projection_helper_aliases {
            writeln!(out, "    {helper_name} as {alias},").unwrap();
        }
        writeln!(out, "}};").unwrap();
        writeln!(out).unwrap();
    }
}

fn used_import_names<'a>(rendered_body: &str, candidates: &'a [&'a str]) -> Vec<&'a str> {
    candidates
        .iter()
        .copied()
        .filter(|candidate| contains_identifier(rendered_body, candidate))
        .collect()
}

fn used_alias_imports(
    rendered_body: &str,
    aliases: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    aliases
        .iter()
        .filter(|(_, alias)| contains_identifier(rendered_body, alias))
        .map(|(item, alias)| (item.clone(), alias.clone()))
        .collect()
}

fn contains_identifier(text: &str, needle: &str) -> bool {
    text.match_indices(needle).any(|(start, _)| {
        let end = start + needle.len();
        let bytes = text.as_bytes();
        let prev_ok = start == 0 || !is_identifier_byte(bytes[start - 1]);
        let next_ok = end == text.len() || !is_identifier_byte(bytes[end]);
        prev_ok && next_ok
    })
}

fn is_identifier_byte(byte: u8) -> bool {
    byte == b'_' || byte.is_ascii_alphanumeric()
}
