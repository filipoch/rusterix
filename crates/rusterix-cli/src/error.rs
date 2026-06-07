//! Error type for the CLI.

use std::path::PathBuf;

/// Process exit code for a successful run.
pub const EXIT_OK: i32 = 0;
/// Process exit code for an operational error (bad arguments, missing file,
/// write failure) — surfaced via a returned [`CliError`].
pub const EXIT_ERROR: i32 = 1;
/// Process exit code for a finite input that decoded but contained bad data
/// (a decode failure or a malformed/truncated stream), as opposed to an
/// operational error.
pub const EXIT_BAD_INPUT: i32 = 2;

/// Top-level CLI error.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error("failed to read `{path}`: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to bind codec: {0}")]
    Bind(#[from] rusterix::error::BindError),

    #[error("failed to decode: {0}")]
    Decode(#[from] rusterix::error::DecodeError),

    #[error("pcap parse error: {0}")]
    Pcap(#[from] pcap_file::PcapError),

    #[error("{0}")]
    Other(String),
}

pub type CliResult<T> = Result<T, CliError>;
