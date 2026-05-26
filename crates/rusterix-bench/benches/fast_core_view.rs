#![allow(dead_code)]
include!("shared/fast_core_common.rs");

fn benchmark_fast_core_view(c: &mut Criterion) {
    let state = match build_state() {
        Ok(state) => state,
        Err(err) if should_skip_benchmark_setup(&err) => {
            skip_benchmark_setup("criterion-fast-core-view", &err);
            return;
        }
        Err(err) => panic!("benchmark setup failed: {err}"),
    };
    let bound_cat = decoder_state(cat_binding(), "CAT048/1.32")
        .unwrap_or_else(|e| panic!("benchmark setup failed: {e}"));

    let view_field_ids = discover_view_field_ids(&state, &bound_cat)
        .unwrap_or_else(|e| panic!("view field-id discovery failed: {e}"));
    eprintln!(
        "criterion-fast-core-view: view_field_probe_ids count={}",
        view_field_ids.len()
    );

    let view_baseline = run_iteration_view_full(&state, &bound_cat, &view_field_ids)
        .unwrap_or_else(|e| panic!("baseline view decode failed: {e}"));
    eprintln!(
        "criterion-fast-core-view: view_baseline checksum=0x{:016x} records={} items={} fields={}",
        view_baseline.checksum, view_baseline.records, view_baseline.items, view_baseline.fields
    );

    let view_counters_baseline = run_iteration_view_counters(&state, &bound_cat, &view_field_ids)
        .unwrap_or_else(|e| panic!("baseline view counters decode failed: {e}"));
    eprintln!(
        "criterion-fast-core-view: view_counters_baseline records={} items={} fields={}",
        view_counters_baseline.records, view_counters_baseline.items, view_counters_baseline.fields
    );

    let view_items_only_baseline = run_iteration_view_items_only(&state, &bound_cat)
        .unwrap_or_else(|e| panic!("baseline view items-only decode failed: {e}"));
    eprintln!(
        "criterion-fast-core-view: view_items_only_baseline records={} items={}",
        view_items_only_baseline.records, view_items_only_baseline.items
    );

    reset_alloc_probe();
    let _ = run_iteration_view_full(&state, &bound_cat, &view_field_ids)
        .unwrap_or_else(|e| panic!("allocation probe (view_full) failed: {e}"));
    let view_full_alloc_calls = alloc_probe_calls_total();
    reset_alloc_probe();
    let _ = run_iteration_view_counters(&state, &bound_cat, &view_field_ids)
        .unwrap_or_else(|e| panic!("allocation probe (view_counters) failed: {e}"));
    let view_counters_alloc_calls = alloc_probe_calls_total();
    reset_alloc_probe();
    let _ = run_iteration_view_items_only(&state, &bound_cat)
        .unwrap_or_else(|e| panic!("allocation probe (view_items_only) failed: {e}"));
    let view_items_only_alloc_calls = alloc_probe_calls_total();
    eprintln!(
        "criterion-fast-core-view: allocation_probe_view full_alloc_calls={} full_allocs_per_record={:.12} counters_alloc_calls={} counters_allocs_per_record={:.12} items_only_alloc_calls={} items_only_allocs_per_record={:.12}",
        view_full_alloc_calls,
        view_full_alloc_calls as f64 / view_baseline.records as f64,
        view_counters_alloc_calls,
        view_counters_alloc_calls as f64 / view_counters_baseline.records as f64,
        view_items_only_alloc_calls,
        view_items_only_alloc_calls as f64 / view_items_only_baseline.records as f64,
    );

    let mut group = c.benchmark_group("fast_core");
    group.throughput(Throughput::Bytes(state.bytes_per_iteration));
    group.bench_function("decode_view_block_full", |b| {
        b.iter(|| {
            let stats = run_iteration_view_full(&state, &bound_cat, &view_field_ids)
                .unwrap_or_else(|e| panic!("decode_view_block failed: {e}"));
            assert_eq!(
                stats.checksum, view_baseline.checksum,
                "view checksum drift across iterations"
            );
            assert_eq!(
                stats.records, view_baseline.records,
                "view record-count drift across iterations"
            );
            assert_eq!(
                stats.items, view_baseline.items,
                "view item-count drift across iterations"
            );
            assert_eq!(
                stats.fields, view_baseline.fields,
                "view field-count drift across iterations"
            );
            black_box(stats.checksum);
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.fields);
        });
    });
    group.bench_function("decode_view_block_counters", |b| {
        b.iter(|| {
            let stats = run_iteration_view_counters(&state, &bound_cat, &view_field_ids)
                .unwrap_or_else(|e| panic!("decode_view_block failed: {e}"));
            assert_eq!(
                stats.records, view_counters_baseline.records,
                "view record-count drift across iterations"
            );
            assert_eq!(
                stats.items, view_counters_baseline.items,
                "view item-count drift across iterations"
            );
            assert_eq!(
                stats.fields, view_counters_baseline.fields,
                "view field-count drift across iterations"
            );
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.fields);
        });
    });
    group.bench_function("decode_view_block_items_only", |b| {
        b.iter(|| {
            let stats = run_iteration_view_items_only(&state, &bound_cat)
                .unwrap_or_else(|e| panic!("decode_view_block failed: {e}"));
            assert_eq!(
                stats.records, view_items_only_baseline.records,
                "view record-count drift across iterations"
            );
            assert_eq!(
                stats.items, view_items_only_baseline.items,
                "view item-count drift across iterations"
            );
            black_box(stats.records);
            black_box(stats.items);
        });
    });
    group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .sample_size(20)
        .warm_up_time(Duration::from_secs(5));
    targets = benchmark_fast_core_view
}
criterion_main!(benches);
