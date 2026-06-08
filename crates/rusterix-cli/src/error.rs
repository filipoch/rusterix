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

    /// Invalid arguments, unsupported flag combinations, or unparseable user
    /// input (a user error, not an operational failure).
    #[error("{0}")]
    Usage(String),

    /// A UDP socket operation (bind, multicast join, set option) failed.
    #[error("{context}: {source}")]
    Network {
        context: String,
        #[source]
        source: std::io::Error,
    },

    /// A metadata-registry operation (load, resolve, lookup) failed.
    #[error("{0}")]
    Meta(String),

    /// Re-encoding a record or stream failed.
    #[error("{0}")]
    Encode(String),

    /// The interactive terminal could not be driven.
    #[error("terminal error: {0}")]
    Terminal(#[source] std::io::Error),

    /// Writing command output (to stdout) failed.
    #[error("write error: {0}")]
    Write(#[source] std::io::Error),

    /// A miscellaneous contextual failure that doesn't fit a specific category.
    #[error("{0}")]
    Other(String),
}

impl CliError {
    /// Builds a [`CliError::Network`] from an operation context and its OS error.
    pub fn network(context: impl Into<String>, source: std::io::Error) -> Self {
        CliError::Network {
            context: context.into(),
            source,
        }
    }
}

pub type CliResult<T> = Result<T, CliError>;
