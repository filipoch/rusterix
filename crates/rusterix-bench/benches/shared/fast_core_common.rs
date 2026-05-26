use std::alloc::{GlobalAlloc, Layout, System};
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use rusterix_generated::cat048::cat::v1_32 as cat048_cat_1_32;
use rusterix_generated::cat048::r#ref::v1_13 as cat048_ref_1_13;
use rusterix_runtime::{
    Binding, BitSliceView, DecodeError, DecodeEventSink, Edition, InvalidFspecPolicy,
    NestedTypedPolicy, ProfileId, RecordRef, RuntimeRegistry, CodecOptions, TypedRecordSink,
};

const EXPECTED_CATEGORY: u8 = 48;
const CAT_EDITION_MAJOR: u8 = 1;
const CAT_EDITION_MINOR: u8 = 32;
const REF_EDITION_MAJOR: u8 = 1;
const REF_EDITION_MINOR: u8 = 13;
const MISSING_REF_EDITION_MAJOR: u8 = 9;
const MISSING_REF_EDITION_MINOR: u8 = 9;
const FRN_MISSING_SENTINEL: u16 = u16::MAX;
const REF_FIELD_ID_NAMESPACE_BIT: u32 = 1 << 31;

struct CountingGlobalAlloc;

static ALLOC_CALLS: AtomicU64 = AtomicU64::new(0);
static REALLOC_CALLS: AtomicU64 = AtomicU64::new(0);

#[global_allocator]
static GLOBAL_ALLOCATOR: CountingGlobalAlloc = CountingGlobalAlloc;

// Bench-only allocator probe used for release-gate evidence.
unsafe impl GlobalAlloc for CountingGlobalAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOC_CALLS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: forwarding to the system allocator with the same layout.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarding to the system allocator with the same pointer/layout.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        REALLOC_CALLS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: forwarding to the system allocator with the same pointer/layout.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[inline]
fn reset_alloc_probe() {
    ALLOC_CALLS.store(0, Ordering::Relaxed);
    REALLOC_CALLS.store(0, Ordering::Relaxed);
}

#[inline]
fn alloc_probe_calls_total() -> u64 {
    ALLOC_CALLS.load(Ordering::Relaxed) + REALLOC_CALLS.load(Ordering::Relaxed)
}

#[derive(Debug, Clone, Copy)]
struct FrameRange {
    start: usize,
    end: usize,
}

#[derive(Debug, Default, Clone, Copy)]
struct IterationStats {
    checksum: u64,
    records: u64,
    items: u64,
    fields: u64,
}

#[derive(Debug, Default, Clone, Copy)]
struct CounterStats {
    records: u64,
    items: u64,
    fields: u64,
}

#[derive(Debug, Default, Clone, Copy)]
struct ItemOnlyStats {
    records: u64,
    items: u64,
}

#[derive(Debug, Default, Clone, Copy)]
struct TypedIterationStats {
    checksum: u64,
    records: u64,
    items: u64,
    nested_items: u64,
}

#[derive(Debug, Default, Clone, Copy)]
struct TypedCounterStats {
    records: u64,
    items: u64,
    nested_items: u64,
}

#[derive(Debug, Default, Clone, Copy)]
struct AlignedItemStats {
    checksum: u64,
    records: u64,
    items: u64,
}

#[derive(Debug, Default, Clone, Copy)]
struct AlignedFullStats {
    checksum: u64,
    records: u64,
    items: u64,
    fields: u64,
}

#[derive(Debug, Clone, Copy)]
struct AlignedFieldTables {
    frn_to_item: &'static [u16],
    item_field_offset: &'static [u32],
    item_field_len: &'static [u16],
    field_id: &'static [u32],
    field_bit_offset: &'static [u16],
    field_bit_len: &'static [u16],
    ref_namespace: bool,
}

const fn cat_field_tables() -> AlignedFieldTables {
    AlignedFieldTables {
        frn_to_item: cat048_cat_1_32::FRN_TO_ITEM,
        item_field_offset: cat048_cat_1_32::ITEM_FIELD_OFFSET,
        item_field_len: cat048_cat_1_32::ITEM_FIELD_LEN,
        field_id: cat048_cat_1_32::FIELD_ID,
        field_bit_offset: cat048_cat_1_32::FIELD_BIT_OFFSET,
        field_bit_len: cat048_cat_1_32::FIELD_BIT_LEN,
        ref_namespace: false,
    }
}

const fn ref_field_tables() -> AlignedFieldTables {
    AlignedFieldTables {
        frn_to_item: cat048_ref_1_13::FRN_TO_ITEM,
        item_field_offset: cat048_ref_1_13::ITEM_FIELD_OFFSET,
        item_field_len: cat048_ref_1_13::ITEM_FIELD_LEN,
        field_id: cat048_ref_1_13::FIELD_ID,
        field_bit_offset: cat048_ref_1_13::FIELD_BIT_OFFSET,
        field_bit_len: cat048_ref_1_13::FIELD_BIT_LEN,
        ref_namespace: true,
    }
}

#[derive(Debug, Clone, Copy)]
struct FullAlignedCatalog {
    cat: AlignedFieldTables,
    nested_ref: Option<AlignedFieldTables>,
}

#[derive(Debug, Default)]
struct FullDecodeChecksumSink {
    checksum: u64,
    records: u64,
    items: u64,
    fields: u64,
    record_item_accum: u64,
    record_field_accum: u64,
}

impl FullDecodeChecksumSink {
    #[inline]
    fn mix_u64(&mut self, value: u64) {
        // Lightweight rolling combiner: enough to keep callback work observable,
        // while significantly cheaper than multiply-heavy hashing.
        self.checksum ^= value.wrapping_add(0xd1b5_4a32_d192_ed03);
        self.checksum = self.checksum.rotate_left(13);
    }

