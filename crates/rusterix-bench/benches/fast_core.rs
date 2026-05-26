#![allow(dead_code)]
include!("shared/fast_core_common.rs");

fn benchmark_fast_core(c: &mut Criterion) {
    let expected_checksum = match parse_expected_checksum_env() {
        Ok(value) => value,
        Err(err) if should_skip_benchmark_setup(&err) => {
            skip_benchmark_setup("criterion-fast-core", &err);
            return;
        }
        Err(err) => panic!("benchmark setup failed: {err}"),
    };
    let state = match build_state() {
        Ok(state) => state,
        Err(err) if should_skip_benchmark_setup(&err) => {
            skip_benchmark_setup("criterion-fast-core", &err);
            return;
        }
        Err(err) => panic!("benchmark setup failed: {err}"),
    };
    let bound_cat = decoder_state(cat_binding(), "CAT048/1.32")
        .unwrap_or_else(|e| panic!("benchmark setup failed: {e}"));

    let baseline =
        run_iteration(&state, &bound_cat).unwrap_or_else(|e| panic!("baseline decode failed: {e}"));
    eprintln!(
        "criterion-fast-core: baseline_checksum=0x{:016x} records={} items={} fields={}",
        baseline.checksum, baseline.records, baseline.items, baseline.fields
    );

    assert_eq!(
        baseline.checksum, expected_checksum,
        "checksum mismatch: expected=0x{expected_checksum:016x}, got=0x{:016x}",
        baseline.checksum
    );
    eprintln!("criterion-fast-core: expected checksum validated: 0x{expected_checksum:016x}");

    let counters_baseline = run_iteration_counters(&state, &bound_cat)
        .unwrap_or_else(|e| panic!("baseline counter decode failed: {e}"));
    eprintln!(
        "criterion-fast-core: counters_baseline records={} items={} fields={}",
        counters_baseline.records, counters_baseline.items, counters_baseline.fields
    );

    let items_only_baseline = run_iteration_items_only(&state, &bound_cat)
        .unwrap_or_else(|e| panic!("baseline items-only decode failed: {e}"));
    eprintln!(
        "criterion-fast-core: items_only_baseline records={} items={}",
        items_only_baseline.records, items_only_baseline.items
    );

    let typed_workload =
        TypedBenchWorkload::from_env().unwrap_or_else(|e| panic!("benchmark setup failed: {e}"));
    let typed_binding = typed_binding_for_workload(typed_workload);
    let full_aligned_catalog = full_aligned_catalog_for_workload(typed_workload);
    let untyped_aligned_binding = untyped_binding_for_workload(typed_workload);
    let bound_untyped_aligned = decoder_state(untyped_aligned_binding, typed_workload.label())
        .unwrap_or_else(|e| panic!("benchmark setup failed: {e}"));
    let typed_options = typed_options_for_workload(typed_workload);
    let bound_typed = typed_decoder_state(typed_binding, typed_options, typed_workload.label())
        .unwrap_or_else(|e| panic!("benchmark setup failed: {e}"));
    let aligned_untyped_baseline =
        run_iteration_items_aligned_untyped(&state, &bound_untyped_aligned)
            .unwrap_or_else(|e| panic!("baseline aligned untyped decode failed: {e}"));
    let aligned_typed_baseline = run_iteration_items_aligned_typed(&state, &bound_typed)
        .unwrap_or_else(|e| panic!("baseline aligned typed decode failed: {e}"));
    let full_aligned_untyped_baseline =
        run_iteration_full_aligned_untyped(&state, &bound_untyped_aligned)
            .unwrap_or_else(|e| panic!("baseline full-aligned untyped decode failed: {e}"));
    let full_aligned_typed_baseline =
        run_iteration_full_aligned_typed(&state, &bound_typed, full_aligned_catalog)
            .unwrap_or_else(|e| panic!("baseline full-aligned typed decode failed: {e}"));
    let typed_full_baseline = run_iteration_typed_full(&state, &bound_typed)
        .unwrap_or_else(|e| panic!("baseline typed full decode failed: {e}"));
    let typed_counters_baseline = run_iteration_typed_counters(&state, &bound_typed)
        .unwrap_or_else(|e| panic!("baseline typed counter decode failed: {e}"));
    let typed_coverage = probe_typed_variation_coverage(typed_workload, &bound_typed)
        .unwrap_or_else(|e| panic!("typed variation-path probe failed: {e}"));
    assert!(
        typed_coverage.repetitive && typed_coverage.nested_explicit,
        "typed variation-path probe did not exercise required tags for workload {}",
        typed_workload.label()
    );
    eprintln!(
        "criterion-fast-core: typed_workload={} typed_baseline_checksum=0x{:016x} records={} items={} nested_items={}",
        typed_workload.label(),
        typed_full_baseline.checksum,
        typed_full_baseline.records,
        typed_full_baseline.items,
        typed_full_baseline.nested_items
    );
    eprintln!(
        "criterion-fast-core: typed_counters_baseline records={} items={} nested_items={}",
        typed_counters_baseline.records,
        typed_counters_baseline.items,
        typed_counters_baseline.nested_items
    );
    eprintln!(
        "criterion-fast-core: aligned_item_baseline untyped_checksum=0x{:016x} typed_checksum=0x{:016x} records={} items={}",
        aligned_untyped_baseline.checksum,
        aligned_typed_baseline.checksum,
        aligned_untyped_baseline.records,
        aligned_untyped_baseline.items
    );
    eprintln!(
        "criterion-fast-core: aligned_full_baseline untyped_checksum=0x{:016x} typed_checksum=0x{:016x} records={} items={} fields={}",
        full_aligned_untyped_baseline.checksum,
        full_aligned_typed_baseline.checksum,
        full_aligned_untyped_baseline.records,
        full_aligned_untyped_baseline.items,
        full_aligned_untyped_baseline.fields
    );
    assert_eq!(
        aligned_untyped_baseline.records, aligned_typed_baseline.records,
        "aligned baseline record-count mismatch between untyped and typed"
    );
    assert_eq!(
        aligned_untyped_baseline.items, aligned_typed_baseline.items,
        "aligned baseline item-count mismatch between untyped and typed"
    );
    assert_eq!(
        aligned_untyped_baseline.checksum, aligned_typed_baseline.checksum,
        "aligned baseline checksum mismatch between untyped and typed"
    );
    assert_eq!(
        full_aligned_untyped_baseline.records, full_aligned_typed_baseline.records,
        "full-aligned baseline record-count mismatch between untyped and typed"
    );
    assert_eq!(
        full_aligned_untyped_baseline.items, full_aligned_typed_baseline.items,
        "full-aligned baseline item-count mismatch between untyped and typed"
    );
    assert_eq!(
        full_aligned_untyped_baseline.fields, full_aligned_typed_baseline.fields,
        "full-aligned baseline field-count mismatch between untyped and typed"
    );
    assert_eq!(
        full_aligned_untyped_baseline.checksum, full_aligned_typed_baseline.checksum,
        "full-aligned baseline checksum mismatch between untyped and typed"
    );
    eprintln!(
        "criterion-fast-core: typed_workload_metadata baseline_reference={} variation_tags={}",
        typed_workload.baseline_reference(),
        typed_workload.variation_tags()
    );
    eprintln!(
        "criterion-fast-core: typed_variation_coverage workload={} repetitive={} nested_explicit={}",
        typed_workload.label(),
        typed_coverage.repetitive,
        typed_coverage.nested_explicit
    );

    reset_alloc_probe();
    let _ = run_iteration(&state, &bound_cat)
        .unwrap_or_else(|e| panic!("allocation probe (full) failed: {e}"));
    let full_alloc_calls = alloc_probe_calls_total();
    reset_alloc_probe();
    let _ = run_iteration_counters(&state, &bound_cat)
        .unwrap_or_else(|e| panic!("allocation probe (counters) failed: {e}"));
    let counters_alloc_calls = alloc_probe_calls_total();
    reset_alloc_probe();
    let _ = run_iteration_items_only(&state, &bound_cat)
        .unwrap_or_else(|e| panic!("allocation probe (items_only) failed: {e}"));
    let items_only_alloc_calls = alloc_probe_calls_total();
    reset_alloc_probe();
    let _ = run_iteration_typed_full(&state, &bound_typed)
        .unwrap_or_else(|e| panic!("allocation probe (typed_full) failed: {e}"));
    let typed_full_alloc_calls = alloc_probe_calls_total();
    reset_alloc_probe();
    let _ = run_iteration_typed_counters(&state, &bound_typed)
        .unwrap_or_else(|e| panic!("allocation probe (typed_counters) failed: {e}"));
    let typed_counters_alloc_calls = alloc_probe_calls_total();
    eprintln!(
        "criterion-fast-core: allocation_probe full_alloc_calls={} full_allocs_per_record={:.12} counters_alloc_calls={} counters_allocs_per_record={:.12} items_only_alloc_calls={} items_only_allocs_per_record={:.12} typed_full_alloc_calls={} typed_full_allocs_per_record={:.12} typed_counters_alloc_calls={} typed_counters_allocs_per_record={:.12}",
        full_alloc_calls,
        full_alloc_calls as f64 / baseline.records as f64,
        counters_alloc_calls,
        counters_alloc_calls as f64 / counters_baseline.records as f64,
        items_only_alloc_calls,
        items_only_alloc_calls as f64 / items_only_baseline.records as f64,
        typed_full_alloc_calls,
        typed_full_alloc_calls as f64 / typed_full_baseline.records as f64,
        typed_counters_alloc_calls,
        typed_counters_alloc_calls as f64 / typed_counters_baseline.records as f64,
    );

    let mut group = c.benchmark_group("fast_core");
    group.throughput(Throughput::Bytes(state.bytes_per_iteration));
    group.bench_function("decode_events_in_block_full", |b| {
        b.iter(|| {
            let stats =
                run_iteration(&state, &bound_cat).unwrap_or_else(|e| panic!("decode failed: {e}"));
            assert_eq!(
                stats.checksum, baseline.checksum,
                "checksum drift across iterations"
            );
            assert_eq!(
                stats.records, baseline.records,
                "record-count drift across iterations"
            );
            assert_eq!(
                stats.items, baseline.items,
                "item-count drift across iterations"
            );
            assert_eq!(
                stats.fields, baseline.fields,
                "field-count drift across iterations"
            );
            black_box(stats.checksum);
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.fields);
        });
    });
    group.bench_function("decode_events_in_block_counters", |b| {
        b.iter(|| {
            let stats = run_iteration_counters(&state, &bound_cat)
                .unwrap_or_else(|e| panic!("decode failed: {e}"));
            assert_eq!(
                stats.records, counters_baseline.records,
                "record-count drift across iterations"
            );
            assert_eq!(
                stats.items, counters_baseline.items,
                "item-count drift across iterations"
            );
            assert_eq!(
                stats.fields, counters_baseline.fields,
                "field-count drift across iterations"
            );
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.fields);
        });
    });
    group.bench_function("decode_events_in_block_items_only", |b| {
        b.iter(|| {
            let stats = run_iteration_items_only(&state, &bound_cat)
                .unwrap_or_else(|e| panic!("decode failed: {e}"));
            assert_eq!(
                stats.records, items_only_baseline.records,
                "record-count drift across iterations"
            );
            assert_eq!(
                stats.items, items_only_baseline.items,
                "item-count drift across iterations"
            );
            black_box(stats.records);
            black_box(stats.items);
        });
    });
    group.bench_function("decode_records_full", |b| {
        b.iter(|| {
            let stats = run_iteration_typed_full(&state, &bound_typed)
                .unwrap_or_else(|e| panic!("typed full decode failed: {e}"));
            assert_eq!(
                stats.checksum, typed_full_baseline.checksum,
                "typed checksum drift across iterations"
            );
            assert_eq!(
                stats.records, typed_full_baseline.records,
                "typed record-count drift across iterations"
            );
            assert_eq!(
                stats.items, typed_full_baseline.items,
                "typed item-count drift across iterations"
            );
            assert_eq!(
                stats.nested_items, typed_full_baseline.nested_items,
                "typed nested-item-count drift across iterations"
            );
            black_box(stats.checksum);
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.nested_items);
        });
    });
    group.bench_function("decode_records_counters", |b| {
        b.iter(|| {
            let stats = run_iteration_typed_counters(&state, &bound_typed)
                .unwrap_or_else(|e| panic!("typed counter decode failed: {e}"));
            assert_eq!(
                stats.records, typed_counters_baseline.records,
                "typed counter record-count drift across iterations"
            );
            assert_eq!(
                stats.items, typed_counters_baseline.items,
                "typed counter item-count drift across iterations"
            );
            assert_eq!(
                stats.nested_items, typed_counters_baseline.nested_items,
                "typed counter nested-item-count drift across iterations"
            );
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.nested_items);
        });
    });
    group.bench_function("decode_events_in_block_items_aligned_untyped", |b| {
        b.iter(|| {
            let stats = run_iteration_items_aligned_untyped(&state, &bound_untyped_aligned)
                .unwrap_or_else(|e| panic!("aligned untyped decode failed: {e}"));
            assert_eq!(
                stats.records, aligned_untyped_baseline.records,
                "aligned untyped record-count drift across iterations"
            );
            assert_eq!(
                stats.items, aligned_untyped_baseline.items,
                "aligned untyped item-count drift across iterations"
            );
            assert_eq!(
                stats.checksum, aligned_untyped_baseline.checksum,
                "aligned untyped checksum drift across iterations"
            );
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.checksum);
        });
    });
    group.bench_function("decode_events_in_block_items_aligned_typed", |b| {
        b.iter(|| {
            let stats = run_iteration_items_aligned_typed(&state, &bound_typed)
                .unwrap_or_else(|e| panic!("aligned typed decode failed: {e}"));
            assert_eq!(
                stats.records, aligned_typed_baseline.records,
                "aligned typed record-count drift across iterations"
            );
            assert_eq!(
                stats.items, aligned_typed_baseline.items,
                "aligned typed item-count drift across iterations"
            );
            assert_eq!(
                stats.checksum, aligned_typed_baseline.checksum,
                "aligned typed checksum drift across iterations"
            );
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.checksum);
        });
    });
    group.bench_function("decode_events_in_block_full_aligned_untyped", |b| {
        b.iter(|| {
            let stats = run_iteration_full_aligned_untyped(&state, &bound_untyped_aligned)
                .unwrap_or_else(|e| panic!("full-aligned untyped decode failed: {e}"));
            assert_eq!(
                stats.records, full_aligned_untyped_baseline.records,
                "full-aligned untyped record-count drift across iterations"
            );
            assert_eq!(
                stats.items, full_aligned_untyped_baseline.items,
                "full-aligned untyped item-count drift across iterations"
            );
            assert_eq!(
                stats.fields, full_aligned_untyped_baseline.fields,
                "full-aligned untyped field-count drift across iterations"
            );
            assert_eq!(
                stats.checksum, full_aligned_untyped_baseline.checksum,
                "full-aligned untyped checksum drift across iterations"
            );
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.fields);
            black_box(stats.checksum);
        });
    });
    group.bench_function("decode_events_in_block_full_aligned_typed", |b| {
        b.iter(|| {
            let stats =
                run_iteration_full_aligned_typed(&state, &bound_typed, full_aligned_catalog)
                    .unwrap_or_else(|e| panic!("full-aligned typed decode failed: {e}"));
            assert_eq!(
                stats.records, full_aligned_typed_baseline.records,
                "full-aligned typed record-count drift across iterations"
            );
            assert_eq!(
                stats.items, full_aligned_typed_baseline.items,
                "full-aligned typed item-count drift across iterations"
            );
            assert_eq!(
                stats.fields, full_aligned_typed_baseline.fields,
                "full-aligned typed field-count drift across iterations"
            );
            assert_eq!(
                stats.checksum, full_aligned_typed_baseline.checksum,
                "full-aligned typed checksum drift across iterations"
            );
            black_box(stats.records);
            black_box(stats.items);
            black_box(stats.fields);
            black_box(stats.checksum);
        });
    });
    group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .sample_size(20)
        .warm_up_time(Duration::from_secs(5));
    targets = benchmark_fast_core
}
criterion_main!(benches);
