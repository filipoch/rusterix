//! pcap/pcapng de-encapsulation: extract ASTERIX-over-UDP payloads from a packet
//! capture so the `file`, `decode`, and `validate` commands accept captures as
//! well as raw ASTERIX block streams.
//!
//! A capture is treated as a *recorded UDP feed*: each captured packet's UDP
//! payload is "one or more complete ASTERIX blocks" — the same assumption the
//! live UDP reader makes — so the extracted payloads replay through the existing
//! per-datagram framing unchanged.
//!
//! Only the common path is decoded: Ethernet (incl. VLAN tags), raw IP, BSD
//! loopback, and Linux "cooked" link layers, over IPv4/IPv6, carrying UDP.
//! Anything else (non-UDP, IP fragments, exotic link types) is counted and
//! skipped, never fatal.

use std::io::{Cursor, Read};

use pcap_file::DataLink;
use pcap_file::pcap::PcapReader;
use pcap_file::pcapng::{Block, PcapNgReader};
use serde_json::{Value, json};

use crate::error::{CliError, CliResult};

/// The core human phrase for a truncated/corrupt capture, shared by every
/// command's warning line (some append a "; wrote salvaged prefix" suffix).
pub const TRUNCATED_WARNING: &str = "capture truncated (incomplete or corrupt pcap)";

/// Which capture container a byte stream is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PcapKind {
    /// Classic libpcap (`.pcap`).
    Classic,
    /// pcapng (`.pcapng`).
    Ng,
}

/// Classic pcap magic numbers (microsecond and nanosecond, both byte orders).
///
/// Stored as the on-disk byte sequence. The 32-bit magics are `0xA1B2C3D4`
/// (microsecond) and `0xA1B23C4D` (nanosecond); a little-endian writer emits
/// them byte-reversed.
const PCAP_MAGICS: [[u8; 4]; 4] = [
    [0xA1, 0xB2, 0xC3, 0xD4], // microsecond, big-endian
    [0xD4, 0xC3, 0xB2, 0xA1], // microsecond, little-endian
    [0xA1, 0xB2, 0x3C, 0x4D], // nanosecond, big-endian
    [0x4D, 0x3C, 0xB2, 0xA1], // nanosecond, little-endian
];

/// pcapng Section Header Block type — the first 4 bytes of any pcapng file.
const PCAPNG_MAGIC: [u8; 4] = [0x0A, 0x0D, 0x0D, 0x0A];

/// Detects a capture container from the leading bytes of a file.
///
/// Returns `None` for raw ASTERIX (or anything else): the magics above do not
/// collide with a plausible ASTERIX block header (a small category byte followed
/// by a 2-byte block length).
pub fn detect(start: &[u8]) -> Option<PcapKind> {
    let head: [u8; 4] = start.get(..4)?.try_into().ok()?;
    if head == PCAPNG_MAGIC {
        return Some(PcapKind::Ng);
    }
    if PCAP_MAGICS.contains(&head) {
        return Some(PcapKind::Classic);
    }
    None
}

/// Tally of what de-encapsulation saw, surfaced in command summaries.
#[derive(Debug, Default, Clone, Copy)]
pub struct Stats {
    /// Packet records read from the container.
    pub packets: u64,
    /// UDP payloads emitted as ASTERIX datagrams.
    pub datagrams: u64,
    /// Packets dropped because they were not IPv4/IPv6 UDP (or were fragments).
    pub non_udp: u64,
    /// UDP packets dropped by the `--udp-port` filter.
    pub other_port: u64,
    /// Packets on an unsupported link-layer type (or an unknown interface).
    pub unsupported_link: u64,
    /// The capture ended on a container parse error (a truncated or corrupt
    /// file): packets read before it are still usable, but the tail was lost.
    pub truncated: bool,
}

impl Stats {
    /// A one-line human summary, e.g. `1024 packets, 1000 datagrams (20 non-UDP,
    /// 4 other-port)`.
    pub fn summary(&self) -> String {
        let mut notes = Vec::new();
        if self.non_udp > 0 {
            notes.push(format!("{} non-UDP", self.non_udp));
        }
        if self.other_port > 0 {
            notes.push(format!("{} other-port", self.other_port));
        }
        if self.unsupported_link > 0 {
            notes.push(format!("{} unsupported-link", self.unsupported_link));
        }
        let tail = if notes.is_empty() {
            String::new()
        } else {
            format!(" ({})", notes.join(", "))
        };
        let truncated = if self.truncated {
            " — capture truncated"
        } else {
            ""
        };
        format!(
            "{} packets, {} datagrams{tail}{truncated}",
            self.packets, self.datagrams
        )
    }

