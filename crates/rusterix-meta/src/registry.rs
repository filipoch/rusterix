use crate::{
    BindingMeta, BindingRef, FRN_ABSENT, FieldEncodingKind, FieldMeta, FieldSignedness,
    ITEM_ABSENT, ItemMeta, MAX_SELECTOR_SUGGESTIONS, MetaError, RUNTIME_FIELD_ABSENT,
    SelectorError, SelectorListEntry, SelectorPath, canonical_binding_token, canonical_field_token,
    canonical_segment, levenshtein_distance, looks_like_binding_token,
    selector_path_belongs_to_item,
};
use rusterix_core::{ProfileId, RuntimeSpecDescriptor, SpecKey, profile_runtime_field_id};
use rusterix_generated::registry::GeneratedRegistry;
use rusterix_runtime::Binding;
use std::collections::{BTreeMap, BTreeSet};

/// Selector-facing metadata index built from generated runtime descriptors.
#[derive(Debug)]
pub struct MetaRegistry {
    bindings: Vec<BindingRef>,
    binding_meta: Vec<BindingMeta>,
    descriptor_by_binding: Vec<&'static RuntimeSpecDescriptor>,
    items_by_binding: Vec<Vec<ItemMeta>>,
    fields_by_binding: Vec<Vec<FieldMeta>>,
    binding_token_index: BTreeMap<String, Vec<BindingRef>>,
    item_token_index: Vec<BTreeSet<String>>,
    field_token_index: Vec<BTreeMap<(String, String), usize>>,
}

impl MetaRegistry {
    pub fn default_generated() -> Result<Self, MetaError> {
        Self::from_generated(&rusterix_generated::registry::REGISTRY)
    }

    pub fn from_generated(generated: &'static GeneratedRegistry) -> Result<Self, MetaError> {
        let mut descriptors: Vec<&RuntimeSpecDescriptor> = generated.descriptors.iter().collect();
        descriptors.sort_by_key(|descriptor| spec_sort_key(descriptor.key));

        let mut bindings = Vec::with_capacity(descriptors.len());
        let mut binding_meta = Vec::with_capacity(descriptors.len());
        let mut descriptor_by_binding = Vec::with_capacity(descriptors.len());
        let mut items_by_binding = Vec::with_capacity(descriptors.len());
        let mut fields_by_binding = Vec::with_capacity(descriptors.len());
        let mut binding_token_index: BTreeMap<String, Vec<BindingRef>> = BTreeMap::new();
        let mut item_token_index = Vec::with_capacity(descriptors.len());
        let mut field_token_index = Vec::with_capacity(descriptors.len());

        for descriptor in descriptors {
            validate_descriptor_shape(descriptor)?;

            let binding = BindingRef(bindings.len() as u16);
            bindings.push(binding);

            let canonical_token = canonical_binding_token(descriptor.key);
            let qualified_token = format!(
                "{}@{}.{}",
                canonical_token, descriptor.key.edition_major, descriptor.key.edition_minor
            );

            binding_meta.push(BindingMeta {
                binding,
                key: descriptor.key,
                canonical_token: canonical_token.clone(),
                qualified_token: qualified_token.clone(),
            });
            descriptor_by_binding.push(descriptor);

            let mut selector_aliases = BTreeSet::new();
            for alias in descriptor.selector_binding_aliases.iter().copied() {
                let canonical_alias =
                    canonical_segment(alias, alias).map_err(|_| MetaError::InvalidDescriptor {
                        key: descriptor.key,
                        reason: "selector binding alias is not canonicalizable",
                    })?;
                if selector_aliases.insert(canonical_alias.clone()) {
                    binding_token_index
                        .entry(canonical_alias)
                        .or_default()
                        .push(binding);
                }
            }
            if !selector_aliases.contains(&canonical_token)
                || !selector_aliases.contains(&qualified_token)
            {
                return Err(MetaError::InvalidDescriptor {
                    key: descriptor.key,
                    reason: "selector binding aliases missing canonical tokens",
                });
            }

            let items = build_item_meta(descriptor)?;
            let fields = build_field_meta(descriptor, &items)?;

            let mut item_tokens = BTreeSet::new();
            for item in &items {
                item_tokens.insert(item.token.clone());
            }

            let mut field_lookup: BTreeMap<(String, String), usize> = BTreeMap::new();
            for (field_vec_idx, field) in fields.iter().enumerate() {
                let key = (field.item_token.clone(), field.field_token.clone());
                match field_lookup.get(&key).copied() {
                    Some(existing_idx) => {
                        let existing = &fields[existing_idx];
                        let prefer_new = field.has_runtime_field && !existing.has_runtime_field;
                        if prefer_new {
                            field_lookup.insert(key, field_vec_idx);
                        }
                    }
                    None => {
                        field_lookup.insert(key, field_vec_idx);
                    }
                }
            }

            items_by_binding.push(items);
            fields_by_binding.push(fields);
            item_token_index.push(item_tokens);
            field_token_index.push(field_lookup);
        }

        Ok(Self {
            bindings,
            binding_meta,
            descriptor_by_binding,
            items_by_binding,
            fields_by_binding,
            binding_token_index,
            item_token_index,
            field_token_index,
        })
    }

