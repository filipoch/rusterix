//! Semantic record projection and pretty-print helpers.

use std::collections::BTreeMap;
use std::fmt;

use crate::{
    ApplyError, ApplyOptions, ApplyReport, BindingRef, CompiledTypedExtractionPlan, FieldValue,
    MetaError, MetaRegistry, RuleSpec, SelectorCompiler, SelectorError, TypedOutputSink,
};
use rusterix_runtime::BoundDecoder;
use serde_json::Value;

mod render;
use render::{field_value_to_json, render_text_field};

#[cfg(test)]
mod tests;

/// Errors returned while constructing a [`SemanticRecordPrinter`].
#[derive(Debug)]
pub enum SemanticPrinterBuildError {
    Selector(SelectorError),
    Compile(MetaError),
}

impl fmt::Display for SemanticPrinterBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Selector(error) => write!(f, "{error}"),
            Self::Compile(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for SemanticPrinterBuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Selector(error) => Some(error),
            Self::Compile(error) => Some(error),
        }
    }
}

/// Convenience wrapper that renders decoded records through a typed extraction plan.
#[derive(Debug)]
pub struct SemanticRecordPrinter {
    plan: CompiledTypedExtractionPlan,
    options: ApplyOptions,
}

/// Printed semantic output for one decoded block.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticBlock {
    consumed: usize,
    decoded_records: usize,
    processed_records: usize,
    printed_records: usize,
    applied_rules_processed: usize,
    applied_rules_printed: usize,
    skipped_rules: usize,
    suppressed_nested_invalid_fspec: usize,
    records: Vec<SemanticRecord>,
}

/// Printed semantic output for one decoded record.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticRecord {
    pub record_idx: usize,
    pub items: BTreeMap<String, Vec<SemanticField>>,
}

impl SemanticRecord {
    /// Renders this single record as indented text (a `record[i]` header plus
    /// its items and fields), matching [`SemanticBlock::render_text_to`]. Lets
    /// callers render a filtered subset of a block's records.
    pub fn render_text_to(&self, out: &mut dyn fmt::Write) -> fmt::Result {
        writeln!(out, "record[{}]", self.record_idx)?;
        if self.items.is_empty() {
            return writeln!(out, "  (no projected fields)");
        }
        for (item, fields) in &self.items {
            // A repetitive item is headed by its element count and its fields
            // are grouped under an `[n]` marker per element, so the reader can
            // see how many elements there are without counting lines.
            match element_count(fields) {
                Some(count) => writeln!(out, "  {item}  ({count} {})", element_noun(count))?,
                None => writeln!(out, "  {item}")?,
            }
            let mut current_element = None;
            for field in fields {
                if field.element.is_some() && field.element != current_element {
                    current_element = field.element;
                    writeln!(out, "    [{}]", field.element.unwrap_or(0))?;
                }
                render_text_field(out, &field.field, &field.value)?;
            }
        }
        Ok(())
    }

    /// Projects this record to a JSON object (`{record_idx, items}`), so callers
    /// can stream records (e.g. NDJSON) or filter them individually.
    pub fn json_value(&self) -> Value {
        record_json_value(self)
    }
}

/// Printed semantic field and its projected value.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticField {
    pub field: String,
    pub value: FieldValue,
    /// Which element of a repetitive item this value came from; `None` for
    /// items that do not repeat.
    pub element: Option<u32>,
}

impl SemanticRecordPrinter {
    // Default ergonomics favor semantic selectors (metadata-backed fields) and
    // fall back to all selectors only when no semantic metadata is available.
    pub fn for_binding(
        meta: &MetaRegistry,
        binding: BindingRef,
    ) -> Result<Self, SemanticPrinterBuildError> {
        Self::for_binding_with_selector_mode(meta, binding, SelectorMode::SemanticOnly)
    }

    pub fn for_binding_all_fields(
        meta: &MetaRegistry,
        binding: BindingRef,
    ) -> Result<Self, SemanticPrinterBuildError> {
        Self::for_binding_with_selector_mode(meta, binding, SelectorMode::All)
    }

    fn for_binding_with_selector_mode(
        meta: &MetaRegistry,
        binding: BindingRef,
        selector_mode: SelectorMode,
    ) -> Result<Self, SemanticPrinterBuildError> {
        let selectors = meta
            .list_selectors(binding)
            .map_err(SemanticPrinterBuildError::Selector)?;
        let prefer_metadata = selectors.iter().any(|entry| entry.metadata_present);

        let rules = selectors
            .into_iter()
            .filter(|entry| match selector_mode {
                SelectorMode::All => true,
                // Keep semantic defaults noise-free; if metadata is absent for all
                // selectors, fall back to "include all".
                SelectorMode::SemanticOnly => !prefer_metadata || entry.metadata_present,
            })
            .map(|entry| RuleSpec {
                selector: entry.canonical_selector.clone(),
                target: entry.canonical_selector,
            })
            .collect::<Vec<_>>();

        let compiler = SelectorCompiler::new(meta);
        let plan = CompiledTypedExtractionPlan::compile(&compiler, binding, &rules)
            .map_err(SemanticPrinterBuildError::Compile)?;

        Ok(Self {
            plan,
            options: ApplyOptions::default(),
        })
    }

