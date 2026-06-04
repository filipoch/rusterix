use super::{BoundRecordDecoder, decode_stream_blocks, typed_decode_error_with_stream_offset};
use crate::decode::{
    DecodedDataBlockView, decode_records_for_descriptor, decode_records_prefix_for_descriptor,
};
use crate::{
    Binding, BlockDecodeStats, CodecOptions, DecodeError, DecodeEventSink, DecodeReport,
    EventDecodeError, RecordRef, RecordStreamDecodeStats, StreamDecodeStats, TypedDecodeError,
    TypedRecordSink,
};
use rusterix_core::RuntimeSpecDescriptor;

struct FnSink<'f, F> {
    on_record: &'f mut F,
}

impl<'a, 'f, F, E> TypedRecordSink<'a> for FnSink<'f, F>
where
    F: FnMut(RecordRef<'_, 'a>) -> Result<(), E>,
{
    type Error = E;

    fn on_record(&mut self, record: RecordRef<'_, 'a>) -> Result<(), Self::Error> {
        (self.on_record)(record)
    }
}

impl<'spec> BoundRecordDecoder<'spec> {
    pub const fn options(&self) -> CodecOptions {
        self.bound.options()
    }

    pub const fn binding(&self) -> Binding {
        self.bound.binding()
    }

