use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::InternalProfile;
use crate::typed_safe_surface::{TypedBuilderHelperSpec, TypedSafeModuleSpec};

const MODULE_METADATA_CONST_NAMES: &[&str] = &[
    "SPEC_PATH",
    "SPEC_CATEGORY",
    "SPEC_EDITION_MAJOR",
    "SPEC_EDITION_MINOR",
    "SPEC_PROFILE",
    "SCHEMA_EPOCH",
];

#[derive(Debug)]
pub(crate) struct RenderedModule {
    pub(crate) category: u8,
    pub(crate) profile: InternalProfile,
    pub(crate) edition_major: u8,
    pub(crate) edition_minor: u8,
    pub(crate) spec_path: String,
    pub(crate) schema_epoch: String,
    pub(crate) output_path: String,
    pub(crate) rendered: String,
}

#[derive(Debug)]
pub(crate) struct RenderedTypedModule {
    pub(crate) category: u8,
    pub(crate) profile: InternalProfile,
    pub(crate) edition_major: u8,
    pub(crate) edition_minor: u8,
    pub(crate) spec_path: String,
    pub(crate) output_path: String,
    pub(crate) rendered: String,
    pub(crate) safe_module_spec: TypedSafeModuleSpec,
}

#[derive(Debug, Clone)]
struct CanonicalRenderedModule {
    edition_major: u8,
    edition_minor: u8,
    exported_symbols: BTreeSet<String>,
}

#[derive(Debug, Clone)]
struct CanonicalRenderedTypedModule {
    edition_major: u8,
    edition_minor: u8,
    exported_symbols: BTreeSet<String>,
    item_doc_macros: String,
    safe_module_spec: TypedSafeModuleSpec,
}

#[derive(Clone, Copy)]
struct TypedSafeModuleParts<'a> {
    safe_module_spec: &'a TypedSafeModuleSpec,
    needs_builder_into_inner: bool,
}

#[derive(Debug, Clone, Copy)]
struct ModuleReexportMeta<'a> {
    spec_path: &'a str,
    schema_epoch: &'a str,
    category: u8,
    profile: InternalProfile,
    edition_major: u8,
    edition_minor: u8,
    canonical_major: u8,
    canonical_minor: u8,
}

#[derive(Debug, Clone, Copy)]
struct TypedModuleReexportMeta<'a> {
    spec_path: &'a str,
    category: u8,
    profile: InternalProfile,
    edition_major: u8,
    edition_minor: u8,
    canonical_major: u8,
    canonical_minor: u8,
}

pub(crate) fn dedupe_modules(modules: Vec<RenderedModule>) -> Vec<(String, String)> {
    let mut by_profile = BTreeMap::<(u8, InternalProfile), Vec<RenderedModule>>::new();
    for module in modules {
        by_profile
            .entry((module.category, module.profile))
            .or_default()
            .push(module);
    }

    for modules in by_profile.values_mut() {
        modules.sort_by(|a, b| {
            (a.edition_major, a.edition_minor).cmp(&(b.edition_major, b.edition_minor))
        });
    }

    let mut outputs = Vec::<(String, String)>::new();
    for modules in by_profile.into_values() {
        let mut canonical_by_normalized = BTreeMap::<String, CanonicalRenderedModule>::new();
        for module in modules {
            let normalized = normalize_module_for_dedupe(module.rendered.as_str());
            let rendered = if let Some(canonical) = canonical_by_normalized.get(&normalized) {
                let reexport_meta = ModuleReexportMeta {
                    spec_path: module.spec_path.as_str(),
                    schema_epoch: module.schema_epoch.as_str(),
                    category: module.category,
                    profile: module.profile,
                    edition_major: module.edition_major,
                    edition_minor: module.edition_minor,
                    canonical_major: canonical.edition_major,
                    canonical_minor: canonical.edition_minor,
                };
                render_module_reexport_module(&reexport_meta, &canonical.exported_symbols)
            } else {
                canonical_by_normalized.insert(
                    normalized,
                    CanonicalRenderedModule {
                        edition_major: module.edition_major,
                        edition_minor: module.edition_minor,
                        exported_symbols: collect_module_public_symbols(module.rendered.as_str()),
                    },
                );
                module.rendered
            };
            outputs.push((module.output_path, rendered));
        }
    }

    outputs
}

pub(crate) fn dedupe_typed_modules(modules: Vec<RenderedTypedModule>) -> Vec<(String, String)> {
    let builder_into_inner_targets = collect_builder_into_inner_targets(&modules);
    let mut by_profile = BTreeMap::<(u8, InternalProfile), Vec<RenderedTypedModule>>::new();
    for module in modules {
        by_profile
            .entry((module.category, module.profile))
            .or_default()
            .push(module);
    }

    for modules in by_profile.values_mut() {
        modules.sort_by(|a, b| {
            (a.edition_major, a.edition_minor).cmp(&(b.edition_major, b.edition_minor))
        });
    }

    let mut outputs = Vec::<(String, String)>::new();
    for modules in by_profile.into_values() {
        let mut canonical_by_normalized = BTreeMap::<String, CanonicalRenderedTypedModule>::new();
        for module in modules {
            let normalized = normalize_typed_module_for_dedupe(module.rendered.as_str());
            let (item_doc_macros, _) = split_typed_item_doc_macros(module.rendered.as_str());
            let rendered = if let Some(canonical) = canonical_by_normalized.get(&normalized) {
                let reexport_meta = TypedModuleReexportMeta {
                    spec_path: module.spec_path.as_str(),
                    category: module.category,
                    profile: module.profile,
                    edition_major: module.edition_major,
                    edition_minor: module.edition_minor,
                    canonical_major: canonical.edition_major,
                    canonical_minor: canonical.edition_minor,
                };
                let parts = TypedSafeModuleParts {
                    safe_module_spec: &canonical.safe_module_spec,
                    needs_builder_into_inner: builder_into_inner_targets
                        .contains(&typed_module_output_path(&reexport_meta)),
                };
                render_typed_reexport_module(
                    &reexport_meta,
                    &canonical.exported_symbols,
                    canonical.item_doc_macros.as_str(),
                    parts,
                )
            } else {
                let exported_symbols =
                    collect_typed_module_public_symbols(module.rendered.as_str());
                let primary_meta = TypedModuleReexportMeta {
                    spec_path: module.spec_path.as_str(),
                    category: module.category,
                    profile: module.profile,
                    edition_major: module.edition_major,
                    edition_minor: module.edition_minor,
                    canonical_major: module.edition_major,
                    canonical_minor: module.edition_minor,
                };
                let rendered = render_typed_primary_module(
                    &primary_meta,
                    item_doc_macros.as_str(),
                    module.rendered.as_str(),
                    &exported_symbols,
                    TypedSafeModuleParts {
                        safe_module_spec: &module.safe_module_spec,
                        needs_builder_into_inner: builder_into_inner_targets
                            .contains(&typed_module_output_path(&primary_meta)),
                    },
                );
                canonical_by_normalized.insert(
                    normalized,
                    CanonicalRenderedTypedModule {
                        edition_major: module.edition_major,
                        edition_minor: module.edition_minor,
                        exported_symbols: exported_symbols.clone(),
                        item_doc_macros,
                        safe_module_spec: module.safe_module_spec.clone(),
                    },
                );
                rendered
            };
            outputs.push((module.output_path, rendered));
        }
    }

    outputs
}

fn collect_builder_into_inner_targets(modules: &[RenderedTypedModule]) -> BTreeSet<String> {
    let mut targets = BTreeSet::new();

    for module in modules {
        for method in module
            .safe_module_spec
            .typed_record_builder_helpers
            .iter()
            .chain(module.safe_module_spec.typed_record_editor_helpers.iter())
            .flat_map(|helper| helper.methods.iter())
        {
            if let Some(target) = &method.nested_builder_target_output_path {
                targets.insert(target.clone());
            }
        }
    }

    targets
}