    pub const fn options(&self) -> ApplyOptions {
        self.options
    }

    pub fn with_options(mut self, options: ApplyOptions) -> Self {
        self.options = options;
        self
    }

    pub fn decode_block(
        &self,
        decoder: &BoundDecoder<'_>,
        bytes: &[u8],
        max_records: Option<usize>,
    ) -> Result<SemanticBlock, ApplyError> {
        // `max_records` limits projection/rendering work for this block, while
        // decode still validates the whole first data block to keep consumed
        // length and decode diagnostics semantics.
        let (view, decode_report) = decoder.decode_view_block_with_report(bytes)?;
        let decoded_records = view.record_count();
        let apply_limit = max_records.unwrap_or(decoded_records).min(decoded_records);

        let mut sink = PrettySink::default();
        let mut report = ApplyReport::default();
        for record_idx in 0..apply_limit {
            let record_report =
                self.plan
                    .apply_typed(&view, record_idx, self.options, &mut sink)?;
            report.applied_rules = report
                .applied_rules
                .saturating_add(record_report.applied_rules);
            report.skipped_rules = report
                .skipped_rules
                .saturating_add(record_report.skipped_rules);
        }
        report.suppressed_nested_invalid_fspec = decode_report.suppressed_nested_invalid_fspec();
        Ok(sink.into_block(view.block().len(), decoded_records, apply_limit, report))
    }
}

impl SemanticBlock {
    pub const fn consumed(&self) -> usize {
        self.consumed
    }

    pub const fn decoded_records(&self) -> usize {
        self.decoded_records
    }

    pub const fn processed_records(&self) -> usize {
        self.processed_records
    }

    pub const fn printed_records(&self) -> usize {
        self.printed_records
    }

    pub const fn applied_rules_processed(&self) -> usize {
        self.applied_rules_processed
    }

    pub const fn applied_rules_printed(&self) -> usize {
        self.applied_rules_printed
    }

    pub const fn skipped_rules(&self) -> usize {
        self.skipped_rules
    }

    pub const fn suppressed_nested_invalid_fspec(&self) -> usize {
        self.suppressed_nested_invalid_fspec
    }

    pub fn records(&self) -> &[SemanticRecord] {
        &self.records
    }

    pub const fn truncated_by_max_records(&self) -> bool {
        self.processed_records < self.decoded_records
    }

    pub fn json_value(&self) -> Value {
        let mut block_json = serde_json::Map::new();
        block_json.insert("records".to_owned(), self.records_array_json_value());
        Value::Object(block_json)
    }

    pub fn records_array_json_value(&self) -> Value {
        Value::Array(
            self.records
                .iter()
                .map(SemanticRecord::json_value)
                .collect(),
        )
    }

    pub fn render_text(&self) -> Result<String, fmt::Error> {
        let mut out = String::new();
        self.render_text_to(&mut out)?;
        Ok(out)
    }

    pub fn render_text_to(&self, out: &mut dyn fmt::Write) -> fmt::Result {
        for record in &self.records {
            record.render_text_to(out)?;
        }
        Ok(())
    }

    pub fn render_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.json_value())
    }
}

/// One projected value: which element of a repetitive item it came from, its
/// field name, and the value itself.
type PrettyRow = (Option<u32>, String, FieldValue);

#[derive(Default)]
struct PrettySink {
    // record_idx -> item -> rows
    rows: BTreeMap<usize, BTreeMap<String, Vec<PrettyRow>>>,
}

impl TypedOutputSink for PrettySink {
    fn on_record_start(&mut self, record_idx: usize) -> Result<(), ApplyError> {
        self.rows.entry(record_idx).or_default();
        Ok(())
    }

    fn on_typed_value(
        &mut self,
        record_idx: usize,
        rule_idx: usize,
        selector: &str,
        target: &str,
        value: &FieldValue,
    ) -> Result<(), ApplyError> {
        self.on_typed_element_value(record_idx, rule_idx, selector, target, None, value)
    }

    fn on_typed_element_value(
        &mut self,
        record_idx: usize,
        _rule_idx: usize,
        selector: &str,
        _target: &str,
        element: Option<u32>,
        value: &FieldValue,
    ) -> Result<(), ApplyError> {
        let (_, item, field) = split_selector(selector)?;
        self.rows
            .entry(record_idx)
            .or_default()
            .entry(item.to_owned())
            .or_default()
            .push((element, field.to_owned(), value.clone()));
        Ok(())
    }
}