    pub const fn decoder(&self) -> &super::BoundDecoder<'spec> {
        &self.bound
    }

    pub(crate) const fn descriptor(&self) -> &'spec RuntimeSpecDescriptor {
        self.bound.descriptor()
    }

    pub fn decode_events_in_block<S: DecodeEventSink>(
        &self,
        bytes: &[u8],
        sink: &mut S,
    ) -> Result<usize, EventDecodeError<S::Error>> {
        self.bound.decode_events_in_block(bytes, sink)
    }

    pub fn decode_events_in_stream<S: DecodeEventSink>(
        &self,
        bytes: &[u8],
        sink: &mut S,
    ) -> Result<StreamDecodeStats, EventDecodeError<S::Error>> {
        self.bound.decode_events_in_stream(bytes, sink)
    }

    pub fn decode_events_in_block_with_report<S: DecodeEventSink>(
        &self,
        bytes: &[u8],
        sink: &mut S,
    ) -> Result<BlockDecodeStats, EventDecodeError<S::Error>> {
        self.bound.decode_events_in_block_with_report(bytes, sink)
    }

    pub fn decode_view_block<'data>(
        &self,
        bytes: &'data [u8],
    ) -> Result<DecodedDataBlockView<'spec, 'data>, DecodeError> {
        self.bound.decode_view_block(bytes)
    }

    pub fn decode_view_block_with_report<'data>(
        &self,
        bytes: &'data [u8],
    ) -> Result<(DecodedDataBlockView<'spec, 'data>, DecodeReport), DecodeError> {
        self.bound.decode_view_block_with_report(bytes)
    }

    pub fn decode_records_in_block<'a, S>(
        &self,
        bytes: &'a [u8],
        sink: &mut S,
    ) -> Result<usize, TypedDecodeError<S::Error>>
    where
        S: TypedRecordSink<'a>,
    {
        self.decode_records_in_block_with_report(bytes, sink)
            .map(|outcome| outcome.consumed)
    }

    pub fn decode_records_in_stream<'a, S>(
        &self,
        bytes: &'a [u8],
        sink: &mut S,
    ) -> Result<StreamDecodeStats, TypedDecodeError<S::Error>>
    where
        S: TypedRecordSink<'a>,
    {
        decode_stream_blocks(
            bytes,
            |chunk| {
                self.decode_records_prefix_in_block_with_report(chunk, sink)
                    .map(|outcome| outcome.consumed)
            },
            typed_decode_error_with_stream_offset,
            |offset| {
                TypedDecodeError::Decode(DecodeError::new(
                    "decoder consumed zero bytes",
                    self.binding().category,
                    offset,
                ))
            },
        )
    }

    pub fn decode_records_in_stream_with_report<'a, S>(
        &self,
        bytes: &'a [u8],
        sink: &mut S,
    ) -> Result<RecordStreamDecodeStats, TypedDecodeError<S::Error>>
    where
        S: TypedRecordSink<'a>,
    {
        let mut offset = 0usize;
        let mut blocks = 0usize;
        let mut report = DecodeReport::default();
        let estimated_blocks = (bytes.len() / 2000).max(1);
        let mut block_record_counts = Vec::with_capacity(estimated_blocks);

        while offset < bytes.len() {
            let block = self
                .decode_records_prefix_for_block_with_outcome(&bytes[offset..], sink)
                .map_err(|err| typed_decode_error_with_stream_offset(err, offset))?;
            let consumed = block.stats.consumed();
            if consumed == 0 {
                return Err(TypedDecodeError::Decode(DecodeError::new(
                    "decoder consumed zero bytes",
                    self.binding().category,
                    offset,
                )));
            }
            offset += consumed;
            blocks += 1;
            block_record_counts.push(block.record_count);
            report.suppressed_nested_invalid_fspec +=
                block.stats.report().suppressed_nested_invalid_fspec;
            report.ignored_nested_trailing_bytes +=
                block.stats.report().ignored_nested_trailing_bytes;
        }

        Ok(RecordStreamDecodeStats {
            consumed: offset,
            blocks,
            report,
            block_record_counts,
        })
    }

    pub fn decode_records_in_block_with_report<'a, S>(
        &self,
        bytes: &'a [u8],
        sink: &mut S,
    ) -> Result<BlockDecodeStats, TypedDecodeError<S::Error>>
    where
        S: TypedRecordSink<'a>,
    {
        self.decode_records_for_block_with_outcome(bytes, sink)
            .map(|outcome| outcome.stats)
    }

    fn decode_records_for_block_with_outcome<'a, S>(
        &self,
        bytes: &'a [u8],
        sink: &mut S,
    ) -> Result<crate::decode::TypedBlockDecodeOutcome, TypedDecodeError<S::Error>>
    where
        S: TypedRecordSink<'a>,
    {
        decode_records_for_descriptor(self, bytes, sink)
    }

    fn decode_records_prefix_for_block_with_outcome<'a, S>(
        &self,
        bytes: &'a [u8],
        sink: &mut S,
    ) -> Result<crate::decode::TypedBlockDecodeOutcome, TypedDecodeError<S::Error>>
    where
        S: TypedRecordSink<'a>,
    {
        decode_records_prefix_for_descriptor(self, bytes, sink)
    }

    pub(crate) fn decode_records_prefix_in_block_with_report<'a, S>(
        &self,
        bytes: &'a [u8],
        sink: &mut S,
    ) -> Result<BlockDecodeStats, TypedDecodeError<S::Error>>
    where
        S: TypedRecordSink<'a>,
    {
        self.decode_records_prefix_for_block_with_outcome(bytes, sink)
            .map(|outcome| outcome.stats)
    }

    pub fn decode_each_record_in_block<'a, F, E>(
        &self,
        bytes: &'a [u8],
        on_record: F,
    ) -> Result<usize, TypedDecodeError<E>>
    where
        F: FnMut(RecordRef<'_, 'a>) -> Result<(), E>,
    {
        let mut on_record = on_record;

        let mut sink = FnSink {
            on_record: &mut on_record,
        };
        self.decode_records_in_block(bytes, &mut sink)
    }

    pub fn decode_each_record_in_stream<'a, F, E>(
        &self,
        bytes: &'a [u8],
        on_record: F,
    ) -> Result<StreamDecodeStats, TypedDecodeError<E>>
    where
        F: FnMut(RecordRef<'_, 'a>) -> Result<(), E>,
    {
        let mut on_record = on_record;

        let mut sink = FnSink {
            on_record: &mut on_record,
        };
        self.decode_records_in_stream(bytes, &mut sink)
    }

    pub fn decode_each_record_in_stream_with_report<'a, F, E>(
        &self,
        bytes: &'a [u8],
        on_record: F,
    ) -> Result<RecordStreamDecodeStats, TypedDecodeError<E>>
    where
        F: FnMut(RecordRef<'_, 'a>) -> Result<(), E>,
    {
        let mut on_record = on_record;

        let mut sink = FnSink {
            on_record: &mut on_record,
        };
        self.decode_records_in_stream_with_report(bytes, &mut sink)
    }

    pub fn decode_each_record_in_block_with_report<'a, F, E>(
        &self,
        bytes: &'a [u8],
        on_record: F,
    ) -> Result<BlockDecodeStats, TypedDecodeError<E>>
    where
        F: FnMut(RecordRef<'_, 'a>) -> Result<(), E>,
    {
        let mut on_record = on_record;

        let mut sink = FnSink {
            on_record: &mut on_record,
        };
        self.decode_records_in_block_with_report(bytes, &mut sink)
    }
}