fn normalize_module_for_dedupe(rendered: &str) -> String {
    let mut normalized = String::with_capacity(rendered.len());
    for line in rendered.lines() {
        if line.starts_with("// source: ") || is_module_metadata_constant_line(line) {
            continue;
        }
        normalized.push_str(line);
        normalized.push('\n');
    }
    normalized
}

fn is_module_metadata_constant_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    let Some(rest) = trimmed.strip_prefix("pub const ") else {
        return false;
    };
    let Some((name, _)) = rest.split_once(':') else {
        return false;
    };
    MODULE_METADATA_CONST_NAMES.contains(&name.trim())
}

fn collect_module_public_symbols(rendered: &str) -> BTreeSet<String> {
    let mut symbols = BTreeSet::new();
    for line in rendered.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("pub const ") {
            if let Some((name, _)) = rest.split_once(':') {
                let name = name.trim();
                if !MODULE_METADATA_CONST_NAMES.contains(&name) {
                    symbols.insert(name.to_string());
                }
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("pub fn ")
            && let Some(name) = extract_public_fn_symbol(rest)
        {
            symbols.insert(name.to_string());
        }
    }
    symbols
}

fn extract_public_fn_symbol(rest: &str) -> Option<&str> {
    let end = rest
        .char_indices()
        .find_map(|(idx, ch)| (ch == '(' || ch == '<' || ch.is_ascii_whitespace()).then_some(idx))
        .unwrap_or(rest.len());
    let name = rest[..end].trim();
    if name.is_empty() { None } else { Some(name) }
}

fn render_module_reexport_module(
    meta: &ModuleReexportMeta<'_>,
    exported_symbols: &BTreeSet<String>,
) -> String {
    let mut rendered = String::new();
    rendered.push_str("// @generated by rusterix-codegen; DO NOT EDIT.\n");
    rendered.push_str(&format!("// source: {}\n", meta.spec_path));
    rendered.push_str(&format!(
        "// deduped alias of module v{}_{}.\n",
        meta.canonical_major, meta.canonical_minor
    ));
    rendered.push_str(&format!(
        "pub const SPEC_PATH: &str = \"{}\";\n",
        meta.spec_path
    ));
    rendered.push_str(&format!(
        "pub const SPEC_CATEGORY: u8 = {};\n",
        meta.category
    ));
    rendered.push_str(&format!(
        "pub const SPEC_EDITION_MAJOR: u8 = {};\n",
        meta.edition_major
    ));
    rendered.push_str(&format!(
        "pub const SPEC_EDITION_MINOR: u8 = {};\n",
        meta.edition_minor
    ));
    rendered.push_str(&format!(
        "pub const SPEC_PROFILE: &str = \"{}\";\n",
        meta.profile.as_str()
    ));
    rendered.push_str(&format!(
        "pub const SCHEMA_EPOCH: &str = \"{}\";\n",
        meta.schema_epoch
    ));
    if !exported_symbols.is_empty() {
        rendered.push('\n');
        rendered.push_str(&format!(
            "pub use super::v{}_{}::{{\n",
            meta.canonical_major, meta.canonical_minor
        ));
        for symbol in exported_symbols {
            rendered.push_str("    ");
            rendered.push_str(symbol.as_str());
            rendered.push_str(",\n");
        }
        rendered.push_str("};\n");
    }
    rendered
}

fn normalize_typed_module_for_dedupe(rendered: &str) -> String {
    let mut normalized = String::with_capacity(rendered.len());
    for line in rendered.lines() {
        if line.starts_with("// source: ") || is_typed_binding_constant_line(line) {
            continue;
        }
        normalized.push_str(line);
        normalized.push('\n');
    }
    normalized
}

fn is_typed_binding_constant_line(line: &str) -> bool {
    line.trim_start().starts_with("pub const BINDING:")
}

fn collect_typed_module_public_symbols(rendered: &str) -> BTreeSet<String> {
    let mut symbols = BTreeSet::new();
    let mut brace_depth: i32 = 0;
    for line in rendered.lines() {
        let trimmed = line.trim_start();
        if brace_depth == 0 {
            if let Some(rest) = trimmed.strip_prefix("pub const ") {
                if !rest.starts_with("fn ")
                    && let Some((name, _)) = rest.split_once(':')
                {
                    symbols.insert(name.trim().to_string());
                }
            } else if let Some(rest) = trimmed.strip_prefix("pub struct ")
                && let Some(name) = extract_public_type_symbol(rest)
            {
                symbols.insert(name.to_string());
            } else if let Some(rest) = trimmed.strip_prefix("pub enum ")
                && let Some(name) = extract_public_type_symbol(rest)
            {
                symbols.insert(name.to_string());
            } else if let Some(rest) = trimmed.strip_prefix("pub mod ")
                && let Some(name) = extract_public_type_symbol(rest)
            {
                symbols.insert(name.to_string());
            } else if let Some(rest) = trimmed.strip_prefix("pub type ")
                && let Some(name) = extract_public_type_symbol(rest)
            {
                symbols.insert(name.to_string());
            } else if let Some(rest) = trimmed.strip_prefix("pub trait ")
                && let Some(name) = extract_public_type_symbol(rest)
            {
                symbols.insert(name.to_string());
            } else if let Some(rest) = trimmed.strip_prefix("pub use ") {
                collect_pub_use_symbols(rest, &mut symbols);
            }
        }
        for ch in line.chars() {
            match ch {
                '{' => brace_depth = brace_depth.saturating_add(1),
                '}' => brace_depth = brace_depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    symbols
}

fn split_typed_item_doc_macros(rendered: &str) -> (String, String) {
    let lines = rendered.split_inclusive('\n').collect::<Vec<_>>();
    let mut offsets = Vec::with_capacity(lines.len() + 1);
    let mut pos = 0usize;
    for line in &lines {
        offsets.push(pos);
        pos += line.len();
    }
    offsets.push(pos);

    let mut idx = 0usize;
    let mut start = None;
    let mut end = None;

    while idx < lines.len() {
        if is_typed_item_doc_macro_start(&lines, idx) {
            start.get_or_insert(offsets[idx]);
            idx += 2;
            while idx < lines.len() && lines[idx].trim() != "}" {
                idx += 1;
            }
            if idx == lines.len() {
                return (String::new(), rendered.to_string());
            }
            idx += 1;
            while idx < lines.len() && lines[idx].trim().is_empty() {
                idx += 1;
            }
            end = Some(offsets[idx]);
            if !is_typed_item_doc_macro_start(&lines, idx) {
                break;
            }
            continue;
        }
        if start.is_some() {
            break;
        }
        idx += 1;
    }

    let (Some(start), Some(end)) = (start, end) else {
        return (String::new(), rendered.to_string());
    };

    let mut without_macros = String::with_capacity(rendered.len() - (end - start));
    without_macros.push_str(&rendered[..start]);
    without_macros.push_str(&rendered[end..]);

    (rendered[start..end].to_string(), without_macros)
}

fn is_typed_item_doc_macro_start(lines: &[&str], idx: usize) -> bool {
    idx + 1 < lines.len()
        && lines[idx].trim() == "#[doc(hidden)]"
        && lines[idx + 1]
            .trim_start()
            .starts_with("macro_rules! __typed_item_doc_")
}

fn collect_pub_use_symbols(rest: &str, out: &mut BTreeSet<String>) {
    let statement = rest.trim_end_matches(';').trim();
    if let Some(start_idx) = statement.find('{')
        && let Some(end_idx) = statement.rfind('}')
    {
        let inner = &statement[start_idx + 1..end_idx];
        for token in inner.split(',') {
            let token = token.trim();
            if token.is_empty() || token == "*" {
                continue;
            }
            let symbol = token
                .split_once(" as ")
                .map_or_else(
                    || token.rsplit("::").next().unwrap_or(token),
                    |(_, alias)| alias,
                )
                .trim();
            if !symbol.is_empty() && symbol != "*" {
                out.insert(symbol.to_string());
            }
        }
        return;
    }

    let token = statement.trim();
    if token.is_empty() || token == "*" {
        return;
    }
    let symbol = token
        .split_once(" as ")
        .map_or_else(
            || token.rsplit("::").next().unwrap_or(token),
            |(_, alias)| alias,
        )
        .trim();
    if !symbol.is_empty() && symbol != "*" {
        out.insert(symbol.to_string());
    }
}

fn extract_public_type_symbol(rest: &str) -> Option<&str> {
    let end = rest
        .char_indices()
        .find_map(|(idx, ch)| {
            (ch == '{' || ch == '<' || ch == '(' || ch == ':' || ch.is_ascii_whitespace())
                .then_some(idx)
        })
        .unwrap_or(rest.len());
    let name = rest[..end].trim();
    if name.is_empty() { None } else { Some(name) }
}

fn render_wrapped_typed_helpers(
    rendered: &mut String,
    helpers: &[TypedBuilderHelperSpec],
    parent_type: &str,
) {
    for helper in helpers {
        writeln!(rendered, "#[derive(Debug)]").unwrap();
        writeln!(rendered, "pub struct {}<'a> {{", helper.type_name).unwrap();
        writeln!(rendered, "    parent: &'a mut {parent_type},").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "impl<'a> core::ops::Deref for {}<'a> {{",
            helper.type_name
        )
        .unwrap();
        writeln!(rendered, "    type Target = {parent_type};").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "    fn deref(&self) -> &Self::Target {{").unwrap();
        writeln!(rendered, "        self.parent").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "impl<'a> core::ops::DerefMut for {}<'a> {{",
            helper.type_name
        )
        .unwrap();
        writeln!(
            rendered,
            "    fn deref_mut(&mut self) -> &mut Self::Target {{"
        )
        .unwrap();
        writeln!(rendered, "        self.parent").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "impl<'a> {}<'a> {{", helper.type_name).unwrap();
        for method in &helper.methods {
            if !method.docs.is_empty() {
                rendered.push_str(&method.docs);
            }
            rendered.push_str(&method.signature);
            rendered.push('\n');
            if method.nested_builder_target_output_path.is_some() && method.args.len() == 1 {
                let nested = &method.args[0];
                writeln!(rendered, "        let nested_binding = {nested}.binding();").unwrap();
                writeln!(
                    rendered,
                    "        if self.parent.binding.category != nested_binding.category"
                )
                .unwrap();
                writeln!(
                    rendered,
                    "            || self.parent.binding.ref_edition != Some(nested_binding.edition)"
                )
                .unwrap();
                writeln!(rendered, "        {{").unwrap();
                writeln!(
                    rendered,
                    "            return Err(TypedEncodeError::NestedBindingMismatch);"
                )
                .unwrap();
                writeln!(rendered, "        }}").unwrap();
                writeln!(
                    rendered,
                    "        self.parent.inner.{}().{}({nested}.into_inner())?;",
                    helper.entry_method, method.name
                )
                .unwrap();
            } else {
                let args = method.args.join(", ");
                writeln!(
                    rendered,
                    "        self.parent.inner.{}().{}({args})?;",
                    helper.entry_method, method.name
                )
                .unwrap();
            }
            writeln!(rendered, "        Ok(self)").unwrap();
            writeln!(rendered, "    }}").unwrap();
            writeln!(rendered).unwrap();
        }
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
    }
}