    #[inline]
    fn record_mix_item(&mut self, frn: u16, raw_len: usize) {
        let packed = (u64::from(frn) << 48) ^ (raw_len as u64);
        self.record_item_accum ^= packed.rotate_left(u32::from(frn & 63));
    }

    #[inline]
    fn record_mix_field(&mut self, field_id: u32, bit_offset: u16, bit_len: u16) {
        let packed =
            (u64::from(field_id) << 32) ^ (u64::from(bit_offset) << 16) ^ u64::from(bit_len);
        self.record_field_accum ^= packed.rotate_left(u32::from(bit_offset & 63));
    }

    #[inline]
    fn finalize_record(&mut self, record_idx: u32) {
        let folded = self.record_item_accum.rotate_left(17)
            ^ self.record_field_accum.rotate_left(7)
            ^ u64::from(record_idx)
            ^ 0xa5a5_a5a5_u64;
        self.mix_u64(folded);
    }
}

impl DecodeEventSink for FullDecodeChecksumSink {
    type Error = DecodeError;

    fn wants_field_raw(&self) -> bool {
        true
    }

    fn on_record_start(&mut self, record_idx: u32) -> Result<(), DecodeError> {
        self.records += 1;
        self.record_item_accum = u64::from(record_idx);
        self.record_field_accum = !u64::from(record_idx);
        Ok(())
    }

    fn on_item(&mut self, _profile: ProfileId, frn: u16, raw: &[u8]) -> Result<(), DecodeError> {
        self.items += 1;
        let raw = black_box(raw);
        self.record_mix_item(frn, raw.len());
        Ok(())
    }

    fn on_field_raw(&mut self, field_id: u32, bits: BitSliceView<'_>) -> Result<(), DecodeError> {
        self.fields += 1;
        self.record_mix_field(field_id, bits.bit_offset(), bits.bit_len());
        Ok(())
    }

    fn on_record_end(&mut self, record_idx: u32) -> Result<(), DecodeError> {
        self.finalize_record(record_idx);
        Ok(())
    }
}

#[derive(Debug, Default)]
struct CounterOnlySink {
    records: u64,
    items: u64,
    fields: u64,
}

impl DecodeEventSink for CounterOnlySink {
    type Error = DecodeError;

    fn wants_field_raw(&self) -> bool {
        true
    }

    fn on_record_start(&mut self, _record_idx: u32) -> Result<(), DecodeError> {
        self.records += 1;
        Ok(())
    }

    fn on_item(
        &mut self,
        _profile: ProfileId,
        _frn: u16,
        _raw: &[u8],
    ) -> Result<(), DecodeError> {
        self.items += 1;
        Ok(())
    }

    fn on_field_raw(&mut self, _field_id: u32, _bits: BitSliceView<'_>) -> Result<(), DecodeError> {
        self.fields += 1;
        Ok(())
    }

    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), DecodeError> {
        Ok(())
    }
}

#[derive(Debug, Default)]
struct ItemOnlySink {
    records: u64,
    items: u64,
}

impl DecodeEventSink for ItemOnlySink {
    type Error = DecodeError;

    fn wants_field_raw(&self) -> bool {
        false
    }

    fn on_record_start(&mut self, _record_idx: u32) -> Result<(), DecodeError> {
        self.records += 1;
        Ok(())
    }

    fn on_item(
        &mut self,
        _profile: ProfileId,
        _frn: u16,
        _raw: &[u8],
    ) -> Result<(), DecodeError> {
        self.items += 1;
        Ok(())
    }

    fn on_field_raw(&mut self, _field_id: u32, _bits: BitSliceView<'_>) -> Result<(), DecodeError> {
        Ok(())
    }

    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), DecodeError> {
        Ok(())
    }
}

#[derive(Debug, Default)]
struct FieldIdDiscoverySink {
    field_ids: Vec<u32>,
}

impl DecodeEventSink for FieldIdDiscoverySink {
    type Error = DecodeError;

    fn wants_field_raw(&self) -> bool {
        true
    }

    fn on_record_start(&mut self, _record_idx: u32) -> Result<(), DecodeError> {
        Ok(())
    }

    fn on_item(
        &mut self,
        _profile: ProfileId,
        _frn: u16,
        _raw: &[u8],
    ) -> Result<(), DecodeError> {
        Ok(())
    }

    fn on_field_raw(&mut self, field_id: u32, _bits: BitSliceView<'_>) -> Result<(), DecodeError> {
        self.field_ids.push(field_id);
        Ok(())
    }

    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), DecodeError> {
        Ok(())
    }
}

#[derive(Debug, Default)]
struct TypedChecksumSink {
    checksum: u64,
    records: u64,
    items: u64,
    nested_items: u64,
    record_item_accum: u64,
    record_nested_accum: u64,
}

impl TypedChecksumSink {
    #[inline]
    fn mix_u64(&mut self, value: u64) {
        self.checksum ^= value.wrapping_add(0x9f2e_8d71_74a9_1c3b);
        self.checksum = self.checksum.rotate_left(11);
    }

    #[inline]
    fn record_mix_item(&mut self, frn: u16, raw_len: usize) {
        let packed = (u64::from(frn) << 48) ^ (raw_len as u64);
        self.record_item_accum ^= packed.rotate_left(u32::from(frn & 63));
    }

    #[inline]
    fn record_mix_nested(&mut self, frn: u16, raw_len: usize) {
        let packed = (u64::from(frn) << 48) ^ (raw_len as u64);
        self.record_nested_accum ^= packed.rotate_left(u32::from((frn.wrapping_add(17)) & 63));
    }

