use super::*;
use crate::render::typed::docs::{
    render_doc_alias_attribute, render_doc_attributes, render_item_doc_wrapper_end,
    render_item_doc_wrapper_start, semantic_item_alias_doc_text, spec_oriented_item_doc_text,
    typed_item_doc_text,
};
use crate::render::typed::fields::{
    build_typed_field_setter_method_specs, render_typed_field_getters, render_typed_field_setters,
};
use crate::render::typed::naming::{
    identifier_with_suffix, typed_item_builder_name, typed_item_element_ref_name,
    typed_item_iter_name, typed_item_ref_name,
};

pub(super) fn render_typed_item_support(
    out: &mut String,
    ctx: &TypedRenderContext<'_>,
    nested_couplings: &[NestedCouplingContractEntry],
    typed_slot_count: usize,
) {
    render_typed_builder(out, ctx, nested_couplings, typed_slot_count);
    render_typed_record_ref(out, ctx);
    render_typed_item_views(out, ctx);
}

fn render_typed_builder(
    out: &mut String,
    ctx: &TypedRenderContext<'_>,
    nested_couplings: &[NestedCouplingContractEntry],
    typed_slot_count: usize,
) {
    render_typed_record_builder_struct(out);
    render_typed_record_builder_impl(out, ctx, typed_slot_count);
    render_typed_item_builder_views(out, ctx, nested_couplings);
}

fn render_typed_record_builder_struct(out: &mut String) {
    writeln!(out, "#[derive(Debug, Clone)]").unwrap();
    writeln!(out, "pub struct TypedRecordBuilder {{").unwrap();
    writeln!(out, "    frn_to_raw_item: Vec<Option<Vec<u8>>>,").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "impl Default for TypedRecordBuilder {{").unwrap();
    writeln!(out, "    fn default() -> Self {{").unwrap();
    writeln!(out, "        Self::new()").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_builder_impl(
    out: &mut String,
    ctx: &TypedRenderContext<'_>,
    typed_slot_count: usize,
) {
    writeln!(out, "impl TypedRecordBuilder {{").unwrap();
    render_typed_record_builder_core_methods(out, typed_slot_count);
    render_typed_record_builder_item_methods(out, ctx, true);
    render_typed_record_builder_build_method(out);
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_builder_core_methods(out: &mut String, typed_slot_count: usize) {
    writeln!(out, "    pub const SLOT_COUNT: usize = {typed_slot_count};").unwrap();
    writeln!(out, "    pub const fn slot_count() -> usize {{").unwrap();
    writeln!(out, "        Self::SLOT_COUNT").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    pub fn new() -> Self {{ Self {{ frn_to_raw_item: vec![None; Self::SLOT_COUNT] }} }}"
    )
    .unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    fn ensure_slot_for_bits(&mut self, frn: u16, bit_offset: u16, bit_len: u16) -> Result<&mut Vec<u8>, TypedEncodeError> {{"
    )
    .unwrap();
    writeln!(out, "        if bit_len == 0 {{").unwrap();
    writeln!(
        out,
        "            return Err(TypedEncodeError::MalformedSetterTarget);"
    )
    .unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(
        out,
        "        let total_bits = usize::from(bit_offset)
            .checked_add(usize::from(bit_len))
            .ok_or(TypedEncodeError::MalformedSetterTarget)?;"
    )
    .unwrap();
    writeln!(out, "        let required_bytes = total_bits.div_ceil(8);").unwrap();
    writeln!(out, "        if required_bytes > usize::from(u16::MAX) {{").unwrap();
    writeln!(
        out,
        "            return Err(TypedEncodeError::RawItemTooLong {{ len: required_bytes }});"
    )
    .unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(
        out,
        "        let slot = self
            .frn_to_raw_item
            .get_mut(usize::from(frn))
            .ok_or(TypedEncodeError::InvalidFrn {{ frn }})?;"
    )
    .unwrap();
    writeln!(out, "        let slot = match slot {{").unwrap();
    writeln!(out, "            Some(slot) => slot,").unwrap();
    writeln!(out, "            None => {{").unwrap();
    writeln!(
        out,
        "                *slot = Some(vec![0u8; required_bytes]);"
    )
    .unwrap();
    writeln!(out, "                slot.as_mut().unwrap()").unwrap();
    writeln!(out, "            }}").unwrap();
    writeln!(out, "        }};").unwrap();
    writeln!(out, "        if slot.len() < required_bytes {{").unwrap();
    writeln!(out, "            slot.resize(required_bytes, 0);").unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "        Ok(slot)").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    fn set_frn_raw_internal(&mut self, frn: u16, raw: impl AsRef<[u8]>) -> Result<&mut Self, TypedEncodeError> {{"
    )
    .unwrap();
    writeln!(out, "        if frn == 0 {{").unwrap();
    writeln!(out, "            return Ok(self);").unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(
        out,
        "        let slot = self
            .frn_to_raw_item
            .get_mut(usize::from(frn))
            .ok_or(TypedEncodeError::InvalidFrn {{ frn }})?;"
    )
    .unwrap();
    writeln!(out, "        let raw = raw.as_ref();").unwrap();
    writeln!(out, "        if raw.is_empty() {{").unwrap();
    writeln!(
        out,
        "            return Err(TypedEncodeError::EmptyRawItem);"
    )
    .unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "        if raw.len() > usize::from(u16::MAX) {{").unwrap();
    writeln!(
        out,
        "            return Err(TypedEncodeError::RawItemTooLong {{ len: raw.len() }});"
    )
    .unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "        match slot {{").unwrap();
    writeln!(out, "            Some(slot) => {{").unwrap();
    writeln!(out, "                slot.clear();").unwrap();
    writeln!(out, "                slot.extend_from_slice(raw);").unwrap();
    writeln!(out, "            }}").unwrap();
    writeln!(out, "            None => {{").unwrap();
    writeln!(out, "                *slot = Some(raw.to_vec());").unwrap();
    writeln!(out, "            }}").unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "        Ok(self)").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_builder_item_methods(
    out: &mut String,
    ctx: &TypedRenderContext<'_>,
    wrap_with_item_doc_macro: bool,
) {
    for item in &ctx.lowered.typed.items {
        render_typed_record_builder_item_method(out, item, ctx, wrap_with_item_doc_macro);
    }
    writeln!(out).unwrap();
}

