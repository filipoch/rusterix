//! Non-TUI `decode` command.
//!
//! Walks every framed block once and emits per-record output at one of three
//! depths ([`DecodeLevel`]) in one of three formats ([`OutputFormat`]):
//!
//! * `counts` — per-category tallies only (no per-record output);
//! * `structural` — `FRN:length` item presence (the cheap view, no field engine);
//! * `semantic` — fully decoded, labelled fields via the metadata engine.
//!
//! The frame walk, codec/printer resolution, record-range filtering and summary
//! accumulation are shared; only the [`Emitter`] differs per format. A binding
//! with no metadata (or a block the field engine rejects) transparently falls
//! back to the structural view for that block, so `decode` never hard-fails on
//! an exotic category.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::{self, BufWriter, Write};
use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use rusterix::binding::Binding;
use rusterix::meta::{MetaRegistry, SemanticRecord, SemanticRecordPrinter};
use rusterix::untyped::Codec;

use crate::asterix::{self, BlockHandler, CodecCache, StopReason};
use crate::cli::{DecodeCommand, DecodeLevel, OutputFormat};
use crate::error::{CliError, CliResult, EXIT_BAD_INPUT, EXIT_OK};
use crate::pcap;
use crate::source::{self, Input};

pub fn run(cmd: DecodeCommand) -> CliResult<i32> {
    // `--duration`/`--interface` only mean anything for a live `--udp` feed;
    // reject them with a file input rather than silently ignoring them.
    if cmd.udp.is_none() {
        if cmd.duration.is_some() {
            return Err(CliError::Other(
                "`--duration` only applies to a live `--udp` feed".into(),
            ));
        }
        if cmd.interface.is_some() {
            return Err(CliError::Other(
                "`--interface` only applies to a live `--udp` feed".into(),
            ));
        }
    }

    // `--item` is a metadata-backed projection by item token, so it only applies
    // to the semantic level (the structural/counts views have only raw FRNs).
    if !cmd.items.is_empty() && !cmd.stats && cmd.level != DecodeLevel::Semantic {
        return Err(CliError::Other(
            "`--item` requires `--level semantic`".into(),
        ));
    }

    let (input, pcap_stats) = resolve_input(&cmd)?;
    let fixed = asterix::resolve_fixed_codec(&cmd.decode)?;
    let mode = fixed
        .as_ref()
        .map(|c| c.binding().to_string())
        .unwrap_or_else(|| "auto".to_string());

    // `--stats` is a whole-stream aggregate, not a per-record dump.
    if cmd.stats {
        let bad_input = crate::stats::run(&cmd, input, fixed, pcap_stats)?;
        return Ok(exit_code(bad_input));
    }

    // The single JSON document buffers every block, so it needs a finite input.
    if input.is_live() && cmd.format == OutputFormat::Json {
        return Err(CliError::Other(
            "`--format json` needs a finite input; use `--format ndjson` for a live feed".into(),
        ));
    }

    // Building the metadata engine can fail (a `CliError`); do it here so the
    // emit path only deals with I/O errors.
    let mut sem = if cmd.level == DecodeLevel::Semantic {
        Some(SemanticCache::new(cmd.all_fields)?)
    } else {
        None
    };

    let emitter: Box<dyn Emitter> = match cmd.format {
        OutputFormat::Text => Box::new(TextEmitter::new(BufWriter::new(io::stdout().lock()))),
        OutputFormat::Json => Box::new(JsonEmitter::new(io::stdout().lock(), mode.clone())),
        OutputFormat::Ndjson => Box::new(NdjsonEmitter::new(BufWriter::new(io::stdout().lock()))),
    };

    let bad_input = match emit(&cmd, input, fixed, &mode, &mut sem, emitter, pcap_stats) {
        Ok(bad_input) => bad_input,
        // A closed downstream pipe (`… | head`) is a normal, clean stop.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => false,
        Err(e) => return Err(CliError::Other(format!("write error: {e}"))),
    };
    Ok(exit_code(bad_input))
}

