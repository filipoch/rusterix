#![forbid(unsafe_code)]
//! ASTERIX decode/encode with generated typed CAT bindings plus typed/untyped workflow facades.
//!
//! Preferred entry points:
//!
//! - Latest typed modules for normal application code: [`typed::cat048`], [`typed::cat062`], ...
//! - Pinned typed editions when you want an exact spec version: [`typed::editions::cat048::v1_32`]
//! - Explicit untyped binding for dynamic tooling: [`untyped::bind`]
//! - Latest generated untyped edition for a dynamic category: [`untyped::latest`]
//!
//! Surface contract:
//!
//! - [`typed::cat048::Codec`] and the other `typed::catXXX::Codec` aliases are
//!   the default category-bound typed workflow entry points over the generated
//!   CAT bindings.
//! - Generated `typed::catXXX::codec()` entry points are infallible for the
//!   bundled latest and pinned editions.
//! - [`untyped::Codec`] is the raw/event/view facade for one CAT/edition binding.
//! - Prefer typed [`typed::TypedCodec::record_builder`] for normal typed encode
//!   flows. Use [`raw::RecordBuilder`] or [`untyped::Codec::record_builder`]
//!   when you want direct raw item control.
//! - Decoded typed batches expose mutable records, and owned typed records expose
//!   semantic `*_mut()` editors for in-place typed rewrites.
//! - Use [`typed::TypedCodec::project_raw`] or [`typed::TypedCodec::project_ref`]
//!   for projecting already-decoded raw records into typed views.
//! - Use [`typed::TypedCodec::untyped`] when you need raw/view/event helpers.
//! - Binding and edition parse types live under [`binding`].
//!
//! Choose an API:
//!
//! - Normal typed application code: start with [`typed::cat048::codec`] or
//!   another `typed::catXXX::codec`, then prefer
//!   [`typed::TypedCodec::record_builder`] for encode flows.
//! - Standalone typed builders without a codec: use
//!   `typed::catXXX::RecordBuilder::new()` or `with_binding(...)`.
//! - Dynamic tooling or raw rewrite: start with [`untyped::latest`] or
//!   [`untyped::bind`] and use [`untyped::Codec`] directly.
//! - Mixed workflows: start typed, then bridge through
//!   [`typed::TypedCodec::project_raw`], [`typed::TypedCodec::project_ref`], or
//!   [`typed::TypedCodec::untyped`] only where raw/view/event helpers are needed.
//!
//! Typical flows:
//!
//! ```rust
//! let codec = rusterix::untyped::latest(48)?;
//! # Ok::<(), rusterix::error::BindError>(())
//! ```
//!
//! ```rust
//! let codec = rusterix::untyped::bind("CAT048 v1.32".parse()?)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```rust
//! use rusterix::typed::cat048;
//!
//! let codec = cat048::codec();
//! # let _ = codec;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```rust
//! use std::convert::Infallible;
//! use rusterix::typed::cat048;
//!
//! let codec = cat048::codec();
//! let bytes = [];
//! codec.for_each_record_in_stream(&bytes, |record| {
//!     let _ = record.time_of_day().and_then(|item| item.seconds());
//!     Ok::<(), Infallible>(())
//! })?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```rust
//! use rusterix::typed::cat048;
//!
//! let codec = cat048::codec();
//! let mut record = codec.record_builder();
//! record.data_source_identifier().set_sac(0xAA)?.set_sic(0xBB)?;
//! record.time_of_day().set_seconds(0.0)?;
//! let _encoded = codec.encode_block(&[record.build()])?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```rust
//! use rusterix::typed::cat048;
//!
//! let codec = cat048::codec();
//! let mut record = codec.record_builder();
//! record.time_of_day().set_seconds(1.0)?;
//! let input = codec.encode_block(&[
//!     record.build(),
//! ])?;
//! let mut decoded = codec.decode_block(&input)?;
//! for record in decoded.records_mut() {
//!     record.time_of_day_mut().set_seconds(0.0)?;
//! }
//! let _encoded = codec.encode_block(decoded.records())?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```rust
//! use rusterix::typed::cat048::frn::{FRN_DATA_SOURCE_IDENTIFIER, FRN_TIME_OF_DAY};
//!
//! let codec = rusterix::untyped::latest(48)?;
//! let mut record = codec.record_builder();
//! record.set_item_raw(FRN_DATA_SOURCE_IDENTIFIER, [0xAA, 0xBB])?;
//! record.set_item_raw(FRN_TIME_OF_DAY, [0x01, 0x02, 0x03])?;
//! let _encoded = codec.encode_block(&[record.build()])?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```rust
//! use rusterix::typed::cat048;
//!
//! let codec = cat048::codec();
//! let record = codec.record_builder().build();
//! let _ = record.time_of_day();
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