    /// JSON projection of the de-encapsulation tally, surfaced in the structured
    /// command outputs so a non-zero exit (e.g. `truncated`) is explained there
    /// too, not only in the text header.
    pub fn to_json(self) -> Value {
        json!({
            "packets": self.packets,
            "datagrams": self.datagrams,
            "non_udp": self.non_udp,
            "other_port": self.other_port,
            "unsupported_link": self.unsupported_link,
            "truncated": self.truncated,
        })
    }
}

/// The underlying container reader, with the link-layer context it needs.
enum Reader {
    Classic {
        reader: PcapReader<Box<dyn Read + Send>>,
        datalink: DataLink,
    },
    Ng {
        reader: PcapNgReader<Box<dyn Read + Send>>,
        /// Link type per interface id, filled from Interface Description Blocks
        /// as they are read (each precedes its packets in the same section).
        links: Vec<DataLink>,
    },
}

/// A streaming extractor of UDP payloads (ASTERIX datagrams) from a capture.
///
/// Constructed from any reader; [`next_datagram`](Self::next_datagram) yields one
/// ASTERIX datagram per call, transparently skipping (and counting) packets that
/// are not ASTERIX-over-UDP.
pub struct PcapDatagrams {
    reader: Reader,
    port: Option<u16>,
    stats: Stats,
    /// Set once the container reader hits EOF or a parse error. The container
    /// parser does not advance past a bad record, so a parse error must be
    /// terminal — otherwise a caller that retries would spin forever re-parsing
    /// the same bytes.
    done: bool,
}

impl PcapDatagrams {
    /// Opens a capture from `reader`, parsing its header.
    ///
    /// `port`, when set, keeps only UDP packets whose destination port matches.
    /// Returns [`CliError`] if the stream is not a pcap/pcapng capture or its
    /// header is unreadable.
    pub fn open(reader: Box<dyn Read + Send>, port: Option<u16>) -> CliResult<Self> {
        // Peek the 4-byte magic, then splice it back in front of the stream so
        // the container parser sees a complete header. Re-reading the magic here
        // (rather than requiring a seekable reader) keeps file and in-memory
        // callers uniform.
        let mut reader = reader;
        let mut magic = [0u8; 4];
        read_exact_eof(&mut reader, &mut magic)
            .map_err(|e| CliError::Other(format!("reading capture header: {e}")))?;
        let kind =
            detect(&magic).ok_or_else(|| CliError::Usage("not a pcap/pcapng capture".into()))?;
        let stream: Box<dyn Read + Send> = Box::new(Cursor::new(magic.to_vec()).chain(reader));

        let reader = match kind {
            PcapKind::Classic => {
                let reader = PcapReader::new(stream)?;
                let datalink = reader.header().datalink;
                Reader::Classic { reader, datalink }
            }
            PcapKind::Ng => Reader::Ng {
                reader: PcapNgReader::new(stream)?,
                links: Vec::new(),
            },
        };
        Ok(Self {
            reader,
            port,
            stats: Stats::default(),
            done: false,
        })
    }

    /// The running extraction tally.
    pub fn stats(&self) -> Stats {
        self.stats
    }

    /// Returns the next ASTERIX datagram (a UDP payload), or `None` at end of
    /// capture. Non-UDP, filtered-port, and unsupported-link packets are skipped
    /// and counted in [`stats`](Self::stats).
    ///
    /// A container parse error is returned once and is terminal: every later call
    /// returns `None`. The capture cannot be resynced (unlike ASTERIX framing),
    /// so reading stops at the first corrupt record.
    pub fn next_datagram(&mut self) -> Option<CliResult<Vec<u8>>> {
        if self.done {
            return None;
        }
        loop {
            let raw = match self.next_raw() {
                Some(Ok(raw)) => raw,
                Some(Err(e)) => {
                    self.done = true;
                    self.stats.truncated = true;
                    return Some(Err(e));
                }
                None => {
                    self.done = true;
                    return None;
                }
            };
            self.stats.packets += 1;
            match classify(raw.datalink, &raw.data, self.port) {
                Classified::Emit(payload) => {
                    self.stats.datagrams += 1;
                    return Some(Ok(payload));
                }
                Classified::Skip(Skip::NonUdp) => self.stats.non_udp += 1,
                Classified::Skip(Skip::OtherPort) => self.stats.other_port += 1,
                Classified::Skip(Skip::UnsupportedLink) => self.stats.unsupported_link += 1,
            }
        }
    }

