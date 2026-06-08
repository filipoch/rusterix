//! Input sources: finite file reads and live UDP (incl. IPv4 multicast).

use std::io::Cursor;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use crate::asterix::{self, BlockHandler, Frames, StopReason};
use crate::error::CliError;
use crate::pcap;

/// A resolved input for the non-TUI data commands: a finite file buffer, a list
/// of datagrams extracted from a capture, or a live UDP feed.
pub enum Input {
    /// Whole-file bytes (raw concatenated ASTERIX blocks).
    File(Vec<u8>),
    /// Per-packet ASTERIX payloads extracted from a pcap/pcapng capture. Each is
    /// framed independently, exactly like a UDP datagram.
    Datagrams(Vec<Vec<u8>>),
    /// A bound socket plus a shared stop flag (set by the Ctrl-C handler) and the
    /// feed address for labelling.
    Live(Live),
}

/// A live UDP feed and the flag that stops reading it.
pub struct Live {
    pub socket: UdpSocket,
    pub stop: Arc<AtomicBool>,
    pub addr: String,
}

impl Input {
    pub fn is_live(&self) -> bool {
        matches!(self, Input::Live(_))
    }

    /// Total ASTERIX bytes the input represents (0 for a live feed, whose size
    /// is not known up front).
    pub fn byte_len(&self) -> usize {
        match self {
            Input::File(bytes) => bytes.len(),
            Input::Datagrams(datagrams) => datagrams.iter().map(Vec::len).sum(),
            Input::Live(_) => 0,
        }
    }

    /// The independent ASTERIX block buffers to frame: one for a raw file, one
    /// per packet for a capture. Lets the finite commands (`validate`, `rewrite`,
    /// `extract`) frame each datagram on its own boundary. Empty for a live feed
    /// (those commands never build one).
    pub fn block_buffers(&self) -> Vec<&[u8]> {
        match self {
            Input::File(bytes) => vec![bytes.as_slice()],
            Input::Datagrams(datagrams) => datagrams.iter().map(Vec::as_slice).collect(),
            Input::Live(_) => Vec::new(),
        }
    }
}

/// What driving an [`Input`] to completion produced, with the file/live split
/// hidden: bytes consumed, why framing stopped, and (live only) the count of
/// datagrams that didn't frame cleanly.
#[derive(Debug, Clone)]
pub struct DriveOutcome {
    pub consumed: usize,
    pub stop: StopReason,
    pub datagram_errors: u64,
}

/// Drives a resolved input through `handler`, hiding the file vs. live split.
/// `duration` bounds a live feed (ignored for files); a file always frames to
/// completion.
pub fn drive(
    input: &Input,
    duration: Option<Duration>,
    handler: &mut impl BlockHandler,
) -> DriveOutcome {
    match input {
        Input::File(bytes) => {
            let (consumed, stop) = asterix::drive_file(bytes, handler);
            DriveOutcome {
                consumed,
                stop,
                datagram_errors: 0,
            }
        }
        Input::Datagrams(datagrams) => {
            let (consumed, datagram_errors) = drive_datagrams(datagrams, handler);
            DriveOutcome {
                consumed,
                stop: StopReason::Complete,
                datagram_errors,
            }
        }
        Input::Live(live) => {
            let deadline = duration.map(|d| Instant::now() + d);
            let report = asterix::drive_udp(&live.socket, &live.stop, deadline, handler);
            DriveOutcome {
                consumed: report.received,
                stop: StopReason::Complete,
                datagram_errors: report.malformed_datagrams,
            }
        }
    }
}

/// Frames a list of capture-extracted datagrams, handing each complete block to
/// `handler`. Like the live UDP path, each datagram is framed independently (a
/// snaplen-truncated tail is dropped per packet, not bled into the next), and a
/// datagram that does not end on a clean block boundary is counted. Returns the
/// total bytes consumed and the count of such malformed datagrams.
fn drive_datagrams(datagrams: &[Vec<u8>], handler: &mut impl BlockHandler) -> (usize, u64) {
    let mut consumed = 0usize;
    let mut malformed = 0u64;
    for datagram in datagrams {
        let mut frames = Frames::new(datagram);
        let mut stopped = false;
        for frame in frames.by_ref() {
            if handler.on_block(frame.category, frame.bytes).is_break() {
                stopped = true;
                break;
            }
        }
        consumed += frames.consumed();
        if stopped {
            break;
        }
        if !matches!(frames.stop_reason(), StopReason::Complete) {
            malformed += 1;
        }
    }
    (consumed, malformed)
}

