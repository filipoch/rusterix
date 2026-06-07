//! `decode --stats`: aggregate records into a statistics table.
//!
//! The common question — "what surveillance sources are in this file / on this
//! feed?" — is a group-by, not a per-record dump. One cheap structural pass
//! tallies records at the finest granularity (category × SAC/SIC) with a record
//! count and Time-of-Day window per group; `--by` then projects that map down to
//! the requested dimension at render time.
//!
//! Source extraction is the same structural heuristic the inspector uses: FRN 1
//! is the Data Source Identifier (SAC, SIC) in every standard category that
//! carries one, and Time of Day is a category-specific 3-byte FRN in units of
//! 1/128 s. A category without that layout simply shows "no source id".

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, BufWriter, Write};
use std::ops::ControlFlow;
use std::time::Duration;

use serde_json::{Value, json};

use rusterix::decode::ProfileId;
use rusterix::untyped::Codec;

use crate::asterix::{self, BlockHandler, CodecCache, StopReason};
use crate::cli::{DecodeCommand, OutputFormat, StatsBy};
use crate::error::{CliError, CliResult};
use crate::pcap;
use crate::source::{self, Input};

pub fn run(
    cmd: &DecodeCommand,
    input: Input,
    fixed: Option<Codec>,
    pcap_stats: Option<pcap::Stats>,
) -> CliResult<bool> {
    let live = input.is_live();
    let mut handler = StatsHandler {
        fixed: &fixed,
        cache: CodecCache::new(),
        fine: BTreeMap::new(),
        total_records: 0,
        blocks_ok: 0,
        blocks_err: 0,
        decode_failures: 0,
        // Live: stream a line as each new source is first seen.
        seen: live.then(BTreeSet::new),
    };

    let outcome = source::drive(&input, cmd.duration.map(Duration::from_secs), &mut handler);

    let stats = Stats {
        fine: handler.fine,
        total_records: handler.total_records,
        blocks_ok: handler.blocks_ok,
        blocks_err: handler.blocks_err,
        decode_failures: handler.decode_failures,
        datagram_errors: outcome.datagram_errors,
        consumed: outcome.consumed,
        stop: outcome.stop,
        pcap: pcap_stats,
    };

    let (source_label, bytes) = match &input {
        Input::File(b) => (
            cmd.path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            b.len(),
        ),
        Input::Datagrams(datagrams) => (
            cmd.path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            datagrams.iter().map(Vec::len).sum(),
        ),
        Input::Live(feed) => (format!("udp {}", feed.addr), outcome.consumed),
    };
    let pcap_note = pcap_stats
        .map(|s| format!("  pcap: {}", s.summary()))
        .unwrap_or_default();
    let header = if live {
        format!("source: {source_label} ({bytes} bytes received)")
    } else {
        format!("file: {source_label} ({bytes} bytes){pcap_note}")
    };

    let out = BufWriter::new(io::stdout().lock());
    let result = match cmd.format {
        OutputFormat::Text => write_text(out, &header, cmd.by, &stats),
        OutputFormat::Json => write_json(out, &source_label, bytes, cmd.by, &stats),
        OutputFormat::Ndjson => write_ndjson(out, cmd.by, &stats),
    };
    match result {
        Ok(()) => {}
        // A closed downstream pipe (`… | head`) is a normal, clean stop.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => {}
        Err(e) => return Err(CliError::Other(format!("write error: {e}"))),
    }

    // A finite (file) input that hit corrupt data, a malformed capture datagram,
    // a truncated capture container, or didn't end on a clean block boundary is
    // bad input; live feeds make no such claim.
    let pcap_truncated = pcap_stats.is_some_and(|s| s.truncated);
    let bad_input = !live
        && (stats.decode_failures > 0
            || stats.datagram_errors > 0
            || pcap_truncated
            || !matches!(stats.stop, StopReason::Complete));
    Ok(bad_input)
}

// ---------------------------------------------------------------------------
// Collection
// ---------------------------------------------------------------------------

/// Finest grouping key: category and (when present) the data source.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct FineKey {
    sac: Option<u8>,
    sic: Option<u8>,
    cat: u8,
}

/// Per-group tally: record count and the Time-of-Day window observed.
#[derive(Default, Clone, Copy)]
struct Acc {
    records: u64,
    first_tod: Option<f64>,
    last_tod: Option<f64>,
}

impl Acc {
    fn observe(&mut self, tod: Option<f64>) {
        self.records += 1;
        if let Some(t) = tod {
            self.first_tod = Some(self.first_tod.map_or(t, |f| f.min(t)));
            self.last_tod = Some(self.last_tod.map_or(t, |l| l.max(t)));
        }
    }

