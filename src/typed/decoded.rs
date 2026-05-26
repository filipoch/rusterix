/// Owned typed records decoded from a single ASTERIX block.
#[derive(Debug, Clone)]
pub struct DecodedTypedBlock<Record> {
    pub(crate) binding: crate::binding::Binding,
    pub(crate) consumed: usize,
    pub(crate) report: crate::decode::DecodeReport,
    pub(crate) records: Vec<Record>,
}

impl<Record> DecodedTypedBlock<Record> {
    /// Returns the exact CAT/edition binding used for this decoded block.
    pub const fn binding(&self) -> crate::binding::Binding {
        self.binding
    }

    /// Returns the ASTERIX category for this decoded block.
    pub const fn category(&self) -> u8 {
        self.binding.category
    }

    /// Returns the number of input bytes consumed while decoding this block.
    pub const fn consumed(&self) -> usize {
        self.consumed
    }

    /// Returns decode diagnostics collected while decoding this block.
    pub const fn report(&self) -> crate::decode::DecodeReport {
        self.report
    }

    /// Returns the number of decoded typed records in this block.
    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    /// Returns `true` when this block contains no records.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Returns the decoded typed records as a borrowed slice.
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// Returns the decoded typed records as a mutable slice for in-place rewrites.
    pub fn records_mut(&mut self) -> &mut [Record] {
        &mut self.records
    }

    /// Consumes the block and returns the owned decoded typed records.
    pub fn into_records(self) -> Vec<Record> {
        self.records
    }
}

/// Owned typed records decoded from consecutive ASTERIX blocks.
#[derive(Debug, Clone)]
pub struct DecodedTypedStream<Record> {
    pub(crate) binding: crate::binding::Binding,
    pub(crate) consumed: usize,
    pub(crate) report: crate::decode::DecodeReport,
    pub(crate) block_record_counts: Vec<usize>,
    pub(crate) records: Vec<Record>,
}

/// Borrow-based view over one block inside a decoded typed stream.
#[derive(Debug, Clone, Copy)]
pub struct DecodedTypedBlockView<'a, Record> {
    binding: crate::binding::Binding,
    records: &'a [Record],
}

impl<Record> DecodedTypedStream<Record> {
    /// Returns the exact CAT/edition binding used for this decoded stream.
    pub const fn binding(&self) -> crate::binding::Binding {
        self.binding
    }

    /// Returns the ASTERIX category for this decoded stream.
    pub const fn category(&self) -> u8 {
        self.binding.category
    }

    /// Returns the number of input bytes consumed while decoding this stream.
    pub const fn consumed(&self) -> usize {
        self.consumed
    }

    /// Returns decode diagnostics collected while decoding this stream.
    pub const fn report(&self) -> crate::decode::DecodeReport {
        self.report
    }

    /// Returns the number of decoded ASTERIX blocks preserved in this stream.
    pub fn block_count(&self) -> usize {
        self.block_record_counts.len()
    }

    /// Returns per-block record counts preserving the original block framing.
    pub fn block_record_counts(&self) -> &[usize] {
        &self.block_record_counts
    }

    /// Iterates borrow-based block views over the original decoded block framing.
    pub fn blocks(&self) -> impl Iterator<Item = DecodedTypedBlockView<'_, Record>> + '_ {
        let mut start = 0usize;
        let binding = self.binding;
        self.block_record_counts.iter().map(move |&record_count| {
            let end = start + record_count;
            let block = DecodedTypedBlockView {
                binding,
                records: &self.records[start..end],
            };
            start = end;
            block
        })
    }

    /// Returns the total number of decoded typed records across the whole stream.
    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    /// Returns `true` when this stream contains no records.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Returns all decoded typed records as a borrowed slice.
    pub fn records(&self) -> &[Record] {
        &self.records
    }

    /// Returns all decoded typed records as a mutable slice for in-place rewrites.
    pub fn records_mut(&mut self) -> &mut [Record] {
        &mut self.records
    }

    /// Consumes the stream and returns the owned decoded typed records.
    ///
    /// This discards the original block framing preserved by [`Self::blocks`] and
    /// [`Self::block_record_counts`].
    pub fn into_records(self) -> Vec<Record> {
        self.records
    }
}

impl<'a, Record> DecodedTypedBlockView<'a, Record> {
    /// Returns the exact CAT/edition binding for this block view.
    pub const fn binding(&self) -> crate::binding::Binding {
        self.binding
    }

    /// Returns the ASTERIX category for this block view.
    pub const fn category(&self) -> u8 {
        self.binding.category
    }

    /// Returns the number of records visible through this block view.
    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    /// Returns `true` when this block view contains no records.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Returns the records in this block view as a borrowed slice.
    pub fn records(&self) -> &'a [Record] {
        self.records
    }
}

impl<'a, Record> IntoIterator for &'a DecodedTypedBlock<Record> {
    type Item = &'a Record;
    type IntoIter = core::slice::Iter<'a, Record>;

    fn into_iter(self) -> Self::IntoIter {
        self.records.iter()
    }
}

impl<'a, Record> IntoIterator for &'a DecodedTypedStream<Record> {
    type Item = &'a Record;
    type IntoIter = core::slice::Iter<'a, Record>;

    fn into_iter(self) -> Self::IntoIter {
        self.records.iter()
    }
}

impl<'a, Record> IntoIterator for DecodedTypedBlockView<'a, Record> {
    type Item = &'a Record;
    type IntoIter = core::slice::Iter<'a, Record>;

    fn into_iter(self) -> Self::IntoIter {
        self.records.iter()
    }
}

impl<Record> IntoIterator for DecodedTypedBlock<Record> {
    type Item = Record;
    type IntoIter = std::vec::IntoIter<Record>;

    fn into_iter(self) -> Self::IntoIter {
        self.records.into_iter()
    }
}

impl<Record> IntoIterator for DecodedTypedStream<Record> {
    type Item = Record;
    type IntoIter = std::vec::IntoIter<Record>;

    fn into_iter(self) -> Self::IntoIter {
        self.records.into_iter()
    }
}