    /// Pulls the next raw packet's link-layer bytes, copied out so no borrow of
    /// the reader is held by the caller. Interface Description Blocks update the
    /// per-interface link table, and a new Section Header resets it (interface
    /// ids are section-scoped); both are skipped (they carry no packet data).
    fn next_raw(&mut self) -> Option<CliResult<RawPacket>> {
        match &mut self.reader {
            Reader::Classic { reader, datalink } => {
                let datalink = *datalink;
                // Use the *raw* packet API: it returns the captured bytes without
                // validating packet metadata, so snaplen-truncated packets
                // (orig_len > snaplen) are not rejected before `strip_udp` can
                // clamp to what was captured.
                let packet = match reader.next_raw_packet()? {
                    Ok(packet) => packet,
                    Err(e) => return Some(Err(e.into())),
                };
                Some(Ok(RawPacket {
                    datalink: Some(datalink),
                    data: packet.data.into_owned(),
                }))
            }
            Reader::Ng { reader, links } => loop {
                let block = match reader.next_block()? {
                    Ok(block) => block,
                    Err(e) => return Some(Err(e.into())),
                };
                match extract_ng(&block) {
                    // A new section restarts interface numbering from 0.
                    NgItem::SectionReset => links.clear(),
                    NgItem::Interface(link) => links.push(link),
                    NgItem::Packet { interface, data } => {
                        return Some(Ok(RawPacket {
                            datalink: links.get(interface).copied(),
                            data,
                        }));
                    }
                    NgItem::Other => {}
                }
            },
        }
    }
}

/// A captured packet's link-layer bytes plus the link type to parse them with
/// (`None` when the link type is unknown/unsupported).
struct RawPacket {
    datalink: Option<DataLink>,
    data: Vec<u8>,
}

/// One item of interest pulled out of a pcapng block, owned so the borrowed
/// block can be released immediately.
enum NgItem {
    /// A new Section Header Block: interface ids restart from 0.
    SectionReset,
    Interface(DataLink),
    Packet {
        interface: usize,
        data: Vec<u8>,
    },
    Other,
}

/// Extracts the link type or packet bytes from a pcapng block.
fn extract_ng(block: &Block) -> NgItem {
    match block {
        Block::SectionHeader(_) => NgItem::SectionReset,
        Block::InterfaceDescription(idb) => NgItem::Interface(idb.linktype),
        Block::EnhancedPacket(epb) => NgItem::Packet {
            interface: epb.interface_id as usize,
            data: epb.data.to_vec(),
        },
        // Simple Packet Blocks have no interface id; by spec they reference
        // interface 0 of the current section.
        Block::SimplePacket(spb) => NgItem::Packet {
            interface: 0,
            data: spb.data.to_vec(),
        },
        Block::Packet(pb) => NgItem::Packet {
            interface: pb.interface_id as usize,
            data: pb.data.to_vec(),
        },
        _ => NgItem::Other,
    }
}

/// The classification of one captured packet.
enum Classified {
    /// An ASTERIX datagram (UDP payload) to emit.
    Emit(Vec<u8>),
    /// A packet to skip, with the reason for the tally.
    Skip(Skip),
}

enum Skip {
    NonUdp,
    OtherPort,
    UnsupportedLink,
}

/// Classifies a packet: peel link/IP/UDP headers and apply the port filter.
fn classify(datalink: Option<DataLink>, data: &[u8], port: Option<u16>) -> Classified {
    let Some(dl) = datalink else {
        return Classified::Skip(Skip::UnsupportedLink);
    };
    if !link_supported(dl) {
        return Classified::Skip(Skip::UnsupportedLink);
    }
    match udp_payload(dl, data) {
        None => Classified::Skip(Skip::NonUdp),
        Some(dg) if port.is_some_and(|p| p != dg.dst_port) => Classified::Skip(Skip::OtherPort),
        Some(dg) => Classified::Emit(dg.payload.to_vec()),
    }
}

// ---------------------------------------------------------------------------
// Link / IP / UDP header stripping
// ---------------------------------------------------------------------------

const ETHERTYPE_IPV4: u16 = 0x0800;
const ETHERTYPE_IPV6: u16 = 0x86DD;
const ETHERTYPE_VLAN: u16 = 0x8100;
const ETHERTYPE_QINQ: u16 = 0x88A8;

const IP_PROTO_UDP: u8 = 17;

