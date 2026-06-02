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
    FieldValue, MetaRegistry, SemanticBlock, SemanticRecord, SemanticRecordPrinter,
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

/// One classified line of a semantic record.
pub enum SemanticLine {
    /// An item header (e.g. `I010 Data Source Identifier`).
    Item(String),
    /// A `field`, `value` pair under the current item.
    Field(String, String),
    /// An informational note (e.g. empty record).
    Note(String),
}

/// A rendered line plus whether it belongs to the cross-highlighted item.
pub struct RenderedLine {
    pub line: SemanticLine,
    pub highlight: bool,
}

/// Renders one semantic record into classified lines for styled display,
/// mirroring `SemanticBlock::render_text` but for a single record. Lines under
/// the item whose token equals `highlight_token` are flagged for emphasis.
pub fn render_record(record: &SemanticRecord, highlight_token: Option<&str>) -> Vec<RenderedLine> {
    if record.items.is_empty() {
        return vec![RenderedLine {
            line: SemanticLine::Note("(no projected fields)".to_string()),
            highlight: false,
        }];
    }
    let mut lines = Vec::new();
    for (item, fields) in &record.items {
        let hl = highlight_token == Some(item.as_str());
        lines.push(RenderedLine {
            line: SemanticLine::Item(item.clone()),
            highlight: hl,
        });
        for field in fields {
            lines.push(RenderedLine {
                line: SemanticLine::Field(field.field.clone(), format_field_value(&field.value)),
                highlight: hl,
            });
        }
    }
    lines
}

/// Formats a scalar field value, matching the library's text renderer.
fn format_field_value(value: &FieldValue) -> String {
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
