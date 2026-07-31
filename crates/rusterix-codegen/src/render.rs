use core::fmt::Write as _;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

use crate::dedupe::{RenderedModule, RenderedTypedModule, dedupe_modules, dedupe_typed_modules};
use crate::discovery::output_typed_module_path_for_target;
use crate::lowering::expect_tagged;
use crate::render_selector::{
    selector_binding_aliases, selector_field_path, selector_field_token, selector_item_token,
    spec_module_alias, spec_module_path, spec_nested_couplings_const,
    spec_selector_binding_aliases_const,
};
use crate::typed_aliases::{ResolvedTypedAliases, resolve_typed_aliases};
use crate::typed_safe_surface::{
    TypedBuilderHelperMethodSpec, TypedBuilderHelperSpec, TypedSafeModuleSpec,
};
use crate::{
    FxExtent, GeneratedArtifact, InternalProfile, IrFspecDispatchInvalid, IrFspecDispatchRun,
    LoweredSpec, OUTPUT_GENERATED_LIB_PATH, OUTPUT_REGISTRY_PATH, OUTPUT_SHARED_DECODE_PLANS_PATH,
    OUTPUT_SHARED_HELPERS_PATH, OUTPUT_SHARED_TYPED_PLANS_PATH,
    OUTPUT_SHARED_TYPED_PROJECTION_HELPERS_PATH, OUTPUT_TYPED_ROOT_PATH, PlanAstCompoundSubitem,
    PlanAstOp, PlanAstProgram, PreparedCodegen, TABLE_FORMAT_VERSION, TypedDocSource, TypedDocText,
    TypedIrField, TypedIrItem, TypedProjectionPlan, TypedProjectionStep, TypedVariationFamily,
};

mod generated_tree;
mod plans;
mod registry;
mod selectors;
mod spec;
mod typed;

use generated_tree::render_generated_tree_artifacts;
#[cfg(test)]
use generated_tree::render_shared_projection_helper_compound_step;
#[cfg(test)]
use plans::register_projection_program;
use plans::{
    ProjectionPlanRegistryEntry, RenderPlanCtx, RenderProjectionPlanCtx, build_decode_plan_aliases,
    build_projection_helper_aliases, build_projection_plan_aliases,
    collect_projection_plan_registry, projection_program_name, render_plan_program,
    render_projection_plan_program, write_indented_line,
};
pub(crate) use registry::render_registry;
#[cfg(test)]
pub(crate) use registry::render_registry_with_nested_contract;
#[cfg(test)]
use selectors::{SELECTOR_DESCRIPTION_MAX_LEN, SelectorBitSource, normalize_selector_description};
use selectors::{build_selector_entry_specs, selector_doc_text};
#[cfg(test)]
use spec::render_f64_slice;
pub(crate) use spec::render_module;
use typed::{
    CompoundProjectionStep, typed_doc_summary, typed_field_lsb_scale_factor,
    typed_item_has_all_fields, typed_item_has_field,
};
#[cfg(test)]
use typed::{ProjectedCompoundAliasContext, render_projected_compound_step};