/// Maps a "bad input" flag to the process exit code.
fn exit_code(bad_input: bool) -> i32 {
    if bad_input { EXIT_BAD_INPUT } else { EXIT_OK }
}

/// Resolves the input: a file buffer (or pcap-extracted datagrams), or a live
/// UDP feed with a Ctrl-C stop flag installed so the final summary is flushed on
/// exit. The second tuple element carries pcap extraction stats when the file
/// was a capture.
pub fn resolve_input(cmd: &DecodeCommand) -> CliResult<(Input, Option<pcap::Stats>)> {
    if let Some(addr) = &cmd.udp {
        let socket = source::bind_udp(addr, cmd.interface.as_deref().unwrap_or("0.0.0.0"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        // Ctrl-C flips the flag; the read loop notices within one timeout tick.
        // (The handler can only be set once per process; ignore a later error.)
        let _ = ctrlc::set_handler(move || flag.store(true, Ordering::SeqCst));
        Ok((
            Input::Live(source::Live {
                socket,
                stop,
                addr: addr.clone(),
            }),
            None,
        ))
    } else {
        let path = cmd
            .path
            .as_ref()
            .expect("clap requires a path unless --udp");
        source::read_blocks(path, cmd.pcap.udp_port)
    }
}

/// Drives `input` through an [`EmitHandler`] into `emitter`. Returns whether the
/// (finite, fully-walked) input hit bad data — used for the exit code.
fn emit(
    cmd: &DecodeCommand,
    input: Input,
    fixed: Option<Codec>,
    mode: &str,
    sem: &mut Option<SemanticCache>,
    mut emitter: Box<dyn Emitter>,
    pcap_stats: Option<pcap::Stats>,
) -> io::Result<bool> {
    let path_label = || {
        cmd.path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default()
    };
    let (source_label, header) = match &input {
        Input::File(bytes) => {
            let label = path_label();
            let header = format!("file: {label} ({} bytes)  mode: {mode}", bytes.len());
            (label, header)
        }
        Input::Datagrams(datagrams) => {
            let label = path_label();
            let bytes: usize = datagrams.iter().map(Vec::len).sum();
            let pcap_note = pcap_stats
                .map(|s| format!("  pcap: {}", s.summary()))
                .unwrap_or_default();
            let header = format!("file: {label} ({bytes} bytes)  mode: {mode}{pcap_note}");
            (label, header)
        }
        Input::Live(live) => {
            let label = format!("udp {}", live.addr);
            let header = format!("source: {label}  mode: {mode}");
            (label, header)
        }
    };
    emitter.begin(&header)?;

    let mut summary = Summary::new(input.byte_len());

    // Run the driver in a scope so the handler's borrows of `summary`/`emitter`
    // release before we finalize and finish.
    let io_err;
    let outcome = {
        let mut handler = EmitHandler {
            level: cmd.level,
            range: cmd.records,
            filter: ItemFilter::new(&cmd.items),
            fixed: &fixed,
            sem,
            cache: CodecCache::new(),
            emitter: emitter.as_mut(),
            summary: &mut summary,
            global_idx: 0,
            block_idx: 0,
            io_err: None,
        };
        let outcome = source::drive(&input, cmd.duration.map(Duration::from_secs), &mut handler);
        io_err = handler.io_err.take();
        outcome
    };
    if let Some(e) = io_err {
        return Err(e);
    }

    summary.finalize(outcome.consumed, outcome.stop);
    summary.datagram_errors = outcome.datagram_errors;
    summary.pcap = pcap_stats;
    if input.is_live() {
        summary.file_len = outcome.consumed;
    }
    // A live feed or an early-stopped (`--records`) walk makes no all-clean
    // claim about the ASTERIX stream. A truncated/corrupt capture container is a
    // definite input error known at extraction time, so it counts even for a
    // partial walk (but never for a live feed).
    let pcap_truncated = pcap_stats.is_some_and(|s| s.truncated);
    let bad_input =
        !input.is_live() && (pcap_truncated || (!summary.partial && summary.had_bad_input()));
    emitter.finish(&source_label, &summary)?;
    Ok(bad_input)
}

/// Per-block processing for the per-record decode path, shared by the file and
/// live drivers.
struct EmitHandler<'a> {
    level: DecodeLevel,
    range: Option<crate::cli::RecordRange>,
    filter: ItemFilter,
    fixed: &'a Option<Codec>,
    sem: &'a mut Option<SemanticCache>,
    cache: CodecCache,
    emitter: &'a mut dyn Emitter,
    summary: &'a mut Summary,
    global_idx: u64,
    block_idx: u64,
    /// First write error, captured so the driver can stop and the caller surface it.
    io_err: Option<io::Error>,
}

impl BlockHandler for EmitHandler<'_> {
    fn on_block(&mut self, category: u8, bytes: &[u8]) -> ControlFlow<()> {
        let block_idx = self.block_idx;
        self.block_idx += 1;

        let codec: Option<&Codec> = match self.fixed {
            Some(codec) => Some(codec),
            None => self.cache.get(category).as_ref(),
        };
        let Some(codec) = codec else {
            // No codec for this category (e.g. an unknown CAT in `--cat auto`):
            // tolerated, not treated as bad input.
            self.summary.block_unsupported(category);
            return ControlFlow::Continue(());
        };
        // The cheap structural view drives the record count (for the summary)
        // and serves the structural level / the semantic fallback.
        let view = match codec.decode_view_block(bytes) {
            Ok(view) => view,
            Err(_) => {
                // A supported category that failed to decode: corrupt input.
                self.summary.block_decode_failed(category);
                return ControlFlow::Continue(());
            }
        };
        let count = view.record_count() as u64;
        self.summary.block_ok(category, count);

        let base = self.global_idx;
        self.global_idx += count;

        if self.level == DecodeLevel::Counts {
            return ControlFlow::Continue(());
        }

        // Emit the in-range records of blocks the range touches.
        if self.range.is_none_or(|r| r.intersects(base, count)) {
            let binding = codec.binding().to_string();
            let semantic_block = if self.level == DecodeLevel::Semantic {
                self.sem
                    .as_mut()
                    .and_then(|cache| cache.printer(codec.binding()))
                    .and_then(|printer| printer.decode_block(codec.decoder(), bytes, None).ok())
            } else {
                None
            };

            for record_idx in 0..count {
                let global = base + record_idx;
                if self.range.is_some_and(|r| !r.contains(global)) {
                    continue;
                }
                let ctx = RecordCtx {
                    global_idx: global,
                    block_idx,
                    record_idx,
                    category,
                    binding: &binding,
                };
                let result = match &semantic_block {
                    Some(block) => match block
                        .records()
                        .iter()
                        .find(|r| r.record_idx as u64 == record_idx)
                    {
                        Some(record) => {
                            let projected = project(record, &self.filter);
                            self.emitter.semantic_record(&ctx, projected.as_ref())
                        }
                        None => Ok(()),
                    },
                    // Structural fallback (or `--level structural`). An `--item`
                    // filter is token-based and can't apply to a raw FRN view, so
                    // honor it by emitting nothing rather than dumping every item.
                    None if !self.filter.is_empty() => Ok(()),
                    None => {
                        let items = structural_items(&view, record_idx as usize);
                        self.emitter.structural_record(&ctx, &items)
                    }
                };
                if let Err(e) = result {
                    self.io_err = Some(e);
                    return ControlFlow::Break(());
                }
            }
        }

        // Stop once every remaining record is past the range's upper bound, so
        // `--records 2` on a huge file (or a live feed) ends promptly.
        if self
            .range
            .and_then(|r| r.end)
            .is_some_and(|end| self.global_idx >= end)
        {
            self.summary.partial = true;
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }
}

/// Collects one record's `(FRN, byte-length)` pairs from the structural view.
fn structural_items(
    view: &rusterix::decode::DecodedDataBlockView<'_, '_>,
    record_idx: usize,
) -> Vec<(u16, usize)> {
    let item_count = view.record_item_count(record_idx).unwrap_or(0);
    (0..item_count)
        .filter_map(|pos| view.item_raw(record_idx, pos))
        .map(|(frn, raw)| (frn, raw.len()))
        .collect()
}

/// Restricts a record to the `--item` token set, cloning only when filtering.
fn project<'a>(record: &'a SemanticRecord, filter: &ItemFilter) -> Cow<'a, SemanticRecord> {
    if filter.is_empty() {
        return Cow::Borrowed(record);
    }
    let items = record
        .items
        .iter()
        .filter(|(token, _)| filter.contains(token))
        .map(|(token, fields)| (token.clone(), fields.clone()))
        .collect();
    Cow::Owned(SemanticRecord {
        record_idx: record.record_idx,
        items,
    })
}