    pub fn bindings(&self) -> &[BindingRef] {
        &self.bindings
    }

    pub fn binding_meta(&self, binding: BindingRef) -> Option<&BindingMeta> {
        self.binding_meta.get(binding.index())
    }

    pub fn binding_profile(&self, binding: BindingRef) -> Option<ProfileId> {
        self.binding_meta(binding).map(|meta| meta.key.profile)
    }

    pub fn descriptor(&self, binding: BindingRef) -> Option<&'static RuntimeSpecDescriptor> {
        self.descriptor_by_binding.get(binding.index()).copied()
    }

    pub fn items(&self, binding: BindingRef) -> Option<&[ItemMeta]> {
        self.items_by_binding
            .get(binding.index())
            .map(Vec::as_slice)
    }

    pub fn fields(&self, binding: BindingRef) -> Option<&[FieldMeta]> {
        self.fields_by_binding
            .get(binding.index())
            .map(Vec::as_slice)
    }

    pub fn list_selectors(
        &self,
        binding: BindingRef,
    ) -> Result<Vec<SelectorListEntry>, SelectorError> {
        let binding_token = self
            .binding_meta(binding)
            .ok_or_else(|| SelectorError::UnknownBinding {
                token: format!("{binding:?}"),
            })?
            .qualified_token
            .clone();
        let fields = self
            .fields(binding)
            .ok_or_else(|| SelectorError::UnknownBinding {
                token: format!("{binding:?}"),
            })?;
        let mut dedup = BTreeMap::<String, bool>::new();
        for field in fields {
            let metadata_present = field.encoding != FieldEncodingKind::RawBits
                || field.signedness != FieldSignedness::Unknown
                || field.unit.is_some()
                || field.scale_bits.is_some()
                || field.constraints > 0
                || field.bit_len_hint > 0;
            let selector = format!("{binding_token}/{}", field.canonical_path);
            dedup
                .entry(selector)
                .and_modify(|present| *present |= metadata_present)
                .or_insert(metadata_present);
        }
        Ok(dedup
            .into_iter()
            .map(|(canonical_selector, metadata_present)| SelectorListEntry {
                canonical_selector,
                metadata_present,
            })
            .collect())
    }

    pub fn resolve_binding_token(&self, token: &str) -> Result<BindingRef, SelectorError> {
        let canonical = canonical_segment(token, token)?;
        let Some(matches) = self.binding_token_index.get(&canonical) else {
            return Err(SelectorError::UnknownBinding { token: canonical });
        };
        if matches.len() > 1 {
            return Err(SelectorError::AmbiguousSelector {
                token: canonical,
                matches: matches.clone(),
            });
        }
        Ok(matches[0])
    }

    pub fn resolve_binding(&self, binding: Binding) -> Result<BindingRef, SelectorError> {
        let token = format!(
            "CAT{:03}@{}.{}",
            binding.category,
            binding.edition.major(),
            binding.edition.minor()
        );
        self.resolve_binding_token(&token)
    }

    pub fn resolve_field_token(
        &self,
        binding: BindingRef,
        item_token: &str,
        field_token: &str,
    ) -> Result<&FieldMeta, SelectorError> {
        let item = canonical_segment(item_token, item_token)?;
        let field = canonical_field_token(field_token, field_token)?;

        let Some(item_tokens) = self.item_token_index.get(binding.index()) else {
            return Err(SelectorError::UnknownBinding {
                token: format!("{binding:?}"),
            });
        };
        if !item_tokens.contains(&item) {
            return Err(SelectorError::UnknownItem { binding, item });
        }

        let Some(field_lookup) = self.field_token_index.get(binding.index()) else {
            return Err(SelectorError::UnknownBinding {
                token: format!("{binding:?}"),
            });
        };
        let Some(field_vec_idx) = field_lookup.get(&(item.clone(), field.clone())) else {
            return Err(SelectorError::UnknownField {
                binding,
                item,
                field,
            });
        };

        Ok(&self.fields_by_binding[binding.index()][*field_vec_idx])
    }

    pub fn resolve_selector_for_binding(
        &self,
        binding: BindingRef,
        selector: &SelectorPath,
    ) -> Result<&FieldMeta, SelectorError> {
        if let Some(selector_binding_token) = &selector.binding {
            let selector_binding = self.resolve_binding_token(selector_binding_token)?;
            if selector_binding != binding {
                return Err(SelectorError::BindingMismatch {
                    expected: binding,
                    selector: selector_binding,
                    selector_token: selector_binding_token.clone(),
                });
            }
        }

        let relative = self.resolve_field_token(binding, &selector.item, &selector.field_token());
        if relative.is_ok() || selector.binding.is_some() || selector.fields.len() < 2 {
            return relative;
        }

        let selector_binding_token = &selector.item;
        let selector_binding = match self.resolve_binding_token(selector_binding_token) {
            Ok(binding_ref) => binding_ref,
            Err(SelectorError::UnknownBinding { .. }) => return relative,
            Err(other) => return Err(other),
        };
        if selector_binding != binding {
            return Err(SelectorError::BindingMismatch {
                expected: binding,
                selector: selector_binding,
                selector_token: selector_binding_token.clone(),
            });
        }

        let absolute_item = &selector.fields[0];
        let absolute_field = selector.fields[1..].join("/");
        self.resolve_field_token(binding, absolute_item, &absolute_field)
    }

    pub(crate) fn has_self_named_field(&self, binding: BindingRef, item_token: &str) -> bool {
        let Some(field_lookup) = self.field_token_index.get(binding.index()) else {
            return false;
        };
        field_lookup.contains_key(&(item_token.to_owned(), item_token.to_owned()))
    }

    pub(crate) fn suggest_selectors(&self, binding: BindingRef, selector: &str) -> Vec<String> {
        let Ok(listed) = self.list_selectors(binding) else {
            return Vec::new();
        };
        let query = self.normalize_selector_for_suggestion(binding, selector);
        let mut ranked: Vec<(usize, String)> = listed
            .into_iter()
            .map(|entry| {
                (
                    levenshtein_distance(&query, &entry.canonical_selector),
                    entry.canonical_selector,
                )
            })
            .collect();
        ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        ranked
            .into_iter()
            .take(MAX_SELECTOR_SUGGESTIONS)
            .map(|(_, selector)| selector)
            .collect()
    }

    fn normalize_selector_for_suggestion(&self, binding: BindingRef, selector: &str) -> String {
        let canonical = canonical_field_token(selector, selector)
            .unwrap_or_else(|_| selector.trim().to_ascii_uppercase());
        let has_binding_segment = canonical
            .split('/')
            .next()
            .is_some_and(looks_like_binding_token);
        if has_binding_segment {
            return canonical;
        }
        let binding_token = self
            .binding_meta(binding)
            .map(|meta| meta.qualified_token.clone())
            .unwrap_or_else(|| format!("{binding:?}"));
        if canonical.is_empty() {
            binding_token
        } else {
            format!("{binding_token}/{canonical}")
        }
    }
}

