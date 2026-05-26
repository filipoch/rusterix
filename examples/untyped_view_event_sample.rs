use std::convert::Infallible;
use std::io;

use rusterix::binding::Binding;
use rusterix::decode::{BitSliceView, DecodeEventSink, ProfileId};
use rusterix::typed::editions::cat048::v1_32 as cat048_v1_32;

const SAMPLE_BLOCK: &[u8] = &[48, 0, 9, 0xC0, 0xAA, 0xBB, 0x01, 0x02, 0x03];

#[derive(Default)]
struct SummarySink {
    records: usize,
    items: usize,
    field_bits: usize,
}

impl DecodeEventSink for SummarySink {
    type Error = Infallible;

    fn wants_field_raw(&self) -> bool {
        true
    }

    fn on_item(
        &mut self,
        _profile: ProfileId,
        _frn: u16,
        _raw: &'_ [u8],
    ) -> Result<(), Self::Error> {
        self.items += 1;
        Ok(())
    }

    fn on_field_raw(&mut self, _field_id: u32, bits: BitSliceView<'_>) -> Result<(), Self::Error> {
        self.field_bits += usize::from(bits.bit_len());
        Ok(())
    }

    fn on_record_end(&mut self, _record_idx: u32) -> Result<(), Self::Error> {
        self.records += 1;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let binding: Binding = "CAT048 v1.32".parse()?;
    let codec = rusterix::untyped::bind(binding)?;

    let view = codec.decode_view_block(SAMPLE_BLOCK)?;
    let data_source_identifier = view
        .item_raw_by_frn(0, ProfileId::Cat, cat048_v1_32::spec::FRN_I010)
        .ok_or_else(|| io::Error::other("missing CAT048 I010"))?;

    let mut sink = SummarySink::default();
    let stats = codec.decode_events_in_block(SAMPLE_BLOCK, &mut sink)?;

    println!(
        "binding={} consumed={} records={} items={} field_bits={} i010={:02X?}",
        codec.binding(),
        stats.consumed(),
        sink.records,
        sink.items,
        sink.field_bits,
        data_source_identifier
    );

    Ok(())
}
