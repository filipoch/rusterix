use crate::{
    BindingRef, CompiledRule, CompiledTypedRule, FieldHandle, MetaError, MetaRegistry, RuleSpec,
    TypedFieldHandle,
};
use core::fmt;
use rusterix_core::{ProfileId, SpecKey};
use std::collections::BTreeSet;

/// Canonicalized selector path split into binding, item, and field segments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorPath {
    pub binding: Option<String>,
    pub item: String,
    pub fields: Vec<String>,
}

impl SelectorPath {
    pub fn parse(text: &str) -> Result<Self, SelectorError> {
        let raw = text.trim();
        if raw.is_empty() {
            return Err(SelectorError::ParseError {
                input: text.to_owned(),
                reason: "selector is empty",
            });
        }

        let mut segments = Vec::new();
        for segment in raw.split('/') {
            if segment.trim().is_empty() {
                return Err(SelectorError::ParseError {
                    input: text.to_owned(),
                    reason: "selector has empty path segment",
                });
            }
            segments.push(canonical_segment(segment, text)?);
        }

        if segments.len() < 2 {
            return Err(SelectorError::ParseError {
                input: text.to_owned(),
                reason: "selector must have at least item/field",
            });
        }

        if segments.len() == 2 {
            return Ok(Self {
                binding: None,
                item: segments[0].clone(),
                fields: vec![segments[1].clone()],
            });
        }

        if looks_like_binding_token(&segments[0]) {
            let binding = segments[0].clone();
            let item = segments[1].clone();
            let fields = segments[2..].to_vec();
            return Ok(Self {
                binding: Some(binding),
                item,
                fields,
            });
        }

        Ok(Self {
            binding: None,
            item: segments[0].clone(),
            fields: segments[1..].to_vec(),
        })
    }

    pub fn canonical(&self) -> String {
        let mut parts = Vec::with_capacity(2 + self.fields.len());
        if let Some(binding) = &self.binding {
            parts.push(binding.clone());
        }
        parts.push(self.item.clone());
        parts.extend(self.fields.iter().cloned());
        parts.join("/")
    }

    pub fn field_token(&self) -> String {
        self.fields.join("/")
    }
}

/// One canonical selector emitted by [`MetaRegistry::list_selectors`](crate::MetaRegistry::list_selectors).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorListEntry {
    pub canonical_selector: String,
    pub metadata_present: bool,
}

/// Helper that canonicalizes user selectors against one metadata registry.
#[derive(Debug, Clone, Copy)]
pub struct SelectorCanonicalizer<'a> {
    pub meta: &'a MetaRegistry,
}

impl<'a> SelectorCanonicalizer<'a> {
    pub const fn new(meta: &'a MetaRegistry) -> Self {
        Self { meta }
    }

    pub fn canonicalize(
        &self,
        binding: BindingRef,
        selector: &str,
    ) -> Result<String, SelectorError> {
        let parsed = SelectorPath::parse(selector)?;
        let field = self.meta.resolve_selector_for_binding(binding, &parsed)?;
        let binding_token = self
            .meta
            .binding_meta(binding)
            .ok_or_else(|| SelectorError::UnknownBinding {
                token: format!("{binding:?}"),
            })?
            .qualified_token
            .clone();
        Ok(format!("{binding_token}/{}", field.canonical_path))
    }
}

/// Errors returned while parsing or resolving selector paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorError {
    ParseError {
        input: String,
        reason: &'static str,
    },
    UnknownBinding {
        token: String,
    },
    AmbiguousSelector {
        token: String,
        matches: Vec<BindingRef>,
    },
    BindingMismatch {
        expected: BindingRef,
        selector: BindingRef,
        selector_token: String,
    },
    UnknownItem {
        binding: BindingRef,
        item: String,
    },
    UnknownField {
        binding: BindingRef,
        item: String,
        field: String,
    },
    UnknownSelector {
        binding: BindingRef,
        binding_token: String,
        selector: String,
        suggestions: Vec<String>,
    },
    UnsupportedRawProjection {
        binding: BindingRef,
        selector: String,
    },
}

