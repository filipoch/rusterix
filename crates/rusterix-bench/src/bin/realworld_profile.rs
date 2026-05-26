//! Real-world profiling binary: measures the cost of accessing common CAT048
//! fields through the public typed API vs the event-based path.
//!
//! This mimics a realistic surveillance data consumer that extracts ~10 fields
//! per record (source ID, time, position, mode-3/A, flight level, track number,
//! aircraft address, cartesian position) and folds them into a checksum.
//!
//! Usage:
//!   cargo run --release --bin realworld_profile -- --mode typed
//!   cargo run --release --bin realworld_profile -- --mode event
//!   cargo run --release --bin realworld_profile -- --mode both

use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;

use rusterix::typed::cat048;
use rusterix_generated::cat048::cat::v1_32 as cat048_spec;
use rusterix_runtime::{
    Binding, BitSliceView, CodecOptions, DecodeError, DecodeEventSink, Edition, InvalidFspecPolicy,
    NestedTypedPolicy, ProfileId, RuntimeRegistry,
};

const EXPECTED_CATEGORY: u8 = 48;

// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Typed,
    Event,
    Both,
}

impl Mode {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "typed" => Some(Self::Typed),
            "event" => Some(Self::Event),
            "both" => Some(Self::Both),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Cli {
    mode: Mode,
    iterations: usize,
    warmup: usize,
}

impl Default for Cli {
    fn default() -> Self {
        Self {
            mode: Mode::Both,
            iterations: 5,
            warmup: 1,
        }
    }
}

fn parse_cli() -> Result<Cli, String> {
    let mut cli = Cli::default();
    let mut args = std::env::args().skip(1).collect::<Vec<_>>().into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mode" => {
                let v = args.next().ok_or("--mode requires a value")?;
                cli.mode = Mode::parse(&v).ok_or_else(|| format!("unknown mode: {v}"))?;
            }
            "--iterations" => {
                let v = args.next().ok_or("--iterations requires a value")?;
                cli.iterations = v.parse().map_err(|_| format!("bad --iterations: {v}"))?;
            }
            "--warmup" => {
                let v = args.next().ok_or("--warmup requires a value")?;
                cli.warmup = v.parse().map_err(|_| format!("bad --warmup: {v}"))?;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: realworld_profile [--mode typed|event|both] \
                     [--iterations N] [--warmup N]"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown arg: {other}")),
        }
    }
    Ok(cli)
}

// ---------------------------------------------------------------------------
// Dataset handling
// ---------------------------------------------------------------------------

fn default_dataset_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sample-data/cat048_frames.bin")
}

fn binding() -> Binding {
    Binding::new(EXPECTED_CATEGORY, Edition::new(1, 32)).with_ref_edition(Edition::new(1, 13))
}

// ---------------------------------------------------------------------------
// Checksum mixer — fold field values into a rolling hash
// ---------------------------------------------------------------------------

#[inline(always)]
fn mix_u64(h: u64, v: u64) -> u64 {
    h.wrapping_mul(0x517cc1b727220a95).wrapping_add(v)
}

#[inline(always)]
fn mix_u8(h: u64, v: u8) -> u64 {
    mix_u64(h, v as u64)
}

#[inline(always)]
fn mix_u16(h: u64, v: u16) -> u64 {
    mix_u64(h, v as u64)
}

#[inline(always)]
fn mix_u32(h: u64, v: u32) -> u64 {
    mix_u64(h, v as u64)
}

#[inline(always)]
fn mix_f64(h: u64, v: f64) -> u64 {
    mix_u64(h, v.to_bits())
}

