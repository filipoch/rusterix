use rusterix_runtime::{Binding, Edition, OwnedRawRecordSlots};

const CAT048_EDITION_MAJOR: u8 = 1;
const CAT048_EDITION_MINOR: u8 = 32;
const CAT001_EDITION_MAJOR: u8 = 1;
const CAT001_EDITION_MINOR: u8 = 4;

pub const DENSE_RECORD_COUNT: usize = 2048;
pub const SPARSE_RECORD_COUNT: usize = 4096;

#[inline]
pub fn rolling_checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0u64, |acc, byte| {
        acc.rotate_left(7) ^ u64::from(*byte).wrapping_add(0x9E37_79B9)
    })
}

pub fn cat048_binding() -> Binding {
    Binding::new(48, Edition::new(CAT048_EDITION_MAJOR, CAT048_EDITION_MINOR))
}

pub fn cat001_binding() -> Binding {
    Binding::new(1, Edition::new(CAT001_EDITION_MAJOR, CAT001_EDITION_MINOR))
}

pub fn build_cat048_dense_records() -> Vec<OwnedRawRecordSlots> {
    let mut records = Vec::with_capacity(DENSE_RECORD_COUNT);
    for idx in 0..DENSE_RECORD_COUNT {
        let mut slots = vec![None; 28];
        let hi = ((idx >> 8) & 0xFF) as u8;
        let lo = (idx & 0xFF) as u8;
        slots[1] = Some(vec![hi, lo]);
        slots[2] = Some(vec![lo, hi, lo ^ 0xA5]);

        if idx % 2 == 0 {
            let first = lo | 0x01;
            let second = hi & 0xFE;
            slots[3] = Some(vec![first, second]);
        }

        if idx % 3 == 0 {
            slots[27] = Some(vec![3, lo, hi]);
        }

        records.push(slots.into());
    }
    records
}

pub fn build_cat001_sparse_high_frn_records() -> Vec<OwnedRawRecordSlots> {
    let mut records = Vec::with_capacity(SPARSE_RECORD_COUNT);
    for idx in 0..SPARSE_RECORD_COUNT {
        let mut slots = vec![None; 23];
        slots[2] = Some(vec![0x80]);
        slots[22] = Some(vec![(idx & 0xFF) as u8]);
        records.push(slots.into());
    }
    records
}
