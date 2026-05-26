use std::fs;
use std::path::PathBuf;

use rusterix::typed::cat048;

mod common;

const OUTPUT_REL_PATH: &str = "target/examples/cat048ed1.32_rewritten.bin";
const NEW_SAC: u8 = 0x12;
const NEW_SIC: u8 = 0x34;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output_path = sample_path(OUTPUT_REL_PATH);

    let codec = cat048::codec();
    let bytes = common::cat048_sample_block()?;
    let mut stream = codec.decode_stream(&bytes)?;

    let before = first_data_source_identifier(stream.records());
    rewrite_data_source_identifier(stream.records_mut(), NEW_SAC, NEW_SIC)?;
    let after = first_data_source_identifier(stream.records());

    let rewritten = codec.encode_stream(&stream)?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&output_path, &rewritten)?;

    println!("input:  generated CAT048 block ({} bytes)", bytes.len());
    println!("output: {}", output_path.display());
    println!("rewritten records: {}", stream.record_count());
    println!("first record I010: {:?} -> {:?}", before, after);

    Ok(())
}

fn rewrite_data_source_identifier(
    records: &mut [cat048::Record],
    sac: u8,
    sic: u8,
) -> Result<(), rusterix::error::TypedEncodeError> {
    for record in &mut *records {
        record
            .data_source_identifier_mut()
            .set_sac(sac)?
            .set_sic(sic)?;
    }
    Ok(())
}

fn data_source_identifier(record: &cat048::Record) -> Option<(u8, u8)> {
    let item = record.data_source_identifier()?;
    Some((item.sac()?, item.sic()?))
}

fn first_data_source_identifier(records: &[cat048::Record]) -> Option<(u8, u8)> {
    records.first().and_then(data_source_identifier)
}

fn sample_path(relative_path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative_path)
}