fn typed_binding_type(profile: InternalProfile) -> &'static str {
    match profile {
        InternalProfile::Cat => "crate::typed::Binding",
        InternalProfile::Ref => "crate::typed::RefBinding",
    }
}

fn typed_module_output_path(meta: &TypedModuleReexportMeta<'_>) -> String {
    format!(
        "typed/cat{:03}/{}/v{}_{}{}",
        meta.category,
        meta.profile.as_str(),
        meta.edition_major,
        meta.edition_minor,
        "/mod.rs"
    )
}

fn render_typed_binding_const(rendered: &mut String, meta: &TypedModuleReexportMeta<'_>) {
    let binding_type = typed_binding_type(meta.profile);
    writeln!(
        rendered,
        "pub const BINDING: {binding_type} = {binding_type}::cat({}, {}, {});",
        meta.category, meta.edition_major, meta.edition_minor
    )
    .unwrap();
    writeln!(rendered).unwrap();
}

fn render_typed_safe_module(
    rendered: &mut String,
    meta: &TypedModuleReexportMeta<'_>,
    exported_symbols: &BTreeSet<String>,
    parts: TypedSafeModuleParts<'_>,
) {
    let binding_type = typed_binding_type(meta.profile);

    render_typed_binding_const(rendered, meta);

    if exported_symbols.contains("TypedRecord") {
        writeln!(rendered, "#[derive(Debug, Clone, PartialEq, Eq)]").unwrap();
        writeln!(rendered, "pub struct TypedRecord {{").unwrap();
        writeln!(rendered, "    binding: {binding_type},").unwrap();
        writeln!(rendered, "    inner: spec::TypedRecord,").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "impl TypedRecord {{").unwrap();
        writeln!(
            rendered,
            "    pub fn from_raw_with_binding(binding: {binding_type}, slots: spec::OwnedRawRecordSlots) -> Self {{"
        )
        .unwrap();
        writeln!(
            rendered,
            "        Self::from_parts(binding, spec::TypedRecord::from_raw(slots))"
        )
        .unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub(crate) const fn from_parts(binding: {binding_type}, inner: spec::TypedRecord) -> Self {{"
        )
        .unwrap();
        writeln!(rendered, "        Self {{ binding, inner }}").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub const fn binding(&self) -> {binding_type} {{"
        )
        .unwrap();
        writeln!(rendered, "        self.binding").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub fn as_raw(&self) -> &spec::OwnedRawRecordSlots {{"
        )
        .unwrap();
        writeln!(rendered, "        self.inner.as_raw()").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub fn as_raw_mut(&mut self) -> &mut spec::OwnedRawRecordSlots {{"
        )
        .unwrap();
        writeln!(rendered, "        self.inner.as_raw_mut()").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub fn into_raw(self) -> spec::OwnedRawRecordSlots {{"
        )
        .unwrap();
        writeln!(rendered, "        self.inner.into_raw()").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub fn as_ref(&self) -> TypedRecordRef<'_> {{"
        )
        .unwrap();
        writeln!(
            rendered,
            "        TypedRecordRef::from_provider(self.binding, self)"
        )
        .unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub fn raw_item(&self, frn: u16) -> Option<&[u8]> {{"
        )
        .unwrap();
        writeln!(rendered, "        self.inner.raw_item(frn)").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        for extra_impl in &parts.safe_module_spec.typed_record_extra_impls {
            rendered.push_str(extra_impl);
            rendered.push('\n');
        }
        writeln!(rendered, "impl core::ops::Deref for TypedRecord {{").unwrap();
        writeln!(rendered, "    type Target = spec::TypedRecord;").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "    fn deref(&self) -> &Self::Target {{").unwrap();
        writeln!(rendered, "        &self.inner").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "impl core::ops::DerefMut for TypedRecord {{").unwrap();
        writeln!(
            rendered,
            "    fn deref_mut(&mut self) -> &mut Self::Target {{"
        )
        .unwrap();
        writeln!(rendered, "        &mut self.inner").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "impl crate::typed::TypedRecordProvider for TypedRecord {{"
        )
        .unwrap();
        writeln!(
            rendered,
            "    fn raw_item(&self, frn: u16) -> Option<&[u8]> {{"
        )
        .unwrap();
        writeln!(rendered, "        self.raw_item(frn)").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "impl crate::typed::TypedRecordProvider for &TypedRecord {{"
        )
        .unwrap();
        writeln!(
            rendered,
            "    fn raw_item(&self, frn: u16) -> Option<&[u8]> {{"
        )
        .unwrap();
        writeln!(rendered, "        (*self).raw_item(frn)").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
    }

    if exported_symbols.contains("TypedRecordBuilder") {
        writeln!(rendered, "#[derive(Debug, Clone)]").unwrap();
        writeln!(rendered, "pub struct TypedRecordBuilder {{").unwrap();
        writeln!(rendered, "    binding: {binding_type},").unwrap();
        writeln!(rendered, "    inner: spec::TypedRecordBuilder,").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "impl Default for TypedRecordBuilder {{").unwrap();
        writeln!(rendered, "    fn default() -> Self {{").unwrap();
        writeln!(rendered, "        Self::new()").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "impl TypedRecordBuilder {{").unwrap();
        writeln!(
            rendered,
            "    pub const SLOT_COUNT: usize = spec::TypedRecordBuilder::SLOT_COUNT;"
        )
        .unwrap();
        writeln!(rendered, "    pub const fn slot_count() -> usize {{").unwrap();
        writeln!(rendered, "        Self::SLOT_COUNT").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "    pub fn new() -> Self {{").unwrap();
        writeln!(rendered, "        Self::with_binding(BINDING)").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub fn with_binding(binding: {binding_type}) -> Self {{"
        )
        .unwrap();
        writeln!(
            rendered,
            "        Self {{ binding, inner: spec::TypedRecordBuilder::new() }}"
        )
        .unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub const fn binding(&self) -> {binding_type} {{"
        )
        .unwrap();
        writeln!(rendered, "        self.binding").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        if parts.needs_builder_into_inner {
            writeln!(
                rendered,
                "    pub(crate) fn into_inner(self) -> spec::TypedRecordBuilder {{"
            )
            .unwrap();
            writeln!(rendered, "        self.inner").unwrap();
            writeln!(rendered, "    }}").unwrap();
            writeln!(rendered).unwrap();
        }
        writeln!(rendered, "    pub fn build(self) -> TypedRecord {{").unwrap();
        writeln!(
            rendered,
            "        TypedRecord::from_parts(self.binding, self.inner.build())"
        )
        .unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        if let Some(entry_impl) = parts
            .safe_module_spec
            .typed_record_builder_entry_impl
            .as_deref()
        {
            rendered.push_str(entry_impl);
            rendered.push('\n');
        }
        writeln!(rendered, "impl core::ops::Deref for TypedRecordBuilder {{").unwrap();
        writeln!(rendered, "    type Target = spec::TypedRecordBuilder;").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "    fn deref(&self) -> &Self::Target {{").unwrap();
        writeln!(rendered, "        &self.inner").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "impl core::ops::DerefMut for TypedRecordBuilder {{"
        )
        .unwrap();
        writeln!(
            rendered,
            "    fn deref_mut(&mut self) -> &mut Self::Target {{"
        )
        .unwrap();
        writeln!(rendered, "        &mut self.inner").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        render_wrapped_typed_helpers(
            rendered,
            &parts.safe_module_spec.typed_record_builder_helpers,
            "TypedRecordBuilder",
        );
        render_wrapped_typed_helpers(
            rendered,
            &parts.safe_module_spec.typed_record_editor_helpers,
            "TypedRecord",
        );
    }

    if exported_symbols.contains("TypedRecordRef") {
        writeln!(rendered, "#[derive(Clone, Copy)]").unwrap();
        writeln!(rendered, "pub struct TypedRecordRef<'a> {{").unwrap();
        writeln!(rendered, "    binding: {binding_type},").unwrap();
        writeln!(rendered, "    inner: spec::TypedRecordRef<'a>,").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "impl<'a> TypedRecordRef<'a> {{").unwrap();
        writeln!(
            rendered,
            "    pub const fn new(binding: {binding_type}, frn_to_raw_item: &'a [Option<&'a [u8]>]) -> Self {{"
        )
        .unwrap();
        writeln!(
            rendered,
            "        Self {{ binding, inner: spec::TypedRecordRef::new(frn_to_raw_item) }}"
        )
        .unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub const fn from_provider(binding: {binding_type}, raw_provider: &'a dyn crate::typed::TypedRecordProvider) -> Self {{"
        )
        .unwrap();
        writeln!(
            rendered,
            "        Self {{ binding, inner: spec::TypedRecordRef::from_provider(raw_provider) }}"
        )
        .unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub const fn binding(&self) -> {binding_type} {{"
        )
        .unwrap();
        writeln!(rendered, "        self.binding").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "    pub fn raw_item(&self, frn: u16) -> Option<&'a [u8]> {{"
        )
        .unwrap();
        writeln!(rendered, "        self.inner.raw_item(frn)").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
        writeln!(
            rendered,
            "impl<'a> core::ops::Deref for TypedRecordRef<'a> {{"
        )
        .unwrap();
        writeln!(rendered, "    type Target = spec::TypedRecordRef<'a>;").unwrap();
        writeln!(rendered).unwrap();
        writeln!(rendered, "    fn deref(&self) -> &Self::Target {{").unwrap();
        writeln!(rendered, "        &self.inner").unwrap();
        writeln!(rendered, "    }}").unwrap();
        writeln!(rendered, "}}").unwrap();
        writeln!(rendered).unwrap();
    }

    let reexport_symbols = exported_symbols
        .iter()
        .filter(|symbol| {
            !matches!(
                symbol.as_str(),
                "BINDING"
                    | "semantic_frn"
                    | "TypedRecord"
                    | "TypedRecordBuilder"
                    | "TypedRecordRef"
            ) && !parts
                .safe_module_spec
                .typed_record_builder_helpers
                .iter()
                .any(|helper| helper.type_name == symbol.as_str())
                && !parts
                    .safe_module_spec
                    .typed_record_editor_helpers
                    .iter()
                    .any(|helper| helper.type_name == symbol.as_str())
        })
        .collect::<Vec<_>>();
    if !reexport_symbols.is_empty() {
        rendered.push('\n');
        rendered.push_str("pub use spec::{\n");
        for symbol in reexport_symbols {
            rendered.push_str("    ");
            rendered.push_str(symbol.as_str());
            rendered.push_str(",\n");
        }
        rendered.push_str("};\n");
    }
    if exported_symbols.contains("semantic_frn") {
        rendered.push('\n');
        rendered.push_str("#[doc(hidden)]\n");
        rendered.push_str("pub use spec::semantic_frn;\n");
    }
}

