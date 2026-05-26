use crate::{
    Binding, DecodeError, FRN_MISSING_SENTINEL, MAX_PRESENT_FRNS, OwnedRawRecordSlots, ProfileId,
};
use core::fmt;
use std::cell::RefCell;
use std::convert::Infallible;

/// Borrowed raw item slots indexed by FRN.
pub type RawRecordSlots<'a> = &'a [Option<&'a [u8]>];

const MAX_RAW_RECORD_FRN: u16 = (u64::BITS - 1) as u16;

/// Errors returned while building or mutating raw records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RawRecordBuildError {
    FrnZero,
    FrnOutOfRange { frn: u16 },
    EmptyRawItem,
    RawItemTooLong { len: usize },
}

impl fmt::Display for RawRecordBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RawRecordBuildError::FrnZero => write!(f, "FRN 0 is reserved"),
            RawRecordBuildError::FrnOutOfRange { frn } => {
                write!(
                    f,
                    "FRN {frn} exceeds max supported FRN {MAX_RAW_RECORD_FRN}"
                )
            }
            RawRecordBuildError::EmptyRawItem => write!(f, "empty raw item is invalid"),
            RawRecordBuildError::RawItemTooLong { len } => {
                write!(f, "raw item length {len} exceeds u16::MAX")
            }
        }
    }
}

impl std::error::Error for RawRecordBuildError {}

pub(crate) fn clear_owned_raw_item(slots: &mut OwnedRawRecordSlots, frn: u16) {
    if frn == 0 || frn > MAX_RAW_RECORD_FRN {
        return;
    }
    slots.clear_slot(usize::from(frn));
}

pub(crate) fn set_owned_raw_item(
    slots: &mut OwnedRawRecordSlots,
    frn: u16,
    raw: impl AsRef<[u8]>,
) -> Result<(), RawRecordBuildError> {
    if frn == 0 {
        return Err(RawRecordBuildError::FrnZero);
    }
    if frn > MAX_RAW_RECORD_FRN {
        return Err(RawRecordBuildError::FrnOutOfRange { frn });
    }
    let raw = raw.as_ref();
    if raw.is_empty() {
        return Err(RawRecordBuildError::EmptyRawItem);
    }
    if raw.len() > usize::from(u16::MAX) {
        return Err(RawRecordBuildError::RawItemTooLong { len: raw.len() });
    }
    slots.set_slot(usize::from(frn), raw);
    Ok(())
}

/// Builder for owned raw records keyed by FRN.
#[derive(Debug, Clone)]
pub struct RawRecordBuilder {
    binding: Binding,
    slots: OwnedRawRecordSlots,
}

impl RawRecordBuilder {
    pub fn new(binding: Binding) -> Self {
        Self {
            binding,
            slots: OwnedRawRecordSlots::default(),
        }
    }

    pub const fn binding(&self) -> Binding {
        self.binding
    }

    pub fn clear(&mut self) -> &mut Self {
        self.slots.clear();
        self
    }

    pub fn set_item_raw(
        &mut self,
        frn: u16,
        raw: impl AsRef<[u8]>,
    ) -> Result<&mut Self, RawRecordBuildError> {
        set_owned_raw_item(&mut self.slots, frn, raw)?;
        Ok(self)
    }

    pub fn clear_item(&mut self, frn: u16) -> &mut Self {
        clear_owned_raw_item(&mut self.slots, frn);
        self
    }

    pub fn slots(&self) -> &OwnedRawRecordSlots {
        &self.slots
    }

    pub fn build(self) -> RawRecord {
        RawRecord::new(self.binding, self.slots)
    }

    pub fn build_slots(self) -> OwnedRawRecordSlots {
        self.slots
    }
}

/// Borrowed decoded record view backed by the input payload.
#[derive(Debug, Clone, Copy)]
pub struct RecordRef<'record, 'data> {
    binding: Binding,
    payload: &'data [u8],
    frn_to_item_span: &'record [TypedItemSpan],
    present_frns: &'record [u16],
    nested_items: &'record [TypedNestedItemSpan],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypedItemSpan {
    pub(crate) start: u16,
    pub(crate) end: u16,
}

impl TypedItemSpan {
    pub(crate) const EMPTY: Self = Self { start: 0, end: 0 };

