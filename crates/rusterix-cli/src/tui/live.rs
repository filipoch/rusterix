//! Background ingest: a reader thread frames and structurally decodes input,
//! sending blocks to the UI thread over a channel. Used for both live UDP and
//! streamed file loading so large files open instantly and stream in.
//!
//! UDP framing assumption: each datagram carries one or more *complete* ASTERIX
//! blocks and never splits a block across datagrams, so no cross-datagram tail
//! buffering is needed. (Flagged in the plan to confirm against a real feed.)

use std::fs::File;
use std::io::Read;
use std::net::UdpSocket;
use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::JoinHandle;

use crate::asterix::{self, Frame};
use crate::pcap::PcapDatagrams;
use crate::tui::decode::{CategoryResolver, structural_decode};
use crate::tui::state::{BlockEntry, DecodeErrorRow};

/// Bound on undrained batches queued for the UI. A bounded channel applies
/// backpressure to the reader so a fast file/UDP feed cannot race arbitrarily
/// far ahead of the UI's `--max-records` eviction and balloon memory. The UI
/// drains every frame (even while paused), so the reader never blocks for long.
const BATCH_QUEUE_CAP: usize = 1024;

/// Running counters shared between reader and UI.
#[derive(Default)]
pub struct LiveStats {
    /// Bytes read from the underlying input (file chunks, datagrams, or — for a
    /// capture — the raw pcap file bytes consumed by the parser, so the load
    /// gauge tracks file progress).
    pub bytes: AtomicU64,
    pub datagrams: AtomicU64,
    /// Set by a file/pcap reader when it reaches EOF (always false for UDP).
    pub done: AtomicBool,
    /// pcap-only de-encapsulation tally (0 for file/UDP readers).
    pub pcap_packets: AtomicU64,
    pub pcap_non_udp: AtomicU64,
    pub pcap_other_port: AtomicU64,
    pub pcap_unsupported_link: AtomicU64,
    pub pcap_truncated: AtomicBool,
}

/// A batch of decoded blocks/errors from one read (datagram or file chunk).
/// Batching keeps channel overhead low when loading large inputs.
pub struct IngestBatch {
    pub blocks: Vec<Arc<BlockEntry>>,
    pub errors: Vec<DecodeErrorRow>,
}

