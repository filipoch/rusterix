//! ASTERIX codec resolution shared by all commands.
//!
//! Resolution precedence (per the plan's decoding strategy):
//! `--binding` (explicit) > `--cat <n>` (`untyped::latest(n)`) > `--cat auto`
//! (resolved per block from byte 0, see [`CodecCache`]).

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::net::UdpSocket;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use rusterix::binding::Binding;
use rusterix::untyped::{self, Codec};

use crate::cli::{CatSelector, DecodeOpts};
use crate::error::{CliError, CliResult};

/// Receive-buffer size for a single UDP datagram: the maximum UDP payload
/// (64 KiB). One ASTERIX datagram is assumed to fit in one recv.
pub const MAX_DATAGRAM: usize = 1 << 16;

/// A codec resolved up front for a fixed category or explicit binding.
///
/// `None` means `--cat auto` with no `--binding`: the category varies per block
/// and callers must resolve codecs per block via a [`CodecCache`].
pub fn resolve_fixed_codec(opts: &DecodeOpts) -> CliResult<Option<Codec>> {
    if let Some(binding_str) = &opts.binding {
        let binding = parse_binding(binding_str)?;
        return Ok(Some(untyped::bind(binding)?));
    }
    match opts.cat {
        CatSelector::Fixed(cat) => Ok(Some(untyped::latest(cat)?)),
        CatSelector::Auto => Ok(None),
    }
}

/// Parses a binding string such as `"CAT048 v1.32"`.
pub fn parse_binding(text: &str) -> CliResult<Binding> {
    text.parse::<Binding>()
        .map_err(|e| CliError::Usage(format!("invalid binding `{text}`: {e}")))
}

// ---------------------------------------------------------------------------
// Shared per-record source heuristics
//
// Several commands surface a record's data source and time tag without running
// the field engine: FRN 1 is the Data Source Identifier (SAC, SIC) in every
// standard category that carries one, and Time of Day is a category-specific
// 3-byte FRN in units of 1/128 s. Kept in one place so the inspector,
// `decode --stats`, and `rewrite` cannot drift apart.
// ---------------------------------------------------------------------------

/// FRN of the Data Source Identifier (SAC, SIC) in the common categories.
pub const FRN_DATA_SOURCE_ID: u16 = 1;

/// FRN of the Time-of-Day item for `category`, or `None` when it has no known
/// fixed 3-byte Time-of-Day item.
///
/// FRNs are the wire positions in each category's UAP:
/// - CAT048: FRN 2 = I048/140 Time of Day.
/// - CAT034: FRN 3 = I034/030 Time of Day.
/// - CAT062: FRN 4 = I062/070 Time Of Track Information (FRN 3 is I062/015
///   Service Identification, not a time item).
///
/// CAT001 is intentionally omitted: it has no fixed early 3-byte Time-of-Day
/// item (its time is the 2-byte truncated I001/141 at a later FRN), so the
/// heuristic must not read FRN 3 — that is I001/040 Measured Position, which
/// would render a garbage time.
pub fn tod_frn(category: u8) -> Option<u16> {
    match category {
        48 => Some(2),
        34 => Some(3),
        62 => Some(4),
        _ => None,
    }
}

/// Decodes Data Source Identifier item bytes into `(SAC, SIC)`.
pub fn source_id(raw: &[u8]) -> Option<(u8, u8)> {
    match raw {
        [sac, sic, ..] => Some((*sac, *sic)),
        _ => None,
    }
}

/// Decodes a Time-of-Day item (3 bytes, units of 1/128 s) into seconds.
pub fn time_of_day_secs(raw: &[u8]) -> Option<f64> {
    match raw {
        [a, b, c, ..] => {
            let ticks = (u32::from(*a) << 16) | (u32::from(*b) << 8) | u32::from(*c);
            Some(f64::from(ticks) / 128.0)
        }
        _ => None,
    }
}

/// One framed ASTERIX data block: its category and the complete block bytes
/// (including the 3-byte header).
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    pub category: u8,
    pub bytes: &'a [u8],
}

/// Why frame iteration stopped.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum StopReason {
    /// All bytes consumed into complete frames.
    #[default]
    Complete,
    /// Trailing bytes form a header/block that is not yet complete. In live
    /// mode these should be preserved and retried once more bytes arrive; in
    /// file mode they are a truncation warning.
    IncompleteTail { remaining: usize },
    /// A block declared a length smaller than the 3-byte header.
    Malformed { offset: usize, declared: u16 },
}

impl StopReason {
    /// A human-readable warning for a non-clean stop, or `None` when complete.
    pub fn warning(&self) -> Option<String> {
        match self {
            StopReason::Complete => None,
            StopReason::IncompleteTail { remaining } => {
                Some(format!("{remaining} trailing bytes (incomplete block)"))
            }
            StopReason::Malformed { offset, declared } => Some(format!(
                "malformed block at offset {offset} (declared length {declared})"
            )),
        }
    }

