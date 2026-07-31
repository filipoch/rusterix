mod shared_decode_plans {
    use rusterix_core::BoundaryError;
    #[allow(unused_imports)]
    use crate::shared::decode::{boundary_error, take_fx_chain, take_len8, take_n, take_rep8};

    #[inline(always)]
    pub(crate) fn decode_plan_01d5637f563f7552823dda865eb30a6fed00c13d2995c80d4d2ec625ee76d5d7(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0x06u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_022efb115fb48629f400e94ea07cabb9cbdcef594f964aee5146e628330fa8c4(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFCu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_06dabc1c16aa6baa394cd5d356b6eac101811b0bf78ce32a1ee893cad4b0a83f(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_len8(payload, cursor)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_085436d469700601353d0df31c30c792ad9ea8eabb436a5cfa1b55a9e6f4e534(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 4usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xFEu8,
                2 => 0xFEu8,
                3 => 0xFEu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_fx_chain(payload, cursor, 1usize, 1usize, 0usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_rep8(payload, cursor, 15usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x08u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x02u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x04u8) != 0 {
            take_n(payload, cursor, 8usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x80u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x10u8) != 0 {
            take_rep8(payload, cursor, 8usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x02u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_09c378716708b4b9162c27f128b3102d386d671d4320823edb55123af7aaee2e(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_fx_chain(payload, cursor, 1usize, 0usize, 1usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_0c116d758a7f7ba39945b489710a90c457fb4e86f9c92a1f76cd523ea2a3550b(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 64usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_0ce9b1ef9da845b5a5620d22fd3583072c32c7e354d5ec6214441b1de18da1c2(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_0f7425a8aa57405885d9531c85270dcc9682d76fd2ba210506ec094d263893c8(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFCu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_11b5eeec9602293dd81df1e73630e0101d0cad8db6867525831254c51ad390ec(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0x80u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_1275ea15050f78a414dfee575c323bb4365108d512d0dbcb10beb5d99231470e(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 1usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_12edcac0462540aa972377f8a779c873184b4b2f1c9d661c844c832c014ccde4(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xF8u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_188d6542f8594ed302c5717682729ad845d83683221f29d505b4f001daba404e(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0x80u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_2037bd3e2e7d2839c42888b96a0a75daadc850498eae8002aee4018cfb12dfb4(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_fx_chain(payload, cursor, 2usize, 1usize, 0usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_21d50ffba16fee97465f5c20d6e3c50170483630f87d5e8eb21dd5a08c61fed4(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xC0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_rep8(payload, cursor, 6usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_2368b254db45002284e5a907193a157c6126362aad03b9ff0ae778b9b6f73b61(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xE0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_330ed57091ccaecab907c5dc52ed53143a607ced4aabe514432eb693809ea511(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFCu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_38983b8df15b1ed639f6a9fa16821eeb9ad0e5eaff7172775b98205d48545948(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xE0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_3a009b1151bead37b9983c73eaf1aad9a88ff8d1bb017bc4406bab77484d42e5(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0x9Cu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_3dd91b9b8b811992d24dbd50b8c6c3f1fc03102320650458b5ba5267d7ac3348(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xE0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 8usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 5usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 5usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_401d56adb82dc8de34c8054fabbe42d8089ffb097cc8926f625a7dcd09065734(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 4usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xFEu8,
                2 => 0xFEu8,
                3 => 0xC0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_42c93d46c80000159659e58cbf4677e531a933d3f6dbdc1cedda0535ea7d03c2(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 5usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 5usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 5usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_464a70c8c4609f7ddf15fa207429012737b518b398c82a66be43f56c3a20e604(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 5usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 8usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_4c04d98fc6961f862a2327ddea880e8c4f59ebafb09a4214dacad398c17c0e6f(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_rep8(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 22usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_rep8(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_rep8(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_52272d53354abd987db1ec43809a32d75dfee6600818b2be1c7d6e0263cb91b0(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_fx_chain(payload, cursor, 1usize, 1usize, 0usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_555b60fe82e9ab6a51a6b3ddc3ea0989c7798aa2add68b547ef8afb94e9c3f50(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 256usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_5757f3fdf8c7c44709136dc27cbafcc20dcbaf30f0b85217cb76cd1d71a33365(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 3usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_5983417f85d8ec79fb98db25b86629416a73045c7adcb4300d687c6e9e78325f(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 6usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_64f2d5a9335931667868e4ee4326dfe4ea1ef976668708c3c4b1ef2032a66d5f(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xE0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 10usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 8usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_fx_chain(payload, cursor, 1usize, 1usize, 0usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_69e97026e764f074ce93d8ba586cfedf46520c7a6f2d7340778dc689f8afc8c1(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0x80u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_6e766aca74a89ce333b5fa40793910a558f79dfa60c769583a547f8cc6b8dfd7(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_6fec3d02d61cb6d51839bad24c9564a933b1020eff03e8f8f2a3a7d9c6a36970(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_fx_chain(payload, cursor, 3usize, 3usize, 0usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_789b944b3012ff526b6331a4a2778b8b4c6841b1c3c6507a58c6400f872f8a95(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFCu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_7c0a0f6a1764642c7916990d9f2df9da7c71968921c5fc756ae61a56ba67009b(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0x9Cu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_7e42c4608f36a22fd5e774cd7814a1db77a61b49770eafe894b17961df539e42(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_rep8(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_7e4a752cb4b819f288c3c7748554c72a1c29c9af448803b961f449ce59cd7adb(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFCu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_86c5e6399738562394b6abdac28ca4a09ae1ec69634bb59e974f5f927e80975c(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_8980c765b41a98b995e5b2ea9568d211446d2095115efb0295671411275a3b04(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0x80u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_89a2e5440bb445ff7218b598789dd6eb69af7ead9093311526bb2b1d8b2c28bc(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 12usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_fx_chain(payload, cursor, 1usize, 1usize, 0usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 4usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_96f545648f01a9dc7c92567a00cd4c9a753cfc7833d5bc7997a4a480085ebf7e(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 2usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_9cf3c209d15f9c9fbf5873f403f0e6947f869fecfe42e6b0726b82f32bee7522(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 3usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xFEu8,
                2 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x08u8) != 0 {
            take_rep8(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x04u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x80u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x40u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x10u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_9e6c7697f3c6c0d37af1a82ddaba0e44847bf40248e58b748a72bf2ddbe5369c(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFCu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_a6821d187e7f5a13b5b56d5e3d66fa08c68fbdf3cac7bb1965112a8c04568e1b(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xFEu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x08u8) != 0 {
            take_rep8(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x04u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_ab4205975eb9d84e51fe82e6e9cce45407e38d0a9e4d17e7a2d8aa4b08929382(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF8u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_ac71346e06d5b8e571e34d30e86f7e5ee131e25b96584ca6ebe0c1a0bb8bf740(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0x80u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_rep8(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 7usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_b1019ff1b3c60ca8cd73f57d31538de70b18f7433bf573dadfe19ce734a9e087(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_b20bee2fee3700a0c1b2c8bf0091d50b80df6784ffde05cc1a67b67bba856d0c(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_c3f9f9eb566170292097a4b08d504727e53b3e5e18d386c4414212e4a6e2e7ee(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFCu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_c6a50aaa98f9dde4747a5dbdc7942b6db9dfc88091c040cf867f7bc577bfc576(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_ca4083dec7ad36d3cb8cdb100acc9dd1866cf22cf64b60bc3f1c48fb869b5a2c(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 2usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xD0u8,
                1 => 0xD0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_rep8(payload, cursor, 8usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 3usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_cc71881427f3443fd6b40b9e14a949c95734622275e5cf8c66a5f1313c89f59d(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_fx_chain(payload, cursor, 3usize, 1usize, 0usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_d100aab2b7bd865e11a5e1840c09b1dfd72bfce7cd81cf29278d0ef54d010f17(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xE0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_d7f70d90043299b3e47bac6f90dd384a60dca27015bdf9fd47ca1cf94cf30b57(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        take_rep8(payload, cursor, 21usize)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_dceccabc75e3da6508152fb8eaf2c987de46a09e550573ee1862ba6862e04e4b(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xC0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_fx_chain(payload, cursor, 1usize, 1usize, 0usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_rep8(payload, cursor, 15usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_e002fcc3917cd4b8443c5bdb8bfdba9d23bb923e6ab398d61751fd11e47614ec(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xF8u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_e7b0d92e27551d9a24cbae272922b3e5329c2cbd5bc8256eddeba212dc1fb86f(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_f296ad8c8c7365a18bdceb32eb05b58ff5a3b065513fba7f171c07c32290b40a(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xE0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 6usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_f41cf966a23980666f475dcf64b4c54bdac22e0f91379d57e9142d261fe32687(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 5usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFEu8,
                1 => 0xFEu8,
                2 => 0xFEu8,
                3 => 0xFEu8,
                4 => 0xE0u8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 1usize && (compound_presence_0[1] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 2usize && (compound_presence_0[2] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x04u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 3usize && (compound_presence_0[3] & 0x02u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 4usize && (compound_presence_0[4] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 4usize && (compound_presence_0[4] & 0x40u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 4usize && (compound_presence_0[4] & 0x20u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn decode_plan_fcf38b4c4b6093c7454aa817af68a6344dc3fbaa450f63fd7bb1f78645948309(payload: &[u8], cursor: &mut usize) -> Result<(), BoundaryError> {
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_len_0 = 0usize;
        loop {
            if compound_len_0 >= 1usize {
                return Err(boundary_error("TAKE_COMPOUND presence map exceeds max_map_bytes", *cursor));
            }
            let octet = *payload.get(*cursor).ok_or_else(|| boundary_error("truncated TAKE_COMPOUND presence map", *cursor))?;
            *cursor = cursor.checked_add(1).ok_or_else(|| boundary_error("item boundary overflow", *cursor))?;
            let allowed_presence_bits = match compound_len_0 {
                0 => 0xFCu8,
                _ => 0x00u8,
            };
            let present_bits = octet & 0xFE;
            if (present_bits & !allowed_presence_bits) != 0 {
                return Err(boundary_error("compound presence bit set without subitem entry", *cursor));
            }
            compound_presence_0[compound_len_0] = octet;
            compound_len_0 += 1;
            if (octet & 0x01) == 0 {
                break;
            }
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x80u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x40u8) != 0 {
            take_n(payload, cursor, 4usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x20u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x10u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x08u8) != 0 {
            take_n(payload, cursor, 1usize)?;
        }
        if compound_len_0 > 0usize && (compound_presence_0[0] & 0x04u8) != 0 {
            take_n(payload, cursor, 2usize)?;
        }
        Ok(())
    }

}
