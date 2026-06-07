//! Integration tests for pcap/pcapng capture input to `decode` and `validate`.
//!
//! Each test wraps a real CAT048 block in an Ethernet/IPv4/UDP frame, writes it
//! to a classic `.pcap` and a `.pcapng` via `pcap-file`, then runs the built
//! binary and asserts the de-encapsulated decode matches the raw-ASTERIX path.

use std::borrow::Cow;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use pcap_file::DataLink;
use pcap_file::pcap::{PcapPacket, PcapWriter};
use pcap_file::pcapng::blocks::enhanced_packet::EnhancedPacketBlock;
use pcap_file::pcapng::blocks::interface_description::InterfaceDescriptionBlock;
use pcap_file::pcapng::{PcapNgBlock, PcapNgWriter};

use rusterix::typed::cat048::frn::{FRN_DATA_SOURCE_IDENTIFIER, FRN_TIME_OF_DAY};

/// Builds a one-block, two-record CAT048 payload (SAC 49 / SIC 144 and 145).
fn cat048_block() -> Vec<u8> {
    let codec = rusterix::untyped::latest(48).expect("bind CAT048");

    let mut r1 = codec.record_builder();
    r1.set_item_raw(FRN_DATA_SOURCE_IDENTIFIER, [0x31, 0x90])
        .unwrap();
    r1.set_item_raw(FRN_TIME_OF_DAY, [0x00, 0x0F, 0x96])
        .unwrap();

    let mut r2 = codec.record_builder();
    r2.set_item_raw(FRN_DATA_SOURCE_IDENTIFIER, [0x31, 0x91])
        .unwrap();
    r2.set_item_raw(FRN_TIME_OF_DAY, [0x00, 0x0F, 0x97])
        .unwrap();

    codec
        .encode_block(&[r1.build(), r2.build()])
        .expect("encode CAT048 block")
}

/// Wraps a UDP payload in an Ethernet + IPv4 + UDP frame to `dst_port`.
fn ethernet_ipv4_udp(dst_port: u16, payload: &[u8]) -> Vec<u8> {
    let udp_len = (8 + payload.len()) as u16;
    let total_len = 20 + udp_len;

    let mut ip: Vec<u8> = Vec::new();
    ip.extend_from_slice(&[0x45, 0x00]); // version/IHL, DSCP/ECN
    ip.extend_from_slice(&total_len.to_be_bytes());
    ip.extend_from_slice(&[0x00, 0x00]); // identification
    ip.extend_from_slice(&[0x00, 0x00]); // flags + fragment offset (none)
    ip.push(64); // TTL
    ip.push(17); // protocol = UDP
    ip.extend_from_slice(&[0x00, 0x00]); // header checksum (ignored)
    ip.extend_from_slice(&[10, 0, 0, 1]); // src
    ip.extend_from_slice(&[10, 0, 0, 2]); // dst
    ip.extend_from_slice(&[0x30, 0x39]); // src port 12345
    ip.extend_from_slice(&dst_port.to_be_bytes());
    ip.extend_from_slice(&udp_len.to_be_bytes());
    ip.extend_from_slice(&[0x00, 0x00]); // UDP checksum (ignored)
    ip.extend_from_slice(payload);

    let mut eth: Vec<u8> = vec![0u8; 12]; // dst + src MAC
    eth.extend_from_slice(&0x0800u16.to_be_bytes()); // ethertype IPv4
    eth.extend_from_slice(&ip);
    eth
}

/// Writes a classic pcap (Ethernet link type) with one packet per frame.
fn write_classic_pcap(path: &Path, frames: &[Vec<u8>]) {
    let file = File::create(path).expect("create pcap");
    let mut writer = PcapWriter::new(file).expect("pcap writer"); // defaults to Ethernet
    for frame in frames {
        writer
            .write_packet(&PcapPacket::new(
                Duration::from_secs(0),
                frame.len() as u32,
                frame,
            ))
            .expect("write pcap packet");
    }
}

/// Writes a pcapng (one Ethernet interface) with one Enhanced Packet per frame.
fn write_pcapng(path: &Path, frames: &[Vec<u8>]) {
    let file = File::create(path).expect("create pcapng");
    let mut writer = PcapNgWriter::new(file).expect("pcapng writer");
    let interface = InterfaceDescriptionBlock {
        linktype: DataLink::ETHERNET,
        snaplen: 0xFFFF,
        options: vec![],
    };
    writer
        .write_block(&interface.into_block())
        .expect("write IDB");
    for frame in frames {
        let packet = EnhancedPacketBlock {
            interface_id: 0,
            timestamp: Duration::from_secs(0),
            original_len: frame.len() as u32,
            data: Cow::Borrowed(frame),
            options: vec![],
        };
        writer.write_block(&packet.into_block()).expect("write EPB");
    }
}

