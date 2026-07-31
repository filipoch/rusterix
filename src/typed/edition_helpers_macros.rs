macro_rules! typed_ref_record_methods {
    () => {};
    ($_default_ref_generated:path) => {
        /// Returns a mutable editor for the Reserved Expansion Field item.
        pub fn re_mut(&mut self) -> ReEditor<'_> {
            ReEditor { parent: self }
        }

        /// Alias for [`Self::re_mut`].
        pub fn reserved_expansion_field_mut(&mut self) -> ReEditor<'_> {
            self.re_mut()
        }
    };
}

macro_rules! typed_ref_builder_methods {
    () => {};
    ($_default_ref_generated:path) => {
        /// Returns a builder helper for the Reserved Expansion Field item.
        pub fn re(&mut self) -> ReBuilder<'_> {
            ReBuilder { parent: self }
        }

        /// Alias for [`Self::re`].
        pub fn reserved_expansion_field(&mut self) -> ReBuilder<'_> {
            self.re()
        }
    };
}

macro_rules! typed_record_builder_decl {
    () => {
        /// Standalone builder for owned typed records in this exact CAT edition.
        #[derive(Debug, Clone)]
        pub struct RecordBuilder {
            binding: crate::binding::Binding,
            inner: generated::TypedRecordBuilder,
        }
    };
    ($_default_ref_generated:path) => {
        /// Standalone builder for owned typed records in this exact CAT edition.
        #[derive(Debug, Clone)]
        pub struct RecordBuilder {
            binding: crate::binding::Binding,
            inner: generated::TypedRecordBuilder,
            re_override: Option<Vec<u8>>,
        }
    };
}

macro_rules! typed_record_builder_construct {
    ($binding:expr, $inner:expr) => {
        Self {
            binding: $binding,
            inner: $inner,
        }
    };
    ($binding:expr, $inner:expr, $_default_ref_generated:path) => {
        Self {
            binding: $binding,
            inner: $inner,
            re_override: None,
        }
    };
}

macro_rules! typed_record_builder_finalize_record {
    ($builder:ident) => {
        Record::from_parts($builder.binding, $builder.inner.build())
    };
    ($builder:ident, $_default_ref_generated:path) => {{
        let mut record = Record::from_parts($builder.binding, $builder.inner.build());
        if let Some(raw) = $builder.re_override {
            crate::typed::set_raw_item(record.inner.as_raw_mut(), spec::FRN_RE, raw)
                .expect("validated RE override should fit in raw slot storage");
        }
        record
    }};
}

macro_rules! typed_ref_helper_types {
    () => {};
    ($_default_ref_generated:path) => {
        /// Builder helper for the Reserved Expansion Field item.
        #[derive(Debug)]
        pub struct ReBuilder<'a> {
            parent: &'a mut RecordBuilder,
        }

        impl<'a> core::ops::Deref for ReBuilder<'a> {
            type Target = RecordBuilder;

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
            /// Sets the raw encoded Reserved Expansion Field payload.
            pub fn set_raw(
                &mut self,
                raw: impl AsRef<[u8]>,
            ) -> Result<&mut Self, crate::typed::TypedEncodeError> {
                let raw = raw.as_ref();
                if raw.is_empty() {
                    return Err(crate::typed::TypedEncodeError::EmptyRawItem);
                }
                crate::typed::validate_raw_item_len(raw.len())?;
                self.parent.re_override = Some(raw.to_vec());
                Ok(self)
            }

            /// Encodes a typed nested REF record into this Reserved Expansion Field.
            pub fn set_nested<Nested>(
                &mut self,
                nested: Nested,
            ) -> Result<&mut Self, crate::typed::TypedEncodeError>
            where
                Nested: crate::typed::__private::TypedRefPayload,
            {
                let framed = crate::typed::encode_nested_ref_item(self.parent.binding, nested)?;
                self.parent.re_override = Some(framed);
                Ok(self)
            }
        }

        /// Mutable editor for the Reserved Expansion Field item on an existing record.
        #[derive(Debug)]
        pub struct ReEditor<'a> {
            parent: &'a mut Record,
        }

        impl<'a> core::ops::Deref for ReEditor<'a> {
            type Target = Record;

            fn deref(&self) -> &Self::Target {
                self.parent
            }
        }

        impl<'a> core::ops::DerefMut for ReEditor<'a> {
            fn deref_mut(&mut self) -> &mut Self::Target {
                self.parent
            }
        }

        impl<'a> ReEditor<'a> {
            /// Replaces the Reserved Expansion Field with a raw encoded payload.
            pub fn set_raw(
                &mut self,
                raw: impl AsRef<[u8]>,
            ) -> Result<&mut Self, crate::typed::TypedEncodeError> {
                let raw = raw.as_ref();
                if raw.is_empty() {
                    return Err(crate::typed::TypedEncodeError::EmptyRawItem);
                }
                crate::typed::set_raw_item(self.parent.inner.as_raw_mut(), spec::FRN_RE, raw)?;
                Ok(self)
            }

            /// Replaces the Reserved Expansion Field with an encoded typed nested REF record.
            pub fn set_nested<Nested>(
                &mut self,
                nested: Nested,
            ) -> Result<&mut Self, crate::typed::TypedEncodeError>
            where
                Nested: crate::typed::__private::TypedRefPayload,
            {
                let framed = crate::typed::encode_nested_ref_item(self.parent.binding, nested)?;
                crate::typed::set_raw_item(self.parent.inner.as_raw_mut(), spec::FRN_RE, framed)?;
                Ok(self)
            }
        }
    };
}

