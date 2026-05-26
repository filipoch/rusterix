use std::convert::Infallible;

use rusterix::typed::cat048;

mod common;

const PREVIEW_RECORD_LIMIT: usize = 10;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = common::cat048_sample_block()?;
    println!(
        "typed decode sample: generated CAT048 block ({} bytes)",
        bytes.len()
    );

    let codec = cat048::codec();

    let mut record_count = 0usize;
    let mut records_with_i010 = 0usize;
    let stats = codec.for_each_record_in_stream(&bytes, |record| {
        record_count += 1;
        if record.data_source_identifier().is_some() {
            records_with_i010 += 1;
        }
        if record_count > PREVIEW_RECORD_LIMIT {
            return Ok::<(), Infallible>(());
        }

        let (i010_sac, i010_sic, mode3a, flevel, i140_seconds, track_number, re_present) = (
            record
                .data_source_identifier()
                .and_then(|item| item.sac()),
            record
                .data_source_identifier()
                .and_then(|item| item.sic()),
            record.mode_3a_code().and_then(|item| item.mode3a()),
            record.flight_level().and_then(|item| item.fl()),
            record.time_of_day().and_then(|item| item.seconds()),
            record.track_number().and_then(|item| item.trn()),
            record.re().is_some(),
        );
        println!(
            "record #{:>3}: i010.sac={:?} i010.sic={:?} i070.mode3a={:?} i090.flevel={:?} i140.s={:?} i161.trn={:?} re.present={}",
            record_count,
            i010_sac,
            i010_sic,
            mode3a,
            flevel,
            i140_seconds,
            track_number,
            re_present
        );
        Ok::<(), Infallible>(())
    })?;

    println!(
        "summary: blocks={} consumed={} records={} records_with_i010={}",
        stats.blocks(),
        stats.consumed(),
        record_count,
        records_with_i010
    );
    Ok(())
}