#[cfg(feature = "meta")]
pub use rusterix_meta as meta;

use rusterix_runtime::{BoundCodec, RuntimeRegistry};

/// Binding and edition types.
pub mod binding {
    pub use rusterix_runtime::{Binding, BindingParseError, Edition, EditionParseError};
}

/// Public error types.
pub mod error {
    pub use crate::typed::TypedProjectionError;
    pub use rusterix_generated::typed::TypedEncodeError;
    pub use rusterix_runtime::{
        BindError, DecodeError, EncodeError, EventDecodeError, RawRecordBuildError,
        TypedDecodeError,
    };
}

/// Public policy/options types.
pub mod options {
    pub use rusterix_runtime::{CodecOptions, InvalidFspecPolicy, NestedTypedPolicy};
}

/// Runtime registry entry point for advanced usage.
pub mod runtime {
    pub use rusterix_runtime::{
        BoundCodec, BoundDecoder, BoundEncoder, BoundRecordDecoder, RuntimeRegistry,
    };
}

/// Decode/event/view types grouped under a single namespace.
pub mod decode {
    pub use rusterix_runtime::{
        BitSliceView, BlockDecodeStats, DecodeEventSink, DecodeReport, DecodedBlock,
        DecodedDataBlockView, DecodedOwnedBlock, DecodedStream, ProfileId, RecordRef,
        RecordStreamDecodeStats, StreamDecodeStats,
    };
}

/// Raw record builders and record-centric raw types.
pub mod raw {
    pub use rusterix_runtime::{
        RawRecord as Record, RawRecordBuildError, RawRecordBuilder as RecordBuilder,
    };

    /// Low-level slot storage escape hatches.
    pub mod slots {
        pub use rusterix_runtime::{OwnedRawRecordSlots as Owned, RawRecordSlots as Ref};
    }
}

fn bind_untyped_with_options<O>(
    binding: binding::Binding,
    options: O,
) -> Result<untyped::Codec, error::BindError>
where
    O: Into<options::CodecOptions>,
{
    let runtime = RuntimeRegistry::default_generated();
    let options = options.into();
    runtime
        .codec_with_options(binding, options)
        .map(untyped::Codec::from_bound)
}

fn bind_latest_untyped_with_options<O>(
    category: u8,
    options: O,
) -> Result<untyped::Codec, error::BindError>
where
    O: Into<options::CodecOptions>,
{
    let runtime = RuntimeRegistry::default_generated();
    let binding = runtime
        .latest_cat_binding(category)
        .ok_or(error::BindError::UnknownCategory(category))?;
    runtime
        .codec_with_options(binding, options.into())
        .map(untyped::Codec::from_bound)
}

/// Untyped binding helpers for dynamic/raw workflows.
pub mod untyped {
    use super::BoundCodec;
    use crate::{binding, decode, error, options, raw, runtime};

    /// Untyped decode/encode facade for one CAT/edition binding.
    #[derive(Debug)]
    pub struct Codec {
        codec: BoundCodec<'static>,
    }

    impl Codec {
        pub(crate) const fn from_bound(codec: BoundCodec<'static>) -> Self {
            Self { codec }
        }

        /// Returns the CAT/edition binding this codec is bound to.
        pub const fn binding(&self) -> binding::Binding {
            self.codec.binding()
        }

        /// Returns codec options captured at bind time.
        pub const fn options(&self) -> options::CodecOptions {
            self.codec.options()
        }

        /// Advanced escape hatch to the underlying bound runtime codec.
        pub const fn bound(&self) -> &runtime::BoundCodec<'static> {
            &self.codec
        }