    /// A JSON projection of the stop reason for machine-readable output.
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            StopReason::Complete => serde_json::json!("complete"),
            StopReason::IncompleteTail { remaining } => {
                serde_json::json!({ "incomplete_tail": remaining })
            }
            StopReason::Malformed { offset, declared } => {
                serde_json::json!({ "malformed": { "offset": offset, "declared": declared } })
            }
        }
    }
}

/// Splits a byte buffer into complete ASTERIX blocks.
///
/// Parses byte 0 as category and bytes 1..3 as a big-endian block length, then
/// yields each complete block. Iteration halts at the first incomplete tail or
/// malformed length; inspect [`Frames::stop_reason`] and [`Frames::consumed`]
/// afterwards (the latter gives the byte boundary to preserve as a live tail).
pub struct Frames<'a> {
    data: &'a [u8],
    pos: usize,
    stop: StopReason,
}

impl<'a> Frames<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            stop: StopReason::Complete,
        }
    }

    /// Bytes consumed into complete frames so far.
    pub fn consumed(&self) -> usize {
        self.pos
    }

    /// Why iteration stopped (only meaningful once iteration is exhausted).
    pub fn stop_reason(&self) -> &StopReason {
        &self.stop
    }
}

impl<'a> Iterator for Frames<'a> {
    type Item = Frame<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let remaining = self.data.len() - self.pos;
        if remaining == 0 {
            self.stop = StopReason::Complete;
            return None;
        }
        if remaining < 3 {
            self.stop = StopReason::IncompleteTail { remaining };
            return None;
        }
        let category = self.data[self.pos];
        let declared = u16::from_be_bytes([self.data[self.pos + 1], self.data[self.pos + 2]]);
        if declared < 3 {
            self.stop = StopReason::Malformed {
                offset: self.pos,
                declared,
            };
            return None;
        }
        let block_len = declared as usize;
        if block_len > remaining {
            self.stop = StopReason::IncompleteTail { remaining };
            return None;
        }
        let bytes = &self.data[self.pos..self.pos + block_len];
        self.pos += block_len;
        Some(Frame { category, bytes })
    }
}

/// Lazily binds and caches one codec per category for `--cat auto`.
///
/// Each block carries its category in byte 0; this caches
/// `untyped::latest(cat)` so repeated blocks of the same category reuse one
/// codec. Bind failures (unknown category) are cached as `None` so a stream of
/// the same unknown category does not retry binding on every block.
#[derive(Default)]
pub struct CodecCache {
    codecs: BTreeMap<u8, Option<Codec>>,
}

impl CodecCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the cached codec for `category`, binding it on first use.
    ///
    /// `Ok(None)` means the category is unknown to the registry.
    pub fn get(&mut self, category: u8) -> &Option<Codec> {
        self.codecs
            .entry(category)
            .or_insert_with(|| untyped::latest(category).ok())
    }
}

/// Receives framed ASTERIX blocks from a finite buffer or a live UDP feed.
///
/// A push model (rather than yielding `Frame`s) lets the live driver own the
/// receive buffer: each block's bytes are borrowed only for the duration of one
/// `on_block` call, so frames need not outlive the datagram they came from.
pub trait BlockHandler {
    /// Processes one complete block. Return [`ControlFlow::Break`] to stop
    /// driving early (e.g. a `--records` ceiling reached).
    fn on_block(&mut self, category: u8, bytes: &[u8]) -> ControlFlow<()>;
}

/// Frames a finite buffer, handing each complete block to `handler`. Returns the
/// bytes consumed and why framing stopped (for the trailing-bytes diagnostic).
pub fn drive_file(buf: &[u8], handler: &mut impl BlockHandler) -> (usize, StopReason) {
    let mut frames = Frames::new(buf);
    for frame in frames.by_ref() {
        if handler.on_block(frame.category, frame.bytes).is_break() {
            break;
        }
    }
    (frames.consumed(), frames.stop_reason().clone())
}

/// Outcome of a live `drive_udp` run.
#[derive(Debug, Default, Clone, Copy)]
pub struct UdpReport {
    /// Total bytes received across all datagrams.
    pub received: usize,
    /// Datagrams whose framing did not end cleanly (a malformed length or
    /// trailing bytes that don't form a whole block) — flagged because, by the
    /// one-block-per-datagram assumption, those bytes are otherwise dropped.
    pub malformed_datagrams: u64,
}

