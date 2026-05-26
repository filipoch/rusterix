use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use rusterix_bench::encode_workload::{
    DENSE_RECORD_COUNT, SPARSE_RECORD_COUNT, build_cat001_sparse_high_frn_records,
    build_cat048_dense_records, cat001_binding, cat048_binding, rolling_checksum,
};
use rusterix_runtime::RuntimeRegistry;

struct CountingGlobalAlloc;

static ALLOC_CALLS: AtomicU64 = AtomicU64::new(0);
static REALLOC_CALLS: AtomicU64 = AtomicU64::new(0);

#[global_allocator]
static GLOBAL_ALLOCATOR: CountingGlobalAlloc = CountingGlobalAlloc;

// Bench-only allocator probe used for encode release-gate evidence.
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

fn benchmark_encode_core(c: &mut Criterion) {
    let runtime = RuntimeRegistry::default_generated();
    let bound_cat048 = runtime
        .encoder(cat048_binding())
        .unwrap_or_else(|e| panic!("benchmark setup failed (CAT048 bind): {e}"));
    let bound_cat001 = runtime
        .encoder(cat001_binding())
        .unwrap_or_else(|e| panic!("benchmark setup failed (CAT001 bind): {e}"));

    let dense_records = build_cat048_dense_records();
    let sparse_records = build_cat001_sparse_high_frn_records();

    let dense_baseline = bound_cat048
        .encode_block_slots(&dense_records)
        .unwrap_or_else(|e| panic!("benchmark setup failed (CAT048 baseline): {e}"));
    let dense_checksum = rolling_checksum(&dense_baseline);
    let sparse_baseline = bound_cat001
        .encode_block_slots(&sparse_records)
        .unwrap_or_else(|e| panic!("benchmark setup failed (CAT001 sparse baseline): {e}"));
    let sparse_checksum = rolling_checksum(&sparse_baseline);

    eprintln!(
        "criterion-encode-core: baseline dense_bytes={} dense_records={} sparse_bytes={} sparse_records={} dense_checksum=0x{:016x} sparse_checksum=0x{:016x}",
        dense_baseline.len(),
        DENSE_RECORD_COUNT,
        sparse_baseline.len(),
        SPARSE_RECORD_COUNT,
        dense_checksum,
        sparse_checksum
    );

    reset_alloc_probe();
    let _ = bound_cat048
        .encode_block_slots(&dense_records)
        .unwrap_or_else(|e| panic!("allocation probe (dense_new_vec) failed: {e}"));
    let dense_new_vec_alloc_calls = alloc_probe_calls_total();

    let mut dense_reuse_out = Vec::with_capacity(dense_baseline.len());
    reset_alloc_probe();
    bound_cat048
        .encode_block_slots_into(&dense_records, &mut dense_reuse_out)
        .unwrap_or_else(|e| panic!("allocation probe (dense_into_reuse) failed: {e}"));
    let dense_into_reuse_alloc_calls = alloc_probe_calls_total();

    let mut sparse_reuse_out = Vec::with_capacity(sparse_baseline.len());
    reset_alloc_probe();
    bound_cat001
        .encode_block_slots_into(&sparse_records, &mut sparse_reuse_out)
        .unwrap_or_else(|e| panic!("allocation probe (sparse_into_reuse) failed: {e}"));
    sparse_reuse_out.clear();
    bound_cat001
        .encode_block_slots_into(&sparse_records, &mut sparse_reuse_out)
        .unwrap_or_else(|e| panic!("allocation probe (sparse_into_reuse second pass) failed: {e}"));
    let sparse_into_reuse_alloc_calls = alloc_probe_calls_total();

    eprintln!(
        "criterion-encode-core: allocation_probe dense_new_vec_alloc_calls={} dense_new_vec_allocs_per_record={:.12} dense_into_reuse_alloc_calls={} dense_into_reuse_allocs_per_record={:.12} sparse_into_reuse_alloc_calls={} sparse_into_reuse_allocs_per_record={:.12}",
        dense_new_vec_alloc_calls,
        dense_new_vec_alloc_calls as f64 / DENSE_RECORD_COUNT as f64,
        dense_into_reuse_alloc_calls,
        dense_into_reuse_alloc_calls as f64 / DENSE_RECORD_COUNT as f64,
        sparse_into_reuse_alloc_calls,
        sparse_into_reuse_alloc_calls as f64 / (SPARSE_RECORD_COUNT as f64 * 2.0),
    );

    let mut group = c.benchmark_group("encode_core");
    group.throughput(Throughput::Bytes(dense_baseline.len() as u64));
    group.bench_function("encode_cat048_new_vec_dense", |b| {
        b.iter(|| {
            let encoded = bound_cat048
                .encode_block_slots(&dense_records)
                .unwrap_or_else(|e| panic!("encode failed: {e}"));
            let checksum = rolling_checksum(&encoded);
            assert_eq!(
                checksum, dense_checksum,
                "CAT048 dense checksum drift across benchmark iterations"
            );
            black_box(checksum);
            black_box(encoded.len());
        });
    });

    let mut dense_out = Vec::with_capacity(dense_baseline.len());
    group.bench_function("encode_cat048_into_reuse_dense", |b| {
        b.iter(|| {
            dense_out.clear();
            bound_cat048
                .encode_block_slots_into(&dense_records, &mut dense_out)
                .unwrap_or_else(|e| panic!("encode failed: {e}"));
            let checksum = rolling_checksum(&dense_out);
            assert_eq!(
                checksum, dense_checksum,
                "CAT048 dense-into checksum drift across benchmark iterations"
            );
            black_box(checksum);
            black_box(dense_out.len());
        });
    });
    group.finish();

    let mut sparse_group = c.benchmark_group("encode_core");
    sparse_group.throughput(Throughput::Bytes(sparse_baseline.len() as u64));
    let mut sparse_out = Vec::with_capacity(sparse_baseline.len());
    sparse_group.bench_function("encode_cat001_into_reuse_sparse_high_frn", |b| {
        b.iter(|| {
            sparse_out.clear();
            bound_cat001
                .encode_block_slots_into(&sparse_records, &mut sparse_out)
                .unwrap_or_else(|e| panic!("encode failed: {e}"));
            let checksum = rolling_checksum(&sparse_out);
            assert_eq!(
                checksum, sparse_checksum,
                "CAT001 sparse checksum drift across benchmark iterations"
            );
            black_box(checksum);
            black_box(sparse_out.len());
        });
    });
    sparse_group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(3));
    targets = benchmark_encode_core
}
criterion_main!(benches);
