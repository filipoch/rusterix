//! Non-TUI `decode` command: decode a file and print a block/record/item
//! summary. This validates the binding and decode flow before the TUI.

use std::collections::BTreeMap;

use rusterix::untyped::Codec;

use crate::asterix::{self, CodecCache, Frames, StopReason};
use crate::cli::DecodeCommand;
use crate::error::CliResult;
use crate::source;

pub fn run(cmd: DecodeCommand) -> CliResult<()> {
    let bytes = source::read_file(&cmd.path)?;
    println!("file:    {} ({} bytes)", cmd.path.display(), bytes.len());

    match asterix::resolve_fixed_codec(&cmd.decode)? {
        Some(codec) => run_fixed(&codec, &bytes, &cmd),
        None => run_auto(&bytes, &cmd),
    }
}

/// Fixed category / explicit binding: `decode_stream` walks every block.
fn run_fixed(codec: &Codec, bytes: &[u8], cmd: &DecodeCommand) -> CliResult<()> {
    let stream = codec.decode_stream(bytes)?;

    println!("binding: {}", codec.binding());
    let trailing = bytes.len().saturating_sub(stream.consumed());
    println!(
        "blocks:  {}, records: {}, consumed: {} bytes{}",
        stream.block_count(),
        stream.record_count(),
        stream.consumed(),
        trailing_note(trailing),
    );

    let limit = cmd.max_records.unwrap_or(usize::MAX);
    println!();
    for (idx, record) in stream.records().iter().take(limit).enumerate() {
        let items: Vec<String> = record
            .present_items()
            .map(|(frn, raw)| format!("{frn}:{}B", raw.len()))
            .collect();
        println!(
            "  #{idx:<6} cat={:<3} items={:<2} [{}]",
            record.category(),
            items.len(),
            items.join(" "),
        );
    }
    if stream.record_count() > limit {
        println!(
            "  … {} more records (raise --max-records)",
            stream.record_count() - limit
        );
    }

    Ok(())
}

/// `--cat auto`: split blocks, resolve a codec per category from byte 0, and
/// decode each block with the matching codec.
fn run_auto(bytes: &[u8], cmd: &DecodeCommand) -> CliResult<()> {
    println!("binding: auto (per-block from byte 0)");

    let mut cache = CodecCache::new();
    let mut per_cat: BTreeMap<u8, (u64, u64)> = BTreeMap::new(); // cat -> (records, errors)
    let mut frames = Frames::new(bytes);
    let limit = cmd.max_records.unwrap_or(usize::MAX);
    let mut printed = 0usize;
    let mut total_records = 0u64;
    let mut printed_lines = Vec::new();

    for (block_idx, frame) in frames.by_ref().enumerate() {
        let entry = per_cat.entry(frame.category).or_insert((0, 0));
        let Some(codec) = cache.get(frame.category) else {
            entry.1 += 1;
            continue;
        };
        let view = match codec.decode_view_block(frame.bytes) {
            Ok(view) => view,
            Err(_) => {
                entry.1 += 1;
                continue;
            }
        };
        let record_count = view.record_count();
        entry.0 += record_count as u64;
        total_records += record_count as u64;

        for record_idx in 0..record_count {
            if printed >= limit {
                continue;
            }
            let item_count = view.record_item_count(record_idx).unwrap_or(0);
            let items: Vec<String> = (0..item_count)
                .filter_map(|pos| view.item_raw(record_idx, pos))
                .map(|(frn, raw)| format!("{frn}:{}B", raw.len()))
                .collect();
            printed_lines.push(format!(
                "  blk#{block_idx:<6} cat={:<3} items={:<2} [{}]",
                frame.category,
                items.len(),
                items.join(" "),
            ));
            printed += 1;
        }
    }

    let trailing = bytes.len().saturating_sub(frames.consumed());
    println!(
        "records: {total_records}, consumed: {} bytes{}",
        frames.consumed(),
        match frames.stop_reason() {
            StopReason::Complete => trailing_note(trailing),
            StopReason::IncompleteTail { remaining } =>
                format!(" ({remaining} trailing bytes, incomplete block)"),
            StopReason::Malformed { offset, declared } =>
                format!(" (malformed block at offset {offset}, declared length {declared})"),
        },
    );

    println!();
    println!("categories:");
    for (cat, (records, errors)) in &per_cat {
        println!("  CAT{cat:03}: records={records} errors={errors}");
    }

    println!();
    for line in &printed_lines {
        println!("{line}");
    }
    if total_records > printed as u64 {
        println!(
            "  … {} more records (raise --max-records)",
            total_records - printed as u64
        );
    }

    Ok(())
}

fn trailing_note(trailing: usize) -> String {
    if trailing > 0 {
        format!(" ({trailing} trailing bytes ignored)")
    } else {
        String::new()
    }
}