/// Case-insensitive set of `--item` tokens; empty means "all items".
struct ItemFilter(Vec<String>);

impl ItemFilter {
    fn new(items: &[String]) -> Self {
        Self(items.iter().map(|s| s.to_ascii_uppercase()).collect())
    }
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    fn contains(&self, token: &str) -> bool {
        self.0.contains(&token.to_ascii_uppercase())
    }
}

/// Lazily builds and caches one [`SemanticRecordPrinter`] per binding.
struct SemanticCache {
    meta: MetaRegistry,
    all_fields: bool,
    printers: BTreeMap<String, Option<SemanticRecordPrinter>>,
}

impl SemanticCache {
    fn new(all_fields: bool) -> CliResult<Self> {
        let meta = MetaRegistry::default_generated()
            .map_err(|e| CliError::Other(format!("failed to load metadata: {e}")))?;
        Ok(Self {
            meta,
            all_fields,
            printers: BTreeMap::new(),
        })
    }

    /// Returns the printer for `binding`, or `None` if it has no metadata.
    fn printer(&mut self, binding: Binding) -> Option<&SemanticRecordPrinter> {
        let key = binding.to_string();
        if !self.printers.contains_key(&key) {
            let built = build_printer(&self.meta, binding, self.all_fields);
            self.printers.insert(key.clone(), built);
        }
        self.printers.get(&key).and_then(Option::as_ref)
    }
}

