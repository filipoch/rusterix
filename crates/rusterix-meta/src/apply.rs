use crate::{
    ApplyError, ApplyOptions, ApplyPolicy, ApplyReport, Binding, CompiledExtractionPlan,
    CompiledTypedExtractionPlan, DecodeEventSink, EVENT_APPLY_ABORT_CONTEXT,
    FieldRuleDispatchIndex, OutputSink, RuleDispatch, RuleSkipDiagnostic, SkipReason,
    TypedOutputSink, field_value_from_bits_with_selector, selector_bits_from_runtime_bits,
    typed_value_is_empty_icao6,
};

pub(crate) trait EventApplyAdapter {
    type Out: ?Sized;

    fn rules_by_field_id(&self) -> &FieldRuleDispatchIndex;

    fn has_rules(&self) -> bool;

    fn supports_decode_binding(&self, decode_binding: Binding) -> bool;

    fn on_record_start(&self, record_idx: usize, out: &mut Self::Out) -> Result<(), ApplyError>;

    fn on_record_end(&self, record_idx: usize, out: &mut Self::Out) -> Result<(), ApplyError>;

    fn append_unsupported_binding_skips(
        &self,
        record_idx: usize,
        decode_binding: Binding,
        report: &mut ApplyReport,
        out: &mut Self::Out,
    );

    fn apply_rule(
        &self,
        compiled_rule_idx: usize,
        record_idx: usize,
        bits: rusterix_runtime::BitSliceView<'_>,
        options: ApplyOptions,
        report: &mut ApplyReport,
        out: &mut Self::Out,
    ) -> Result<(), ApplyError>;
}

pub(crate) struct RawEventApplyAdapter<'a> {
    pub(crate) plan: &'a CompiledExtractionPlan,
}

impl<'a> EventApplyAdapter for RawEventApplyAdapter<'a> {
    type Out = dyn OutputSink + 'a;

    fn rules_by_field_id(&self) -> &FieldRuleDispatchIndex {
        &self.plan.rules_by_field_id
    }

    fn has_rules(&self) -> bool {
        !self.plan.rules.is_empty()
    }

    fn supports_decode_binding(&self, decode_binding: Binding) -> bool {
        self.plan.supports_decode_binding(decode_binding)
    }

    fn on_record_start(&self, record_idx: usize, out: &mut Self::Out) -> Result<(), ApplyError> {
        out.on_record_start(record_idx)
    }

    fn on_record_end(&self, record_idx: usize, out: &mut Self::Out) -> Result<(), ApplyError> {
        out.on_record_end(record_idx)
    }

    fn append_unsupported_binding_skips(
        &self,
        record_idx: usize,
        decode_binding: Binding,
        report: &mut ApplyReport,
        out: &mut Self::Out,
    ) {
        self.plan
            .append_unsupported_binding_skips(record_idx, decode_binding, report, out);
    }

    fn apply_rule(
        &self,
        compiled_rule_idx: usize,
        record_idx: usize,
        bits: rusterix_runtime::BitSliceView<'_>,
        options: ApplyOptions,
        report: &mut ApplyReport,
        out: &mut Self::Out,
    ) -> Result<(), ApplyError> {
        let rule = &self.plan.rules[compiled_rule_idx];
        if apply_value_result(
            out.on_value(
                record_idx,
                rule.source_rule_idx,
                &rule.selector,
                &rule.target,
                bits,
            ),
            options.policy,
            report,
        )? {
            out.on_rule_skip(&RuleSkipDiagnostic {
                record_idx,
                rule_idx: rule.source_rule_idx,
                selector: &rule.selector,
                target: &rule.target,
                reason: SkipReason::SinkError,
            });
        }
        Ok(())
    }
}

pub(crate) struct TypedEventApplyAdapter<'a> {
    pub(crate) plan: &'a CompiledTypedExtractionPlan,
}

impl<'a> EventApplyAdapter for TypedEventApplyAdapter<'a> {
    type Out = dyn TypedOutputSink + 'a;

    fn rules_by_field_id(&self) -> &FieldRuleDispatchIndex {
        &self.plan.rules_by_field_id
    }