    pub(crate) const fn is_present(self) -> bool {
        self.start < self.end
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TypedNestedItemSpan {
    pub(crate) profile: ProfileId,
    pub(crate) frn: u16,
    pub(crate) start: u16,
    pub(crate) end: u16,
}

impl TypedNestedItemSpan {
    pub(crate) const EMPTY: Self = Self {
        profile: ProfileId::Cat,
        frn: 0,
        start: 0,
        end: 0,
    };
}

#[derive(Debug)]
pub(crate) struct TypedDecodeScratch {
    pub(crate) present_dispatch_idxs: [u16; MAX_PRESENT_FRNS],
    pub(crate) present_frns: [u16; MAX_PRESENT_FRNS],
    pub(crate) frn_to_item_span: [TypedItemSpan; MAX_PRESENT_FRNS + 1],
    pub(crate) touched_frn_slots: [u16; MAX_PRESENT_FRNS],
    pub(crate) nested_items: [TypedNestedItemSpan; MAX_PRESENT_FRNS],
}

impl Default for TypedDecodeScratch {
    fn default() -> Self {
        Self {
            present_dispatch_idxs: [FRN_MISSING_SENTINEL; MAX_PRESENT_FRNS],
            present_frns: [0; MAX_PRESENT_FRNS],
            frn_to_item_span: [TypedItemSpan::EMPTY; MAX_PRESENT_FRNS + 1],
            touched_frn_slots: [0; MAX_PRESENT_FRNS],
            nested_items: [TypedNestedItemSpan::EMPTY; MAX_PRESENT_FRNS],
        }
    }
}

thread_local! {
    static TYPED_DECODE_SCRATCH: RefCell<TypedDecodeScratch> =
        RefCell::new(TypedDecodeScratch::default());
}

#[inline(always)]
pub(crate) fn with_typed_decode_scratch<R, E>(
    f: impl FnOnce(&mut TypedDecodeScratch) -> Result<R, TypedDecodeError<E>>,
) -> Result<R, TypedDecodeError<E>> {
    TYPED_DECODE_SCRATCH.with(|scratch_cell| {
        if let Ok(mut borrowed) = scratch_cell.try_borrow_mut() {
            f(&mut borrowed)
        } else {
            let mut fallback = TypedDecodeScratch::default();
            f(&mut fallback)
        }
    })
}

/// Borrowed nested item emitted from typed decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedNestedItemRef<'data> {
    profile: ProfileId,
    frn: u16,
    raw: &'data [u8],
}

impl<'data> TypedNestedItemRef<'data> {
    pub const fn new(profile: ProfileId, frn: u16, raw: &'data [u8]) -> Self {
        Self { profile, frn, raw }
    }

    pub const fn profile(&self) -> ProfileId {
        self.profile
    }

    pub const fn frn(&self) -> u16 {
        self.frn
    }

    pub const fn raw(&self) -> &'data [u8] {
        self.raw
    }
}

/// Slot-based typed record view indexed by FRN.
#[derive(Debug, Clone)]
pub struct TypedRecordView<'data> {
    slots: Vec<Option<&'data [u8]>>,
}

impl<'data> TypedRecordView<'data> {
    pub fn slots(&self) -> &[Option<&'data [u8]>] {
        &self.slots
    }
}

/// Owned raw record keyed by FRN.
#[derive(Debug, Clone)]
pub struct RawRecord {
    binding: Binding,
    slots: OwnedRawRecordSlots,
}

impl RawRecord {
    pub const fn new(binding: Binding, slots: OwnedRawRecordSlots) -> Self {
        Self { binding, slots }
    }

    pub const fn binding(&self) -> Binding {
        self.binding
    }

    pub const fn category(&self) -> u8 {
        self.binding.category
    }

    pub fn raw_item(&self, frn: u16) -> Option<&[u8]> {
        self.slots.get(usize::from(frn))
    }

    pub fn set_item_raw(
        &mut self,
        frn: u16,
        raw: impl AsRef<[u8]>,
    ) -> Result<&mut Self, RawRecordBuildError> {
        set_owned_raw_item(&mut self.slots, frn, raw)?;
        Ok(self)
    }

    pub fn clear_item(&mut self, frn: u16) -> &mut Self {
        clear_owned_raw_item(&mut self.slots, frn);
        self
    }

