//! Non-TUI `validate` command: structurally decode every block and report a
//! pass/fail summary. Exits non-zero if any block is malformed or fails decode.

use std::collections::BTreeMap;

use crate::asterix::{self, CodecCache, Frames, StopReason};
use crate::cli::ValidateCommand;
use crate::error::CliResult;
use crate::source;

pub fn run(cmd: ValidateCommand) -> CliResult<()> {
    let bytes = source::read_file(&cmd.path)?;
    let fixed = asterix::resolve_fixed_codec(&cmd.decode)?;
    let mut cache = CodecCache::new();

    // Per category: (records, blocks_ok, blocks_err).
    let mut per_cat: BTreeMap<u8, (u64, u64, u64)> = BTreeMap::new();
    let mut records = 0u64;
    let mut blocks_ok = 0u64;
    let mut blocks_err = 0u64;
    let mut first_errors: Vec<String> = Vec::new();

    let mut frames = Frames::new(&bytes);
    for (idx, frame) in frames.by_ref().enumerate() {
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
                        first_errors.push(format!("  blk#{idx} CAT{:03}: {err}", frame.category));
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
    }

    let tail = match frames.stop_reason() {
        StopReason::Complete => None,
        StopReason::IncompleteTail { remaining } => {
            Some(format!("{remaining} trailing bytes (incomplete block)"))
        }
        StopReason::Malformed { offset, declared } => Some(format!(
            "malformed block at offset {offset} (declared length {declared})"
        )),
    };

    println!("file:    {} ({} bytes)", cmd.path.display(), bytes.len());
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
    if let Some(tail) = &tail {
        println!("warning: {tail}");
    }

    let ok = blocks_err == 0 && tail.is_none();
    println!("\n{}", if ok { "VALID" } else { "INVALID" });
    if !ok {
        std::process::exit(1);
    }
    Ok(())
}
