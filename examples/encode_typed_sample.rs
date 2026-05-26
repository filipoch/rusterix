use rusterix::typed::cat048 as typed_cat048;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let codec = typed_cat048::codec();

    let mut record = codec.record_builder();
    record
        .data_source_identifier()
        .set_sac(0xAA)?
        .set_sic(0xBB)?;
    record.time_of_day().set_seconds(0.0)?;

    let record: typed_cat048::Record = record.build();
    let encoded = codec.encode_block(&[record])?;
    let decoded = codec.decode_block(&encoded)?;
    let records = decoded.record_count();
    let time_of_day = decoded
        .records()
        .first()
        .and_then(|record| record.time_of_day())
        .and_then(|item| item.seconds());
    println!(
        "encoded block: {:02X?} (records={records} time_of_day={time_of_day:?})",
        encoded
    );
    Ok(())
}
