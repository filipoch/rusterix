use super::*;
use crate::render::typed::docs::{
    render_doc_alias_attribute, render_doc_attributes, render_item_doc_wrapper_end,
    render_item_doc_wrapper_start, semantic_item_alias_doc_text, spec_oriented_item_doc_text,
};
use crate::render::typed::fields::{
    build_typed_field_setter_method_specs, render_typed_field_setters,
};
use crate::render::typed::naming::{
    identifier_with_suffix, typed_item_editor_name, typed_item_iter_name, typed_item_ref_name,
};

pub(super) fn render_owned_record_support(
    out: &mut String,
    ctx: &TypedRenderContext<'_>,
    nested_couplings: &[NestedCouplingContractEntry],
    typed_slot_count: usize,
) {
    render_owned_typed_record(out, typed_slot_count);
    render_owned_typed_record_accessors(out, ctx.lowered, ctx.alias_plan);
    render_owned_typed_record_mutators(
        out,
        ctx.lowered,
        ctx.field_bits_lookup,
        ctx.alias_plan,
        nested_couplings,
    );
}

fn render_owned_typed_record(out: &mut String, typed_slot_count: usize) {
    render_typed_record_struct(out);
    render_typed_record_impl(out, typed_slot_count);
    render_typed_record_conversion_impls(out);
    render_typed_record_provider_impls(out);
}