fn build_printer(
    meta: &MetaRegistry,
    binding: Binding,
    all_fields: bool,
) -> Option<SemanticRecordPrinter> {
    let binding_ref = meta.resolve_binding(binding).ok()?;
    if all_fields {
        SemanticRecordPrinter::for_binding_all_fields(meta, binding_ref).ok()
    } else {
        SemanticRecordPrinter::for_binding(meta, binding_ref).ok()
    }
}

/// Per-record context handed to an [`Emitter`].
struct RecordCtx<'a> {
    /// Running record index across the whole stream (human-facing).
    global_idx: u64,
    /// Index of the containing block.
    block_idx: u64,
    /// Index of the record within its block.
    record_idx: u64,
    category: u8,
    binding: &'a str,
}

/// A sink for decoded records in one output format.
trait Emitter {
    /// Optional preamble (text prints the header line; others ignore it).
    fn begin(&mut self, header: &str) -> io::Result<()> {
        let _ = header;
        Ok(())
    }
    fn structural_record(&mut self, ctx: &RecordCtx<'_>, items: &[(u16, usize)]) -> io::Result<()>;
    fn semantic_record(&mut self, ctx: &RecordCtx<'_>, record: &SemanticRecord) -> io::Result<()>;
    fn finish(self: Box<Self>, source: &str, summary: &Summary) -> io::Result<()>;
}

// ---------------------------------------------------------------------------
// Text emitter
// ---------------------------------------------------------------------------

struct TextEmitter<W: Write> {
    out: W,
    last_block: Option<u64>,
}

impl<W: Write> TextEmitter<W> {
    fn new(out: W) -> Self {
        Self {
            out,
            last_block: None,
        }
    }

    /// Prints a `block N  <binding>` header when entering a new block.
    fn block_header(&mut self, ctx: &RecordCtx<'_>) -> io::Result<()> {
        if self.last_block != Some(ctx.block_idx) {
            if self.last_block.is_some() {
                writeln!(self.out)?;
            }
            writeln!(self.out, "block {}  {}", ctx.block_idx, ctx.binding)?;
            self.last_block = Some(ctx.block_idx);
        }
        Ok(())
    }
}

impl<W: Write> Emitter for TextEmitter<W> {
    fn begin(&mut self, header: &str) -> io::Result<()> {
        writeln!(self.out, "{header}")
    }

    fn structural_record(&mut self, ctx: &RecordCtx<'_>, items: &[(u16, usize)]) -> io::Result<()> {
        self.block_header(ctx)?;
        let list: Vec<String> = items
            .iter()
            .map(|(frn, len)| format!("{frn}:{len}B"))
            .collect();
        writeln!(
            self.out,
            "  #{:<6} items={:<2} [{}]",
            ctx.global_idx,
            items.len(),
            list.join(" "),
        )
    }

    fn semantic_record(&mut self, ctx: &RecordCtx<'_>, record: &SemanticRecord) -> io::Result<()> {
        self.block_header(ctx)?;
        let mut buf = String::new();
        record
            .render_text_to(&mut buf)
            .map_err(|_| io::Error::other("render failed"))?;
        self.out.write_all(buf.as_bytes())
    }

    fn finish(mut self: Box<Self>, _source: &str, summary: &Summary) -> io::Result<()> {
        write_text_summary(&mut self.out, summary)?;
        self.out.flush()
    }
}

// ---------------------------------------------------------------------------
// JSON emitter (one buffered document)
// ---------------------------------------------------------------------------

struct JsonBlockBuf {
    block: u64,
    category: u8,
    binding: String,
    records: Vec<Value>,
}

struct JsonEmitter<W: Write> {
    out: W,
    mode: String,
    blocks: Vec<Value>,
    cur: Option<JsonBlockBuf>,
}

impl<W: Write> JsonEmitter<W> {
    fn new(out: W, mode: String) -> Self {
        Self {
            out,
            mode,
            blocks: Vec::new(),
            cur: None,
        }
    }

    /// Returns the record buffer for `ctx`'s block, flushing the previous one
    /// when the block changes.
    fn records_for(&mut self, ctx: &RecordCtx<'_>) -> &mut Vec<Value> {
        let new_block = self.cur.as_ref().is_none_or(|b| b.block != ctx.block_idx);
        if new_block {
            if let Some(done) = self.cur.take() {
                self.blocks.push(block_to_json(done));
            }
            self.cur = Some(JsonBlockBuf {
                block: ctx.block_idx,
                category: ctx.category,
                binding: ctx.binding.to_string(),
                records: Vec::new(),
            });
        }
        &mut self.cur.as_mut().expect("just set").records
    }
}

fn block_to_json(b: JsonBlockBuf) -> Value {
    json!({
        "block": b.block,
        "category": b.category,
        "binding": b.binding,
        "records": b.records,
    })
}

impl<W: Write> Emitter for JsonEmitter<W> {
    fn structural_record(&mut self, ctx: &RecordCtx<'_>, items: &[(u16, usize)]) -> io::Result<()> {
        let record = json!({
            "record_idx": ctx.record_idx,
            "items": structural_items_json(items),
        });
        self.records_for(ctx).push(record);
        Ok(())
    }

    fn semantic_record(&mut self, ctx: &RecordCtx<'_>, record: &SemanticRecord) -> io::Result<()> {
        let value = record.json_value();
        self.records_for(ctx).push(value);
        Ok(())
    }

    fn finish(mut self: Box<Self>, source: &str, summary: &Summary) -> io::Result<()> {
        if let Some(done) = self.cur.take() {
            self.blocks.push(block_to_json(done));
        }
        let doc = json!({
            "file": source,
            "bytes": summary.file_len,
            "mode": self.mode,
            "consumed": summary.consumed,
            "trailing": summary.trailing(),
            "blocks": self.blocks,
            "summary": summary_json(summary),
        });
        let text = serde_json::to_string_pretty(&doc).map_err(io::Error::other)?;
        writeln!(self.out, "{text}")?;
        self.out.flush()
    }
}

// ---------------------------------------------------------------------------
// NDJSON emitter (one record per line; summary to stderr)
// ---------------------------------------------------------------------------

struct NdjsonEmitter<W: Write> {
    out: W,
}

impl<W: Write> NdjsonEmitter<W> {
    fn new(out: W) -> Self {
        Self { out }
    }
}

impl<W: Write> Emitter for NdjsonEmitter<W> {
    fn structural_record(&mut self, ctx: &RecordCtx<'_>, items: &[(u16, usize)]) -> io::Result<()> {
        let line = json!({
            "block": ctx.block_idx,
            "category": ctx.category,
            "binding": ctx.binding,
            "record_idx": ctx.record_idx,
            "items": structural_items_json(items),
        });
        writeln!(self.out, "{line}")
    }

    fn semantic_record(&mut self, ctx: &RecordCtx<'_>, record: &SemanticRecord) -> io::Result<()> {
        let value = record.json_value();
        let items = value.get("items").cloned().unwrap_or(Value::Null);
        let line = json!({
            "block": ctx.block_idx,
            "category": ctx.category,
            "binding": ctx.binding,
            "record_idx": ctx.record_idx,
            "items": items,
        });
        writeln!(self.out, "{line}")
    }

    fn finish(mut self: Box<Self>, _source: &str, summary: &Summary) -> io::Result<()> {
        self.out.flush()?;
        // Keep stdout a pure record stream; the summary goes to stderr.
        let mut err = io::stderr().lock();
        write_text_summary(&mut err, summary)?;
        err.flush()
    }
}

// ---------------------------------------------------------------------------
// Summary
// ---------------------------------------------------------------------------

#[derive(Default)]
struct CatTally {
    records: u64,
    blocks_ok: u64,
    blocks_err: u64,
}

struct Summary {
    file_len: usize,
    consumed: usize,
    stop: StopReason,
    blocks_ok: u64,
    blocks_err: u64,
    /// Blocks whose category had a codec but failed to decode (corrupt data) —
    /// the subset of `blocks_err` that signals bad input (vs. merely an
    /// unsupported category). Drives the non-zero exit code.
    decode_failures: u64,
    /// Datagrams whose framing did not end cleanly (live `--udp` only).
    datagram_errors: u64,
    records: u64,
    /// The walk stopped early at a `--records` upper bound, so the tallies cover
    /// only the prefix walked — not the whole stream.
    partial: bool,
    /// pcap/pcapng de-encapsulation stats, when the input was a capture. Carried
    /// here so every output format (not just the text header) can surface it —
    /// in particular a `truncated` capture that drives the non-zero exit code.
    pcap: Option<pcap::Stats>,
    per_cat: BTreeMap<u8, CatTally>,
}

impl Summary {
    fn new(file_len: usize) -> Self {
        Self {
            file_len,
            consumed: 0,
            stop: StopReason::Complete,
            blocks_ok: 0,
            blocks_err: 0,
            decode_failures: 0,
            datagram_errors: 0,
            records: 0,
            partial: false,
            pcap: None,
            per_cat: BTreeMap::new(),
        }
    }

    fn block_ok(&mut self, category: u8, records: u64) {
        self.blocks_ok += 1;
        self.records += records;
        let tally = self.per_cat.entry(category).or_default();
        tally.blocks_ok += 1;
        tally.records += records;
    }

    /// An unsupported category (no codec): counted for display but not treated
    /// as bad input, so `--cat auto` over unknown categories stays exit-zero.
    fn block_unsupported(&mut self, category: u8) {
        self.blocks_err += 1;
        self.per_cat.entry(category).or_default().blocks_err += 1;
    }

    /// A supported category whose block failed to decode (corrupt input).
    fn block_decode_failed(&mut self, category: u8) {
        self.decode_failures += 1;
        self.block_unsupported(category);
    }

    fn finalize(&mut self, consumed: usize, stop: StopReason) {
        self.consumed = consumed;
        self.stop = stop;
    }

    fn trailing(&self) -> usize {
        self.file_len.saturating_sub(self.consumed)
    }

    /// Whether a full (non-partial) file walk hit bad input — a decode failure,
    /// a stream that did not end on a clean block boundary, or (for a capture) a
    /// datagram whose ASTERIX payload did not frame cleanly. Used for the exit
    /// code; live feeds and partial (`--records`-truncated) walks never fail.
    fn had_bad_input(&self) -> bool {
        self.decode_failures > 0
            || self.datagram_errors > 0
            || !matches!(self.stop, StopReason::Complete)
    }
}

fn write_text_summary(out: &mut dyn Write, summary: &Summary) -> io::Result<()> {
    // Trailing bytes are only "ignored" on a clean stop; otherwise the stop
    // reason below explains the unconsumed tail.
    let note = match summary.stop {
        StopReason::Complete => trailing_note(summary.trailing()),
        _ => String::new(),
    };
    let prefix = if summary.partial { "partial " } else { "" };
    writeln!(out)?;
    writeln!(
        out,
        "{prefix}summary: {} blocks, {} records, {}/{} bytes{}",
        summary.blocks_ok,
        summary.records,
        summary.consumed,
        summary.file_len,
        if summary.partial {
            " (stopped at --records limit)".to_string()
        } else {
            note
        },
    )?;
    for (cat, tally) in &summary.per_cat {
        let failed = if tally.blocks_err > 0 {
            format!(" ({} failed)", tally.blocks_err)
        } else {
            String::new()
        };
        writeln!(
            out,
            "  CAT{cat:03}: {} records / {} blocks{failed}",
            tally.records, tally.blocks_ok,
        )?;
    }
    if summary.blocks_err > 0 {
        writeln!(
            out,
            "errors: {} blocks failed to decode",
            summary.blocks_err
        )?;
    }
    if summary.datagram_errors > 0 {
        writeln!(
            out,
            "warning: {} datagrams had malformed/trailing framing",
            summary.datagram_errors,
        )?;
    }
    if summary.pcap.is_some_and(|p| p.truncated) {
        writeln!(
            out,
            "warning: capture truncated (incomplete or corrupt pcap)"
        )?;
    }
    if let Some(warning) = summary.stop.warning() {
        writeln!(out, "warning: {warning}")?;
    }
    Ok(())
}

fn structural_items_json(items: &[(u16, usize)]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|(frn, len)| json!({ "frn": frn, "len": len }))
            .collect(),
    )
}

