mod common;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = common::cat048_sample_block()?;
    println!(
        "stream roundtrip sample: generated CAT048 block ({} bytes)",
        bytes.len()
    );

    let codec = rusterix::untyped::latest(48)?;
    let decoded = codec.decode_stream(&bytes)?;
    let reencoded = codec.encode_stream(&decoded)?;
    let roundtrip_equal = reencoded == bytes;
    if !roundtrip_equal {
        return Err("stream roundtrip changed bytes".into());
    }

    println!(
        "summary: blocks={} records={} input_bytes={} roundtrip_bytes={} roundtrip_equal={}",
        decoded.block_count(),
        decoded.record_count(),
        bytes.len(),
        reencoded.len(),
        roundtrip_equal
    );
    Ok(())
}