impl PrettySink {
    fn into_block(
        self,
        consumed: usize,
        decoded_records: usize,
        processed_records: usize,
        report: ApplyReport,
    ) -> SemanticBlock {
        let mut records = Vec::<SemanticRecord>::with_capacity(self.rows.len());
        let mut applied_rules_printed = 0usize;

        for (record_idx, items) in self.rows {
            let mut semantic_items = BTreeMap::<String, Vec<SemanticField>>::new();
            for (item, fields) in items {
                let mut semantic_fields = Vec::<SemanticField>::with_capacity(fields.len());
                for (element, field, value) in fields {
                    semantic_fields.push(SemanticField {
                        field,
                        value,
                        element,
                    });
                }
                // Rules are applied field-by-field, so a repetitive item arrives
                // grouped by field. Regroup by element so each element reads as
                // one unit.
                semantic_fields.sort_by_key(|field| field.element);
                applied_rules_printed = applied_rules_printed.saturating_add(semantic_fields.len());
                semantic_items.insert(item, semantic_fields);
            }
            records.push(SemanticRecord {
                record_idx,
                items: semantic_items,
            });
        }

        SemanticBlock {
            consumed,
            decoded_records,
            processed_records,
            printed_records: records.len(),
            applied_rules_processed: report.applied_rules,
            applied_rules_printed,
            skipped_rules: report.skipped_rules,
            suppressed_nested_invalid_fspec: report.suppressed_nested_invalid_fspec,
            records,
        }
    }
}

/// Number of elements an item's fields span, or `None` when the item is not
/// itself a repetition.
///
/// Every field has to carry an element for the item to be an N-element list. A
/// compound that merely *contains* a repetitive subitem also carries fields
/// belonging to the compound itself, and heading it `(N elements)` would say the
/// whole item repeats N times. Those items get no count; the per-element `[n]`
/// markers still separate the repeating part.
fn element_count(fields: &[SemanticField]) -> Option<u32> {
    if fields.is_empty() || fields.iter().any(|field| field.element.is_none()) {
        return None;
    }
    fields
        .iter()
        .filter_map(|field| field.element)
        .max()
        .map(|highest| highest.saturating_add(1))
}

/// A repetitive item carrying one element is common — an FX chain that never
/// continued — so the count reads as prose rather than as `(1 elements)`.
pub(crate) fn element_noun(count: u32) -> &'static str {
    if count == 1 { "element" } else { "elements" }
}

fn record_json_value(record: &SemanticRecord) -> Value {
    let mut record_json = serde_json::Map::new();
    let record_idx_value = match u64::try_from(record.record_idx) {
        Ok(idx) => Value::from(idx),
        Err(_) => Value::String(record.record_idx.to_string()),
    };
    record_json.insert("record_idx".to_owned(), record_idx_value);
    let mut items_json = serde_json::Map::new();
    for (item, fields) in &record.items {
        let mut fields_json = Vec::<Value>::with_capacity(fields.len());
        for field in fields {
            let mut field_json = serde_json::Map::new();
            field_json.insert("field".to_owned(), Value::String(field.field.clone()));
            field_json.insert("value".to_owned(), field_value_to_json(&field.value));
            // Only repetitive items carry an element index, so output for every
            // other item keeps exactly the shape it had before repetitions were
            // rendered.
            if let Some(element) = field.element {
                field_json.insert("element".to_owned(), Value::from(element));
            }
            fields_json.push(Value::Object(field_json));
        }
        items_json.insert(item.clone(), Value::Array(fields_json));
    }
    record_json.insert("items".to_owned(), Value::Object(items_json));
    Value::Object(record_json)
}

fn split_selector(selector: &str) -> Result<(&str, &str, &str), ApplyError> {
    // "CAT048@1.32/I010/SAC" -> ("CAT048@1.32", "I010", "SAC")
    let mut parts = selector.splitn(3, '/');
    let Some(binding) = parts.next() else {
        return Err(ApplyError::sink(format!(
            "invalid selector shape '{selector}': missing binding/item/field",
        )));
    };
    let Some(item) = parts.next() else {
        return Err(ApplyError::sink(format!(
            "invalid selector shape '{selector}': missing item/field",
        )));
    };
    let Some(field) = parts.next() else {
        return Err(ApplyError::sink(format!(
            "invalid selector shape '{selector}': missing field",
        )));
    };
    if binding.is_empty() || item.is_empty() || field.is_empty() {
        return Err(ApplyError::sink(format!(
            "invalid selector shape '{selector}': empty binding/item/field segment",
        )));
    }
    Ok((binding, item, field))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SelectorMode {
    All,
    SemanticOnly,
}
