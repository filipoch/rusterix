use crate::{
    ApplyError, ApplyOptions, ApplyReport, BindingRef, CompiledRule, FieldHandle, MetaError,
    OutputSink, RawEventApplyAdapter, RuleSkipDiagnostic, RuleSpec, SelectorCompiler,
    SelectorError, SkipReason, apply_hook_result, apply_value_result, build_rules_by_field_id,
    compare_compiled_rules, finish_event_apply_decode, implicit_default_ref_cat_editions_for_key,
    parse_rule_selector_and_target, supports_decode_binding_for_key,
};
use rusterix_core::SpecKey;
use rusterix_runtime::{Binding, BoundDecoder, DecodedDataBlockView, Edition};

/// Compiled raw projection plan for one binding and a list of selectors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledExtractionPlan {
    pub binding: BindingRef,
    pub key: SpecKey,
    pub rules: Vec<CompiledRule>,
    pub(crate) rules_by_field_id: crate::FieldRuleDispatchIndex,
    pub(crate) implicit_default_ref_cat_editions: Vec<Edition>,
}

impl CompiledExtractionPlan {
    pub fn compile(
        compiler: &SelectorCompiler<'_>,
        binding: BindingRef,
        rules: &[RuleSpec],
    ) -> Result<Self, MetaError> {
        let binding_meta = compiler
            .meta
            .binding_meta(binding)
            .ok_or(MetaError::UnknownBindingRef { binding })?;
        let key = binding_meta.key;

        let mut compiled_rules = Vec::with_capacity(rules.len());
        for (rule_idx, rule) in rules.iter().enumerate() {
            let (parsed, target) = parse_rule_selector_and_target(rule_idx, rule)?;

            let field_meta = compiler
                .meta
                .resolve_selector_for_binding(binding, &parsed)
                .map_err(|error| {
                    let canonical_selector = parsed.canonical();
                    MetaError::SelectorCompile {
                        rule_idx,
                        selector: canonical_selector.clone(),
                        error: compiler.enrich_unknown_selector_error(
                            binding,
                            &canonical_selector,
                            error,
                        ),
                    }
                })?;
            if !field_meta.has_runtime_field {
                return Err(MetaError::SelectorCompile {
                    rule_idx,
                    selector: parsed.canonical(),
                    error: SelectorError::UnsupportedRawProjection {
                        binding,
                        selector: parsed.canonical(),
                    },
                });
            }

            compiled_rules.push(CompiledRule {
                source_rule_idx: rule_idx,
                selector: parsed.canonical(),
                target,
                field: FieldHandle {
                    binding,
                    profile: key.profile,
                    generated_field_id: field_meta.generated_field_id,
                    runtime_field_id: field_meta.runtime_field_id,
                },
            });
        }

        compiled_rules.sort_by(compare_compiled_rules);
        let rules_by_field_id = build_rules_by_field_id(key.profile, &compiled_rules);
        let implicit_default_ref_cat_editions =
            implicit_default_ref_cat_editions_for_key(compiler.meta, key);

        Ok(Self {
            binding,
            key,
            rules: compiled_rules,
            rules_by_field_id,
            implicit_default_ref_cat_editions,
        })
    }

    pub fn apply_to_view_record(
        &self,
        view: &DecodedDataBlockView<'_, '_>,
        record_idx: usize,
        options: ApplyOptions,
        out: &mut dyn OutputSink,
    ) -> Result<ApplyReport, ApplyError> {
        let mut report = ApplyReport::default();
        apply_hook_result(out.on_record_start(record_idx), options.policy)?;
        if !self.supports_decode_binding(view.binding()) {
            self.append_unsupported_binding_skips(record_idx, view.binding(), &mut report, out);
            apply_hook_result(out.on_record_end(record_idx), options.policy)?;
            return Ok(report);
        }

        for rule in &self.rules {
            let Some(bits) = view.field_raw(record_idx, rule.field.runtime_field_id)? else {
                continue;
            };
            if apply_value_result(
                out.on_value(
                    record_idx,
                    rule.source_rule_idx,
                    &rule.selector,
                    &rule.target,
                    bits,
                ),
                options.policy,
                &mut report,
            )? {
                emit_sink_error_skip(out, record_idx, rule);
            }
        }
        apply_hook_result(out.on_record_end(record_idx), options.policy)?;

        Ok(report)
    }

    pub fn apply_to_events(
        &self,
        decoder: &BoundDecoder<'_>,
        bytes: &[u8],
        options: ApplyOptions,
        out: &mut dyn OutputSink,
    ) -> Result<(usize, ApplyReport), ApplyError> {
        let decode_binding = decoder.binding();
        let adapter = RawEventApplyAdapter { plan: self };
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
        out: &mut dyn OutputSink,
    ) {
        for rule in &self.rules {
            report.skipped_rules += 1;
            emit_unsupported_binding_skip(out, record_idx, rule, self.binding, decode_binding);
        }
    }
}

fn emit_sink_error_skip(out: &mut dyn OutputSink, record_idx: usize, rule: &CompiledRule) {
    out.on_rule_skip(&RuleSkipDiagnostic {
        record_idx,
        rule_idx: rule.source_rule_idx,
        selector: &rule.selector,
        target: &rule.target,
        reason: SkipReason::SinkError,
    });
}

fn emit_unsupported_binding_skip(
    out: &mut dyn OutputSink,
    record_idx: usize,
    rule: &CompiledRule,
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