fn render_typed_primary_module(
    meta: &TypedModuleReexportMeta<'_>,
    item_doc_macros: &str,
    raw_rendered: &str,
    exported_symbols: &BTreeSet<String>,
    parts: TypedSafeModuleParts<'_>,
) -> String {
    let (_, spec_rendered) = split_typed_item_doc_macros(raw_rendered);
    let mut rendered = String::new();
    rendered.push_str("// @generated by rusterix-codegen; DO NOT EDIT.\n");
    rendered.push_str(&format!("// source: {}\n", meta.spec_path));
    rendered.push_str(item_doc_macros);
    rendered.push_str("pub mod spec {\n");
    for line in spec_rendered.lines() {
        rendered.push_str("    ");
        rendered.push_str(line);
        rendered.push('\n');
    }
    rendered.push_str("}\n\n");
    render_typed_safe_module(&mut rendered, meta, exported_symbols, parts);
    rendered
}

fn render_typed_reexport_module(
    meta: &TypedModuleReexportMeta<'_>,
    exported_symbols: &BTreeSet<String>,
    item_doc_macros: &str,
    parts: TypedSafeModuleParts<'_>,
) -> String {
    let mut rendered = String::new();
    rendered.push_str("// @generated by rusterix-codegen; DO NOT EDIT.\n");
    rendered.push_str(&format!("// source: {}\n", meta.spec_path));
    rendered.push_str(&format!(
        "// deduped alias of typed module v{}_{}.\n",
        meta.canonical_major, meta.canonical_minor
    ));
    rendered.push_str(item_doc_macros);
    rendered.push_str("pub mod spec {\n");
    rendered.push_str(&format!(
        "    pub use super::super::v{}_{}::spec::*;\n",
        meta.canonical_major, meta.canonical_minor
    ));
    rendered.push_str("}\n\n");
    render_typed_safe_module(&mut rendered, meta, exported_symbols, parts);
    rendered
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typed_safe_surface::TypedBuilderHelperMethodSpec;

    fn helper_method(
        docs: &str,
        signature: &str,
        name: &str,
        args: &[&str],
        nested_builder_target_output_path: Option<&str>,
    ) -> TypedBuilderHelperMethodSpec {
        TypedBuilderHelperMethodSpec {
            docs: docs.to_string(),
            signature: signature.to_string(),
            name: name.to_string(),
            args: args.iter().map(|arg| (*arg).to_string()).collect(),
            nested_builder_target_output_path: nested_builder_target_output_path
                .map(str::to_string),
        }
    }

    fn helper_spec(
        type_name: &str,
        entry_method: &str,
        methods: Vec<TypedBuilderHelperMethodSpec>,
    ) -> TypedBuilderHelperSpec {
        TypedBuilderHelperSpec {
            type_name: type_name.to_string(),
            entry_method: entry_method.to_string(),
            methods,
        }
    }

    fn typed_safe_spec_for_i010() -> TypedSafeModuleSpec {
        TypedSafeModuleSpec {
            typed_record_extra_impls: vec![
                r#"impl TypedRecord {
#[doc = "Data Source Identifier"]
#[doc = ""]
pub fn i010(&self) -> Option<I010Ref<'_>> {
    self.as_ref().i010()
}
}
"#
                .to_string(),
                r#"impl TypedRecord {
#[doc = "Data Source Identifier"]
#[doc = ""]
pub fn i010_mut(&mut self) -> I010Editor<'_> {
    I010Editor { parent: self }
}
}
"#
                .to_string(),
            ],
            typed_record_builder_entry_impl: Some(
                r#"impl TypedRecordBuilder {
#[doc = "Data Source Identifier"]
#[doc = ""]
pub fn i010(&mut self) -> I010Builder<'_> {
    I010Builder { parent: self }
}

