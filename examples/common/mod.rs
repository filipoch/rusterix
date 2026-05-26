use rusterix::typed::cat048;

pub fn cat048_sample_block() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let codec = cat048::codec();

    let mut first = codec.record_builder();
    first
        .data_source_identifier()
        .set_sac(0x11)?
        .set_sic(0x22)?;
    first.time_of_day().set_seconds(12_345.0)?;
    first.mode_3a_code().set_raw([0x07, 0x00])?;
    first.flight_level().set_fl(230.25)?;
    first.track_number().set_trn(7)?;

    let mut second = codec.record_builder();
    second
        .data_source_identifier()
        .set_sac(0x33)?
        .set_sic(0x44)?;
    second.time_of_day().set_seconds(12_346.0)?;
    second.flight_level().set_fl(231.0)?;
    second.track_number().set_trn(8)?;

    Ok(codec.encode_block(&[first.build(), second.build()])?)
}