pub(crate) type NestedCouplingContractKey = (u8, u8, u8, InternalProfile);
pub(crate) type NestedCouplingContract =
    BTreeMap<NestedCouplingContractKey, Vec<NestedCouplingContractEntry>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NestedCouplingContractFraming {
    Len8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NestedCouplingContractEntry {
    pub(crate) trigger_frn: u16,
    pub(crate) trigger_item_idx: u16,
    pub(crate) framing: NestedCouplingContractFraming,
    pub(crate) nested_category: u8,
    pub(crate) nested_edition_major: u8,
    pub(crate) nested_edition_minor: u8,
    pub(crate) nested_profile: InternalProfile,
}

pub(crate) fn nested_coupling_contract_key_for_lowered(
    lowered: &LoweredSpec,
) -> NestedCouplingContractKey {
    (
        lowered.category,
        lowered.edition_major,
        lowered.edition_minor,
        lowered.profile,
    )
}

pub(crate) fn build_nested_coupling_contract(
    lowered_specs: &[LoweredSpec],
) -> NestedCouplingContract {
    let mut contract = NestedCouplingContract::new();
    for lowered in lowered_specs {
        let mut entries = Vec::new();
        if let Some((trigger_frn, trigger_item_idx, nested)) =
            find_nested_ref_coupling(lowered, lowered_specs)
        {
            entries.push(NestedCouplingContractEntry {
                trigger_frn,
                trigger_item_idx,
                framing: NestedCouplingContractFraming::Len8,
                nested_category: nested.category,
                nested_edition_major: nested.edition_major,
                nested_edition_minor: nested.edition_minor,
                nested_profile: nested.profile,
            });
        }
        if !entries.is_empty() {
            contract.insert(nested_coupling_contract_key_for_lowered(lowered), entries);
        }
    }
    contract
}

fn nested_typed_module_path(coupling: &NestedCouplingContractEntry) -> String {
    format!(
        "crate::typed::cat{:03}::{}::v{}_{}",
        coupling.nested_category,
        coupling.nested_profile.module_ident(),
        coupling.nested_edition_major,
        coupling.nested_edition_minor
    )
}

fn update_plan_hash(program: &PlanAstProgram, hasher: &mut Sha256) {
    hasher.update((program.len() as u32).to_le_bytes());
    for op in program {
        match op {
            PlanAstOp::TakeN { n_bytes } => {
                hasher.update([0x01]);
                hasher.update(n_bytes.to_le_bytes());
            }
            PlanAstOp::TakeLen8 => {
                hasher.update([0x02]);
            }
            PlanAstOp::TakeRep8 { elem_bytes } => {
                hasher.update([0x03]);
                hasher.update(elem_bytes.to_le_bytes());
            }
            PlanAstOp::TakeFxChain {
                first_bytes,
                extent,
            } => {
                hasher.update([0x04]);
                hasher.update(first_bytes.to_le_bytes());
                match extent {
                    // An inferred width hashes as the width it resolves to, so
                    // provenance alone cannot split one shared plan into two.
                    FxExtent::Repeat { extent_bytes }
                    | FxExtent::InferredRepeat { extent_bytes } => {
                        hasher.update([0x01]);
                        hasher.update(extent_bytes.to_le_bytes());
                    }
                    FxExtent::Tail { tail_bytes } => {
                        hasher.update([0x02]);
                        hasher.update(tail_bytes.to_le_bytes());
                    }
                    FxExtent::Undescribed => {
                        hasher.update([0x03]);
                    }
                }
            }
            PlanAstOp::TakeCompound {
                max_map_bytes,
                subitems,
            } => {
                hasher.update([0x05]);
                hasher.update(max_map_bytes.to_le_bytes());
                hasher.update((subitems.len() as u32).to_le_bytes());
                for subitem in subitems {
                    hasher.update(subitem.bit_index.to_le_bytes());
                    update_plan_hash(&subitem.plan, hasher);
                }
            }
        }
    }
}

fn plan_hash_hex(program: &PlanAstProgram) -> String {
    let mut hasher = Sha256::new();
    update_plan_hash(program, &mut hasher);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        write!(out, "{byte:02x}").unwrap();
    }
    out
}

fn shared_decode_plan_fn_name(program: &PlanAstProgram) -> String {
    format!("decode_plan_{}", plan_hash_hex(program))
}

fn shared_typed_projection_plan_fn_name(program: &PlanAstProgram) -> String {
    format!("projection_plan_{}", plan_hash_hex(program))
}

fn update_projection_helper_hash(
    steps: &[TypedProjectionStep],
    extended_chain: bool,
    hasher: &mut Sha256,
) {
    hasher.update([u8::from(extended_chain)]);
    hasher.update((steps.len() as u32).to_le_bytes());
    for step in steps {
        match step {
            TypedProjectionStep::RepetitiveRegularFirst { elem_bytes } => {
                hasher.update([0x01]);
                hasher.update(elem_bytes.to_le_bytes());
            }
            TypedProjectionStep::RepetitiveFxFirst { chunk_bytes } => {
                hasher.update([0x02]);
                hasher.update(chunk_bytes.to_le_bytes());
            }
            TypedProjectionStep::CompoundSubitem {
                max_map_bytes,
                target_bit_index,
                preceding_bit_indices,
                preceding_plans,
                target_plan,
            } => {
                hasher.update([0x03]);
                hasher.update(max_map_bytes.to_le_bytes());
                hasher.update(target_bit_index.to_le_bytes());
                hasher.update((preceding_bit_indices.len() as u32).to_le_bytes());
                for bit_index in preceding_bit_indices {
                    hasher.update(bit_index.to_le_bytes());
                }
                hasher.update((preceding_plans.len() as u32).to_le_bytes());
                for plan in preceding_plans {
                    update_plan_hash(plan, hasher);
                }
                update_plan_hash(target_plan, hasher);
            }
        }
    }
}

fn projection_helper_hash_hex(steps: &[TypedProjectionStep], extended_chain: bool) -> String {
    let mut hasher = Sha256::new();
    update_projection_helper_hash(steps, extended_chain, &mut hasher);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        write!(out, "{byte:02x}").unwrap();
    }
    out
}

fn shared_typed_projection_helper_fn_name(
    steps: &[TypedProjectionStep],
    extended_chain: bool,
) -> String {
    format!(
        "projection_helper_{}",
        projection_helper_hash_hex(steps, extended_chain)
    )
}

