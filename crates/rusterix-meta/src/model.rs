use crate::SelectorError;
use core::fmt;
use std::borrow::Cow;

use rusterix_core::{ProfileId, SpecKey};
use rusterix_runtime::{Binding, bds::BdsSemanticWord};

/// Stable small integer handle into [`MetaRegistry`](crate::MetaRegistry) binding tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BindingRef(pub(crate) u16);

impl BindingRef {
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Canonical selector metadata for one generated binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingMeta {
    pub binding: BindingRef,
    pub key: SpecKey,
    pub canonical_token: String,
    pub qualified_token: String,
}

/// Selector-facing metadata for one generated item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemMeta {
    pub item_idx: u16,
    pub frn: Option<u16>,
    pub token: String,
    pub description: Option<String>,
    pub field_offset: u32,
    pub field_len: u16,
}

/// Selector-facing metadata for one generated field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldMeta {
    pub selector_idx: u16,
    pub field_idx: u16,
    pub item_idx: u16,
    pub item_token: String,
    pub field_token: String,
    pub canonical_path: String,
    pub description: Option<String>,
    pub generated_field_id: u32,
    pub runtime_field_id: u32,
    pub has_runtime_field: bool,
    pub bit_offset: u16,
    pub bit_len: u16,
    pub encoding: FieldEncodingKind,
    pub signedness: FieldSignedness,
    pub unit: Option<String>,
    pub scale_bits: Option<u64>,
    pub constraints: u16,
    pub bit_len_hint: u16,
}

/// Logical value encoding used by typed projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldEncodingKind {
    Bool,
    Int,
    Float,
    Hex,
    Icao6String,
    OctalString,
    RawBits,
}

impl FieldEncodingKind {
    pub(crate) fn from_token(token: &str) -> Self {
        match token {
            "bool" => Self::Bool,
            "int" => Self::Int,
            "float" => Self::Float,
            "hex" => Self::Hex,
            "icao6" => Self::Icao6String,
            "octal" => Self::OctalString,
            _ => Self::RawBits,
        }
    }
}

/// Signedness metadata attached to a projected field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldSignedness {
    Unknown,
    Unsigned,
    Signed,
}

impl FieldSignedness {
    pub(crate) fn from_token(token: &str) -> Self {
        match token {
            "unsigned" => Self::Unsigned,
            "signed" => Self::Signed,
            _ => Self::Unknown,
        }
    }
}

/// Compiled raw field handle resolved for one selector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldHandle {
    pub binding: BindingRef,
    pub profile: ProfileId,
    pub generated_field_id: u32,
    pub runtime_field_id: u32,
}

/// Compiled typed field handle resolved for one selector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedFieldHandle {
    pub binding: BindingRef,
    pub profile: ProfileId,
    pub selector_idx: u16,
    pub runtime_field_id: u32,
    pub encoding: FieldEncodingKind,
    pub signedness: FieldSignedness,
    pub unit: Option<String>,
    pub scale_bits: Option<u64>,
    pub constraints: u16,
    pub bit_len_hint: u16,
}

/// User-supplied selector and output target pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSpec {
    pub selector: String,
    pub target: String,
}

/// Raw projection rule compiled against a concrete binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledRule {
    pub source_rule_idx: usize,
    pub selector: String,
    pub target: String,
    pub field: FieldHandle,
}

/// Typed projection rule compiled against a concrete binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledTypedRule {
    pub source_rule_idx: usize,
    pub selector: String,
    pub target: String,
    pub field: TypedFieldHandle,
}

/// Reason why a compiled rule was skipped during application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    UnsupportedBinding {
        plan_binding: BindingRef,
        view_binding: Binding,
    },
    SinkError,
}

/// Diagnostic emitted when a compiled rule is skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleSkipDiagnostic<'a> {
    pub record_idx: usize,
    pub rule_idx: usize,
    pub selector: &'a str,
    pub target: &'a str,
    pub reason: SkipReason,
}

/// Aggregate counts produced while applying a projection plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ApplyReport {
    pub applied_rules: usize,
    pub skipped_rules: usize,
    pub suppressed_nested_invalid_fspec: usize,
}

/// Options controlling how projection sinks handle errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ApplyOptions {
    pub policy: ApplyPolicy,
}

/// Policy for sink errors observed while applying a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ApplyPolicy {
    #[default]
    Strict,
    BestEffort,
}