impl fmt::Display for SelectorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SelectorError::ParseError { input, reason } => {
                write!(f, "selector parse error for '{}': {}", input, reason)
            }
            SelectorError::UnknownBinding { token } => write!(f, "unknown binding '{}'", token),
            SelectorError::AmbiguousSelector { token, matches } => write!(
                f,
                "ambiguous binding '{}' ({} matches)",
                token,
                matches.len()
            ),
            SelectorError::BindingMismatch {
                expected,
                selector,
                selector_token,
            } => write!(
                f,
                "selector binding '{}' resolved to {:?}, expected {:?}",
                selector_token, selector, expected
            ),
            SelectorError::UnknownItem { binding, item } => {
                write!(f, "unknown item '{}' for binding {:?}", item, binding)
            }
            SelectorError::UnknownField {
                binding,
                item,
                field,
            } => write!(
                f,
                "unknown field '{}' for item '{}' in binding {:?}",
                field, item, binding
            ),
            SelectorError::UnknownSelector {
                binding,
                binding_token,
                selector,
                suggestions,
            } => {
                if suggestions.is_empty() {
                    write!(
                        f,
                        "unknown selector '{}' for {} ({:?})",
                        selector, binding_token, binding
                    )
                } else {
                    write!(
                        f,
                        "unknown selector '{}' for {} ({:?}); did you mean {}",
                        selector,
                        binding_token,
                        binding,
                        suggestions.join(", ")
                    )
                }
            }
            SelectorError::UnsupportedRawProjection { binding, selector } => write!(
                f,
                "selector '{}' in binding {:?} requires typed projection (no runtime field id)",
                selector, binding
            ),
        }
    }
}

impl std::error::Error for SelectorError {}

/// Compiler that resolves selectors into raw or typed field handles.
#[derive(Debug, Clone, Copy)]
pub struct SelectorCompiler<'a> {
    pub meta: &'a MetaRegistry,
}

impl<'a> SelectorCompiler<'a> {
    pub const fn new(meta: &'a MetaRegistry) -> Self {
        Self { meta }
    }

    pub fn parse(text: &str) -> Result<SelectorPath, SelectorError> {
        SelectorPath::parse(text)
    }

    pub fn compile(
        &self,
        binding: BindingRef,
        selector: &SelectorPath,
    ) -> Result<FieldHandle, SelectorError> {
        let profile =
            self.meta
                .binding_profile(binding)
                .ok_or_else(|| SelectorError::UnknownBinding {
                    token: format!("{binding:?}"),
                })?;
        let canonical_selector = selector.canonical();
        let field = self
            .meta
            .resolve_selector_for_binding(binding, selector)
            .map_err(|error| {
                self.enrich_unknown_selector_error(binding, &canonical_selector, error)
            })?;
        if !field.has_runtime_field {
            return Err(SelectorError::UnsupportedRawProjection {
                binding,
                selector: canonical_selector,
            });
        }
        Ok(FieldHandle {
            binding,
            profile,
            generated_field_id: field.generated_field_id,
            runtime_field_id: field.runtime_field_id,
        })
    }

    pub fn compile_str(
        &self,
        binding: BindingRef,
        selector: &str,
    ) -> Result<FieldHandle, SelectorError> {
        let parsed = Self::parse(selector)?;
        self.compile(binding, &parsed)
    }

    pub fn compile_lenient(
        &self,
        binding: BindingRef,
        selector: &str,
    ) -> Result<FieldHandle, SelectorError> {
        let candidates = self.lenient_selector_candidates(binding, selector);
        let mut first_error = None;
        for candidate in candidates {
            match self.compile_str(binding, &candidate) {
                Ok(compiled) => return Ok(compiled),
                Err(error) => {
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                }
            }
        }
        Err(first_error.unwrap_or_else(|| SelectorError::ParseError {
            input: selector.to_owned(),
            reason: "selector is empty",
        }))
    }