    pub fn present_items(&self) -> impl Iterator<Item = (u16, &[u8])> + '_ {
        self.slots.present_items()
    }

    fn collect_slots(&self) -> Vec<Option<&[u8]>> {
        let count = self.slots.slot_count();
        let mut slots = Vec::with_capacity(count);
        for i in 0..count {
            slots.push(self.slots.get(i));
        }
        slots
    }

    pub fn typed_view(&self) -> TypedRecordView<'_> {
        TypedRecordView {
            slots: self.collect_slots(),
        }
    }

    pub fn slots(&self) -> &OwnedRawRecordSlots {
        &self.slots
    }

    pub fn into_slots(self) -> OwnedRawRecordSlots {
        self.slots
    }
}

impl rusterix_generated::typed::TypedRecordProvider for RawRecord {
    fn raw_item(&self, frn: u16) -> Option<&[u8]> {
        self.raw_item(frn)
    }
}

impl rusterix_generated::typed::TypedRecordProvider for &RawRecord {
    fn raw_item(&self, frn: u16) -> Option<&[u8]> {
        (**self).raw_item(frn)
    }
}

impl<'record, 'data> RecordRef<'record, 'data> {
    pub(crate) const fn new(
        binding: Binding,
        payload: &'data [u8],
        frn_to_item_span: &'record [TypedItemSpan],
        present_frns: &'record [u16],
        nested_items: &'record [TypedNestedItemSpan],
    ) -> Self {
        Self {
            binding,
            payload,
            frn_to_item_span,
            present_frns,
            nested_items,
        }
    }

    pub const fn binding(&self) -> Binding {
        self.binding
    }

    pub const fn category(&self) -> u8 {
        self.binding.category
    }

    pub fn raw_item(&self, frn: u16) -> Option<&'data [u8]> {
        let span = *self.frn_to_item_span.get(usize::from(frn))?;
        if !span.is_present() {
            return None;
        }
        let start = usize::from(span.start);
        let end = usize::from(span.end);
        self.payload.get(start..end)
    }

    pub fn frn_upper_bound(&self) -> u16 {
        let max = self.frn_to_item_span.len().saturating_sub(1);
        u16::try_from(max).unwrap_or(u16::MAX)
    }

    pub fn present_items(&self) -> impl Iterator<Item = (u16, &'data [u8])> + '_ {
        self.present_frns.iter().copied().map(|frn| {
            let span = self.frn_to_item_span[usize::from(frn)];
            let start = usize::from(span.start);
            let end = usize::from(span.end);
            let raw = self.payload.get(start..end).unwrap_or(&[]);
            (frn, raw)
        })
    }

    pub const fn present_item_count(&self) -> usize {
        self.present_frns.len()
    }

    pub fn nested_items(&self) -> impl Iterator<Item = TypedNestedItemRef<'data>> + '_ {
        self.nested_items.iter().filter_map(|item| {
            if item.start >= item.end {
                return None;
            }
            let start = usize::from(item.start);
            let end = usize::from(item.end);
            self.payload
                .get(start..end)
                .map(|raw| TypedNestedItemRef::new(item.profile, item.frn, raw))
        })
    }

    pub const fn nested_item_count(&self) -> usize {
        self.nested_items.len()
    }

    fn collect_slots(&self) -> Vec<Option<&'data [u8]>> {
        let required = usize::from(self.frn_upper_bound()) + 1;
        let mut slots = vec![None; required];
        for (frn, raw) in self.present_items() {
            if let Some(slot) = slots.get_mut(usize::from(frn)) {
                *slot = Some(raw);
            }
        }
        slots
    }

    pub fn typed_view(&self) -> TypedRecordView<'data> {
        TypedRecordView {
            slots: self.collect_slots(),
        }
    }

    pub fn to_owned_slots(&self) -> OwnedRawRecordSlots {
        let highest_present_frn = self.present_frns.last().copied().unwrap_or(0);
        let slot_count = usize::from(highest_present_frn) + 1;

        let Some(&first_frn) = self.present_frns.first() else {
            return OwnedRawRecordSlots::with_capacity(slot_count, 0);
        };
        let last_frn = self.present_frns.last().copied().unwrap_or(first_frn);
        let first_span = self.frn_to_item_span[usize::from(first_frn)];
        let last_span = self.frn_to_item_span[usize::from(last_frn)];
        let data_start = usize::from(first_span.start);
        let data_end = usize::from(last_span.end);
        let total_bytes = data_end.saturating_sub(data_start);

        let mut slots = OwnedRawRecordSlots::with_capacity(slot_count, total_bytes);
        if let Some(raw) = self.payload.get(data_start..data_end) {
            slots.extend_data(raw);
        }
        for &frn in self.present_frns {
            let span = self.frn_to_item_span[usize::from(frn)];
            let offset = usize::from(span.start).saturating_sub(data_start);
            let len = usize::from(span.end - span.start);
            slots.set_slot_span_unchecked(usize::from(frn), offset, len);
        }
        slots
    }
}