/// Extract an unsigned integer from a bit range — equivalent to the generated
/// `bits_to_u64` helper so the event path does the same extraction work as
/// the typed path.
#[inline(always)]
fn extract_bits_u64(raw: &[u8], bit_offset: u16, bit_len: u16) -> u64 {
    if bit_len == 0 || bit_len > 64 {
        return 0;
    }
    let start = usize::from(bit_offset);
    let len = usize::from(bit_len);
    // Byte-aligned fast path
    if start % 8 == 0 && len % 8 == 0 {
        let byte_start = start / 8;
        let byte_len = len / 8;
        if byte_start + byte_len <= raw.len() {
            let mut buf = [0u8; 8];
            buf[8 - byte_len..].copy_from_slice(&raw[byte_start..byte_start + byte_len]);
            return u64::from_be_bytes(buf);
        }
    }
    // Bit-level fallback
    let mut value = 0u64;
    for idx in 0..len {
        let bo = start + idx;
        let byte = raw.get(bo / 8).copied().unwrap_or(0);
        let bit = (byte >> (7 - (bo % 8))) & 1;
        value = (value << 1) | u64::from(bit);
    }
    value
}

#[inline(always)]
fn extract_bits_i64(raw: &[u8], bit_offset: u16, bit_len: u16) -> i64 {
    if bit_len == 0 || bit_len > 64 {
        return 0;
    }
    let value = extract_bits_u64(raw, bit_offset, bit_len);
    if bit_len == 64 {
        return value as i64;
    }
    let sign_bit = 1u64 << (u32::from(bit_len) - 1);
    if value & sign_bit == 0 {
        value as i64
    } else {
        (value | (!0u64 << u32::from(bit_len))) as i64
    }
}

fn selector_runtime_field_id(path: &str) -> Result<u32, String> {
    let idx = cat048_spec::SELECTOR_ENTRY_PATH
        .iter()
        .position(|candidate| *candidate == path)
        .ok_or_else(|| format!("missing CAT048 selector path: {path}"))?;
    let runtime_field_id = cat048_spec::SELECTOR_ENTRY_RUNTIME_FIELD_ID[idx];
    if runtime_field_id == u32::MAX {
        return Err(format!(
            "CAT048 selector path lacks runtime field id: {path}"
        ));
    }
    Ok(runtime_field_id)
}

#[derive(Debug, Clone, Copy)]
struct EventFieldIds {
    i010_sac: u32,
    i010_sic: u32,
    i140_seconds: u32,
    i040_rho: u32,
    i040_theta: u32,
    i070_mode3a: u32,
    i090_fl: u32,
    i220_i220: u32,
    i161_trn: u32,
    i042_x: u32,
    i042_y: u32,
}

impl EventFieldIds {
    fn new() -> Result<Self, String> {
        Ok(Self {
            i010_sac: selector_runtime_field_id("I010/SAC")?,
            i010_sic: selector_runtime_field_id("I010/SIC")?,
            i140_seconds: selector_runtime_field_id("I140/I140")?,
            i040_rho: selector_runtime_field_id("I040/RHO")?,
            i040_theta: selector_runtime_field_id("I040/THETA")?,
            i070_mode3a: selector_runtime_field_id("I070/MODE3A")?,
            i090_fl: selector_runtime_field_id("I090/FL")?,
            i220_i220: selector_runtime_field_id("I220/I220")?,
            i161_trn: selector_runtime_field_id("I161/TRN")?,
            i042_x: selector_runtime_field_id("I042/X")?,
            i042_y: selector_runtime_field_id("I042/Y")?,
        })
    }

    #[inline(always)]
    fn contains(self, field_id: u32) -> bool {
        field_id == self.i010_sac
            || field_id == self.i010_sic
            || field_id == self.i140_seconds
            || field_id == self.i040_rho
            || field_id == self.i040_theta
            || field_id == self.i070_mode3a
            || field_id == self.i090_fl
            || field_id == self.i220_i220
            || field_id == self.i161_trn
            || field_id == self.i042_x
            || field_id == self.i042_y
    }
}

// ---------------------------------------------------------------------------
// TYPED path — uses the public rusterix typed API
// ---------------------------------------------------------------------------

struct TypedStats {
    records: u64,
    checksum: u64,
    i010_hits: u64,
    i140_hits: u64,
    i040_hits: u64,
    i070_hits: u64,
    i090_hits: u64,
    i161_hits: u64,
    i220_hits: u64,
    i042_hits: u64,
}