fn render_typed_record_struct(out: &mut String) {
    writeln!(out, "#[derive(Debug, Clone, PartialEq, Eq)]").unwrap();
    writeln!(out, "pub struct TypedRecord {{").unwrap();
    writeln!(out, "    slots: OwnedRawRecordSlots,").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_impl(out: &mut String, typed_slot_count: usize) {
    writeln!(out, "impl TypedRecord {{").unwrap();
    render_typed_record_raw_accessors(out);
    render_typed_record_bit_slot_helper(out, typed_slot_count);
    render_typed_record_raw_slot_helper(out, typed_slot_count);
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_raw_accessors(out: &mut String) {
    writeln!(
        out,
        "    pub fn from_raw(slots: OwnedRawRecordSlots) -> Self {{"
    )
    .unwrap();
    writeln!(out, "        Self {{ slots }}").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    pub fn as_raw(&self) -> &OwnedRawRecordSlots {{").unwrap();
    writeln!(out, "        &self.slots").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    pub fn as_raw_mut(&mut self) -> &mut OwnedRawRecordSlots {{"
    )
    .unwrap();
    writeln!(out, "        &mut self.slots").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    pub fn into_raw(self) -> OwnedRawRecordSlots {{").unwrap();
    writeln!(out, "        self.slots").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    pub fn as_ref(&self) -> TypedRecordRef<'_> {{").unwrap();
    writeln!(out, "        TypedRecordRef::from_provider(self)").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    pub fn raw_item(&self, frn: u16) -> Option<&[u8]> {{"
    )
    .unwrap();
    writeln!(out, "        self.slots.get(usize::from(frn))").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_bit_slot_helper(out: &mut String, typed_slot_count: usize) {
    writeln!(
        out,
        "    fn ensure_slot_for_bits(&mut self, frn: u16, bit_offset: u16, bit_len: u16) -> Result<&mut [u8], TypedEncodeError> {{"
    )
    .unwrap();
    writeln!(out, "        if bit_len == 0 {{").unwrap();
    writeln!(
        out,
        "            return Err(TypedEncodeError::MalformedSetterTarget);"
    )
    .unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "        if usize::from(frn) >= {typed_slot_count} {{").unwrap();
    writeln!(
        out,
        "            return Err(TypedEncodeError::InvalidFrn {{ frn }});"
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
    writeln!(out, "        let slot_idx = usize::from(frn);").unwrap();
    writeln!(
        out,
        "        Ok(self.slots.ensure_slot(slot_idx, required_bytes))"
    )
    .unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_raw_slot_helper(out: &mut String, typed_slot_count: usize) {
    writeln!(
        out,
        "    fn set_frn_raw_internal(&mut self, frn: u16, raw: impl AsRef<[u8]>) -> Result<&mut Self, TypedEncodeError> {{"
    )
    .unwrap();
    writeln!(out, "        if frn == 0 {{").unwrap();
    writeln!(out, "            return Ok(self);").unwrap();
    writeln!(out, "        }}").unwrap();
    writeln!(out, "        if usize::from(frn) >= {typed_slot_count} {{").unwrap();
    writeln!(
        out,
        "            return Err(TypedEncodeError::InvalidFrn {{ frn }});"
    )
    .unwrap();
    writeln!(out, "        }}").unwrap();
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
    writeln!(out, "        self.slots.set_slot(usize::from(frn), raw);").unwrap();
    writeln!(out, "        Ok(self)").unwrap();
    writeln!(out, "    }}").unwrap();
}

fn render_typed_record_conversion_impls(out: &mut String) {
    writeln!(out, "impl From<OwnedRawRecordSlots> for TypedRecord {{").unwrap();
    writeln!(out, "    fn from(slots: OwnedRawRecordSlots) -> Self {{").unwrap();
    writeln!(out, "        Self::from_raw(slots)").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "impl From<TypedRecord> for OwnedRawRecordSlots {{").unwrap();
    writeln!(out, "    fn from(record: TypedRecord) -> Self {{").unwrap();
    writeln!(out, "        record.into_raw()").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_provider_impls(out: &mut String) {
    writeln!(
        out,
        "impl crate::typed::TypedRecordProvider for TypedRecord {{"
    )
    .unwrap();
    writeln!(out, "    fn raw_item(&self, frn: u16) -> Option<&[u8]> {{").unwrap();
    writeln!(out, "        self.raw_item(frn)").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "impl crate::typed::TypedRecordProvider for &TypedRecord {{"
    )
    .unwrap();
    writeln!(out, "    fn raw_item(&self, frn: u16) -> Option<&[u8]> {{").unwrap();
    writeln!(out, "        (*self).raw_item(frn)").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_owned_typed_record_accessors(
    out: &mut String,
    lowered: &LoweredSpec,
    alias_plan: &ResolvedTypedAliases,
) {
    if lowered.typed.items.is_empty() {
        return;
    }

    render_typed_record_accessor_impl(out, lowered, alias_plan, true);
}

fn render_typed_record_accessor_impl(
    out: &mut String,
    lowered: &LoweredSpec,
    alias_plan: &ResolvedTypedAliases,
    wrap_with_item_doc_macro: bool,
) {
    writeln!(out, "impl TypedRecord {{").unwrap();
    for item in &lowered.typed.items {
        let item_aliases = alias_plan.item_aliases(item.item_idx);
        render_typed_record_item_accessors(out, item, item_aliases, wrap_with_item_doc_macro);
    }
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

pub(super) fn render_typed_record_extra_impls(
    lowered: &LoweredSpec,
    alias_plan: &ResolvedTypedAliases,
) -> Vec<String> {
    if lowered.typed.items.is_empty() {
        return Vec::new();
    }

    let mut accessors = String::new();
    render_typed_record_accessor_impl(&mut accessors, lowered, alias_plan, true);
    let mut mutators = String::new();
    render_typed_record_mutator_entry_impl(&mut mutators, lowered, alias_plan, true);
    vec![accessors, mutators]
}

fn render_typed_record_item_accessors(
    out: &mut String,
    item: &TypedIrItem,
    item_aliases: &[String],
    wrap_with_item_doc_macro: bool,
) {
    render_typed_record_item_primary_accessor(out, item, item_aliases, wrap_with_item_doc_macro);
    render_typed_record_item_raw_accessor(out, item, item_aliases, wrap_with_item_doc_macro);
    render_typed_record_item_alias_accessors(out, item, item_aliases, wrap_with_item_doc_macro);
}

fn render_typed_record_item_primary_accessor(
    out: &mut String,
    item: &TypedIrItem,
    item_aliases: &[String],
    wrap_with_item_doc_macro: bool,
) {
    let getter_name = item.symbol.final_identifier.as_str();
    let item_ref_name = typed_item_ref_name(item);
    let item_iter_name = typed_item_iter_name(item);
    let preferred_alias = item_aliases.first().map(String::as_str);
    let item_indent = if wrap_with_item_doc_macro {
        render_item_doc_wrapper_start(out, 1, item)
    } else {
        1
    };
    render_doc_attributes(
        out,
        item_indent,
        &spec_oriented_item_doc_text(getter_name, preferred_alias, "accessor", None),
    );
    if let Some(alias) = preferred_alias {
        render_doc_alias_attribute(out, item_indent, alias);
    }

    match item.variation {
        TypedVariationFamily::RepetitiveRegular | TypedVariationFamily::RepetitiveFx => {
            write_indented_line(
                out,
                item_indent,
                &format!("pub fn {getter_name}(&self) -> Option<{item_iter_name}<'_>> {{"),
            );
        }
        _ => {
            write_indented_line(
                out,
                item_indent,
                &format!("pub fn {getter_name}(&self) -> Option<{item_ref_name}<'_>> {{"),
            );
        }
    }
    write_indented_line(
        out,
        item_indent + 1,
        &format!("self.as_ref().{getter_name}()"),
    );
    write_indented_line(out, item_indent, "}");
    if wrap_with_item_doc_macro {
        render_item_doc_wrapper_end(out, 1, item);
    }
    writeln!(out).unwrap();
}

fn render_typed_record_item_raw_accessor(
    out: &mut String,
    item: &TypedIrItem,
    item_aliases: &[String],
    wrap_with_item_doc_macro: bool,
) {
    let getter_name = item.symbol.final_identifier.as_str();
    let raw_getter_name = identifier_with_suffix(getter_name, "_raw");
    let preferred_alias = item_aliases.first().map(String::as_str);
    let item_indent = if wrap_with_item_doc_macro {
        render_item_doc_wrapper_start(out, 1, item)
    } else {
        1
    };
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
        &format!("pub fn {raw_getter_name}(&self) -> Option<&[u8]> {{"),
    );
    write_indented_line(
        out,
        item_indent + 1,
        &format!("self.as_ref().{raw_getter_name}()"),
    );
    write_indented_line(out, item_indent, "}");
    if wrap_with_item_doc_macro {
        render_item_doc_wrapper_end(out, 1, item);
    }
    writeln!(out).unwrap();
}

fn render_typed_record_item_alias_accessors(
    out: &mut String,
    item: &TypedIrItem,
    item_aliases: &[String],
    wrap_with_item_doc_macro: bool,
) {
    let getter_name = item.symbol.final_identifier.as_str();
    let raw_getter_name = identifier_with_suffix(getter_name, "_raw");
    let item_ref_name = typed_item_ref_name(item);
    let item_iter_name = typed_item_iter_name(item);
    for alias in item_aliases {
        let raw_alias = identifier_with_suffix(alias, "_raw");
        let item_indent = if wrap_with_item_doc_macro {
            render_item_doc_wrapper_start(out, 1, item)
        } else {
            1
        };
        render_doc_attributes(
            out,
            item_indent,
            &semantic_item_alias_doc_text(getter_name, "accessor"),
        );
        render_doc_alias_attribute(out, item_indent, getter_name);
        match item.variation {
            TypedVariationFamily::RepetitiveRegular | TypedVariationFamily::RepetitiveFx => {
                write_indented_line(
                    out,
                    item_indent,
                    &format!("pub fn {alias}(&self) -> Option<{item_iter_name}<'_>> {{"),
                );
            }
            _ => {
                write_indented_line(
                    out,
                    item_indent,
                    &format!("pub fn {alias}(&self) -> Option<{item_ref_name}<'_>> {{"),
                );
            }
        }
        write_indented_line(out, item_indent + 1, &format!("self.{getter_name}()"));
        write_indented_line(out, item_indent, "}");
        if wrap_with_item_doc_macro {
            render_item_doc_wrapper_end(out, 1, item);
        }
        writeln!(out).unwrap();

        let item_indent = if wrap_with_item_doc_macro {
            render_item_doc_wrapper_start(out, 1, item)
        } else {
            1
        };
        render_doc_attributes(
            out,
            item_indent,
            &semantic_item_alias_doc_text(raw_getter_name.as_str(), "raw fallback accessor"),
        );
        render_doc_alias_attribute(out, item_indent, raw_getter_name.as_str());
        write_indented_line(
            out,
            item_indent,
            &format!("pub fn {raw_alias}(&self) -> Option<&[u8]> {{"),
        );
        write_indented_line(out, item_indent + 1, &format!("self.{raw_getter_name}()"));
        write_indented_line(out, item_indent, "}");
        if wrap_with_item_doc_macro {
            render_item_doc_wrapper_end(out, 1, item);
        }
        writeln!(out).unwrap();
    }
}

fn render_owned_typed_record_mutators(
    out: &mut String,
    lowered: &LoweredSpec,
    field_bits_lookup: &BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    alias_plan: &ResolvedTypedAliases,
    nested_couplings: &[NestedCouplingContractEntry],
) {
    if lowered.typed.items.is_empty() {
        return;
    }

    render_typed_record_mutator_entry_impl(out, lowered, alias_plan, true);
    render_typed_record_editor_support(
        out,
        lowered,
        field_bits_lookup,
        alias_plan,
        nested_couplings,
    );
}

fn render_typed_record_mutator_entry_impl(
    out: &mut String,
    lowered: &LoweredSpec,
    alias_plan: &ResolvedTypedAliases,
    wrap_with_item_doc_macro: bool,
) {
    writeln!(out, "impl TypedRecord {{").unwrap();
    for item in &lowered.typed.items {
        let item_aliases = alias_plan.item_aliases(item.item_idx);
        render_typed_record_item_mutator_entry(out, item, item_aliases, wrap_with_item_doc_macro);
    }
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_item_mutator_entry(
    out: &mut String,
    item: &TypedIrItem,
    item_aliases: &[String],
    wrap_with_item_doc_macro: bool,
) {
    let method_name = identifier_with_suffix(item.symbol.final_identifier.as_str(), "_mut");
    let editor_name = typed_item_editor_name(item);
    let preferred_alias = item_aliases.first().map(String::as_str);
    let item_indent = if wrap_with_item_doc_macro {
        render_item_doc_wrapper_start(out, 1, item)
    } else {
        1
    };
    render_doc_attributes(
        out,
        item_indent,
        &spec_oriented_item_doc_text(
            method_name.as_str(),
            preferred_alias.map(|alias| identifier_with_suffix(alias, "_mut")),
            "editor",
            None,
        ),
    );
    if let Some(alias) = preferred_alias {
        render_doc_alias_attribute(out, item_indent, &identifier_with_suffix(alias, "_mut"));
    }
    write_indented_line(
        out,
        item_indent,
        &format!("pub fn {method_name}(&mut self) -> {editor_name}<'_> {{"),
    );
    write_indented_line(
        out,
        item_indent + 1,
        &format!("{editor_name} {{ parent: self }}"),
    );
    write_indented_line(out, item_indent, "}");
    if wrap_with_item_doc_macro {
        render_item_doc_wrapper_end(out, 1, item);
    }
    writeln!(out).unwrap();

    for alias in item_aliases {
        let alias_mut = identifier_with_suffix(alias, "_mut");
        let item_indent = if wrap_with_item_doc_macro {
            render_item_doc_wrapper_start(out, 1, item)
        } else {
            1
        };
        render_doc_attributes(
            out,
            item_indent,
            &semantic_item_alias_doc_text(method_name.as_str(), "editor"),
        );
        render_doc_alias_attribute(out, item_indent, method_name.as_str());
        write_indented_line(
            out,
            item_indent,
            &format!("pub fn {alias_mut}(&mut self) -> {editor_name}<'_> {{"),
        );
        write_indented_line(out, item_indent + 1, &format!("self.{method_name}()"));
        write_indented_line(out, item_indent, "}");
        if wrap_with_item_doc_macro {
            render_item_doc_wrapper_end(out, 1, item);
        }
        writeln!(out).unwrap();
    }
}

fn render_typed_record_editor_support(
    out: &mut String,
    lowered: &LoweredSpec,
    field_bits_lookup: &BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    alias_plan: &ResolvedTypedAliases,
    nested_couplings: &[NestedCouplingContractEntry],
) {
    let nested_coupling_by_trigger_frn = nested_couplings
        .iter()
        .map(|entry| (entry.trigger_frn, *entry))
        .collect::<BTreeMap<_, _>>();

    for item in &lowered.typed.items {
        render_typed_record_item_editor(
            out,
            item,
            field_bits_lookup,
            alias_plan,
            nested_coupling_by_trigger_frn.get(&item.frn).copied(),
        );
    }
}

pub(super) fn build_typed_record_editor_helper_specs(
    lowered: &LoweredSpec,
    field_bits_lookup: &BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    alias_plan: &ResolvedTypedAliases,
    nested_couplings: &[NestedCouplingContractEntry],
) -> Vec<TypedBuilderHelperSpec> {
    let nested_coupling_by_trigger_frn = nested_couplings
        .iter()
        .map(|entry| (entry.trigger_frn, *entry))
        .collect::<BTreeMap<_, _>>();

    lowered
        .typed
        .items
        .iter()
        .map(|item| {
            build_typed_record_editor_helper_spec(
                item,
                field_bits_lookup,
                alias_plan,
                nested_coupling_by_trigger_frn.get(&item.frn).copied(),
            )
        })
        .collect()
}

fn build_typed_record_editor_helper_spec(
    item: &TypedIrItem,
    field_bits_lookup: &BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    alias_plan: &ResolvedTypedAliases,
    nested_coupling: Option<NestedCouplingContractEntry>,
) -> TypedBuilderHelperSpec {
    let mut methods = Vec::new();
    let mut has_full_write_method = false;

    if let Some(coupling) = nested_coupling {
        methods.push(build_nested_editor_method_spec(coupling));
        has_full_write_method = true;
    }

    let (field_methods, semantic_setter_count) =
        build_typed_field_setter_method_specs(item, field_bits_lookup, alias_plan);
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
        type_name: typed_item_editor_name(item),
        entry_method: identifier_with_suffix(item.symbol.final_identifier.as_str(), "_mut"),
        methods,
    }
}

fn build_nested_editor_method_spec(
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

fn render_typed_record_item_editor(
    out: &mut String,
    item: &TypedIrItem,
    field_bits_lookup: &BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    alias_plan: &ResolvedTypedAliases,
    nested_coupling: Option<NestedCouplingContractEntry>,
) {
    let editor_name = typed_item_editor_name(item);
    render_typed_record_item_editor_struct(out, editor_name.as_str());
    render_typed_record_item_editor_deref_impls(out, editor_name.as_str());
    render_typed_record_item_editor_methods(
        out,
        item,
        field_bits_lookup,
        alias_plan,
        nested_coupling,
        editor_name.as_str(),
    );
}

fn render_typed_record_item_editor_struct(out: &mut String, editor_name: &str) {
    writeln!(out, "#[derive(Debug)]").unwrap();
    writeln!(out, "pub struct {editor_name}<'a> {{").unwrap();
    writeln!(out, "    parent: &'a mut TypedRecord,").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_item_editor_deref_impls(out: &mut String, editor_name: &str) {
    writeln!(out, "impl<'a> core::ops::Deref for {editor_name}<'a> {{").unwrap();
    writeln!(out, "    type Target = TypedRecord;").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    fn deref(&self) -> &Self::Target {{").unwrap();
    writeln!(out, "        self.parent").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "impl<'a> core::ops::DerefMut for {editor_name}<'a> {{").unwrap();
    writeln!(out, "    fn deref_mut(&mut self) -> &mut Self::Target {{").unwrap();
    writeln!(out, "        self.parent").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_item_editor_methods(
    out: &mut String,
    item: &TypedIrItem,
    field_bits_lookup: &BTreeMap<u16, BTreeMap<String, (u16, u16)>>,
    alias_plan: &ResolvedTypedAliases,
    nested_coupling: Option<NestedCouplingContractEntry>,
    editor_name: &str,
) {
    writeln!(out, "impl<'a> {editor_name}<'a> {{").unwrap();
    let mut has_full_write_method = false;
    if let Some(coupling) = nested_coupling {
        has_full_write_method |= render_typed_record_item_editor_nested_setter(out, item, coupling);
    }
    let semantic_setter_count =
        render_typed_field_setters(out, item, field_bits_lookup, alias_plan, 1, item.frn);
    let semantic_setters_complete =
        !item.fields.is_empty() && semantic_setter_count == item.fields.len();
    has_full_write_method |= semantic_setters_complete;
    if !has_full_write_method {
        render_typed_record_item_editor_raw_setter(out, item);
    }
    writeln!(out, "}}").unwrap();
    writeln!(out).unwrap();
}

fn render_typed_record_item_editor_nested_setter(
    out: &mut String,
    item: &TypedIrItem,
    coupling: NestedCouplingContractEntry,
) -> bool {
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
            true
        }
    }
}

fn render_typed_record_item_editor_raw_setter(out: &mut String, item: &TypedIrItem) {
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
