use crate::{
    ApplyError, ApplyOptions, ApplyPolicy, ApplyReport, BindingRef, CompiledTypedRule, MetaError,
    RuleSkipDiagnostic, RuleSpec, SelectorCompiler, SkipReason, TypedOutputSink, apply_hook_result,
    build_record_item_slots, build_typed_rules_by_field_id, classify_typed_bds_selector_kind,
    compare_compiled_typed_rules, field_value_from_bits_with_selector, finish_event_apply_decode,
    implicit_default_ref_cat_editions_for_key, parse_rule_selector_and_target,
    supports_decode_binding_for_key, typed_value_is_empty_icao6,
};
use rusterix_core::{SelectorProjectElementBitsFn, SpecKey};

/// Hard ceiling on elements read from one repetitive item.
///
/// An element occupies at least one octet and an item cannot outgrow the data
/// block holding it, whose length field is a `u16`, so no well-formed item can
/// reach this — it exists only so a malformed projection cannot loop forever.
/// Deliberately not a smaller number such as 255: that bounds a REP-counted
/// item, but an FX chain of one-octet chunks is bounded only by the block.
const MAX_REPETITION_ELEMENTS: u32 = u16::MAX as u32 + 1;
use rusterix_runtime::{
    Binding, BoundDecoder, DecodedDataBlockView, Edition, bds::BdsI250CarrierCategory,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedBdsSelectorKind {
    None,
    Cat062I380,
    I250(BdsI250CarrierCategory),
}

/// Compiled typed projection plan for one binding and a list of selectors.
#[derive(Debug, Clone)]
pub struct CompiledTypedExtractionPlan {
    pub binding: BindingRef,
    pub key: SpecKey,
    pub rules: Vec<CompiledTypedRule>,
    pub(crate) rules_by_field_id: crate::FieldRuleDispatchIndex,
    pub(crate) implicit_default_ref_cat_editions: Vec<Edition>,
    pub(crate) typed_bds_selector_kinds: Vec<TypedBdsSelectorKind>,
    /// Whether these rules have to go through the view path. The event path is
    /// driven by runtime field callbacks, which deliver one value per field —
    /// enough for a rule that names a runtime field of a non-repeating item, and
    /// not enough for anything else.
    pub(crate) requires_view_apply: bool,
    pub(crate) selector_project_element_bits: SelectorProjectElementBitsFn,
    pub(crate) selector_entry_repetitive: &'static [bool],
}

impl CompiledTypedExtractionPlan {
    pub fn compile(
        compiler: &SelectorCompiler<'_>,
        binding: BindingRef,
        rules: &[RuleSpec],
    ) -> Result<Self, MetaError> {
        let binding_meta = compiler
            .meta
            .binding_meta(binding)
            .ok_or(MetaError::UnknownBindingRef { binding })?;
        let descriptor = compiler
            .meta
            .descriptor(binding)
            .ok_or(MetaError::UnknownBindingRef { binding })?;
        let key = binding_meta.key;

        let mut compiled_rules_with_kinds = Vec::with_capacity(rules.len());
        for (rule_idx, rule) in rules.iter().enumerate() {
            let (parsed, target) = parse_rule_selector_and_target(rule_idx, rule)?;
            let canonical_selector = parsed.canonical();
            let field = compiler.compile_typed(binding, &parsed).map_err(|error| {
                MetaError::SelectorCompile {
                    rule_idx,
                    selector: canonical_selector.clone(),
                    error,
                }
            })?;
            let bds_selector_kind = classify_typed_bds_selector_kind(key.category, &parsed);
            compiled_rules_with_kinds.push((
                CompiledTypedRule {
                    source_rule_idx: rule_idx,
                    selector: canonical_selector,
                    target,
                    field,
                },
                bds_selector_kind,
            ));
        }

        compiled_rules_with_kinds
            .sort_by(|left, right| compare_compiled_typed_rules(&left.0, &right.0));
        let mut compiled_rules = Vec::with_capacity(compiled_rules_with_kinds.len());
        let mut typed_bds_selector_kinds = Vec::with_capacity(compiled_rules_with_kinds.len());
        for (compiled_rule, bds_selector_kind) in compiled_rules_with_kinds {
            compiled_rules.push(compiled_rule);
            typed_bds_selector_kinds.push(bds_selector_kind);
        }
        debug_assert_eq!(compiled_rules.len(), typed_bds_selector_kinds.len());
        let rules_by_field_id = build_typed_rules_by_field_id(key.profile, &compiled_rules);
        // A repetitive selector yields one value per element, which a runtime
        // field callback cannot express, so it needs the view path even when it
        // does name a runtime field. No generated repetitive selector carries a
        // runtime field id today, making the second term redundant — state it
        // anyway, so the two paths cannot start disagreeing silently if one ever
        // does.
        let requires_view_apply = compiled_rules.iter().any(|rule| {
            rule.field.runtime_field_id == crate::RUNTIME_FIELD_ABSENT
                || descriptor
                    .selector_entry_repetitive
                    .get(usize::from(rule.field.selector_idx))
                    .copied()
                    .unwrap_or(false)
        });
        let implicit_default_ref_cat_editions =
            implicit_default_ref_cat_editions_for_key(compiler.meta, key);

        Ok(Self {
            binding,
            key,
            rules: compiled_rules,
            rules_by_field_id,
            implicit_default_ref_cat_editions,
            typed_bds_selector_kinds,
            requires_view_apply,
            selector_project_element_bits: descriptor.selector_project_element_bits,
            selector_entry_repetitive: descriptor.selector_entry_repetitive,
        })
    }

    pub fn apply_typed(
        &self,
        view: &DecodedDataBlockView<'_, '_>,
        record_idx: usize,
        options: ApplyOptions,
        out: &mut dyn TypedOutputSink,
    ) -> Result<ApplyReport, ApplyError> {
        let mut report = ApplyReport::default();
        apply_hook_result(out.on_record_start(record_idx), options.policy)?;
        if !self.supports_decode_binding(view.binding()) {
            self.append_unsupported_binding_skips(record_idx, view.binding(), &mut report, out);
            apply_hook_result(out.on_record_end(record_idx), options.policy)?;
            return Ok(report);
        }

        let record_slots = build_record_item_slots(view, record_idx, self.key.profile);

        debug_assert_eq!(self.rules.len(), self.typed_bds_selector_kinds.len());
        for (rule, bds_selector_kind) in self
            .rules
            .iter()
            .zip(self.typed_bds_selector_kinds.iter().copied())
        {
            // A repetitive item yields one value per element; everything else
            // stops after index 0. Walking until the projection is exhausted
            // handles both without the plan needing the repetition count.
            let repetitive = self
                .selector_entry_repetitive
                .get(usize::from(rule.field.selector_idx))
                .copied()
                .unwrap_or(false);

            // Probing index 1 only to be told `None` would double the projection
            // cost of every field of every record, so a non-repetitive selector
            // stops after the one element it can have.
            let element_limit = if repetitive {
                MAX_REPETITION_ELEMENTS
            } else {
                1
            };

            let mut rule_applied = false;
            let mut rule_rejected = false;

            for element_idx in 0..element_limit {
                let Some(bits) = (self.selector_project_element_bits)(
                    rule.field.selector_idx,
                    &record_slots,
                    element_idx,
                ) else {
                    break;
                };
                let typed_value =
                    field_value_from_bits_with_selector(bits, &rule.field, bds_selector_kind);
                if typed_value_is_empty_icao6(&typed_value) {
                    continue;
                }
                match out.on_typed_element_value(
                    record_idx,
                    rule.source_rule_idx,
                    &rule.selector,
                    &rule.target,
                    repetitive.then_some(element_idx),
                    &typed_value,
                ) {
                    Ok(()) => rule_applied = true,
                    Err(error) => match options.policy {
                        ApplyPolicy::Strict => return Err(error),
                        // The sink has rejected this rule; feeding it the
                        // remaining elements would only repeat the rejection.
                        ApplyPolicy::BestEffort => {
                            rule_rejected = true;
                            break;
                        }
                    },
                }
            }

            // Counted per rule, not per element: a rule that fills thirty
            // elements is still one applied rule, so these stay comparable with
            // the raw plan's counts and one rejection stays one diagnostic
            // rather than one per element.
            if rule_rejected {
                report.skipped_rules += 1;
                emit_sink_error_skip(out, record_idx, rule);
            } else if rule_applied {
                report.applied_rules += 1;
            }
        }

        apply_hook_result(out.on_record_end(record_idx), options.policy)?;
        Ok(report)
    }

    pub fn apply_typed_to_events(
        &self,
        decoder: &BoundDecoder<'_>,
        bytes: &[u8],
        options: ApplyOptions,
        out: &mut dyn TypedOutputSink,
    ) -> Result<(usize, ApplyReport), ApplyError> {
        if self.requires_view_apply {
            let (view, decode_report) = decoder.decode_view_block_with_report(bytes)?;
            let mut report = ApplyReport::default();
            for record_idx in 0..view.record_count() {
                let record_report = self.apply_typed(&view, record_idx, options, out)?;
                report.applied_rules += record_report.applied_rules;
                report.skipped_rules += record_report.skipped_rules;
            }
            report.suppressed_nested_invalid_fspec =
                decode_report.suppressed_nested_invalid_fspec();
            return Ok((view.block().len(), report));
        }

        let decode_binding = decoder.binding();
        let adapter = crate::TypedEventApplyAdapter { plan: self };
        let mut sink = crate::EventApplySink::new(&adapter, decode_binding, options, out);
        let decode = decoder.decode_events_in_block_with_report(bytes, &mut sink);
        finish_event_apply_decode(decode, &mut sink)
    }

    pub(crate) fn supports_decode_binding(&self, decode_binding: Binding) -> bool {
        supports_decode_binding_for_key(
            self.key,
            decode_binding,
            &self.implicit_default_ref_cat_editions,
        )
    }

    pub(crate) fn append_unsupported_binding_skips(
        &self,
        record_idx: usize,
        decode_binding: Binding,
        report: &mut ApplyReport,
        out: &mut dyn TypedOutputSink,
    ) {
        for rule in &self.rules {
            report.skipped_rules += 1;
            emit_unsupported_binding_skip(out, record_idx, rule, self.binding, decode_binding);
        }
    }
}

fn emit_sink_error_skip(
    out: &mut dyn TypedOutputSink,
    record_idx: usize,
    rule: &CompiledTypedRule,
) {
    out.on_rule_skip(&RuleSkipDiagnostic {
        record_idx,
        rule_idx: rule.source_rule_idx,
        selector: &rule.selector,
        target: &rule.target,
        reason: SkipReason::SinkError,
    });
}

fn emit_unsupported_binding_skip(
    out: &mut dyn TypedOutputSink,
    record_idx: usize,
    rule: &CompiledTypedRule,
    plan_binding: BindingRef,
    decode_binding: Binding,
) {
    out.on_rule_skip(&RuleSkipDiagnostic {
        record_idx,
        rule_idx: rule.source_rule_idx,
        selector: &rule.selector,
        target: &rule.target,
        reason: SkipReason::UnsupportedBinding {
            plan_binding,
            view_binding: decode_binding,
        },
    });
}
