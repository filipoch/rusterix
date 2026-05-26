use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;

use rusterix_runtime::{
    Binding, BitSliceView, CodecOptions, DecodeError, DecodeEventSink, Edition, InvalidFspecPolicy,
    NestedTypedPolicy, ProfileId, RecordRef, RuntimeRegistry, TypedRecordSink,
};

const EXPECTED_CATEGORY: u8 = 48;

#[derive(Debug, Clone, Copy)]
enum Mode {
    Event,
    View,
    ViewItemsOnly,
    Typed,
}

impl Mode {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "event" => Some(Self::Event),
            "view" => Some(Self::View),
            "view_items_only" => Some(Self::ViewItemsOnly),
            "typed" => Some(Self::Typed),
            _ => None,
        }
    }
    const fn label(self) -> &'static str {
        match self {
            Self::Event => "event",
            Self::View => "view",
            Self::ViewItemsOnly => "view_items_only",
            Self::Typed => "typed",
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
            mode: Mode::Event,
            iterations: 3,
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
                    "Usage: decode_profile [--mode event|view|view_items_only|typed] [--iterations N] [--warmup N]"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown arg: {other}")),
        }
    }
    Ok(cli)
}

fn default_dataset_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sample-data/cat048_frames.bin")
}

fn binding() -> Binding {
    Binding::new(EXPECTED_CATEGORY, Edition::new(1, 32)).with_ref_edition(Edition::new(1, 13))
}

#[derive(Debug, Clone, Copy)]
struct FrameRange {
    start: usize,
    end: usize,
}

fn parse_frames(data: &[u8]) -> Result<Vec<FrameRange>, String> {
    if data.is_empty() {
        return Err("dataset is empty".into());
    }
    let mut ranges = Vec::new();
    let mut offset = 0;
    while offset < data.len() {
        if offset + 3 > data.len() {
            return Err(format!(
                "truncated frame header at offset {offset} ({} trailing bytes)",
                data.len() - offset
            ));
        }
        let _cat = data[offset];
        let len = u16::from_be_bytes([data[offset + 1], data[offset + 2]]) as usize;
        if len < 3 {
            return Err(format!(
                "invalid frame length {len} at offset {offset} (minimum is 3)"
            ));
        }
        if offset + len > data.len() {
            return Err(format!(
                "truncated frame at offset {offset}: declared length {len}, but only {} bytes remain",
                data.len() - offset
            ));
        }
        ranges.push(FrameRange {
            start: offset,
            end: offset + len,
        });
        offset += len;
    }
    Ok(ranges)
}

#[derive(Default)]
struct ChecksumSink {
    checksum: u64,
    records: u64,
}

impl DecodeEventSink for ChecksumSink {
    type Error = DecodeError;

    fn on_record_start(&mut self, _record_idx: u32) -> Result<(), Self::Error> {
        self.records += 1;
        Ok(())
    }
    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), Self::Error> {
        Ok(())
    }
    fn on_item(&mut self, _profile: ProfileId, _frn: u16, raw: &[u8]) -> Result<(), Self::Error> {
        for &b in raw {
            self.checksum = self.checksum.wrapping_mul(31).wrapping_add(b as u64);
        }
        Ok(())
    }
    fn on_field_raw(&mut self, _field_id: u32, bits: BitSliceView<'_>) -> Result<(), Self::Error> {
        self.checksum = self
            .checksum
            .wrapping_mul(31)
            .wrapping_add(bits.bit_offset() as u64)
            .wrapping_add(bits.bit_len() as u64);
        Ok(())
    }
    fn wants_field_raw(&self) -> bool {
        true
    }
}

#[derive(Default)]
struct TypedSink {
    checksum: u64,
    records: u64,
}

impl<'a> TypedRecordSink<'a> for TypedSink {
    type Error = DecodeError;

    fn on_record(&mut self, record: RecordRef<'_, 'a>) -> Result<(), Self::Error> {
        self.records += 1;
        for (_frn, raw) in record.present_items() {
            for &b in raw {
                self.checksum = self.checksum.wrapping_mul(31).wrapping_add(b as u64);
            }
        }
        Ok(())
    }
}

