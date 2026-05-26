use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;

use rusterix::typed::cat048;
use rusterix_bench::encode_workload::rolling_checksum;
use rusterix_runtime::{Binding, CodecOptions, Edition, InvalidFspecPolicy, NestedTypedPolicy};

const EXPECTED_CATEGORY: u8 = 48;
const CAT_EDITION_MAJOR: u8 = 1;
const CAT_EDITION_MINOR: u8 = 32;
const REF_EDITION_MAJOR: u8 = 1;
const REF_EDITION_MINOR: u8 = 13;
const MISSING_REF_EDITION_MAJOR: u8 = 9;
const MISSING_REF_EDITION_MINOR: u8 = 9;

#[derive(Debug, Clone, Copy)]
enum TypedBenchWorkload {
    CatOnly,
    CatRefEnabled,
}

impl TypedBenchWorkload {
    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "cat-only" | "cat_only" | "catonly" => Some(Self::CatOnly),
            "cat+ref-enabled" | "cat+ref" | "cat_ref_enabled" | "cat-ref-enabled"
            | "catrefenabled" => Some(Self::CatRefEnabled),
            _ => None,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::CatOnly => "CAT-only",
            Self::CatRefEnabled => "CAT+REF-enabled",
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Cli {
    workload: TypedBenchWorkload,
    iterations: usize,
    warmup_iterations: usize,
}

impl Default for Cli {
    fn default() -> Self {
        Self {
            workload: TypedBenchWorkload::CatRefEnabled,
            iterations: 10,
            warmup_iterations: 1,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct TypedRoundtripStats {
    output_checksum: u64,
    output_len: usize,
    records: u64,
    i010_rewrites: u64,
    i140_rewrites: u64,
    i161_rewrites: u64,
}

fn print_help(program: &str) {
    println!(
        "Usage: {program} [--workload <name>] [--iterations <n>] [--warmup-iterations <n>]\n\
         \n\
         Workloads:\n\
         - cat_ref_enabled (default)\n\
         - cat_only\n\
         \n\
         Notes:\n\
         - Runs the same typed CAT048 decode/mutate/encode roundtrip as the Criterion bench.\n\
         - Intended for perf/time profiling without Criterion sampling noise."
    );
}

fn parse_cli() -> Result<Cli, String> {
    let mut cli = Cli::default();
    let mut args = std::env::args();
    let program = args
        .next()
        .unwrap_or_else(|| "typed_roundtrip_profile".to_owned());
    let mut pending = args.collect::<Vec<_>>().into_iter();
    while let Some(arg) = pending.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print_help(&program);
                std::process::exit(0);
            }
            "--workload" => {
                let Some(value) = pending.next() else {
                    return Err("--workload requires a value".to_owned());
                };
                cli.workload = TypedBenchWorkload::parse(&value)
                    .ok_or_else(|| format!("unsupported workload: {value}"))?;
            }
            "--iterations" => {
                let Some(value) = pending.next() else {
                    return Err("--iterations requires a value".to_owned());
                };
                cli.iterations = value
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --iterations value: {value}"))?;
                if cli.iterations == 0 {
                    return Err("--iterations must be > 0".to_owned());
                }
            }
            "--warmup-iterations" => {
                let Some(value) = pending.next() else {
                    return Err("--warmup-iterations requires a value".to_owned());
                };
                cli.warmup_iterations = value
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --warmup-iterations value: {value}"))?;
            }
            unknown => return Err(format!("unknown argument: {unknown}")),
        }
    }
    Ok(cli)
}

fn default_dataset_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../sample-data")
        .join("cat048_frames.bin")
}

fn typed_binding_for_workload(workload: TypedBenchWorkload) -> Binding {
    let cat = Binding::new(
        EXPECTED_CATEGORY,
        Edition::new(CAT_EDITION_MAJOR, CAT_EDITION_MINOR),
    );
    match workload {
        TypedBenchWorkload::CatOnly => cat.with_ref_edition(Edition::new(
            MISSING_REF_EDITION_MAJOR,
            MISSING_REF_EDITION_MINOR,
        )),
        TypedBenchWorkload::CatRefEnabled => {
            cat.with_ref_edition(Edition::new(REF_EDITION_MAJOR, REF_EDITION_MINOR))
        }
    }
}

const fn typed_options_for_workload(_workload: TypedBenchWorkload) -> CodecOptions {
    CodecOptions::new()
        .with_nested_policy(NestedTypedPolicy::RawFallback)
        .with_invalid_fspec_policy(InvalidFspecPolicy::Strict)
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

fn main() -> Result<(), String> {
    let cli = parse_cli()?;
    let dataset_path = default_dataset_path();
    let dataset = std::fs::read(&dataset_path)
        .map_err(|e| format!("failed to read dataset {}: {e}", dataset_path.display()))?;
    let codec = typed_roundtrip_codec(cli.workload)?;

    let baseline = run_iteration_typed_roundtrip(&dataset, &codec)?;

    for _ in 0..cli.warmup_iterations {
        let stats = run_iteration_typed_roundtrip(&dataset, &codec)?;
        if stats.output_checksum != baseline.output_checksum
            || stats.output_len != baseline.output_len
            || stats.records != baseline.records
            || stats.i010_rewrites != baseline.i010_rewrites
            || stats.i140_rewrites != baseline.i140_rewrites
            || stats.i161_rewrites != baseline.i161_rewrites
        {
            return Err("warmup roundtrip drift detected".to_owned());
        }
    }

    let start = Instant::now();
    let mut total_bytes = 0usize;
    for _ in 0..cli.iterations {
        let stats = run_iteration_typed_roundtrip(&dataset, &codec)?;
        if stats.output_checksum != baseline.output_checksum
            || stats.output_len != baseline.output_len
            || stats.records != baseline.records
            || stats.i010_rewrites != baseline.i010_rewrites
            || stats.i140_rewrites != baseline.i140_rewrites
            || stats.i161_rewrites != baseline.i161_rewrites
        {
            return Err("roundtrip drift detected".to_owned());
        }
        total_bytes = total_bytes.saturating_add(stats.output_len);
        black_box(total_bytes);
    }
    let elapsed = start.elapsed();
    let elapsed_secs = elapsed.as_secs_f64();
    let throughput_mib_s = if elapsed_secs == 0.0 {
        0.0
    } else {
        (total_bytes as f64 / (1024.0 * 1024.0)) / elapsed_secs
    };
    let per_iter_secs = elapsed_secs / (cli.iterations as f64);

    println!(
        "typed_roundtrip_profile: workload={} iterations={} elapsed_s={:.6} per_iter_s={:.6} throughput_mib_s={:.2} bytes_per_iter={} records={} checksum=0x{:016x}",
        cli.workload.label(),
        cli.iterations,
        elapsed_secs,
        per_iter_secs,
        throughput_mib_s,
        baseline.output_len,
        baseline.records,
        baseline.output_checksum,
    );

    Ok(())
}
