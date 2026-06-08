//! Command-line surface for the `rusterix` binary.
//!
//! The TUI-first commands (`file`, `udp`) launch the interactive inspector by
//! default. The remaining commands (`decode`, `meta`, `rewrite`, `validate`)
//! are non-TUI utilities.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

/// ASTERIX inspector and live monitor.
#[derive(Debug, Parser)]
#[command(name = "rusterix", version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Inspect an ASTERIX capture file in the TUI.
    File(FileCommand),
    /// Monitor a live ASTERIX UDP feed in the TUI.
    Udp(UdpCommand),
    /// Decode a file and print a summary (non-TUI).
    Decode(DecodeCommand),
    /// Inspect a category's item layout from the metadata registry.
    Meta(MetaCommand),
    /// Rewrite the SAC/SIC of every record and write the result out.
    Rewrite(RewriteCommand),
    /// Validate a capture: decode every block and report pass/fail.
    Validate(ValidateCommand),
    /// Extract raw ASTERIX blocks from a pcap/pcapng capture.
    Extract(ExtractCommand),
}

/// How the category for a source is determined.
#[derive(Debug, Clone)]
pub enum CatSelector {
    /// Detect the category per block from byte 0.
    Auto,
    /// Force a single category for every block.
    Fixed(u8),
}

impl std::str::FromStr for CatSelector {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.eq_ignore_ascii_case("auto") {
            return Ok(Self::Auto);
        }
        s.parse::<u8>()
            .map(Self::Fixed)
            .map_err(|_| format!("expected `auto` or a category number 0-255, got `{s}`"))
    }
}

/// Shared decode-selection flags for the source commands.
#[derive(Debug, Args)]
pub struct DecodeOpts {
    /// Category selection: a number (e.g. `48`) or `auto`.
    #[arg(long, default_value = "auto")]
    pub cat: CatSelector,

    /// Explicit binding override, e.g. "CAT048 v1.32".
    #[arg(long)]
    pub binding: Option<String>,
}

/// Shared pcap/pcapng options for the commands that accept capture input.
///
/// Capture files are auto-detected by magic number, so no flag is needed to
/// enable pcap mode; these options only refine how packets are selected.
#[derive(Debug, Args)]
pub struct PcapOpts {
    /// For pcap/pcapng input, keep only UDP packets to this destination port.
    /// Ignored for raw ASTERIX input.
    #[arg(long, value_name = "PORT")]
    pub udp_port: Option<u16>,
}

#[derive(Debug, Args)]
pub struct FileCommand {
    /// Path to the ASTERIX capture (raw blocks or a pcap/pcapng file).
    pub path: PathBuf,

    #[command(flatten)]
    pub decode: DecodeOpts,

    #[command(flatten)]
    pub pcap: PcapOpts,

    /// Maximum records retained in the ring buffer.
    #[arg(long, default_value_t = 100_000)]
    pub max_records: usize,
}

#[derive(Debug, Args)]
pub struct UdpCommand {
    /// Destination address to receive from, e.g. `239.1.2.3:30003`.
    pub addr: String,

    #[command(flatten)]
    pub decode: DecodeOpts,

    /// Local interface address for multicast joins.
    #[arg(long, default_value = "0.0.0.0")]
    pub interface: String,

    /// Maximum records retained in the ring buffer.
    #[arg(long, default_value_t = 100_000)]
    pub max_records: usize,
}

/// How deep `decode` decodes each record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum DecodeLevel {
    /// Per-category record/block tallies only (no per-record output).
    Counts,
    /// Item presence as `FRN:length` pairs (no field engine; the cheap view).
    Structural,
    /// Fully decoded, labelled fields per record.
    Semantic,
}

/// How `decode --stats` groups records into a statistics table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum StatsBy {
    /// One row per data source (SAC/SIC), with the categories it emits.
    Source,
    /// One row per category.
    Cat,
    /// One row per (source, category) pair.
    SourceCat,
}

/// How `decode` renders its output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    /// Human-readable indented text.
    Text,
    /// One pretty-printed JSON document.
    Json,
    /// One JSON object per record, one per line (records to stdout, summary to
    /// stderr) — built for `jq`/streaming pipelines.
    Ndjson,
}

/// A half-open range of global record indices to emit, e.g. `50`, `0..100`,
/// `10..`, `..20`. A finite upper bound also stops the walk once it is reached
/// (so `--records 2` is instant on a huge input), after which the summary is
/// marked `partial` — it then covers only the records walked, not the whole
/// stream, and later blocks (including any decode errors) are not inspected.
#[derive(Debug, Clone, Copy)]
pub struct RecordRange {
    pub start: u64,
    pub end: Option<u64>,
}

impl RecordRange {
    /// Whether global record `idx` falls in the range.
    pub fn contains(&self, idx: u64) -> bool {
        idx >= self.start && self.end.is_none_or(|end| idx < end)
    }