fn run_typed(data: &[u8], codec: &cat048::Codec) -> Result<TypedStats, String> {
    let mut stats = TypedStats {
        records: 0,
        checksum: 0,
        i010_hits: 0,
        i140_hits: 0,
        i040_hits: 0,
        i070_hits: 0,
        i090_hits: 0,
        i161_hits: 0,
        i220_hits: 0,
        i042_hits: 0,
    };

    codec
        .for_each_record_in_stream(black_box(data), |record| {
            stats.records += 1;
            let mut h = stats.checksum;

            // I010 — Data Source Identifier (SAC + SIC)
            if let Some(src) = record.data_source_identifier() {
                if let Some(sac) = src.sac() {
                    h = mix_u8(h, sac);
                }
                if let Some(sic) = src.sic() {
                    h = mix_u8(h, sic);
                }
                stats.i010_hits += 1;
            }

            // I140 — Time of Day
            if let Some(tod) = record.time_of_day() {
                if let Some(secs) = tod.seconds() {
                    h = mix_f64(h, secs);
                }
                stats.i140_hits += 1;
            }

            // I040 — Measured Position in Polar (rho + theta)
            if let Some(pos) = record.measured_position() {
                if let Some(rho) = pos.rho() {
                    h = mix_f64(h, rho);
                }
                if let Some(theta) = pos.theta() {
                    h = mix_f64(h, theta);
                }
                stats.i040_hits += 1;
            }

            // I070 — Mode-3/A Code
            if let Some(m3a) = record.mode_3a_code() {
                if let Some(code) = m3a.mode3a() {
                    h = mix_u16(h, code);
                }
                stats.i070_hits += 1;
            }

            // I090 — Flight Level
            if let Some(fl_item) = record.flight_level() {
                if let Some(fl) = fl_item.fl() {
                    h = mix_f64(h, fl);
                }
                stats.i090_hits += 1;
            }

            // I161 — Track Number
            if let Some(tn) = record.track_number() {
                if let Some(trn) = tn.trn() {
                    h = mix_u16(h, trn);
                }
                stats.i161_hits += 1;
            }

            // I220 — Aircraft Address (24-bit ICAO)
            if let Some(aa) = record.aircraft_address() {
                if let Some(addr) = aa.i220() {
                    h = mix_u32(h, addr);
                }
                stats.i220_hits += 1;
            }

            // I042 — Calculated Position in Cartesian (x + y)
            if let Some(cart) = record.cartesian_position() {
                if let Some(x) = cart.x() {
                    h = mix_f64(h, x);
                }
                if let Some(y) = cart.y() {
                    h = mix_f64(h, y);
                }
                stats.i042_hits += 1;
            }

            stats.checksum = h;
            Ok::<(), std::convert::Infallible>(())
        })
        .map_err(|e| format!("typed decode failed: {e}"))?;

    Ok(stats)
}

// ---------------------------------------------------------------------------
// EVENT path — extracts the same fields via on_field_raw callbacks
// ---------------------------------------------------------------------------

/// Field IDs for CAT048 items we care about. These are the generated field_id
/// values from rusterix-generated. We discover them dynamically via the
/// bound decoder's dispatch tables, but for the checksum we use the raw bit
/// data directly (matching what a real event consumer would do).
struct EventFieldSink {
    field_ids: EventFieldIds,
    records: u64,
    checksum: u64,
    current_record: EventRecordFields,
    // Item-level counters (count by FRN)
    i010_hits: u64,
    i140_hits: u64,
    i040_hits: u64,
    i070_hits: u64,
    i090_hits: u64,
    i161_hits: u64,
    i220_hits: u64,
    i042_hits: u64,
}

