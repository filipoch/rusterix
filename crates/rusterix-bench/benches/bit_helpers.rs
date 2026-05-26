use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

fn slow_bits_to_u64(raw: &[u8], bit_offset: u16, bit_len: u16) -> Option<u64> {
    if bit_len == 0 || bit_len > 64 {
        return None;
    }
    let total_bits = raw.len().saturating_mul(8);
    let start = usize::from(bit_offset);
    let len = usize::from(bit_len);
    let end = start.checked_add(len)?;
    if end > total_bits {
        return None;
    }
    let mut value = 0u64;
    for idx in 0..len {
        let absolute_bit = start + idx;
        let byte = *raw.get(absolute_bit / 8).unwrap_or(&0);
        let bit_in_byte = absolute_bit % 8;
        let bit = (byte >> (7 - bit_in_byte)) & 1;
        value = (value << 1) | u64::from(bit);
    }
    Some(value)
}

fn byte_aligned_span(bit_offset: u16, bit_len: u16) -> Option<(usize, usize)> {
    if (bit_offset & 7) != 0 || (bit_len & 7) != 0 {
        return None;
    }
    let byte_len = usize::from(bit_len / 8);
    if byte_len == 0 || byte_len > 8 {
        return None;
    }
    Some((usize::from(bit_offset / 8), byte_len))
}

fn fast_bits_to_u64(raw: &[u8], bit_offset: u16, bit_len: u16) -> Option<u64> {
    if bit_len == 0 || bit_len > 64 {
        return None;
    }
    let total_bits = raw.len().saturating_mul(8);
    let start = usize::from(bit_offset);
    let len = usize::from(bit_len);
    let end = start.checked_add(len)?;
    if end > total_bits {
        return None;
    }
    if let Some((byte_start, byte_len)) = byte_aligned_span(bit_offset, bit_len) {
        let bytes = raw.get(byte_start..byte_start + byte_len)?;
        let mut buffer = [0u8; 8];
        buffer[8 - byte_len..].copy_from_slice(bytes);
        return Some(u64::from_be_bytes(buffer));
    }
    slow_bits_to_u64(raw, bit_offset, bit_len)
}

fn slow_set_bits_u64(raw: &mut [u8], bit_offset: u16, bit_len: u16, value: u64) -> Option<()> {
    if bit_len == 0 || bit_len > 64 {
        return None;
    }
    let total_bits = raw.len().saturating_mul(8);
    let start = usize::from(bit_offset);
    let len = usize::from(bit_len);
    let end = start.checked_add(len)?;
    if end > total_bits {
        return None;
    }
    let max_value = if len == 64 {
        u64::MAX
    } else {
        (1u64 << len) - 1
    };
    if value > max_value {
        return None;
    }
    for idx in 0..len {
        let absolute_bit = start + idx;
        let byte_idx = absolute_bit / 8;
        let bit_idx = absolute_bit % 8;
        let shift = 7u32.checked_sub(u32::try_from(bit_idx).ok()?)?;
        let mask = 1u8 << shift;
        let bit = (value >> (len - 1 - idx)) & 1;
        if bit == 0 {
            raw[byte_idx] &= !mask;
        } else {
            raw[byte_idx] |= mask;
        }
    }
    Some(())
}

fn fast_set_bits_u64(raw: &mut [u8], bit_offset: u16, bit_len: u16, value: u64) -> Option<()> {
    if bit_len == 0 || bit_len > 64 {
        return None;
    }
    let total_bits = raw.len().saturating_mul(8);
    let start = usize::from(bit_offset);
    let len = usize::from(bit_len);
    let end = start.checked_add(len)?;
    if end > total_bits {
        return None;
    }
    let max_value = if len == 64 {
        u64::MAX
    } else {
        (1u64 << len) - 1
    };
    if value > max_value {
        return None;
    }
    if let Some((byte_start, byte_len)) = byte_aligned_span(bit_offset, bit_len) {
        let bytes = value.to_be_bytes();
        raw.get_mut(byte_start..byte_start + byte_len)?
            .copy_from_slice(&bytes[8 - byte_len..]);
        return Some(());
    }
    slow_set_bits_u64(raw, bit_offset, bit_len, value)
}