    /// Whether any record in the block-local span `[base, base + count)` is in
    /// range — lets the caller skip semantically decoding blocks it won't emit.
    pub fn intersects(&self, base: u64, count: u64) -> bool {
        self.start < base + count && self.end.is_none_or(|end| end > base)
    }
}

impl std::str::FromStr for RecordRange {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parse = |part: &str| -> Result<u64, String> {
            part.parse::<u64>()
                .map_err(|_| format!("invalid record index `{part}`"))
        };
        if let Some((lo, hi)) = s.split_once("..") {
            let start = if lo.is_empty() { 0 } else { parse(lo)? };
            let end = if hi.is_empty() {
                None
            } else {
                Some(parse(hi)?)
            };
            if let Some(end) = end
                && end < start
            {
                return Err(format!("empty range: end {end} < start {start}"));
            }
            Ok(Self { start, end })
        } else {
            // A bare count `N` means the first N records: `0..N`.
            Ok(Self {
                start: 0,
                end: Some(parse(s)?),
            })
        }
    }
}

#[derive(Debug, Args)]
pub struct DecodeCommand {
    /// Path to the ASTERIX capture (raw blocks or a pcap/pcapng file; omit when
    /// using `--udp`).
    #[arg(required_unless_present = "udp")]
    pub path: Option<PathBuf>,

    /// Read a live UDP feed instead of a file, e.g. `239.1.2.3:30003`.
    #[arg(long, conflicts_with = "path")]
    pub udp: Option<String>,

    /// Local interface address for multicast joins (only with `--udp`;
    /// defaults to `0.0.0.0`).
    #[arg(long, value_name = "ADDR")]
    pub interface: Option<String>,

    /// Stop a live `--udp` feed after this many seconds (only with `--udp`).
    #[arg(long, value_name = "SECS")]
    pub duration: Option<u64>,

    #[command(flatten)]
    pub decode: DecodeOpts,

    #[command(flatten)]
    pub pcap: PcapOpts,

    /// Decode depth.
    #[arg(long, value_enum, default_value_t = DecodeLevel::Semantic)]
    pub level: DecodeLevel,

    /// Output format.
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    pub format: OutputFormat,

    /// Emit only this range of records, e.g. `50`, `0..100`, `10..`. A finite
    /// upper bound stops the walk early and marks the summary `partial`.
    #[arg(long)]
    pub records: Option<RecordRange>,

    /// Project only these items from semantically-decoded records (repeatable),
    /// by token, e.g. `--item I010`. Requires `--level semantic`.
    #[arg(long = "item", value_name = "TOKEN")]
    pub items: Vec<String>,

    /// Semantic level: include all selectors, not just metadata-backed fields.
    #[arg(long)]
    pub all_fields: bool,

    /// Aggregate records into a statistics table (e.g. unique data sources)
    /// instead of decoding them. Groups by `--by`; ignores the per-record flags
    /// (`--level`, `--records`, `--item`).
    #[arg(long)]
    pub stats: bool,

    /// `--stats` grouping dimension.
    #[arg(long, value_enum, default_value_t = StatsBy::Source)]
    pub by: StatsBy,
}

impl DecodeCommand {
    /// Display string for the input path (empty for a live `--udp` feed, which
    /// has no path).
    pub fn path_label(&self) -> String {
        self.path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default()
    }
}

#[derive(Debug, Args)]
pub struct MetaCommand {
    /// Category token, e.g. `cat048`.
    pub category: String,
}

#[derive(Debug, Args)]
pub struct RewriteCommand {
    /// Path to the ASTERIX capture (raw blocks or a pcap/pcapng file).
    pub path: PathBuf,

    #[command(flatten)]
    pub decode: DecodeOpts,

    #[command(flatten)]
    pub pcap: PcapOpts,

    /// New SAC for the Data Source Identifier (FRN 1).
    #[arg(long)]
    pub set_sac: Option<u8>,

    /// New SIC for the Data Source Identifier (FRN 1).
    #[arg(long)]
    pub set_sic: Option<u8>,

    /// Output file to write the rewritten capture to.
    #[arg(long)]
    pub out: PathBuf,
}

#[derive(Debug, Args)]
pub struct ValidateCommand {
    /// Path to the ASTERIX capture (raw blocks or a pcap/pcapng file).
    pub path: PathBuf,

    #[command(flatten)]
    pub decode: DecodeOpts,

    #[command(flatten)]
    pub pcap: PcapOpts,
}

#[derive(Debug, Args)]
pub struct ExtractCommand {
    /// Path to the pcap/pcapng capture (a raw ASTERIX file is copied through).
    pub path: PathBuf,

    #[command(flatten)]
    pub pcap: PcapOpts,

    /// Output file for the de-encapsulated raw ASTERIX block stream.
    #[arg(long)]
    pub out: PathBuf,
}
