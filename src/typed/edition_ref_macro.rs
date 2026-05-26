macro_rules! define_typed_reference_edition {
    ($module:ident, $generated:path) => {
        pub mod $module {
            use $generated as generated;

            /// Spec-oriented generated bindings and constants for this exact REF edition.
            pub mod spec {
                pub use super::generated::spec::*;
            }

            /// Semantic `FRN_*` aliases for this REF edition.
            pub use generated::semantic_frn as frn;

            /// Owned typed REF record for this exact edition.
            #[derive(Debug, Clone, PartialEq, Eq)]
            pub struct Record {
                binding: crate::typed::RefBinding,
                inner: generated::TypedRecord,
            }

            impl Record {
                pub(crate) const fn from_parts(
                    binding: crate::typed::RefBinding,
                    inner: generated::TypedRecord,
                ) -> Self {
                    Self { binding, inner }
                }

                /// Returns the exact REF binding carried by this record.
                pub const fn binding(&self) -> crate::typed::RefBinding {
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

            impl crate::typed::__private::SealedTypedRefPayload for Record {}

            impl crate::typed::__private::TypedRefPayload for Record {
                fn ref_binding(&self) -> crate::typed::RefBinding {
                    self.binding
                }

                fn into_raw_slots(self) -> crate::raw::slots::Owned {
                    self.into_raw()
                }
            }

            /// Standalone builder for owned typed REF records in this exact edition.
            #[derive(Debug, Clone)]
            pub struct RecordBuilder {
                binding: crate::typed::RefBinding,
                inner: generated::TypedRecordBuilder,
            }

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

                /// Creates a standalone builder bound to this module's exact REF edition.
                pub fn new() -> Self {
                    Self {
                        binding: BINDING,
                        inner: generated::TypedRecordBuilder::new(),
                    }
                }

                /// Returns the exact REF binding this builder will emit.
                pub const fn binding(&self) -> crate::typed::RefBinding {
                    self.binding
                }

                /// Builds an owned typed REF record.
                pub fn build(self) -> Record {
                    Record::from_parts(self.binding, self.inner.build())
                }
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

            impl crate::typed::__private::SealedTypedRefPayload for RecordBuilder {}

            impl crate::typed::__private::TypedRefPayload for RecordBuilder {
                fn ref_binding(&self) -> crate::typed::RefBinding {
                    self.binding
                }

                fn into_raw_slots(self) -> crate::raw::slots::Owned {
                    self.build().into_raw()
                }
            }

            /// Borrow-based typed view for one record in this exact REF edition.
            #[derive(Clone, Copy)]
            pub struct RecordRef<'a> {
                binding: crate::typed::RefBinding,
                inner: generated::TypedRecordRef<'a>,
            }

            impl<'a> RecordRef<'a> {
                /// Creates a borrow-based typed REF view using this module's exact edition.
                pub fn new(frn_to_raw_item: &'a [Option<&'a [u8]>]) -> Self {
                    Self::from_parts(
                        BINDING,
                        generated::TypedRecordRef::new(
                            crate::typed::ref_binding_to_generated(BINDING),
                            frn_to_raw_item,
                        ),
                    )
                }

                pub(crate) const fn from_parts(
                    binding: crate::typed::RefBinding,
                    inner: generated::TypedRecordRef<'a>,
                ) -> Self {
                    Self { binding, inner }
                }

                /// Returns the exact REF binding carried by this typed view.
                pub const fn binding(&self) -> crate::typed::RefBinding {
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

            /// Exact REF binding represented by this module.
            pub const BINDING: crate::typed::RefBinding =
                crate::typed::ref_binding_from_generated(generated::BINDING);

            /// Returns [`BINDING`].
            pub const fn binding() -> crate::typed::RefBinding {
                BINDING
            }
        }
    };
}
