use std::hint::black_box;
use std::time::{Duration, Instant};

use rusterix_bench::encode_workload::{
    build_cat001_sparse_high_frn_records, build_cat048_dense_records, cat001_binding,
    cat048_binding, rolling_checksum,
};
use rusterix_generated::registry::REGISTRY;
use rusterix_runtime::{OwnedRawRecordSlots, RuntimeRegistry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Workload {
    Cat048Into,
    Cat048NewVec,
    Cat001SparseInto,
}

impl Workload {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "cat048_into" => Some(Self::Cat048Into),
            "cat048_new_vec" => Some(Self::Cat048NewVec),
            "cat001_sparse_into" => Some(Self::Cat001SparseInto),
            _ => None,
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Cat048Into => "cat048_into",
            Self::Cat048NewVec => "cat048_new_vec",
            Self::Cat001SparseInto => "cat001_sparse_into",
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Cli {
    workload: Workload,
    seconds: f64,
    iterations: Option<usize>,
    warmup_iterations: usize,
    skip_checksum: bool,
}

impl Default for Cli {
    fn default() -> Self {
        Self {
            workload: Workload::Cat048Into,
            seconds: 10.0,
            iterations: None,
            warmup_iterations: 100,
            skip_checksum: false,
        }
    }
}

fn print_help(program: &str) {
    println!(
        "Usage: {program} [--workload <name>] [--seconds <f64>] [--iterations <n>] [--warmup-iterations <n>]\n\
         \n\
         Workloads:\n\
         - cat048_into (default)\n\
         - cat048_new_vec\n\
         - cat001_sparse_into\n\
         \n\
         Notes:\n\
         - If --iterations is set, --seconds is ignored.\n\
         - Use --skip-checksum to profile encoder-only cost.\n\
         - Intended for profiler runs (perf/callgrind) without Criterion noise."
    );
}

fn parse_cli() -> Result<Cli, String> {
    let mut cli = Cli::default();
    let mut args = std::env::args();
    let program = args.next().unwrap_or_else(|| "encode_profile".to_owned());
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
                cli.workload = Workload::parse(&value)
                    .ok_or_else(|| format!("unsupported workload: {value}"))?;
            }
            "--seconds" => {
                let Some(value) = pending.next() else {
                    return Err("--seconds requires a value".to_owned());
                };
                let parsed = value
                    .parse::<f64>()
                    .map_err(|_| format!("invalid --seconds value: {value}"))?;
                if parsed <= 0.0 {
                    return Err("--seconds must be > 0".to_owned());
                }
                cli.seconds = parsed;
            }
            "--iterations" => {
                let Some(value) = pending.next() else {
                    return Err("--iterations requires a value".to_owned());
                };
                let parsed = value
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --iterations value: {value}"))?;
                if parsed == 0 {
                    return Err("--iterations must be > 0".to_owned());
                }
                cli.iterations = Some(parsed);
            }
            "--warmup-iterations" => {
                let Some(value) = pending.next() else {
                    return Err("--warmup-iterations requires a value".to_owned());
                };
                cli.warmup_iterations = value
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --warmup-iterations value: {value}"))?;
            }
            "--skip-checksum" => {
                cli.skip_checksum = true;
            }
            unknown => {
                return Err(format!("unknown argument: {unknown}"));
            }
        }
    }
    Ok(cli)
}