#[derive(Debug, Default, Clone, Copy)]
struct EventRecordFields {
    i010_sac: Option<u8>,
    i010_sic: Option<u8>,
    i140_seconds: Option<f64>,
    i040_rho: Option<f64>,
    i040_theta: Option<f64>,
    i070_mode3a: Option<u16>,
    i090_fl: Option<f64>,
    i161_trn: Option<u16>,
    i220_i220: Option<u32>,
    i042_x: Option<f64>,
    i042_y: Option<f64>,
}

impl EventFieldSink {
    fn new(field_ids: EventFieldIds) -> Self {
        Self {
            field_ids,
            records: 0,
            checksum: 0,
            current_record: EventRecordFields::default(),
            i010_hits: 0,
            i140_hits: 0,
            i040_hits: 0,
            i070_hits: 0,
            i090_hits: 0,
            i161_hits: 0,
            i220_hits: 0,
            i042_hits: 0,
        }
    }
}

// FRN assignments for CAT048 v1.32:
const FRN_I010: u16 = 1;
const FRN_I140: u16 = 2;
const FRN_I040: u16 = 4;
const FRN_I070: u16 = 5;
const FRN_I090: u16 = 6;
const FRN_I161: u16 = 11;
const FRN_I220: u16 = 8;
const FRN_I042: u16 = 12;

impl DecodeEventSink for EventFieldSink {
    type Error = DecodeError;

    fn wants_runtime_field(&self, field_id: u32) -> bool {
        self.field_ids.contains(field_id)
    }

    fn on_record_start(&mut self, _record_idx: u32) -> Result<(), Self::Error> {
        self.records += 1;
        self.current_record = EventRecordFields::default();
        Ok(())
    }

    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), Self::Error> {
        let mut h = self.checksum;
        if let Some(sac) = self.current_record.i010_sac {
            h = mix_u8(h, sac);
        }
        if let Some(sic) = self.current_record.i010_sic {
            h = mix_u8(h, sic);
        }
        if let Some(seconds) = self.current_record.i140_seconds {
            h = mix_f64(h, seconds);
        }
        if let Some(rho) = self.current_record.i040_rho {
            h = mix_f64(h, rho);
        }
        if let Some(theta) = self.current_record.i040_theta {
            h = mix_f64(h, theta);
        }
        if let Some(mode3a) = self.current_record.i070_mode3a {
            h = mix_u16(h, mode3a);
        }
        if let Some(fl) = self.current_record.i090_fl {
            h = mix_f64(h, fl);
        }
        if let Some(trn) = self.current_record.i161_trn {
            h = mix_u16(h, trn);
        }
        if let Some(i220) = self.current_record.i220_i220 {
            h = mix_u32(h, i220);
        }
        if let Some(x) = self.current_record.i042_x {
            h = mix_f64(h, x);
        }
        if let Some(y) = self.current_record.i042_y {
            h = mix_f64(h, y);
        }
        self.checksum = h;
        Ok(())
    }

    fn on_item(&mut self, _profile: ProfileId, frn: u16, _raw: &[u8]) -> Result<(), Self::Error> {
        match frn {
            FRN_I010 => self.i010_hits += 1,
            FRN_I140 => self.i140_hits += 1,
            FRN_I040 => self.i040_hits += 1,
            FRN_I070 => self.i070_hits += 1,
            FRN_I090 => self.i090_hits += 1,
            FRN_I161 => self.i161_hits += 1,
            FRN_I220 => self.i220_hits += 1,
            FRN_I042 => self.i042_hits += 1,
            _ => {}
        }
        Ok(())
    }

    fn on_field_raw(&mut self, field_id: u32, bits: BitSliceView<'_>) -> Result<(), Self::Error> {
        match field_id {
            field_id if field_id == self.field_ids.i010_sac => {
                self.current_record.i010_sac =
                    Some(extract_bits_u64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as u8);
            }
            field_id if field_id == self.field_ids.i010_sic => {
                self.current_record.i010_sic =
                    Some(extract_bits_u64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as u8);
            }
            field_id if field_id == self.field_ids.i140_seconds => {
                self.current_record.i140_seconds = Some(
                    (extract_bits_u64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as f64)
                        * (1.0 / 128.0),
                );
            }
            field_id if field_id == self.field_ids.i040_rho => {
                self.current_record.i040_rho = Some(
                    (extract_bits_u64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as f64)
                        * (1.0 / 256.0),
                );
            }
            field_id if field_id == self.field_ids.i040_theta => {
                self.current_record.i040_theta = Some(
                    (extract_bits_u64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as f64)
                        * (360.0 / 65536.0),
                );
            }
            field_id if field_id == self.field_ids.i070_mode3a => {
                self.current_record.i070_mode3a =
                    Some(extract_bits_u64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as u16);
            }
            field_id if field_id == self.field_ids.i090_fl => {
                self.current_record.i090_fl = Some(
                    (extract_bits_i64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as f64)
                        * 0.25,
                );
            }
            field_id if field_id == self.field_ids.i220_i220 => {
                self.current_record.i220_i220 =
                    Some(extract_bits_u64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as u32);
            }
            field_id if field_id == self.field_ids.i161_trn => {
                self.current_record.i161_trn =
                    Some(extract_bits_u64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as u16);
            }
            field_id if field_id == self.field_ids.i042_x => {
                self.current_record.i042_x = Some(
                    (extract_bits_i64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as f64)
                        * (1.0 / 128.0),
                );
            }
            field_id if field_id == self.field_ids.i042_y => {
                self.current_record.i042_y = Some(
                    (extract_bits_i64(bits.bytes(), bits.bit_offset(), bits.bit_len()) as f64)
                        * (1.0 / 128.0),
                );
            }
            _ => {}
        }
        Ok(())
    }

    fn wants_field_raw(&self) -> bool {
        true
    }
}

