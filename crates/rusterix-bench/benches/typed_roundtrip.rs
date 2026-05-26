#![allow(dead_code)]
include!("shared/fast_core_common.rs");

use rusterix::typed::cat048;
use rusterix_bench::encode_workload::rolling_checksum;

#[derive(Debug, Default, Clone, Copy)]
struct TypedRoundtripStats {
    output_checksum: u64,
    output_len: usize,
    records: u64,
    i010_rewrites: u64,
    i140_rewrites: u64,
    i161_rewrites: u64,
}

fn typed_roundtrip_codec(workload: TypedBenchWorkload) -> Result<cat048::Codec, String> {
    cat048::bind_with_options(
        typed_binding_for_workload(workload),
        typed_options_for_workload(workload),
    )
    .map_err(|e| {
        format!(
            "failed binding typed roundtrip codec for {}: {e}",
            workload.label()
        )
    })
}

fn workload_slug(workload: TypedBenchWorkload) -> &'static str {
    match workload {
        TypedBenchWorkload::CatOnly => "cat_only",
        TypedBenchWorkload::CatRefEnabled => "cat_ref_enabled",
    }
}

fn run_iteration_typed_roundtrip(
    bytes: &[u8],
    codec: &cat048::Codec,
) -> Result<TypedRoundtripStats, String> {
    let mut stream = codec
        .decode_stream(black_box(bytes))
        .map_err(|e| format!("typed stream decode failed: {e}"))?;

    let records = stream.record_count() as u64;
    let mut i010_rewrites = 0u64;
    let mut i140_rewrites = 0u64;
    let mut i161_rewrites = 0u64;

    for record in stream.records_mut() {
        let i010 = record
            .data_source_identifier()
            .and_then(|item| Some((item.sac()?, item.sic()?)));
        if let Some((sac, sic)) = i010 {
            record
                .data_source_identifier_mut()
                .set_sac(sac)
                .and_then(|editor| editor.set_sic(sic))
                .map_err(|e| format!("typed I010 rewrite failed: {e}"))?;
            i010_rewrites += 1;
        }

        let time_of_day_seconds = record.time_of_day().and_then(|item| item.seconds());
        if let Some(seconds) = time_of_day_seconds {
            record
                .time_of_day_mut()
                .set_seconds(seconds)
                .map_err(|e| format!("typed I140 rewrite failed: {e}"))?;
            i140_rewrites += 1;
        }

        let track_number = record.track_number().and_then(|item| item.trn());
        if let Some(trn) = track_number {
            record
                .track_number_mut()
                .set_trn(trn)
                .map_err(|e| format!("typed I161 rewrite failed: {e}"))?;
            i161_rewrites += 1;
        }
    }

    let encoded = codec
        .encode_stream(&stream)
        .map_err(|e| format!("typed stream encode failed: {e}"))?;

    Ok(TypedRoundtripStats {
        output_checksum: rolling_checksum(&encoded),
        output_len: encoded.len(),
        records,
        i010_rewrites,
        i140_rewrites,
        i161_rewrites,
    })
}

fn benchmark_typed_roundtrip(c: &mut Criterion) {
    let state = match build_state() {
        Ok(state) => state,
        Err(err) if should_skip_benchmark_setup(&err) => {
            skip_benchmark_setup("criterion-typed-roundtrip", &err);
            return;
        }
        Err(err) => panic!("benchmark setup failed: {err}"),
    };
    let workload =
        TypedBenchWorkload::from_env().unwrap_or_else(|e| panic!("benchmark setup failed: {e}"));
    let codec =
        typed_roundtrip_codec(workload).unwrap_or_else(|e| panic!("benchmark setup failed: {e}"));

    let input_checksum = rolling_checksum(&state.dataset);
    let baseline = run_iteration_typed_roundtrip(&state.dataset, &codec)
        .unwrap_or_else(|e| panic!("baseline typed roundtrip failed: {e}"));

    assert_eq!(
        baseline.output_len,
        state.dataset.len(),
        "typed roundtrip output length drift on baseline"
    );
    assert_eq!(
        baseline.output_checksum, input_checksum,
        "typed roundtrip checksum drift on baseline"
    );
    assert!(
        baseline.records > 0,
        "typed roundtrip baseline should decode at least one record"
    );
    assert!(
        baseline.i010_rewrites > 0,
        "typed roundtrip baseline should rewrite at least one I010 record"
    );
    assert!(
        baseline.i140_rewrites > 0,
        "typed roundtrip baseline should rewrite at least one I140 record"
    );

    eprintln!(
        "criterion-typed-roundtrip: workload={} baseline_checksum=0x{:016x} records={} i010_rewrites={} i140_rewrites={} i161_rewrites={} bytes={}",
        workload.label(),
        baseline.output_checksum,
        baseline.records,
        baseline.i010_rewrites,
        baseline.i140_rewrites,
        baseline.i161_rewrites,
        baseline.output_len
    );

    let mut group = c.benchmark_group("typed_roundtrip");
    group.throughput(Throughput::Bytes(state.bytes_per_iteration));
    let bench_name = format!("cat048_decode_encode_stream_{}", workload_slug(workload));
    group.bench_function(&bench_name, |b| {
        b.iter(|| {
            let stats = run_iteration_typed_roundtrip(&state.dataset, &codec)
                .unwrap_or_else(|e| panic!("typed roundtrip failed: {e}"));
            assert_eq!(
                stats.output_len, baseline.output_len,
                "typed roundtrip output length drift across iterations"
            );
            assert_eq!(
                stats.output_checksum, baseline.output_checksum,
                "typed roundtrip checksum drift across iterations"
            );
            assert_eq!(
                stats.records, baseline.records,
                "typed roundtrip record-count drift across iterations"
            );
            assert_eq!(
                stats.i010_rewrites, baseline.i010_rewrites,
                "typed roundtrip I010 rewrite drift across iterations"
            );
            assert_eq!(
                stats.i140_rewrites, baseline.i140_rewrites,
                "typed roundtrip I140 rewrite drift across iterations"
            );
            assert_eq!(
                stats.i161_rewrites, baseline.i161_rewrites,
                "typed roundtrip I161 rewrite drift across iterations"
            );
            black_box(stats.output_checksum);
            black_box(stats.output_len);
            black_box(stats.records);
        });
    });
    group.finish();
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .sample_size(10)
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(3));
    targets = benchmark_typed_roundtrip
}
criterion_main!(benches);
