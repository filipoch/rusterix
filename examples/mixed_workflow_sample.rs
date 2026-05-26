use rusterix::typed::cat048;
use rusterix::typed::cat048::frn::FRN_DATA_SOURCE_IDENTIFIER;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let typed = cat048::codec();
    let untyped = typed.untyped();

    let mut record = typed.record_builder();
    record
        .data_source_identifier()
        .set_sac(0xAA)?
        .set_sic(0xBB)?;
    record.time_of_day().set_seconds(0.0)?;

    let encoded = typed.encode_block(&[record.build()])?;
    let mut stream = untyped.decode_stream(&encoded)?;

    let mut rewritten = 0usize;
    for record in stream.records_mut() {
        let should_rewrite = typed
            .project_raw(record)?
            .time_of_day()
            .and_then(|item| item.seconds())
            == Some(0.0);
        if should_rewrite {
            record.set_item_raw(FRN_DATA_SOURCE_IDENTIFIER, [0x12, 0x34])?;
            rewritten += 1;
        }
    }

    let reencoded = untyped.encode_stream(&stream)?;
    let verified = typed.decode_block(&reencoded)?;
    let first = verified
        .records()
        .first()
        .expect("roundtrip should keep one record");

    println!(
        "rewrote={rewritten} sac={:?} sic={:?} bytes={:02X?}",
        first.data_source_identifier().and_then(|item| item.sac()),
        first.data_source_identifier().and_then(|item| item.sic()),
        reencoded
    );
    Ok(())
}
