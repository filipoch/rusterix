//! Integration tests for the `rusterix decode` command. Each crafts a tiny
//! CAT048 fixture via the encode API, then runs the built binary.

use std::net::UdpSocket;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use rusterix::typed::cat048::frn::{FRN_DATA_SOURCE_IDENTIFIER, FRN_TIME_OF_DAY};

/// Writes a one-block, two-record CAT048 fixture and returns its path.
fn write_fixture(name: &str) -> PathBuf {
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

    let bytes = codec
        .encode_block(&[r1.build(), r2.build()])
        .expect("encode CAT048 block");

    let path = std::env::temp_dir().join(format!("rusterix-it-{}-{name}.bin", std::process::id()));
    std::fs::write(&path, bytes).expect("write fixture");
    path
}

/// Writes a two-block fixture (one record per block) and returns its path.
fn write_two_block_fixture(name: &str) -> PathBuf {
    let codec = rusterix::untyped::latest(48).expect("bind CAT048");
    let mut bytes = Vec::new();
    for sic in [0x90u8, 0x91] {
        let mut r = codec.record_builder();
        r.set_item_raw(FRN_DATA_SOURCE_IDENTIFIER, [0x31, sic])
            .unwrap();
        r.set_item_raw(FRN_TIME_OF_DAY, [0x00, 0x0F, 0x96]).unwrap();
        let block = codec.encode_block(&[r.build()]).expect("encode block");
        bytes.extend_from_slice(&block);
    }
    let path = std::env::temp_dir().join(format!("rusterix-it-{}-{name}.bin", std::process::id()));
    std::fs::write(&path, bytes).expect("write fixture");
    path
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
        .expect("run rusterix");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn decode_semantic_text_shows_decoded_fields() {
    // The default level is semantic: the fixture's FRN 1 = [0x31, 0x90] decodes
    // to SAC 49 / SIC 144, which the structural view could never surface.
    let path = write_fixture("semantic");
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(out.contains("mode: CAT048 v1.32"), "stdout:\n{out}");
    assert!(out.contains("SAC: 49"), "stdout:\n{out}");
    assert!(out.contains("SIC: 144"), "stdout:\n{out}");
    assert!(
        out.contains("summary: 1 blocks, 2 records"),
        "stdout:\n{out}"
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_auto_detects_category() {
    let path = write_fixture("auto");
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "auto"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(out.contains("mode: auto"), "stdout:\n{out}");
    assert!(out.contains("SAC: 49"), "stdout:\n{out}");
    assert!(
        out.contains("CAT048: 2 records / 1 blocks"),
        "stdout:\n{out}"
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_structural_level_shows_frn_lengths() {
    let path = write_fixture("structural");
    let (ok, out) = run_decode(&[
        path.to_str().unwrap(),
        "--cat",
        "48",
        "--level",
        "structural",
    ]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    // FRN 1 (Data Source Identifier) is 2 bytes.
    assert!(out.contains("1:2B"), "stdout:\n{out}");
    // Structural never runs the field engine.
    assert!(!out.contains("SAC:"), "stdout:\n{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_ndjson_one_object_per_record() {
    let path = write_fixture("ndjson");
    // Records go to stdout, the summary to stderr.
    let (ok, stdout, stderr) =
        run_decode_full(&[path.to_str().unwrap(), "--cat", "48", "--format", "ndjson"]);
    assert!(ok, "decode exited non-zero; stdout:\n{stdout}");
    let lines: Vec<&str> = stdout.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(
        lines.len(),
        2,
        "want one line per record; stdout:\n{stdout}"
    );
    assert!(lines[0].contains("\"record_idx\":0"), "stdout:\n{stdout}");
    assert!(lines[1].contains("\"record_idx\":1"), "stdout:\n{stdout}");
    assert!(lines[0].contains("\"I010\""), "stdout:\n{stdout}");
    assert!(stderr.contains("summary:"), "stderr:\n{stderr}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_json_document_has_blocks_and_summary() {
    let path = write_fixture("json");
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48", "--format", "json"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(out.contains("\"blocks\""), "stdout:\n{out}");
    assert!(out.contains("\"summary\""), "stdout:\n{out}");
    assert!(out.contains("\"records\": 2"), "stdout:\n{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_records_range_limits_and_marks_partial() {
    // Two blocks of one record each: `--records 1` emits block 0's record and
    // stops before block 1, yielding a partial summary.
    let path = write_two_block_fixture("range");
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48", "--records", "1"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(out.contains("block 0"), "stdout:\n{out}");
    assert!(!out.contains("block 1"), "stdout:\n{out}");
    assert!(out.contains("partial summary"), "stdout:\n{out}");
    assert!(
        out.contains("summary: 1 blocks, 1 records"),
        "stdout:\n{out}"
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_item_projection_keeps_only_requested_items() {
    let path = write_fixture("project");
    // The fixture has I010 (Data Source Id) and I140 (Time of Day); project I010.
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48", "--item", "I010"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(out.contains("SAC: 49"), "stdout:\n{out}");
    assert!(!out.contains("I140"), "stdout:\n{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_stats_lists_unique_sources() {
    // The fixture's two records carry SAC 49 / SIC 144 and SIC 145 — two sources.
    let path = write_fixture("stats");
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48", "--stats"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(out.contains("sources: 2"), "stdout:\n{out}");
    assert!(out.contains("49/144"), "stdout:\n{out}");
    assert!(out.contains("49/145"), "stdout:\n{out}");
    // The cats column lists CAT048 for each source.
    assert!(out.contains("048"), "stdout:\n{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_stats_by_cat_counts_sources() {
    let path = write_fixture("stats-cat");
    let (ok, out) = run_decode(&[
        path.to_str().unwrap(),
        "--cat",
        "48",
        "--stats",
        "--by",
        "cat",
    ]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    // One CAT048 row whose `sources` column is 2.
    let row = out.lines().find(|l| l.contains("048")).unwrap_or_default();
    assert!(row.contains('2'), "expected 2 sources; row: {row:?}\n{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_stats_json_has_groups_and_totals() {
    let path = write_fixture("stats-json");
    let (ok, out) = run_decode(&[
        path.to_str().unwrap(),
        "--cat",
        "48",
        "--stats",
        "--format",
        "json",
    ]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(out.contains("\"by\": \"source\""), "stdout:\n{out}");
    assert!(out.contains("\"sac\": 49"), "stdout:\n{out}");
    assert!(out.contains("\"sources\": 2"), "stdout:\n{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_stats_ndjson_one_line_per_source() {
    let path = write_fixture("stats-ndjson");
    let (ok, stdout, stderr) = run_decode_full(&[
        path.to_str().unwrap(),
        "--cat",
        "48",
        "--stats",
        "--format",
        "ndjson",
    ]);
    assert!(ok, "decode exited non-zero; stdout:\n{stdout}");
    let lines: Vec<&str> = stdout.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(
        lines.len(),
        2,
        "want one line per source; stdout:\n{stdout}"
    );
    assert!(stderr.contains("stats: 2 sources"), "stderr:\n{stderr}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_udp_live_stats_reads_a_feed() {
    // Drive the live `--udp` path: the fixture block (sources 49/144 and 49/145)
    // is sent repeatedly to a localhost port while `decode --udp --stats` reads
    // it for a bounded duration. `--format ndjson` makes the output one line per
    // source, so the assertion is independent of how many datagrams land.
    let path = write_fixture("udp");
    let bytes = std::fs::read(&path).unwrap();
    let port = 30000 + (std::process::id() % 2000) as u16;
    let addr = format!("127.0.0.1:{port}");

    let child = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .args([
            "decode",
            "--udp",
            &addr,
            "--cat",
            "48",
            "--stats",
            "--format",
            "ndjson",
            "--duration",
            "2",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn rusterix");

    // Send for most of the window so at least one datagram lands after the
    // receiver has bound (covering the spawn race).
    let sender = thread::spawn(move || {
        let sock = UdpSocket::bind("127.0.0.1:0").expect("bind sender");
        let deadline = Instant::now() + Duration::from_millis(1800);
        while Instant::now() < deadline {
            let _ = sock.send_to(&bytes, &addr);
            thread::sleep(Duration::from_millis(80));
        }
    });

    let out = child.wait_with_output().expect("wait rusterix");
    sender.join().ok();
    let stdout = String::from_utf8_lossy(&out.stdout);

    assert!(out.status.success(), "decode --udp exited non-zero");
    assert!(stdout.contains("\"sic\":144"), "stdout:\n{stdout}");
    assert!(stdout.contains("\"sic\":145"), "stdout:\n{stdout}");
    let _ = std::fs::remove_file(path);
}

/// Runs `rusterix decode <args>` and returns the process exit code.
fn decode_exit_code(args: &[&str]) -> i32 {
    Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .arg("decode")
        .args(args)
        .output()
        .expect("run rusterix")
        .status
        .code()
        .expect("exit code")
}

#[test]
fn decode_truncated_input_exits_nonzero() {
    // A clean fixture passes; the same fixture with its last byte chopped is an
    // incomplete trailing block, which must surface as a non-zero exit so scripts
    // can detect bad/truncated input.
    let path = write_fixture("exit-clean");
    assert_eq!(
        decode_exit_code(&[path.to_str().unwrap(), "--cat", "48", "--level", "counts"]),
        0,
    );

    let mut bytes = std::fs::read(&path).unwrap();
    bytes.pop();
    std::fs::write(&path, &bytes).unwrap();
    assert_eq!(
        decode_exit_code(&[path.to_str().unwrap(), "--cat", "48", "--level", "counts"]),
        2,
        "truncated input should exit 2",
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_unsupported_category_stays_zero() {
    // `--cat auto` over an unknown category is tolerated (not "bad input").
    let path = std::env::temp_dir().join(format!("rusterix-it-{}-unsup.bin", std::process::id()));
    // CAT255, declared length 5, two payload bytes — a well-formed but unknown block.
    std::fs::write(&path, [0xFF, 0x00, 0x05, 0xAA, 0xBB]).unwrap();
    assert_eq!(
        decode_exit_code(&[path.to_str().unwrap(), "--cat", "auto", "--level", "counts"]),
        0,
        "unsupported category should not fail the run",
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_item_requires_semantic_level() {
    let path = write_fixture("item-level");
    let out = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .args([
            "decode",
            path.to_str().unwrap(),
            "--cat",
            "48",
            "--level",
            "structural",
            "--item",
            "I010",
        ])
        .output()
        .expect("run rusterix");
    assert!(!out.status.success(), "expected rejection");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("requires `--level semantic`"),
        "stderr:\n{stderr}"
    );
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_missing_file_fails() {
    let out = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .args(["decode", "/no/such/file.bin", "--cat", "48"])
        .output()
        .expect("run rusterix");
    assert!(!out.status.success(), "expected failure for missing file");
}

#[test]
fn meta_lists_category_items() {
    let out = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .args(["meta", "48"])
        .output()
        .expect("run rusterix");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "meta exited non-zero;\n{stdout}");
    assert!(stdout.contains("CAT048"), "stdout:\n{stdout}");
    assert!(stdout.contains("I010"), "stdout:\n{stdout}");
    assert!(
        stdout.contains("Data Source Identifier"),
        "stdout:\n{stdout}"
    );
}

#[test]
fn validate_clean_fixture_is_valid() {
    let path = write_fixture("validate");
    let out = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .args(["validate", path.to_str().unwrap(), "--cat", "48"])
        .output()
        .expect("run rusterix");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "validate exited non-zero;\n{stdout}");
    assert!(stdout.contains("VALID"), "stdout:\n{stdout}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn rewrite_sets_sac_sic() {
    let path = write_fixture("rewrite");
    let out = std::env::temp_dir().join(format!(
        "rusterix-it-{}-rewrite-out.bin",
        std::process::id()
    ));
    let status = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .args([
            "rewrite",
            path.to_str().unwrap(),
            "--cat",
            "48",
            "--set-sac",
            "17",
            "--set-sic",
            "34",
            "--out",
            out.to_str().unwrap(),
        ])
        .status()
        .expect("run rusterix");
    assert!(status.success(), "rewrite exited non-zero");

    // Decode the output and confirm FRN 1 (SAC, SIC) was set on every record.
    let bytes = std::fs::read(&out).unwrap();
    let codec = rusterix::untyped::latest(48).unwrap();
    let stream = codec.decode_stream(&bytes).unwrap();
    for record in stream.records() {
        assert_eq!(record.raw_item(1), Some([17u8, 34].as_slice()));
    }

    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(out);
}

#[test]
fn validate_truncated_is_invalid() {
    // A fixture with its last byte chopped off → incomplete trailing block.
    let path = write_fixture("validate-trunc");
    let mut bytes = std::fs::read(&path).unwrap();
    bytes.pop();
    std::fs::write(&path, &bytes).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .args(["validate", path.to_str().unwrap(), "--cat", "48"])
        .output()
        .expect("run rusterix");
    assert!(
        !out.status.success(),
        "expected non-zero exit for truncated"
    );
    let _ = std::fs::remove_file(path);
}
