//! Non-TUI `extract` command: de-encapsulate a pcap/pcapng capture into a raw
//! ASTERIX block stream and write it out.
//!
//! Captures are auto-detected; a raw ASTERIX file is copied through unchanged.
//! A truncated/corrupt capture writes the salvaged prefix, warns, and exits with
//! the bad-input status.

use crate::cli::ExtractCommand;
use crate::error::{CliError, CliResult, EXIT_BAD_INPUT, EXIT_OK};
use crate::source;

pub fn run(cmd: ExtractCommand) -> CliResult<i32> {
    let (input, pcap_stats) = source::read_blocks(&cmd.path, cmd.pcap.udp_port)?;

    // Concatenate the per-packet payloads (or the raw file) into one block
    // stream. Each datagram is already one-or-more complete ASTERIX blocks, so
    // the concatenation is a valid raw stream.
    let mut out = Vec::with_capacity(input.byte_len());
    for buffer in input.block_buffers() {
        out.extend_from_slice(buffer);
    }

    std::fs::write(&cmd.out, &out).map_err(|source| CliError::Io {
        path: cmd.out.clone(),
        source,
    })?;

    let in_len = std::fs::metadata(&cmd.path).map(|m| m.len()).unwrap_or(0);
    println!("input:   {} ({in_len} bytes)", cmd.path.display());
    match &pcap_stats {
        Some(stats) => println!("pcap:    {}", stats.summary()),
        None => println!("pcap:    none (input is already raw ASTERIX)"),
    }
    println!("output:  {} ({} bytes)", cmd.out.display(), out.len());

    let truncated = pcap_stats.is_some_and(|s| s.truncated);
    if truncated {
        eprintln!(
            "warning: {}; wrote salvaged prefix",
            crate::pcap::TRUNCATED_WARNING
        );
    }
    Ok(if truncated { EXIT_BAD_INPUT } else { EXIT_OK })
}