fn find_nested_ref_coupling<'a>(
    lowered: &'a LoweredSpec,
    lowered_specs: &'a [LoweredSpec],
) -> Option<(u16, u16, &'a LoweredSpec)> {
    if lowered.profile != InternalProfile::Cat {
        return None;
    }

    let nested = lowered_specs
        .iter()
        .filter(|candidate| {
            candidate.category == lowered.category && candidate.profile == InternalProfile::Ref
        })
        .max_by_key(|candidate| (candidate.edition_major, candidate.edition_minor))?;
    let (trigger_item_idx, trigger_item) = lowered
        .items
        .iter()
        .enumerate()
        .find(|(_, item)| item.item_name == "RE")?;
    let trigger_item_idx = u16::try_from(trigger_item_idx).ok()?;
    Some((trigger_item.frn, trigger_item_idx, nested))
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn render_typed_module(lowered: &LoweredSpec) -> String {
    typed::render_typed_module(lowered)
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn render_typed_module_with_nested_couplings(
    lowered: &LoweredSpec,
    nested_couplings: &[NestedCouplingContractEntry],
) -> String {
    typed::render_typed_module_with_nested_couplings(lowered, nested_couplings)
}

pub(crate) fn render_artifacts(
    prepared: &PreparedCodegen,
) -> Result<Vec<GeneratedArtifact>, String> {
    let mut rendered_modules = Vec::<RenderedModule>::with_capacity(prepared.lowered_targets.len());
    let mut rendered_typed_modules =
        Vec::<RenderedTypedModule>::with_capacity(prepared.lowered_targets.len());

    for prepared_target in &prepared.lowered_targets {
        let target = &prepared_target.target;
        let lowered = &prepared_target.lowered;
        rendered_modules.push(RenderedModule {
            category: target.category,
            profile: target.profile,
            edition_major: target.edition_major,
            edition_minor: target.edition_minor,
            spec_path: target.spec_path.clone(),
            schema_epoch: lowered.schema_epoch.clone(),
            output_path: target.output_module_path.clone(),
            rendered: render_module(lowered)
                .map_err(|err| format!("spec `{}`: {err}", target.spec_path))?,
        });

        let typed_module_path = output_typed_module_path_for_target(
            target.category,
            target.profile,
            target.edition_major,
            target.edition_minor,
        );
        let nested_couplings = prepared
            .nested_coupling_contract
            .get(&nested_coupling_contract_key_for_lowered(lowered))
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let prepared_typed_module = typed::prepare_rendered_typed_module_with_nested_couplings(
            lowered,
            &prepared.typed_alias_overrides,
            nested_couplings,
        )
        .map_err(|err| format!("spec `{}`: {err}", target.spec_path))?;
        rendered_typed_modules.push(RenderedTypedModule {
            category: target.category,
            profile: target.profile,
            edition_major: target.edition_major,
            edition_minor: target.edition_minor,
            spec_path: target.spec_path.clone(),
            output_path: typed_module_path,
            rendered: prepared_typed_module.rendered,
            safe_module_spec: prepared_typed_module.safe_module_spec,
        });
    }

    let mut artifacts = Vec::<GeneratedArtifact>::new();
    for (output_path, rendered) in dedupe_modules(rendered_modules) {
        artifacts.push(GeneratedArtifact::new(
            output_path,
            rendered,
            "output directory",
        ));
    }
    for (output_path, rendered) in dedupe_typed_modules(rendered_typed_modules) {
        artifacts.push(GeneratedArtifact::new(
            output_path,
            rendered,
            "typed output directory",
        ));
    }
    artifacts.extend(render_generated_tree_artifacts(
        &prepared.lowered_specs_sorted,
    )?);
    artifacts.push(GeneratedArtifact::new(
        OUTPUT_REGISTRY_PATH,
        render_registry(
            &prepared.lowered_specs_sorted,
            prepared.fingerprint,
            prepared.source_ref.as_str(),
        )?,
        "output directory",
    ));

    Ok(artifacts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typed::{typed_doc_policy, typed_naming_policy};
    use crate::{
        InternalProfile, IrField, IrFspecDispatchRun, IrItem, LoweredSpec, TypedIrSpec,
        TypedQuantityMeta, TypedSymbolMetadata,
    };

    fn test_symbol(name: &str) -> TypedSymbolMetadata {
        TypedSymbolMetadata {
            input_name: name.to_string(),
            normalized_base: name.to_string(),
            collision_index: 1,
            keyword_escaped: false,
            final_identifier: name.to_string(),
        }
    }

    fn test_doc(label: &str) -> TypedDocText {
        TypedDocText {
            source: TypedDocSource::Fallback,
            summary: label.to_string(),
            text: label.to_string(),
        }
    }

    fn single_item_lowered(
        item_name: &str,
        frn: u16,
        item_variation: TypedVariationFamily,
        raw_fields: Vec<IrField>,
        typed_fields: Vec<TypedIrField>,
    ) -> LoweredSpec {
        let variable_plan = match item_variation {
            TypedVariationFamily::RepetitiveRegular => {
                Some(vec![PlanAstOp::TakeRep8 { elem_bytes: 8 }])
            }
            TypedVariationFamily::RepetitiveFx => Some(vec![PlanAstOp::TakeFxChain {
                first_bytes: 1,
                extent: FxExtent::Repeat { extent_bytes: 1 },
            }]),
            _ => None,
        };
        LoweredSpec {
            spec_path: "specs/test.definition.json".to_string(),
            category: 48,
            edition_major: 1,
            edition_minor: 32,
            profile: InternalProfile::Cat,
            schema_epoch: "asterix-basic-v1".to_string(),
            max_fspec_bytes: 1,
            items: vec![IrItem {
                frn,
                item_name: item_name.to_string(),
                item_kind_tag: item_name.to_string(),
                fixed_size_bytes: 0,
                variable: variable_plan.is_some(),
                field_offset: 0,
                field_len: 0,
                variable_plan,
            }],
            fields: raw_fields,
            frn_to_item: vec![u16::MAX],
            fspec_runs: Vec::new(),
            fspec_dispatch_lut: vec![[IrFspecDispatchRun::EMPTY; 256]],
            uap_cases: Vec::new(),
            uap_selector: None,
            typed: TypedIrSpec {
                naming_policy: typed_naming_policy(),
                doc_policy: typed_doc_policy(),
                items: vec![TypedIrItem {
                    item_idx: 0,
                    frn,
                    item_name: item_name.to_string(),
                    variation: item_variation,
                    dependent: None,
                    doc: test_doc("item"),
                    symbol: test_symbol(&format!("i{}", item_name.to_ascii_lowercase())),
                    fields: typed_fields,
                }],
            },
        }
    }

    #[test]
    fn projected_compound_step_dispatches_preceding_plans_by_bit_index() {
        let preceding_first = vec![PlanAstOp::TakeN { n_bytes: 1 }];
        let preceding_third = vec![PlanAstOp::TakeN { n_bytes: 2 }];
        let target = vec![PlanAstOp::TakeN { n_bytes: 3 }];

        let mut registry = Vec::<ProjectionPlanRegistryEntry>::new();
        register_projection_program(&preceding_first, &mut registry);
        register_projection_program(&preceding_third, &mut registry);
        register_projection_program(&target, &mut registry);
        let aliases = build_projection_plan_aliases(&registry);
        let alias_ctx = ProjectedCompoundAliasContext {
            projection_plan_registry: &registry,
            projection_plan_aliases: &aliases,
        };
        let compound_step = CompoundProjectionStep {
            step_idx: 0,
            max_map_bytes: 1,
            target_bit_index: 3,
            preceding_bit_indices: &[0, 2],
            preceding_plans: &[preceding_first, preceding_third],
            target_plan: &target,
        };

        let mut rendered = String::new();
        render_projected_compound_step(&mut rendered, 0, compound_step, &alias_ctx);

        assert!(rendered.contains("match compound_bit_idx_0 {"));
        assert!(rendered.contains("0u32 => pp"));
        assert!(rendered.contains("2u32 => pp"));
        assert!(rendered.contains("_ => return None,"));
        assert!(!rendered.contains("crate::shared_typed_plans::"));
        assert!(!rendered.contains("compound_preceding_idx_0"));
    }

    #[test]
    fn projected_compound_step_with_zero_target_omits_preceding_dispatch_loop() {
        let target = vec![PlanAstOp::TakeN { n_bytes: 1 }];
        let mut registry = Vec::<ProjectionPlanRegistryEntry>::new();
        register_projection_program(&target, &mut registry);
        let aliases = build_projection_plan_aliases(&registry);
        let alias_ctx = ProjectedCompoundAliasContext {
            projection_plan_registry: &registry,
            projection_plan_aliases: &aliases,
        };
        let compound_step = CompoundProjectionStep {
            step_idx: 0,
            max_map_bytes: 1,
            target_bit_index: 0,
            preceding_bit_indices: &[],
            preceding_plans: &[],
            target_plan: &target,
        };

        let mut rendered = String::new();
        render_projected_compound_step(&mut rendered, 0, compound_step, &alias_ctx);

        assert!(!rendered.contains("for compound_bit_idx_0 in 0..0u32"));
        assert!(!rendered.contains("match compound_bit_idx_0 {"));
    }

    #[test]
    fn shared_projection_helper_compound_step_with_zero_target_omits_preceding_dispatch_loop() {
        let target = vec![PlanAstOp::TakeN { n_bytes: 1 }];
        let compound_step = CompoundProjectionStep {
            step_idx: 0,
            max_map_bytes: 1,
            target_bit_index: 0,
            preceding_bit_indices: &[],
            preceding_plans: &[],
            target_plan: &target,
        };

        let mut rendered = String::new();
        render_shared_projection_helper_compound_step(&mut rendered, 0, compound_step);

        assert!(!rendered.contains("for compound_bit_idx_0 in 0..0u32"));
        assert!(!rendered.contains("match compound_bit_idx_0 {"));
    }

    #[test]
    fn shared_projection_helper_compound_step_renders_balanced_dispatch_loop() {
        let preceding_first = vec![PlanAstOp::TakeN { n_bytes: 1 }];
        let preceding_third = vec![PlanAstOp::TakeLen8];
        let target = vec![PlanAstOp::TakeFxChain {
            first_bytes: 1,
            extent: FxExtent::Repeat { extent_bytes: 1 },
        }];
        let compound_step = CompoundProjectionStep {
            step_idx: 0,
            max_map_bytes: 1,
            target_bit_index: 3,
            preceding_bit_indices: &[0, 2],
            preceding_plans: &[preceding_first, preceding_third],
            target_plan: &target,
        };

        let mut rendered = String::new();
        render_shared_projection_helper_compound_step(&mut rendered, 0, compound_step);

        assert!(rendered.contains(
            "if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {"
        ));
        assert!(!rendered.contains(
            "if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {"
        ));
        assert!(rendered.contains("match compound_bit_idx_0 {"));
    }

    #[test]
    fn projection_helper_registry_dedupes_identical_traversal_steps() {
        let projection_a = TypedProjectionPlan {
            steps: vec![TypedProjectionStep::RepetitiveRegularFirst { elem_bytes: 2 }],
            bit_offset: 0,
            bit_len: 8,
            extended_chain: false,
        };
        let projection_b = TypedProjectionPlan {
            steps: vec![TypedProjectionStep::RepetitiveRegularFirst { elem_bytes: 2 }],
            bit_offset: 8,
            bit_len: 8,
            extended_chain: false,
        };
        let _item = TypedIrItem {
            item_idx: 1,
            frn: 1,
            item_name: "010".to_string(),
            variation: TypedVariationFamily::RepetitiveRegular,
            dependent: None,
            doc: TypedDocText {
                source: TypedDocSource::Fallback,
                summary: "item".to_string(),
                text: "item".to_string(),
            },
            symbol: TypedSymbolMetadata {
                input_name: "010".to_string(),
                normalized_base: "i010".to_string(),
                collision_index: 1,
                keyword_escaped: false,
                final_identifier: "i010".to_string(),
            },
            fields: vec![
                TypedIrField {
                    path: "I010/FST".to_string(),
                    variation: TypedVariationFamily::RepetitiveRegular,
                    doc: TypedDocText {
                        source: TypedDocSource::Fallback,
                        summary: "field".to_string(),
                        text: "field".to_string(),
                    },
                    symbol: TypedSymbolMetadata {
                        input_name: "fst".to_string(),
                        normalized_base: "fst".to_string(),
                        collision_index: 1,
                        keyword_escaped: false,
                        final_identifier: "fst".to_string(),
                    },
                    quantity: TypedQuantityMeta::default(),
                    projection: Some(projection_a.clone()),
                },
                TypedIrField {
                    path: "I010/SND".to_string(),
                    variation: TypedVariationFamily::RepetitiveRegular,
                    doc: TypedDocText {
                        source: TypedDocSource::Fallback,
                        summary: "field".to_string(),
                        text: "field".to_string(),
                    },
                    symbol: TypedSymbolMetadata {
                        input_name: "snd".to_string(),
                        normalized_base: "snd".to_string(),
                        collision_index: 1,
                        keyword_escaped: false,
                        final_identifier: "snd".to_string(),
                    },
                    quantity: TypedQuantityMeta::default(),
                    projection: Some(projection_b.clone()),
                },
            ],
        };

        let helper_a = shared_typed_projection_helper_fn_name(
            &projection_a.steps,
            projection_a.extended_chain,
        );
        let helper_b = shared_typed_projection_helper_fn_name(
            &projection_b.steps,
            projection_b.extended_chain,
        );
        assert_eq!(helper_a, helper_b);
        assert!(helper_a.starts_with("projection_helper_"));
    }

    #[test]
    fn render_f64_slice_emits_explicit_infinity_literals() {
        let mut rendered = String::new();
        render_f64_slice(
            &mut rendered,
            "VALUES",
            &[f64::INFINITY, f64::NEG_INFINITY, f64::NAN, 1.5],
        );

        assert!(rendered.contains("f64::INFINITY"));
        assert!(rendered.contains("f64::NEG_INFINITY"));
        assert!(rendered.contains("f64::NAN"));
        assert!(!rendered.contains(" inf,"));
        assert!(!rendered.contains("-inf"));
    }

    #[test]
    fn semantic_aliases_use_titles_and_simple_units() {
        use crate::typed_aliases::{generated_field_aliases, generated_item_alias};

        fn symbol(name: &str) -> TypedSymbolMetadata {
            TypedSymbolMetadata {
                input_name: name.to_string(),
                normalized_base: name.to_string(),
                collision_index: 1,
                keyword_escaped: false,
                final_identifier: name.to_string(),
            }
        }

        let item = TypedIrItem {
            item_idx: 0,
            frn: 2,
            item_name: "140".to_string(),
            variation: TypedVariationFamily::Fixed,
            dependent: None,
            doc: TypedDocText {
                source: TypedDocSource::Title,
                summary: "Time of Day".to_string(),
                text: "Time of Day".to_string(),
            },
            symbol: symbol("i140"),
            fields: vec![TypedIrField {
                path: "I140/I140".to_string(),
                variation: TypedVariationFamily::Fixed,
                doc: TypedDocText {
                    source: TypedDocSource::Title,
                    summary: "Time of Day".to_string(),
                    text: "Time of Day".to_string(),
                },
                symbol: symbol("i140"),
                quantity: TypedQuantityMeta {
                    unit: Some("s".to_string()),
                    ..Default::default()
                },
                projection: None,
            }],
        };

        assert_eq!(generated_item_alias(&item), Some("time_of_day".to_string()));
        assert_eq!(
            generated_field_aliases(&item, &item.fields[0], Some("time_of_day")),
            vec!["seconds".to_string()]
        );
    }

    #[test]
    fn selector_entry_scales_convert_non_finite_values_to_nan() {
        fn symbol(name: &str) -> TypedSymbolMetadata {
            TypedSymbolMetadata {
                input_name: name.to_string(),
                normalized_base: name.to_string(),
                collision_index: 1,
                keyword_escaped: false,
                final_identifier: name.to_string(),
            }
        }

        let quantity = TypedQuantityMeta {
            lsb: Some(r#"{"tag":"NumPow","contents":{"base":1e308,"exponent":2}}"#.to_string()),
            ..Default::default()
        };
        let typed_item = TypedIrItem {
            item_idx: 0,
            frn: 1,
            item_name: "010".to_string(),
            variation: TypedVariationFamily::Fixed,
            dependent: None,
            doc: TypedDocText {
                source: TypedDocSource::Fallback,
                summary: "item".to_string(),
                text: "item".to_string(),
            },
            symbol: symbol("i010"),
            fields: vec![TypedIrField {
                path: "I010/F".to_string(),
                variation: TypedVariationFamily::Fixed,
                doc: TypedDocText {
                    source: TypedDocSource::Fallback,
                    summary: "field".to_string(),
                    text: "field".to_string(),
                },
                symbol: symbol("f"),
                quantity,
                projection: None,
            }],
        };
        let lowered = LoweredSpec {
            spec_path: "specs/cat048-1.32.definition.json".to_string(),
            category: 48,
            edition_major: 1,
            edition_minor: 32,
            profile: InternalProfile::Cat,
            schema_epoch: "asterix-basic-v1".to_string(),
            max_fspec_bytes: 1,
            items: Vec::new(),
            fields: Vec::new(),
            frn_to_item: vec![u16::MAX],
            fspec_runs: Vec::new(),
            fspec_dispatch_lut: vec![[IrFspecDispatchRun::EMPTY; 256]],
            uap_cases: Vec::new(),
            uap_selector: None,
            typed: TypedIrSpec {
                naming_policy: typed_naming_policy(),
                doc_policy: typed_doc_policy(),
                items: vec![typed_item],
            },
        };

        let entries =
            build_selector_entry_specs(&lowered).expect("selector entry build should work");
        assert_eq!(entries.len(), 1);
        assert!(entries[0].scale.is_nan());
    }

    #[test]
    fn selector_entry_builder_records_direct_fixed_field_source_metadata() {
        let lowered = single_item_lowered(
            "010",
            3,
            TypedVariationFamily::Fixed,
            vec![IrField {
                field_id: 17,
                item_idx: 0,
                item_name: "010".to_string(),
                field_name: "I010.SAC".to_string(),
                bit_offset: 0,
                bit_len: 8,
            }],
            vec![TypedIrField {
                path: "I010/SAC".to_string(),
                variation: TypedVariationFamily::Fixed,
                doc: test_doc("field"),
                symbol: test_symbol("sac"),
                quantity: TypedQuantityMeta::default(),
                projection: None,
            }],
        );

        let entries =
            build_selector_entry_specs(&lowered).expect("selector entry build should work");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].frn, 3);
        assert_eq!(entries[0].runtime_field_id, 17);
        assert_eq!(entries[0].source, SelectorBitSource::WholeItem);
        assert!(entries[0].projection.is_none());
        assert_eq!(entries[0].bit_offset, 0);
        assert_eq!(entries[0].bit_len, 8);
    }

    #[test]
    fn selector_entry_builder_records_projected_whole_item_metadata() {
        let projection = TypedProjectionPlan {
            steps: vec![],
            bit_offset: 5,
            bit_len: 11,
            extended_chain: false,
        };
        let lowered = single_item_lowered(
            "200",
            9,
            TypedVariationFamily::Compound,
            Vec::new(),
            vec![TypedIrField {
                path: "I200/FOO".to_string(),
                variation: TypedVariationFamily::Compound,
                doc: test_doc("field"),
                symbol: test_symbol("foo"),
                quantity: TypedQuantityMeta::default(),
                projection: Some(projection.clone()),
            }],
        );

        let entries =
            build_selector_entry_specs(&lowered).expect("selector entry build should work");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].frn, 9);
        assert_eq!(entries[0].source, SelectorBitSource::WholeItem);
        assert_eq!(entries[0].projection, Some(projection));
        assert_eq!(entries[0].bit_offset, 5);
        assert_eq!(entries[0].bit_len, 11);
    }

    #[test]
    fn selector_entry_builder_records_repetitive_first_element_source_metadata() {
        let lowered = single_item_lowered(
            "250",
            10,
            TypedVariationFamily::RepetitiveRegular,
            vec![IrField {
                field_id: 41,
                item_idx: 0,
                item_name: "250".to_string(),
                field_name: "I250.BDS1".to_string(),
                bit_offset: 64,
                bit_len: 4,
            }],
            vec![TypedIrField {
                path: "I250/BDS1".to_string(),
                variation: TypedVariationFamily::RepetitiveRegular,
                doc: test_doc("field"),
                symbol: test_symbol("bds1"),
                quantity: TypedQuantityMeta::default(),
                projection: Some(TypedProjectionPlan {
                    steps: vec![TypedProjectionStep::RepetitiveRegularFirst { elem_bytes: 8 }],
                    bit_offset: 56,
                    bit_len: 4,
                    extended_chain: false,
                }),
            }],
        );

        let entries =
            build_selector_entry_specs(&lowered).expect("selector entry build should work");
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0].source,
            SelectorBitSource::RepetitiveRegularFirst { elem_bytes: 8 }
        );
        assert!(entries[0].projection.is_none());
        assert_eq!(entries[0].bit_offset, 56);
        assert_eq!(entries[0].bit_len, 4);
    }

    #[test]
    fn render_module_emits_repetitive_fx_first_selector_source_path() {
        let lowered = single_item_lowered(
            "260",
            11,
            TypedVariationFamily::RepetitiveFx,
            vec![IrField {
                field_id: 77,
                item_idx: 0,
                item_name: "260".to_string(),
                field_name: "I260.V".to_string(),
                bit_offset: 0,
                bit_len: 8,
            }],
            vec![TypedIrField {
                path: "I260/V".to_string(),
                variation: TypedVariationFamily::RepetitiveFx,
                doc: test_doc("field"),
                symbol: test_symbol("v"),
                quantity: TypedQuantityMeta::default(),
                projection: Some(TypedProjectionPlan {
                    steps: vec![TypedProjectionStep::RepetitiveFxFirst { chunk_bytes: 1 }],
                    bit_offset: 0,
                    bit_len: 8,
                    extended_chain: false,
                }),
            }],
        );

        let rendered = render_module(&lowered).expect("raw module render should succeed");
        assert!(rendered.contains(
            "projection_repetitive_fx_nth(raw, usize::try_from(1u32).ok()?, element_idx)?;"
        ));
        assert!(!rendered.contains("crate::typed::"));
    }

    #[test]
    fn selector_entry_builder_marks_unavailable_selectors_explicitly() {
        let lowered = single_item_lowered(
            "999",
            11,
            TypedVariationFamily::Fixed,
            Vec::new(),
            vec![TypedIrField {
                path: "I999/RAW".to_string(),
                variation: TypedVariationFamily::Fixed,
                doc: test_doc("field"),
                symbol: test_symbol("raw"),
                quantity: TypedQuantityMeta::default(),
                projection: None,
            }],
        );

        let entries =
            build_selector_entry_specs(&lowered).expect("selector entry build should work");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].source, SelectorBitSource::Unavailable);
        assert!(entries[0].projection.is_none());
        assert_eq!(entries[0].runtime_field_id, u32::MAX);
        assert_eq!(entries[0].bit_offset, 0);
        assert_eq!(entries[0].bit_len, 0);
    }

    #[test]
    fn selector_entry_builder_emits_distinct_item_entries_for_duplicate_paths() {
        fn symbol(name: &str) -> TypedSymbolMetadata {
            TypedSymbolMetadata {
                input_name: name.to_string(),
                normalized_base: name.to_string(),
                collision_index: 1,
                keyword_escaped: false,
                final_identifier: name.to_string(),
            }
        }

        fn typed_field(path: &str, symbol_name: &str) -> TypedIrField {
            TypedIrField {
                path: path.to_string(),
                variation: TypedVariationFamily::Fixed,
                doc: TypedDocText {
                    source: TypedDocSource::Fallback,
                    summary: "field".to_string(),
                    text: "field".to_string(),
                },
                symbol: symbol(symbol_name),
                quantity: TypedQuantityMeta::default(),
                projection: None,
            }
        }

        let lowered = LoweredSpec {
            spec_path: "specs/cat001-cat-1.2.ast.json".to_string(),
            category: 1,
            edition_major: 1,
            edition_minor: 2,
            profile: InternalProfile::Cat,
            schema_epoch: "asterix-basic-v1".to_string(),
            max_fspec_bytes: 1,
            items: Vec::new(),
            fields: vec![
                IrField {
                    field_id: 3,
                    item_idx: 0,
                    item_name: "040".to_string(),
                    field_name: "I040.RHO".to_string(),
                    bit_offset: 0,
                    bit_len: 16,
                },
                IrField {
                    field_id: 62,
                    item_idx: 1,
                    item_name: "040".to_string(),
                    field_name: "I040.RHO".to_string(),
                    bit_offset: 0,
                    bit_len: 16,
                },
            ],
            frn_to_item: vec![u16::MAX],
            fspec_runs: Vec::new(),
            fspec_dispatch_lut: vec![[IrFspecDispatchRun::EMPTY; 256]],
            uap_cases: Vec::new(),
            uap_selector: None,
            typed: TypedIrSpec {
                naming_policy: typed_naming_policy(),
                doc_policy: typed_doc_policy(),
                items: vec![
                    TypedIrItem {
                        item_idx: 0,
                        frn: 3,
                        item_name: "040".to_string(),
                        variation: TypedVariationFamily::Fixed,
                        dependent: None,
                        doc: TypedDocText {
                            source: TypedDocSource::Fallback,
                            summary: "item".to_string(),
                            text: "item".to_string(),
                        },
                        symbol: symbol("i040"),
                        fields: vec![typed_field("I040/RHO", "rho")],
                    },
                    TypedIrItem {
                        item_idx: 1,
                        frn: 4,
                        item_name: "040".to_string(),
                        variation: TypedVariationFamily::Fixed,
                        dependent: None,
                        doc: TypedDocText {
                            source: TypedDocSource::Fallback,
                            summary: "item".to_string(),
                            text: "item".to_string(),
                        },
                        symbol: symbol("i040_2"),
                        fields: vec![typed_field("I040/RHO", "rho_2")],
                    },
                ],
            },
        };

        let entries =
            build_selector_entry_specs(&lowered).expect("selector entry build should work");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].canonical_path, "I040/RHO");
        assert_eq!(entries[0].item_idx, 0);
        assert_eq!(entries[0].runtime_field_id, 3);
        assert_eq!(entries[1].canonical_path, "I040/RHO");
        assert_eq!(entries[1].item_idx, 1);
        assert_eq!(entries[1].runtime_field_id, 62);
    }

    #[test]
    fn selector_entry_builder_rejects_counts_above_u16_capacity() {
        fn symbol(name: &str) -> TypedSymbolMetadata {
            TypedSymbolMetadata {
                input_name: name.to_string(),
                normalized_base: name.to_string(),
                collision_index: 1,
                keyword_escaped: false,
                final_identifier: name.to_string(),
            }
        }

        let mut selector_fields = Vec::with_capacity((u16::MAX as usize) + 2);
        for idx in 0..((u16::MAX as usize) + 2) {
            selector_fields.push(TypedIrField {
                path: format!("I010/F{idx}"),
                variation: TypedVariationFamily::Fixed,
                doc: TypedDocText {
                    source: TypedDocSource::Fallback,
                    summary: "field".to_string(),
                    text: "field".to_string(),
                },
                symbol: symbol(&format!("f_{idx}")),
                quantity: TypedQuantityMeta::default(),
                projection: None,
            });
        }

        let typed_item = TypedIrItem {
            item_idx: 0,
            frn: 1,
            item_name: "010".to_string(),
            variation: TypedVariationFamily::Fixed,
            dependent: None,
            doc: TypedDocText {
                source: TypedDocSource::Fallback,
                summary: "item".to_string(),
                text: "item".to_string(),
            },
            symbol: symbol("i010"),
            fields: selector_fields,
        };
        let typed_spec = TypedIrSpec {
            naming_policy: typed_naming_policy(),
            doc_policy: typed_doc_policy(),
            items: vec![typed_item],
        };
        let lowered = LoweredSpec {
            spec_path: "specs/cat048-1.32.definition.json".to_string(),
            category: 48,
            edition_major: 1,
            edition_minor: 32,
            profile: InternalProfile::Cat,
            schema_epoch: "asterix-basic-v1".to_string(),
            max_fspec_bytes: 1,
            items: Vec::new(),
            fields: Vec::new(),
            frn_to_item: vec![u16::MAX],
            fspec_runs: Vec::new(),
            fspec_dispatch_lut: vec![[IrFspecDispatchRun::EMPTY; 256]],
            uap_cases: Vec::new(),
            uap_selector: None,
            typed: typed_spec,
        };

        let err = build_selector_entry_specs(&lowered)
            .expect_err("selector entry count above u16 should fail fast");
        assert!(err.contains("u16 index capacity"));
    }

    #[test]
    fn normalize_selector_description_truncates_on_utf8_boundary() {
        let raw = format!(
            "{}🙂b",
            "a".repeat(SELECTOR_DESCRIPTION_MAX_LEN.saturating_sub(4))
        );

        let normalized = normalize_selector_description(&raw);
        assert_eq!(
            normalized,
            format!(
                "{}...",
                "a".repeat(SELECTOR_DESCRIPTION_MAX_LEN.saturating_sub(4))
            )
        );
        assert!(normalized.len() <= SELECTOR_DESCRIPTION_MAX_LEN);
    }

    #[test]
    fn selector_doc_text_prefers_summary_over_full_doc_body() {
        let doc = TypedDocText {
            source: TypedDocSource::Title,
            summary: "Data Source Identifier".to_string(),
            text: "Data Source Identifier\n\nDefinition: Identification of the radar station."
                .to_string(),
        };

        assert_eq!(selector_doc_text(&doc), "Data Source Identifier");
    }
}