/// Which link-layer types [`udp_payload`] knows how to de-encapsulate.
fn link_supported(dl: DataLink) -> bool {
    matches!(
        dl,
        DataLink::ETHERNET
            | DataLink::RAW
            | DataLink::IPV4
            | DataLink::IPV6
            | DataLink::NULL
            | DataLink::LOOP
            | DataLink::LINUX_SLL
            | DataLink::LINUX_SLL2
    )
}

/// A UDP datagram peeled out of a captured packet.
struct UdpDatagram<'a> {
    dst_port: u16,
    payload: &'a [u8],
}

/// IP version selector resolved from the link layer.
#[derive(Clone, Copy)]
enum IpVersion {
    V4,
    V6,
}

/// Strips link + IP + UDP headers, returning the UDP datagram when the packet is
/// (non-fragmented) IPv4/IPv6 UDP over a supported link layer; `None` otherwise.
fn udp_payload(dl: DataLink, data: &[u8]) -> Option<UdpDatagram<'_>> {
    let (ip, version) = strip_link(dl, data)?;
    let (proto, l4) = match version {
        IpVersion::V4 => strip_ipv4(ip)?,
        IpVersion::V6 => strip_ipv6(ip)?,
    };
    if proto != IP_PROTO_UDP {
        return None;
    }
    strip_udp(l4)
}

/// Resolves the link layer to the start of the IP header and its version.
fn strip_link(dl: DataLink, data: &[u8]) -> Option<(&[u8], IpVersion)> {
    match dl {
        DataLink::ETHERNET => strip_ethernet(data),
        // No link header: the packet starts at the IP header.
        DataLink::RAW | DataLink::IPV4 | DataLink::IPV6 => ip_by_version(data),
        // BSD loopback: a 4-byte host-order address family. Rather than guess
        // its endianness, infer the IP version from the header nibble.
        DataLink::NULL | DataLink::LOOP => ip_by_version(data.get(4..)?),
        // Linux "cooked" v1: 16-byte header, ethertype at bytes [14..16].
        DataLink::LINUX_SLL => {
            let proto = u16::from_be_bytes([*data.get(14)?, *data.get(15)?]);
            by_ethertype(proto, data.get(16..)?)
        }
        // Linux "cooked" v2: 20-byte header, ethertype at bytes [0..2].
        DataLink::LINUX_SLL2 => {
            let proto = u16::from_be_bytes([*data.first()?, *data.get(1)?]);
            by_ethertype(proto, data.get(20..)?)
        }
        _ => None,
    }
}

/// Strips an Ethernet header (and any stacked VLAN tags) to the IP header.
fn strip_ethernet(data: &[u8]) -> Option<(&[u8], IpVersion)> {
    // dst(6) + src(6) = 12, then a 2-byte ethertype; each VLAN tag inserts 4
    // bytes (2 TPID already read as the ethertype + 2 TCI) before the next type.
    let mut offset = 12;
    let mut ethertype = u16::from_be_bytes([*data.get(offset)?, *data.get(offset + 1)?]);
    offset += 2;
    let mut guard = 0;
    while (ethertype == ETHERTYPE_VLAN || ethertype == ETHERTYPE_QINQ) && guard < 4 {
        // Skip the 2-byte tag control info, then read the inner ethertype.
        ethertype = u16::from_be_bytes([*data.get(offset + 2)?, *data.get(offset + 3)?]);
        offset += 4;
        guard += 1;
    }
    by_ethertype(ethertype, data.get(offset..)?)
}

/// Maps an ethertype to the IP header slice and version.
fn by_ethertype(ethertype: u16, rest: &[u8]) -> Option<(&[u8], IpVersion)> {
    match ethertype {
        ETHERTYPE_IPV4 => Some((rest, IpVersion::V4)),
        ETHERTYPE_IPV6 => Some((rest, IpVersion::V6)),
        _ => None,
    }
}

/// Resolves a headerless IP packet's version from its leading nibble.
fn ip_by_version(data: &[u8]) -> Option<(&[u8], IpVersion)> {
    match data.first()? >> 4 {
        4 => Some((data, IpVersion::V4)),
        6 => Some((data, IpVersion::V6)),
        _ => None,
    }
}

/// Returns `(protocol, payload_after_header)` for a non-fragmented IPv4 packet.
fn strip_ipv4(data: &[u8]) -> Option<(u8, &[u8])> {
    let vihl = *data.first()?;
    if vihl >> 4 != 4 {
        return None;
    }
    let ihl = (vihl & 0x0F) as usize * 4;
    if ihl < 20 {
        return None;
    }
    // Drop fragments (MF set or a non-zero fragment offset): reassembly is not
    // supported, and ASTERIX-over-UDP is not fragmented in practice.
    let flags_frag = u16::from_be_bytes([*data.get(6)?, *data.get(7)?]);
    if flags_frag & 0x2000 != 0 || flags_frag & 0x1FFF != 0 {
        return None;
    }
    let proto = *data.get(9)?;
    Some((proto, data.get(ihl..)?))
}