fn run_event(
    frames: &[FrameRange],
    data: &[u8],
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> (u64, u64) {
    let mut sink = ChecksumSink::default();
    for range in frames {
        let frame = &data[range.start..range.end];
        bound
            .decode_events_in_block(black_box(frame), &mut sink)
            .expect("event decode failed");
    }
    (sink.checksum, sink.records)
}

fn run_view(
    frames: &[FrameRange],
    data: &[u8],
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> (u64, u64) {
    let mut checksum = 0u64;
    let mut records = 0u64;
    for range in frames {
        let frame = &data[range.start..range.end];
        let view = bound
            .decode_view_block(black_box(frame))
            .expect("view decode failed");
        for record_idx in 0..view.record_count() {
            records += 1;
            let item_count = view.record_item_count(record_idx).unwrap();
            for item_pos in 0..item_count {
                let (_profile, _frn, raw) =
                    view.item_raw_with_profile(record_idx, item_pos).unwrap();
                for &b in raw {
                    checksum = checksum.wrapping_mul(31).wrapping_add(b as u64);
                }
            }
        }
    }
    (checksum, records)
}

fn run_view_items_only(
    frames: &[FrameRange],
    data: &[u8],
    bound: &rusterix_runtime::BoundDecoder<'static>,
) -> (u64, u64) {
    let mut records = 0u64;
    for range in frames {
        let frame = &data[range.start..range.end];
        let view = bound
            .decode_view_block(black_box(frame))
            .expect("view decode failed");
        for record_idx in 0..view.record_count() {
            records += 1;
            let item_count = view.record_item_count(record_idx).unwrap();
            black_box(item_count);
        }
    }
    (0, records)
}

fn run_typed(
    frames: &[FrameRange],
    data: &[u8],
    bound: &rusterix_runtime::BoundRecordDecoder<'static>,
) -> (u64, u64) {
    let mut sink = TypedSink::default();
    for range in frames {
        let frame = &data[range.start..range.end];
        bound
            .decode_records_in_block(black_box(frame), &mut sink)
            .expect("typed decode failed");
    }
    (sink.checksum, sink.records)
}

fn main() -> Result<(), String> {
    let cli = parse_cli()?;
    let dataset_path = default_dataset_path();
    let data = std::fs::read(&dataset_path)
        .map_err(|e| format!("read {}: {e}", dataset_path.display()))?;
    let frames = parse_frames(&data)?;
    let bytes_per_iter: usize = frames.iter().map(|r| r.end - r.start).sum();

    eprintln!(
        "decode_profile: mode={} frames={} bytes_per_iter={}",
        cli.mode.label(),
        frames.len(),
        bytes_per_iter,
    );

    let registry = RuntimeRegistry::default_generated();
    let bound_decoder = registry
        .decoder(binding())
        .map_err(|e| format!("bind decoder: {e}"))?;
    let bound_typed = registry
        .record_decoder_with_options(
            binding(),
            CodecOptions::new()
                .with_nested_policy(NestedTypedPolicy::RawFallback)
                .with_invalid_fspec_policy(InvalidFspecPolicy::Strict),
        )
        .map_err(|e| format!("bind typed decoder: {e}"))?;

    let run_once = |mode: Mode| -> (u64, u64) {
        match mode {
            Mode::Event => run_event(&frames, &data, &bound_decoder),
            Mode::View => run_view(&frames, &data, &bound_decoder),
            Mode::ViewItemsOnly => run_view_items_only(&frames, &data, &bound_decoder),
            Mode::Typed => run_typed(&frames, &data, &bound_typed),
        }
    };

    // warmup
    for _ in 0..cli.warmup {
        black_box(run_once(cli.mode));
    }

    let start = Instant::now();
    let mut total_records = 0u64;
    for _ in 0..cli.iterations {
        let (checksum, records) = run_once(cli.mode);
        total_records += records;
        black_box(checksum);
        black_box(records);
    }
    let elapsed = start.elapsed().as_secs_f64();
    let throughput = (bytes_per_iter as f64 * cli.iterations as f64) / (1024.0 * 1024.0) / elapsed;

    println!(
        "decode_profile: mode={} iterations={} elapsed_s={:.6} throughput_mib_s={:.2} total_records={}",
        cli.mode.label(),
        cli.iterations,
        elapsed,
        throughput,
        total_records,
    );

    Ok(())
}