    fn merge(&mut self, other: &Acc) {
        self.records += other.records;
        if let Some(t) = other.first_tod {
            self.first_tod = Some(self.first_tod.map_or(t, |f| f.min(t)));
        }
        if let Some(t) = other.last_tod {
            self.last_tod = Some(self.last_tod.map_or(t, |l| l.max(t)));
        }
    }
}

struct Stats {
    fine: BTreeMap<FineKey, Acc>,
    total_records: u64,
    blocks_ok: u64,
    blocks_err: u64,
    /// Blocks of a supported category that failed to decode (corrupt input) —
    /// the subset of `blocks_err` that drives the non-zero exit code.
    decode_failures: u64,
    /// Datagrams whose framing did not end cleanly (live `--udp` only).
    datagram_errors: u64,
    consumed: usize,
    stop: StopReason,
    /// pcap/pcapng de-encapsulation stats, when the input was a capture. Carried
    /// here so the JSON/NDJSON outputs (not only the text header) surface it —
    /// notably a `truncated` capture that drives the non-zero exit code.
    pcap: Option<pcap::Stats>,
}

/// Accumulates the per-source tallies, shared by the file and live drivers.
struct StatsHandler<'a> {
    fixed: &'a Option<Codec>,
    cache: CodecCache,
    fine: BTreeMap<FineKey, Acc>,
    total_records: u64,
    blocks_ok: u64,
    blocks_err: u64,
    decode_failures: u64,
    /// `Some` on a live feed: tracks already-seen sources so each new SAC/SIC is
    /// announced (a "discovery stream") the instant it first appears.
    seen: Option<BTreeSet<Source>>,
}

impl BlockHandler for StatsHandler<'_> {
    fn on_block(&mut self, category: u8, bytes: &[u8]) -> ControlFlow<()> {
        let codec = match self.fixed {
            Some(codec) => Some(codec),
            None => self.cache.get(category).as_ref(),
        };
        let Some(codec) = codec else {
            // Unsupported category: tolerated, not bad input.
            self.blocks_err += 1;
            return ControlFlow::Continue(());
        };
        let view = match codec.decode_view_block(bytes) {
            Ok(view) => view,
            Err(_) => {
                // Supported category that failed to decode: corrupt input.
                self.blocks_err += 1;
                self.decode_failures += 1;
                return ControlFlow::Continue(());
            }
        };
        self.blocks_ok += 1;

        for record_idx in 0..view.record_count() {
            let (sac, sic, tod) = extract_source(&view, record_idx, category);
            if let Some(seen) = self.seen.as_mut()
                && sac.is_some()
                && seen.insert((sac, sic))
            {
                eprintln!(
                    "discovered  SAC {}/SIC {}  CAT{category:03}",
                    sac.unwrap(),
                    sic.unwrap(),
                );
            }
            self.fine
                .entry(FineKey {
                    sac,
                    sic,
                    cat: category,
                })
                .or_default()
                .observe(tod);
            self.total_records += 1;
        }
        ControlFlow::Continue(())
    }
}

/// Reads SAC/SIC (FRN 1) and Time of Day from one record's structural view.
fn extract_source(
    view: &rusterix::decode::DecodedDataBlockView<'_, '_>,
    record_idx: usize,
    category: u8,
) -> (Option<u8>, Option<u8>, Option<f64>) {
    let (mut sac, mut sic, mut tod) = (None, None, None);
    let tod_frn = asterix::tod_frn(category);
    let item_count = view.record_item_count(record_idx).unwrap_or(0);
    for pos in 0..item_count {
        let Some((profile, frn, raw)) = view.item_raw_with_profile(record_idx, pos) else {
            continue;
        };
        if !matches!(profile, ProfileId::Cat) {
            continue;
        }
        if frn == asterix::FRN_DATA_SOURCE_ID {
            if let Some((s, i)) = asterix::source_id(raw) {
                sac = Some(s);
                sic = Some(i);
            }
        } else if Some(frn) == tod_frn {
            tod = asterix::time_of_day_secs(raw);
        }
    }
    (sac, sic, tod)
}

// ---------------------------------------------------------------------------
// Projections
// ---------------------------------------------------------------------------

type Source = (Option<u8>, Option<u8>);

/// One row when grouping by data source.
struct SourceRow {
    source: Source,
    acc: Acc,
    cats: BTreeSet<u8>,
}

/// One row when grouping by category.
struct CatRow {
    cat: u8,
    acc: Acc,
    sources: BTreeSet<Source>,
}

fn group_by_source(stats: &Stats) -> Vec<SourceRow> {
    let mut map: BTreeMap<Source, (Acc, BTreeSet<u8>)> = BTreeMap::new();
    for (key, acc) in &stats.fine {
        let entry = map.entry((key.sac, key.sic)).or_default();
        entry.0.merge(acc);
        entry.1.insert(key.cat);
    }
    map.into_iter()
        .map(|(source, (acc, cats))| SourceRow { source, acc, cats })
        .collect()
}

