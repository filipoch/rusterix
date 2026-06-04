//! Command-line surface for the `rusterix` binary.
//!
//! The TUI-first commands (`file`, `udp`) launch the interactive inspector by
//! default. The remaining commands (`decode`, and the deferred `meta`,
//! `rewrite`, `validate`) are non-TUI utilities.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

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
    /// Inspect category metadata (deferred).
    Meta(MetaCommand),
    /// Rewrite fields in a capture (deferred).
    Rewrite(RewriteCommand),
    /// Validate a capture (deferred).
    Validate(ValidateCommand),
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

#[derive(Debug, Args)]
pub struct FileCommand {
    /// Path to the ASTERIX capture.
    pub path: PathBuf,

    #[command(flatten)]
    pub decode: DecodeOpts,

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

#[derive(Debug, Args)]
pub struct DecodeCommand {
    /// Path to the ASTERIX capture.
    pub path: PathBuf,

    #[command(flatten)]
    pub decode: DecodeOpts,

    /// Stop after this many records.
    #[arg(long)]
    pub max_records: Option<usize>,
}

#[derive(Debug, Args)]
pub struct MetaCommand {
    /// Category token, e.g. `cat048`.
    pub category: String,
}

#[derive(Debug, Args)]
pub struct RewriteCommand {
    /// Path to the ASTERIX capture.
    pub path: PathBuf,

    #[command(flatten)]
    pub decode: DecodeOpts,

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
    /// Path to the ASTERIX capture.
    pub path: PathBuf,

    #[command(flatten)]
    pub decode: DecodeOpts,
}
