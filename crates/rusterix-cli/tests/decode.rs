//! Integration tests for the `rusterix decode` command. Each crafts a tiny
//! CAT048 fixture via the encode API, then runs the built binary.

use std::path::PathBuf;
use std::process::Command;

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

/// Runs `rusterix decode <args>`, returning (success, stdout).
fn run_decode(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_rusterix"))
        .arg("decode")
        .args(args)
        .output()
        .expect("run rusterix");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn decode_fixed_cat_prints_summary() {
    let path = write_fixture("fixed");
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "48"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(out.contains("binding: CAT048 v1.32"), "stdout:\n{out}");
    assert!(out.contains("blocks:  1"), "stdout:\n{out}");
    assert!(out.contains("records: 2"), "stdout:\n{out}");
    let _ = std::fs::remove_file(path);
}

#[test]
fn decode_auto_detects_category() {
    let path = write_fixture("auto");
    let (ok, out) = run_decode(&[path.to_str().unwrap(), "--cat", "auto"]);
    assert!(ok, "decode exited non-zero; stdout:\n{out}");
    assert!(out.contains("records: 2"), "stdout:\n{out}");
    assert!(out.contains("CAT048: records=2"), "stdout:\n{out}");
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