#[doc = "Semantic alias for [`Self::i010`]."]
pub fn data_source_identifier(&mut self) -> I010Builder<'_> {
    self.i010()
}
}
"#
                .to_string(),
            ),
            typed_record_builder_helpers: vec![helper_spec(
                "I010Builder",
                "i010",
                vec![helper_method(
                    "",
                    "    pub fn set_sac(&mut self, value: u8) -> Result<&mut Self, TypedEncodeError> {",
                    "set_sac",
                    &["value"],
                    None,
                )],
            )],
            typed_record_editor_helpers: vec![helper_spec(
                "I010Editor",
                "i010_mut",
                vec![helper_method(
                    "",
                    "    pub fn set_sac(&mut self, value: u8) -> Result<&mut Self, TypedEncodeError> {",
                    "set_sac",
                    &["value"],
                    None,
                )],
            )],
        }
    }

    fn typed_safe_spec_for_nested_re_builder() -> TypedSafeModuleSpec {
        TypedSafeModuleSpec {
            typed_record_extra_impls: Vec::new(),
            typed_record_builder_entry_impl: Some(
                r#"impl TypedRecordBuilder {
pub fn re(&mut self) -> ReBuilder<'_> {
    ReBuilder { parent: self }
}
}
"#
                .to_string(),
            ),
            typed_record_builder_helpers: vec![helper_spec(
                "ReBuilder",
                "re",
                vec![helper_method(
                    "",
                    "    pub fn set_nested(&mut self, nested: crate::typed::cat048::r#ref::v1_13::TypedRecordBuilder) -> Result<&mut Self, TypedEncodeError> {",
                    "set_nested",
                    &["nested"],
                    Some("typed/cat048/ref/v1_13/mod.rs"),
                )],
            )],
            typed_record_editor_helpers: Vec::new(),
        }
    }

    #[test]
    fn normalize_module_for_dedupe_ignores_source_and_metadata_constants() {
        let module_a = r#"// @generated by rusterix-codegen; DO NOT EDIT.
// source: specs/cat048-cat-1.31.ast.json
pub const SPEC_PATH: &str = "specs/cat048-cat-1.31.ast.json";
pub const SPEC_EDITION_MINOR: u8 = 31;
pub const SCHEMA_EPOCH: &str = "asterix-basic-v1";
pub const ITEM_FRN: &[u16] = &[1, 2];
pub fn decode_variable_item_boundary() {}
"#;
        let module_b = r#"// @generated by rusterix-codegen; DO NOT EDIT.
// source: specs/cat048-cat-1.32.ast.json
pub const SPEC_PATH: &str = "specs/cat048-cat-1.32.ast.json";
pub const SPEC_EDITION_MINOR: u8 = 32;
pub const SCHEMA_EPOCH: &str = "asterix-basic-v1";
pub const ITEM_FRN: &[u16] = &[1, 2];
pub fn decode_variable_item_boundary() {}
"#;

        assert_eq!(
            normalize_module_for_dedupe(module_a),
            normalize_module_for_dedupe(module_b)
        );
    }

    #[test]
    fn collect_module_public_symbols_excludes_metadata_constants() {
        let module = r#"pub const SPEC_PATH: &str = "specs/cat048-cat-1.32.ast.json";
pub const SPEC_CATEGORY: u8 = 48;
pub const ITEM_FRN: &[u16] = &[1, 2];
pub fn decode_variable_item_boundary() {}
"#;
        let symbols = collect_module_public_symbols(module);
        assert!(symbols.contains("ITEM_FRN"));
        assert!(symbols.contains("decode_variable_item_boundary"));
        assert!(!symbols.contains("SPEC_PATH"));
        assert!(!symbols.contains("SPEC_CATEGORY"));
    }

    #[test]
    fn render_module_reexport_module_keeps_metadata_constants_local() {
        let exported_symbols = BTreeSet::from([
            "ITEM_FRN".to_string(),
            "decode_variable_item_boundary".to_string(),
        ]);
        let meta = ModuleReexportMeta {
            spec_path: "specs/cat048-cat-1.32.ast.json",
            schema_epoch: crate::CAT_SCHEMA_EPOCH,
            category: 48,
            profile: InternalProfile::Cat,
            edition_major: 1,
            edition_minor: 32,
            canonical_major: 1,
            canonical_minor: 31,
        };
        let rendered = render_module_reexport_module(&meta, &exported_symbols);
        assert!(rendered.contains("pub const SPEC_EDITION_MINOR: u8 = 32;"));
        assert!(rendered.contains("pub const SPEC_PROFILE: &str = \"cat\";"));
        assert!(rendered.contains("pub use super::v1_31::{"));
        assert!(rendered.contains("ITEM_FRN,"));
        assert!(rendered.contains("decode_variable_item_boundary,"));
        assert!(!rendered.contains("SPEC_PATH,"));
    }

    #[test]
    fn dedupe_modules_reexport_strips_function_generics() {
        let canonical_rendered = r#"// @generated by rusterix-codegen; DO NOT EDIT.
// source: specs/cat048-cat-1.31.ast.json
pub const SPEC_PATH: &str = "specs/cat048-cat-1.31.ast.json";
pub const SPEC_CATEGORY: u8 = 48;
pub const SPEC_EDITION_MAJOR: u8 = 1;
pub const SPEC_EDITION_MINOR: u8 = 31;
pub const SPEC_PROFILE: &str = "cat";
pub const SCHEMA_EPOCH: &str = "asterix-basic-v1";
pub fn selector_project_bits<'a>(selector_idx: u16, frn_to_raw_item: &'a [Option<&'a [u8]>]) -> Option<&'a [u8]> {
    let _ = selector_idx;
    let _ = frn_to_raw_item;
    None
}
"#
        .to_string();
        let duplicate_rendered = canonical_rendered.replace(
            "specs/cat048-cat-1.31.ast.json",
            "specs/cat048-cat-1.32.ast.json",
        );
        let duplicate_rendered = duplicate_rendered.replace(
            "pub const SPEC_EDITION_MINOR: u8 = 31;",
            "pub const SPEC_EDITION_MINOR: u8 = 32;",
        );

        let outputs = dedupe_modules(vec![
            RenderedModule {
                category: 48,
                profile: InternalProfile::Cat,
                edition_major: 1,
                edition_minor: 31,
                spec_path: "specs/cat048-cat-1.31.ast.json".to_string(),
                schema_epoch: crate::CAT_SCHEMA_EPOCH.to_string(),
                output_path: "cat048/cat/v1_31/mod.rs".to_string(),
                rendered: canonical_rendered,
            },
            RenderedModule {
                category: 48,
                profile: InternalProfile::Cat,
                edition_major: 1,
                edition_minor: 32,
                spec_path: "specs/cat048-cat-1.32.ast.json".to_string(),
                schema_epoch: crate::CAT_SCHEMA_EPOCH.to_string(),
                output_path: "cat048/cat/v1_32/mod.rs".to_string(),
                rendered: duplicate_rendered,
            },
        ]);

        let deduped_render = outputs
            .into_iter()
            .find(|(path, _)| path == "cat048/cat/v1_32/mod.rs")
            .expect("deduped module output")
            .1;
        assert!(deduped_render.contains("selector_project_bits,"));
        assert!(!deduped_render.contains("selector_project_bits<'a>,"));
    }

    #[test]
    fn dedupe_typed_modules_reexport_keeps_local_binding_constant() {
        let canonical_rendered = r#"// @generated by rusterix-codegen; DO NOT EDIT.
// source: specs/cat048-1.0.definition.json
#[doc(hidden)]
macro_rules! __typed_item_doc_0 {
    ($($item:tt)*) => {
        #[doc = "Data Source Identifier"]
        #[doc = ""]
        $($item)*
    };
}
pub use crate::shared::typed::{FieldBitsRef, OwnedRawRecordSlots, TypedEncodeError};
pub const BINDING: crate::typed::Binding = crate::typed::Binding::cat(48, 1, 0);
pub struct TypedRecord {
    slots: OwnedRawRecordSlots,
}
impl TypedRecord {
    pub fn from_raw(slots: OwnedRawRecordSlots) -> Self {
        Self { slots }
    }
    pub fn as_raw(&self) -> &OwnedRawRecordSlots {
        &self.slots
    }
    pub fn as_raw_mut(&mut self) -> &mut OwnedRawRecordSlots {
        &mut self.slots
    }
    pub fn into_raw(self) -> OwnedRawRecordSlots {
        self.slots
    }
    pub fn as_ref(&self) -> TypedRecordRef<'_> {
        TypedRecordRef::from_provider(self)
    }
    pub fn raw_item(&self, frn: u16) -> Option<&[u8]> {
        let _ = frn;
        None
    }
}
pub struct TypedRecordBuilder {}
impl TypedRecordBuilder {
    pub const SLOT_COUNT: usize = 1;
    pub const fn slot_count() -> usize {
        Self::SLOT_COUNT
    }
    pub fn new() -> Self {
        Self {}
    }
    pub fn build(self) -> TypedRecord {
        TypedRecord::from_raw(OwnedRawRecordSlots::default())
    }
    __typed_item_doc_0! {
        pub fn i010(&mut self) -> I010Builder<'_> {
            I010Builder { parent: self }
        }
    }
    #[doc = "Semantic alias for [`Self::i010`]."]
    pub fn data_source_identifier(&mut self) -> I010Builder<'_> {
        self.i010()
    }
}
pub struct I010Builder<'a> {
    parent: &'a mut TypedRecordBuilder,
}
impl<'a> core::ops::Deref for I010Builder<'a> {
    type Target = TypedRecordBuilder;
    fn deref(&self) -> &Self::Target {
        self.parent
    }
}
impl<'a> core::ops::DerefMut for I010Builder<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.parent
    }
}
impl<'a> I010Builder<'a> {
    pub fn set_sac(&mut self, value: u8) -> Result<&mut Self, TypedEncodeError> {
        let _ = value;
        Ok(self)
    }
}
pub struct TypedRecordRef<'a> {
    raw: &'a [u8],
}
impl TypedRecord {
    __typed_item_doc_0! {
        pub fn i010(&self) -> Option<I010Ref<'_>> {
            self.as_ref().i010()
        }
    }
}
impl TypedRecord {
    __typed_item_doc_0! {
        pub fn i010_mut(&mut self) -> I010Editor<'_> {
            I010Editor { parent: self }
        }
    }
}
pub struct I010Ref<'a> {
    raw: &'a [u8],
}
pub struct I010Editor<'a> {
    parent: &'a mut TypedRecord,
}
impl<'a> core::ops::Deref for I010Editor<'a> {
    type Target = TypedRecord;
    fn deref(&self) -> &Self::Target {
        self.parent
    }
}
impl<'a> core::ops::DerefMut for I010Editor<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.parent
    }
}
impl<'a> I010Editor<'a> {
    pub fn set_sac(&mut self, value: u8) -> Result<&mut Self, TypedEncodeError> {
        let _ = value;
        Ok(self)
    }
}
pub mod semantic_frn {}
"#
        .to_string();
        let duplicate_rendered = canonical_rendered
            .replace(
                "specs/cat048-1.0.definition.json",
                "specs/cat048-1.1.definition.json",
            )
            .replace("(48, 1, 0)", "(48, 1, 1)");

        let outputs = dedupe_typed_modules(vec![
            RenderedTypedModule {
                category: 48,
                profile: InternalProfile::Cat,
                edition_major: 1,
                edition_minor: 0,
                spec_path: "specs/cat048-1.0.definition.json".to_string(),
                output_path: "typed/cat048/cat/v1_0/mod.rs".to_string(),
                rendered: canonical_rendered,
                safe_module_spec: typed_safe_spec_for_i010(),
            },
            RenderedTypedModule {
                category: 48,
                profile: InternalProfile::Cat,
                edition_major: 1,
                edition_minor: 1,
                spec_path: "specs/cat048-1.1.definition.json".to_string(),
                output_path: "typed/cat048/cat/v1_1/mod.rs".to_string(),
                rendered: duplicate_rendered,
                safe_module_spec: typed_safe_spec_for_i010(),
            },
        ]);

        let deduped_render = outputs
            .into_iter()
            .find(|(path, _)| path == "typed/cat048/cat/v1_1/mod.rs")
            .expect("deduped typed module output")
            .1;
        assert!(deduped_render.contains(
            "pub const BINDING: crate::typed::Binding = crate::typed::Binding::cat(48, 1, 1);"
        ));
        assert!(deduped_render.contains("pub mod spec {"));
        assert!(deduped_render.contains("pub use super::super::v1_0::spec::*;"));
        assert!(deduped_render.contains("pub struct TypedRecord {"));
        assert!(deduped_render.contains("binding: crate::typed::Binding,"));
        assert!(deduped_render.contains("inner: spec::TypedRecord,"));
        assert!(deduped_render.contains("pub fn as_ref(&self) -> TypedRecordRef<'_> {"));
        assert!(deduped_render.contains("#[doc = \"Data Source Identifier\"]"));
        assert!(deduped_render.contains("pub fn i010(&self) -> Option<I010Ref<'_>> {"));
        assert!(deduped_render.contains("self.as_ref().i010()"));
        assert!(deduped_render.contains("pub fn i010_mut(&mut self) -> I010Editor<'_> {"));
        assert!(deduped_render.contains("pub struct I010Editor<'a> {"));
        assert!(deduped_render.contains("self.parent.inner.i010_mut().set_sac(value)?;"));
        assert!(deduped_render.contains("impl core::ops::Deref for TypedRecord {"));
        assert!(deduped_render.contains("pub struct TypedRecordBuilder {"));
        assert!(deduped_render.contains("inner: spec::TypedRecordBuilder,"));
        assert!(!deduped_render.contains("#[allow(dead_code)]"));
        assert!(!deduped_render.contains("pub(crate) fn into_inner(self) -> spec::TypedRecord {"));
        assert!(
            !deduped_render
                .contains("pub(crate) fn into_inner(self) -> spec::TypedRecordBuilder {")
        );
        assert!(deduped_render.contains("pub fn build(self) -> TypedRecord {"));
        assert!(deduped_render.contains("pub fn i010(&mut self) -> I010Builder<'_> {"));
        assert!(deduped_render.contains("pub struct I010Builder<'a> {"));
        assert!(deduped_render.contains("self.parent.inner.i010().set_sac(value)?;"));
        assert!(deduped_render.contains("pub use spec::{"));
        assert!(!deduped_render.contains("    TypedRecord,\n"));
        assert!(!deduped_render.contains("    TypedRecordBuilder,\n"));
        assert!(!deduped_render.contains("    TypedRecordRef,\n"));
        assert!(!deduped_render.contains("    I010Builder,\n"));
        assert!(!deduped_render.contains("    I010Editor,\n"));
        assert!(!deduped_render.contains("__typed_item_doc_0!"));
        assert!(!deduped_render.contains("BINDING,"));
        assert!(deduped_render.contains("pub use spec::semantic_frn;"));
        assert!(deduped_render.contains("impl core::ops::Deref for TypedRecordBuilder {"));
    }

    #[test]
    fn render_typed_primary_module_hoists_item_doc_macros_for_outer_wrappers() {
        let raw_rendered = r#"// @generated by rusterix-codegen; DO NOT EDIT.
// source: specs/cat048-1.0.definition.json
#[doc(hidden)]
macro_rules! __typed_item_doc_0 {
    ($($item:tt)*) => {
        #[doc = "Data Source Identifier"]
        #[doc = ""]
        #[doc = "Definition: Identification of the radar station from which the data is received."]
        #[doc = ""]
        $($item)*
    };
}
pub use crate::shared::typed::{FieldBitsRef, OwnedRawRecordSlots, TypedEncodeError};
pub const BINDING: crate::typed::Binding = crate::typed::Binding::cat(48, 1, 0);
pub struct TypedRecord {
    slots: OwnedRawRecordSlots,
}
impl TypedRecord {
    pub fn from_raw(slots: OwnedRawRecordSlots) -> Self {
        Self { slots }
    }
    pub fn as_ref(&self) -> TypedRecordRef<'_> {
        TypedRecordRef::from_provider(self)
    }
    pub fn raw_item(&self, frn: u16) -> Option<&[u8]> {
        let _ = frn;
        None
    }
}
pub struct TypedRecordBuilder {}
impl TypedRecordBuilder {
    pub const SLOT_COUNT: usize = 1;
    pub const fn slot_count() -> usize {
        Self::SLOT_COUNT
    }
    pub fn new() -> Self {
        Self {}
    }
    pub fn build(self) -> TypedRecord {
        TypedRecord::from_raw(OwnedRawRecordSlots::default())
    }
    __typed_item_doc_0! {
        #[doc = "Semantic builder for [`Self::i010`]. Preferred in normal typed application code. Use `i010()` when working directly from ASTERIX spec item identifiers."]
        #[doc(alias = "i010")]
        pub fn data_source_identifier(&mut self) -> I010Builder<'_> {
            self.i010()
        }
    }
}
pub struct TypedRecordRef<'a> {
    raw: &'a [u8],
}
pub struct I010Ref<'a> {
    raw: &'a [u8],
}
pub struct I010Builder<'a> {
    parent: &'a mut TypedRecordBuilder,
}
pub mod semantic_frn {}
"#;
        let exported_symbols = collect_typed_module_public_symbols(raw_rendered);
        let item_doc_macros = split_typed_item_doc_macros(raw_rendered).0;
        let meta = TypedModuleReexportMeta {
            spec_path: "specs/cat048-1.0.definition.json",
            category: 48,
            profile: InternalProfile::Cat,
            edition_major: 1,
            edition_minor: 0,
            canonical_major: 1,
            canonical_minor: 0,
        };
        let safe_module_spec = TypedSafeModuleSpec {
            typed_record_extra_impls: vec![r#"impl TypedRecord {
    __typed_item_doc_0! {
        #[doc = "Semantic accessor for [`Self::i010`]. Preferred in normal typed application code. Use `i010()` when working directly from ASTERIX spec item identifiers."]
        #[doc(alias = "i010")]
        pub fn data_source_identifier(&self) -> Option<I010Ref<'_>> {
            self.i010()
        }
    }
}
"#
            .to_string()],
            typed_record_builder_entry_impl: Some(
                r#"impl TypedRecordBuilder {
    __typed_item_doc_0! {
        #[doc = "Semantic builder for [`Self::i010`]. Preferred in normal typed application code. Use `i010()` when working directly from ASTERIX spec item identifiers."]
        #[doc(alias = "i010")]
        pub fn data_source_identifier(&mut self) -> I010Builder<'_> {
            self.i010()
        }
    }
}
"#
                .to_string(),
            ),
            typed_record_builder_helpers: Vec::new(),
            typed_record_editor_helpers: Vec::new(),
        };

        let rendered = render_typed_primary_module(
            &meta,
            item_doc_macros.as_str(),
            raw_rendered,
            &exported_symbols,
            TypedSafeModuleParts {
                safe_module_spec: &safe_module_spec,
                needs_builder_into_inner: false,
            },
        );

        let macro_pos = rendered
            .find("#[doc(hidden)]\nmacro_rules! __typed_item_doc_0")
            .expect("root item doc macro");
        let spec_pos = rendered.find("pub mod spec {\n").expect("spec module");
        assert!(macro_pos < spec_pos);
        assert!(
            !rendered.contains(
                "pub mod spec {\n    #[doc(hidden)]\n    macro_rules! __typed_item_doc_0"
            )
        );
        assert!(rendered.contains(
            "impl TypedRecordBuilder {\n    __typed_item_doc_0! {\n        #[doc = \"Semantic builder for [`Self::i010`]. Preferred in normal typed application code. Use `i010()` when working directly from ASTERIX spec item identifiers.\"]"
        ));
        assert!(rendered.contains(
            "impl TypedRecord {\n    __typed_item_doc_0! {\n        #[doc = \"Semantic accessor for [`Self::i010`]. Preferred in normal typed application code. Use `i010()` when working directly from ASTERIX spec item identifiers.\"]"
        ));
    }

    #[test]
    fn deduped_typed_nested_handoff_wraps_safe_surface_and_keeps_spec_escape_hatch() {
        let canonical_rendered = r#"// @generated by rusterix-codegen; DO NOT EDIT.
// source: specs/cat048-1.0.definition.json
pub use crate::shared::typed::{OwnedRawRecordSlots, TypedEncodeError};
pub const BINDING: crate::typed::Binding = crate::typed::Binding::cat(48, 1, 0);
pub struct TypedRecord {
    slots: OwnedRawRecordSlots,
}
impl TypedRecord {
    pub fn from_raw(slots: OwnedRawRecordSlots) -> Self {
        Self { slots }
    }
}
pub struct TypedRecordBuilder {}
impl TypedRecordBuilder {
    pub const SLOT_COUNT: usize = 1;
    pub const fn slot_count() -> usize {
        Self::SLOT_COUNT
    }
    pub fn new() -> Self {
        Self {}
    }
    pub fn build(self) -> TypedRecord {
        TypedRecord::from_raw(OwnedRawRecordSlots::default())
    }
    pub fn re(&mut self) -> ReBuilder<'_> {
        ReBuilder { parent: self }
    }
}
pub struct ReBuilder<'a> {
    parent: &'a mut TypedRecordBuilder,
}
impl<'a> core::ops::Deref for ReBuilder<'a> {
    type Target = TypedRecordBuilder;
    fn deref(&self) -> &Self::Target {
        self.parent
    }
}
impl<'a> core::ops::DerefMut for ReBuilder<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.parent
    }
}
impl<'a> ReBuilder<'a> {
    pub fn set_nested(&mut self, nested: crate::typed::cat048::r#ref::v1_13::spec::TypedRecordBuilder) -> Result<&mut Self, TypedEncodeError> {
        self.parent.re().set_nested(nested)?;
        Ok(self)
    }
}
pub struct TypedRecordRef<'a> {
    raw: &'a [u8],
}
pub mod semantic_frn {}
"#
        .to_string();
        let duplicate_rendered = canonical_rendered
            .replace(
                "specs/cat048-1.0.definition.json",
                "specs/cat048-1.1.definition.json",
            )
            .replace("(48, 1, 0)", "(48, 1, 1)");

        let outputs = dedupe_typed_modules(vec![
            RenderedTypedModule {
                category: 48,
                profile: InternalProfile::Cat,
                edition_major: 1,
                edition_minor: 0,
                spec_path: "specs/cat048-1.0.definition.json".to_string(),
                output_path: "typed/cat048/cat/v1_0/mod.rs".to_string(),
                rendered: canonical_rendered,
                safe_module_spec: typed_safe_spec_for_nested_re_builder(),
            },
            RenderedTypedModule {
                category: 48,
                profile: InternalProfile::Cat,
                edition_major: 1,
                edition_minor: 1,
                spec_path: "specs/cat048-1.1.definition.json".to_string(),
                output_path: "typed/cat048/cat/v1_1/mod.rs".to_string(),
                rendered: duplicate_rendered,
                safe_module_spec: typed_safe_spec_for_nested_re_builder(),
            },
        ]);

        let deduped_render = outputs
            .into_iter()
            .find(|(path, _)| path == "typed/cat048/cat/v1_1/mod.rs")
            .expect("deduped typed module output")
            .1;
        assert!(deduped_render.contains("pub mod spec {"));
        assert!(deduped_render.contains("pub use super::super::v1_0::spec::*;"));
        assert!(deduped_render.contains("pub struct ReBuilder<'a> {"));
        assert!(deduped_render.contains(
            "pub fn set_nested(&mut self, nested: crate::typed::cat048::r#ref::v1_13::TypedRecordBuilder) -> Result<&mut Self, TypedEncodeError> {"
        ));
        assert!(deduped_render.contains("let nested_binding = nested.binding();"));
        assert!(deduped_render.contains("return Err(TypedEncodeError::NestedBindingMismatch);"));
        assert!(!deduped_render.contains("#[allow(dead_code)]"));
        assert!(!deduped_render.contains("pub(crate) fn into_inner(self) -> spec::TypedRecord {"));
        assert!(
            !deduped_render
                .contains("pub(crate) fn into_inner(self) -> spec::TypedRecordBuilder {")
        );
        assert!(
            deduped_render.contains("self.parent.inner.re().set_nested(nested.into_inner())?;")
        );
        assert!(!deduped_render.contains(
            "pub fn set_nested(&mut self, nested: crate::typed::cat048::r#ref::v1_13::spec::TypedRecordBuilder) -> Result<&mut Self, TypedEncodeError> {"
        ));
    }

    #[test]
    fn nested_target_module_keeps_builder_into_inner_when_referenced() {
        let cat_rendered = r#"// @generated by rusterix-codegen; DO NOT EDIT.
// source: specs/cat048-1.32.definition.json
pub use crate::shared::typed::{OwnedRawRecordSlots, TypedEncodeError};
pub const BINDING: crate::typed::Binding = crate::typed::Binding::cat(48, 1, 32);
pub struct TypedRecord {
    slots: OwnedRawRecordSlots,
}
impl TypedRecord {
    pub fn from_raw(slots: OwnedRawRecordSlots) -> Self {
        Self { slots }
    }
}
pub struct TypedRecordBuilder {}
impl TypedRecordBuilder {
    pub const SLOT_COUNT: usize = 1;
    pub const fn slot_count() -> usize {
        Self::SLOT_COUNT
    }
    pub fn new() -> Self {
        Self {}
    }
    pub fn build(self) -> TypedRecord {
        TypedRecord::from_raw(OwnedRawRecordSlots::default())
    }
    pub fn re(&mut self) -> ReBuilder<'_> {
        ReBuilder { parent: self }
    }
}
pub struct ReBuilder<'a> {
    parent: &'a mut TypedRecordBuilder,
}
impl<'a> core::ops::Deref for ReBuilder<'a> {
    type Target = TypedRecordBuilder;
    fn deref(&self) -> &Self::Target {
        self.parent
    }
}
impl<'a> core::ops::DerefMut for ReBuilder<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.parent
    }
}
impl<'a> ReBuilder<'a> {
    pub fn set_nested(&mut self, nested: crate::typed::cat048::r#ref::v1_13::spec::TypedRecordBuilder) -> Result<&mut Self, TypedEncodeError> {
        self.parent.re().set_nested(nested)?;
        Ok(self)
    }
}
pub struct TypedRecordRef<'a> {
    raw: &'a [u8],
}
pub mod semantic_frn {}
"#
        .to_string();
        let ref_rendered = r#"// @generated by rusterix-codegen; DO NOT EDIT.
