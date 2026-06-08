//! Non-TUI `rewrite` command: set the SAC/SIC (FRN 1, Data Source Identifier)
//! on every record and write the re-encoded capture out.
//!
//! Generic across categories via the untyped raw path: FRN 1 is the Data Source
//! Identifier (SAC, SIC) in the common categories. Requires a single fixed
//! category / binding (`--cat auto` has no single codec to re-encode with).
//!
//! pcap/pcapng input is auto-detected and de-encapsulated; each packet's payload
//! is re-encoded independently and the outputs are concatenated into one raw
//! ASTERIX stream.

use rusterix::untyped::Codec;

use crate::asterix::{self, FRN_DATA_SOURCE_ID};
use crate::cli::RewriteCommand;
use crate::error::{CliError, CliResult, EXIT_BAD_INPUT, EXIT_OK};
use crate::source;

pub fn run(cmd: RewriteCommand) -> CliResult<i32> {
    if cmd.set_sac.is_none() && cmd.set_sic.is_none() {
        return Err(CliError::Usage(
            "nothing to do: pass --set-sac and/or --set-sic".into(),
        ));
    }

    let codec = asterix::resolve_fixed_codec(&cmd.decode)?.ok_or_else(|| {
        CliError::Usage("rewrite requires a fixed `--cat <n>` or `--binding`".into())
    })?;

    let (input, pcap_stats) = source::read_blocks(&cmd.path, cmd.pcap.udp_port)?;

    // One buffer for a raw file; one per packet for a capture. Re-encode each
    // independently and concatenate, so a capture round-trips to a raw stream.
    let mut out = Vec::new();
    let mut changed = 0u64;
    let mut total = 0u64;
    for buffer in input.block_buffers() {
        let (bytes, c, t) = rewrite_buffer(&codec, buffer, cmd.set_sac, cmd.set_sic)?;
        out.extend_from_slice(&bytes);
        changed += c;
        total += t;
    }

    std::fs::write(&cmd.out, &out).map_err(|source| CliError::Io {
        path: cmd.out.clone(),
        source,
    })?;

    let in_len = std::fs::metadata(&cmd.path).map(|m| m.len()).unwrap_or(0);
    println!("input:   {} ({in_len} bytes)", cmd.path.display());
    if let Some(stats) = &pcap_stats {
        println!("pcap:    {}", stats.summary());
    }
    println!("binding: {}", codec.binding());
    println!(
        "rewrote: {changed}/{total} records (SAC={:?}, SIC={:?})",
        cmd.set_sac, cmd.set_sic,
    );
    println!("output:  {} ({} bytes)", cmd.out.display(), out.len());

    let truncated = pcap_stats.is_some_and(|s| s.truncated);
    if truncated {
        eprintln!(
            "warning: {}; rewrote salvaged prefix",
            crate::pcap::TRUNCATED_WARNING
        );
    }
    Ok(if truncated { EXIT_BAD_INPUT } else { EXIT_OK })
}

/// Re-encodes one ASTERIX block buffer with the SAC/SIC override applied.
/// Returns the re-encoded bytes plus `(records_changed, records_total)`.
fn rewrite_buffer(
    codec: &Codec,
    bytes: &[u8],
    set_sac: Option<u8>,
    set_sic: Option<u8>,
) -> CliResult<(Vec<u8>, u64, u64)> {
    let mut stream = codec.decode_stream(bytes)?;

    let mut changed = 0u64;
    for record in stream.records_mut() {
        let Some(current) = record.raw_item(FRN_DATA_SOURCE_ID) else {
            continue; // record has no Data Source Identifier
        };
        if current.len() < 2 {
            continue;
        }
        let sac = set_sac.unwrap_or(current[0]);
        let sic = set_sic.unwrap_or(current[1]);
        record
            .set_item_raw(FRN_DATA_SOURCE_ID, [sac, sic])
            .map_err(|e| CliError::Encode(format!("failed to set SAC/SIC: {e}")))?;
        changed += 1;
    }

    let total = stream.record_count() as u64;
    let out = codec
        .encode_stream(&stream)
        .map_err(|e| CliError::Encode(format!("failed to re-encode: {e}")))?;
    Ok((out, changed, total))
}