    pub fn compile_typed(
        &self,
        binding: BindingRef,
        selector: &SelectorPath,
    ) -> Result<TypedFieldHandle, SelectorError> {
        let profile =
            self.meta
                .binding_profile(binding)
                .ok_or_else(|| SelectorError::UnknownBinding {
                    token: format!("{binding:?}"),
                })?;
        let canonical_selector = selector.canonical();
        let field = self
            .meta
            .resolve_selector_for_binding(binding, selector)
            .map_err(|error| {
                self.enrich_unknown_selector_error(binding, &canonical_selector, error)
            })?;
        Ok(TypedFieldHandle {
            binding,
            profile,
            selector_idx: field.selector_idx,
            runtime_field_id: field.runtime_field_id,
            encoding: field.encoding,
            signedness: field.signedness,
            unit: field.unit.clone(),
            scale_bits: field.scale_bits,
            constraints: field.constraints,
            bit_len_hint: field.bit_len_hint,
        })
    }

    pub fn compile_typed_str(
        &self,
        binding: BindingRef,
        selector: &str,
    ) -> Result<TypedFieldHandle, SelectorError> {
        let parsed = Self::parse(selector)?;
        self.compile_typed(binding, &parsed)
    }

    fn lenient_selector_candidates(&self, binding: BindingRef, selector: &str) -> Vec<String> {
        let trimmed = selector.trim();
        let mut candidates = Vec::new();
        let mut seen = BTreeSet::new();

        push_candidate(&mut candidates, &mut seen, trimmed.to_owned());

        let segments: Vec<&str> = trimmed.split('/').map(str::trim).collect();
        if segments.len() == 1 {
            if let Ok(item_token) = canonical_segment(segments[0], trimmed)
                && self.meta.has_self_named_field(binding, &item_token)
            {
                push_candidate(
                    &mut candidates,
                    &mut seen,
                    format!("{item_token}/{item_token}"),
                );
            }
        } else if segments.len() == 2 {
            let canonical_first = canonical_segment(segments[0], trimmed).ok();
            let canonical_second = canonical_segment(segments[1], trimmed).ok();
            if let (Some(first), Some(item_token)) = (canonical_first, canonical_second)
                && looks_like_binding_token(&first)
                && self.meta.has_self_named_field(binding, &item_token)
            {
                push_candidate(
                    &mut candidates,
                    &mut seen,
                    format!("{first}/{item_token}/{item_token}"),
                );
            }
        }

        candidates
    }

    pub(crate) fn enrich_unknown_selector_error(
        &self,
        binding: BindingRef,
        selector: &str,
        error: SelectorError,
    ) -> SelectorError {
        match error {
            SelectorError::UnknownItem { .. } | SelectorError::UnknownField { .. } => {
                let binding_token = self
                    .meta
                    .binding_meta(binding)
                    .map(|meta| meta.qualified_token.clone())
                    .unwrap_or_else(|| format!("{binding:?}"));
                SelectorError::UnknownSelector {
                    binding,
                    binding_token,
                    selector: selector.to_owned(),
                    suggestions: self.meta.suggest_selectors(binding, selector),
                }
            }
            other => other,
        }
    }
}

pub(crate) fn parse_rule_selector_and_target(
    rule_idx: usize,
    rule: &RuleSpec,
) -> Result<(SelectorPath, String), MetaError> {
    let parsed =
        SelectorCompiler::parse(&rule.selector).map_err(|error| MetaError::SelectorCompile {
            rule_idx,
            selector: rule.selector.clone(),
            error,
        })?;
    let target =
        canonical_target_path(&rule.target).map_err(|error| MetaError::SelectorCompile {
            rule_idx,
            selector: rule.target.clone(),
            error,
        })?;
    Ok((parsed, target))
}