/// A unique temp path for this process + test name.
fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rusterix-pcap-it-{}-{name}", std::process::id()))
}

/// Runs `rusterix decode <args>`, returning (success, stdout).
fn run_decode(args: &[&str]) -> (bool, String) {
    let (ok, stdout, _) = run_decode_full(args);
    (ok, stdout)
}

/// Runs `rusterix decode <args>`, returning (success, stdout, stderr).
fn run_decode_full(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .arg("decode")
        .args(args)
        .output()
        .expect("run rusterix decode");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Runs `rusterix validate <args>`, returning (success, stdout).
fn run_validate(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .arg("validate")
        .args(args)
        .output()
        .expect("run rusterix validate");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Runs `rusterix <sub> <args>`, returning (success, stdout, stderr).
fn run(sub: &str, args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .arg(sub)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("run rusterix {sub}: {e}"));
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn decode_classic_pcap_matches_raw() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("classic.pcap");
    write_classic_pcap(&path, &[frame]);

    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(
        out.contains("pcap: 1 packets, 1 datagrams"),
        "stdout:\n{out}"
    );
    assert!(
        out.contains("summary: 1 blocks, 2 records"),
        "stdout:\n{out}"
    );
    assert!(out.contains("SAC: 49"), "stdout:\n{out}");
    assert!(out.contains("SIC: 144"), "stdout:\n{out}");

    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_pcapng_matches_raw() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("modern.pcapng");
    write_pcapng(&path, &[frame]);

    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "auto"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(
        out.contains("pcap: 1 packets, 1 datagrams"),
        "stdout:\n{out}"
    );
    assert!(
        out.contains("summary: 1 blocks, 2 records"),
        "stdout:\n{out}"
    );
    assert!(out.contains("SIC: 145"), "stdout:\n{out}");

    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_multi_packet_pcap_counts_all() {
    let frames = vec![
        ethernet_ipv4_udp(8600, &cat048_block()),
        ethernet_ipv4_udp(8600, &cat048_block()),
        ethernet_ipv4_udp(8600, &cat048_block()),
    ];
    let path = tmp("multi.pcap");
    write_classic_pcap(&path, &frames);

    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(
        out.contains("pcap: 3 packets, 3 datagrams"),
        "stdout:\n{out}"
    );
    // Three packets, each a one-block/two-record CAT048.
    assert!(
        out.contains("summary: 3 blocks, 6 records"),
        "stdout:\n{out}"
    );

    let _ = std::fs::remove_file(path);
}

#[test]
fn udp_port_filter_keeps_matching_port() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("portmatch.pcap");
    write_classic_pcap(&path, &[frame]);

    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48", "--udp-port", "8600"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(
        out.contains("pcap: 1 packets, 1 datagrams"),
        "stdout:\n{out}"
    );
    assert!(
        out.contains("summary: 1 blocks, 2 records"),
        "stdout:\n{out}"
    );

    let _ = std::fs::remove_file(path);
}

#[test]
fn udp_port_filter_drops_other_port() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("portdrop.pcap");
    write_classic_pcap(&path, &[frame]);

    // No packet matches port 9999: nothing is decoded, but it's not bad input.
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48", "--udp-port", "9999"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(
        out.contains("pcap: 1 packets, 0 datagrams"),
        "stdout:\n{out}"
    );
    assert!(out.contains("1 other-port"), "stdout:\n{out}");
    assert!(
        out.contains("summary: 0 blocks, 0 records"),
        "stdout:\n{out}"
    );

    let _ = std::fs::remove_file(path);
}

#[test]
fn validate_pcap_reports_valid() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("validate.pcap");
    write_classic_pcap(&path, &[frame]);

    let (ok, out) = run_validate(&[path.to_str().unwrap(), "--cat", "48"]);
    assert!(ok, "validate exited non-zero; stdout:\n{out}");
    assert!(
        out.contains("pcap:    1 packets, 1 datagrams"),
        "stdout:\n{out}"
    );
    assert!(out.contains("blocks:  1 ok, 0 failed"), "stdout:\n{out}");
    assert!(out.contains("VALID"), "stdout:\n{out}");

    let _ = std::fs::remove_file(path);
}