pub(super) fn render_typed_record_builder_entry_impl(
    ctx: &TypedRenderContext<'_>,
) -> Option<String> {
    if ctx.lowered.typed.items.is_empty() {
        return None;
    }

    let mut out = String::new();
    writeln!(out, "impl TypedRecordBuilder {{").unwrap();
    render_typed_record_builder_item_methods(&mut out, ctx, true);
    writeln!(out, "}}").unwrap();
    Some(out)
}

fn render_typed_record_builder_item_method(
    out: &mut String,
    item: &TypedIrItem,
    ctx: &TypedRenderContext<'_>,
    wrap_with_item_doc_macro: bool,
) {
    let method_name = item.symbol.final_identifier.as_str();
    let builder_name = typed_item_builder_name(item);
    let item_aliases = ctx.alias_plan.item_aliases(item.item_idx);
    let preferred_alias = item_aliases.first().map(String::as_str);
    let item_indent = if wrap_with_item_doc_macro {
        render_item_doc_wrapper_start(out, 1, item)
    } else {
        1
    };
    render_doc_attributes(
        out,
        item_indent,
        &spec_oriented_item_doc_text(method_name, preferred_alias, "builder", None),
    );
    if let Some(alias) = preferred_alias {
        render_doc_alias_attribute(out, item_indent, alias);
    }
    write_indented_line(
        out,
        item_indent,
        &format!("pub fn {method_name}(&mut self) -> {builder_name}<'_> {{"),
    );
    write_indented_line(
        out,
        item_indent + 1,
        &format!("{builder_name} {{ parent: self }}"),
    );
    write_indented_line(out, item_indent, "}");
    if wrap_with_item_doc_macro {
        render_item_doc_wrapper_end(out, 1, item);
    }
    for alias in item_aliases {
        writeln!(out).unwrap();
        let item_indent = if wrap_with_item_doc_macro {
            render_item_doc_wrapper_start(out, 1, item)
        } else {
            1
        };
        render_doc_attributes(
            out,
            item_indent,
            &semantic_item_alias_doc_text(method_name, "builder"),
        );
        render_doc_alias_attribute(out, item_indent, method_name);
        write_indented_line(
            out,
            item_indent,
            &format!("pub fn {alias}(&mut self) -> {builder_name}<'_> {{"),
        );
        write_indented_line(out, item_indent + 1, &format!("self.{method_name}()"));
        write_indented_line(out, item_indent, "}");
        if wrap_with_item_doc_macro {
            render_item_doc_wrapper_end(out, 1, item);
        }
    }
}