fn summary_json(summary: &Summary) -> Value {
    let mut by_category = serde_json::Map::new();
    for (cat, tally) in &summary.per_cat {
        by_category.insert(
            cat.to_string(),
            json!({
                "records": tally.records,
                "blocks": tally.blocks_ok,
                "failed": tally.blocks_err,
            }),
        );
    }
    let mut obj = json!({
        "blocks": summary.blocks_ok,
        "blocks_failed": summary.blocks_err,
        "decode_failures": summary.decode_failures,
        "datagram_errors": summary.datagram_errors,
        "records": summary.records,
        "bytes": summary.file_len,
        "consumed": summary.consumed,
        "trailing": summary.trailing(),
        "partial": summary.partial,
        "by_category": Value::Object(by_category),
        "stop": summary.stop.to_json(),
    });
    // For a capture, expose the de-encapsulation tally (incl. `truncated`) so
    // machine-readable output explains a non-zero exit, not just the text header.
    if let Some(pcap) = &summary.pcap {
        obj["pcap"] = pcap_json(pcap);
    }
    obj
}

/// JSON projection of the pcap/pcapng de-encapsulation stats.
fn pcap_json(stats: &pcap::Stats) -> Value {
    json!({
        "packets": stats.packets,
        "datagrams": stats.datagrams,
        "non_udp": stats.non_udp,
        "other_port": stats.other_port,
        "unsupported_link": stats.unsupported_link,
        "truncated": stats.truncated,
    })
}

fn trailing_note(trailing: usize) -> String {
    if trailing > 0 {
        format!(" ({trailing} trailing bytes ignored)")
    } else {
        String::new()
    }
}
