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

use crate::asterix::{Frames, StopReason};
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

        // One datagram → one batch (typically a handful of blocks).
        let batch = decode_frames(&mut resolver, &buf[..n], &mut global_block_idx).0;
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

    let mut malformed = false;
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

        let (batch, consumed, stop_reason) =
            decode_frames(&mut resolver, &buf, &mut global_block_idx);
        if (!batch.blocks.is_empty() || !batch.errors.is_empty()) && tx.send(batch).is_err() {
            return;
        }
        buf.drain(..consumed);
        if matches!(stop_reason, StopReason::Malformed { .. }) {
            malformed = true;
            break; // stop at the first malformed block (no resync yet)
        }
    }

    // EOF: any bytes still buffered are a real truncation (a block header/body
    // that never completed), so surface it rather than dropping it silently.
    // (Skip when we stopped on a malformed block: that was already reported.)
    if !malformed && !buf.is_empty() {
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

/// Frames `bytes`, structurally decoding each complete block into a batch.
/// Returns the batch, the consumed byte count, and why framing stopped.
///
/// A malformed block is surfaced as a [`DecodeErrorRow`] in the batch (so it is
/// visible in the UI error log, not silently dropped). A trailing incomplete
/// tail is *not* reported here: during streaming it is expected and retried once
/// more bytes arrive; the caller decides whether it is a real truncation (EOF).
fn decode_frames(
    resolver: &mut CategoryResolver,
    bytes: &[u8],
    global_block_idx: &mut u64,
) -> (IngestBatch, usize, StopReason) {
    let mut blocks = Vec::new();
    let mut errors = Vec::new();
    let mut frames = Frames::new(bytes);

    for frame in frames.by_ref() {
        let gbi = *global_block_idx;
        *global_block_idx += 1;
        match resolver.codec(frame.category) {
            Some(codec) => match structural_decode(codec, frame, gbi) {
                Ok(entry) => blocks.push(Arc::new(entry)),
                Err(err) => errors.push(DecodeErrorRow {
                    global_block_idx: gbi,
                    category: frame.category,
                    message: err.to_string(),
                }),
            },
            None => errors.push(DecodeErrorRow {
                global_block_idx: gbi,
                category: frame.category,
                message: format!("no codec for category {}", frame.category),
            }),
        }
    }

    let consumed = frames.consumed();
    let stop = frames.stop_reason().clone();
    // A malformed length halts framing without yielding a block; record it so
    // the corruption is visible rather than silently swallowed.
    if let StopReason::Malformed { offset, declared } = stop {
        let gbi = *global_block_idx;
        *global_block_idx += 1;
        errors.push(DecodeErrorRow {
            global_block_idx: gbi,
            category: bytes.get(offset).copied().unwrap_or(0),
            message: format!("malformed block: declared length {declared} < 3-byte header"),
        });
    }
    (IngestBatch { blocks, errors }, consumed, stop)
}