/// Returns `(next_header, payload)` for an IPv6 packet, walking a bounded number
/// of common extension headers. A non-UDP `next_header` (incl. a Fragment
/// header) is returned as-is so the caller drops it.
fn strip_ipv6(data: &[u8]) -> Option<(u8, &[u8])> {
    if data.first()? >> 4 != 6 {
        return None;
    }
    let mut next_header = *data.get(6)?;
    let mut rest = data.get(40..)?;
    for _ in 0..8 {
        match next_header {
            IP_PROTO_UDP => return Some((next_header, rest)),
            // Hop-by-hop (0), Routing (43), Destination Options (60): an 8-byte
            // minimum, with Hdr Ext Len counting additional 8-byte units.
            0 | 43 | 60 => {
                let nh = *rest.first()?;
                let ext_len = (*rest.get(1)? as usize + 1) * 8;
                rest = rest.get(ext_len..)?;
                next_header = nh;
            }
            // Fragment header (44) or anything else: unsupported — let the caller
            // see a non-UDP protocol and drop it.
            _ => return Some((next_header, rest)),
        }
    }
    Some((next_header, rest))
}

/// Returns the UDP datagram (destination port + payload).
fn strip_udp(data: &[u8]) -> Option<UdpDatagram<'_>> {
    let dst_port = u16::from_be_bytes([*data.get(2)?, *data.get(3)?]);
    let udp_len = u16::from_be_bytes([*data.get(4)?, *data.get(5)?]) as usize;
    const HEADER: usize = 8;
    // The UDP length field includes the 8-byte header. Clamp to the captured
    // bytes so a snaplen-truncated datagram still yields what was captured.
    let end = udp_len.max(HEADER).min(data.len());
    let payload = data.get(HEADER..end)?;
    Some(UdpDatagram { dst_port, payload })
}