fn validate_descriptor_shape(descriptor: &RuntimeSpecDescriptor) -> Result<(), MetaError> {
    if descriptor.item_field_offset.len() != descriptor.item_field_len.len() {
        return Err(MetaError::InvalidDescriptor {
            key: descriptor.key,
            reason: "item field offset/len length mismatch",
        });
    }
    if descriptor.field_id.len() != descriptor.field_bit_offset.len()
        || descriptor.field_id.len() != descriptor.field_bit_len.len()
    {
        return Err(MetaError::InvalidDescriptor {
            key: descriptor.key,
            reason: "field id/bit metadata length mismatch",
        });
    }
    if descriptor.selector_item_tokens.len() != descriptor.item_field_offset.len() {
        return Err(MetaError::InvalidDescriptor {
            key: descriptor.key,
            reason: "selector item token length mismatch",
        });
    }
    if descriptor.selector_item_descriptions.len() != descriptor.item_field_offset.len() {
        return Err(MetaError::InvalidDescriptor {
            key: descriptor.key,
            reason: "selector item description length mismatch",
        });
    }
    if descriptor.selector_field_tokens.len() != descriptor.field_id.len()
        || descriptor.selector_field_paths.len() != descriptor.field_id.len()
    {
        return Err(MetaError::InvalidDescriptor {
            key: descriptor.key,
            reason: "selector field metadata length mismatch",
        });
    }
    let selector_entry_len = descriptor.selector_entry_paths.len();
    if descriptor.selector_entry_item_index.len() != selector_entry_len
        || descriptor.selector_entry_item_tokens.len() != selector_entry_len
        || descriptor.selector_entry_field_tokens.len() != selector_entry_len
        || descriptor.selector_entry_descriptions.len() != selector_entry_len
        || descriptor.selector_entry_runtime_field_ids.len() != selector_entry_len
        || descriptor.selector_entry_encoding.len() != selector_entry_len
        || descriptor.selector_entry_signedness.len() != selector_entry_len
        || descriptor.selector_entry_units.len() != selector_entry_len
        || descriptor.selector_entry_scales.len() != selector_entry_len
        || descriptor.selector_entry_constraints.len() != selector_entry_len
        || descriptor.selector_entry_bit_len_hint.len() != selector_entry_len
        // Load-bearing, not decorative: a short table reads as `false` and would
        // silently stop a repetitive item after its first element.
        || descriptor.selector_entry_repetitive.len() != selector_entry_len
    {
        return Err(MetaError::InvalidDescriptor {
            key: descriptor.key,
            reason: "selector entry metadata length mismatch",
        });
    }
    if descriptor.selector_binding_aliases.is_empty() {
        return Err(MetaError::InvalidDescriptor {
            key: descriptor.key,
            reason: "selector binding aliases are missing",
        });
    }
    if descriptor.fspec_run_frn.len() != descriptor.fspec_run_item_index.len()
        || descriptor.fspec_run_frn.len() != descriptor.fspec_run_fixed_size_bytes.len()
        || descriptor.fspec_run_frn.len() != descriptor.fspec_run_variable.len()
    {
        return Err(MetaError::InvalidDescriptor {
            key: descriptor.key,
            reason: "fspec run metadata length mismatch",
        });
    }
    Ok(())
}