/// Handle to the reader: the receive end, shared stats, and the thread.
/// Dropping it stops and joins the reader.
pub struct LiveSource {
    pub rx: Receiver<IngestBatch>,
    pub stats: Arc<LiveStats>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl LiveSource {
    /// Spawns a UDP reader for `socket`.
    pub fn spawn_udp(socket: UdpSocket, resolver: CategoryResolver) -> Self {
        Self::spawn("rusterix-udp-reader", move |tx, stats, stop| {
            udp_reader_loop(socket, resolver, tx, stats, stop)
        })
    }

    /// Spawns a file reader that streams `file` in chunks.
    pub fn spawn_file(file: File, resolver: CategoryResolver) -> Self {
        Self::spawn("rusterix-file-reader", move |tx, stats, stop| {
            file_reader_loop(file, resolver, tx, stats, stop)
        })
    }

    /// Spawns a pcap/pcapng reader that streams the capture from `file`,
    /// de-encapsulating each packet's UDP payload into one batch (like the live
    /// UDP reader). The capture is opened on the reader thread so its file-read
    /// progress feeds the load gauge via [`CountingReader`].
    pub fn spawn_pcap(file: File, udp_port: Option<u16>, resolver: CategoryResolver) -> Self {
        Self::spawn("rusterix-pcap-reader", move |tx, stats, stop| {
            pcap_reader_loop(file, udp_port, resolver, tx, stats, stop)
        })
    }

    fn spawn<F>(name: &str, reader: F) -> Self
    where
        F: FnOnce(SyncSender<IngestBatch>, Arc<LiveStats>, Arc<AtomicBool>) + Send + 'static,
    {
        let (tx, rx) = sync_channel(BATCH_QUEUE_CAP);
        let stats = Arc::new(LiveStats::default());
        let stop = Arc::new(AtomicBool::new(false));

        let handle = {
            let stats = Arc::clone(&stats);
            let stop = Arc::clone(&stop);
            std::thread::Builder::new()
                .name(name.into())
                .spawn(move || reader(tx, stats, stop))
                .expect("spawn reader thread")
        };

        Self {
            rx,
            stats,
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for LiveSource {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // Drain any queued batches so a reader blocked on a full bounded channel
        // can complete its send, observe `stop`, and exit — otherwise join would
        // deadlock against the still-alive receiver.
        while self.rx.try_recv().is_ok() {}
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn udp_reader_loop(
    socket: UdpSocket,
    mut resolver: CategoryResolver,
    tx: SyncSender<IngestBatch>,
    stats: Arc<LiveStats>,
    stop: Arc<AtomicBool>,
) {
    let mut global_block_idx = 0u64;

    // No deadline in the TUI: the reader runs until the UI drops the source
    // (which sets `stop`). Framing resyncs past corruption (`frame_and_resync`),
    // unlike the strict length-framing of the non-TUI `decode --udp` path.
    asterix::recv_datagrams(&socket, &stop, None, |bytes| {
        stats.bytes.fetch_add(bytes.len() as u64, Ordering::Relaxed);
        stats.datagrams.fetch_add(1, Ordering::Relaxed);

        // One datagram → one batch (typically a handful of blocks). Any
        // trailing/garbage bytes within the datagram are dropped (blocks don't
        // straddle datagrams).
        let (batch, _consumed) = frame_and_resync(&mut resolver, bytes, &mut global_block_idx);
        // Receiver gone (UI exited): stop reading.
        if (!batch.blocks.is_empty() || !batch.errors.is_empty()) && tx.send(batch).is_err() {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    });
}

/// Streams a file in chunks, framing across chunk boundaries via a rolling tail
/// buffer and sending one batch per chunk. Sets `stats.done` at EOF.
fn file_reader_loop(
    mut file: File,
    mut resolver: CategoryResolver,
    tx: SyncSender<IngestBatch>,
    stats: Arc<LiveStats>,
    stop: Arc<AtomicBool>,
) {
    const CHUNK: usize = 256 * 1024;
    let mut chunk = vec![0u8; CHUNK];
    let mut buf: Vec<u8> = Vec::new();
    let mut global_block_idx = 0u64;

    loop {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let n = match file.read(&mut chunk) {
            Ok(0) => break, // EOF
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        stats.bytes.fetch_add(n as u64, Ordering::Relaxed);
        buf.extend_from_slice(&chunk[..n]);

        let (batch, consumed) = frame_and_resync(&mut resolver, &buf, &mut global_block_idx);
        if (!batch.blocks.is_empty() || !batch.errors.is_empty()) && tx.send(batch).is_err() {
            return;
        }
        buf.drain(..consumed);
    }

    // EOF: any bytes still buffered are a real truncation — a block header/body
    // that never completed — so surface it rather than dropping it silently.
    if !buf.is_empty() {
        let _ = tx.send(IngestBatch {
            blocks: Vec::new(),
            errors: vec![DecodeErrorRow {
                global_block_idx,
                category: buf.first().copied().unwrap_or(0),
                message: format!("truncated input: {} trailing byte(s) at EOF", buf.len()),
            }],
        });
    }

    stats.done.store(true, Ordering::Relaxed);
}

/// Streams a pcap/pcapng capture from `file`, de-encapsulating each packet's UDP
/// payload and framing it as one batch — the same one-datagram-per-batch model
/// as the live UDP reader. Any trailing/garbage bytes within a packet are dropped
/// (ASTERIX blocks do not straddle datagrams). The capture is read through a
/// [`CountingReader`] so `stats.bytes` tracks file progress for the load gauge,
/// and the de-encapsulation tally is published to the pcap-specific counters.
/// Sets `stats.done` at end of capture.
fn pcap_reader_loop(
    file: File,
    udp_port: Option<u16>,
    mut resolver: CategoryResolver,
    tx: SyncSender<IngestBatch>,
    stats: Arc<LiveStats>,
    stop: Arc<AtomicBool>,
) {
    // Count raw file bytes as the parser reads them (header + every record), so
    // the load gauge reflects how far through the file we are.
    let counting = CountingReader {
        inner: file,
        stats: Arc::clone(&stats),
    };
    let mut datagrams = match PcapDatagrams::open(Box::new(counting), udp_port) {
        Ok(datagrams) => datagrams,
        Err(err) => {
            let _ = tx.send(IngestBatch {
                blocks: Vec::new(),
                errors: vec![DecodeErrorRow {
                    global_block_idx: 0,
                    category: 0,
                    message: format!("pcap open error: {err}"),
                }],
            });
            stats.done.store(true, Ordering::Relaxed);
            return;
        }
    };

    let mut global_block_idx = 0u64;

    while !stop.load(Ordering::Relaxed) {
        let payload = match datagrams.next_datagram() {
            Some(Ok(payload)) => payload,
            // A container parse error is terminal (the parser cannot resync past
            // a corrupt record): surface it and stop ingesting this capture.
            Some(Err(err)) => {
                publish_pcap_stats(&stats, &datagrams.stats());
                let _ = tx.send(IngestBatch {
                    blocks: Vec::new(),
                    errors: vec![DecodeErrorRow {
                        global_block_idx,
                        category: 0,
                        message: format!("pcap parse error: {err}"),
                    }],
                });
                break;
            }
            None => break, // end of capture
        };

        stats.datagrams.fetch_add(1, Ordering::Relaxed);
        publish_pcap_stats(&stats, &datagrams.stats());

        let (batch, _consumed) = frame_and_resync(&mut resolver, &payload, &mut global_block_idx);
        if (!batch.blocks.is_empty() || !batch.errors.is_empty()) && tx.send(batch).is_err() {
            return;
        }
    }

    publish_pcap_stats(&stats, &datagrams.stats());
    stats.done.store(true, Ordering::Relaxed);
}

/// Publishes the pcap de-encapsulation tally into the shared counters for the UI.
fn publish_pcap_stats(stats: &LiveStats, pcap: &crate::pcap::Stats) {
    stats.pcap_packets.store(pcap.packets, Ordering::Relaxed);
    stats.pcap_non_udp.store(pcap.non_udp, Ordering::Relaxed);
    stats
        .pcap_other_port
        .store(pcap.other_port, Ordering::Relaxed);
    stats
        .pcap_unsupported_link
        .store(pcap.unsupported_link, Ordering::Relaxed);
    stats
        .pcap_truncated
        .store(pcap.truncated, Ordering::Relaxed);
}

/// A [`Read`] adapter that adds every read's byte count to `stats.bytes`, so a
/// streaming parser's file progress is observable by the UI thread.
struct CountingReader<R> {
    inner: R,
    stats: Arc<LiveStats>,
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.stats.bytes.fetch_add(n as u64, Ordering::Relaxed);
        Ok(n)
    }
}

/// Frames `bytes`, decoding each block and **resyncing past corruption**.
///
/// At an aligned boundary the declared length is trusted whenever the framing is
/// plausible (`declared >= 3` and the block fits): a block that decodes is
/// emitted, and a block whose category simply has no codec (an unsupported but
/// well-formed category) is skipped by its length and noted — matching the
/// non-streaming `decode`/`validate` paths, which frame by length and only count
/// the category as unsupported. Only a known-category block that fails to decode
/// (or an implausible length) is taken as real corruption: framing then skips
/// one byte and re-scans for the next block boundary, recording one error per
/// skipped run.
///
/// A block recovered *mid-resync* (not at a known-good boundary) must be
/// **corroborated** before it is trusted: either it ends exactly at the buffer's
/// end, or a second block decodes immediately after it. This stops false
/// positives on non-ASTERIX input — e.g. a text file, where the ubiquitous
/// newline byte (`0x0A` = "CAT010") otherwise fabricates a stream of bogus
/// records. A genuine corrupt-then-valid run still recovers, because the first
/// recovered block is corroborated by the next one in the run.
///
/// Returns the decoded batch and the number of bytes consumed; the unconsumed
/// tail is an aligned block still awaiting bytes (kept for the next read),
/// surfaced as a truncation only at EOF.
fn frame_and_resync(
    resolver: &mut CategoryResolver,
    bytes: &[u8],
    global_block_idx: &mut u64,
) -> (IngestBatch, usize) {
    let mut blocks = Vec::new();
    let mut errors = Vec::new();
    let mut pos = 0usize;
    let mut aligned = true; // at a known-good block boundary (vs. mid-resync)
    let mut skip_start: Option<usize> = None;

    while bytes.len() - pos >= 3 {
        let category = bytes[pos];
        let declared = u16::from_be_bytes([bytes[pos + 1], bytes[pos + 2]]) as usize;
        let fits = declared >= 3 && pos + declared <= bytes.len();

        // Decode into an owned `BlockEntry` (and capture whether the category is
        // known) in a scope that releases the resolver borrow, so the
        // corroboration peek below can borrow the resolver again.
        let codec_is_none;
        let decoded = {
            let codec = resolver.codec(category);
            codec_is_none = codec.is_none();
            if fits {
                codec.and_then(|codec| {
                    let frame = Frame {
                        category,
                        bytes: &bytes[pos..pos + declared],
                    };
                    structural_decode(codec, frame).ok()
                })
            } else {
                None
            }
        };

        if let Some(mut entry) = decoded {
            // Trust an aligned block immediately; a block recovered mid-resync
            // needs corroboration (ends the buffer, or another block follows) so
            // a lone accidental decode in garbage isn't mistaken for real data.
            let corroborated = aligned
                || pos + declared == bytes.len()
                || block_decodes_at(resolver, bytes, pos + declared);
            if corroborated {
                // A real, decodable block. Flush any preceding resync run first
                // so its error row gets its own index, then stamp the block.
                if let Some(start) = skip_start.take() {
                    errors.push(resync_error(bytes, start, pos, global_block_idx));
                }
                entry.global_block_idx = *global_block_idx;
                *global_block_idx += 1;
                blocks.push(Arc::new(entry));
                pos += declared;
                aligned = true;
                continue;
            }
            // Uncorroborated: treat as garbage and keep scanning byte-by-byte.
            skip_start.get_or_insert(pos);
            pos += 1;
            aligned = false;
            continue;
        }

        // Aligned boundary, plausible length, no codec for this category: almost
        // certainly a well-formed block of an unsupported category. Trust the
        // length and skip the whole block rather than shredding it byte-by-byte
        // and mislabeling it as corruption. (`aligned` implies no pending resync
        // run here, so there's nothing to flush.)
        if aligned && fits && codec_is_none {
            errors.push(unsupported_block_error(
                category,
                pos,
                declared,
                global_block_idx,
            ));
            pos += declared;
            continue;
        }

        // An aligned block that simply needs more bytes: stop and wait.
        if aligned && declared >= 3 && pos + declared > bytes.len() {
            break;
        }

        // Misaligned or garbage: skip one byte and keep scanning.
        skip_start.get_or_insert(pos);
        pos += 1;
        aligned = false;
    }

    if let Some(start) = skip_start.take() {
        errors.push(resync_error(bytes, start, pos, global_block_idx));
    }
    (IngestBatch { blocks, errors }, pos)
}

/// Whether a block structurally decodes at offset `p` — the corroboration test
/// for a mid-resync recovery. Cheap (no `BlockEntry` is built); an unknown
/// category does not count as corroboration.
fn block_decodes_at(resolver: &mut CategoryResolver, bytes: &[u8], p: usize) -> bool {
    if bytes.len() < p + 3 {
        return false;
    }
    let category = bytes[p];
    let declared = u16::from_be_bytes([bytes[p + 1], bytes[p + 2]]) as usize;
    if declared < 3 || p + declared > bytes.len() {
        return false;
    }
    match resolver.codec(category) {
        Some(codec) => codec.decode_view_block(&bytes[p..p + declared]).is_ok(),
        None => false,
    }
}

/// Builds one error row summarizing a skipped (resynced) byte run.
fn resync_error(
    bytes: &[u8],
    start: usize,
    end: usize,
    global_block_idx: &mut u64,
) -> DecodeErrorRow {
    let gbi = *global_block_idx;
    *global_block_idx += 1;
    DecodeErrorRow {
        global_block_idx: gbi,
        category: bytes.get(start).copied().unwrap_or(0),
        message: format!(
            "resync: skipped {} corrupt byte(s) at offset {start}",
            end - start
        ),
    }
}

/// Builds one error row for a well-formed block whose category has no codec,
/// skipped by its declared length so framing stays aligned.
fn unsupported_block_error(
    category: u8,
    offset: usize,
    declared: usize,
    global_block_idx: &mut u64,
) -> DecodeErrorRow {
    let gbi = *global_block_idx;
    *global_block_idx += 1;
    DecodeErrorRow {
        global_block_idx: gbi,
        category,
        message: format!(
            "skipped {declared}-byte block: no codec for CAT{category:03} at offset {offset}"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asterix::CodecCache;
    use crate::tui::decode::CategoryResolver;

    /// A minimal, real one-record CAT048 block (same shape as the fixtures in
    /// `tests/decode.rs`).
    fn cat48_block() -> Vec<u8> {
        let codec = rusterix::untyped::latest(48).expect("bind CAT048");
        let mut r = codec.record_builder();
        r.set_item_raw(1, [0x31, 0x90]).unwrap(); // FRN 1: Data Source Identifier
        r.set_item_raw(2, [0x00, 0x0F, 0x96]).unwrap(); // FRN 2: Time of Day
        codec
            .encode_block(&[r.build()])
            .expect("encode CAT048 block")
    }

    /// A well-formed block header for an unsupported category, with `payload`.
    fn unsupported_block(category: u8, payload: &[u8]) -> Vec<u8> {
        let len = (payload.len() + 3) as u16;
        let mut v = vec![category];
        v.extend_from_slice(&len.to_be_bytes());
        v.extend_from_slice(payload);
        v
    }

    #[test]
    fn skips_unsupported_category_by_length_and_stays_aligned() {
        // CAT099 isn't in the generated registry. A well-formed CAT099 block
        // ahead of a real CAT048 block must be skipped by its declared length
        // (recorded, not byte-shredded as corruption); the CAT048 block then
        // still decodes — i.e. framing stayed aligned.
        let mut bytes = unsupported_block(99, &[0xDE, 0xAD, 0xBE, 0xEF]);
        bytes.extend_from_slice(&cat48_block());

        let mut resolver = CategoryResolver::Auto(CodecCache::new());
        let mut gbi = 0;
        let (batch, consumed) = frame_and_resync(&mut resolver, &bytes, &mut gbi);

        assert_eq!(consumed, bytes.len(), "both blocks consumed");
        assert_eq!(batch.blocks.len(), 1, "only the CAT048 block decodes");
        assert_eq!(batch.blocks[0].category, 48);
        assert_eq!(batch.errors.len(), 1);
        assert!(
            batch.errors[0].message.contains("CAT099"),
            "got: {}",
            batch.errors[0].message
        );
        // Distinct indices: skipped block #0, decoded block #1 (no collision).
        assert_eq!(batch.errors[0].global_block_idx, 0);
        assert_eq!(batch.blocks[0].global_block_idx, 1);
    }

    #[test]
    fn incomplete_aligned_block_waits_for_more_bytes() {
        // A CAT048 block missing its last byte is aligned but not yet complete,
        // so framing consumes nothing and reports nothing — the caller keeps the
        // tail for the next read (and only flags it as truncation at EOF).
        let mut cat48 = cat48_block();
        cat48.pop();

        let mut resolver = CategoryResolver::Auto(CodecCache::new());
        let mut gbi = 0;
        let (batch, consumed) = frame_and_resync(&mut resolver, &cat48, &mut gbi);

        assert_eq!(
            consumed, 0,
            "aligned-but-incomplete block kept for next read"
        );
        assert!(batch.blocks.is_empty());
        assert!(batch.errors.is_empty());
        assert_eq!(gbi, 0, "no index consumed for an unfinished block");
    }

    /// A well-formed CAT048 header with a fitting length but a corrupt body, so
    /// it fails to decode — used to push framing into resync (byte-skipping).
    fn corrupt_cat48() -> Vec<u8> {
        // category 48, declared length 5, body 0xFFFF (an FSPEC that never ends).
        vec![0x30, 0x00, 0x05, 0xFF, 0xFF]
    }

    #[test]
    fn corrupt_then_valid_run_recovers_both_blocks() {
        // Corruption followed by a run of two real CAT048 blocks: the first
        // recovered block is mid-resync, but it's corroborated by the second
        // block that decodes right after it, so both are emitted.
        let mut bytes = corrupt_cat48();
        bytes.extend_from_slice(&cat48_block());
        bytes.extend_from_slice(&cat48_block());

        let mut resolver = CategoryResolver::Auto(CodecCache::new());
        let mut gbi = 0;
        let (batch, consumed) = frame_and_resync(&mut resolver, &bytes, &mut gbi);

        assert_eq!(consumed, bytes.len());
        assert_eq!(batch.blocks.len(), 2, "both real blocks recovered");
        assert!(batch.blocks.iter().all(|b| b.category == 48));
        assert!(
            !batch.errors.is_empty(),
            "the skipped corrupt prefix is reported"
        );
    }

    #[test]
    fn recovered_block_at_buffer_end_is_kept() {
        // Corruption then a single real CAT048 block that ends the buffer: with
        // no following block, end-of-buffer is itself the corroboration.
        let mut bytes = corrupt_cat48();
        bytes.extend_from_slice(&cat48_block());

        let mut resolver = CategoryResolver::Auto(CodecCache::new());
        let mut gbi = 0;
        let (batch, _consumed) = frame_and_resync(&mut resolver, &bytes, &mut gbi);

        assert_eq!(batch.blocks.len(), 1, "trailing recovered block is kept");
        assert_eq!(batch.blocks[0].category, 48);
    }

    #[test]
    fn uncorroborated_recovery_in_garbage_is_suppressed() {
        // A lone block that only decodes by accident inside garbage (no real
        // block follows, and it isn't at the buffer end) is NOT trusted — this
        // is what stops non-ASTERIX input (e.g. text, where 0x0A reads as a
        // "CAT010" block start) from fabricating a stream of bogus records.
        let mut bytes = corrupt_cat48();
        bytes.extend_from_slice(&cat48_block());
        bytes.extend_from_slice(&corrupt_cat48());

        let mut resolver = CategoryResolver::Auto(CodecCache::new());
        let mut gbi = 0;
        let (batch, _consumed) = frame_and_resync(&mut resolver, &bytes, &mut gbi);

        assert!(
            batch.blocks.is_empty(),
            "an uncorroborated mid-garbage decode must not be emitted, got {} block(s)",
            batch.blocks.len()
        );
    }

    #[test]
    fn counting_reader_tracks_bytes_read() {
        use std::io::Read;

        let stats = Arc::new(LiveStats::default());
        let data = vec![0u8; 100];
        let mut reader = CountingReader {
            inner: std::io::Cursor::new(data),
            stats: Arc::clone(&stats),
        };

        let mut buf = [0u8; 40];
        assert_eq!(reader.read(&mut buf).unwrap(), 40);
        assert_eq!(stats.bytes.load(Ordering::Relaxed), 40);

        let mut rest = Vec::new();
        reader.read_to_end(&mut rest).unwrap();
        assert_eq!(stats.bytes.load(Ordering::Relaxed), 100, "counts all reads");
    }

    #[test]
    fn publish_pcap_stats_mirrors_into_shared_counters() {
        let stats = LiveStats::default();
        let pcap = crate::pcap::Stats {
            packets: 12,
            datagrams: 9,
            non_udp: 2,
            other_port: 1,
            unsupported_link: 0,
            truncated: true,
        };
        publish_pcap_stats(&stats, &pcap);

        assert_eq!(stats.pcap_packets.load(Ordering::Relaxed), 12);
        assert_eq!(stats.pcap_non_udp.load(Ordering::Relaxed), 2);
        assert_eq!(stats.pcap_other_port.load(Ordering::Relaxed), 1);
        assert_eq!(stats.pcap_unsupported_link.load(Ordering::Relaxed), 0);
        assert!(stats.pcap_truncated.load(Ordering::Relaxed));
    }
}
