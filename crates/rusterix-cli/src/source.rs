//! Input sources: finite file reads and live UDP (incl. IPv4 multicast).

use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use crate::asterix::{self, BlockHandler, StopReason};
use crate::error::CliError;

/// A resolved input for the non-TUI data commands: a finite file buffer or a
/// live UDP feed.
pub enum Input {
    /// Whole-file bytes.
    File(Vec<u8>),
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

/// Reads all bytes from a path, mapping I/O errors to [`CliError::Io`].
pub fn read_file(path: &Path) -> Result<Vec<u8>, CliError> {
    std::fs::read(path).map_err(|source| CliError::Io {
        path: path.to_path_buf(),
        source,
    })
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
