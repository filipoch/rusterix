macro_rules! define_typed_edition {
    ($module:ident, $generated:path, $generated_raw:path $(, $default_ref_generated:path)? ) => {
        pub mod $module {
            use $generated as generated;
            use $generated_raw as generated_spec;
            $(use $default_ref_generated as default_ref_generated;)?

            typed_generated_runtime_setup!(generated_spec $(, $default_ref_generated)?);

            /// Spec-oriented generated bindings and constants for this exact CAT edition.
            pub mod spec {
                pub use super::generated::spec::*;
            }

            /// Semantic `FRN_*` aliases for this CAT edition.
            pub use generated::semantic_frn as frn;

            /// Owned typed record for this exact CAT edition.
            #[derive(Debug, Clone, PartialEq, Eq)]
            pub struct Record {
                binding: crate::binding::Binding,
                inner: generated::TypedRecord,
            }

            impl Record {
                pub(crate) const fn from_parts(
                    binding: crate::binding::Binding,
                    inner: generated::TypedRecord,
                ) -> Self {
                    Self { binding, inner }
                }

                /// Returns the exact CAT/edition binding carried by this record.
                pub const fn binding(&self) -> crate::binding::Binding {
                    self.binding
                }

                /// Returns the owned raw slot storage backing this record.
                pub fn as_raw(&self) -> &crate::raw::slots::Owned {
                    self.inner.as_raw()
                }

                /// Returns mutable raw slot storage for low-level in-place edits.
                pub fn as_raw_mut(&mut self) -> &mut crate::raw::slots::Owned {
                    self.inner.as_raw_mut()
                }

                /// Consumes this record and returns its owned raw slot storage.
                pub fn into_raw(self) -> crate::raw::slots::Owned {
                    self.inner.into_raw()
                }

                /// Returns a borrow-based typed view over this record.
                pub fn as_ref(&self) -> RecordRef<'_> {
                    RecordRef::from_parts(self.binding, self.inner.as_ref())
                }

                /// Returns the raw encoded payload stored for one FRN, if present.
                pub fn raw_item(&self, frn: u16) -> Option<&[u8]> {
                    self.inner.raw_item(frn)
                }

                typed_ref_record_methods!($($default_ref_generated)?);
            }

            impl core::ops::Deref for Record {
                type Target = generated::TypedRecord;

                fn deref(&self) -> &Self::Target {
                    &self.inner
                }
            }

            impl core::ops::DerefMut for Record {
                fn deref_mut(&mut self) -> &mut Self::Target {
                    &mut self.inner
                }
            }

            typed_record_builder_decl!($($default_ref_generated)?);

            impl Default for RecordBuilder {
                fn default() -> Self {
                    Self::new()
                }
            }

            impl RecordBuilder {
                /// Number of raw slots available in this edition's generated builder.
                pub const SLOT_COUNT: usize = generated::TypedRecordBuilder::SLOT_COUNT;

                /// Returns [`Self::SLOT_COUNT`].
                pub const fn slot_count() -> usize {
                    Self::SLOT_COUNT
                }

                /// Creates a standalone builder bound to this module's exact CAT edition.
                pub fn new() -> Self {
                    Self::from_binding_unchecked(BINDING)
                }

                /// Creates a standalone builder bound to an explicit runtime binding.
                ///
                /// The binding must match this module's category and edition, including
                /// any supported `REF` override.
                pub fn with_binding(
                    binding: crate::binding::Binding,
                ) -> Result<Self, crate::error::BindError> {
                    crate::typed::validate_known_typed_binding(binding, BINDING)?;

                    Ok(Self::from_binding_unchecked(binding))
                }

                /// Returns the exact CAT/edition binding this builder will emit.
                pub const fn binding(&self) -> crate::binding::Binding {
                    self.binding
                }

                pub(crate) fn from_binding_unchecked(binding: crate::binding::Binding) -> Self {
                    typed_record_builder_construct!(
                        binding,
                        generated::TypedRecordBuilder::with_binding(
                            crate::typed::binding_to_generated(binding),
                        )
                        $(, $default_ref_generated)?
                    )
                }

                /// Builds an owned typed record.
                pub fn build(self) -> Record {
                    typed_record_builder_finalize_record!(self $(, $default_ref_generated)?)
                }

                typed_ref_builder_methods!($($default_ref_generated)?);
            }

            impl core::ops::Deref for RecordBuilder {
                type Target = generated::TypedRecordBuilder;

                fn deref(&self) -> &Self::Target {
                    &self.inner
                }
            }

            impl core::ops::DerefMut for RecordBuilder {
                fn deref_mut(&mut self) -> &mut Self::Target {
                    &mut self.inner
                }
            }

            typed_ref_helper_types!($($default_ref_generated)?);

            /// Borrow-based typed view for one record in this exact CAT edition.
            #[derive(Clone, Copy)]
            pub struct RecordRef<'a> {
                binding: crate::binding::Binding,
                inner: generated::TypedRecordRef<'a>,
            }

            impl<'a> RecordRef<'a> {
                /// Creates a borrow-based typed view using this module's exact CAT edition.
                pub fn new(frn_to_raw_item: &'a [Option<&'a [u8]>]) -> Self {
                    Self::from_parts(
                        BINDING,
                        generated::TypedRecordRef::new(
                            crate::typed::binding_to_generated(BINDING),
                            frn_to_raw_item,
                        ),
                    )
                }

                /// Creates a borrow-based typed view using an explicit runtime binding.
                ///
                /// The binding must match this module's category and edition, including
                /// any supported `REF` override.
                pub fn with_binding(
                    binding: crate::binding::Binding,
                    frn_to_raw_item: &'a [Option<&'a [u8]>],
                ) -> Result<Self, crate::error::BindError> {
                    crate::typed::validate_known_typed_binding(binding, BINDING)?;

                    Ok(Self::from_parts(
                        binding,
                        generated::TypedRecordRef::new(
                            crate::typed::binding_to_generated(binding),
                            frn_to_raw_item,
                        ),
                    ))
                }

                pub(crate) const fn from_parts(
                    binding: crate::binding::Binding,
                    inner: generated::TypedRecordRef<'a>,
                ) -> Self {
                    Self { binding, inner }
                }

                /// Returns the exact CAT/edition binding carried by this typed view.
                pub const fn binding(&self) -> crate::binding::Binding {
                    self.binding
                }

                /// Returns the raw encoded payload stored for one FRN, if present.
                pub fn raw_item(&self, frn: u16) -> Option<&'a [u8]> {
                    self.inner.raw_item(frn)
                }
            }

            impl<'a> core::ops::Deref for RecordRef<'a> {
                type Target = generated::TypedRecordRef<'a>;

                fn deref(&self) -> &Self::Target {
                    &self.inner
                }
            }

            /// Marker spec type used by [`Codec`] and [`crate::typed::TypedCodec`].
            #[doc(hidden)]
            #[derive(Debug, Clone, Copy)]
            pub struct Spec;

            impl crate::typed::__private::SealedTypedCodecSpec for Spec {}

            impl crate::typed::__private::TypedCodecSpec for Spec {
                type Record = Record;
                type RecordBuilder = RecordBuilder;
                type RecordRef<'a> = RecordRef<'a>;

                fn from_provider<'a>(
                    binding: crate::binding::Binding,
                    provider: &'a dyn rusterix_generated::typed::TypedRecordProvider,
                ) -> Self::RecordRef<'a> {
                    RecordRef::from_parts(
                        binding,
                        generated::TypedRecordRef::from_provider(
                            crate::typed::binding_to_generated(binding),
                            provider,
                        ),
                    )
                }

                fn from_raw(
                    binding: crate::binding::Binding,
                    record: crate::raw::Record,
                ) -> Self::Record {
                    Record::from_parts(
                        binding,
                        generated::TypedRecord::from_raw_with_binding(
                            crate::typed::binding_to_generated(binding),
                            record.into_slots(),
                        ),
                    )
                }

                fn record_builder(binding: crate::binding::Binding) -> Self::RecordBuilder {
                    RecordBuilder::from_binding_unchecked(binding)
                }

                fn binding(record: &Self::Record) -> crate::binding::Binding {
                    record.binding()
                }

                fn raw_slots(record: &Self::Record) -> &crate::raw::slots::Owned {
                    record.as_raw()
                }
            }

            /// Typed codec bound to this exact CAT edition.
            pub type Codec = crate::typed::TypedCodec<Spec>;

            /// Exact CAT/edition binding represented by this module.
            pub const BINDING: crate::binding::Binding =
                crate::typed::binding_from_generated(generated::BINDING);

            /// Returns [`BINDING`].
            pub const fn binding() -> crate::binding::Binding {
                BINDING
            }

            /// Returns a typed codec bound to this module's exact CAT edition.
            pub fn codec() -> Codec {
                codec_with_options(crate::options::CodecOptions::default())
            }

            /// Returns a typed codec bound to this module's exact CAT edition with explicit options.
            pub fn codec_with_options<O>(options: O) -> Codec
            where
                O: Into<crate::options::CodecOptions>,
            {
                let runtime = crate::runtime::RuntimeRegistry::new(&GENERATED_REGISTRY);
                let bound = runtime
                    .codec_with_options(BINDING, options.into())
                    .expect("generated typed CAT descriptor should be internally consistent");
                crate::typed::TypedCodec::<Spec>::from_untyped(crate::untyped::Codec::from_bound(
                    bound,
                ))
            }

            /// Binds a typed codec for an explicit runtime binding of this category edition.
            pub fn bind(
                binding: crate::binding::Binding,
            ) -> Result<Codec, crate::error::BindError> {
                bind_with_options(binding, crate::options::CodecOptions::default())
            }

            /// Binds a typed codec for an explicit runtime binding of this category edition.
            ///
            /// The binding must match this module's category and edition, including any
            /// supported `REF` override.
            pub fn bind_with_options<O>(
                binding: crate::binding::Binding,
                options: O,
            ) -> Result<Codec, crate::error::BindError>
            where
                O: Into<crate::options::CodecOptions>,
            {
                if !crate::typed::same_cat_edition(binding, BINDING) {
                    return Err(crate::error::BindError::UnknownBinding(binding));
                }

                crate::untyped::bind_with_options(binding, options)
                    .map(crate::typed::TypedCodec::<Spec>::from_untyped)
            }
        }
    };
}
