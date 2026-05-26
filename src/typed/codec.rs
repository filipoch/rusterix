use core::convert::Infallible;
use core::marker::PhantomData;

use super::{__private, DecodedTypedBlock, DecodedTypedStream};

struct OwnedTypedRecordCollector<Spec>
where
    Spec: __private::TypedCodecSpec,
{
    records: Vec<Spec::Record>,
}

impl<'a, Spec> rusterix_runtime::TypedRecordSink<'a> for OwnedTypedRecordCollector<Spec>
where
    Spec: __private::TypedCodecSpec,
{
    type Error = Infallible;

    fn on_record(&mut self, record: crate::decode::RecordRef<'_, 'a>) -> Result<(), Self::Error> {
        let binding = record.binding();
        let raw = crate::raw::Record::new(binding, record.to_owned_slots());
        self.records.push(Spec::from_raw(binding, raw));
        Ok(())
    }
}

pub(crate) fn same_cat_edition(
    actual: crate::binding::Binding,
    expected: crate::binding::Binding,
) -> bool {
    actual.category == expected.category && actual.edition == expected.edition
}

fn same_binding(actual: crate::binding::Binding, expected: crate::binding::Binding) -> bool {
    actual == expected
}

pub(crate) fn validate_known_typed_binding(
    actual: crate::binding::Binding,
    expected: crate::binding::Binding,
) -> Result<(), crate::error::BindError> {
    if !same_cat_edition(actual, expected) {
        return Err(crate::error::BindError::UnknownBinding(actual));
    }

    crate::untyped::bind(actual).map(|_| ())
}

fn typed_projection_error(
    expected: crate::binding::Binding,
    actual: crate::binding::Binding,
) -> crate::error::TypedProjectionError {
    crate::typed::TypedProjectionError { expected, actual }
}

/// Category-bound typed workflow layer over the generated typed bindings.
///
/// This wrapper is narrower than [`crate::untyped::Codec`]. Event-oriented decode
/// and other raw escape hatches stay on the untyped codec and remain reachable
/// through [`TypedCodec::untyped`].
#[derive(Debug)]
pub struct TypedCodec<Spec> {
    inner: crate::untyped::Codec,
    _spec: PhantomData<fn() -> Spec>,
}

impl<Spec> TypedCodec<Spec> {
    pub(crate) const fn from_untyped(inner: crate::untyped::Codec) -> Self {
        Self {
            inner,
            _spec: PhantomData,
        }
    }

    /// Returns the exact CAT/edition binding this typed codec is bound to.
    pub const fn binding(&self) -> crate::binding::Binding {
        self.inner.binding()
    }

    /// Returns codec options captured at bind time.
    pub const fn options(&self) -> crate::options::CodecOptions {
        self.inner.options()
    }

    /// Returns the matching untyped codec for raw/view/event-oriented workflows.
    pub const fn untyped(&self) -> &crate::untyped::Codec {
        &self.inner
    }

    /// Consumes this typed codec and returns the matching untyped codec.
    pub fn into_untyped(self) -> crate::untyped::Codec {
        self.inner
    }
}