fn group_by_cat(stats: &Stats) -> Vec<CatRow> {
    let mut map: BTreeMap<u8, (Acc, BTreeSet<Source>)> = BTreeMap::new();
    for (key, acc) in &stats.fine {
        let entry = map.entry(key.cat).or_default();
        entry.0.merge(acc);
        entry.1.insert((key.sac, key.sic));
    }
    map.into_iter()
        .map(|(cat, (acc, sources))| CatRow { cat, acc, sources })
        .collect()
}

/// Distinct sources that carry a real SAC/SIC (excludes the "no source id" bucket).
fn distinct_sources(stats: &Stats) -> usize {
    stats
        .fine
        .keys()
        .filter(|k| k.sac.is_some())
        .map(|k| (k.sac, k.sic))
        .collect::<BTreeSet<_>>()
        .len()
}

fn distinct_categories(stats: &Stats) -> usize {
    stats
        .fine
        .keys()
        .map(|k| k.cat)
        .collect::<BTreeSet<_>>()
        .len()
}

// ---------------------------------------------------------------------------
// Text output
// ---------------------------------------------------------------------------

fn write_text(mut out: impl Write, header: &str, by: StatsBy, stats: &Stats) -> io::Result<()> {
    writeln!(out, "{header}")?;
    writeln!(
        out,
        "sources: {}, categories: {}, records: {}",
        distinct_sources(stats),
        distinct_categories(stats),
        stats.total_records,
    )?;
    writeln!(out)?;

    match by {
        StatsBy::Source => {
            let rows = group_by_source(stats);
            let cells: Vec<Vec<String>> = rows
                .iter()
                .map(|r| {
                    vec![
                        fmt_source(r.source),
                        r.acc.records.to_string(),
                        fmt_cats(&r.cats),
                        fmt_tod(r.acc.first_tod),
                        fmt_tod(r.acc.last_tod),
                    ]
                })
                .collect();
            print_table(
                &mut out,
                &["SAC/SIC", "records", "cats", "first ToD", "last ToD"],
                &cells,
                &[false, true, false, true, true],
            )?;
        }
        StatsBy::Cat => {
            let rows = group_by_cat(stats);
            let cells: Vec<Vec<String>> = rows
                .iter()
                .map(|r| {
                    vec![
                        format!("{:03}", r.cat),
                        r.acc.records.to_string(),
                        real_sources(&r.sources).to_string(),
                        fmt_tod(r.acc.first_tod),
                        fmt_tod(r.acc.last_tod),
                    ]
                })
                .collect();
            print_table(
                &mut out,
                &["CAT", "records", "sources", "first ToD", "last ToD"],
                &cells,
                &[false, true, true, true, true],
            )?;
        }
        StatsBy::SourceCat => {
            let cells: Vec<Vec<String>> = stats
                .fine
                .iter()
                .map(|(key, acc)| {
                    vec![
                        fmt_source((key.sac, key.sic)),
                        format!("{:03}", key.cat),
                        acc.records.to_string(),
                        fmt_tod(acc.first_tod),
                        fmt_tod(acc.last_tod),
                    ]
                })
                .collect();
            print_table(
                &mut out,
                &["SAC/SIC", "CAT", "records", "first ToD", "last ToD"],
                &cells,
                &[false, false, true, true, true],
            )?;
        }
    }

    if has_warnings(stats) {
        writeln!(out)?;
        write_warnings(&mut out, stats)?;
    }
    out.flush()
}

fn has_warnings(stats: &Stats) -> bool {
    stats.blocks_err > 0
        || stats.datagram_errors > 0
        || stats.pcap.is_some_and(|p| p.truncated)
        || !matches!(stats.stop, StopReason::Complete)
}

/// Writes the decode/framing warning lines (shared by the text and NDJSON paths).
fn write_warnings(out: &mut dyn Write, stats: &Stats) -> io::Result<()> {
    if stats.blocks_err > 0 {
        writeln!(out, "warning: {} blocks failed to decode", stats.blocks_err)?;
    }
    if stats.datagram_errors > 0 {
        writeln!(
            out,
            "warning: {} datagrams had malformed/trailing framing",
            stats.datagram_errors,
        )?;
    }
    if stats.pcap.is_some_and(|p| p.truncated) {
        writeln!(
            out,
            "warning: capture truncated (incomplete or corrupt pcap)"
        )?;
    }
    if let Some(w) = stats.stop.warning() {
        writeln!(out, "warning: {w}")?;
    }
    Ok(())
}