fn render_typed_record_builder_build_method(out: &mut String) {
    writeln!(out, "    pub fn build(self) -> TypedRecord {{").unwrap();
    writeln!(out, "        let mut slots = self.frn_to_raw_item;").unwrap();
    writeln!(out, "        if !slots.is_empty() {{").unwrap();
    writeln!(out, "            slots[0] = None;").unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "        TypedRecord::from_raw(slots.into())").unwrap();
    writeln!(out, "    }}").unwrap();
}

fn render_typed_item_builder_views(
    out: &mut String,
    ctx: &TypedRenderContext<'_>,
    nested_couplings: &[NestedCouplingContractEntry],
) {
    let nested_coupling_by_trigger_frn = nested_couplings
        .iter()
        .map(|entry| (entry.trigger_frn, *entry))
        .collect::<BTreeMap<_, _>>();

    for item in &ctx.lowered.typed.items {
        render_typed_item_builder_view(out, item, ctx, &nested_coupling_by_trigger_frn);
    }
}

pub(super) fn build_typed_record_builder_helper_specs(
    ctx: &TypedRenderContext<'_>,
    nested_couplings: &[NestedCouplingContractEntry],
) -> Vec<TypedBuilderHelperSpec> {
    let nested_coupling_by_trigger_frn = nested_couplings
        .iter()
        .map(|entry| (entry.trigger_frn, *entry))
        .collect::<BTreeMap<_, _>>();

    ctx.lowered
        .typed
        .items
        .iter()
        .map(|item| {
            build_typed_item_builder_helper_spec(item, ctx, &nested_coupling_by_trigger_frn)
        })
        .collect()
}

fn build_typed_item_builder_helper_spec(
    item: &TypedIrItem,
    ctx: &TypedRenderContext<'_>,
    nested_coupling_by_trigger_frn: &BTreeMap<u16, NestedCouplingContractEntry>,
) -> TypedBuilderHelperSpec {
    let mut methods = Vec::new();
    let mut has_full_write_method = false;

    if let Some(coupling) = nested_coupling_by_trigger_frn.get(&item.frn).copied() {
        methods.push(build_nested_builder_method_spec(coupling));
        has_full_write_method = true;
    }

    let (field_methods, semantic_setter_count) =
        build_typed_field_setter_method_specs(item, ctx.field_bits_lookup, ctx.alias_plan);
    methods.extend(field_methods);
    let semantic_setters_complete =
        !item.fields.is_empty() && semantic_setter_count == item.fields.len();
    has_full_write_method |= semantic_setters_complete;

    if !has_full_write_method {
        methods.push(TypedBuilderHelperMethodSpec {
            docs: String::new(),
            signature:
                "    pub fn set_raw(&mut self, raw: impl AsRef<[u8]>) -> Result<&mut Self, TypedEncodeError> {"
                    .to_string(),
            name: "set_raw".to_string(),
            args: vec!["raw".to_string()],
            nested_builder_target_output_path: None,
        });
    }

    TypedBuilderHelperSpec {
        type_name: typed_item_builder_name(item),
        entry_method: item.symbol.final_identifier.clone(),
        methods,
    }
}

