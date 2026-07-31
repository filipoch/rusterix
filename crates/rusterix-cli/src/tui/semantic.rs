//! Semantic decode engine: per-binding `SemanticRecordPrinter` + decoder, with
//! lazy per-block decoding cached in `BlockEntry::semantic`.
//!
//! The engine is a render-time resource, kept out of `AppState` so the state
//! stays pure data. The decoded `SemanticBlock` itself is cached on the block.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use rusterix::binding::Binding;
use rusterix::meta::{
    FieldValue, MetaRegistry, SemanticBlock, SemanticField, SemanticRecord, SemanticRecordPrinter,
};
use rusterix::untyped::{self, Codec};

use crate::tui::state::BlockEntry;

/// Everything needed to semantically decode and label one binding.
pub struct BindingResources {
    /// Owns the `BoundDecoder` reached via `codec.decoder()`.
    codec: Codec,
    printer: SemanticRecordPrinter,
    /// FRN → human-readable item description, for item-list labels.
    pub labels: BTreeMap<u16, String>,
    /// FRN → item token (e.g. `I010`), keying into `SemanticRecord::items` so
    /// the selected item can be cross-highlighted in the semantic view.
    pub tokens: BTreeMap<u16, String>,
}

/// Caches semantic resources per binding.
pub struct SemanticEngine {
    meta: MetaRegistry,
    // `Binding` is neither `Ord` nor `Hash`, so key by its unique Display form.
    cache: RefCell<BTreeMap<String, Option<Rc<BindingResources>>>>,
}

impl SemanticEngine {
    /// Builds the engine from the generated metadata registry.
    pub fn new() -> Result<Self, String> {
        let meta = MetaRegistry::default_generated()
            .map_err(|e| format!("failed to load metadata registry: {e}"))?;
        Ok(Self {
            meta,
            cache: RefCell::new(BTreeMap::new()),
        })
    }

    /// Returns (building and caching on first use) the resources for a binding,
    /// or `None` if the binding has no metadata / printer.
    pub fn resources(&self, binding: Binding) -> Option<Rc<BindingResources>> {
        let key = binding.to_string();
        if let Some(slot) = self.cache.borrow().get(&key) {
            return slot.clone();
        }
        let built = self.build(binding);
        self.cache.borrow_mut().insert(key, built.clone());
        built
    }

    fn build(&self, binding: Binding) -> Option<Rc<BindingResources>> {
        let binding_ref = self.meta.resolve_binding(binding).ok()?;
        let printer = SemanticRecordPrinter::for_binding(&self.meta, binding_ref).ok()?;
        let codec = untyped::bind(binding).ok()?;

        let mut labels = BTreeMap::new();
        let mut tokens = BTreeMap::new();
        if let Some(items) = self.meta.items(binding_ref) {
            for item in items {
                if let Some(frn) = item.frn {
                    // Prefer the human-readable description; fall back to the token.
                    let label = item
                        .description
                        .clone()
                        .unwrap_or_else(|| item.token.clone());
                    labels.insert(frn, label);
                    tokens.insert(frn, item.token.clone());
                }
            }
        }

        Some(Rc::new(BindingResources {
            codec,
            printer,
            labels,
            tokens,
        }))
    }

    /// Returns the cached `SemanticBlock` for `entry`, decoding and caching it on
    /// first inspection. `None` if the binding has no printer or decode fails
    /// (callers fall back to raw hex).
    pub fn semantic_block<'a>(&self, entry: &'a BlockEntry) -> Option<&'a SemanticBlock> {
        if let Some(block) = entry.semantic.get() {
            return Some(block);
        }
        let res = self.resources(entry.binding)?;
        let decoded = res
            .printer
            .decode_block(res.codec.decoder(), &entry.bytes, None)
            .ok()?;
        // Ignore the rare race where another caller set it first.
        let _ = entry.semantic.set(decoded);
        entry.semantic.get()
    }
}

/// Looks up the decoded record at `record_idx` within `entry`'s semantic block.
pub fn record_for<'a>(
    engine: &SemanticEngine,
    entry: &'a BlockEntry,
    record_idx: usize,
) -> Option<&'a SemanticRecord> {
    let block = engine.semantic_block(entry)?;
    block.records().iter().find(|r| r.record_idx == record_idx)
}

/// Renders a record as indented multi-line plain text (item headers + fields),
/// used for export.
pub fn record_plaintext(record: &SemanticRecord) -> String {
    let mut out = String::new();
    for (item, fields) in &record.items {
        out.push_str("  ");
        out.push_str(item);
        if let Some(count) = element_count(fields) {
            out.push_str(&format!("  ({count} {})", element_noun(count)));
        }
        out.push('\n');
        let mut current_element = None;
        for field in fields {
            if field.element.is_some() && field.element != current_element {
                current_element = field.element;
                out.push_str(&format!("    [{}]\n", field.element.unwrap_or(0)));
            }
            out.push_str(&format!(
                "    {}: {}\n",
                field.field,
                format_field_value(&field.value)
            ));
        }
    }
    out
}

/// Keeps `(1 element)` from reading as `(1 elements)`; mirrors the same rule in
/// `rusterix-meta`'s text renderer so exports and `decode --format text` agree.
pub fn element_noun(count: u32) -> &'static str {
    if count == 1 { "element" } else { "elements" }
}

/// Number of elements an item's fields span, or `None` when the item is not
/// itself a repetition; mirrors the same rule in `rusterix-meta`'s text
/// renderer. A compound that only *contains* a repetitive subitem keeps its
/// per-element markers but gets no count, since the compound does not repeat.
pub fn element_count(fields: &[SemanticField]) -> Option<u32> {
    if fields.is_empty() || fields.iter().any(|field| field.element.is_none()) {
        return None;
    }
    fields
        .iter()
        .filter_map(|field| field.element)
        .max()
        .map(|highest| highest.saturating_add(1))
}

/// Flattens a record's items and fields into one searchable string (used by the
/// `text=` filter).
pub fn record_text(record: &SemanticRecord) -> String {
    let mut out = String::new();
    for (item, fields) in &record.items {
        out.push_str(item);
        out.push(' ');
        for field in fields {
            out.push_str(&field.field);
            out.push(' ');
            out.push_str(&format_field_value(&field.value));
            out.push(' ');
        }
    }
    out
}

/// Formats a scalar field value, matching the library's text renderer.
pub fn format_field_value(value: &FieldValue) -> String {
    match value {
        FieldValue::Bool(v) => v.to_string(),
        FieldValue::Int(v) => v.to_string(),
        FieldValue::Float(v) => format!("{v}"),
        FieldValue::Hex(v) => format!("0x{v}"),
        FieldValue::Icao6String(v) => v.clone(),
        FieldValue::OctalString(v) => format!("0o{v}"),
        FieldValue::RawBits(bytes) => {
            let mut s = String::from("0x");
            for b in bytes {
                use std::fmt::Write as _;
                let _ = write!(s, "{b:02X}");
            }
            s
        }
        FieldValue::BdsSemantic(word) => word.to_string(),
    }
}