fn build_item_meta(descriptor: &RuntimeSpecDescriptor) -> Result<Vec<ItemMeta>, MetaError> {
    let item_count = descriptor.item_field_offset.len();
    let mut frn_by_item = vec![FRN_ABSENT; item_count];

    for (frn_idx, item_idx) in descriptor.frn_to_item.iter().copied().enumerate() {
        if frn_idx == 0 || item_idx == ITEM_ABSENT {
            continue;
        }
        let item_idx = item_idx as usize;
        if item_idx >= item_count {
            continue;
        }
        if frn_by_item[item_idx] == FRN_ABSENT {
            frn_by_item[item_idx] = frn_idx as u16;
        }
    }

    for (frn, item_idx) in descriptor
        .fspec_run_frn
        .iter()
        .copied()
        .zip(descriptor.fspec_run_item_index.iter().copied())
    {
        if item_idx == ITEM_ABSENT {
            continue;
        }
        let item_idx = item_idx as usize;
        if item_idx >= item_count {
            continue;
        }
        if frn_by_item[item_idx] == FRN_ABSENT {
            frn_by_item[item_idx] = frn;
        }
    }

    let mut items = Vec::with_capacity(item_count);
    for (item_idx, frn) in frn_by_item.iter().copied().enumerate().take(item_count) {
        let selector_token_raw = descriptor.selector_item_tokens[item_idx];
        let token = canonical_segment(selector_token_raw, selector_token_raw).map_err(|_| {
            MetaError::InvalidDescriptor {
                key: descriptor.key,
                reason: "selector item token is not canonicalizable",
            }
        })?;
        let description = {
            let raw = descriptor.selector_item_descriptions[item_idx];
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_owned())
            }
        };
        items.push(ItemMeta {
            item_idx: item_idx as u16,
            frn: if frn == FRN_ABSENT { None } else { Some(frn) },
            token,
            description,
            field_offset: descriptor.item_field_offset[item_idx],
            field_len: descriptor.item_field_len[item_idx],
        });
    }
    Ok(items)
}