fn build_nested_builder_method_spec(
    coupling: NestedCouplingContractEntry,
) -> TypedBuilderHelperMethodSpec {
    let nested_builder_path = format!(
        "{}::TypedRecordBuilder",
        nested_typed_module_path(&coupling)
    );
    TypedBuilderHelperMethodSpec {
        docs: String::new(),
        signature: format!(
            "    pub fn set_nested(&mut self, nested: {nested_builder_path}) -> Result<&mut Self, TypedEncodeError> {{"
        ),
        name: "set_nested".to_string(),
        args: vec!["nested".to_string()],
        nested_builder_target_output_path: Some(format!(
            "typed/cat{:03}/{}/v{}_{}{}",
            coupling.nested_category,
            coupling.nested_profile.as_str(),
            coupling.nested_edition_major,
            coupling.nested_edition_minor,
            "/mod.rs"
        )),
    }
}

fn render_typed_item_builder_view(
    out: &mut String,
    item: &TypedIrItem,
    ctx: &TypedRenderContext<'_>,
    nested_coupling_by_trigger_frn: &BTreeMap<u16, NestedCouplingContractEntry>,
) {
    let builder_name = typed_item_builder_name(item);
    writeln!(out, "#[derive(Debug)]").unwrap();
    writeln!(out, "pub struct {builder_name}<'a> {{").unwrap();
    writeln!(out, "    parent: &'a mut TypedRecordBuilder,").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "impl<'a> core::ops::Deref for {builder_name}<'a> {{").unwrap();
    writeln!(out, "    type Target = TypedRecordBuilder;").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    fn deref(&self) -> &Self::Target {{").unwrap();
    writeln!(out, "        self.parent").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "impl<'a> core::ops::DerefMut for {builder_name}<'a> {{"
    )
    .unwrap();
    writeln!(out, "    fn deref_mut(&mut self) -> &mut Self::Target {{").unwrap();
    writeln!(out, "        self.parent").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "impl<'a> {builder_name}<'a> {{").unwrap();
    let mut has_full_write_method = false;
    if let Some(coupling) = nested_coupling_by_trigger_frn.get(&item.frn).copied() {
        let nested_builder_path = format!(
            "{}::spec::TypedRecordBuilder",
            nested_typed_module_path(&coupling)
        );
        match coupling.framing {
            NestedCouplingContractFraming::Len8 => {
                writeln!(
                    out,
                    "    pub fn set_nested(&mut self, nested: {nested_builder_path}) -> Result<&mut Self, TypedEncodeError> {{"
                )
                .unwrap();
                writeln!(out, "        let nested_slots = nested.build().into_raw();").unwrap();
                writeln!(
                    out,
                    "        let nested_payload = encode_single_record_payload_from_slots(&nested_slots)?;"
                )
                .unwrap();
                writeln!(
                    out,
                    "        let framed = frame_len8_payload(&nested_payload)?;"
                )
                .unwrap();
                writeln!(
                    out,
                    "        self.parent.set_frn_raw_internal({}, framed)?;",
                    item.frn
                )
                .unwrap();
                writeln!(out, "        Ok(self)").unwrap();
                writeln!(out, "    }}").unwrap();
                has_full_write_method = true;
            }
        }
    }
    let semantic_setter_count = render_typed_field_setters(
        out,
        item,
        ctx.field_bits_lookup,
        ctx.alias_plan,
        1,
        item.frn,
    );
    let semantic_setters_complete =
        !item.fields.is_empty() && semantic_setter_count == item.fields.len();
    has_full_write_method |= semantic_setters_complete;
    if !has_full_write_method {
        writeln!(
            out,
            "    pub fn set_raw(&mut self, raw: impl AsRef<[u8]>) -> Result<&mut Self, TypedEncodeError> {{"
        )
        .unwrap();
        writeln!(
            out,
            "        self.parent.set_frn_raw_internal({}, raw)?;",
            item.frn
        )
        .unwrap();
        writeln!(out, "        Ok(self)").unwrap();
        writeln!(out, "    }}").unwrap();
    }
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_ref(out: &mut String, ctx: &TypedRenderContext<'_>) {
    render_typed_record_provider_ref(out);
    render_typed_record_ref_struct(out);
    writeln!(out, "impl<'a> TypedRecordRef<'a> {{").unwrap();
    render_typed_record_ref_constructors(out);
    render_typed_record_ref_raw_item(out);
    render_typed_record_ref_item_accessors(out, ctx);
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_provider_ref(out: &mut String) {
    writeln!(out, "#[derive(Clone, Copy)]").unwrap();
    writeln!(out, "enum TypedRecordProviderRef<'a> {{").unwrap();
    writeln!(out, "    Slots(&'a [Option<&'a [u8]>]),").unwrap();
    writeln!(
        out,
        "    Provider(&'a dyn crate::typed::TypedRecordProvider),"
    )
    .unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_ref_struct(out: &mut String) {
    writeln!(out, "#[derive(Clone, Copy)]").unwrap();
    writeln!(out, "pub struct TypedRecordRef<'a> {{").unwrap();
    writeln!(out, "    raw_provider: TypedRecordProviderRef<'a>,").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_ref_constructors(out: &mut String) {
    writeln!(
        out,
        "    pub const fn new(frn_to_raw_item: &'a [Option<&'a [u8]>]) -> Self {{"
    )
    .unwrap();
    writeln!(
        out,
        "        Self {{ raw_provider: TypedRecordProviderRef::Slots(frn_to_raw_item) }}"
    )
    .unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    pub const fn from_provider(raw_provider: &'a dyn crate::typed::TypedRecordProvider) -> Self {{"
    )
    .unwrap();
    writeln!(
        out,
        "        Self {{ raw_provider: TypedRecordProviderRef::Provider(raw_provider) }}"
    )
    .unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_ref_raw_item(out: &mut String) {
    writeln!(
        out,
        "    pub fn raw_item(&self, frn: u16) -> Option<&'a [u8]> {{"
    )
    .unwrap();
    writeln!(out, "        match self.raw_provider {{").unwrap();
    writeln!(
        out,
        "            TypedRecordProviderRef::Slots(slots) => slots.get(usize::from(frn)).and_then(|entry| *entry),"
    )
    .unwrap();
    writeln!(
        out,
        "            TypedRecordProviderRef::Provider(raw_provider) => raw_provider.raw_item(frn),"
    )
    .unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_ref_item_accessors(out: &mut String, ctx: &TypedRenderContext<'_>) {
    for item in &ctx.lowered.typed.items {
        render_typed_record_ref_item_accessor(out, item, ctx);
    }
}

fn render_typed_record_ref_item_accessor(
    out: &mut String,
    item: &TypedIrItem,
    ctx: &TypedRenderContext<'_>,
) {
    let getter_name = item.symbol.final_identifier.as_str();
    let raw_getter_name = identifier_with_suffix(getter_name, "_raw");
    let item_view_name = typed_record_ref_item_view_name(item);
    let item_aliases = ctx.alias_plan.item_aliases(item.item_idx);
    let preferred_alias = item_aliases.first().map(String::as_str);
    let item_indent = render_item_doc_wrapper_start(out, 1, item);
    render_doc_attributes(
        out,
        item_indent,
        &spec_oriented_item_doc_text(getter_name, preferred_alias, "accessor", None),
    );
    if let Some(alias) = preferred_alias {
        render_doc_alias_attribute(out, item_indent, alias);
    }
    write_indented_line(
        out,
        item_indent,
        &format!("pub fn {getter_name}(&self) -> Option<{item_view_name}<'a>> {{"),
    );
    write_indented_line(
        out,
        item_indent + 1,
        &format!("self.raw_item({}).map({item_view_name}::new)", item.frn),
    );
    write_indented_line(out, item_indent, "}");
    render_item_doc_wrapper_end(out, 1, item);
    writeln!(out).unwrap();

    let item_indent = render_item_doc_wrapper_start(out, 1, item);
    render_doc_attributes(
        out,
        item_indent,
        &spec_oriented_item_doc_text(
            raw_getter_name.as_str(),
            preferred_alias.map(|alias| identifier_with_suffix(alias, "_raw")),
            "raw fallback accessor",
            Some(item.frn),
        ),
    );
    if let Some(alias) = preferred_alias {
        render_doc_alias_attribute(out, item_indent, &identifier_with_suffix(alias, "_raw"));
    }
    write_indented_line(
        out,
        item_indent,
        &format!("pub fn {raw_getter_name}(&self) -> Option<&'a [u8]> {{"),
    );
    write_indented_line(
        out,
        item_indent + 1,
        &format!("self.raw_item({})", item.frn),
    );
    write_indented_line(out, item_indent, "}");
    render_item_doc_wrapper_end(out, 1, item);
    writeln!(out).unwrap();

    for alias in item_aliases {
        let raw_alias = identifier_with_suffix(alias, "_raw");
        let item_indent = render_item_doc_wrapper_start(out, 1, item);
        render_doc_attributes(
            out,
            item_indent,
            &semantic_item_alias_doc_text(getter_name, "accessor"),
        );
        render_doc_alias_attribute(out, item_indent, getter_name);
        write_indented_line(
            out,
            item_indent,
            &format!("pub fn {alias}(&self) -> Option<{item_view_name}<'a>> {{"),
        );
        write_indented_line(out, item_indent + 1, &format!("self.{getter_name}()"));
        write_indented_line(out, item_indent, "}");
        render_item_doc_wrapper_end(out, 1, item);
        writeln!(out).unwrap();

        let item_indent = render_item_doc_wrapper_start(out, 1, item);
        render_doc_attributes(
            out,
            item_indent,
            &semantic_item_alias_doc_text(raw_getter_name.as_str(), "raw fallback accessor"),
        );
        render_doc_alias_attribute(out, item_indent, raw_getter_name.as_str());
        write_indented_line(
            out,
            item_indent,
            &format!("pub fn {raw_alias}(&self) -> Option<&'a [u8]> {{"),
        );
        write_indented_line(out, item_indent + 1, &format!("self.{raw_getter_name}()"));
        write_indented_line(out, item_indent, "}");
        render_item_doc_wrapper_end(out, 1, item);
        writeln!(out).unwrap();
    }
}

fn typed_record_ref_item_view_name(item: &TypedIrItem) -> String {
    match item.variation {
        TypedVariationFamily::RepetitiveRegular | TypedVariationFamily::RepetitiveFx => {
            typed_item_iter_name(item)
        }
        _ => typed_item_ref_name(item),
    }
}

fn render_typed_item_views(out: &mut String, ctx: &TypedRenderContext<'_>) {
    for item in &ctx.lowered.typed.items {
        match item.variation {
            TypedVariationFamily::RepetitiveRegular => {
                render_typed_repetitive_regular_item(out, item, ctx);
            }
            TypedVariationFamily::RepetitiveFx => {
                render_typed_repetitive_fx_item(out, item, ctx);
            }
            _ => {
                render_typed_item_ref(out, item, ctx);
            }
        }
    }
}

fn render_typed_item_ref(out: &mut String, item: &TypedIrItem, ctx: &TypedRenderContext<'_>) {
    let item_ref_name = typed_item_ref_name(item);
    let item_doc = typed_item_doc_text(&item.doc);
    render_typed_raw_item_view(out, item_ref_name.as_str(), &item_doc, item, ctx);
}

fn render_typed_raw_item_view(
    out: &mut String,
    view_name: &str,
    doc_text: &str,
    item: &TypedIrItem,
    ctx: &TypedRenderContext<'_>,
) {
    render_doc_attributes(out, 0, doc_text);
    writeln!(out, "#[derive(Debug, Clone, Copy)]").unwrap();
    writeln!(out, "pub struct {view_name}<'a> {{").unwrap();
    writeln!(out, "    raw: &'a [u8],").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();

    writeln!(out, "impl<'a> {view_name}<'a> {{").unwrap();
    writeln!(out, "    pub const fn new(raw: &'a [u8]) -> Self {{").unwrap();
    writeln!(out, "        Self {{ raw }}").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    pub const fn raw(&self) -> &'a [u8] {{").unwrap();
    writeln!(out, "        self.raw").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    render_typed_field_getters(out, item, ctx, 1);
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_repetitive_regular_item(
    out: &mut String,
    item: &TypedIrItem,
    ctx: &TypedRenderContext<'_>,
) {
    let item_doc = typed_item_doc_text(&item.doc);
    let item_iter_name = typed_item_iter_name(item);
    let item_elem_name = typed_item_element_ref_name(item);
    let elem_bytes = variable_plan_op_value(ctx.lowered, item.item_idx, |op| match op {
        PlanAstOp::TakeRep8 { elem_bytes } => Some(*elem_bytes),
        _ => None,
    })
    .unwrap_or(1);
    let item_presence_doc = format!(
        "{item_doc}\n\nPresence-accurate repetitive access; `None` means item absent and `Some(Iter)` means item present."
    );
    let item_element_doc = format!(
        "Borrowed repetitive element reference for `{}`.",
        item.item_name
    );

    render_typed_repetitive_regular_iter(
        out,
        item_iter_name.as_str(),
        item_elem_name.as_str(),
        &item_presence_doc,
        elem_bytes,
    );
    render_typed_raw_item_view(out, item_elem_name.as_str(), &item_element_doc, item, ctx);
}

fn render_typed_repetitive_regular_iter(
    out: &mut String,
    item_iter_name: &str,
    item_elem_name: &str,
    item_doc: &str,
    elem_bytes: u32,
) {
    render_doc_attributes(out, 0, item_doc);
    writeln!(out, "#[derive(Debug, Clone, Copy)]").unwrap();
    writeln!(out, "pub struct {item_iter_name}<'a> {{").unwrap();
    writeln!(out, "    payload: &'a [u8],").unwrap();
    writeln!(out, "    cursor: usize,").unwrap();
    writeln!(out, "    remaining: usize,").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();

    writeln!(out, "impl<'a> {item_iter_name}<'a> {{").unwrap();
    writeln!(out, "    pub fn new(raw: &'a [u8]) -> Self {{").unwrap();
    writeln!(out, "        let rep = raw.first().copied().unwrap_or(0);").unwrap();
    writeln!(out, "        Self {{").unwrap();
    writeln!(out, "            payload: raw.get(1..).unwrap_or(&[]),").unwrap();
    writeln!(out, "            cursor: 0,").unwrap();
    writeln!(out, "            remaining: usize::from(rep),").unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();

    writeln!(out, "impl<'a> Iterator for {item_iter_name}<'a> {{").unwrap();
    writeln!(out, "    type Item = {item_elem_name}<'a>;").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    fn next(&mut self) -> Option<Self::Item> {{").unwrap();
    writeln!(out, "        if self.remaining == 0 {{").unwrap();
    writeln!(out, "            return None;").unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(
        out,
        "        let elem_bytes = usize::try_from({elem_bytes}u32).ok()?;"
    )
    .unwrap();
    writeln!(
        out,
        "        let end = self.cursor.checked_add(elem_bytes)?;"
    )
    .unwrap();
    writeln!(
        out,
        "        let slice = self.payload.get(self.cursor..end)?;"
    )
    .unwrap();
    writeln!(out, "        self.cursor = end;").unwrap();
    writeln!(out, "        self.remaining -= 1;").unwrap();
    writeln!(out, "        Some({item_elem_name}::new(slice))").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_repetitive_fx_item(
    out: &mut String,
    item: &TypedIrItem,
    ctx: &TypedRenderContext<'_>,
) {
    let item_doc = typed_item_doc_text(&item.doc);
    let item_iter_name = typed_item_iter_name(item);
    let item_elem_name = typed_item_element_ref_name(item);
    let chunk_bytes = variable_plan_op_value(ctx.lowered, item.item_idx, |op| match op {
        PlanAstOp::TakeFxChain { first_bytes, .. } => Some(*first_bytes),
        _ => None,
    })
    .unwrap_or(1);
    let item_presence_doc = format!(
        "{item_doc}\n\nPresence-accurate repetitive access; `None` means item absent and `Some(Iter)` means item present."
    );
    let item_element_doc = format!(
        "Borrowed repetitive FX element reference for `{}`.",
        item.item_name
    );

    render_typed_repetitive_fx_iter(
        out,
        item_iter_name.as_str(),
        item_elem_name.as_str(),
        &item_presence_doc,
        chunk_bytes,
    );
    render_typed_raw_item_view(out, item_elem_name.as_str(), &item_element_doc, item, ctx);
}

fn render_typed_repetitive_fx_iter(
    out: &mut String,
    item_iter_name: &str,
    item_elem_name: &str,
    item_doc: &str,
    chunk_bytes: u32,
) {
    render_doc_attributes(out, 0, item_doc);
    writeln!(out, "#[derive(Debug, Clone, Copy)]").unwrap();
    writeln!(out, "pub struct {item_iter_name}<'a> {{").unwrap();
    writeln!(out, "    payload: &'a [u8],").unwrap();
    writeln!(out, "    cursor: usize,").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();

    writeln!(out, "impl<'a> {item_iter_name}<'a> {{").unwrap();
    writeln!(out, "    pub const fn new(raw: &'a [u8]) -> Self {{").unwrap();
    writeln!(out, "        Self {{ payload: raw, cursor: 0 }}").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();

    writeln!(out, "impl<'a> Iterator for {item_iter_name}<'a> {{").unwrap();
    writeln!(out, "    type Item = {item_elem_name}<'a>;").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    fn next(&mut self) -> Option<Self::Item> {{").unwrap();
    writeln!(out, "        if self.cursor >= self.payload.len() {{").unwrap();
    writeln!(out, "            return None;").unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(
        out,
        "        let chunk_bytes = usize::try_from({chunk_bytes}u32).ok()?;"
    )
    .unwrap();
    writeln!(
        out,
        "        let end = self.cursor.checked_add(chunk_bytes)?;"
    )
    .unwrap();
    writeln!(
        out,
        "        let slice = self.payload.get(self.cursor..end)?;"
    )
    .unwrap();
    writeln!(out, "        self.cursor = end;").unwrap();
    writeln!(
        out,
        "        if (slice[chunk_bytes.saturating_sub(1)] & 0x01) == 0 {{"
    )
    .unwrap();
    writeln!(out, "            self.cursor = self.payload.len();").unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "        Some({item_elem_name}::new(slice))").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn variable_plan_op_value<F>(lowered: &LoweredSpec, item_idx: u16, matcher: F) -> Option<u32>
where
    F: Fn(&PlanAstOp) -> Option<u32>,
{
    lowered
        .items
        .get(usize::from(item_idx))
        .and_then(|item| item.variable_plan.as_ref())
        .and_then(|plan| plan.iter().find_map(matcher))
}