// source: specs/cat048-ref-1.13.definition.json
pub use crate::shared::typed::OwnedRawRecordSlots;
pub const BINDING: crate::typed::RefBinding = crate::typed::RefBinding::cat(48, 1, 13);
pub struct TypedRecord {
    slots: OwnedRawRecordSlots,
}
impl TypedRecord {
    pub fn from_raw(slots: OwnedRawRecordSlots) -> Self {
        Self { slots }
    }
}
pub struct TypedRecordBuilder {}
impl TypedRecordBuilder {
    pub const SLOT_COUNT: usize = 1;
    pub const fn slot_count() -> usize {
        Self::SLOT_COUNT
    }
    pub fn new() -> Self {
        Self {}
    }
    pub fn build(self) -> TypedRecord {
        TypedRecord::from_raw(OwnedRawRecordSlots::default())
    }
}
pub struct TypedRecordRef<'a> {
    raw: &'a [u8],
}
pub mod semantic_frn {}
"#
        .to_string();

        let outputs = dedupe_typed_modules(vec![
            RenderedTypedModule {
                category: 48,
                profile: InternalProfile::Cat,
                edition_major: 1,
                edition_minor: 32,
                spec_path: "specs/cat048-1.32.definition.json".to_string(),
                output_path: "typed/cat048/cat/v1_32/mod.rs".to_string(),
                rendered: cat_rendered,
                safe_module_spec: typed_safe_spec_for_nested_re_builder(),
            },
            RenderedTypedModule {
                category: 48,
                profile: InternalProfile::Ref,
                edition_major: 1,
                edition_minor: 13,
                spec_path: "specs/cat048-ref-1.13.definition.json".to_string(),
                output_path: "typed/cat048/ref/v1_13/mod.rs".to_string(),
                rendered: ref_rendered,
                safe_module_spec: TypedSafeModuleSpec::default(),
            },
        ]);

        let ref_render = outputs
            .into_iter()
            .find(|(path, _)| path == "typed/cat048/ref/v1_13/mod.rs")
            .expect("referenced REF typed module output")
            .1;
        assert!(!ref_render.contains("#[allow(dead_code)]"));
        assert!(!ref_render.contains("pub(crate) fn into_inner(self) -> spec::TypedRecord {"));
        assert!(
            ref_render.contains("pub(crate) fn into_inner(self) -> spec::TypedRecordBuilder {")
        );
    }
}
