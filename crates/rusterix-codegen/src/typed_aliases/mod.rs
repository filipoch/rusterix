use std::collections::BTreeMap;

use crate::InternalProfile;
#[cfg(test)]
use crate::{TypedIrField, TypedIrItem};

mod fingerprint;
mod names;
mod parse;
mod resolve;
mod validate;

#[cfg(test)]
mod tests;

pub(crate) use resolve::resolve_typed_aliases;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TypedAliasOverrides {
    rules: Vec<TypedAliasRule>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ResolvedTypedAliases {
    item_aliases: Vec<Vec<String>>,
    item_frn_aliases: Vec<Vec<String>>,
    field_aliases: BTreeMap<u16, BTreeMap<String, Vec<String>>>,
    diagnostics: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TypedAliasRule {
    match_spec: TypedAliasMatch,
    item_alias: Option<String>,
    field_alias: Option<String>,
    frn_alias: Option<String>,
    suppress_item_alias: bool,
    suppress_field_alias: bool,
    suppress_frn_alias: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TypedAliasMatch {
    profile: InternalProfile,
    category: u8,
    frn: u16,
    item: Option<String>,
    field_path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TypedAliasPolicyScope {
    RelevantOnly,
    RequireFullCoverage,
}

impl ResolvedTypedAliases {
    pub(crate) fn item_aliases(&self, item_idx: u16) -> &[String] {
        self.item_aliases
            .get(usize::from(item_idx))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub(crate) fn item_frn_aliases(&self, item_idx: u16) -> &[String] {
        self.item_frn_aliases
            .get(usize::from(item_idx))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub(crate) fn field_aliases(&self, item_idx: u16, field_path: &str) -> &[String] {
        self.field_aliases
            .get(&item_idx)
            .and_then(|aliases| aliases.get(field_path))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub(crate) fn diagnostics(&self) -> &[String] {
        &self.diagnostics
    }
}

#[cfg(test)]
pub(crate) fn generated_item_alias(item: &TypedIrItem) -> Option<String> {
    names::generated_item_alias(item)
}

#[cfg(test)]
pub(crate) fn generated_field_aliases(
    item: &TypedIrItem,
    field: &TypedIrField,
    item_alias_base: Option<&str>,
) -> Vec<String> {
    names::generated_field_aliases(item, field, item_alias_base)
}
