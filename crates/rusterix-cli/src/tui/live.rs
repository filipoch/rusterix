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
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::thread::JoinHandle;

use crate::asterix::Frame;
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
    pub bytes: AtomicU64,
    pub datagrams: AtomicU64,
    /// Set by a file reader when it reaches EOF (always false for UDP).
    pub done: AtomicBool,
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
    let mut buf = [0u8; 65536];
    let mut global_block_idx = 0u64;

    while !stop.load(Ordering::Relaxed) {
        let n = match socket.recv_from(&mut buf) {
            Ok((n, _src)) => n,
            // Read timeout: loop back to check the stop flag.
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                continue;
            }
            Err(_) => continue,
        };

        stats.bytes.fetch_add(n as u64, Ordering::Relaxed);
        stats.datagrams.fetch_add(1, Ordering::Relaxed);

        // One datagram → one batch (typically a handful of blocks). Any
        // trailing/garbage bytes within the datagram are dropped (blocks don't
        // straddle datagrams).
        let (batch, _consumed) = frame_and_resync(&mut resolver, &buf[..n], &mut global_block_idx);
        // Receiver gone (UI exited): stop reading.
        if (!batch.blocks.is_empty() || !batch.errors.is_empty()) && tx.send(batch).is_err() {
            return;
        }
    }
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

/// Frames `bytes`, decoding each block and **resyncing past corruption**.
///
/// A block's declared length is trusted only when the block actually decodes
/// (known category + successful structural decode). Otherwise the byte is
/// assumed misaligned: framing skips one byte and re-scans for the next real
/// block boundary, recording one error per skipped run. Returns the decoded
/// batch and the number of bytes consumed; the unconsumed tail is an aligned
/// block still awaiting bytes (kept for the next read), and is surfaced as a
/// truncation only at EOF.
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

        let decoded = if declared >= 3 && pos + declared <= bytes.len() {
            resolver.codec(category).and_then(|codec| {
                let frame = Frame {
                    category,
                    bytes: &bytes[pos..pos + declared],
                };
                structural_decode(codec, frame, *global_block_idx).ok()
            })
        } else {
            None
        };

        match decoded {
            Some(entry) => {
                if let Some(start) = skip_start.take() {
                    errors.push(resync_error(bytes, start, pos, global_block_idx));
                }
                blocks.push(Arc::new(entry));
                *global_block_idx += 1;
                pos += declared;
                aligned = true;
            }
            // An aligned block that simply needs more bytes: stop and wait.
            None if aligned && declared >= 3 && pos + declared > bytes.len() => break,
            // Misaligned or garbage: skip one byte and keep scanning.
            None => {
                skip_start.get_or_insert(pos);
                pos += 1;
                aligned = false;
            }
        }
    }

    if let Some(start) = skip_start.take() {
        errors.push(resync_error(bytes, start, pos, global_block_idx));
    }
    (IngestBatch { blocks, errors }, pos)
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