pub(crate) fn canonical_binding_token(key: SpecKey) -> String {
    match key.profile {
        ProfileId::Cat => format!("CAT{:03}", key.category),
        ProfileId::Ref => format!("CAT{:03}-REF", key.category),
    }
}

pub(crate) fn canonical_segment(raw: &str, full_input: &str) -> Result<String, SelectorError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(SelectorError::ParseError {
            input: full_input.to_owned(),
            reason: "selector segment is empty",
        });
    }

    for ch in trimmed.chars() {
        let allowed = ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.' | '@' | '[' | ']');
        if !allowed {
            return Err(SelectorError::ParseError {
                input: full_input.to_owned(),
                reason: "selector contains unsupported characters",
            });
        }
    }

    Ok(trimmed.to_ascii_uppercase())
}

pub(crate) fn canonical_field_token(raw: &str, full_input: &str) -> Result<String, SelectorError> {
    let mut segments = Vec::new();
    for segment in raw.split('/') {
        if segment.trim().is_empty() {
            return Err(SelectorError::ParseError {
                input: full_input.to_owned(),
                reason: "field token has empty path segment",
            });
        }
        segments.push(canonical_segment(segment, full_input)?);
    }
    Ok(segments.join("/"))
}

pub(crate) fn looks_like_binding_token(segment: &str) -> bool {
    let Some(suffix) = segment.strip_prefix("CAT") else {
        return false;
    };
    matches!(suffix.as_bytes().first(), Some(b'0'..=b'9'))
}

pub(crate) fn selector_path_belongs_to_item(path: &str, item_token: &str) -> bool {
    path == item_token
        || path
            .strip_prefix(item_token)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn canonical_target_path(raw: &str) -> Result<String, SelectorError> {
    canonical_field_token(raw, raw).map_err(|_| SelectorError::ParseError {
        input: raw.to_owned(),
        reason: "target contains unsupported character",
    })
}

fn push_candidate(candidates: &mut Vec<String>, seen: &mut BTreeSet<String>, candidate: String) {
    if candidate.is_empty() {
        return;
    }
    if seen.insert(candidate.clone()) {
        candidates.push(candidate);
    }
}

pub(crate) fn levenshtein_distance(left: &str, right: &str) -> usize {
    if left == right {
        return 0;
    }
    if left.is_empty() {
        return right.chars().count();
    }
    if right.is_empty() {
        return left.chars().count();
    }

    let left_chars: Vec<char> = left.chars().collect();
    let right_chars: Vec<char> = right.chars().collect();
    let mut prev: Vec<usize> = (0..=right_chars.len()).collect();
    let mut curr = vec![0usize; right_chars.len() + 1];

    for (i, left_ch) in left_chars.iter().enumerate() {
        curr[0] = i + 1;
        for (j, right_ch) in right_chars.iter().enumerate() {
            let cost = usize::from(left_ch != right_ch);
            let insert_cost = curr[j] + 1;
            let delete_cost = prev[j + 1] + 1;
            let replace_cost = prev[j] + cost;
            curr[j + 1] = insert_cost.min(delete_cost).min(replace_cost);
        }
        prev.clone_from_slice(&curr);
    }

    prev[right_chars.len()]
}

pub(crate) fn compare_compiled_rules(a: &CompiledRule, b: &CompiledRule) -> core::cmp::Ordering {
    a.target
        .cmp(&b.target)
        .then_with(|| a.selector.cmp(&b.selector))
        .then_with(|| a.source_rule_idx.cmp(&b.source_rule_idx))
}

pub(crate) fn compare_compiled_typed_rules(
    a: &CompiledTypedRule,
    b: &CompiledTypedRule,
) -> core::cmp::Ordering {
    a.target
        .cmp(&b.target)
        .then_with(|| a.selector.cmp(&b.selector))
        .then_with(|| a.source_rule_idx.cmp(&b.source_rule_idx))
}