fn build_field_meta(
    descriptor: &RuntimeSpecDescriptor,
    items: &[ItemMeta],
) -> Result<Vec<FieldMeta>, MetaError> {
    let mut fixed_bit_layout_by_generated_id = BTreeMap::<u32, (u16, u16)>::new();
    for (idx, generated_field_id) in descriptor.field_id.iter().copied().enumerate() {
        fixed_bit_layout_by_generated_id.insert(
            generated_field_id,
            (
                descriptor.field_bit_offset[idx],
                descriptor.field_bit_len[idx],
            ),
        );
    }

    let selector_count = descriptor.selector_entry_paths.len();
    let mut fields = Vec::with_capacity(selector_count);
    for selector_idx in 0..selector_count {
        let item_idx_raw = descriptor.selector_entry_item_index[selector_idx];
        let Some(item) = items.get(item_idx_raw as usize) else {
            return Err(MetaError::InvalidDescriptor {
                key: descriptor.key,
                reason: "selector entry item index out of bounds",
            });
        };

        let item_token_raw = descriptor.selector_entry_item_tokens[selector_idx];
        let item_token = canonical_segment(item_token_raw, item_token_raw).map_err(|_| {
            MetaError::InvalidDescriptor {
                key: descriptor.key,
                reason: "selector entry item token is not canonicalizable",
            }
        })?;
        let field_token_raw = descriptor.selector_entry_field_tokens[selector_idx];
        let field_token =
            canonical_field_token(field_token_raw, field_token_raw).map_err(|_| {
                MetaError::InvalidDescriptor {
                    key: descriptor.key,
                    reason: "selector entry field token is not canonicalizable",
                }
            })?;
        let canonical_path_raw = descriptor.selector_entry_paths[selector_idx];
        let canonical_path = canonical_field_token(canonical_path_raw, canonical_path_raw)
            .map_err(|_| MetaError::InvalidDescriptor {
                key: descriptor.key,
                reason: "selector entry field path is not canonicalizable",
            })?;
        let description = {
            let raw = descriptor.selector_entry_descriptions[selector_idx];
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_owned())
            }
        };
        if !selector_path_belongs_to_item(&canonical_path, &item_token) {
            return Err(MetaError::InvalidDescriptor {
                key: descriptor.key,
                reason: "selector entry field path does not match item token",
            });
        }

        let generated_field_id = descriptor.selector_entry_runtime_field_ids[selector_idx];
        let has_runtime_field = generated_field_id != RUNTIME_FIELD_ABSENT;
        let runtime_field_id = if has_runtime_field {
            runtime_field_id_for_profile(descriptor.key.profile, generated_field_id).map_err(
                |reason| MetaError::InvalidDescriptor {
                    key: descriptor.key,
                    reason,
                },
            )?
        } else {
            RUNTIME_FIELD_ABSENT
        };
        let (bit_offset, fixed_bit_len) = if has_runtime_field {
            fixed_bit_layout_by_generated_id
                .get(&generated_field_id)
                .copied()
                .unwrap_or((0, 0))
        } else {
            (0, 0)
        };

        let encoding =
            FieldEncodingKind::from_token(descriptor.selector_entry_encoding[selector_idx]);
        let signedness =
            FieldSignedness::from_token(descriptor.selector_entry_signedness[selector_idx]);
        let unit = {
            let raw = descriptor.selector_entry_units[selector_idx];
            if raw.is_empty() {
                None
            } else {
                Some(raw.to_owned())
            }
        };
        let scale_bits = {
            let value = descriptor.selector_entry_scales[selector_idx];
            if value.is_finite() {
                Some(value.to_bits())
            } else {
                None
            }
        };
        let bit_len_hint = descriptor.selector_entry_bit_len_hint[selector_idx];
        let selector_idx =
            u16::try_from(selector_idx).map_err(|_| MetaError::InvalidDescriptor {
                key: descriptor.key,
                reason: "selector entry index exceeds u16 capacity",
            })?;

        fields.push(FieldMeta {
            selector_idx,
            field_idx: selector_idx,
            item_idx: item.item_idx,
            item_token,
            field_token,
            canonical_path,
            description,
            generated_field_id,
            runtime_field_id,
            has_runtime_field,
            bit_offset,
            bit_len: if bit_len_hint != 0 {
                bit_len_hint
            } else {
                fixed_bit_len
            },
            encoding,
            signedness,
            unit,
            scale_bits,
            constraints: descriptor.selector_entry_constraints[usize::from(selector_idx)],
            bit_len_hint,
        });
    }

    fields.sort_by_key(|field| field.selector_idx);
    Ok(fields)
}

fn profile_rank(profile: ProfileId) -> u8 {
    match profile {
        ProfileId::Cat => 0,
        ProfileId::Ref => 1,
    }
}

#[inline(always)]
fn runtime_field_id_for_profile(
    profile: ProfileId,
    generated_field_id: u32,
) -> Result<u32, &'static str> {
    profile_runtime_field_id(profile, generated_field_id)
        .ok_or("generated REF field_id collides with runtime namespace bit")
}

fn spec_sort_key(key: SpecKey) -> (u8, u8, u8, u8) {
    (
        key.category,
        profile_rank(key.profile),
        key.edition_major,
        key.edition_minor,
    )
}