/// Writes a classic pcap (one good packet) with a truncated trailing packet
/// record appended — a capture cut off mid-write.
fn write_truncated_pcap(path: &Path, frame: &[u8]) {
    let mut buf = Vec::new();
    {
        let mut writer = PcapWriter::new(&mut buf).expect("pcap writer");
        writer
            .write_packet(&PcapPacket::new(
                Duration::from_secs(0),
                frame.len() as u32,
                frame,
            ))
            .expect("write pcap packet");
    }
    // A bogus packet record header claiming a huge captured length, with no data.
    buf.extend_from_slice(&0u32.to_le_bytes()); // ts_sec
    buf.extend_from_slice(&0u32.to_le_bytes()); // ts_usec
    buf.extend_from_slice(&0x00FF_FFFFu32.to_le_bytes()); // incl_len (huge)
    buf.extend_from_slice(&0x00FF_FFFFu32.to_le_bytes()); // orig_len
    std::fs::write(path, &buf).expect("write truncated pcap");
}

#[test]
fn decode_truncated_pcap_salvages_prefix_but_exits_nonzero() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("truncated.pcap");
    write_truncated_pcap(&path, &frame);

    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48"]);
    // The good leading packet is still decoded...
    assert!(
        out.contains("summary: 1 blocks, 2 records"),
        "stdout:\n{out}"
    );
    assert!(out.contains("capture truncated"), "stdout:\n{out}");
    // ...but a truncated capture is bad input: non-zero exit.
    assert!(!ok, "truncated capture must exit non-zero; stdout:\n{out}");

    let _ = std::fs::remove_file(path);
}

#[test]
fn validate_truncated_pcap_is_invalid() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("truncated-validate.pcap");
    write_truncated_pcap(&path, &frame);

    let (ok, out) = run_validate(&[path.to_str().unwrap(), "--cat", "48"]);
    assert!(!ok, "truncated capture must be INVALID; stdout:\n{out}");
    assert!(out.contains("capture truncated"), "stdout:\n{out}");
    assert!(out.contains("INVALID"), "stdout:\n{out}");

    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_json_carries_pcap_stats() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("json-pcap.pcap");
    write_classic_pcap(&path, &[frame]);

    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48", "--format", "json"]);
    assert!(ok, "stdout:\n{out}");
    // The structured summary must expose the de-encapsulation tally.
    assert!(
        out.contains("\"pcap\""),
        "json must carry a pcap object; stdout:\n{out}"
    );
    assert!(out.contains("\"packets\": 1"), "stdout:\n{out}");
    assert!(out.contains("\"truncated\": false"), "stdout:\n{out}");

    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_json_truncated_capture_flags_and_exits_nonzero() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("json-trunc.pcap");
    write_truncated_pcap(&path, &frame);

    // A machine-readable consumer must see *why* the run failed, not just a
    // non-zero exit with `stop: "complete"`.
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48", "--format", "json"]);
    assert!(
        out.contains("\"truncated\": true"),
        "json must flag truncation; stdout:\n{out}"
    );
    assert!(!ok, "truncated capture must exit non-zero; stdout:\n{out}");

    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_ndjson_truncated_capture_warns_on_stderr() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("ndjson-trunc.pcap");
    write_truncated_pcap(&path, &frame);

    let (ok, _out, err) =
        run_decode_full(&[path.to_str().unwrap(), "--cat", "48", "--format", "ndjson"]);
    assert!(
        err.contains("capture truncated"),
        "ndjson stderr summary must warn of truncation; stderr:\n{err}"
    );
    assert!(!ok, "truncated capture must exit non-zero");

    let _ = std::fs::remove_file(path);
}

#[test]
fn stats_json_truncated_capture_flags_and_exits_nonzero() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("stats-trunc.pcap");
    write_truncated_pcap(&path, &frame);

    let (ok, out) = run_decode(&[
        path.to_str().unwrap(),
        "--cat",
        "48",
        "--stats",
        "--format",
        "json",
    ]);
    assert!(
        out.contains("\"truncated\": true"),
        "stats json must flag truncation; stdout:\n{out}"
    );
    assert!(!ok, "truncated capture must exit non-zero; stdout:\n{out}");

    let _ = std::fs::remove_file(path);
}

// --- extract -----------------------------------------------------------------

