use crate::bound::ResolvedBinding;
use crate::{
    BindError, Binding, BoundCodec, BoundDecoder, BoundEncoder, BoundRecordDecoder, CodecOptions,
    DecodedFrnDispatchEntry, NestedTypedPolicy, ResolvedDispatchCase, ResolvedNestedDescriptor,
    ResolvedUapSelector, annotate_decoded_dispatch_entry_nested_metadata,
    build_decoded_dispatch_entries, build_nested_descriptor_lookup, resolve_uap_cases_and_selector,
};
use rusterix_core::{ProfileId, RuntimeSpecDescriptor, SpecKey};
use rusterix_generated::registry::{GeneratedRegistry, REGISTRY};

/// Registry-backed factory for binding-specific runtime decoders and encoders.
#[derive(Debug, Clone, Copy)]
pub struct RuntimeRegistry<'a> {
    pub(crate) generated: &'a GeneratedRegistry,
}

impl RuntimeRegistry<'static> {
    pub fn default_generated() -> Self {
        Self::new(&REGISTRY)
    }
}

struct PrimaryBindContext<'spec> {
    descriptor: &'spec RuntimeSpecDescriptor,
    decoded_dispatch_entries: Box<[DecodedFrnDispatchEntry]>,
    resolved_uap_cases: Box<[ResolvedDispatchCase]>,
    resolved_uap_selector: Option<ResolvedUapSelector>,
}

struct NestedBindContext<'spec> {
    nested_descriptors: Vec<ResolvedNestedDescriptor<'spec>>,
    unresolved_nested_by_item_idx: Option<Vec<bool>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NestedBindPolicy {
    Strict,
    LenientTrackUnresolved,
}

impl<'a> RuntimeRegistry<'a> {
    pub const fn new(generated: &'a GeneratedRegistry) -> Self {
        Self { generated }
    }

