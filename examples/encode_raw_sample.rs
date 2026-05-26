use rusterix::typed::cat048::frn::{FRN_DATA_SOURCE_IDENTIFIER, FRN_TIME_OF_DAY};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let codec = rusterix::untyped::latest(48)?;

    let mut record = codec.record_builder();
    record.set_item_raw(FRN_DATA_SOURCE_IDENTIFIER, [0xAA, 0xBB])?;
    record.set_item_raw(FRN_TIME_OF_DAY, [0x01, 0x02, 0x03])?;

    let encoded = codec.encode_block(&[record.build()])?;
    let decoded = codec.decode_view_block(&encoded)?;
    println!(
        "encoded block: {:02X?} (records={})",
        encoded,
        decoded.record_count()
    );
    Ok(())
}