impl<'record, 'data> rusterix_generated::typed::TypedRecordProvider for RecordRef<'record, 'data> {
    fn raw_item(&self, frn: u16) -> Option<&[u8]> {
        self.raw_item(frn)
    }
}

impl<'record, 'data> rusterix_generated::typed::TypedRecordProvider for &RecordRef<'record, 'data> {
    fn raw_item(&self, frn: u16) -> Option<&[u8]> {
        (**self).raw_item(frn)
    }
}

/// Sink interface for zero-copy typed record iteration.
pub trait TypedRecordSink<'a> {
    type Error;

    fn on_record(&mut self, record: RecordRef<'_, 'a>) -> Result<(), Self::Error>;
}

/// Error returned while decoding typed records into a sink.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TypedDecodeError<SinkError> {
    Decode(DecodeError),
    Sink(SinkError),
}

impl<SinkError> From<DecodeError> for TypedDecodeError<SinkError> {
    fn from(value: DecodeError) -> Self {
        TypedDecodeError::Decode(value)
    }
}

impl TypedDecodeError<Infallible> {
    pub fn into_decode_error(self) -> DecodeError {
        match self {
            TypedDecodeError::Decode(err) => err,
            TypedDecodeError::Sink(never) => match never {},
        }
    }
}

impl From<TypedDecodeError<Infallible>> for DecodeError {
    fn from(value: TypedDecodeError<Infallible>) -> Self {
        value.into_decode_error()
    }
}

impl<SinkError: fmt::Display> fmt::Display for TypedDecodeError<SinkError> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TypedDecodeError::Decode(err) => write!(f, "{err}"),
            TypedDecodeError::Sink(err) => write!(f, "typed sink error: {err}"),
        }
    }
}

impl<SinkError> std::error::Error for TypedDecodeError<SinkError>
where
    SinkError: std::error::Error + 'static,
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TypedDecodeError::Decode(err) => Some(err),
            TypedDecodeError::Sink(err) => Some(err),
        }
    }
}

/// Error returned while decoding item and field events into a sink.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EventDecodeError<SinkError> {
    Decode(DecodeError),
    Sink(SinkError),
}

impl<SinkError> From<DecodeError> for EventDecodeError<SinkError> {
    fn from(value: DecodeError) -> Self {
        EventDecodeError::Decode(value)
    }
}

impl<SinkError: fmt::Display> fmt::Display for EventDecodeError<SinkError> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EventDecodeError::Decode(err) => write!(f, "{err}"),
            EventDecodeError::Sink(err) => write!(f, "event sink error: {err}"),
        }
    }
}

impl<SinkError> std::error::Error for EventDecodeError<SinkError>
where
    SinkError: std::error::Error + 'static,
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EventDecodeError::Decode(err) => Some(err),
            EventDecodeError::Sink(err) => Some(err),
        }
    }
}

impl EventDecodeError<DecodeError> {
    pub fn into_decode_error(self) -> DecodeError {
        match self {
            EventDecodeError::Decode(err) => err,
            EventDecodeError::Sink(err) => err,
        }
    }
}

impl core::ops::Deref for EventDecodeError<DecodeError> {
    type Target = DecodeError;

    fn deref(&self) -> &Self::Target {
        match self {
            EventDecodeError::Decode(err) => err,
            EventDecodeError::Sink(err) => err,
        }
    }
}

impl PartialEq<DecodeError> for EventDecodeError<DecodeError> {
    fn eq(&self, other: &DecodeError) -> bool {
        core::ops::Deref::deref(self) == other
    }
}

impl PartialEq<EventDecodeError<DecodeError>> for DecodeError {
    fn eq(&self, other: &EventDecodeError<DecodeError>) -> bool {
        self == core::ops::Deref::deref(other)
    }
}

impl From<EventDecodeError<DecodeError>> for DecodeError {
    fn from(value: EventDecodeError<DecodeError>) -> Self {
        value.into_decode_error()
    }
}