    pub const fn generated(&self) -> &'a GeneratedRegistry {
        self.generated
    }

    pub fn latest_cat_binding(&self, category: u8) -> Option<Binding> {
        self.generated
            .descriptors
            .iter()
            .filter(|descriptor| {
                descriptor.key.profile == ProfileId::Cat && descriptor.key.category == category
            })
            .max_by_key(|descriptor| (descriptor.key.edition_major, descriptor.key.edition_minor))
            .map(|descriptor| {
                Binding::cat(
                    descriptor.key.category,
                    descriptor.key.edition_major,
                    descriptor.key.edition_minor,
                )
            })
    }

    pub fn encoder<B>(&self, binding: B) -> Result<BoundEncoder<'a>, BindError>
    where
        B: Into<Binding>,
    {
        self.encoder_with_options(binding, CodecOptions::default())
    }

    pub fn encoder_with_options<B, O>(
        &self,
        binding: B,
        options: O,
    ) -> Result<BoundEncoder<'a>, BindError>
    where
        B: Into<Binding>,
        O: Into<CodecOptions>,
    {
        let binding = binding.into();
        let options = options.into();
        let nested_policy = nested_bind_policy_for_typed_policy(options.nested_policy());
        let resolved = self.build_resolved_binding(binding, nested_policy)?;
        Ok(BoundEncoder {
            binding,
            resolved,
            options,
        })
    }

    pub fn decoder<B>(&self, binding: B) -> Result<BoundDecoder<'a>, BindError>
    where
        B: Into<Binding>,
    {
        self.decoder_with_options(binding, CodecOptions::default())
    }

    pub fn decoder_with_options<B, O>(
        &self,
        binding: B,
        options: O,
    ) -> Result<BoundDecoder<'a>, BindError>
    where
        B: Into<Binding>,
        O: Into<CodecOptions>,
    {
        let binding = binding.into();
        let options = options.into();
        let nested_policy = nested_bind_policy_for_typed_policy(options.nested_policy());
        let resolved = self.build_resolved_binding(binding, nested_policy)?;
        Ok(BoundDecoder {
            binding,
            resolved,
            options,
        })
    }

    pub fn record_decoder<B>(&self, binding: B) -> Result<BoundRecordDecoder<'a>, BindError>
    where
        B: Into<Binding>,
    {
        self.record_decoder_with_options(binding, CodecOptions::default())
    }

    pub fn record_decoder_with_options<B, O>(
        &self,
        binding: B,
        options: O,
    ) -> Result<BoundRecordDecoder<'a>, BindError>
    where
        B: Into<Binding>,
        O: Into<CodecOptions>,
    {
        let binding = binding.into();
        let options = options.into();
        let resolved =
            self.build_resolved_binding(binding, NestedBindPolicy::LenientTrackUnresolved)?;
        let bound = BoundDecoder {
            binding,
            resolved,
            options,
        };
        let record_frn_upper_bound = bound
            .resolved_uap_cases()
            .iter()
            .flat_map(|case| case.decoded_dispatch_entries.iter().map(|entry| entry.frn))
            .max()
            .unwrap_or(0);

        Ok(BoundRecordDecoder {
            bound,
            record_frn_upper_bound,
        })
    }

    pub fn codec<B>(&self, binding: B) -> Result<BoundCodec<'a>, BindError>
    where
        B: Into<Binding>,
    {
        self.codec_with_options(binding, CodecOptions::default())
    }

    pub fn codec_with_options<B, O>(
        &self,
        binding: B,
        options: O,
    ) -> Result<BoundCodec<'a>, BindError>
    where
        B: Into<Binding>,
        O: Into<CodecOptions>,
    {
        let binding = binding.into();
        let options = options.into();
        let decoder = self.record_decoder_with_options(binding, options)?;
        let encoder = self.encoder_with_options(binding, options)?;
        Ok(BoundCodec {
            decoder,
            encoder,
            options,
        })
    }

    fn build_resolved_binding(
        &self,
        binding: Binding,
        nested_policy: NestedBindPolicy,
    ) -> Result<ResolvedBinding<'a>, BindError> {
        let mut primary = self.build_primary_bind_context(binding)?;
        let nested = self.resolve_nested_descriptors_with_policy(
            binding,
            primary.descriptor,
            primary.decoded_dispatch_entries.len(),
            nested_policy,
        )?;
        let nested_descriptor_indexes = Self::apply_nested_metadata_with_policy(
            binding,
            primary.descriptor,
            primary.decoded_dispatch_entries.as_mut(),
            primary.resolved_uap_cases.as_mut(),
            &nested.nested_descriptors,
            nested.unresolved_nested_by_item_idx.as_deref(),
        )?;

        Ok(ResolvedBinding {
            descriptor: primary.descriptor,
            resolved_uap_cases: primary.resolved_uap_cases,
            resolved_uap_selector: primary.resolved_uap_selector,
            nested_descriptors: nested.nested_descriptors.into_boxed_slice(),
            nested_descriptor_indexes,
        })
    }

    fn descriptor_for_key(&self, key: SpecKey) -> Option<&'a RuntimeSpecDescriptor> {
        self.generated
            .descriptors
            .iter()
            .find(|descriptor| descriptor.key == key)
    }

    fn build_primary_bind_context(
        &self,
        binding: Binding,
    ) -> Result<PrimaryBindContext<'a>, BindError> {
        let descriptor = self
            .descriptor_for_key(SpecKey {
                category: binding.category,
                edition_major: binding.edition.major(),
                edition_minor: binding.edition.minor(),
                profile: ProfileId::Cat,
            })
            .ok_or(BindError::UnknownBinding(binding))?;
        let dispatch_build = build_decoded_dispatch_entries(descriptor)
            .map_err(|error| invalid_descriptor_error(binding, error))?;
        let resolved_uap = resolve_uap_cases_and_selector(descriptor)
            .map_err(|error| invalid_descriptor_error(binding, error))?;

        Ok(PrimaryBindContext {
            descriptor,
            decoded_dispatch_entries: dispatch_build.entries,
            resolved_uap_cases: resolved_uap.cases,
            resolved_uap_selector: resolved_uap.selector,
        })
    }

    fn resolve_nested_descriptors_with_policy(
        &self,
        binding: Binding,
        descriptor: &'a RuntimeSpecDescriptor,
        dispatch_entry_len: usize,
        policy: NestedBindPolicy,
    ) -> Result<NestedBindContext<'a>, BindError> {
        let allow_missing_nested = matches!(policy, NestedBindPolicy::LenientTrackUnresolved);
        let strict_requested_ref_lookup = matches!(policy, NestedBindPolicy::Strict);

        let mut unresolved_nested_by_item_idx = if allow_missing_nested {
            Some(vec![false; dispatch_entry_len])
        } else {
            None
        };
        let mut nested_descriptors = Vec::with_capacity(descriptor.nested_couplings.len());
        let (requested_ref_descriptor, requested_ref_descriptor_found) =
            if let Some(ref_edition) = binding.ref_edition {
                let requested_ref_key = SpecKey {
                    category: binding.category,
                    edition_major: ref_edition.major(),
                    edition_minor: ref_edition.minor(),
                    profile: ProfileId::Ref,
                };
                match self.descriptor_for_key(requested_ref_key) {
                    Some(descriptor) => (Some(descriptor), true),
                    None if strict_requested_ref_lookup => {
                        return Err(BindError::UnknownBinding(binding));
                    }
                    None => (None, false),
                }
            } else {
                (None, false)
            };
        let mut applied_ref_override = false;

        for coupling in descriptor.nested_couplings {
            let nested_descriptor = if coupling.nested_key.profile == ProfileId::Ref {
                if let Some(ref_descriptor) = requested_ref_descriptor {
                    applied_ref_override = true;
                    Some(ref_descriptor)
                } else if binding.ref_edition.is_some() {
                    None
                } else {
                    self.descriptor_for_key(coupling.nested_key)
                }
            } else {
                self.descriptor_for_key(coupling.nested_key)
            };

            if let Some(nested_descriptor) = nested_descriptor {
                let nested_build = build_decoded_dispatch_entries(nested_descriptor)
                    .map_err(|error| invalid_descriptor_error(binding, error))?;
                nested_descriptors.push(ResolvedNestedDescriptor {
                    trigger_frn: coupling.trigger_frn,
                    trigger_item_idx: coupling.trigger_item_idx,
                    framing: coupling.framing,
                    descriptor: nested_descriptor,
                    decoded_dispatch_entries: nested_build.entries,
                });
                continue;
            }

            if !allow_missing_nested {
                return Err(BindError::UnknownBinding(binding));
            }

            let Some(unresolved) = unresolved_nested_by_item_idx.as_mut() else {
                return Err(invalid_descriptor_error(
                    binding,
                    crate::DecodeError::new(
                        "missing unresolved nested tracking state",
                        binding.category,
                        crate::BLOCK_HEADER_LEN,
                    ),
                ));
            };
            let coupling_item_idx = usize::from(coupling.trigger_item_idx);
            if coupling_item_idx >= unresolved.len() {
                return Err(invalid_descriptor_error(
                    binding,
                    crate::DecodeError::new(
                        "nested trigger item index out of bounds",
                        binding.category,
                        crate::BLOCK_HEADER_LEN,
                    )
                    .with_frn(coupling.trigger_frn)
                    .with_item(coupling.trigger_item_idx),
                ));
            }
            unresolved[coupling_item_idx] = true;
        }

        if binding.ref_edition.is_some() && requested_ref_descriptor_found && !applied_ref_override
        {
            return Err(BindError::UnknownBinding(binding));
        }

        Ok(NestedBindContext {
            nested_descriptors,
            unresolved_nested_by_item_idx,
        })
    }

    fn apply_nested_metadata_with_policy(
        binding: Binding,
        descriptor: &RuntimeSpecDescriptor,
        decoded_dispatch_entries: &mut [DecodedFrnDispatchEntry],
        resolved_uap_cases: &mut [ResolvedDispatchCase],
        nested_descriptors: &[ResolvedNestedDescriptor<'a>],
        unresolved_nested_by_item_idx: Option<&[bool]>,
    ) -> Result<Box<[u16]>, BindError> {
        let (nested_descriptor_ranges_by_item_idx, nested_descriptor_indexes) =
            build_nested_descriptor_lookup(
                descriptor,
                decoded_dispatch_entries,
                nested_descriptors,
            )
            .map_err(|error| invalid_descriptor_error(binding, error))?;
        annotate_decoded_dispatch_entry_nested_metadata(
            decoded_dispatch_entries,
            nested_descriptor_ranges_by_item_idx.as_ref(),
            unresolved_nested_by_item_idx,
            descriptor.key.category,
        )
        .map_err(|error| invalid_descriptor_error(binding, error))?;
        for case in resolved_uap_cases.iter_mut() {
            annotate_decoded_dispatch_entry_nested_metadata(
                case.decoded_dispatch_entries.as_mut(),
                nested_descriptor_ranges_by_item_idx.as_ref(),
                unresolved_nested_by_item_idx,
                descriptor.key.category,
            )
            .map_err(|error| invalid_descriptor_error(binding, error))?;
        }
        Ok(nested_descriptor_indexes)
    }
}

const fn invalid_descriptor_error(binding: Binding, error: crate::DecodeError) -> BindError {
    BindError::InvalidDescriptor { binding, error }
}

const fn nested_bind_policy_for_typed_policy(policy: NestedTypedPolicy) -> NestedBindPolicy {
    match policy {
        NestedTypedPolicy::RawFallback => NestedBindPolicy::LenientTrackUnresolved,
        NestedTypedPolicy::RequireTyped => NestedBindPolicy::Strict,
    }
}