    #[inline]
    fn finalize_record(&mut self, record_idx: u64) {
        let folded = self.record_item_accum.rotate_left(19)
            ^ self.record_nested_accum.rotate_left(5)
            ^ record_idx
            ^ 0x6a09_e667_f3bc_c909;
        self.mix_u64(folded);
    }
}

impl<'data> TypedRecordSink<'data> for TypedChecksumSink {
    type Error = std::convert::Infallible;

    fn on_record(&mut self, record: RecordRef<'_, 'data>) -> Result<(), Self::Error> {
        let record_idx = self.records;
        self.records += 1;
        self.record_item_accum = record_idx;
        self.record_nested_accum = !record_idx;

        for (frn, raw) in record.present_items() {
            self.items += 1;
            let raw = black_box(raw);
            self.record_mix_item(frn, raw.len());
        }

        for nested in record.nested_items() {
            self.nested_items += 1;
            let raw = black_box(nested.raw());
            self.record_mix_nested(nested.frn(), raw.len());
        }

        self.finalize_record(record_idx);
        Ok(())
    }
}

#[derive(Debug, Default)]
struct TypedCounterSink {
    records: u64,
    items: u64,
    nested_items: u64,
}

impl<'data> TypedRecordSink<'data> for TypedCounterSink {
    type Error = std::convert::Infallible;

    fn on_record(&mut self, record: RecordRef<'_, 'data>) -> Result<(), Self::Error> {
        self.records += 1;
        self.items += record.present_item_count() as u64;
        self.nested_items += record.nested_item_count() as u64;

        Ok(())
    }
}

#[derive(Debug, Default)]
struct ItemChecksumSink {
    checksum: u64,
    records: u64,
    items: u64,
    record_item_accum: u64,
}

impl ItemChecksumSink {
    #[inline]
    fn mix_u64(&mut self, value: u64) {
        self.checksum ^= value.wrapping_add(0x9f2e_8d71_74a9_1c3b);
        self.checksum = self.checksum.rotate_left(11);
    }

    #[inline]
    fn record_mix_item(&mut self, frn: u16, raw_len: usize) {
        let packed = (u64::from(frn) << 48) ^ (raw_len as u64);
        self.record_item_accum ^= packed.rotate_left(u32::from(frn & 63));
    }

    #[inline]
    fn finalize_record(&mut self) {
        let folded = self.record_item_accum.rotate_left(19) ^ 0x6a09_e667_f3bc_c909;
        self.mix_u64(folded);
    }
}

impl DecodeEventSink for ItemChecksumSink {
    type Error = DecodeError;

    fn wants_field_raw(&self) -> bool {
        false
    }

    fn on_record_start(&mut self, record_idx: u32) -> Result<(), DecodeError> {
        let _ = record_idx;
        self.records += 1;
        self.record_item_accum = 0;
        Ok(())
    }

    fn on_item(&mut self, _profile: ProfileId, frn: u16, raw: &[u8]) -> Result<(), DecodeError> {
        self.items += 1;
        let raw = black_box(raw);
        self.record_mix_item(frn, raw.len());
        Ok(())
    }

    fn on_field_raw(&mut self, _field_id: u32, _bits: BitSliceView<'_>) -> Result<(), DecodeError> {
        Ok(())
    }

    fn on_record_end(&mut self, record_idx: u32) -> Result<(), DecodeError> {
        let _ = record_idx;
        self.finalize_record();
        Ok(())
    }
}

#[derive(Debug, Default)]
struct TypedAlignedItemChecksumSink {
    checksum: u64,
    records: u64,
    items: u64,
    record_item_accum: u64,
}

impl TypedAlignedItemChecksumSink {
    #[inline]
    fn mix_u64(&mut self, value: u64) {
        self.checksum ^= value.wrapping_add(0x9f2e_8d71_74a9_1c3b);
        self.checksum = self.checksum.rotate_left(11);
    }

    #[inline]
    fn record_mix_item(&mut self, frn: u16, raw_len: usize) {
        let packed = (u64::from(frn) << 48) ^ (raw_len as u64);
        self.record_item_accum ^= packed.rotate_left(u32::from(frn & 63));
    }

    #[inline]
    fn finalize_record(&mut self) {
        let folded = self.record_item_accum.rotate_left(19) ^ 0x6a09_e667_f3bc_c909;
        self.mix_u64(folded);
    }
}

impl<'data> TypedRecordSink<'data> for TypedAlignedItemChecksumSink {
    type Error = std::convert::Infallible;

    fn on_record(&mut self, record: RecordRef<'_, 'data>) -> Result<(), Self::Error> {
        self.records += 1;
        self.record_item_accum = 0;

        for (frn, raw) in record.present_items() {
            self.items += 1;
            let raw = black_box(raw);
            self.record_mix_item(frn, raw.len());
        }

        for nested in record.nested_items() {
            self.items += 1;
            let raw = black_box(nested.raw());
            self.record_mix_item(nested.frn(), raw.len());
        }

        self.finalize_record();
        Ok(())
    }
}

#[derive(Debug, Default)]
struct AlignedFullUntypedSink {
    checksum: u64,
    records: u64,
    items: u64,
    fields: u64,
    record_item_accum: u64,
    record_field_accum: u64,
}

impl AlignedFullUntypedSink {
    #[inline]
    fn mix_u64(&mut self, value: u64) {
        self.checksum ^= value.wrapping_add(0xd1b5_4a32_d192_ed03);
        self.checksum = self.checksum.rotate_left(13);
    }

    #[inline]
    fn record_mix_item(&mut self, frn: u16, raw_len: usize) {
        let packed = (u64::from(frn) << 48) ^ (raw_len as u64);
        self.record_item_accum ^= packed.rotate_left(u32::from(frn & 63));
    }