fn benchmark_bit_helpers(c: &mut Criterion) {
    let aligned_u24_raw = [0x12, 0x34, 0x56];
    let unaligned_u12_raw = [0x0A, 0xBC];

    let mut group = c.benchmark_group("bit_helpers");

    group.bench_function("decode_aligned_u24_slow", |b| {
        b.iter(|| black_box(slow_bits_to_u64(black_box(&aligned_u24_raw), 0, 24).unwrap()));
    });

    group.bench_function("decode_aligned_u24_fast", |b| {
        b.iter(|| black_box(fast_bits_to_u64(black_box(&aligned_u24_raw), 0, 24).unwrap()));
    });

    group.bench_function("decode_unaligned_u12_slow", |b| {
        b.iter(|| black_box(slow_bits_to_u64(black_box(&unaligned_u12_raw), 4, 12).unwrap()));
    });

    group.bench_function("decode_unaligned_u12_fast", |b| {
        b.iter(|| black_box(fast_bits_to_u64(black_box(&unaligned_u12_raw), 4, 12).unwrap()));
    });

    let mut aligned_u24_slow_raw = [0u8; 3];
    let mut aligned_u24_slow_value = 0x12_34_56u32;
    group.bench_function("encode_aligned_u24_slow", |b| {
        b.iter(|| {
            aligned_u24_slow_value = aligned_u24_slow_value.wrapping_add(0x01_01_01) & 0x00FF_FFFF;
            slow_set_bits_u64(
                black_box(&mut aligned_u24_slow_raw),
                0,
                24,
                u64::from(aligned_u24_slow_value),
            )
            .unwrap();
            black_box(aligned_u24_slow_raw);
        });
    });

    let mut aligned_u24_fast_raw = [0u8; 3];
    let mut aligned_u24_fast_value = 0x12_34_56u32;
    group.bench_function("encode_aligned_u24_fast", |b| {
        b.iter(|| {
            aligned_u24_fast_value = aligned_u24_fast_value.wrapping_add(0x01_01_01) & 0x00FF_FFFF;
            fast_set_bits_u64(
                black_box(&mut aligned_u24_fast_raw),
                0,
                24,
                u64::from(aligned_u24_fast_value),
            )
            .unwrap();
            black_box(aligned_u24_fast_raw);
        });
    });

    let mut unaligned_u12_slow_raw = [0u8; 2];
    let mut unaligned_u12_slow_value = 0x0ABCu16;
    group.bench_function("encode_unaligned_u12_slow", |b| {
        b.iter(|| {
            unaligned_u12_slow_value = unaligned_u12_slow_value.wrapping_add(0x0111) & 0x0FFF;
            slow_set_bits_u64(
                black_box(&mut unaligned_u12_slow_raw),
                4,
                12,
                u64::from(unaligned_u12_slow_value),
            )
            .unwrap();
            black_box(unaligned_u12_slow_raw);
        });
    });

    let mut unaligned_u12_fast_raw = [0u8; 2];
    let mut unaligned_u12_fast_value = 0x0ABCu16;
    group.bench_function("encode_unaligned_u12_fast", |b| {
        b.iter(|| {
            unaligned_u12_fast_value = unaligned_u12_fast_value.wrapping_add(0x0111) & 0x0FFF;
            fast_set_bits_u64(
                black_box(&mut unaligned_u12_fast_raw),
                4,
                12,
                u64::from(unaligned_u12_fast_value),
            )
            .unwrap();
            black_box(unaligned_u12_fast_raw);
        });
    });

    group.finish();
}

criterion_group!(benches, benchmark_bit_helpers);
criterion_main!(benches);
