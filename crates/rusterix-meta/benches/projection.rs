#![forbid(unsafe_code)]

use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use rusterix_core::{ProfileId, SpecKey};
use rusterix_generated::registry::REGISTRY;
use rusterix_meta::{
    ApplyError, ApplyOptions, CompiledExtractionPlan, CompiledTypedExtractionPlan,
    FieldEncodingKind, FieldMeta, FieldValue, MetaRegistry, OutputSink, RuleSpec, SelectorCompiler,
    TypedOutputSink,
};
use rusterix_runtime::{Binding, Edition, RuntimeRegistry};

const EXPECTED_CATEGORY: u8 = 48;
const EXPECTED_CAT_EDITION_MAJOR: u8 = 1;
const EXPECTED_CAT_EDITION_MINOR: u8 = 32;
const DEFAULT_BYTES_PER_ITERATION: usize = 16 * 1024 * 1024;
const DEFAULT_RULE_COUNT: usize = 12;
const DEFAULT_LATENCY_SAMPLES: usize = 40;

#[derive(Debug, Clone, Copy)]
struct FrameRange {
    start: usize,
    end: usize,
}

impl FrameRange {
    const fn len(self) -> usize {
        self.end - self.start
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct IterationStats {
    checksum: u64,
    applied_rules: u64,
    skipped_rules: u64,
    records: u64,
}

#[derive(Debug, Clone, Copy)]
struct PercentileSummary {
    samples: usize,
    p50_ns: u128,
    p95_ns: u128,
    p99_ns: u128,
    mean_ns: f64,
    throughput_mib_s: f64,
}

#[derive(Debug, Clone)]
struct NaiveRule {
    selector: String,
    target: String,
}

struct BenchState {
    dataset_path: PathBuf,
    dataset: Vec<u8>,
    frames: Vec<FrameRange>,
    bytes_per_iteration: u64,
    records_per_iteration: u64,
    bound: rusterix_runtime::BoundDecoder<'static>,
    plan: CompiledExtractionPlan,
    typed_plan: CompiledTypedExtractionPlan,
    naive_rules: Vec<NaiveRule>,
    binding_fields: Vec<FieldMeta>,
    sink_mode: BenchSinkMode,
}

#[derive(Default)]
struct ChecksumSink {
    checksum: u64,
    applied_rules: u64,
}

#[derive(Default)]
struct NoopSink {
    applied_rules: u64,
}

#[derive(Default)]
struct TypedChecksumSink {
    checksum: u64,
    applied_rules: u64,
}

#[derive(Default)]
struct TypedNoopSink {
    applied_rules: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BenchSinkMode {
    Checksum,
    Noop,
}

impl BenchSinkMode {
    fn from_env() -> Result<Self, String> {
        let Ok(raw) = std::env::var("RUSTERIX_META_BENCH_SINK_MODE") else {
            return Ok(Self::Checksum);
        };
        let mode = raw.trim().to_ascii_lowercase();
        match mode.as_str() {
            "" | "checksum" => Ok(Self::Checksum),
            "noop" => Ok(Self::Noop),
            other => Err(format!(
                "unsupported RUSTERIX_META_BENCH_SINK_MODE value '{other}' (expected 'checksum' or 'noop')"
            )),
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Checksum => "checksum",
            Self::Noop => "noop",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BenchFocusMode {
    All,
    TypedOnly,
}

impl BenchFocusMode {
    fn from_env() -> Result<Self, String> {
        let Ok(raw) = std::env::var("RUSTERIX_META_BENCH_FOCUS") else {
            return Ok(Self::All);
        };
        let mode = raw.trim().to_ascii_lowercase();
        match mode.as_str() {
            "" | "all" => Ok(Self::All),
            "typed" | "typed_only" | "typed-only" => Ok(Self::TypedOnly),
            other => Err(format!(
                "unsupported RUSTERIX_META_BENCH_FOCUS value '{other}' (expected 'all' or 'typed')"
            )),
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::TypedOnly => "typed-only",
        }
    }
}

trait BenchOutputSink: OutputSink + Default {
    fn checksum(&self) -> u64;
    fn applied_rules(&self) -> u64;
}

impl BenchOutputSink for ChecksumSink {
    fn checksum(&self) -> u64 {
        self.checksum
    }

    fn applied_rules(&self) -> u64 {
        self.applied_rules
    }
}

impl BenchOutputSink for NoopSink {
    fn checksum(&self) -> u64 {
        0
    }

    fn applied_rules(&self) -> u64 {
        self.applied_rules
    }
}

impl OutputSink for ChecksumSink {
    fn on_value(
        &mut self,
        record_idx: usize,
        rule_idx: usize,
        selector: &str,
        target: &str,
        bits: rusterix_runtime::BitSliceView<'_>,
    ) -> Result<(), ApplyError> {
        self.applied_rules += 1;
        let payload = payload_for_bits(bits);
        self.checksum = fold_projection_value(
            self.checksum,
            record_idx,
            rule_idx,
            selector,
            target,
            payload,
        );
        Ok(())
    }
}

impl OutputSink for NoopSink {
    fn on_value(
        &mut self,
        _record_idx: usize,
        _rule_idx: usize,
        _selector: &str,
        _target: &str,
        _bits: rusterix_runtime::BitSliceView<'_>,
    ) -> Result<(), ApplyError> {
        self.applied_rules += 1;
        Ok(())
    }
}

trait BenchTypedOutputSink: TypedOutputSink + Default {
    fn checksum(&self) -> u64;
    fn applied_rules(&self) -> u64;
}

impl BenchTypedOutputSink for TypedChecksumSink {
    fn checksum(&self) -> u64 {
        self.checksum
    }

    fn applied_rules(&self) -> u64 {
        self.applied_rules
    }
}

impl BenchTypedOutputSink for TypedNoopSink {
    fn checksum(&self) -> u64 {
        0
    }

    fn applied_rules(&self) -> u64 {
        self.applied_rules
    }
}

impl TypedOutputSink for TypedChecksumSink {
    fn on_typed_value(
        &mut self,
        record_idx: usize,
        rule_idx: usize,
        selector: &str,
        target: &str,
        value: &FieldValue,
    ) -> Result<(), ApplyError> {
        self.applied_rules += 1;
        let payload = payload_for_typed_value(value);
        self.checksum = fold_projection_value(
            self.checksum,
            record_idx,
            rule_idx,
            selector,
            target,
            payload,
        );
        Ok(())
    }
}

impl TypedOutputSink for TypedNoopSink {
    fn on_typed_value(
        &mut self,
        _record_idx: usize,
        _rule_idx: usize,
        _selector: &str,
        _target: &str,
        _value: &FieldValue,
    ) -> Result<(), ApplyError> {
        self.applied_rules += 1;
        Ok(())
    }
}

fn benchmark_projection(c: &mut Criterion) {
    let state = build_state().unwrap_or_else(|err| panic!("benchmark setup failed: {err}"));
    let focus_mode =
        BenchFocusMode::from_env().unwrap_or_else(|err| panic!("focus mode parse failed: {err}"));
    eprintln!(
        "criterion-meta-projection: dataset={} blocks={} bytes_per_iteration={}",
        state.dataset_path.display(),
        state.frames.len(),
        state.bytes_per_iteration
    );
    eprintln!(
        "criterion-meta-projection: rules={} selector_mode=compiled-vs-naive-linear-vs-typed-vs-typed-events sink_mode={} focus_mode={}",
        state.naive_rules.len(),
        state.sink_mode.as_str(),
        focus_mode.as_str()
    );
    if focus_mode == BenchFocusMode::TypedOnly {
        let typed_baseline = run_iteration_typed(&state)
            .unwrap_or_else(|err| panic!("typed baseline failed: {err}"));
        let typed_events_baseline = run_iteration_typed_events(&state)
            .unwrap_or_else(|err| panic!("typed events baseline failed: {err}"));
        eprintln!(
            "criterion-meta-projection: typed baseline checksum=0x{:016x} applied_rules={} skipped_rules={} records={}",
            typed_baseline.checksum,
            typed_baseline.applied_rules,
            typed_baseline.skipped_rules,
            typed_baseline.records
        );
        eprintln!(
            "criterion-meta-projection: typed events baseline checksum=0x{:016x} applied_rules={} skipped_rules={} records={} ordering=decode-order",
            typed_events_baseline.checksum,
            typed_events_baseline.applied_rules,
            typed_events_baseline.skipped_rules,
            typed_events_baseline.records
        );

        let latency_samples = env_parse_usize("RUSTERIX_META_BENCH_LATENCY_SAMPLES")
            .unwrap_or(DEFAULT_LATENCY_SAMPLES)
            .max(3);
        let typed_probe =
            latency_probe("typed", latency_samples, state.bytes_per_iteration, || {
                run_iteration_typed(&state)
            })
            .unwrap_or_else(|err| panic!("typed latency probe failed: {err}"));
        let typed_events_probe = latency_probe(
            "typed-events",
            latency_samples,
            state.bytes_per_iteration,
            || run_iteration_typed_events(&state),
        )
        .unwrap_or_else(|err| panic!("typed events latency probe failed: {err}"));
        eprintln!(
            "criterion-meta-projection: latency_probe mode=typed samples={} p50_ns={} p95_ns={} p99_ns={} mean_ns={:.0} throughput_mib_s={:.2}",
            typed_probe.samples,
            typed_probe.p50_ns,
            typed_probe.p95_ns,
            typed_probe.p99_ns,
            typed_probe.mean_ns,
            typed_probe.throughput_mib_s
        );
        eprintln!(
            "criterion-meta-projection: latency_probe mode=typed-events samples={} p50_ns={} p95_ns={} p99_ns={} mean_ns={:.0} throughput_mib_s={:.2}",
            typed_events_probe.samples,
            typed_events_probe.p50_ns,
            typed_events_probe.p95_ns,
            typed_events_probe.p99_ns,
            typed_events_probe.mean_ns,
            typed_events_probe.throughput_mib_s
        );
        eprintln!(
            "criterion-meta-projection: typed_events_over_typed_latency_p99_ratio={:.4}",
            typed_events_probe.p99_ns as f64 / typed_probe.p99_ns as f64
        );

        let mut group = c.benchmark_group("projection");
        group.throughput(Throughput::Bytes(state.bytes_per_iteration));
        group.bench_function("typed_plan_projection", |b| {
            b.iter(|| {
                let stats = run_iteration_typed(&state)
                    .unwrap_or_else(|err| panic!("typed projection iteration failed: {err}"));
                assert_eq!(
                    stats, typed_baseline,
                    "typed benchmark iteration drifted from baseline"
                );
                black_box(stats.checksum);
                black_box(stats.applied_rules);
                black_box(stats.skipped_rules);
                black_box(stats.records);
            });
        });
        group.bench_function("typed_plan_projection_events", |b| {
            b.iter(|| {
                let stats = run_iteration_typed_events(&state).unwrap_or_else(|err| {
                    panic!("typed events projection iteration failed: {err}")
                });
                assert_eq!(
                    stats, typed_events_baseline,
                    "typed events benchmark iteration drifted from baseline"
                );
                black_box(stats.checksum);
                black_box(stats.applied_rules);
                black_box(stats.skipped_rules);
                black_box(stats.records);
            });
        });
        group.finish();
        return;
    }

    let compiled_baseline = run_iteration_compiled(&state)
        .unwrap_or_else(|err| panic!("compiled baseline failed: {err}"));
    let naive_baseline = if state.sink_mode == BenchSinkMode::Checksum {
        let naive = run_iteration_naive(&state)
            .unwrap_or_else(|err| panic!("naive baseline failed: {err}"));
        assert_eq!(
            compiled_baseline, naive,
            "compiled and naive baselines must match for like-for-like comparison"
        );
        Some(naive)
    } else {
        None
    };
    let typed_baseline =
        run_iteration_typed(&state).unwrap_or_else(|err| panic!("typed baseline failed: {err}"));
    assert_eq!(
        compiled_baseline.applied_rules, typed_baseline.applied_rules,
        "compiled and typed baselines must apply equal rule counts for like-for-like comparison"
    );
    assert_eq!(
        compiled_baseline.skipped_rules, typed_baseline.skipped_rules,
        "compiled and typed baselines must skip equal rule counts for like-for-like comparison"
    );
    assert_eq!(
        compiled_baseline.records, typed_baseline.records,
        "compiled and typed baselines must observe equal record counts for like-for-like comparison"
    );
    eprintln!(
        "criterion-meta-projection: baseline checksum=0x{:016x} applied_rules={} skipped_rules={} records={}",
        compiled_baseline.checksum,
        compiled_baseline.applied_rules,
        compiled_baseline.skipped_rules,
        compiled_baseline.records
    );
    eprintln!(
        "criterion-meta-projection: typed baseline checksum=0x{:016x} applied_rules={} skipped_rules={} records={}",
        typed_baseline.checksum,
        typed_baseline.applied_rules,
        typed_baseline.skipped_rules,
        typed_baseline.records
    );
    if naive_baseline.is_none() {
        eprintln!("criterion-meta-projection: naive baseline/probe disabled (sink_mode=noop)");
    }
    let events_baseline = run_iteration_compiled_events(&state)
        .unwrap_or_else(|err| panic!("events baseline failed: {err}"));
    eprintln!(
        "criterion-meta-projection: events baseline checksum=0x{:016x} applied_rules={} skipped_rules={} records={} ordering=decode-order",
        events_baseline.checksum,
        events_baseline.applied_rules,
        events_baseline.skipped_rules,
        events_baseline.records
    );
    let typed_events_baseline = run_iteration_typed_events(&state)
        .unwrap_or_else(|err| panic!("typed events baseline failed: {err}"));
    eprintln!(
        "criterion-meta-projection: typed events baseline checksum=0x{:016x} applied_rules={} skipped_rules={} records={} ordering=decode-order",
        typed_events_baseline.checksum,
        typed_events_baseline.applied_rules,
        typed_events_baseline.skipped_rules,
        typed_events_baseline.records
    );

    let latency_samples = env_parse_usize("RUSTERIX_META_BENCH_LATENCY_SAMPLES")
        .unwrap_or(DEFAULT_LATENCY_SAMPLES)
        .max(3);
    let compiled_probe = latency_probe(
        "compiled",
        latency_samples,
        state.bytes_per_iteration,
        || run_iteration_compiled(&state),
    )
    .unwrap_or_else(|err| panic!("compiled latency probe failed: {err}"));
    let naive_probe = if naive_baseline.is_some() {
        Some(
            latency_probe("naive", latency_samples, state.bytes_per_iteration, || {
                run_iteration_naive(&state)
            })
            .unwrap_or_else(|err| panic!("naive latency probe failed: {err}")),
        )
    } else {
        None
    };
    let events_probe = latency_probe("events", latency_samples, state.bytes_per_iteration, || {
        run_iteration_compiled_events(&state)
    })
    .unwrap_or_else(|err| panic!("events latency probe failed: {err}"));
    let typed_probe = latency_probe("typed", latency_samples, state.bytes_per_iteration, || {
        run_iteration_typed(&state)
    })
    .unwrap_or_else(|err| panic!("typed latency probe failed: {err}"));
    let typed_events_probe = latency_probe(
        "typed-events",
        latency_samples,
        state.bytes_per_iteration,
        || run_iteration_typed_events(&state),
    )
    .unwrap_or_else(|err| panic!("typed events latency probe failed: {err}"));
    eprintln!(
        "criterion-meta-projection: latency_probe mode=compiled samples={} p50_ns={} p95_ns={} p99_ns={} mean_ns={:.0} throughput_mib_s={:.2}",
        compiled_probe.samples,
        compiled_probe.p50_ns,
        compiled_probe.p95_ns,
        compiled_probe.p99_ns,
        compiled_probe.mean_ns,
        compiled_probe.throughput_mib_s
    );
    if let Some(naive_probe) = naive_probe {
        eprintln!(
            "criterion-meta-projection: latency_probe mode=naive samples={} p50_ns={} p95_ns={} p99_ns={} mean_ns={:.0} throughput_mib_s={:.2}",
            naive_probe.samples,
            naive_probe.p50_ns,
            naive_probe.p95_ns,
            naive_probe.p99_ns,
            naive_probe.mean_ns,
            naive_probe.throughput_mib_s
        );
        eprintln!(
            "criterion-meta-projection: naive_over_compiled_latency_p99_ratio={:.4}",
            naive_probe.p99_ns as f64 / compiled_probe.p99_ns as f64
        );
    }
    eprintln!(
        "criterion-meta-projection: latency_probe mode=events samples={} p50_ns={} p95_ns={} p99_ns={} mean_ns={:.0} throughput_mib_s={:.2}",
        events_probe.samples,
        events_probe.p50_ns,
        events_probe.p95_ns,
        events_probe.p99_ns,
        events_probe.mean_ns,
        events_probe.throughput_mib_s
    );
    eprintln!(
        "criterion-meta-projection: events_over_compiled_latency_p99_ratio={:.4}",
        events_probe.p99_ns as f64 / compiled_probe.p99_ns as f64
    );
    eprintln!(
        "criterion-meta-projection: latency_probe mode=typed samples={} p50_ns={} p95_ns={} p99_ns={} mean_ns={:.0} throughput_mib_s={:.2}",
        typed_probe.samples,
        typed_probe.p50_ns,
        typed_probe.p95_ns,
        typed_probe.p99_ns,
        typed_probe.mean_ns,
        typed_probe.throughput_mib_s
    );
    let typed_over_compiled_p99_ratio = typed_probe.p99_ns as f64 / compiled_probe.p99_ns as f64;
    let typed_over_compiled_mean_overhead =
        (typed_probe.mean_ns / compiled_probe.mean_ns).max(0.0) - 1.0;
    let typed_over_compiled_throughput_ratio =
        typed_probe.throughput_mib_s / compiled_probe.throughput_mib_s;
    eprintln!(
        "criterion-meta-projection: typed_over_compiled_latency_p99_ratio={typed_over_compiled_p99_ratio:.4}"
    );
    eprintln!(
        "criterion-meta-projection: typed_over_compiled_mean_latency_overhead_pct={:.2}",
        typed_over_compiled_mean_overhead * 100.0
    );
    eprintln!(
        "criterion-meta-projection: typed_over_compiled_throughput_ratio={typed_over_compiled_throughput_ratio:.4}"
    );
    eprintln!(
        "criterion-meta-projection: typed_overhead_target_pct=10.00 attained={}",
        typed_over_compiled_mean_overhead <= 0.10
    );
    eprintln!(
        "criterion-meta-projection: latency_probe mode=typed-events samples={} p50_ns={} p95_ns={} p99_ns={} mean_ns={:.0} throughput_mib_s={:.2}",
        typed_events_probe.samples,
        typed_events_probe.p50_ns,
        typed_events_probe.p95_ns,
        typed_events_probe.p99_ns,
        typed_events_probe.mean_ns,
        typed_events_probe.throughput_mib_s
    );
    eprintln!(
        "criterion-meta-projection: typed_events_over_typed_latency_p99_ratio={:.4}",
        typed_events_probe.p99_ns as f64 / typed_probe.p99_ns as f64
    );
    eprintln!(
        "criterion-meta-projection: typed_events_over_typed_throughput_ratio={:.4}",
        typed_events_probe.throughput_mib_s / typed_probe.throughput_mib_s
    );

    let mut group = c.benchmark_group("projection");
    group.throughput(Throughput::Bytes(state.bytes_per_iteration));
    group.bench_function("compiled_plan_projection", |b| {
        b.iter(|| {
            let stats = run_iteration_compiled(&state)
                .unwrap_or_else(|err| panic!("compiled projection iteration failed: {err}"));
            assert_eq!(
                stats, compiled_baseline,
                "compiled benchmark iteration drifted from baseline"
            );
            black_box(stats.checksum);
            black_box(stats.applied_rules);
            black_box(stats.skipped_rules);
            black_box(stats.records);
        });
    });
    if let Some(naive_baseline) = naive_baseline {
        group.bench_function("naive_selector_projection", |b| {
            b.iter(|| {
                let stats = run_iteration_naive(&state)
                    .unwrap_or_else(|err| panic!("naive projection iteration failed: {err}"));
                assert_eq!(
                    stats, naive_baseline,
                    "naive benchmark iteration drifted from baseline"
                );
                black_box(stats.checksum);
                black_box(stats.applied_rules);
                black_box(stats.skipped_rules);
                black_box(stats.records);
            });
        });
    }
    group.bench_function("compiled_plan_projection_events", |b| {
        b.iter(|| {
            let stats = run_iteration_compiled_events(&state)
                .unwrap_or_else(|err| panic!("events projection iteration failed: {err}"));
            assert_eq!(
                stats, events_baseline,
                "events benchmark iteration drifted from baseline"
            );
            black_box(stats.checksum);
            black_box(stats.applied_rules);
            black_box(stats.skipped_rules);
            black_box(stats.records);
        });
    });
    group.bench_function("typed_plan_projection", |b| {
        b.iter(|| {
            let stats = run_iteration_typed(&state)
                .unwrap_or_else(|err| panic!("typed projection iteration failed: {err}"));
            assert_eq!(
                stats, typed_baseline,
                "typed benchmark iteration drifted from baseline"
            );
            black_box(stats.checksum);
            black_box(stats.applied_rules);
            black_box(stats.skipped_rules);
            black_box(stats.records);
        });
    });
    group.bench_function("typed_plan_projection_events", |b| {
        b.iter(|| {
            let stats = run_iteration_typed_events(&state)
                .unwrap_or_else(|err| panic!("typed events projection iteration failed: {err}"));
            assert_eq!(
                stats, typed_events_baseline,
                "typed events benchmark iteration drifted from baseline"
            );
            black_box(stats.checksum);
            black_box(stats.applied_rules);
            black_box(stats.skipped_rules);
            black_box(stats.records);
        });
    });
    group.finish();
}

fn build_state() -> Result<BenchState, String> {
    let dataset_path = resolve_dataset_path()?;
    let dataset = load_dataset(&dataset_path)?;
    let target_bytes = env_parse_usize("RUSTERIX_META_BENCH_BYTES_PER_ITERATION")
        .unwrap_or(DEFAULT_BYTES_PER_ITERATION)
        .max(1);
    let frames = parse_frame_ranges(&dataset, target_bytes)?;
    let bytes_per_iteration = frames.iter().map(|range| range.len() as u64).sum();
    let sink_mode = BenchSinkMode::from_env()?;
    let runtime = RuntimeRegistry::new(&REGISTRY);
    let decode_binding = Binding::new(
        EXPECTED_CATEGORY,
        Edition::new(EXPECTED_CAT_EDITION_MAJOR, EXPECTED_CAT_EDITION_MINOR),
    );
    let bound = runtime
        .decoder(decode_binding)
        .map_err(|err| format!("bind decoder failed: {err}"))?;
    let records_per_iteration = precompute_record_count_per_iteration(&bound, &dataset, &frames)?;

    let meta = MetaRegistry::from_generated(&REGISTRY)
        .map_err(|err| format!("meta registry build failed: {err}"))?;
    let compiler = SelectorCompiler::new(&meta);
    let binding_key = SpecKey {
        category: EXPECTED_CATEGORY,
        edition_major: EXPECTED_CAT_EDITION_MAJOR,
        edition_minor: EXPECTED_CAT_EDITION_MINOR,
        profile: ProfileId::Cat,
    };
    let binding = meta
        .bindings()
        .iter()
        .copied()
        .find(|binding| {
            meta.binding_meta(*binding)
                .is_some_and(|info| info.key == binding_key)
        })
        .ok_or_else(|| "missing CAT048/1.32 binding in meta registry".to_owned())?;
    let binding_fields = meta
        .fields(binding)
        .ok_or_else(|| "missing field metadata for CAT048/1.32 binding".to_owned())?
        .to_vec();
    if binding_fields.is_empty() {
        return Err("no fields available for benchmark rules".to_owned());
    }
    let requested_rule_count = env_parse_usize("RUSTERIX_META_BENCH_RULE_COUNT")
        .unwrap_or(DEFAULT_RULE_COUNT)
        .max(1);
    let preferred_fields: Vec<&FieldMeta> = binding_fields
        .iter()
        .filter(|field| is_raw_typed_projection_candidate(field))
        .collect();
    let candidate_fields: Vec<&FieldMeta> = if preferred_fields.is_empty() {
        binding_fields
            .iter()
            .filter(|field| field.has_runtime_field)
            .collect()
    } else {
        preferred_fields
    };
    if candidate_fields.is_empty() {
        return Err(
            "no runtime-backed fields available for raw-vs-typed projection benchmark".to_owned(),
        );
    }
    let rule_count = requested_rule_count.min(candidate_fields.len());
    let rules: Vec<RuleSpec> = candidate_fields
        .iter()
        .take(rule_count)
        .enumerate()
        .map(|(idx, field)| RuleSpec {
            selector: format!("{}/{}", field.item_token, field.field_token),
            target: format!("projection/F{:02}", idx),
        })
        .collect();
    let plan = CompiledExtractionPlan::compile(&compiler, binding, &rules)
        .map_err(|err| format!("compiled plan setup failed: {err}"))?;
    let typed_plan = CompiledTypedExtractionPlan::compile(&compiler, binding, &rules)
        .map_err(|err| format!("typed plan setup failed: {err}"))?;
    let naive_rules = plan
        .rules
        .iter()
        .map(|rule| NaiveRule {
            selector: rule.selector.clone(),
            target: rule.target.clone(),
        })
        .collect();

    Ok(BenchState {
        dataset_path,
        dataset,
        frames,
        bytes_per_iteration,
        records_per_iteration,
        bound,
        plan,
        typed_plan,
        naive_rules,
        binding_fields,
        sink_mode,
    })
}

fn run_iteration_compiled(state: &BenchState) -> Result<IterationStats, String> {
    match state.sink_mode {
        BenchSinkMode::Checksum => run_iteration_compiled_with_sink::<ChecksumSink>(state),
        BenchSinkMode::Noop => run_iteration_compiled_with_sink::<NoopSink>(state),
    }
}

fn run_iteration_compiled_with_sink<S: BenchOutputSink>(
    state: &BenchState,
) -> Result<IterationStats, String> {
    let mut sink = S::default();
    let mut skipped_rules = 0u64;
    let mut records = 0u64;
    for frame in &state.frames {
        let block = &state.dataset[frame.start..frame.end];
        let view = state
            .bound
            .decode_view_block(block)
            .map_err(|err| format!("decode view failed: {err}"))?;
        records += view.record_count() as u64;
        for record_idx in 0..view.record_count() {
            let report = state
                .plan
                .apply_to_view_record(&view, record_idx, ApplyOptions::default(), &mut sink)
                .map_err(|err| format!("compiled apply failed: {err}"))?;
            skipped_rules += report.skipped_rules as u64;
        }
    }
    Ok(IterationStats {
        checksum: sink.checksum(),
        applied_rules: sink.applied_rules(),
        skipped_rules,
        records,
    })
}

fn run_iteration_compiled_events(state: &BenchState) -> Result<IterationStats, String> {
    match state.sink_mode {
        BenchSinkMode::Checksum => run_iteration_compiled_events_with_sink::<ChecksumSink>(state),
        BenchSinkMode::Noop => run_iteration_compiled_events_with_sink::<NoopSink>(state),
    }
}

fn run_iteration_compiled_events_with_sink<S: BenchOutputSink>(
    state: &BenchState,
) -> Result<IterationStats, String> {
    let mut sink = S::default();
    let mut skipped_rules = 0u64;
    for frame in &state.frames {
        let block = &state.dataset[frame.start..frame.end];
        let (consumed, report) = state
            .plan
            .apply_to_events(&state.bound, block, ApplyOptions::default(), &mut sink)
            .map_err(|err| format!("compiled events apply failed: {err}"))?;
        if consumed != block.len() {
            return Err(format!(
                "events apply consumed {} bytes but frame len is {}",
                consumed,
                block.len()
            ));
        }
        skipped_rules += report.skipped_rules as u64;
    }
    Ok(IterationStats {
        checksum: sink.checksum(),
        applied_rules: sink.applied_rules(),
        skipped_rules,
        records: state.records_per_iteration,
    })
}

fn run_iteration_typed(state: &BenchState) -> Result<IterationStats, String> {
    match state.sink_mode {
        BenchSinkMode::Checksum => run_iteration_typed_with_sink::<TypedChecksumSink>(state),
        BenchSinkMode::Noop => run_iteration_typed_with_sink::<TypedNoopSink>(state),
    }
}

fn run_iteration_typed_with_sink<S: BenchTypedOutputSink>(
    state: &BenchState,
) -> Result<IterationStats, String> {
    let mut sink = S::default();
    let mut skipped_rules = 0u64;
    let mut records = 0u64;
    for frame in &state.frames {
        let block = &state.dataset[frame.start..frame.end];
        let view = state
            .bound
            .decode_view_block(block)
            .map_err(|err| format!("decode view failed: {err}"))?;
        records += view.record_count() as u64;
        for record_idx in 0..view.record_count() {
            let report = state
                .typed_plan
                .apply_typed(&view, record_idx, ApplyOptions::default(), &mut sink)
                .map_err(|err| format!("typed apply failed: {err}"))?;
            skipped_rules += report.skipped_rules as u64;
        }
    }
    Ok(IterationStats {
        checksum: sink.checksum(),
        applied_rules: sink.applied_rules(),
        skipped_rules,
        records,
    })
}

fn run_iteration_typed_events(state: &BenchState) -> Result<IterationStats, String> {
    match state.sink_mode {
        BenchSinkMode::Checksum => run_iteration_typed_events_with_sink::<TypedChecksumSink>(state),
        BenchSinkMode::Noop => run_iteration_typed_events_with_sink::<TypedNoopSink>(state),
    }
}

fn run_iteration_typed_events_with_sink<S: BenchTypedOutputSink>(
    state: &BenchState,
) -> Result<IterationStats, String> {
    let mut sink = S::default();
    let mut skipped_rules = 0u64;
    for frame in &state.frames {
        let block = &state.dataset[frame.start..frame.end];
        let (consumed, report) = state
            .typed_plan
            .apply_typed_to_events(&state.bound, block, ApplyOptions::default(), &mut sink)
            .map_err(|err| format!("typed events apply failed: {err}"))?;
        if consumed != block.len() {
            return Err(format!(
                "typed events apply consumed {} bytes but frame len is {}",
                consumed,
                block.len()
            ));
        }
        skipped_rules += report.skipped_rules as u64;
    }
    Ok(IterationStats {
        checksum: sink.checksum(),
        applied_rules: sink.applied_rules(),
        skipped_rules,
        records: state.records_per_iteration,
    })
}

fn run_iteration_naive(state: &BenchState) -> Result<IterationStats, String> {
    let mut checksum = 0u64;
    let mut applied_rules = 0u64;
    let mut records = 0u64;

    for frame in &state.frames {
        let block = &state.dataset[frame.start..frame.end];
        let view = state
            .bound
            .decode_view_block(block)
            .map_err(|err| format!("decode view failed: {err}"))?;
        records += view.record_count() as u64;
        for record_idx in 0..view.record_count() {
            for (rule_idx, rule) in state.naive_rules.iter().enumerate() {
                let Some(runtime_field_id) =
                    resolve_runtime_field_id_linear(&state.binding_fields, &rule.selector)
                else {
                    continue;
                };
                let Some(bits) = view
                    .field_raw(record_idx, runtime_field_id)
                    .map_err(|err| format!("naive field lookup failed: {err}"))?
                else {
                    continue;
                };
                let payload = payload_for_bits(bits);
                checksum = fold_projection_value(
                    checksum,
                    record_idx,
                    rule_idx,
                    &rule.selector,
                    &rule.target,
                    payload,
                );
                applied_rules += 1;
            }
        }
    }

    Ok(IterationStats {
        checksum,
        applied_rules,
        skipped_rules: 0,
        records,
    })
}

fn precompute_record_count_per_iteration(
    bound: &rusterix_runtime::BoundDecoder<'_>,
    dataset: &[u8],
    frames: &[FrameRange],
) -> Result<u64, String> {
    let mut records = 0u64;
    for frame in frames {
        let block = &dataset[frame.start..frame.end];
        let view = bound
            .decode_view_block(block)
            .map_err(|err| format!("decode view while precomputing records failed: {err}"))?;
        records += view.record_count() as u64;
    }
    Ok(records)
}

fn resolve_runtime_field_id_linear(fields: &[FieldMeta], selector: &str) -> Option<u32> {
    for field in fields {
        if field.canonical_path == selector {
            return Some(field.runtime_field_id);
        }
    }
    None
}

fn payload_for_bits(bits: rusterix_runtime::BitSliceView<'_>) -> u64 {
    let packed = pack_bits(bits);
    let packed_hash = hash_bytes(&packed);
    let shape = (u64::from(bits.bit_offset()) << 16) | u64::from(bits.bit_len());
    mix_u64(packed_hash, shape)
}

fn payload_for_typed_value(value: &FieldValue) -> u64 {
    match value {
        FieldValue::Bool(flag) => mix_u64(1, if *flag { 1 } else { 0 }),
        FieldValue::Int(number) => mix_u64(2, u64::from_ne_bytes(number.to_ne_bytes())),
        FieldValue::Float(number) => mix_u64(3, number.to_bits()),
        FieldValue::Hex(text) => mix_u64(4, hash_ascii(text)),
        FieldValue::Icao6String(text) => mix_u64(5, hash_ascii(text)),
        FieldValue::OctalString(text) => mix_u64(6, hash_ascii(text)),
        FieldValue::RawBits(bytes) => mix_u64(7, hash_bytes(bytes)),
        FieldValue::BdsSemantic(word) => {
            let mut value = 8_u64;
            value = mix_u64(value, u64::from(word.register_byte));
            value = mix_u64(value, word.payload56);
            value = mix_u64(value, u64::from(word.carrier.category));
            mix_u64(value, word.carrier.path as u64)
        }
    }
}

fn is_raw_typed_projection_candidate(field: &FieldMeta) -> bool {
    if !field.has_runtime_field || field.runtime_field_id == u32::MAX {
        return false;
    }
    let bit_len = usize::from(field.bit_len_hint);
    if bit_len == 0 || bit_len > 64 {
        return false;
    }
    matches!(
        field.encoding,
        FieldEncodingKind::Bool | FieldEncodingKind::Int | FieldEncodingKind::Float
    )
}

fn bit_is_set(bits: rusterix_runtime::BitSliceView<'_>, rel_bit_idx: usize) -> bool {
    let absolute_bit_idx = usize::from(bits.bit_offset()) + rel_bit_idx;
    let byte_idx = absolute_bit_idx / 8;
    let bit_idx_in_byte = absolute_bit_idx % 8;
    let Some(&byte) = bits.bytes().get(byte_idx) else {
        return false;
    };
    ((byte >> (7 - bit_idx_in_byte)) & 1) == 1
}

fn pack_bits(bits: rusterix_runtime::BitSliceView<'_>) -> Vec<u8> {
    let bit_len = usize::from(bits.bit_len());
    if bit_len == 0 {
        return Vec::new();
    }
    let mut packed = vec![0u8; bit_len.div_ceil(8)];
    for bit_idx in 0..bit_len {
        if !bit_is_set(bits, bit_idx) {
            continue;
        }
        let out_byte = bit_idx / 8;
        let out_bit = bit_idx % 8;
        packed[out_byte] |= 1 << (7 - out_bit);
    }
    packed
}

fn latency_probe(
    label: &str,
    sample_count: usize,
    bytes_per_iteration: u64,
    mut run_iteration: impl FnMut() -> Result<IterationStats, String>,
) -> Result<PercentileSummary, String> {
    let mut latencies = Vec::with_capacity(sample_count);
    let mut expected: Option<IterationStats> = None;
    for _ in 0..sample_count {
        let start = Instant::now();
        let stats = run_iteration()?;
        let elapsed = start.elapsed().as_nanos();
        latencies.push(elapsed);
        if let Some(prev) = expected {
            if prev != stats {
                return Err(format!(
                    "{label} latency probe observed iteration drift: {:?} vs {:?}",
                    prev, stats
                ));
            }
        } else {
            expected = Some(stats);
        }
    }
    latencies.sort_unstable();
    let total_ns: u128 = latencies.iter().copied().sum();
    let mean_ns = total_ns as f64 / sample_count as f64;
    let throughput_mib_s = (bytes_per_iteration as f64 / (1024.0 * 1024.0)) / (mean_ns / 1e9_f64);
    Ok(PercentileSummary {
        samples: sample_count,
        p50_ns: percentile_value(&latencies, 0.50),
        p95_ns: percentile_value(&latencies, 0.95),
        p99_ns: percentile_value(&latencies, 0.99),
        mean_ns,
        throughput_mib_s,
    })
}

fn percentile_value(sorted_samples: &[u128], quantile: f64) -> u128 {
    debug_assert!(!sorted_samples.is_empty());
    let rank = ((sorted_samples.len() as f64) * quantile).ceil() as usize;
    let idx = rank.saturating_sub(1).min(sorted_samples.len() - 1);
    sorted_samples[idx]
}

fn fold_projection_value(
    checksum: u64,
    record_idx: usize,
    rule_idx: usize,
    selector: &str,
    target: &str,
    payload: u64,
) -> u64 {
    let mut next = checksum ^ 0x9e37_79b9_7f4a_7c15;
    next = mix_u64(next, record_idx as u64);
    next = mix_u64(next, rule_idx as u64);
    next = mix_u64(next, hash_ascii(selector));
    next = mix_u64(next, hash_ascii(target));
    mix_u64(next, payload)
}

fn mix_u64(seed: u64, value: u64) -> u64 {
    let mixed = seed ^ value.wrapping_add(0x517c_c1b7_2722_0a95);
    mixed.rotate_left(11) ^ mixed.rotate_right(7)
}

fn hash_ascii(text: &str) -> u64 {
    hash_bytes(text.as_bytes())
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    hash
}

fn resolve_dataset_path() -> Result<PathBuf, String> {
    if let Ok(path) = std::env::var("RUSTERIX_BENCH_DATASET") {
        let candidate = PathBuf::from(path);
        if candidate.exists() {
            return Ok(candidate);
        }
        return Err(format!(
            "dataset path from RUSTERIX_BENCH_DATASET does not exist: {}",
            candidate.display()
        ));
    }
    let candidates = [
        Path::new("sample-data").join("cat048_frames.bin"),
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../sample-data")
            .join("cat048_frames.bin"),
    ];
    for candidate in candidates {
        if candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "default dataset path does not exist (checked: sample-data/cat048_frames.bin and {}/../../sample-data/cat048_frames.bin)",
        env!("CARGO_MANIFEST_DIR")
    ))
}

fn load_dataset(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = fs::read(path).map_err(|err| format!("failed to read dataset: {err}"))?;
    if bytes.len() < 3 {
        return Err(format!(
            "dataset too short for ASTERIX CAT+LEN envelope: {}",
            path.display()
        ));
    }
    Ok(bytes)
}

fn parse_frame_ranges(bytes: &[u8], target_bytes: usize) -> Result<Vec<FrameRange>, String> {
    let mut frames = Vec::new();
    let mut offset = 0usize;
    let mut selected_bytes = 0usize;

    while offset < bytes.len() && selected_bytes < target_bytes {
        if offset + 3 > bytes.len() {
            return Err(format!(
                "truncated frame header at offset {offset} (dataset len={})",
                bytes.len()
            ));
        }
        let category = bytes[offset];
        if category != EXPECTED_CATEGORY {
            return Err(format!(
                "unexpected category {} at offset {} (expected {})",
                category, offset, EXPECTED_CATEGORY
            ));
        }
        let len = ((usize::from(bytes[offset + 1])) << 8) | usize::from(bytes[offset + 2]);
        if len < 3 {
            return Err(format!(
                "invalid ASTERIX length {} at offset {} (must include CAT+LEN)",
                len, offset
            ));
        }
        let end = offset
            .checked_add(len)
            .ok_or_else(|| format!("frame length overflow at offset {offset}"))?;
        if end > bytes.len() {
            return Err(format!(
                "frame length out of bounds at offset {}: len={} dataset_len={}",
                offset,
                len,
                bytes.len()
            ));
        }
        frames.push(FrameRange { start: offset, end });
        selected_bytes += len;
        offset = end;
    }

    if frames.is_empty() {
        return Err("no CAT048 frames parsed for benchmark iteration".to_owned());
    }
    Ok(frames)
}

fn env_parse_usize(name: &str) -> Option<usize> {
    let raw = std::env::var(name).ok()?;
    raw.parse::<usize>().ok()
}

criterion_group!(benches, benchmark_projection);
criterion_main!(benches);