fn run_workload_iteration(
    workload: Workload,
    skip_checksum: bool,
    bound_cat048: &rusterix_runtime::BoundEncoder<'_>,
    bound_cat001: &rusterix_runtime::BoundEncoder<'_>,
    dense_records: &[OwnedRawRecordSlots],
    sparse_records: &[OwnedRawRecordSlots],
    reuse_out: &mut Vec<u8>,
) -> Result<(usize, u64), String> {
    let maybe_checksum = |bytes: &[u8]| -> u64 {
        if skip_checksum {
            0
        } else {
            rolling_checksum(bytes)
        }
    };
    match workload {
        Workload::Cat048Into => {
            reuse_out.clear();
            bound_cat048
                .encode_block_slots_into(dense_records, reuse_out)
                .map_err(|e| format!("encode failed: {e}"))?;
            Ok((reuse_out.len(), maybe_checksum(reuse_out)))
        }
        Workload::Cat048NewVec => {
            let encoded = bound_cat048
                .encode_block_slots(dense_records)
                .map_err(|e| format!("encode failed: {e}"))?;
            Ok((encoded.len(), maybe_checksum(&encoded)))
        }
        Workload::Cat001SparseInto => {
            reuse_out.clear();
            bound_cat001
                .encode_block_slots_into(sparse_records, reuse_out)
                .map_err(|e| format!("encode failed: {e}"))?;
            Ok((reuse_out.len(), maybe_checksum(reuse_out)))
        }
    }
}

fn main() -> Result<(), String> {
    let cli = parse_cli()?;
    let runtime = RuntimeRegistry::new(&REGISTRY);
    let bound_cat048 = runtime
        .encoder(cat048_binding())
        .map_err(|e| format!("failed to bind CAT048 encoder: {e}"))?;
    let bound_cat001 = runtime
        .encoder(cat001_binding())
        .map_err(|e| format!("failed to bind CAT001 encoder: {e}"))?;
    let dense_records = build_cat048_dense_records();
    let sparse_records = build_cat001_sparse_high_frn_records();
    let mut reuse_out = Vec::new();
    let mut run_once = || {
        run_workload_iteration(
            cli.workload,
            cli.skip_checksum,
            &bound_cat048,
            &bound_cat001,
            &dense_records,
            &sparse_records,
            &mut reuse_out,
        )
    };

    let (baseline_len, baseline_checksum) = run_once()?;

    for _ in 0..cli.warmup_iterations {
        let (len, checksum) = run_once()?;
        if len != baseline_len || (!cli.skip_checksum && checksum != baseline_checksum) {
            return Err("warmup checksum drift detected".to_owned());
        }
    }

    let start = Instant::now();
    let mut iterations = 0usize;
    let mut total_bytes = 0usize;
    match cli.iterations {
        Some(target_iters) => {
            while iterations < target_iters {
                let (len, checksum) = run_once()?;
                if len != baseline_len || (!cli.skip_checksum && checksum != baseline_checksum) {
                    return Err("checksum drift detected".to_owned());
                }
                total_bytes = total_bytes.saturating_add(len);
                iterations += 1;
                black_box(total_bytes);
            }
        }
        None => {
            let duration_target = Duration::from_secs_f64(cli.seconds);
            while start.elapsed() < duration_target {
                let (len, checksum) = run_once()?;
                if len != baseline_len || (!cli.skip_checksum && checksum != baseline_checksum) {
                    return Err("checksum drift detected".to_owned());
                }
                total_bytes = total_bytes.saturating_add(len);
                iterations += 1;
                black_box(total_bytes);
            }
        }
    }

    let elapsed = start.elapsed().as_secs_f64();
    let mib_per_s = if elapsed > 0.0 {
        (total_bytes as f64 / (1024.0 * 1024.0)) / elapsed
    } else {
        0.0
    };
    if cli.skip_checksum {
        println!(
            "encode-profile workload={} checksum=off iterations={} elapsed_s={:.6} bytes={} mib_per_s={:.3} baseline_len={}",
            cli.workload.as_str(),
            iterations,
            elapsed,
            total_bytes,
            mib_per_s,
            baseline_len
        );
    } else {
        println!(
            "encode-profile workload={} checksum=on iterations={} elapsed_s={:.6} bytes={} mib_per_s={:.3} baseline_len={} baseline_checksum=0x{:016x}",
            cli.workload.as_str(),
            iterations,
            elapsed,
            total_bytes,
            mib_per_s,
            baseline_len,
            baseline_checksum
        );
    }
    Ok(())
}
