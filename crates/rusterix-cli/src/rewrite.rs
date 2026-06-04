//! Non-TUI `rewrite` command: set the SAC/SIC (FRN 1, Data Source Identifier)
//! on every record and write the re-encoded capture out.
//!
//! Generic across categories via the untyped raw path: FRN 1 is the Data Source
//! Identifier (SAC, SIC) in the common categories. Requires a single fixed
//! category / binding (`--cat auto` has no single codec to re-encode with).

use crate::asterix;
use crate::cli::RewriteCommand;
use crate::error::{CliError, CliResult};
use crate::source;

/// FRN of the Data Source Identifier item in the common categories.
const FRN_DATA_SOURCE_ID: u16 = 1;

pub fn run(cmd: RewriteCommand) -> CliResult<()> {
    if cmd.set_sac.is_none() && cmd.set_sic.is_none() {
        return Err(CliError::Other(
            "nothing to do: pass --set-sac and/or --set-sic".into(),
        ));
    }

    let codec = asterix::resolve_fixed_codec(&cmd.decode)?.ok_or_else(|| {
        CliError::Other("rewrite requires a fixed `--cat <n>` or `--binding`".into())
    })?;

    let bytes = source::read_file(&cmd.path)?;
    let mut stream = codec.decode_stream(&bytes)?;

    let mut changed = 0u64;
    for record in stream.records_mut() {
        let Some(current) = record.raw_item(FRN_DATA_SOURCE_ID) else {
            continue; // record has no Data Source Identifier
        };
        if current.len() < 2 {
            continue;
        }
        let sac = cmd.set_sac.unwrap_or(current[0]);
        let sic = cmd.set_sic.unwrap_or(current[1]);
        record
            .set_item_raw(FRN_DATA_SOURCE_ID, [sac, sic])
            .map_err(|e| CliError::Other(format!("failed to set SAC/SIC: {e}")))?;
        changed += 1;
    }

    let out = codec
        .encode_stream(&stream)
        .map_err(|e| CliError::Other(format!("failed to re-encode: {e}")))?;
    std::fs::write(&cmd.out, &out).map_err(|source| CliError::Io {
        path: cmd.out.clone(),
        source,
    })?;

    println!("input:   {} ({} bytes)", cmd.path.display(), bytes.len());
    println!("binding: {}", codec.binding());
    println!(
        "rewrote: {changed}/{} records (SAC={:?}, SIC={:?})",
        stream.record_count(),
        cmd.set_sac,
        cmd.set_sic,
    );
    println!("output:  {} ({} bytes)", cmd.out.display(), out.len());
    Ok(())
}