/// Renders a simple aligned table; `right[i]` right-justifies column `i`.
fn print_table(
    out: &mut impl Write,
    headers: &[&str],
    rows: &[Vec<String>],
    right: &[bool],
) -> io::Result<()> {
    let mut widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            widths[i] = widths[i].max(cell.len());
        }
    }
    let line = |out: &mut dyn Write, cells: &[String]| -> io::Result<()> {
        let mut parts = Vec::with_capacity(cells.len());
        for (i, cell) in cells.iter().enumerate() {
            parts.push(if right.get(i).copied().unwrap_or(false) {
                format!("{cell:>width$}", width = widths[i])
            } else {
                format!("{cell:<width$}", width = widths[i])
            });
        }
        writeln!(out, "  {}", parts.join("  ").trim_end())
    };

    let header_cells: Vec<String> = headers.iter().map(|h| (*h).to_string()).collect();
    line(out, &header_cells)?;
    for row in rows {
        line(out, row)?;
    }
    Ok(())
}

fn fmt_source(source: Source) -> String {
    match source {
        (Some(sac), Some(sic)) => format!("{sac}/{sic}"),
        _ => "-/-".to_string(),
    }
}

fn fmt_cats(cats: &BTreeSet<u8>) -> String {
    cats.iter()
        .map(|c| format!("{c:03}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn fmt_tod(tod: Option<f64>) -> String {
    tod.map_or_else(|| "-".to_string(), |t| format!("{t:.3}"))
}

fn real_sources(sources: &BTreeSet<Source>) -> usize {
    sources.iter().filter(|(sac, _)| sac.is_some()).count()
}

// ---------------------------------------------------------------------------
// JSON / NDJSON output
// ---------------------------------------------------------------------------

fn by_label(by: StatsBy) -> &'static str {
    match by {
        StatsBy::Source => "source",
        StatsBy::Cat => "cat",
        StatsBy::SourceCat => "source-cat",
    }
}

/// Builds the group objects for the chosen `--by` dimension.
fn group_values(stats: &Stats, by: StatsBy) -> Vec<Value> {
    match by {
        StatsBy::Source => group_by_source(stats)
            .iter()
            .map(|r| {
                json!({
                    "sac": r.source.0,
                    "sic": r.source.1,
                    "records": r.acc.records,
                    "cats": r.cats.iter().copied().collect::<Vec<u8>>(),
                    "first_tod": r.acc.first_tod,
                    "last_tod": r.acc.last_tod,
                })
            })
            .collect(),
        StatsBy::Cat => group_by_cat(stats)
            .iter()
            .map(|r| {
                json!({
                    "cat": r.cat,
                    "records": r.acc.records,
                    "sources": real_sources(&r.sources),
                    "first_tod": r.acc.first_tod,
                    "last_tod": r.acc.last_tod,
                })
            })
            .collect(),
        StatsBy::SourceCat => stats
            .fine
            .iter()
            .map(|(key, acc)| {
                json!({
                    "sac": key.sac,
                    "sic": key.sic,
                    "cat": key.cat,
                    "records": acc.records,
                    "first_tod": acc.first_tod,
                    "last_tod": acc.last_tod,
                })
            })
            .collect(),
    }
}

fn write_json(
    mut out: impl Write,
    source: &str,
    bytes: usize,
    by: StatsBy,
    stats: &Stats,
) -> io::Result<()> {
    let mut doc = json!({
        "file": source,
        "bytes": bytes,
        "by": by_label(by),
        "totals": {
            "sources": distinct_sources(stats),
            "categories": distinct_categories(stats),
            "records": stats.total_records,
            "blocks": stats.blocks_ok,
            "blocks_failed": stats.blocks_err,
            "decode_failures": stats.decode_failures,
            "datagram_errors": stats.datagram_errors,
            "consumed": stats.consumed,
            "stop": stats.stop.to_json(),
        },
        "groups": group_values(stats, by),
    });
    // For a capture, expose the de-encapsulation tally (incl. `truncated`) so a
    // non-zero exit is explained in the structured output, not just the header.
    if let Some(pcap) = &stats.pcap {
        doc["pcap"] = pcap_json(pcap);
    }
    let text = serde_json::to_string_pretty(&doc).map_err(io::Error::other)?;
    writeln!(out, "{text}")?;
    out.flush()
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

fn write_ndjson(mut out: impl Write, by: StatsBy, stats: &Stats) -> io::Result<()> {
    // One group per line on stdout; a human totals line on stderr.
    for group in group_values(stats, by) {
        writeln!(out, "{group}")?;
    }
    out.flush()?;
    let mut err = io::stderr().lock();
    writeln!(
        err,
        "stats: {} sources, {} categories, {} records",
        distinct_sources(stats),
        distinct_categories(stats),
        stats.total_records,
    )?;
    write_warnings(&mut err, stats)?;
    err.flush()
}
