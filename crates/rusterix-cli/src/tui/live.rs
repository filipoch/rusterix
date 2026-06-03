//! Live UDP ingest: a background reader thread that frames and structurally
//! decodes datagrams, sending blocks to the UI thread over a channel.
//!
//! UDP framing assumption: each datagram carries one or more *complete* ASTERIX
//! blocks and never splits a block across datagrams, so no cross-datagram tail
//! buffering is needed. (Flagged in the plan to confirm against a real feed.)

use std::net::UdpSocket;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use crate::asterix::Frames;
use crate::tui::decode::{CategoryResolver, structural_decode};
use crate::tui::state::{BlockEntry, DecodeErrorRow};

/// Running byte/datagram counters, shared between reader and UI.
#[derive(Default)]
pub struct LiveStats {
    pub bytes: AtomicU64,
    pub datagrams: AtomicU64,
}

/// A decoded ingest event from the reader thread.
pub enum IngestMsg {
    Block(Arc<BlockEntry>),
    Error(DecodeErrorRow),
}

/// Handle to the live reader: the receive end, shared stats, and the thread.
/// Dropping it stops and joins the reader.
pub struct LiveSource {
    pub rx: Receiver<IngestMsg>,
    pub stats: Arc<LiveStats>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl LiveSource {
    /// Spawns the reader thread for `socket`, decoding with `resolver`.
    pub fn spawn(socket: UdpSocket, resolver: CategoryResolver) -> Self {
        let (tx, rx) = channel();
        let stats = Arc::new(LiveStats::default());
        let stop = Arc::new(AtomicBool::new(false));

        let handle = {
            let stats = Arc::clone(&stats);
            let stop = Arc::clone(&stop);
            std::thread::Builder::new()
                .name("rusterix-udp-reader".into())
                .spawn(move || reader_loop(socket, resolver, tx, stats, stop))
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
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn reader_loop(
    socket: UdpSocket,
    mut resolver: CategoryResolver,
    tx: Sender<IngestMsg>,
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

        let mut frames = Frames::new(&buf[..n]);
        for frame in frames.by_ref() {
            let msg = match resolver.codec(frame.category) {
                Some(codec) => match structural_decode(codec, frame, global_block_idx) {
                    Ok(entry) => IngestMsg::Block(Arc::new(entry)),
                    Err(err) => IngestMsg::Error(DecodeErrorRow {
                        global_block_idx,
                        category: frame.category,
                        message: err.to_string(),
                    }),
                },
                None => IngestMsg::Error(DecodeErrorRow {
                    global_block_idx,
                    category: frame.category,
                    message: format!("no codec for category {}", frame.category),
                }),
            };
            global_block_idx += 1;
            // Receiver gone (UI exited): stop reading.
            if tx.send(msg).is_err() {
                return;
            }
        }
    }
}