macro_rules! typed_generated_runtime_consts {
    ($generated_raw:ident) => {
        const GENERATED_NESTED_COUPLINGS: &[rusterix_core::NestedDecodeCoupling] = &[];
        const GENERATED_DESCRIPTOR: rusterix_core::RuntimeSpecDescriptor =
            rusterix_core::RuntimeSpecDescriptor {
                key: rusterix_core::SpecKey {
                    category: $generated_raw::SPEC_CATEGORY,
                    edition_major: $generated_raw::SPEC_EDITION_MAJOR,
                    edition_minor: $generated_raw::SPEC_EDITION_MINOR,
                    profile: rusterix_core::ProfileId::Cat,
                },
                fspec_dispatch_lut: $generated_raw::FSPEC_DISPATCH_LUT,
                frn_to_item: $generated_raw::FRN_TO_ITEM,
                uap_cases: $generated_raw::UAP_CASES,
                uap_selector: $generated_raw::UAP_SELECTOR,
                fspec_run_frn: $generated_raw::FSPEC_RUN_FRN,
                fspec_run_item_index: $generated_raw::FSPEC_RUN_ITEM_INDEX,
                fspec_run_fixed_size_bytes: $generated_raw::FSPEC_RUN_FIXED_SIZE_BYTES,
                fspec_run_variable: $generated_raw::FSPEC_RUN_VARIABLE,
                item_field_offset: $generated_raw::ITEM_FIELD_OFFSET,
                item_field_len: $generated_raw::ITEM_FIELD_LEN,
                field_id: $generated_raw::FIELD_ID,
                field_bit_offset: $generated_raw::FIELD_BIT_OFFSET,
                field_bit_len: $generated_raw::FIELD_BIT_LEN,
                selector_binding_aliases: &[],
                selector_item_tokens: $generated_raw::SELECTOR_ITEM_TOKEN,
                selector_item_descriptions: $generated_raw::SELECTOR_ITEM_DESCRIPTION,
                selector_field_tokens: $generated_raw::SELECTOR_FIELD_TOKEN,
                selector_field_paths: $generated_raw::SELECTOR_FIELD_PATH,
                selector_entry_item_index: $generated_raw::SELECTOR_ENTRY_ITEM_INDEX,
                selector_entry_item_tokens: $generated_raw::SELECTOR_ENTRY_ITEM_TOKEN,
                selector_entry_field_tokens: $generated_raw::SELECTOR_ENTRY_FIELD_TOKEN,
                selector_entry_paths: $generated_raw::SELECTOR_ENTRY_PATH,
                selector_entry_descriptions: $generated_raw::SELECTOR_ENTRY_DESCRIPTION,
                selector_entry_runtime_field_ids: $generated_raw::SELECTOR_ENTRY_RUNTIME_FIELD_ID,
                selector_entry_encoding: $generated_raw::SELECTOR_ENTRY_ENCODING,
                selector_entry_signedness: $generated_raw::SELECTOR_ENTRY_SIGNEDNESS,
                selector_entry_units: $generated_raw::SELECTOR_ENTRY_UNIT,
                selector_entry_scales: $generated_raw::SELECTOR_ENTRY_SCALE,
                selector_entry_constraints: $generated_raw::SELECTOR_ENTRY_CONSTRAINTS,
                selector_entry_bit_len_hint: $generated_raw::SELECTOR_ENTRY_BIT_LEN_HINT,
                selector_entry_repetitive: $generated_raw::SELECTOR_ENTRY_REPETITIVE,
                selector_project_element_bits: $generated_raw::selector_project_element_bits,
                decode_variable_item_boundary: $generated_raw::decode_variable_item_boundary,
                nested_couplings: GENERATED_NESTED_COUPLINGS,
            };
        const GENERATED_REGISTRY: rusterix_generated::registry::GeneratedRegistry =
            rusterix_generated::registry::GeneratedRegistry {
                descriptors: &[GENERATED_DESCRIPTOR],
                fingerprint_sha256: [0; 32],
                table_format_version: 0,
                source_ref: generated_spec::SPEC_PATH,
            };
    };
    ($generated_raw:ident, $default_ref_generated:ident) => {
        const GENERATED_NESTED_COUPLINGS: &[rusterix_core::NestedDecodeCoupling] =
            &[rusterix_core::NestedDecodeCoupling {
                trigger_frn: spec::FRN_RE,
                trigger_item_idx: $generated_raw::FRN_TO_ITEM[spec::FRN_RE as usize],
                framing: rusterix_core::NestedPayloadFraming::Len8,
                nested_key: rusterix_core::SpecKey {
                    category: $default_ref_generated::SPEC_CATEGORY,
                    edition_major: $default_ref_generated::SPEC_EDITION_MAJOR,
                    edition_minor: $default_ref_generated::SPEC_EDITION_MINOR,
                    profile: rusterix_core::ProfileId::Ref,
                },
            }];
        const GENERATED_DEFAULT_REF_DESCRIPTOR: rusterix_core::RuntimeSpecDescriptor =
            rusterix_core::RuntimeSpecDescriptor {
                key: rusterix_core::SpecKey {
                    category: $default_ref_generated::SPEC_CATEGORY,
                    edition_major: $default_ref_generated::SPEC_EDITION_MAJOR,
                    edition_minor: $default_ref_generated::SPEC_EDITION_MINOR,
                    profile: rusterix_core::ProfileId::Ref,
                },
                fspec_dispatch_lut: $default_ref_generated::FSPEC_DISPATCH_LUT,
                frn_to_item: $default_ref_generated::FRN_TO_ITEM,
                uap_cases: $default_ref_generated::UAP_CASES,
                uap_selector: $default_ref_generated::UAP_SELECTOR,
                fspec_run_frn: $default_ref_generated::FSPEC_RUN_FRN,
                fspec_run_item_index: $default_ref_generated::FSPEC_RUN_ITEM_INDEX,
                fspec_run_fixed_size_bytes: $default_ref_generated::FSPEC_RUN_FIXED_SIZE_BYTES,
                fspec_run_variable: $default_ref_generated::FSPEC_RUN_VARIABLE,
                item_field_offset: $default_ref_generated::ITEM_FIELD_OFFSET,
                item_field_len: $default_ref_generated::ITEM_FIELD_LEN,
                field_id: $default_ref_generated::FIELD_ID,
                field_bit_offset: $default_ref_generated::FIELD_BIT_OFFSET,
                field_bit_len: $default_ref_generated::FIELD_BIT_LEN,
                selector_binding_aliases: &[],
                selector_item_tokens: $default_ref_generated::SELECTOR_ITEM_TOKEN,
                selector_item_descriptions: $default_ref_generated::SELECTOR_ITEM_DESCRIPTION,
                selector_field_tokens: $default_ref_generated::SELECTOR_FIELD_TOKEN,
                selector_field_paths: $default_ref_generated::SELECTOR_FIELD_PATH,
                selector_entry_item_index: $default_ref_generated::SELECTOR_ENTRY_ITEM_INDEX,
                selector_entry_item_tokens: $default_ref_generated::SELECTOR_ENTRY_ITEM_TOKEN,
                selector_entry_field_tokens: $default_ref_generated::SELECTOR_ENTRY_FIELD_TOKEN,
                selector_entry_paths: $default_ref_generated::SELECTOR_ENTRY_PATH,
                selector_entry_descriptions: $default_ref_generated::SELECTOR_ENTRY_DESCRIPTION,
                selector_entry_runtime_field_ids:
                    $default_ref_generated::SELECTOR_ENTRY_RUNTIME_FIELD_ID,
                selector_entry_encoding: $default_ref_generated::SELECTOR_ENTRY_ENCODING,
                selector_entry_signedness: $default_ref_generated::SELECTOR_ENTRY_SIGNEDNESS,
                selector_entry_units: $default_ref_generated::SELECTOR_ENTRY_UNIT,
                selector_entry_scales: $default_ref_generated::SELECTOR_ENTRY_SCALE,
                selector_entry_constraints: $default_ref_generated::SELECTOR_ENTRY_CONSTRAINTS,
                selector_entry_bit_len_hint: $default_ref_generated::SELECTOR_ENTRY_BIT_LEN_HINT,
                selector_entry_repetitive: $default_ref_generated::SELECTOR_ENTRY_REPETITIVE,
                selector_project_element_bits: $default_ref_generated::selector_project_element_bits,
                decode_variable_item_boundary: $default_ref_generated::decode_variable_item_boundary,
                nested_couplings: &[],
            };
        const GENERATED_DESCRIPTOR: rusterix_core::RuntimeSpecDescriptor =
            rusterix_core::RuntimeSpecDescriptor {
                key: rusterix_core::SpecKey {
                    category: $generated_raw::SPEC_CATEGORY,
                    edition_major: $generated_raw::SPEC_EDITION_MAJOR,
                    edition_minor: $generated_raw::SPEC_EDITION_MINOR,
                    profile: rusterix_core::ProfileId::Cat,
                },
                fspec_dispatch_lut: $generated_raw::FSPEC_DISPATCH_LUT,
                frn_to_item: $generated_raw::FRN_TO_ITEM,
                uap_cases: $generated_raw::UAP_CASES,
                uap_selector: $generated_raw::UAP_SELECTOR,
                fspec_run_frn: $generated_raw::FSPEC_RUN_FRN,
                fspec_run_item_index: $generated_raw::FSPEC_RUN_ITEM_INDEX,
                fspec_run_fixed_size_bytes: $generated_raw::FSPEC_RUN_FIXED_SIZE_BYTES,
                fspec_run_variable: $generated_raw::FSPEC_RUN_VARIABLE,
                item_field_offset: $generated_raw::ITEM_FIELD_OFFSET,
                item_field_len: $generated_raw::ITEM_FIELD_LEN,
                field_id: $generated_raw::FIELD_ID,
                field_bit_offset: $generated_raw::FIELD_BIT_OFFSET,
                field_bit_len: $generated_raw::FIELD_BIT_LEN,
                selector_binding_aliases: &[],
                selector_item_tokens: $generated_raw::SELECTOR_ITEM_TOKEN,
                selector_item_descriptions: $generated_raw::SELECTOR_ITEM_DESCRIPTION,
                selector_field_tokens: $generated_raw::SELECTOR_FIELD_TOKEN,
                selector_field_paths: $generated_raw::SELECTOR_FIELD_PATH,
                selector_entry_item_index: $generated_raw::SELECTOR_ENTRY_ITEM_INDEX,
                selector_entry_item_tokens: $generated_raw::SELECTOR_ENTRY_ITEM_TOKEN,
                selector_entry_field_tokens: $generated_raw::SELECTOR_ENTRY_FIELD_TOKEN,
                selector_entry_paths: $generated_raw::SELECTOR_ENTRY_PATH,
                selector_entry_descriptions: $generated_raw::SELECTOR_ENTRY_DESCRIPTION,
                selector_entry_runtime_field_ids: $generated_raw::SELECTOR_ENTRY_RUNTIME_FIELD_ID,
                selector_entry_encoding: $generated_raw::SELECTOR_ENTRY_ENCODING,
                selector_entry_signedness: $generated_raw::SELECTOR_ENTRY_SIGNEDNESS,
                selector_entry_units: $generated_raw::SELECTOR_ENTRY_UNIT,
                selector_entry_scales: $generated_raw::SELECTOR_ENTRY_SCALE,
                selector_entry_constraints: $generated_raw::SELECTOR_ENTRY_CONSTRAINTS,
                selector_entry_bit_len_hint: $generated_raw::SELECTOR_ENTRY_BIT_LEN_HINT,
                selector_entry_repetitive: $generated_raw::SELECTOR_ENTRY_REPETITIVE,
                selector_project_element_bits: $generated_raw::selector_project_element_bits,
                decode_variable_item_boundary: $generated_raw::decode_variable_item_boundary,
                nested_couplings: GENERATED_NESTED_COUPLINGS,
            };
        const GENERATED_REGISTRY: rusterix_generated::registry::GeneratedRegistry =
            rusterix_generated::registry::GeneratedRegistry {
                descriptors: &[GENERATED_DESCRIPTOR, GENERATED_DEFAULT_REF_DESCRIPTOR],
                fingerprint_sha256: [0; 32],
                table_format_version: 0,
                source_ref: generated_spec::SPEC_PATH,
            };
    };
}

macro_rules! typed_generated_runtime_setup {
    ($generated_raw:ident) => {
        typed_generated_runtime_consts!($generated_raw);
    };
    ($generated_raw:ident, $default_ref_generated:path) => {
        typed_generated_runtime_consts!($generated_raw, default_ref_generated);
    };
}