/// Error returned while applying a raw or typed projection plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    Decode {
        source: rusterix_runtime::DecodeError,
    },
    Sink {
        reason: Cow<'static, str>,
    },
}

impl fmt::Display for ApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApplyError::Decode { source } => {
                write!(f, "decode error while applying plan: {source}")
            }
            ApplyError::Sink { reason } => {
                write!(f, "output sink error while applying plan: {reason}")
            }
        }
    }
}

impl std::error::Error for ApplyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ApplyError::Decode { source } => Some(source),
            ApplyError::Sink { .. } => None,
        }
    }
}

impl From<rusterix_runtime::DecodeError> for ApplyError {
    fn from(value: rusterix_runtime::DecodeError) -> Self {
        Self::Decode { source: value }
    }
}

impl ApplyError {
    pub fn sink(reason: impl Into<Cow<'static, str>>) -> Self {
        Self::Sink {
            reason: reason.into(),
        }
    }
}

/// Sink interface for raw bit-slice projection.
pub trait OutputSink {
    fn on_record_start(&mut self, _record_idx: usize) -> Result<(), ApplyError> {
        Ok(())
    }

    fn on_value(
        &mut self,
        record_idx: usize,
        rule_idx: usize,
        selector: &str,
        target: &str,
        bits: rusterix_runtime::BitSliceView<'_>,
    ) -> Result<(), ApplyError>;

    fn on_record_end(&mut self, _record_idx: usize) -> Result<(), ApplyError> {
        Ok(())
    }

    fn on_rule_skip(&mut self, _diag: &RuleSkipDiagnostic<'_>) {}
}

/// Typed value produced by semantic projection.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Hex(String),
    Icao6String(String),
    OctalString(String),
    RawBits(Vec<u8>),
    BdsSemantic(BdsSemanticWord),
}

/// Sink interface for typed semantic projection.
pub trait TypedOutputSink {
    fn on_record_start(&mut self, _record_idx: usize) -> Result<(), ApplyError> {
        Ok(())
    }

    fn on_typed_value(
        &mut self,
        record_idx: usize,
        rule_idx: usize,
        selector: &str,
        target: &str,
        value: &FieldValue,
    ) -> Result<(), ApplyError>;

    /// Same as [`Self::on_typed_value`], plus which element of a repetitive
    /// item the value came from. `element` is `None` for items that do not
    /// repeat, and counts from zero otherwise.
    ///
    /// Override this to see every element. The default forwards only element
    /// zero to [`Self::on_typed_value`], because the calls a repetitive item
    /// makes are identical in every other argument: a sink keyed on `target`
    /// cannot tell them apart and would silently keep whichever arrived last.
    /// Delivering just the first preserves what such a sink saw before element
    /// indexing existed, and makes opting in explicit.
    fn on_typed_element_value(
        &mut self,
        record_idx: usize,
        rule_idx: usize,
        selector: &str,
        target: &str,
        element: Option<u32>,
        value: &FieldValue,
    ) -> Result<(), ApplyError> {
        if element.unwrap_or(0) != 0 {
            return Ok(());
        }
        self.on_typed_value(record_idx, rule_idx, selector, target, value)
    }

    fn on_record_end(&mut self, _record_idx: usize) -> Result<(), ApplyError> {
        Ok(())
    }

    fn on_rule_skip(&mut self, _diag: &RuleSkipDiagnostic<'_>) {}
}

/// Errors returned while building or compiling metadata-backed plans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetaError {
    InvalidDescriptor {
        key: SpecKey,
        reason: &'static str,
    },
    UnknownBindingRef {
        binding: BindingRef,
    },
    SelectorCompile {
        rule_idx: usize,
        selector: String,
        error: SelectorError,
    },
}

impl fmt::Display for MetaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MetaError::InvalidDescriptor { key, reason } => write!(
                f,
                "invalid descriptor for cat={} profile={:?} edition={}.{}: {}",
                key.category, key.profile, key.edition_major, key.edition_minor, reason
            ),
            MetaError::UnknownBindingRef { binding } => {
                write!(f, "unknown binding reference {:?}", binding)
            }
            MetaError::SelectorCompile {
                rule_idx,
                selector,
                error,
            } => write!(
                f,
                "selector compilation failed for rule {} ('{}'): {}",
                rule_idx, selector, error
            ),
        }
    }
}

impl std::error::Error for MetaError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            MetaError::SelectorCompile { error, .. } => Some(error),
            _ => None,
        }
    }
}