    #[inline]
    fn record_mix_field(&mut self, field_id: u32, bit_offset: u16, bit_len: u16) {
        let packed =
            (u64::from(field_id) << 32) ^ (u64::from(bit_offset) << 16) ^ u64::from(bit_len);
        self.record_field_accum ^= packed.rotate_left(u32::from(bit_offset & 63));
    }

    #[inline]
    fn finalize_record(&mut self) {
        let folded =
            self.record_item_accum.rotate_left(17) ^ self.record_field_accum.rotate_left(7);
        self.mix_u64(folded);
    }
}

impl DecodeEventSink for AlignedFullUntypedSink {
    type Error = DecodeError;

    fn wants_field_raw(&self) -> bool {
        true
    }

    fn on_record_start(&mut self, _record_idx: u32) -> Result<(), DecodeError> {
        self.records += 1;
        self.record_item_accum = 0;
        self.record_field_accum = 0;
        Ok(())
    }

    fn on_item(&mut self, _profile: ProfileId, frn: u16, raw: &[u8]) -> Result<(), DecodeError> {
        self.items += 1;
        self.record_mix_item(frn, black_box(raw).len());
        Ok(())
    }

    fn on_field_raw(&mut self, field_id: u32, bits: BitSliceView<'_>) -> Result<(), DecodeError> {
        self.fields += 1;
        self.record_mix_field(field_id, bits.bit_offset(), bits.bit_len());
        Ok(())
    }

    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), DecodeError> {
        self.finalize_record();
        Ok(())
    }
}

#[derive(Debug)]
struct TypedAlignedFullChecksumSink {
    catalog: FullAlignedCatalog,
    checksum: u64,
    records: u64,
    items: u64,
    fields: u64,
    record_item_accum: u64,
    record_field_accum: u64,
}

impl TypedAlignedFullChecksumSink {
    fn new(catalog: FullAlignedCatalog) -> Self {
        Self {
            catalog,
            checksum: 0,
            records: 0,
            items: 0,
            fields: 0,
            record_item_accum: 0,
            record_field_accum: 0,
        }
    }

    #[inline]
    fn mix_u64(&mut self, value: u64) {
        self.checksum ^= value.wrapping_add(0xd1b5_4a32_d192_ed03);
        self.checksum = self.checksum.rotate_left(13);
    }

    #[inline]
    fn record_mix_item(&mut self, frn: u16, raw_len: usize) {
        let packed = (u64::from(frn) << 48) ^ (raw_len as u64);
        self.record_item_accum ^= packed.rotate_left(u32::from(frn & 63));
    }

    #[inline]
    fn record_mix_field(&mut self, field_id: u32, bit_offset: u16, bit_len: u16) {
        let packed =
            (u64::from(field_id) << 32) ^ (u64::from(bit_offset) << 16) ^ u64::from(bit_len);
        self.record_field_accum ^= packed.rotate_left(u32::from(bit_offset & 63));
    }

    #[inline]
    fn finalize_record(&mut self) {
        let folded =
            self.record_item_accum.rotate_left(17) ^ self.record_field_accum.rotate_left(7);
        self.mix_u64(folded);
    }

    fn mix_fields_for_raw(
        &mut self,
        tables: AlignedFieldTables,
        frn: u16,
        raw: &[u8],
    ) -> Result<(), String> {
        let item_idx_u16 = *tables
            .frn_to_item
            .get(usize::from(frn))
            .ok_or_else(|| format!("field-table FRN out of bounds: frn={frn}"))?;
        if item_idx_u16 == FRN_MISSING_SENTINEL {
            return Err(format!("field-table FRN has no item mapping: frn={frn}"));
        }
        let item_idx = usize::from(item_idx_u16);
        let field_start = usize::try_from(
            *tables
                .item_field_offset
                .get(item_idx)
                .ok_or_else(|| format!("item_field_offset out of bounds: item_idx={item_idx}"))?,
        )
        .map_err(|_| format!("item_field_offset does not fit usize: item_idx={item_idx}"))?;
        let field_len = usize::from(
            *tables
                .item_field_len
                .get(item_idx)
                .ok_or_else(|| format!("item_field_len out of bounds: item_idx={item_idx}"))?,
        );
        let field_end = field_start
            .checked_add(field_len)
            .ok_or_else(|| format!("field range overflow: item_idx={item_idx}"))?;
        let raw_bits = raw.len().saturating_mul(8);

        for field_idx in field_start..field_end {
            let mut runtime_field_id = *tables
                .field_id
                .get(field_idx)
                .ok_or_else(|| format!("field_id out of bounds: field_idx={field_idx}"))?;
            if tables.ref_namespace {
                if (runtime_field_id & REF_FIELD_ID_NAMESPACE_BIT) != 0 {
                    return Err(format!(
                        "generated REF field_id collides with namespace bit: field_id={runtime_field_id}"
                    ));
                }
                runtime_field_id |= REF_FIELD_ID_NAMESPACE_BIT;
            }

            let bit_offset = *tables
                .field_bit_offset
                .get(field_idx)
                .ok_or_else(|| format!("field_bit_offset out of bounds: field_idx={field_idx}"))?;
            let bit_len = *tables
                .field_bit_len
                .get(field_idx)
                .ok_or_else(|| format!("field_bit_len out of bounds: field_idx={field_idx}"))?;
            let bit_end = usize::from(bit_offset)
                .checked_add(usize::from(bit_len))
                .ok_or_else(|| format!("field bit range overflow: field_idx={field_idx}"))?;
            if bit_end > raw_bits {
                return Err(format!(
                    "field bit range exceeds item bytes: field_idx={field_idx} raw_len={}",
                    raw.len()
                ));
            }
            self.fields += 1;
            self.record_mix_field(runtime_field_id, bit_offset, bit_len);
        }

        Ok(())
    }
}

