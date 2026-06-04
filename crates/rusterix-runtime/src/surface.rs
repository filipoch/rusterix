use rusterix_core::ProfileId;

/// Borrowed view over a bit range inside an item payload.
#[derive(Debug, Clone, Copy)]
pub struct BitSliceView<'a> {
    bytes: &'a [u8],
    bit_offset: u16,
    bit_len: u16,
}

impl<'a> BitSliceView<'a> {
    pub const fn new(bytes: &'a [u8], bit_offset: u16, bit_len: u16) -> Self {
        Self {
            bytes,
            bit_offset,
            bit_len,
        }
    }

    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    pub const fn bit_offset(&self) -> u16 {
        self.bit_offset
    }

    pub const fn bit_len(&self) -> u16 {
        self.bit_len
    }
}

/// Callback sink used by event-style decoding APIs.
pub trait DecodeEventSink {
    type Error;

    fn wants_field_raw(&self) -> bool {
        false
    }

    fn wants_runtime_field(&self, _field_id: u32) -> bool {
        true
    }

    fn on_record_start(&mut self, _record_idx: u32) -> Result<(), Self::Error> {
        Ok(())
    }

    fn on_item(
        &mut self,
        _profile: ProfileId,
        _frn: u16,
        _raw: &'_ [u8],
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn on_field_raw(&mut self, _field_id: u32, _bits: BitSliceView<'_>) -> Result<(), Self::Error> {
        Ok(())
    }

    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), Self::Error> {
        Ok(())
    }
}

/// Policy for invalid nested FSPEC patterns encountered during decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidFspecPolicy {
    Strict,
    IgnoreInvalidInNested,
}

/// Policy for nested typed payload resolution during binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NestedTypedPolicy {
    RawFallback,
    RequireTyped,
}

/// Options shared by runtime binding, decode, and encode helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodecOptions {
    pub(crate) nested_policy: NestedTypedPolicy,
    pub(crate) invalid_fspec_policy: InvalidFspecPolicy,
}

impl CodecOptions {
    pub const fn new() -> Self {
        Self {
            nested_policy: NestedTypedPolicy::RawFallback,
            invalid_fspec_policy: InvalidFspecPolicy::Strict,
        }
    }

    pub const fn nested_policy(&self) -> NestedTypedPolicy {
        self.nested_policy
    }

    pub const fn invalid_fspec_policy(&self) -> InvalidFspecPolicy {
        self.invalid_fspec_policy
    }

    pub const fn with_nested_policy(mut self, nested_policy: NestedTypedPolicy) -> Self {
        self.nested_policy = nested_policy;
        self
    }

    pub const fn with_invalid_fspec_policy(
        mut self,
        invalid_fspec_policy: InvalidFspecPolicy,
    ) -> Self {
        self.invalid_fspec_policy = invalid_fspec_policy;
        self
    }
}

impl Default for CodecOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// Decode-side aggregate diagnostics for one block or stream operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DecodeReport {
    pub(crate) suppressed_nested_invalid_fspec: usize,
    pub(crate) ignored_nested_trailing_bytes: usize,
}

impl DecodeReport {
    pub const fn suppressed_nested_invalid_fspec(&self) -> usize {
        self.suppressed_nested_invalid_fspec
    }

    /// Total number of trailing bytes in Reserved Expansion / Special Purpose
    /// fields that were left over after the last complete nested record and
    /// treated as reserved padding (ignored) under
    /// `InvalidFspecPolicy::IgnoreInvalidInNested`. Each ignored fragment
    /// contributes its full length, including the bytes the decoder mis-read as
    /// the FSPEC of a phantom additional record.
    ///
    /// This covers only fragments rejected by a truncation/bounds parse or walk
    /// error. Trailing fragments whose leading octet is an *invalid FSPEC* are
    /// counted separately (by occurrence) under
    /// [`suppressed_nested_invalid_fspec`](Self::suppressed_nested_invalid_fspec)
    /// and do not contribute to this byte total.
    pub const fn ignored_nested_trailing_bytes(&self) -> usize {
        self.ignored_nested_trailing_bytes
    }
}

/// Aggregate counts returned from stream decode helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamDecodeStats {
    pub(crate) consumed: usize,
    pub(crate) blocks: usize,
}

impl StreamDecodeStats {
    pub const fn new(consumed: usize, blocks: usize) -> Self {
        Self { consumed, blocks }
    }

    pub const fn consumed(&self) -> usize {
        self.consumed
    }

    pub const fn blocks(&self) -> usize {
        self.blocks
    }
}

/// Aggregate counts returned from record-stream decode helpers that also
/// preserve per-block record counts and decode diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordStreamDecodeStats {
    pub(crate) consumed: usize,
    pub(crate) blocks: usize,
    pub(crate) report: DecodeReport,
    pub(crate) block_record_counts: Vec<usize>,
}

impl RecordStreamDecodeStats {
    pub const fn consumed(&self) -> usize {
        self.consumed
    }

    pub const fn blocks(&self) -> usize {
        self.blocks
    }

    pub const fn report(&self) -> DecodeReport {
        self.report
    }

    pub fn block_record_counts(&self) -> &[usize] {
        &self.block_record_counts
    }
}

/// Aggregate counts returned from single-block decode helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockDecodeStats {
    pub(crate) consumed: usize,
    pub(crate) report: DecodeReport,
}

impl BlockDecodeStats {
    pub const fn new(consumed: usize, report: DecodeReport) -> Self {
        Self { consumed, report }
    }

    pub const fn consumed(&self) -> usize {
        self.consumed
    }

    pub const fn report(&self) -> DecodeReport {
        self.report
    }
}
