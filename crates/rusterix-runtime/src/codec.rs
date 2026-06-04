use crate::{
    Binding, BoundEncoder, BoundRecordDecoder, CodecOptions, DecodeError, DecodeReport,
    EncodeError, OwnedRawRecordSlots, RawRecord, RecordRef, TypedDecodeError, TypedRecordSink,
    decode_error_with_stream_offset, normalize_binding_for_default_ref,
    validate_raw_record_bindings,
};
use std::convert::Infallible;

/// Symmetric decode/encode codec bound to a single CAT/edition.
#[derive(Debug)]
pub struct BoundCodec<'spec> {
    pub(crate) decoder: BoundRecordDecoder<'spec>,
    pub(crate) encoder: BoundEncoder<'spec>,
    pub(crate) options: CodecOptions,
}

/// Owned records decoded by `BoundCodec::decode_stream`.
#[derive(Debug)]
pub struct DecodedStream {
    binding: Binding,
    consumed: usize,
    blocks: usize,
    report: DecodeReport,
    block_record_counts: Vec<usize>,
    records: Vec<RawRecord>,
}

/// Owned records decoded by `BoundCodec::decode_block`.
#[derive(Debug)]
pub struct DecodedBlock {
    binding: Binding,
    consumed: usize,
    report: DecodeReport,
    records: Vec<RawRecord>,
}

/// Borrowed block view yielded when iterating decoded stream blocks.
#[derive(Debug, Clone, Copy)]
pub struct DecodedOwnedBlock<'a> {
    binding: Binding,
    records: &'a [RawRecord],
}

impl DecodedStream {
    pub const fn binding(&self) -> Binding {
        self.binding
    }

    pub const fn category(&self) -> u8 {
        self.binding.category
    }

    pub const fn consumed(&self) -> usize {
        self.consumed
    }

    pub const fn block_count(&self) -> usize {
        self.blocks
    }

    pub const fn report(&self) -> DecodeReport {
        self.report
    }

    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn records(&self) -> &[RawRecord] {
        &self.records
    }

    pub fn records_mut(&mut self) -> &mut [RawRecord] {
        &mut self.records
    }

    pub fn block_record_counts(&self) -> &[usize] {
        &self.block_record_counts
    }

    pub fn blocks(&self) -> impl Iterator<Item = DecodedOwnedBlock<'_>> + '_ {
        let mut start = 0usize;
        let binding = self.binding;
        self.block_record_counts.iter().map(move |&record_count| {
            let end = start + record_count;
            let block = DecodedOwnedBlock {
                binding,
                records: &self.records[start..end],
            };
            start = end;
            block
        })
    }

    pub fn into_records(self) -> Vec<RawRecord> {
        self.records
    }
}

impl DecodedBlock {
    pub const fn binding(&self) -> Binding {
        self.binding
    }

    pub const fn category(&self) -> u8 {
        self.binding.category
    }

    pub const fn consumed(&self) -> usize {
        self.consumed
    }

    pub const fn report(&self) -> DecodeReport {
        self.report
    }

    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn records(&self) -> &[RawRecord] {
        &self.records
    }

    pub fn records_mut(&mut self) -> &mut [RawRecord] {
        &mut self.records
    }

    pub fn into_records(self) -> Vec<RawRecord> {
        self.records
    }
}

impl<'a> IntoIterator for &'a DecodedStream {
    type Item = &'a RawRecord;
    type IntoIter = core::slice::Iter<'a, RawRecord>;

    fn into_iter(self) -> Self::IntoIter {
        self.records.iter()
    }
}

impl IntoIterator for DecodedStream {
    type Item = RawRecord;
    type IntoIter = std::vec::IntoIter<RawRecord>;

    fn into_iter(self) -> Self::IntoIter {
        self.records.into_iter()
    }
}

impl<'a> DecodedOwnedBlock<'a> {
    pub const fn binding(&self) -> Binding {
        self.binding
    }

    pub const fn category(&self) -> u8 {
        self.binding.category
    }

    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    pub fn records(&self) -> &'a [RawRecord] {
        self.records
    }
}

impl<'a> IntoIterator for DecodedOwnedBlock<'a> {
    type Item = &'a RawRecord;
    type IntoIter = core::slice::Iter<'a, RawRecord>;

    fn into_iter(self) -> Self::IntoIter {
        self.records.iter()
    }
}

#[derive(Default)]
struct OwnedRecordCollector {
    records: Vec<RawRecord>,
}

impl<'a> TypedRecordSink<'a> for OwnedRecordCollector {
    type Error = Infallible;

    fn on_record(&mut self, record: RecordRef<'_, 'a>) -> Result<(), Self::Error> {
        self.records
            .push(RawRecord::new(record.binding(), record.to_owned_slots()));
        Ok(())
    }
}

fn decode_error_from_typed_infallible(err: TypedDecodeError<Infallible>) -> DecodeError {
    match err {
        TypedDecodeError::Decode(err) => err,
        TypedDecodeError::Sink(never) => match never {},
    }
}

impl<'spec> BoundCodec<'spec> {
    pub const fn binding(&self) -> Binding {
        self.decoder.binding()
    }

    pub const fn options(&self) -> CodecOptions {
        self.options
    }

