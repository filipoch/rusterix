//! Input sources. For now: finite file reads. Live UDP arrives in a later
//! milestone.

use std::path::Path;

use crate::error::CliError;

/// Reads all bytes from a path, mapping I/O errors to [`CliError::Io`].
pub fn read_file(path: &Path) -> Result<Vec<u8>, CliError> {
    std::fs::read(path).map_err(|source| CliError::Io {
        path: path.to_path_buf(),
        source,
    })
}
