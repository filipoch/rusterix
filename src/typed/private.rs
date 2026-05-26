pub trait SealedTypedCodecSpec {}
pub trait SealedTypedRefPayload {}

pub trait TypedRefPayload: SealedTypedRefPayload + Sized {
    fn ref_binding(&self) -> super::RefBinding;

    fn into_raw_slots(self) -> crate::raw::slots::Owned;
}

pub trait TypedCodecSpec: SealedTypedCodecSpec {
    type Record;
    type RecordBuilder;
    type RecordRef<'a>;

    fn from_provider<'a>(
        binding: crate::binding::Binding,
        provider: &'a dyn rusterix_generated::typed::TypedRecordProvider,
    ) -> Self::RecordRef<'a>;

    fn from_raw(binding: crate::binding::Binding, record: crate::raw::Record) -> Self::Record;

    fn record_builder(binding: crate::binding::Binding) -> Self::RecordBuilder;

    fn binding(record: &Self::Record) -> crate::binding::Binding;

    fn raw_slots(record: &Self::Record) -> &crate::raw::slots::Owned;
}