    pub const fn record_decoder(&self) -> &BoundRecordDecoder<'spec> {
        &self.decoder
    }

    pub const fn encoder(&self) -> &BoundEncoder<'spec> {
        &self.encoder
    }

    pub fn decode_block(&self, bytes: &[u8]) -> Result<DecodedBlock, DecodeError> {
        let mut sink = OwnedRecordCollector::default();
        let block = self
            .decoder
            .decode_records_in_block_with_report(bytes, &mut sink)
            .map_err(decode_error_from_typed_infallible)?;
        let consumed = block.consumed;
        if consumed == 0 {
            return Err(DecodeError::new(
                "decoder consumed zero bytes",
                self.binding().category,
                0,
            ));
        }
        if consumed != bytes.len() {
            return Err(DecodeError::new(
                "trailing bytes after single data block",
                self.binding().category,
                consumed,
            ));
        }
        Ok(DecodedBlock {
            binding: self.binding(),
            consumed,
            report: block.report,
            records: sink.records,
        })
    }

    pub fn decode_stream(&self, bytes: &[u8]) -> Result<DecodedStream, DecodeError> {
        let estimated_blocks = (bytes.len() / 2000).max(1);
        let mut sink = OwnedRecordCollector::default();
        let mut offset = 0usize;
        let mut blocks = 0usize;
        let mut report = DecodeReport::default();
        let mut block_record_counts = Vec::with_capacity(estimated_blocks);

        while offset < bytes.len() {
            let record_count_before = sink.records.len();
            let block = self
                .decoder
                .decode_records_prefix_in_block_with_report(&bytes[offset..], &mut sink)
                .map_err(|err| {
                    decode_error_with_stream_offset(decode_error_from_typed_infallible(err), offset)
                })?;
            let consumed = block.consumed;
            if consumed == 0 {
                return Err(DecodeError::new(
                    "decoder consumed zero bytes",
                    self.binding().category,
                    offset,
                ));
            }
            offset += consumed;
            blocks += 1;
            block_record_counts.push(sink.records.len() - record_count_before);
            report.suppressed_nested_invalid_fspec += block.report.suppressed_nested_invalid_fspec;
            report.ignored_nested_trailing_bytes += block.report.ignored_nested_trailing_bytes;
        }

        Ok(DecodedStream {
            binding: self.binding(),
            consumed: offset,
            blocks,
            report,
            block_record_counts,
            records: sink.records,
        })
    }

    pub fn encode_block(&self, records: &[RawRecord]) -> Result<Vec<u8>, EncodeError> {
        self.encoder.encode_block(records)
    }

    pub fn encode_block_slots(
        &self,
        records: &[OwnedRawRecordSlots],
    ) -> Result<Vec<u8>, EncodeError> {
        self.encoder.encode_block_slots(records)
    }

    pub fn encode_block_slot_refs(
        &self,
        records: &[&OwnedRawRecordSlots],
    ) -> Result<Vec<u8>, EncodeError> {
        self.encoder.encode_block_slot_refs(records)
    }

    pub fn encode_block_into(
        &self,
        records: &[RawRecord],
        out: &mut Vec<u8>,
    ) -> Result<(), EncodeError> {
        self.encoder.encode_block_into(records, out)
    }

    pub fn encode_block_slots_into(
        &self,
        records: &[OwnedRawRecordSlots],
        out: &mut Vec<u8>,
    ) -> Result<(), EncodeError> {
        self.encoder.encode_block_slots_into(records, out)
    }

    pub fn encode_block_slot_refs_into(
        &self,
        records: &[&OwnedRawRecordSlots],
        out: &mut Vec<u8>,
    ) -> Result<(), EncodeError> {
        self.encoder.encode_block_slot_refs_into(records, out)
    }

    pub fn encode_decoded(&self, stream: &DecodedStream) -> Result<Vec<u8>, EncodeError> {
        let expected_binding =
            normalize_binding_for_default_ref(self.binding(), self.decoder.descriptor());
        let stream_binding =
            normalize_binding_for_default_ref(stream.binding(), self.decoder.descriptor());
        if stream_binding != expected_binding {
            return Err(EncodeError::new(
                "decoded stream binding mismatch",
                self.binding().category,
                0,
            ));
        }

        if stream.block_record_counts.is_empty() {
            return if stream.records.is_empty() {
                Ok(Vec::new())
            } else {
                Err(EncodeError::new(
                    "decoded stream record framing mismatch",
                    self.binding().category,
                    0,
                ))
            };
        }

        let mut out = Vec::with_capacity(stream.consumed);
        let mut record_start = 0usize;
        for &block_record_count in &stream.block_record_counts {
            let record_end = record_start
                .checked_add(block_record_count)
                .ok_or_else(|| {
                    EncodeError::new(
                        "decoded stream record framing overflow",
                        self.binding().category,
                        0,
                    )
                })?;
            let records = stream
                .records
                .get(record_start..record_end)
                .ok_or_else(|| {
                    EncodeError::new(
                        "decoded stream record framing mismatch",
                        self.binding().category,
                        0,
                    )
                })?;
            validate_raw_record_bindings(
                self.binding(),
                self.decoder.descriptor(),
                records,
                record_start,
                "decoded stream record binding mismatch",
            )?;
            self.encoder
                .encode_block_raw_records_into(records, &mut out)?;
            record_start = record_end;
        }

        if record_start != stream.records.len() {
            return Err(EncodeError::new(
                "decoded stream record framing mismatch",
                self.binding().category,
                0,
            ));
        }

        Ok(out)
    }
}