        /// Advanced runtime decoder for view/event-oriented decode.
        pub const fn decoder(&self) -> &runtime::BoundDecoder<'static> {
            self.codec.record_decoder().decoder()
        }

        /// Advanced runtime record decoder for borrow-based record iteration.
        pub const fn record_decoder(&self) -> &runtime::BoundRecordDecoder<'static> {
            self.codec.record_decoder()
        }

        /// Advanced runtime encoder for raw slot-oriented encode flows.
        pub const fn encoder(&self) -> &runtime::BoundEncoder<'static> {
            self.codec.encoder()
        }

        /// Decodes one ASTERIX block into owned raw records.
        pub fn decode_block(
            &self,
            bytes: &[u8],
        ) -> Result<decode::DecodedBlock, error::DecodeError> {
            self.codec.decode_block(bytes)
        }

        /// Decodes consecutive ASTERIX blocks until input is consumed.
        pub fn decode_stream(
            &self,
            bytes: &[u8],
        ) -> Result<decode::DecodedStream, error::DecodeError> {
            self.codec.decode_stream(bytes)
        }

        /// Decodes one block and emits event callbacks into the sink.
        pub fn decode_events_in_block<S: decode::DecodeEventSink>(
            &self,
            bytes: &[u8],
            sink: &mut S,
        ) -> Result<decode::BlockDecodeStats, error::EventDecodeError<S::Error>> {
            self.decoder()
                .decode_events_in_block_with_report(bytes, sink)
        }

        /// Decodes consecutive blocks and emits event callbacks into the sink.
        pub fn decode_events_in_stream<S: decode::DecodeEventSink>(
            &self,
            bytes: &[u8],
            sink: &mut S,
        ) -> Result<decode::StreamDecodeStats, error::EventDecodeError<S::Error>> {
            self.decoder().decode_events_in_stream(bytes, sink)
        }

        /// Decodes one block into a borrow-based data view.
        pub fn decode_view_block<'data>(
            &self,
            bytes: &'data [u8],
        ) -> Result<decode::DecodedDataBlockView<'static, 'data>, error::DecodeError> {
            self.decoder().decode_view_block(bytes)
        }

        /// Decodes one block and invokes a closure for each borrow-based record ref.
        pub fn for_each_record_in_block<'data, F, E>(
            &self,
            bytes: &'data [u8],
            on_record: F,
        ) -> Result<decode::BlockDecodeStats, error::TypedDecodeError<E>>
        where
            F: FnMut(decode::RecordRef<'_, 'data>) -> Result<(), E>,
        {
            self.record_decoder()
                .decode_each_record_in_block_with_report(bytes, on_record)
        }

        /// Decodes consecutive blocks and invokes a closure for each borrow-based record ref.
        pub fn for_each_record_in_stream<'data, F, E>(
            &self,
            bytes: &'data [u8],
            on_record: F,
        ) -> Result<decode::StreamDecodeStats, error::TypedDecodeError<E>>
        where
            F: FnMut(decode::RecordRef<'_, 'data>) -> Result<(), E>,
        {
            self.record_decoder()
                .decode_each_record_in_stream(bytes, on_record)
        }

        /// Creates a raw record builder bound to this codec's CAT/edition.
        pub fn record_builder(&self) -> raw::RecordBuilder {
            raw::RecordBuilder::new(self.binding())
        }

        /// Encodes owned raw records as a single ASTERIX block.
        pub fn encode_block(&self, records: &[raw::Record]) -> Result<Vec<u8>, error::EncodeError> {
            self.codec.encode_block(records)
        }

        /// Encodes owned raw records into an existing output buffer.
        pub fn encode_block_into(
            &self,
            records: &[raw::Record],
            out: &mut Vec<u8>,
        ) -> Result<(), error::EncodeError> {
            self.codec.encode_block_into(records, out)
        }

        /// Encodes raw-record slot storage as a single ASTERIX block.
        pub fn encode_block_slots(
            &self,
            records: &[raw::slots::Owned],
        ) -> Result<Vec<u8>, error::EncodeError> {
            self.codec.encode_block_slots(records)
        }

        /// Encodes raw-record slot storage into an existing output buffer.
        pub fn encode_block_slots_into(
            &self,
            records: &[raw::slots::Owned],
            out: &mut Vec<u8>,
        ) -> Result<(), error::EncodeError> {
            self.codec.encode_block_slots_into(records, out)
        }

        /// Encodes a previously decoded owned stream.
        pub fn encode_stream(
            &self,
            stream: &decode::DecodedStream,
        ) -> Result<Vec<u8>, error::EncodeError> {
            self.codec.encode_decoded(stream)
        }
    }

    /// Binds one untyped codec for an explicit CAT/edition binding.
    pub fn bind(binding: binding::Binding) -> Result<Codec, error::BindError> {
        bind_with_options(binding, options::CodecOptions::default())
    }

    /// Binds one untyped codec for an explicit CAT/edition binding with explicit options.
    pub fn bind_with_options<O>(
        binding: binding::Binding,
        options: O,
    ) -> Result<Codec, error::BindError>
    where
        O: Into<options::CodecOptions>,
    {
        super::bind_untyped_with_options(binding, options)
    }

    /// Binds one untyped codec to the latest generated CAT edition for a category.
    pub fn latest(category: u8) -> Result<Codec, error::BindError> {
        latest_with_options(category, options::CodecOptions::default())
    }

    /// Binds one untyped codec to the latest generated CAT edition for a category with explicit options.
    pub fn latest_with_options<O>(category: u8, options: O) -> Result<Codec, error::BindError>
    where
        O: Into<options::CodecOptions>,
    {
        super::bind_latest_untyped_with_options(category, options)
    }
}

/// Generated typed API plus typed-runtime helpers.
pub mod typed;