    fn has_rules(&self) -> bool {
        !self.plan.rules.is_empty()
    }

    fn supports_decode_binding(&self, decode_binding: Binding) -> bool {
        self.plan.supports_decode_binding(decode_binding)
    }

    fn on_record_start(&self, record_idx: usize, out: &mut Self::Out) -> Result<(), ApplyError> {
        out.on_record_start(record_idx)
    }

    fn on_record_end(&self, record_idx: usize, out: &mut Self::Out) -> Result<(), ApplyError> {
        out.on_record_end(record_idx)
    }

    fn append_unsupported_binding_skips(
        &self,
        record_idx: usize,
        decode_binding: Binding,
        report: &mut ApplyReport,
        out: &mut Self::Out,
    ) {
        self.plan
            .append_unsupported_binding_skips(record_idx, decode_binding, report, out);
    }

    fn apply_rule(
        &self,
        compiled_rule_idx: usize,
        record_idx: usize,
        bits: rusterix_runtime::BitSliceView<'_>,
        options: ApplyOptions,
        report: &mut ApplyReport,
        out: &mut Self::Out,
    ) -> Result<(), ApplyError> {
        let rule = &self.plan.rules[compiled_rule_idx];
        debug_assert_eq!(
            self.plan.rules.len(),
            self.plan.typed_bds_selector_kinds.len()
        );
        let bds_selector_kind = self.plan.typed_bds_selector_kinds[compiled_rule_idx];
        let typed_value = field_value_from_bits_with_selector(
            selector_bits_from_runtime_bits(bits),
            &rule.field,
            bds_selector_kind,
        );
        if typed_value_is_empty_icao6(&typed_value) {
            return Ok(());
        }

        if apply_value_result(
            out.on_typed_value(
                record_idx,
                rule.source_rule_idx,
                &rule.selector,
                &rule.target,
                &typed_value,
            ),
            options.policy,
            report,
        )? {
            out.on_rule_skip(&RuleSkipDiagnostic {
                record_idx,
                rule_idx: rule.source_rule_idx,
                selector: &rule.selector,
                target: &rule.target,
                reason: SkipReason::SinkError,
            });
        }
        Ok(())
    }
}

pub(crate) struct EventApplySink<'a, 'o, A: EventApplyAdapter + ?Sized> {
    adapter: &'a A,
    decode_binding: Binding,
    options: ApplyOptions,
    out: &'o mut A::Out,
    report: ApplyReport,
    pub(crate) rules_by_field_id: &'a FieldRuleDispatchIndex,
    apply_error: Option<ApplyError>,
    current_record_idx: usize,
    supports_binding: bool,
}

impl<'a, 'o, A> EventApplySink<'a, 'o, A>
where
    A: EventApplyAdapter + ?Sized,
{
    pub(crate) fn new(
        adapter: &'a A,
        decode_binding: Binding,
        options: ApplyOptions,
        out: &'o mut A::Out,
    ) -> Self {
        Self {
            adapter,
            decode_binding,
            options,
            out,
            report: ApplyReport::default(),
            rules_by_field_id: adapter.rules_by_field_id(),
            apply_error: None,
            current_record_idx: 0,
            supports_binding: adapter.supports_decode_binding(decode_binding),
        }
    }

    fn report(&self) -> ApplyReport {
        self.report
    }

    fn take_apply_error(&mut self) -> Option<ApplyError> {
        self.apply_error.take()
    }

    fn abort_decode(&mut self, error: ApplyError) -> rusterix_runtime::DecodeError {
        self.apply_error.get_or_insert(error);
        rusterix_runtime::DecodeError::simple(
            EVENT_APPLY_ABORT_CONTEXT,
            self.decode_binding.category,
        )
    }

    #[inline(always)]
    fn apply_rule(
        &mut self,
        compiled_rule_idx: usize,
        bits: rusterix_runtime::BitSliceView<'_>,
    ) -> Result<(), rusterix_runtime::DecodeError> {
        if let Err(error) = self.adapter.apply_rule(
            compiled_rule_idx,
            self.current_record_idx,
            bits,
            self.options,
            &mut self.report,
            self.out,
        ) {
            return Err(self.abort_decode(error));
        }
        Ok(())
    }
}

