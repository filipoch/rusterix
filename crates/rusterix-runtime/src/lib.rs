#![deny(unsafe_code)]
//! Runtime binding, decode, encode, and record-view helpers over generated ASTERIX tables.

/// BDS normalization and semantic decoding helpers.
pub mod bds;
mod binding;
mod bound;
mod codec;
mod decode;
mod error;
mod record;
mod registry;
mod surface;

pub use binding::{BindError, Binding, BindingParseError, Edition, EditionParseError};
pub use bound::{BoundDecoder, BoundEncoder, BoundRecordDecoder};
pub(crate) use bound::{
    decode_error_with_stream_offset, normalize_binding_for_default_ref,
    validate_raw_record_bindings,
};
pub use codec::{BoundCodec, DecodedBlock, DecodedOwnedBlock, DecodedStream};
pub use decode::DecodedDataBlockView;
pub(crate) use decode::{
    DecodedFrnDispatchEntry, ResolvedDispatchCase, ResolvedNestedDescriptor, ResolvedUapSelector,
    annotate_decoded_dispatch_entry_nested_metadata, build_decoded_dispatch_entries,
    build_nested_descriptor_lookup, resolve_uap_cases_and_selector,
};
#[cfg(test)]
pub(crate) use decode::{
    ItemLayout, RecordLayout, emit_field_callbacks, emit_field_callbacks_for_profile,
    parse_fspec_presence,
};
pub use error::{DecodeError, EncodeError};
pub use record::{
    EventDecodeError, RawRecord, RawRecordBuildError, RawRecordBuilder, RawRecordSlots, RecordRef,
    TypedDecodeError, TypedNestedItemRef, TypedRecordSink, TypedRecordView,
};
pub use registry::RuntimeRegistry;
pub use rusterix_core::ProfileId;
pub use rusterix_generated::typed::OwnedRawRecordSlots;
pub use surface::{
    BitSliceView, BlockDecodeStats, CodecOptions, DecodeEventSink, DecodeReport,
    InvalidFspecPolicy, NestedTypedPolicy, RecordStreamDecodeStats, StreamDecodeStats,
};

const BLOCK_HEADER_LEN: usize = 3;
// Keep this aligned with OwnedRawRecordSlots' u64 presence bitmap: slot 0 is
// reserved, leaving FRN 1..=63 and therefore at most 9 FSPEC bytes.
const MAX_FSPEC_BYTES_SUPPORTED: usize = 9;
const MAX_PRESENT_FRNS: usize = MAX_FSPEC_BYTES_SUPPORTED * 7;
const FRN_MISSING_SENTINEL: u16 = u16::MAX;
const FSPEC_UNDEFINED_FRN_CONTEXT: &str = "FSPEC sets undefined FRN";
const FSPEC_SPARE_UNDEFINED_FRN_CONTEXT: &str = "FSPEC sets spare/undefined FRN";
const FSPEC_RFS_FRN_CONTEXT: &str = "FSPEC sets RFS FRN";

#[cfg(test)]
mod tests;