fn run_event(
    data: &[u8],
    bound: &rusterix_runtime::BoundDecoder<'static>,
    field_ids: EventFieldIds,
) -> Result<(u64, u64), String> {
    let mut sink = EventFieldSink::new(field_ids);
    bound
        .decode_events_in_stream(black_box(data), &mut sink)
        .map_err(|e| format!("event decode failed: {e}"))?;
    Ok((sink.checksum, sink.records))
}

// ---------------------------------------------------------------------------
// Bench runner
// ---------------------------------------------------------------------------

struct BenchResult {
    label: &'static str,
    elapsed_secs: f64,
    throughput_mib_s: f64,
    records: u64,
    checksum: u64,
}

fn bench_typed(
    data: &[u8],
    codec: &cat048::Codec,
    iterations: usize,
    warmup: usize,
    bytes_per_iter: usize,
) -> Result<BenchResult, String> {
    // Warmup
    for _ in 0..warmup {
        let s = run_typed(data, codec)?;
        black_box(s.checksum);
    }

    let baseline = run_typed(data, codec)?;
    let start = Instant::now();
    for _ in 0..iterations {
        let s = run_typed(data, codec)?;
        black_box(s.checksum);
    }
    let elapsed = start.elapsed().as_secs_f64();
    let throughput = (bytes_per_iter as f64 * iterations as f64) / (1024.0 * 1024.0) / elapsed;

    eprintln!(
        "  typed field hits: I010={} I140={} I040={} I070={} I090={} I161={} I220={} I042={}",
        baseline.i010_hits,
        baseline.i140_hits,
        baseline.i040_hits,
        baseline.i070_hits,
        baseline.i090_hits,
        baseline.i161_hits,
        baseline.i220_hits,
        baseline.i042_hits,
    );

    Ok(BenchResult {
        label: "typed",
        elapsed_secs: elapsed,
        throughput_mib_s: throughput,
        records: baseline.records,
        checksum: baseline.checksum,
    })
}

