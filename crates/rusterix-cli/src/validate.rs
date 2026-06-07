//! Non-TUI `validate` command: structurally decode every block and report a
//! pass/fail summary. Exits non-zero if any block is malformed or fails decode.
//!
//! Capture files (pcap/pcapng) are auto-detected and de-encapsulated into
//! per-packet datagrams, each framed independently (like the live UDP path).

use std::collections::BTreeMap;

use crate::asterix::{self, CodecCache, Frames};
use crate::cli::ValidateCommand;
use crate::error::{CliResult, EXIT_BAD_INPUT, EXIT_OK};
use crate::source::{self, Input};

pub fn run(cmd: ValidateCommand) -> CliResult<i32> {
    let (input, pcap_stats) = source::read_blocks(&cmd.path, cmd.pcap.udp_port)?;
    let byte_len = input.byte_len();
    let fixed = asterix::resolve_fixed_codec(&cmd.decode)?;
    let mut cache = CodecCache::new();

    // One buffer for a raw ASTERIX file; one per packet for a capture. Each is
    // framed independently so a snaplen-truncated packet tail is contained.
    let datagrams: Vec<&[u8]> = match &input {
        Input::File(bytes) => vec![bytes.as_slice()],
        Input::Datagrams(packets) => packets.iter().map(Vec::as_slice).collect(),
        Input::Live(_) => unreachable!("validate never builds a live input"),
    };

    // Per category: (records, blocks_ok, blocks_err).
    let mut per_cat: BTreeMap<u8, (u64, u64, u64)> = BTreeMap::new();
    let mut records = 0u64;
    let mut blocks_ok = 0u64;
    let mut blocks_err = 0u64;
    let mut first_errors: Vec<String> = Vec::new();
    let mut idx = 0usize;
    let mut malformed_datagrams = 0u64;
    let mut tail_warning: Option<String> = None;

    for datagram in &datagrams {
        let mut frames = Frames::new(datagram);
        for frame in frames.by_ref() {
            let entry = per_cat.entry(frame.category).or_default();
            let codec = match &fixed {
                Some(codec) => Some(codec),
                None => cache.get(frame.category).as_ref(),
            };
            match codec {
                Some(codec) => match codec.decode_view_block(frame.bytes) {
                    Ok(view) => {
                        let n = view.record_count() as u64;
                        records += n;
                        entry.0 += n;
                        entry.1 += 1;
                        blocks_ok += 1;
                    }
                    Err(err) => {
                        entry.2 += 1;
                        blocks_err += 1;
                        if first_errors.len() < 20 {
                            first_errors
                                .push(format!("  blk#{idx} CAT{:03}: {err}", frame.category));
                        }
                    }
                },
                None => {
                    entry.2 += 1;
                    blocks_err += 1;
                    if first_errors.len() < 20 {
                        first_errors.push(format!(
                            "  blk#{idx} CAT{:03}: no codec for category",
                            frame.category
                        ));
                    }
                }
            }
            idx += 1;
        }
        if let Some(warning) = frames.stop_reason().warning() {
            malformed_datagrams += 1;
            tail_warning.get_or_insert(warning);
        }
    }

    println!("file:    {} ({} bytes)", cmd.path.display(), byte_len);
    if let Some(stats) = pcap_stats {
        println!("pcap:    {}", stats.summary());
    }
    println!(
        "blocks:  {} ok, {} failed | records: {}",
        blocks_ok, blocks_err, records
    );
    println!("categories:");
    for (cat, (recs, ok, err)) in &per_cat {
        println!("  CAT{cat:03}: {recs} records, {ok} blocks ok, {err} failed");
    }
    if !first_errors.is_empty() {
        println!("errors (first {}):", first_errors.len());
        for line in &first_errors {
            println!("{line}");
        }
    }
    if let Some(tail) = &tail_warning {
        // For a capture, multiple packets may be malformed; show one example.
        if malformed_datagrams > 1 {
            println!("warning: {malformed_datagrams} datagrams had framing issues, e.g. {tail}");
        } else {
            println!("warning: {tail}");
        }
    }

    let pcap_truncated = pcap_stats.is_some_and(|s| s.truncated);
    let ok = blocks_err == 0 && malformed_datagrams == 0 && !pcap_truncated;
    println!("\n{}", if ok { "VALID" } else { "INVALID" });
    Ok(if ok { EXIT_OK } else { EXIT_BAD_INPUT })
}