impl<Spec> TypedCodec<Spec>
where
    Spec: __private::TypedCodecSpec,
{
    fn raw_records_for_encode<'a>(
        &self,
        records: &'a [Spec::Record],
        context: &'static str,
    ) -> Result<Vec<&'a crate::raw::slots::Owned>, crate::error::EncodeError> {
        let expected = self.binding();
        let mut raw_records = Vec::with_capacity(records.len());
        for record in records {
            if !same_binding(Spec::binding(record), expected) {
                return Err(crate::error::EncodeError::simple(
                    context,
                    expected.category,
                ));
            }
            raw_records.push(Spec::raw_slots(record));
        }
        Ok(raw_records)
    }

    /// Projects an owned/raw record through this typed codec's category-local typed facade.
    pub fn project_raw<'record>(
        &self,
        record: &'record crate::raw::Record,
    ) -> Result<Spec::RecordRef<'record>, crate::error::TypedProjectionError> {
        let expected = self.binding();
        let actual = record.binding();
        if !same_binding(actual, expected) {
            return Err(typed_projection_error(expected, actual));
        }
        Ok(Spec::from_provider(actual, record))
    }

    /// Projects a decoded borrow-based record ref through this typed codec's category-local typed facade.
    pub fn project_ref<'record, 'data>(
        &self,
        record: &'record crate::decode::RecordRef<'_, 'data>,
    ) -> Result<Spec::RecordRef<'record>, crate::error::TypedProjectionError> {
        let expected = self.binding();
        let actual = record.binding();
        if !same_binding(actual, expected) {
            return Err(typed_projection_error(expected, actual));
        }
        Ok(Spec::from_provider(actual, record))
    }

    /// Returns the primary safe CAT record builder bound to this codec's exact runtime binding.
    pub fn record_builder(&self) -> Spec::RecordBuilder {
        Spec::record_builder(self.binding())
    }

    /// Decodes one ASTERIX block into owned typed records.
    pub fn decode_block(
        &self,
        bytes: &[u8],
    ) -> Result<DecodedTypedBlock<Spec::Record>, crate::error::DecodeError> {
        let decoded = self.inner.decode_block(bytes)?;
        let binding = decoded.binding();
        Ok(DecodedTypedBlock {
            binding,
            consumed: decoded.consumed(),
            report: decoded.report(),
            records: decoded
                .into_records()
                .into_iter()
                .map(|record| Spec::from_raw(binding, record))
                .collect(),
        })
    }

    /// Decodes consecutive ASTERIX blocks into an owned typed stream.
    ///
    /// The returned stream preserves original block framing for
    /// [`DecodedTypedStream::blocks`] and [`Self::encode_stream`].
    pub fn decode_stream(
        &self,
        bytes: &[u8],
    ) -> Result<DecodedTypedStream<Spec::Record>, crate::error::DecodeError> {
        let binding = self.binding();
        let mut sink = OwnedTypedRecordCollector::<Spec> {
            records: Vec::new(),
        };
        let decoded = self
            .inner
            .record_decoder()
            .decode_records_in_stream_with_report(bytes, &mut sink)?;
        Ok(DecodedTypedStream {
            binding,
            consumed: decoded.consumed(),
            report: decoded.report(),
            block_record_counts: decoded.block_record_counts().to_vec(),
            records: sink.records,
        })
    }

    /// Encodes caller-supplied typed records as a single ASTERIX block.
    ///
    /// Every record must match this codec's exact binding.
    pub fn encode_block(
        &self,
        records: &[Spec::Record],
    ) -> Result<Vec<u8>, crate::error::EncodeError> {
        let raw_records = self.raw_records_for_encode(records, "record binding mismatch")?;
        self.inner.encoder().encode_block_slot_refs(&raw_records)
    }

    /// Encodes caller-supplied typed records into an existing output buffer.
    ///
    /// Every record must match this codec's exact binding.
    pub fn encode_block_into(
        &self,
        records: &[Spec::Record],
        out: &mut Vec<u8>,
    ) -> Result<(), crate::error::EncodeError> {
        let raw_records = self.raw_records_for_encode(records, "record binding mismatch")?;
        self.inner
            .encoder()
            .encode_block_slot_refs_into(&raw_records, out)
    }

    /// Encodes a previously decoded typed stream as consecutive ASTERIX blocks.
    pub fn encode_stream(
        &self,
        stream: &DecodedTypedStream<Spec::Record>,
    ) -> Result<Vec<u8>, crate::error::EncodeError> {
        let mut out = Vec::with_capacity(stream.consumed());
        self.encode_stream_into(stream, &mut out)?;
        Ok(out)
    }

    /// Encodes multiple caller-constructed typed blocks as a consecutive ASTERIX stream.
    pub fn encode_blocks(
        &self,
        blocks: &[&[Spec::Record]],
    ) -> Result<Vec<u8>, crate::error::EncodeError> {
        let mut out = Vec::new();
        self.encode_blocks_into(blocks, &mut out)?;
        Ok(out)
    }

    /// Encodes multiple caller-constructed typed blocks into an existing output buffer.
    pub fn encode_blocks_into(
        &self,
        blocks: &[&[Spec::Record]],
        out: &mut Vec<u8>,
    ) -> Result<(), crate::error::EncodeError> {
        let start = out.len();
        let result = (|| -> Result<(), crate::error::EncodeError> {
            for records in blocks {
                let raw_records =
                    self.raw_records_for_encode(records, "record binding mismatch")?;
                self.inner
                    .encoder()
                    .encode_block_slot_refs_into(&raw_records, out)?;
            }
            Ok(())
        })();
        if let Err(err) = result {
            out.truncate(start);
            return Err(err);
        }
        Ok(())
    }

    /// Encodes a previously decoded typed stream into an existing output buffer.
    ///
    /// The stream binding and preserved block framing must match this codec.
    pub fn encode_stream_into(
        &self,
        stream: &DecodedTypedStream<Spec::Record>,
        out: &mut Vec<u8>,
    ) -> Result<(), crate::error::EncodeError> {
        if !same_binding(stream.binding(), self.binding()) {
            return Err(crate::error::EncodeError::simple(
                "decoded stream binding mismatch",
                self.binding().category,
            ));
        }

        if stream.block_record_counts.is_empty() {
            return if stream.records.is_empty() {
                Ok(())
            } else {
                Err(crate::error::EncodeError::simple(
                    "decoded stream record framing mismatch",
                    self.binding().category,
                ))
            };
        }

        let start = out.len();
        let result = (|| -> Result<(), crate::error::EncodeError> {
            let expected = self.binding();
            // Reuse a single Vec for raw record references across all blocks,
            // avoiding millions of small allocations in stream encoding.
            let mut raw_records: Vec<&crate::raw::slots::Owned> = Vec::new();
            let mut record_start = 0usize;
            for &block_record_count in &stream.block_record_counts {
                let record_end = record_start.checked_add(block_record_count).ok_or(
                    crate::error::EncodeError::simple(
                        "decoded stream record framing overflow",
                        self.binding().category,
                    ),
                )?;
                let records = stream.records.get(record_start..record_end).ok_or(
                    crate::error::EncodeError::simple(
                        "decoded stream record framing mismatch",
                        self.binding().category,
                    ),
                )?;
                raw_records.clear();
                raw_records.reserve(records.len());
                for record in records {
                    if !same_binding(Spec::binding(record), expected) {
                        return Err(crate::error::EncodeError::simple(
                            "decoded stream record binding mismatch",
                            expected.category,
                        ));
                    }
                    raw_records.push(Spec::raw_slots(record));
                }
                self.inner
                    .encoder()
                    .encode_block_slot_refs_into(&raw_records, out)?;
                record_start = record_end;
            }

            if record_start != stream.records.len() {
                return Err(crate::error::EncodeError::simple(
                    "decoded stream record framing mismatch",
                    self.binding().category,
                ));
            }

            Ok(())
        })();
        if let Err(err) = result {
            out.truncate(start);
            return Err(err);
        }
        Ok(())
    }

    /// Decodes one block and invokes a closure for each borrow-based typed record.
    ///
    /// This avoids building owned typed records when callback-based processing is
    /// sufficient.
    pub fn for_each_record_in_block<F, E>(
        &self,
        bytes: &[u8],
        on_record: F,
    ) -> Result<crate::decode::BlockDecodeStats, crate::error::TypedDecodeError<E>>
    where
        F: FnMut(Spec::RecordRef<'_>) -> Result<(), E>,
    {
        let mut on_record = on_record;
        self.inner.for_each_record_in_block(bytes, |record| {
            on_record(Spec::from_provider(record.binding(), &record))
        })
    }

    /// Decodes consecutive blocks and invokes a closure for each borrow-based typed record.
    ///
    /// This avoids building owned typed records when callback-based processing is
    /// sufficient.
    pub fn for_each_record_in_stream<F, E>(
        &self,
        bytes: &[u8],
        on_record: F,
    ) -> Result<crate::decode::StreamDecodeStats, crate::error::TypedDecodeError<E>>
    where
        F: FnMut(Spec::RecordRef<'_>) -> Result<(), E>,
    {
        let mut on_record = on_record;
        self.inner.for_each_record_in_stream(bytes, |record| {
            on_record(Spec::from_provider(record.binding(), &record))
        })
    }
}