fn bench_event(
    data: &[u8],
    bound: &rusterix_runtime::BoundDecoder<'static>,
    field_ids: EventFieldIds,
    iterations: usize,
    warmup: usize,
    bytes_per_iter: usize,
) -> Result<BenchResult, String> {
    // Warmup
    for _ in 0..warmup {
        let (ck, _) = run_event(data, bound, field_ids)?;
        black_box(ck);
    }

    let (baseline_ck, baseline_rec) = run_event(data, bound, field_ids)?;
    let start = Instant::now();
    for _ in 0..iterations {
        let (ck, _) = run_event(data, bound, field_ids)?;
        black_box(ck);
    }
    let elapsed = start.elapsed().as_secs_f64();
    let throughput = (bytes_per_iter as f64 * iterations as f64) / (1024.0 * 1024.0) / elapsed;

    Ok(BenchResult {
        label: "event",
        elapsed_secs: elapsed,
        throughput_mib_s: throughput,
        records: baseline_rec,
        checksum: baseline_ck,
    })
}

fn print_result(r: &BenchResult, iterations: usize) {
    println!(
        "  {:<6}: {:.2} MiB/s  ({:.6}s / {} iters, {} records/iter, checksum=0x{:016x})",
        r.label, r.throughput_mib_s, r.elapsed_secs, iterations, r.records, r.checksum,
    );
}

fn main() -> Result<(), String> {
    let cli = parse_cli()?;
    let dataset_path = default_dataset_path();
    let data = std::fs::read(&dataset_path)
        .map_err(|e| format!("read {}: {e}", dataset_path.display()))?;

    let bytes_per_iter = data.len();
    eprintln!(
        "realworld_profile: dataset={} bytes={}",
        dataset_path.display(),
        bytes_per_iter,
    );

    // Set up codecs
    let registry = RuntimeRegistry::default_generated();
    let bound_decoder = registry
        .decoder(binding())
        .map_err(|e| format!("bind decoder: {e}"))?;
    let typed_codec = cat048::bind_with_options(
        binding(),
        CodecOptions::new()
            .with_nested_policy(NestedTypedPolicy::RawFallback)
            .with_invalid_fspec_policy(InvalidFspecPolicy::Strict),
    )
    .map_err(|e| format!("bind typed codec: {e}"))?;
    let event_field_ids = EventFieldIds::new()?;

    println!(
        "realworld_profile: iterations={} warmup={}",
        cli.iterations, cli.warmup
    );

    match cli.mode {
        Mode::Typed => {
            let r = bench_typed(
                &data,
                &typed_codec,
                cli.iterations,
                cli.warmup,
                bytes_per_iter,
            )?;
            print_result(&r, cli.iterations);
        }
        Mode::Event => {
            let r = bench_event(
                &data,
                &bound_decoder,
                event_field_ids,
                cli.iterations,
                cli.warmup,
                bytes_per_iter,
            )?;
            print_result(&r, cli.iterations);
        }
        Mode::Both => {
            let rt = bench_typed(
                &data,
                &typed_codec,
                cli.iterations,
                cli.warmup,
                bytes_per_iter,
            )?;
            let re = bench_event(
                &data,
                &bound_decoder,
                event_field_ids,
                cli.iterations,
                cli.warmup,
                bytes_per_iter,
            )?;
            if rt.records != re.records || rt.checksum != re.checksum {
                return Err(format!(
                    "typed/event mismatch: typed records={} checksum=0x{:016x}, event records={} checksum=0x{:016x}",
                    rt.records, rt.checksum, re.records, re.checksum
                ));
            }
            print_result(&rt, cli.iterations);
            print_result(&re, cli.iterations);
            if rt.throughput_mib_s > 0.0 {
                let ratio = re.throughput_mib_s / rt.throughput_mib_s;
                println!("  ratio: event/typed throughput = {:.2}x", ratio);
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_event_rejects_truncated_stream() {
        let registry = RuntimeRegistry::default_generated();
        let bound_decoder = registry.decoder(binding()).expect("bind decoder");
        let field_ids = EventFieldIds::new().expect("resolve event field ids");

        let err = run_event(&[EXPECTED_CATEGORY, 0x00], &bound_decoder, field_ids)
            .expect_err("truncated stream must fail");

        assert!(err.contains("truncated data block header"), "{err}");
    }
}