pub(crate) fn finish_event_apply_decode<A: EventApplyAdapter + ?Sized>(
    decode: Result<
        rusterix_runtime::BlockDecodeStats,
        rusterix_runtime::EventDecodeError<rusterix_runtime::DecodeError>,
    >,
    sink: &mut EventApplySink<'_, '_, A>,
) -> Result<(usize, ApplyReport), ApplyError> {
    match decode {
        Ok(decode_stats) => {
            if let Some(error) = sink.take_apply_error() {
                return Err(error);
            }
            let mut report = sink.report();
            report.suppressed_nested_invalid_fspec =
                decode_stats.report().suppressed_nested_invalid_fspec();
            Ok((decode_stats.consumed(), report))
        }
        Err(source) => {
            if let Some(error) = sink.take_apply_error() {
                return Err(error);
            }
            Err(ApplyError::Decode {
                source: source.into_decode_error(),
            })
        }
    }
}

impl<A> DecodeEventSink for EventApplySink<'_, '_, A>
where
    A: EventApplyAdapter + ?Sized,
{
    type Error = rusterix_runtime::DecodeError;

    fn wants_field_raw(&self) -> bool {
        self.supports_binding && self.adapter.has_rules()
    }

    fn wants_runtime_field(&self, field_id: u32) -> bool {
        self.supports_binding
            && self
                .rules_by_field_id
                .dispatch_for_runtime_field_id(field_id)
                .is_some()
    }

    fn on_record_start(&mut self, record_idx: u32) -> Result<(), rusterix_runtime::DecodeError> {
        self.current_record_idx = record_idx as usize;
        if let Err(error) = apply_hook_result(
            self.adapter
                .on_record_start(self.current_record_idx, self.out),
            self.options.policy,
        ) {
            return Err(self.abort_decode(error));
        }
        if !self.supports_binding {
            self.adapter.append_unsupported_binding_skips(
                self.current_record_idx,
                self.decode_binding,
                &mut self.report,
                self.out,
            );
        }
        Ok(())
    }

    fn on_item(
        &mut self,
        _profile: rusterix_runtime::ProfileId,
        _frn: u16,
        _raw: &'_ [u8],
    ) -> Result<(), rusterix_runtime::DecodeError> {
        Ok(())
    }

    fn on_field_raw(
        &mut self,
        field_id: u32,
        bits: rusterix_runtime::BitSliceView<'_>,
    ) -> Result<(), rusterix_runtime::DecodeError> {
        if !self.supports_binding {
            return Ok(());
        }
        let Some(dispatch) = self
            .rules_by_field_id
            .dispatch_for_runtime_field_id(field_id)
        else {
            return Ok(());
        };
        match dispatch {
            RuleDispatch::One(rule_idx) => self.apply_rule(rule_idx, bits)?,
            RuleDispatch::Many(rule_indexes) => {
                for rule_idx in rule_indexes {
                    self.apply_rule(*rule_idx, bits)?;
                }
            }
        }
        Ok(())
    }

    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), rusterix_runtime::DecodeError> {
        if let Err(error) = apply_hook_result(
            self.adapter
                .on_record_end(self.current_record_idx, self.out),
            self.options.policy,
        ) {
            return Err(self.abort_decode(error));
        }
        Ok(())
    }
}

pub(crate) fn apply_hook_result(
    result: Result<(), ApplyError>,
    policy: ApplyPolicy,
) -> Result<(), ApplyError> {
    match result {
        Ok(()) => Ok(()),
        Err(error) => match policy {
            ApplyPolicy::Strict => Err(error),
            ApplyPolicy::BestEffort => Ok(()),
        },
    }
}

pub(crate) fn apply_value_result(
    result: Result<(), ApplyError>,
    policy: ApplyPolicy,
    report: &mut ApplyReport,
) -> Result<bool, ApplyError> {
    match result {
        Ok(()) => {
            report.applied_rules += 1;
            Ok(false)
        }
        Err(error) => match policy {
            ApplyPolicy::Strict => Err(error),
            ApplyPolicy::BestEffort => {
                report.skipped_rules += 1;
                Ok(true)
            }
        },
    }
}
