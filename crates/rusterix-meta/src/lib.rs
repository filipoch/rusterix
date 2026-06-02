#![forbid(unsafe_code)]
//! Selector metadata, projection plans, and semantic rendering over generated descriptors.

use rusterix_core::ProfileId;
#[cfg(test)]
use rusterix_runtime::bds::BdsI250CarrierCategory;
use rusterix_runtime::{Binding, DecodeEventSink, Edition};

mod apply;
mod bits;
mod model;
mod plan;
mod registry;
mod selector;
/// Semantic projection helpers that render records into structured or text output.
pub mod semantic_printer;
mod typed_plan;

pub(crate) use apply::{
    EventApplySink, RawEventApplyAdapter, TypedEventApplyAdapter, apply_hook_result,
    apply_value_result, finish_event_apply_decode,
};
#[cfg(test)]
pub(crate) use bits::field_value_from_bits;
pub(crate) use bits::{
    build_record_item_slots, build_rules_by_field_id, build_typed_rules_by_field_id,
    classify_typed_bds_selector_kind, field_value_from_bits_with_selector,
    selector_bits_from_runtime_bits, typed_value_is_empty_icao6,
};
pub use model::{
    ApplyError, ApplyOptions, ApplyPolicy, ApplyReport, BindingMeta, BindingRef, CompiledRule,
    CompiledTypedRule, FieldEncodingKind, FieldHandle, FieldMeta, FieldSignedness, FieldValue,
    ItemMeta, MetaError, OutputSink, RuleSkipDiagnostic, RuleSpec, SkipReason, TypedFieldHandle,
    TypedOutputSink,
};
pub use plan::CompiledExtractionPlan;
pub use registry::MetaRegistry;
pub use selector::{
    SelectorCanonicalizer, SelectorCompiler, SelectorError, SelectorListEntry, SelectorPath,
};
pub(crate) use selector::{
    canonical_binding_token, canonical_field_token, canonical_segment, compare_compiled_rules,
    compare_compiled_typed_rules, levenshtein_distance, looks_like_binding_token,
    parse_rule_selector_and_target, selector_path_belongs_to_item,
};
pub use semantic_printer::{
    SemanticBlock, SemanticField, SemanticPrinterBuildError, SemanticRecord, SemanticRecordPrinter,
};
pub use typed_plan::CompiledTypedExtractionPlan;
pub(crate) use typed_plan::TypedBdsSelectorKind;

const ITEM_ABSENT: u16 = u16::MAX;
const FRN_ABSENT: u16 = u16::MAX;
const EVENT_APPLY_ABORT_CONTEXT: &str = "rusterix-meta event apply adapter abort";
const MAX_SELECTOR_SUGGESTIONS: usize = 3;
const RUNTIME_FIELD_ABSENT: u32 = u32::MAX;

#[derive(Debug, Clone, PartialEq, Eq)]
enum RuleDispatchEntry {
    Empty,
    One(usize),
    Many(Vec<usize>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FieldRuleDispatchIndex {
    profile: ProfileId,
    min_field_key: u32,
    entries: Vec<RuleDispatchEntry>,
}

#[derive(Debug, Clone, Copy)]
enum RuleDispatch<'a> {
    One(usize),
    Many(&'a [usize]),
}

impl FieldRuleDispatchIndex {
    #[cfg(test)]
    fn rule_indexes_for_runtime_field_id(&self, runtime_field_id: u32) -> Vec<usize> {
        match self.dispatch_for_runtime_field_id(runtime_field_id) {
            Some(RuleDispatch::One(rule_idx)) => vec![rule_idx],
            Some(RuleDispatch::Many(rule_indexes)) => rule_indexes.to_vec(),
            None => Vec::new(),
        }
    }
}

fn supports_decode_binding_for_key(
    key: rusterix_core::SpecKey,
    decode_binding: Binding,
    implicit_default_ref_cat_editions: &[Edition],
) -> bool {
    if decode_binding.category != key.category {
        return false;
    }
    match key.profile {
        ProfileId::Cat => {
            decode_binding.edition == Edition::new(key.edition_major, key.edition_minor)
        }
        ProfileId::Ref => match decode_binding.ref_edition {
            Some(ref_edition) => ref_edition == Edition::new(key.edition_major, key.edition_minor),
            None => implicit_default_ref_cat_editions.contains(&decode_binding.edition),
        },
    }
}

fn implicit_default_ref_cat_editions_for_key(
    meta: &MetaRegistry,
    key: rusterix_core::SpecKey,
) -> Vec<Edition> {
    if key.profile != ProfileId::Ref {
        return Vec::new();
    }

    let required_ref_edition = Edition::new(key.edition_major, key.edition_minor);
    meta.bindings()
        .iter()
        .copied()
        .filter_map(|binding| {
            let binding_meta = meta.binding_meta(binding)?;
            let cat_key = binding_meta.key;
            if cat_key.profile != ProfileId::Cat || cat_key.category != key.category {
                return None;
            }

            let descriptor = meta.descriptor(binding)?;
            if unique_default_ref_edition_for_descriptor(descriptor) == Some(required_ref_edition) {
                Some(Edition::new(cat_key.edition_major, cat_key.edition_minor))
            } else {
                None
            }
        })
        .collect()
}

fn unique_default_ref_edition_for_descriptor(
    descriptor: &rusterix_core::RuntimeSpecDescriptor,
) -> Option<Edition> {
    let mut default_ref_edition = None;
    for coupling in descriptor.nested_couplings {
        if coupling.nested_key.profile != ProfileId::Ref {
            continue;
        }
        let candidate = Edition::new(
            coupling.nested_key.edition_major,
            coupling.nested_key.edition_minor,
        );
        match default_ref_edition {
            Some(current) if current != candidate => return None,
            Some(_) => {}
            None => default_ref_edition = Some(candidate),
        }
    }
    default_ref_edition
}

#[cfg(test)]
mod tests;