/// Whether a finite (file/capture) walk hit bad data: a decode failure, a
/// capture datagram that didn't frame cleanly, a truncated capture container, or
/// a stream that didn't end on a clean block boundary. Callers gate this on
/// "not live" — a live feed makes no all-clean claim about its stream.
pub fn finite_bad_input(
    stop: &StopReason,
    decode_failures: u64,
    datagram_errors: u64,
    pcap_truncated: bool,
) -> bool {
    decode_failures > 0
        || datagram_errors > 0
        || pcap_truncated
        || !matches!(stop, StopReason::Complete)
}

/// Reads all bytes from a path, mapping I/O errors to [`CliError::Io`].
pub fn read_file(path: &Path) -> Result<Vec<u8>, CliError> {
    std::fs::read(path).map_err(|source| CliError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Reads a finite input path as ASTERIX blocks, transparently de-encapsulating a
/// pcap/pcapng capture (auto-detected by magic number) into per-packet
/// datagrams. For a raw ASTERIX file the bytes are returned as-is.
///
/// On a capture, also returns the extraction [`pcap::Stats`] for the summary.
pub fn read_blocks(
    path: &Path,
    udp_port: Option<u16>,
) -> Result<(Input, Option<pcap::Stats>), CliError> {
    let bytes = read_file(path)?;
    if pcap::detect(&bytes).is_some() {
        let (datagrams, stats) = extract_datagrams(bytes, udp_port)?;
        Ok((Input::Datagrams(datagrams), Some(stats)))
    } else {
        Ok((Input::File(bytes), None))
    }
}

/// Drains every ASTERIX datagram out of an in-memory capture.
///
/// A container parse error part-way through (a truncated or corrupt file) stops
/// extraction but keeps the datagrams read so far; the returned [`pcap::Stats`]
/// flags it as `truncated` so callers can report it and set a non-zero exit
/// code. Only a failure to parse the capture *header* is a hard error.
fn extract_datagrams(
    bytes: Vec<u8>,
    udp_port: Option<u16>,
) -> Result<(Vec<Vec<u8>>, pcap::Stats), CliError> {
    let mut source = pcap::PcapDatagrams::open(Box::new(Cursor::new(bytes)), udp_port)?;
    let mut datagrams = Vec::new();
    loop {
        match source.next_datagram() {
            Some(Ok(datagram)) => datagrams.push(datagram),
            // Terminal parse error: `stats.truncated` is set; salvage the prefix.
            Some(Err(_)) => break,
            None => break,
        }
    }
    Ok((datagrams, source.stats()))
}

/// Binds a UDP socket for receiving an ASTERIX feed.
///
/// If `addr`'s IP is an IPv4 multicast group, binds to `0.0.0.0:<port>` and
/// joins the group on `interface`; otherwise binds directly to `addr`. A read
/// timeout lets the reader thread observe a stop request.
pub fn bind_udp(addr: &str, interface: &str) -> Result<UdpSocket, CliError> {
    let dest: SocketAddrV4 = addr.parse().map_err(|_| {
        CliError::Other(format!(
            "invalid UDP address `{addr}` (want IPv4 host:port)"
        ))
    })?;
    let iface: Ipv4Addr = interface
        .parse()
        .map_err(|_| CliError::Other(format!("invalid interface `{interface}` (want IPv4)")))?;

    let socket = if dest.ip().is_multicast() {
        // Bind to the wildcard on the group's port so the OS delivers the group.
        let socket = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, dest.port()))
            .map_err(|e| {
                CliError::Other(format!("failed to bind UDP port {}: {e}", dest.port()))
            })?;
        socket
            .join_multicast_v4(dest.ip(), &iface)
            .map_err(|e| CliError::Other(format!("failed to join multicast {dest}: {e}")))?;
        socket
    } else {
        UdpSocket::bind(dest)
            .map_err(|e| CliError::Other(format!("failed to bind UDP {dest}: {e}")))?
    };

    socket
        .set_read_timeout(Some(Duration::from_millis(500)))
        .map_err(|e| CliError::Other(format!("failed to set UDP read timeout: {e}")))?;
    Ok(socket)
}

/// Whether `addr` (an `ip:port`) targets an IPv4 multicast group.
pub fn is_multicast(addr: &str) -> Option<bool> {
    addr.parse::<SocketAddrV4>()
        .ok()
        .map(|a| a.ip().is_multicast())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_multicast() {
        assert_eq!(is_multicast("239.1.2.3:30003"), Some(true));
        assert_eq!(is_multicast("224.0.0.1:1234"), Some(true));
    }

    #[test]
    fn detects_unicast() {
        assert_eq!(is_multicast("192.168.1.10:30003"), Some(false));
        assert_eq!(is_multicast("0.0.0.0:30003"), Some(false));
    }

    #[test]
    fn rejects_non_addr() {
        assert_eq!(is_multicast("not-an-addr"), None);
        assert_eq!(is_multicast("239.1.2.3"), None); // no port
    }
}
