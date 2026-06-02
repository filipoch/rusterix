//! Error type for the CLI.

use std::path::PathBuf;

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

    #[error("{0} is not implemented yet")]
    NotImplemented(&'static str),

    #[error("{0}")]
    Other(String),
}

pub type CliResult<T> = Result<T, CliError>;