impl<'data> TypedRecordSink<'data> for TypedAlignedFullChecksumSink {
    type Error = String;

    fn on_record(&mut self, record: RecordRef<'_, 'data>) -> Result<(), Self::Error> {
        self.records += 1;
        self.record_item_accum = 0;
        self.record_field_accum = 0;

        for (frn, raw) in record.present_items() {
            self.items += 1;
            let raw = black_box(raw);
            self.record_mix_item(frn, raw.len());
            self.mix_fields_for_raw(self.catalog.cat, frn, raw)?;
        }

        for nested in record.nested_items() {
            self.items += 1;
            let raw = black_box(nested.raw());
            self.record_mix_item(nested.frn(), raw.len());
            let tables = self.catalog.nested_ref.ok_or_else(|| {
                "missing nested REF field tables for typed full-aligned sink".to_string()
            })?;
            self.mix_fields_for_raw(tables, nested.frn(), raw)?;
        }

        self.finalize_record();
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
enum TypedBenchWorkload {
    CatOnly,
    CatRefEnabled,
}

impl TypedBenchWorkload {
    fn from_env() -> Result<Self, String> {
        let raw = std::env::var("RUSTERIX_TYPED_BENCH_WORKLOAD")
            .unwrap_or_else(|_| "CAT+REF-enabled".to_string());
        let normalized = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "cat-only" | "cat_only" | "catonly" => Ok(Self::CatOnly),
            "cat+ref-enabled" | "cat+ref" | "cat_ref_enabled" | "cat-ref-enabled"
            | "catrefenabled" => Ok(Self::CatRefEnabled),
            _ => Err(format!(
                "invalid RUSTERIX_TYPED_BENCH_WORKLOAD='{raw}'; expected one of: CAT-only, CAT+REF-enabled"
            )),
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::CatOnly => "CAT-only",
            Self::CatRefEnabled => "CAT+REF-enabled",
        }
    }

    const fn variation_tags(self) -> &'static str {
        match self {
            Self::CatOnly => "repetitive,nested/explicit(raw-fallback)",
            Self::CatRefEnabled => "repetitive,nested/explicit(typed)",
        }
    }

    const fn baseline_reference(self) -> &'static str {
        match self {
            Self::CatOnly => {
                "docs/benchmarks/artifacts/session-07-bench-20260222T135924Z.txt#decode_events_in_block_counters"
            }
            Self::CatRefEnabled => {
                "docs/plans/implementation-plan-buildtime-fast-core.md#2026-02-23-t-064-counters-baseline"
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct TypedVariationCoverage {
    repetitive: bool,
    nested_explicit: bool,
}

#[derive(Debug)]
struct BenchState {
    dataset: Vec<u8>,
    frames: Vec<FrameRange>,
    bytes_per_iteration: u64,
}

fn cat_binding() -> Binding {
    Binding::new(
        EXPECTED_CATEGORY,
        Edition::new(CAT_EDITION_MAJOR, CAT_EDITION_MINOR),
    )
}

fn cat_binding_with_ref() -> Binding {
    cat_binding().with_ref_edition(Edition::new(REF_EDITION_MAJOR, REF_EDITION_MINOR))
}

fn cat_binding_with_missing_ref() -> Binding {
    cat_binding().with_ref_edition(Edition::new(
        MISSING_REF_EDITION_MAJOR,
        MISSING_REF_EDITION_MINOR,
    ))
}

fn typed_binding_for_workload(workload: TypedBenchWorkload) -> Binding {
    match workload {
        TypedBenchWorkload::CatOnly => cat_binding_with_missing_ref(),
        TypedBenchWorkload::CatRefEnabled => cat_binding_with_ref(),
    }
}

fn untyped_binding_for_workload(workload: TypedBenchWorkload) -> Binding {
    match workload {
        TypedBenchWorkload::CatOnly => cat_binding(),
        TypedBenchWorkload::CatRefEnabled => cat_binding_with_ref(),
    }
}

const fn full_aligned_catalog_for_workload(workload: TypedBenchWorkload) -> FullAlignedCatalog {
    match workload {
        TypedBenchWorkload::CatOnly => FullAlignedCatalog {
            cat: cat_field_tables(),
            nested_ref: None,
        },
        TypedBenchWorkload::CatRefEnabled => FullAlignedCatalog {
            cat: cat_field_tables(),
            nested_ref: Some(ref_field_tables()),
        },
    }
}

const fn typed_options_for_workload(_workload: TypedBenchWorkload) -> CodecOptions {
    CodecOptions::new()
        .with_nested_policy(NestedTypedPolicy::RawFallback)
        .with_invalid_fspec_policy(InvalidFspecPolicy::Strict)
}

fn default_dataset_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../sample-data")
        .join("cat048_frames.bin")
}

fn parse_frame_ranges(dataset: &[u8]) -> Result<Vec<FrameRange>, String> {
    let mut ranges = Vec::new();
    let mut cursor = 0usize;

    while cursor < dataset.len() {
        if dataset.len() - cursor < 3 {
            return Err(format!(
                "truncated CAT+LEN header at offset {cursor} (remaining={})",
                dataset.len() - cursor
            ));
        }

        if dataset[cursor] != EXPECTED_CATEGORY {
            return Err(format!(
                "unexpected category at offset {cursor}: expected={EXPECTED_CATEGORY}, got={}",
                dataset[cursor]
            ));
        }

        let len = usize::from(u16::from_be_bytes([
            dataset[cursor + 1],
            dataset[cursor + 2],
        ]));
        if len < 3 {
            return Err(format!("invalid CAT+LEN length {len} at offset {cursor}"));
        }

        let end = cursor
            .checked_add(len)
            .ok_or_else(|| format!("block end overflow at offset {cursor}"))?;
        if end > dataset.len() {
            return Err(format!(
                "truncated block at offset {cursor}: len={len} remaining={}",
                dataset.len() - cursor
            ));
        }

        ranges.push(FrameRange { start: cursor, end });
        cursor = end;
    }

    if ranges.is_empty() {
        return Err("dataset is empty after CAT+LEN parsing".to_string());
    }

    Ok(ranges)
}

fn parse_expected_checksum_env() -> Result<u64, String> {
    let raw = std::env::var("RUSTERIX_BENCH_EXPECTED_CHECKSUM")
        .map_err(|_| "missing required env var RUSTERIX_BENCH_EXPECTED_CHECKSUM".to_string())?;
    parse_checksum_env_value("RUSTERIX_BENCH_EXPECTED_CHECKSUM", &raw)
}

fn parse_checksum_env_value(var_name: &str, raw: &str) -> Result<u64, String> {
    let trimmed = raw.trim();
    let parsed = if let Some(stripped) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        u64::from_str_radix(stripped, 16)
    } else {
        trimmed.parse::<u64>()
    };
    parsed.map_err(|_| format!("invalid {var_name}='{raw}'; expected decimal u64 or hex (0x...)"))
}

fn build_state() -> Result<BenchState, String> {
    let dataset_path = std::env::var("RUSTERIX_BENCH_DATASET")
        .map(PathBuf::from)
        .unwrap_or_else(|_| default_dataset_path());
    let dataset = fs::read(&dataset_path)
        .map_err(|e| format!("failed reading dataset '{}': {e}", dataset_path.display()))?;
    let frames = parse_frame_ranges(&dataset)?;

    let bytes_per_iteration = frames.iter().map(|r| (r.end - r.start) as u64).sum::<u64>();
    eprintln!(
        "criterion-fast-core: dataset={} blocks={} bytes_per_iteration={}",
        dataset_path.display(),
        frames.len(),
        bytes_per_iteration
    );

    Ok(BenchState {
        dataset,
        frames,
        bytes_per_iteration,
    })
}

fn should_skip_benchmark_setup(err: &str) -> bool {
    err == "missing required env var RUSTERIX_BENCH_EXPECTED_CHECKSUM"
        || (std::env::var_os("RUSTERIX_BENCH_DATASET").is_none()
            && err.starts_with("failed reading dataset '"))
}

fn skip_benchmark_setup(label: &str, err: &str) {
    eprintln!("{label}: skipping benchmark setup: {err}");
}

fn decoder_state(
    binding: Binding,
    label: &str,
) -> Result<rusterix_runtime::BoundDecoder<'static>, String> {
    RuntimeRegistry::default_generated()
        .decoder(binding)
        .map_err(|e| format!("failed binding {label} decoder: {e}"))
}