/// Reads exactly `buf.len()` bytes, tolerating a short stream as a clean error
/// (an empty/too-short file is "not a capture", not an I/O failure).
fn read_exact_eof<R: Read>(reader: &mut R, buf: &mut [u8]) -> std::io::Result<()> {
    let mut read = 0;
    while read < buf.len() {
        match reader.read(&mut buf[read..]) {
            Ok(0) => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "stream too short for a capture header",
                ));
            }
            Ok(n) => read += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- detection ---------------------------------------------------------

    #[test]
    fn detects_classic_pcap_both_byte_orders() {
        assert_eq!(detect(&[0xA1, 0xB2, 0xC3, 0xD4]), Some(PcapKind::Classic));
        assert_eq!(detect(&[0xD4, 0xC3, 0xB2, 0xA1]), Some(PcapKind::Classic));
        assert_eq!(detect(&[0xA1, 0xB2, 0x3C, 0x4D]), Some(PcapKind::Classic));
        assert_eq!(detect(&[0x4D, 0x3C, 0xB2, 0xA1]), Some(PcapKind::Classic));
    }

    #[test]
    fn detects_pcapng() {
        assert_eq!(
            detect(&[0x0A, 0x0D, 0x0D, 0x0A, 0x00, 0x00]),
            Some(PcapKind::Ng)
        );
    }

    #[test]
    fn raw_asterix_is_not_a_capture() {
        // A CAT048 block header: category 48, block length 0x0010 — nothing like
        // a pcap magic.
        assert_eq!(detect(&[48, 0x00, 0x10, 0xFF]), None);
        // CAT062 likewise.
        assert_eq!(detect(&[62, 0x00, 0x20]), None);
        // Too short to classify.
        assert_eq!(detect(&[0x0A, 0x0D]), None);
    }

    // --- header builders for stripping tests -------------------------------

    /// Builds an IPv4 + UDP packet carrying `payload` to `dst_port`.
    fn ipv4_udp(dst_port: u16, payload: &[u8]) -> Vec<u8> {
        let udp_len = (8 + payload.len()) as u16;
        let total_len = (20 + udp_len as usize) as u16;
        let mut p = Vec::new();
        // IPv4 header (20 bytes, IHL=5).
        p.push(0x45);
        p.push(0x00);
        p.extend_from_slice(&total_len.to_be_bytes());
        p.extend_from_slice(&[0x00, 0x00]); // identification
        p.extend_from_slice(&[0x00, 0x00]); // flags + fragment offset = 0
        p.push(64); // TTL
        p.push(IP_PROTO_UDP);
        p.extend_from_slice(&[0x00, 0x00]); // checksum (ignored)
        p.extend_from_slice(&[10, 0, 0, 1]); // src
        p.extend_from_slice(&[10, 0, 0, 2]); // dst
        // UDP header.
        p.extend_from_slice(&[0x30, 0x39]); // src port 12345
        p.extend_from_slice(&dst_port.to_be_bytes());
        p.extend_from_slice(&udp_len.to_be_bytes());
        p.extend_from_slice(&[0x00, 0x00]); // checksum (ignored)
        p.extend_from_slice(payload);
        p
    }

    /// Wraps an IP packet in an Ethernet header with `ethertype`.
    fn ethernet(ethertype: u16, ip: &[u8]) -> Vec<u8> {
        let mut p = Vec::new();
        p.extend_from_slice(&[0x00; 6]); // dst MAC
        p.extend_from_slice(&[0x00; 6]); // src MAC
        p.extend_from_slice(&ethertype.to_be_bytes());
        p.extend_from_slice(ip);
        p
    }

    // --- stripping ---------------------------------------------------------

    #[test]
    fn strips_ethernet_ipv4_udp() {
        let frame = ethernet(ETHERTYPE_IPV4, &ipv4_udp(8600, b"ASTERIX"));
        let dg = udp_payload(DataLink::ETHERNET, &frame).expect("a UDP datagram");
        assert_eq!(dg.dst_port, 8600);
        assert_eq!(dg.payload, b"ASTERIX");
    }

    #[test]
    fn strips_single_vlan_tag() {
        let mut frame = Vec::new();
        frame.extend_from_slice(&[0x00; 6]);
        frame.extend_from_slice(&[0x00; 6]);
        frame.extend_from_slice(&ETHERTYPE_VLAN.to_be_bytes()); // TPID
        frame.extend_from_slice(&[0x00, 0x64]); // TCI (VLAN 100)
        frame.extend_from_slice(&ETHERTYPE_IPV4.to_be_bytes()); // inner type
        frame.extend_from_slice(&ipv4_udp(30003, b"VLAN")[..]);
        let dg = udp_payload(DataLink::ETHERNET, &frame).expect("a UDP datagram");
        assert_eq!(dg.dst_port, 30003);
        assert_eq!(dg.payload, b"VLAN");
    }

    #[test]
    fn strips_raw_ip() {
        let ip = ipv4_udp(8600, b"RAW");
        let dg = udp_payload(DataLink::RAW, &ip).expect("a UDP datagram");
        assert_eq!(dg.payload, b"RAW");
    }

    #[test]
    fn strips_bsd_loopback() {
        // 4-byte address family (AF_INET = 2, host order) then the IP packet.
        let mut frame = vec![2, 0, 0, 0];
        frame.extend_from_slice(&ipv4_udp(8600, b"LOOP"));
        let dg = udp_payload(DataLink::NULL, &frame).expect("a UDP datagram");
        assert_eq!(dg.payload, b"LOOP");
    }

    #[test]
    fn strips_ipv6_udp() {
        let payload = b"V6";
        let udp_len = (8 + payload.len()) as u16;
        let mut ip = Vec::new();
        ip.push(0x60); // version 6
        ip.extend_from_slice(&[0x00, 0x00, 0x00]); // traffic class + flow label
        ip.extend_from_slice(&udp_len.to_be_bytes()); // payload length
        ip.push(IP_PROTO_UDP); // next header
        ip.push(64); // hop limit
        ip.extend_from_slice(&[0x00; 16]); // src
        ip.extend_from_slice(&[0x00; 16]); // dst
        ip.extend_from_slice(&[0x30, 0x39]); // src port
        ip.extend_from_slice(&8600u16.to_be_bytes()); // dst port
        ip.extend_from_slice(&udp_len.to_be_bytes());
        ip.extend_from_slice(&[0x00, 0x00]); // checksum
        ip.extend_from_slice(payload);
        let dg = udp_payload(DataLink::IPV6, &ip).expect("a UDP datagram");
        assert_eq!(dg.dst_port, 8600);
        assert_eq!(dg.payload, b"V6");
    }

    #[test]
    fn rejects_non_udp() {
        // Same IPv4 header but protocol TCP (6).
        let mut ip = ipv4_udp(8600, b"x");
        ip[9] = 6;
        assert!(udp_payload(DataLink::RAW, &ip).is_none());
    }

    #[test]
    fn rejects_ipv4_fragment() {
        let mut ip = ipv4_udp(8600, b"frag");
        // Set a non-zero fragment offset.
        ip[6] = 0x00;
        ip[7] = 0x10;
        assert!(udp_payload(DataLink::RAW, &ip).is_none());
    }

    #[test]
    fn unsupported_link_is_flagged() {
        assert!(!link_supported(DataLink::IEEE802_11));
        assert!(link_supported(DataLink::ETHERNET));
    }

    // --- classify + port filter -------------------------------------------

    #[test]
    fn classify_emits_and_filters_by_port() {
        let frame = ethernet(ETHERTYPE_IPV4, &ipv4_udp(8600, b"keep"));

        match classify(Some(DataLink::ETHERNET), &frame, Some(8600)) {
            Classified::Emit(p) => assert_eq!(p, b"keep"),
            _ => panic!("expected emit"),
        }
        assert!(matches!(
            classify(Some(DataLink::ETHERNET), &frame, Some(9999)),
            Classified::Skip(Skip::OtherPort)
        ));
        assert!(matches!(
            classify(Some(DataLink::ETHERNET), &frame, None),
            Classified::Emit(_)
        ));
        assert!(matches!(
            classify(None, &frame, None),
            Classified::Skip(Skip::UnsupportedLink)
        ));
    }

    // --- end-to-end through a written classic pcap -------------------------

    #[test]
    fn extracts_datagrams_from_classic_pcap() {
        use pcap_file::pcap::{PcapPacket, PcapWriter};
        use std::time::Duration;

        let frame_a = ethernet(ETHERTYPE_IPV4, &ipv4_udp(8600, b"\x30\x00\x05ab"));
        let frame_b = ethernet(ETHERTYPE_IPV4, &ipv4_udp(8600, b"\x30\x00\x04c"));

        let mut buf = Vec::new();
        {
            let mut w = PcapWriter::new(&mut buf).expect("writer");
            for frame in [&frame_a, &frame_b] {
                w.write_packet(&PcapPacket::new(
                    Duration::from_secs(0),
                    frame.len() as u32,
                    frame,
                ))
                .expect("write packet");
            }
        }

        assert_eq!(detect(&buf), Some(PcapKind::Classic));
        let mut dg = PcapDatagrams::open(Box::new(Cursor::new(buf)), None).expect("open");
        let first = dg.next_datagram().expect("first").expect("ok");
        assert_eq!(first, b"\x30\x00\x05ab");
        let second = dg.next_datagram().expect("second").expect("ok");
        assert_eq!(second, b"\x30\x00\x04c");
        assert!(dg.next_datagram().is_none());

        let stats = dg.stats();
        assert_eq!(stats.packets, 2);
        assert_eq!(stats.datagrams, 2);
    }

    #[test]
    fn detects_and_reads_nanosecond_pcap() {
        use pcap_file::TsResolution;
        use pcap_file::pcap::{PcapHeader, PcapPacket, PcapWriter};
        use std::time::Duration;

        let frame = ethernet(ETHERTYPE_IPV4, &ipv4_udp(8600, b"NS"));
        let header = PcapHeader {
            ts_resolution: TsResolution::NanoSecond,
            ..Default::default()
        };

        let mut buf = Vec::new();
        {
            let mut w = PcapWriter::with_header(&mut buf, header).expect("writer");
            w.write_packet(&PcapPacket::new(
                Duration::from_secs(0),
                frame.len() as u32,
                &frame,
            ))
            .expect("write packet");
        }

        // The on-disk nanosecond magic must be recognised (regression: it was
        // previously the wrong byte sequence and fell through to "raw ASTERIX").
        assert_eq!(detect(&buf), Some(PcapKind::Classic));
        let mut dg = PcapDatagrams::open(Box::new(Cursor::new(buf)), None).expect("open");
        assert_eq!(dg.next_datagram().expect("a datagram").expect("ok"), b"NS");
    }

    #[test]
    fn snaplen_truncated_packet_is_accepted() {
        use pcap_file::pcap::{PcapHeader, PcapPacket, PcapWriter};
        use std::time::Duration;

        // A small snaplen with an on-wire length far larger than what was
        // captured — i.e. a snaplen-truncated packet (orig_len > snaplen). The
        // strict packet API rejects these; the raw API (which we use) must not.
        let frame = ethernet(ETHERTYPE_IPV4, &ipv4_udp(8600, b"CUT"));
        let header = PcapHeader {
            snaplen: 64,
            ..Default::default()
        };
        assert!(
            frame.len() <= 64,
            "frame must fit the snaplen for a valid write"
        );

        let mut buf = Vec::new();
        {
            let mut w = PcapWriter::with_header(&mut buf, header).expect("writer");
            // orig_len = 1500 (full on-wire), incl_len = frame.len() (captured).
            w.write_packet(&PcapPacket::new(Duration::from_secs(0), 1500, &frame))
                .expect("write packet");
        }

        let mut dg = PcapDatagrams::open(Box::new(Cursor::new(buf)), None).expect("open");
        assert_eq!(dg.next_datagram().expect("a datagram").expect("ok"), b"CUT");
    }

    #[test]
    fn truncated_trailing_record_is_terminal_not_infinite() {
        use pcap_file::pcap::{PcapPacket, PcapWriter};
        use std::time::Duration;

        let frame = ethernet(ETHERTYPE_IPV4, &ipv4_udp(8600, b"OK"));
        let mut buf = Vec::new();
        {
            let mut w = PcapWriter::new(&mut buf).expect("writer");
            w.write_packet(&PcapPacket::new(
                Duration::from_secs(0),
                frame.len() as u32,
                &frame,
            ))
            .expect("write packet");
        }
        // Append a bogus packet record header claiming a huge captured length
        // with no data following it: a truncated/corrupt tail.
        buf.extend_from_slice(&0u32.to_le_bytes()); // ts_sec
        buf.extend_from_slice(&0u32.to_le_bytes()); // ts_usec
        buf.extend_from_slice(&0x00FF_FFFFu32.to_le_bytes()); // incl_len (huge)
        buf.extend_from_slice(&0x00FF_FFFFu32.to_le_bytes()); // orig_len

        let mut dg = PcapDatagrams::open(Box::new(Cursor::new(buf)), None).expect("open");
        assert_eq!(dg.next_datagram().expect("first").expect("ok"), b"OK");
        // The truncated record yields a terminal error...
        assert!(dg.next_datagram().expect("an error").is_err());
        // ...and every later call is `None` (no infinite re-parse loop).
        assert!(dg.next_datagram().is_none());
        assert!(dg.next_datagram().is_none());

        let stats = dg.stats();
        assert_eq!(stats.packets, 1);
        assert_eq!(stats.datagrams, 1);
        assert!(
            stats.truncated,
            "a truncated tail must set the truncated flag"
        );
    }

    #[test]
    fn pcapng_resets_interfaces_on_new_section() {
        use pcap_file::pcapng::blocks::enhanced_packet::EnhancedPacketBlock;
        use pcap_file::pcapng::blocks::interface_description::InterfaceDescriptionBlock;
        use pcap_file::pcapng::{PcapNgBlock, PcapNgWriter};
        use std::borrow::Cow;
        use std::time::Duration;

        // One self-contained pcapng section: SHB + one interface + one packet.
        fn section(linktype: DataLink, frame: &[u8]) -> Vec<u8> {
            let mut buf = Vec::new();
            {
                let mut w = PcapNgWriter::new(&mut buf).expect("ng writer");
                let idb = InterfaceDescriptionBlock {
                    linktype,
                    snaplen: 0xFFFF,
                    options: vec![],
                };
                w.write_block(&idb.into_block()).expect("idb");
                let epb = EnhancedPacketBlock {
                    interface_id: 0,
                    timestamp: Duration::from_secs(0),
                    original_len: frame.len() as u32,
                    data: Cow::Borrowed(frame),
                    options: vec![],
                };
                w.write_block(&epb.into_block()).expect("epb");
            }
            buf
        }

        // Two sections with *different* link types, both using interface id 0.
        // Without resetting the link table on the second Section Header, the
        // second packet would be parsed as Ethernet and dropped/misparsed.
        let eth = ethernet(ETHERTYPE_IPV4, &ipv4_udp(8600, b"A"));
        let raw = ipv4_udp(8600, b"B");
        let mut buf = section(DataLink::ETHERNET, &eth);
        buf.extend_from_slice(&section(DataLink::RAW, &raw));

        let mut dg = PcapDatagrams::open(Box::new(Cursor::new(buf)), None).expect("open");
        assert_eq!(dg.next_datagram().expect("first").expect("ok"), b"A");
        assert_eq!(dg.next_datagram().expect("second").expect("ok"), b"B");
        assert!(dg.next_datagram().is_none());
    }
}