/// Receives UDP datagrams until `stop` is set, `deadline` passes, or
/// `on_datagram` returns [`ControlFlow::Break`], handing each datagram's bytes to
/// the callback. Returns the total bytes received.
///
/// This is the socket lifecycle shared by both UDP consumers — the non-TUI
/// [`drive_udp`] and the TUI's background reader. It owns the receive buffer,
/// turns the socket's read-timeout wakeups into stop/deadline re-checks, and
/// stops cleanly on a closed socket. Callers supply the per-datagram framing
/// (length-based here; resyncing in the inspector), which is deliberately
/// different between the two.
pub fn recv_datagrams(
    socket: &UdpSocket,
    stop: &AtomicBool,
    deadline: Option<Instant>,
    mut on_datagram: impl FnMut(&[u8]) -> ControlFlow<()>,
) -> usize {
    let mut buf = vec![0u8; MAX_DATAGRAM];
    let mut received = 0usize;
    while !stop.load(Ordering::Relaxed) {
        if deadline.is_some_and(|d| Instant::now() >= d) {
            break;
        }
        let n = match socket.recv_from(&mut buf) {
            Ok((n, _)) => n,
            // The socket's read timeout fires so we can re-check stop/deadline.
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => continue,
            Err(_) => break,
        };
        received += n;
        if on_datagram(&buf[..n]).is_break() {
            break;
        }
    }
    received
}

/// Receives datagrams until `stop` is set or `deadline` passes, framing each one
/// independently and handing every block to `handler`. Assumes (like the
/// inspector's reader) that a datagram never splits a block, so trailing bytes
/// within a datagram are dropped — but counted as a malformed datagram.
pub fn drive_udp(
    socket: &UdpSocket,
    stop: &AtomicBool,
    deadline: Option<Instant>,
    handler: &mut impl BlockHandler,
) -> UdpReport {
    let mut report = UdpReport::default();
    let received = recv_datagrams(socket, stop, deadline, |bytes| {
        let mut frames = Frames::new(bytes);
        for frame in frames.by_ref() {
            if handler.on_block(frame.category, frame.bytes).is_break() {
                // Stop driving; the partial datagram isn't counted as malformed.
                return ControlFlow::Break(());
            }
        }
        // A datagram that didn't frame to a clean boundary held malformed or
        // truncated bytes we couldn't process.
        if !matches!(frames.stop_reason(), StopReason::Complete) {
            report.malformed_datagrams += 1;
        }
        ControlFlow::Continue(())
    });
    report.received = received;
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a minimal block: category byte + 2-byte length + `payload`.
    fn block(category: u8, payload: &[u8]) -> Vec<u8> {
        let len = (payload.len() + 3) as u16;
        let mut v = vec![category];
        v.extend_from_slice(&len.to_be_bytes());
        v.extend_from_slice(payload);
        v
    }

    #[test]
    fn emits_complete_blocks() {
        let mut data = block(48, &[0xAA, 0xBB]);
        data.extend(block(62, &[0x01]));
        let mut frames = Frames::new(&data);

        let f0 = frames.next().unwrap();
        assert_eq!(f0.category, 48);
        assert_eq!(f0.bytes.len(), 5);
        let f1 = frames.next().unwrap();
        assert_eq!(f1.category, 62);
        assert_eq!(f1.bytes.len(), 4);

        assert!(frames.next().is_none());
        assert_eq!(*frames.stop_reason(), StopReason::Complete);
        assert_eq!(frames.consumed(), data.len());
    }

    #[test]
    fn preserves_partial_tail() {
        let mut data = block(48, &[0xAA]);
        let full = data.len();
        // Append a second block header that claims more bytes than are present.
        data.extend(block(62, &[0x01, 0x02, 0x03]));
        data.truncate(full + 2); // cut the second block mid-payload

        let mut frames = Frames::new(&data);
        assert_eq!(frames.next().unwrap().category, 48);
        assert!(frames.next().is_none());
        assert!(matches!(
            frames.stop_reason(),
            StopReason::IncompleteTail { .. }
        ));
        // Consumed boundary marks where the live tail begins.
        assert_eq!(frames.consumed(), full);
    }

    #[test]
    fn short_header_is_incomplete_tail() {
        let data = [48u8, 0x00]; // only 2 bytes: cannot read the length
        let mut frames = Frames::new(&data);
        assert!(frames.next().is_none());
        assert_eq!(
            *frames.stop_reason(),
            StopReason::IncompleteTail { remaining: 2 }
        );
        assert_eq!(frames.consumed(), 0);
    }

    #[test]
    fn rejects_length_below_header() {
        let data = [48u8, 0x00, 0x02]; // declared length 2 < 3
        let mut frames = Frames::new(&data);
        assert!(frames.next().is_none());
        assert_eq!(
            *frames.stop_reason(),
            StopReason::Malformed {
                offset: 0,
                declared: 2
            }
        );
    }
}