#[test]
fn extract_pcap_to_raw_then_decode_matches() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("extract.pcap");
    write_classic_pcap(&path, &[frame]);
    let out_bin = tmp("extract-out.bin");

    let (ok, out, _) = run(
        "extract",
        &[path.to_str().unwrap(), "--out", out_bin.to_str().unwrap()],
    );
    assert!(ok, "extract exited non-zero; stdout:\n{out}");
    assert!(
        out.contains("pcap:    1 packets, 1 datagrams"),
        "stdout:\n{out}"
    );

    // The extracted raw stream decodes to the same records as the capture.
    let (dok, dout) = run_decode(&[out_bin.to_str().unwrap(), "--cat", "48"]);
    assert!(dok, "decode of extracted bin failed; stdout:\n{dout}");
    assert!(
        dout.contains("summary: 1 blocks, 2 records"),
        "stdout:\n{dout}"
    );
    // A raw .bin is not a capture: no pcap note.
    assert!(
        !dout.contains("pcap:"),
        "extracted bin must be raw; stdout:\n{dout}"
    );

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(out_bin);
}

#[test]
fn extract_udp_port_filter_drops_other_port() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("extract-port.pcap");
    write_classic_pcap(&path, &[frame]);
    let out_bin = tmp("extract-port-out.bin");

    let (ok, out, _) = run(
        "extract",
        &[
            path.to_str().unwrap(),
            "--out",
            out_bin.to_str().unwrap(),
            "--udp-port",
            "9999",
        ],
    );
    assert!(ok, "stdout:\n{out}");
    assert!(out.contains("0 datagrams"), "stdout:\n{out}");
    assert_eq!(
        std::fs::metadata(&out_bin).unwrap().len(),
        0,
        "no matching packets means an empty output"
    );

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(out_bin);
}

#[test]
fn extract_truncated_capture_salvages_and_exits_nonzero() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("extract-trunc.pcap");
    write_truncated_pcap(&path, &frame);
    let out_bin = tmp("extract-trunc-out.bin");

    let (ok, _out, err) = run(
        "extract",
        &[path.to_str().unwrap(), "--out", out_bin.to_str().unwrap()],
    );
    assert!(!ok, "truncated capture must exit non-zero");
    assert!(err.contains("capture truncated"), "stderr:\n{err}");
    // The salvaged prefix (one good packet) was still written and decodes.
    let (dok, dout) = run_decode(&[out_bin.to_str().unwrap(), "--cat", "48"]);
    assert!(dok, "decode of salvaged bin failed; stdout:\n{dout}");
    assert!(
        dout.contains("summary: 1 blocks, 2 records"),
        "stdout:\n{dout}"
    );

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(out_bin);
}

#[test]
fn extract_raw_file_is_passthrough() {
    // A raw ASTERIX file is copied through unchanged.
    let raw = cat048_block();
    let path = tmp("extract-raw.bin");
    std::fs::write(&path, &raw).unwrap();
    let out_bin = tmp("extract-raw-out.bin");

    let (ok, out, _) = run(
        "extract",
        &[path.to_str().unwrap(), "--out", out_bin.to_str().unwrap()],
    );
    assert!(ok, "stdout:\n{out}");
    assert!(out.contains("pcap:    none"), "stdout:\n{out}");
    assert_eq!(
        std::fs::read(&out_bin).unwrap(),
        raw,
        "passthrough must be byte-identical"
    );

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(out_bin);
}

// --- rewrite over pcap -------------------------------------------------------

#[test]
fn rewrite_pcap_sets_sac_sic() {
    let frame = ethernet_ipv4_udp(8600, &cat048_block());
    let path = tmp("rewrite.pcap");
    write_classic_pcap(&path, &[frame]);
    let out_bin = tmp("rewrite-out.bin");

    let (ok, out, _) = run(
        "rewrite",
        &[
            path.to_str().unwrap(),
            "--cat",
            "48",
            "--set-sac",
            "17",
            "--set-sic",
            "34",
            "--out",
            out_bin.to_str().unwrap(),
        ],
    );
    assert!(ok, "rewrite exited non-zero; stdout:\n{out}");
    assert!(
        out.contains("pcap:    1 packets, 1 datagrams"),
        "stdout:\n{out}"
    );
    assert!(out.contains("rewrote: 2/2 records"), "stdout:\n{out}");

    // The re-encoded raw stream carries the new SAC/SIC.
    let (dok, dout) = run_decode(&[out_bin.to_str().unwrap(), "--cat", "48"]);
    assert!(dok, "decode of rewritten bin failed; stdout:\n{dout}");
    assert!(dout.contains("SAC: 17"), "stdout:\n{dout}");
    assert!(dout.contains("SIC: 34"), "stdout:\n{dout}");

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(out_bin);
}