fn typed_decoder_state(
    binding: Binding,
    options: CodecOptions,
    label: &str,
) -> Result<rusterix_runtime::BoundRecordDecoder<'static>, String> {
    RuntimeRegistry::default_generated()
        .record_decoder_with_options(binding, options)
        .map_err(|e| format!("failed binding {label} typed decoder: {e}"))
}

fn run_iteration(
    state: &BenchState,
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> Result<IterationStats, String> {
    let mut sink = FullDecodeChecksumSink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_events_in_block(black_box(frame), &mut sink)
            .map_err(|e| format!("decode failure at frame {frame_idx}: {e}"))?;
        if consumed != frame.len() {
            return Err(format!(
                "decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }

    Ok(IterationStats {
        checksum: sink.checksum,
        records: sink.records,
        items: sink.items,
        fields: sink.fields,
    })
}

fn run_iteration_counters(
    state: &BenchState,
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> Result<CounterStats, String> {
    let mut sink = CounterOnlySink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_events_in_block(black_box(frame), &mut sink)
            .map_err(|e| format!("decode failure at frame {frame_idx}: {e}"))?;
        if consumed != frame.len() {
            return Err(format!(
                "decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }

    Ok(CounterStats {
        records: sink.records,
        items: sink.items,
        fields: sink.fields,
    })
}

fn run_iteration_items_only(
    state: &BenchState,
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> Result<ItemOnlyStats, String> {
    let mut sink = ItemOnlySink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_events_in_block(black_box(frame), &mut sink)
            .map_err(|e| format!("decode failure at frame {frame_idx}: {e}"))?;
        if consumed != frame.len() {
            return Err(format!(
                "decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }

    Ok(ItemOnlyStats {
        records: sink.records,
        items: sink.items,
    })
}

fn run_iteration_typed_full(
    state: &BenchState,
    bound: &rusterix_runtime::BoundRecordDecoder<'static>,
) -> Result<TypedIterationStats, String> {
    let mut sink = TypedChecksumSink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_records_in_block(black_box(frame), &mut sink)
            .map_err(|e| format!("typed decode failure at frame {frame_idx}: {e}"))?;
        if consumed != frame.len() {
            return Err(format!(
                "typed decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }

    Ok(TypedIterationStats {
        checksum: sink.checksum,
        records: sink.records,
        items: sink.items,
        nested_items: sink.nested_items,
    })
}

fn run_iteration_typed_counters(
    state: &BenchState,
    bound: &rusterix_runtime::BoundRecordDecoder<'static>,
) -> Result<TypedCounterStats, String> {
    let mut sink = TypedCounterSink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_records_in_block(black_box(frame), &mut sink)
            .map_err(|e| format!("typed counter decode failure at frame {frame_idx}: {e}"))?;
        if consumed != frame.len() {
            return Err(format!(
                "typed counter decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }

    Ok(TypedCounterStats {
        records: sink.records,
        items: sink.items,
        nested_items: sink.nested_items,
    })
}

fn run_iteration_items_aligned_untyped(
    state: &BenchState,
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> Result<AlignedItemStats, String> {
    let mut sink = ItemChecksumSink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_events_in_block(black_box(frame), &mut sink)
            .map_err(|e| format!("aligned untyped decode failure at frame {frame_idx}: {e}"))?;
        if consumed != frame.len() {
            return Err(format!(
                "aligned untyped decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }
    Ok(AlignedItemStats {
        checksum: sink.checksum,
        records: sink.records,
        items: sink.items,
    })
}

fn run_iteration_items_aligned_typed(
    state: &BenchState,
    bound: &rusterix_runtime::BoundRecordDecoder<'static>,
) -> Result<AlignedItemStats, String> {
    let mut sink = TypedAlignedItemChecksumSink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_records_in_block(black_box(frame), &mut sink)
            .map_err(|e| format!("aligned typed decode failure at frame {frame_idx}: {e}"))?;
        if consumed != frame.len() {
            return Err(format!(
                "aligned typed decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }
    Ok(AlignedItemStats {
        checksum: sink.checksum,
        records: sink.records,
        items: sink.items,
    })
}

fn run_iteration_full_aligned_untyped(
    state: &BenchState,
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> Result<AlignedFullStats, String> {
    let mut sink = AlignedFullUntypedSink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_events_in_block(black_box(frame), &mut sink)
            .map_err(|e| {
                format!("full-aligned untyped decode failure at frame {frame_idx}: {e}")
            })?;
        if consumed != frame.len() {
            return Err(format!(
                "full-aligned untyped decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }
    Ok(AlignedFullStats {
        checksum: sink.checksum,
        records: sink.records,
        items: sink.items,
        fields: sink.fields,
    })
}

fn run_iteration_full_aligned_typed(
    state: &BenchState,
    bound: &rusterix_runtime::BoundRecordDecoder<'static>,
    catalog: FullAlignedCatalog,
) -> Result<AlignedFullStats, String> {
    let mut sink = TypedAlignedFullChecksumSink::new(catalog);
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_records_in_block(black_box(frame), &mut sink)
            .map_err(|e| format!("full-aligned typed decode failure at frame {frame_idx}: {e}"))?;
        if consumed != frame.len() {
            return Err(format!(
                "full-aligned typed decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }
    Ok(AlignedFullStats {
        checksum: sink.checksum,
        records: sink.records,
        items: sink.items,
        fields: sink.fields,
    })
}

fn repetitive_regular_probe_block() -> [u8; 22] {
    [
        48, 0, 22, 0x01, 0x20, 0x02, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x20, 0x21,
        0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
    ]
}

fn nested_explicit_probe_block() -> [u8; 12] {
    [
        48, 0, 12, 0x01, 0x01, 0x01, 0x02, 0x05, 0x08, 0xDE, 0xAD, 0xBE,
    ]
}

fn probe_typed_variation_coverage(
    workload: TypedBenchWorkload,
    bound: &rusterix_runtime::BoundRecordDecoder<'static>,
) -> Result<TypedVariationCoverage, String> {
    let repetitive_block = repetitive_regular_probe_block();
    let mut repetitive_sink = TypedCounterSink::default();
    let repetitive_consumed = bound
        .decode_records_in_block(&repetitive_block, &mut repetitive_sink)
        .map_err(|e| format!("typed repetitive probe failed: {e}"))?;
    if repetitive_consumed != repetitive_block.len() {
        return Err(format!(
            "typed repetitive probe length mismatch: consumed={repetitive_consumed}, expected={}",
            repetitive_block.len()
        ));
    }
    let repetitive = repetitive_sink.records > 0 && repetitive_sink.items > 0;

    let nested_block = nested_explicit_probe_block();
    let mut nested_sink = TypedCounterSink::default();
    let nested_consumed = bound
        .decode_records_in_block(&nested_block, &mut nested_sink)
        .map_err(|e| format!("typed nested/explicit probe failed: {e}"))?;
    if nested_consumed != nested_block.len() {
        return Err(format!(
            "typed nested/explicit probe length mismatch: consumed={nested_consumed}, expected={}",
            nested_block.len()
        ));
    }
    let nested_explicit = match workload {
        TypedBenchWorkload::CatOnly => nested_sink.items > 0 && nested_sink.nested_items == 0,
        TypedBenchWorkload::CatRefEnabled => nested_sink.nested_items > 0,
    };

    Ok(TypedVariationCoverage {
        repetitive,
        nested_explicit,
    })
}

fn discover_view_field_ids(
    state: &BenchState,
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> Result<Vec<u32>, String> {
    let mut sink = FieldIdDiscoverySink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let consumed = bound
            .decode_events_in_block(black_box(frame), &mut sink)
            .map_err(|e| format!("field-id discovery decode failure at frame {frame_idx}: {e}"))?;
        if consumed != frame.len() {
            return Err(format!(
                "field-id discovery decode length mismatch at frame {frame_idx}: consumed={consumed}, expected={}",
                frame.len()
            ));
        }
        black_box(consumed);
    }

    sink.field_ids.sort_unstable();
    sink.field_ids.dedup();
    Ok(sink.field_ids)
}

fn run_iteration_view_full(
    state: &BenchState,
    bound: &rusterix_runtime::BoundDecoder<'static>,
    field_ids: &[u32],
) -> Result<IterationStats, String> {
    let mut sink = FullDecodeChecksumSink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let view = bound
            .decode_view_block(black_box(frame))
            .map_err(|e| format!("view decode failure at frame {frame_idx}: {e}"))?;
        if view.block().len() != frame.len() {
            return Err(format!(
                "view decode length mismatch at frame {frame_idx}: block_len={}, expected={}",
                view.block().len(),
                frame.len()
            ));
        }

        for record_idx in 0..view.record_count() {
            let record_idx_u32 = u32::try_from(record_idx).map_err(|_| {
                format!("view record index overflow at frame {frame_idx}: {record_idx}")
            })?;
            sink.on_record_start(record_idx_u32).map_err(|e| {
                format!("view record-start callback failure at frame {frame_idx}: {e}")
            })?;

            let item_count = view.record_item_count(record_idx).ok_or_else(|| {
                format!("view missing record_item_count for frame {frame_idx} record {record_idx}")
            })?;
            for item_pos in 0..item_count {
                let (profile, frn, raw) =
                    view.item_raw_with_profile(record_idx, item_pos).ok_or_else(|| {
                    format!(
                        "view missing item_raw_with_profile for frame {frame_idx} record {record_idx} item_pos {item_pos}"
                    )
                })?;
                sink.on_item(profile, frn, black_box(raw))
                    .map_err(|e| format!("view item callback failure at frame {frame_idx}: {e}"))?;
            }

            for field_id in field_ids {
                let Some(bits) = view
                    .field_raw(record_idx, *field_id)
                    .map_err(|e| format!("view field_raw failure at frame {frame_idx}: {e}"))?
                else {
                    continue;
                };
                sink.on_field_raw(*field_id, bits).map_err(|e| {
                    format!("view field callback failure at frame {frame_idx}: {e}")
                })?;
            }

            sink.on_record_end(record_idx_u32).map_err(|e| {
                format!("view record-end callback failure at frame {frame_idx}: {e}")
            })?;
        }
    }

    Ok(IterationStats {
        checksum: sink.checksum,
        records: sink.records,
        items: sink.items,
        fields: sink.fields,
    })
}

fn run_iteration_view_counters(
    state: &BenchState,
    bound: &rusterix_runtime::BoundDecoder<'static>,
    field_ids: &[u32],
) -> Result<CounterStats, String> {
    let mut sink = CounterOnlySink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let view = bound
            .decode_view_block(black_box(frame))
            .map_err(|e| format!("view decode failure at frame {frame_idx}: {e}"))?;
        if view.block().len() != frame.len() {
            return Err(format!(
                "view decode length mismatch at frame {frame_idx}: block_len={}, expected={}",
                view.block().len(),
                frame.len()
            ));
        }

        for record_idx in 0..view.record_count() {
            let record_idx_u32 = u32::try_from(record_idx).map_err(|_| {
                format!("view record index overflow at frame {frame_idx}: {record_idx}")
            })?;
            sink.on_record_start(record_idx_u32).map_err(|e| {
                format!("view record-start callback failure at frame {frame_idx}: {e}")
            })?;

            let item_count = view.record_item_count(record_idx).ok_or_else(|| {
                format!("view missing record_item_count for frame {frame_idx} record {record_idx}")
            })?;
            for item_pos in 0..item_count {
                let (profile, frn, raw) =
                    view.item_raw_with_profile(record_idx, item_pos).ok_or_else(|| {
                    format!(
                        "view missing item_raw_with_profile for frame {frame_idx} record {record_idx} item_pos {item_pos}"
                    )
                })?;
                sink.on_item(profile, frn, black_box(raw))
                    .map_err(|e| format!("view item callback failure at frame {frame_idx}: {e}"))?;
            }

            for field_id in field_ids {
                let Some(bits) = view
                    .field_raw(record_idx, *field_id)
                    .map_err(|e| format!("view field_raw failure at frame {frame_idx}: {e}"))?
                else {
                    continue;
                };
                sink.on_field_raw(*field_id, bits).map_err(|e| {
                    format!("view field callback failure at frame {frame_idx}: {e}")
                })?;
            }

            sink.on_record_end(record_idx_u32).map_err(|e| {
                format!("view record-end callback failure at frame {frame_idx}: {e}")
            })?;
        }
    }

    Ok(CounterStats {
        records: sink.records,
        items: sink.items,
        fields: sink.fields,
    })
}

fn run_iteration_view_items_only(
    state: &BenchState,
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> Result<ItemOnlyStats, String> {
    let mut sink = ItemOnlySink::default();
    for (frame_idx, range) in state.frames.iter().enumerate() {
        let frame = &state.dataset[range.start..range.end];
        let view = bound
            .decode_view_block(black_box(frame))
            .map_err(|e| format!("view decode failure at frame {frame_idx}: {e}"))?;
        if view.block().len() != frame.len() {
            return Err(format!(
                "view decode length mismatch at frame {frame_idx}: block_len={}, expected={}",
                view.block().len(),
                frame.len()
            ));
        }

        for record_idx in 0..view.record_count() {
            let record_idx_u32 = u32::try_from(record_idx).map_err(|_| {
                format!("view record index overflow at frame {frame_idx}: {record_idx}")
            })?;
            sink.on_record_start(record_idx_u32).map_err(|e| {
                format!("view record-start callback failure at frame {frame_idx}: {e}")
            })?;

            let item_count = view.record_item_count(record_idx).ok_or_else(|| {
                format!("view missing record_item_count for frame {frame_idx} record {record_idx}")
            })?;
            for item_pos in 0..item_count {
                let (profile, frn, raw) =
                    view.item_raw_with_profile(record_idx, item_pos).ok_or_else(|| {
                    format!(
                        "view missing item_raw_with_profile for frame {frame_idx} record {record_idx} item_pos {item_pos}"
                    )
                })?;
                sink.on_item(profile, frn, black_box(raw))
                    .map_err(|e| format!("view item callback failure at frame {frame_idx}: {e}"))?;
            }

            sink.on_record_end(record_idx_u32).map_err(|e| {
                format!("view record-end callback failure at frame {frame_idx}: {e}")
            })?;
        }
    }

    Ok(ItemOnlyStats {
        records: sink.records,
        items: sink.items,
    })
}
