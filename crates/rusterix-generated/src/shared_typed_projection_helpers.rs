mod shared_typed_projection_helpers {
    #[allow(unused_imports)]
    use crate::shared::typed::{projection_compound_bit_set, projection_repetitive_fx_first, projection_repetitive_fx_nth, projection_repetitive_regular_first, projection_repetitive_regular_nth, projection_take_compound_presence};

    #[inline(always)]
    pub(crate) fn projection_helper_00617dc34d6f1b8f50aa0bc7ca9de4da16d3dc13a1da01b85b4b3959e8ee6245(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_01461f4b52d7c3b3d73da724053f753f0daaf63c6c8ff7cf1fe894979fd9ac8e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_84589ebeb4f4fd2f3b84cb0047400ab0776ad0322141507085862d907245330f(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_01d524b9324bc0bb8d659cd827ee95b59e704ea12fe3f750b1b921db421b5a27(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_021c5d911efeb20b97f1548c3e00b73ca976d698eea691900341bd4e41f16162(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_024f70821c3a5440a71df36f423a514bc6bf5433388270194f02152c84bf0b69(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_031feb8bc48018b8e826bf848db8630bbfb9ff612cbbf878295bdb6da6c857c8(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_035f6f0cf2fae920f3c9b4a2ca8fa342cb1e1d6b0b3393b9dbc48412f857cc56(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_04a3f793999647eaa268a2daf1876a6c401157ed9fe911afeebbb6d3c42dba50(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 10u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..10u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_05603949ca53fc70b20b684a2f562350ea893c61836e7af3ac81e4e6c4ad8e7e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_06f5f1d7c3bbbf1988644b3b3c8cdc4b8785b0eb9deeb92f5f47af296ab8afb0(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0715cf5549f557b05b9632c1a8f52665f6fd9c4ff8238fcda1cf28df8ff363e6(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_08168ecab933cca71a02b15b702289aedfccf1cbb9b45d2993930f66073b08cf(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_d83ef264784e871110d1dfa7820f8d5e2fa70d37fe81053ed01b33867d45e87d(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_1275ea15050f78a414dfee575c323bb4365108d512d0dbcb10beb5d99231470e(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0867d53cb408602fc45e6ac8ca1cba09a3181593d63efcfe3afe0bdceed03854(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_086829a98da467a04d8708943021572289f7a470ebcb04eca26de30e9e40449c(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(4u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0b613f52210ae0e173e90af162a6599ce5b5b4bb850f13b9e1d6e891c22f201e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 14u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..14u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0c4c7a030e3b2a6a3e28c95c933709d9e36ed69f1503d26c43959d2394b73341(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0c9bf9a7fc9cd673a56fb95885cd0b3d1d21fa11fe19c9e024e09f17cc38b757(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 29u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..29u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    24u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    25u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    26u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    27u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    28u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0d6c9d30068d537d8430d257b06b3a342df97ff1e2baa39c994dbfa7430ae9f1(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0e65ffa5f6148faf8523c044dfe1c5807409632a58aa3c1c91db6a45b6c00bd7(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 12u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..12u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0f49ac48b1f07c387356929cebe52dac124c589b97db5baf1428d07c757cbd08(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0fcab18d39ebb5e47aa9a3f09fe0e1576b12d47d6e34ee85be0963178143a1e9(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_d83ef264784e871110d1dfa7820f8d5e2fa70d37fe81053ed01b33867d45e87d(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_0fd342633d3c3fb1a74663d263c916b25f7d6fe51ec9323cd96da56f1c240744(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_10d368c706ea473c997de1d1f86f65c2d3d3d4e6695364431c8ff262eedd42fe(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1142bd04ed57868c52e5e45386dcef5bc84f9ca536b776964b826f64d6912fcc(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 30u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..30u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    24u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    25u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    26u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    27u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    28u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    29u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_11594b4e68f3e48964b1fe4d8cd8c5ca74854c2e544c3b1b0a3c431c4c0bde92(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 16u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..16u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_12ab3a5ac4b63e5fc111b4349c224e7d3a0eb9358867b9f248b0cbdf2715ba35(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_14b27ea2189a838b86c1b0a44a1c71eae68382bb6cc775946a9017d26acb453e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1715818f5fd4c49a9b2a97433d7f6aa952ee70c5f89c0c37a1e45c6e303f6509(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_84589ebeb4f4fd2f3b84cb0047400ab0776ad0322141507085862d907245330f(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_17b6b580c57d9e02bdeb45214fc8fcfb3d365cd8b0862c5d9195403b808d69ac(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1830770fff6daeb3533e5f76fa1cfcea2a9a296466b2d1a551aed0ba4efd7887(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_19da16cbf368364954de8d6c700b7ebbd64c3d5bbd3c6dafbcd8e9dc6eca98ea(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1acab217c3aa01e8f155537abb14f000f5bd0570a5ff7a1f753359a1a5e0e3da(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 10u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..10u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_d83ef264784e871110d1dfa7820f8d5e2fa70d37fe81053ed01b33867d45e87d(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_1275ea15050f78a414dfee575c323bb4365108d512d0dbcb10beb5d99231470e(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_f7309861545329d7d804559751090ee2d66e1fc769b2779ceb13e67b69cf3c47(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1b2032297ed4230209b9da962027cb76f9aa5c6977bbf71e28cfa69c58352a46(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 18u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..18u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1b73809e28f440c73e133553adb207fa43430e20b2153d08e5cf57b90aa8d812(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1b9b3b49c6e52ac028e1a38a8e419fc7732c0fef8abc253a38353b1fc6de589a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1ba128c0088f4eb99f489b34e17bcc42c1c36cd7166a8f2717e38ee66b6cd45f(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1bf836abd6212888bc00698cd30709cc9bd88c4a2123e3326df1a4646bb3de83(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1c09bacd87f33037325c185f117d6d78b41dec52fecdfa316f32773412e4eaae(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1e0abfa9ce6fae735b72d89d385414adb3fe4f50328182159d2a9e98a2cdb237(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1ee0cba886a6ec18867f2e258c12e868a0ac0cd29d06c9fece17b8ef1758d906(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1f34305b31bddbe79a4d78cc4fbde6156587e8a7e99c5745189ecf0e4771aedd(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 22u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..22u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1f59d6aca924f6d2b4c2a20fe6a6e0577158cc1b6045720bf4646aa83dc76c05(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_5757f3fdf8c7c44709136dc27cbafcc20dcbaf30f0b85217cb76cd1d71a33365(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1fd9eb2654d192948b02fad22a91d8213b580d34d35eebfd6d85ddf8234620ab(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_1fe2a56e6bfe4e934a17d54ad4ee6436015eec70c49f886f758b2ac816abd97d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_209af4d73582bc3d86046551e72bf5c9ffe99989c3688f96712054fd37631634(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_213d2158554dea44d6e294d2bb3555437789ef102d342cefdd1bfa72c71268d5(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 11u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..11u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(4u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_240b12b5d93a676a1bafaf8f736ae0a85109609573c149fa730084ad0964e60d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_2454b85e3f698174549378ff351a95202b824f1cbc956f404f6a44356f7bd0e0(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_2474d4db83a368a81da74ef556159aeed2a84e40ee3bf99d85bcb414af31b0f8(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_27083bde1edfae3942356faff0e484eae1d98c0c0e7467b1c3a7353c491355af(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_27843dc5cd1dd36ee258e228075936a94dc397dc84d4676d1ef1fec98e4cb203(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 11u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..11u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_278971f015d66cccf0bd5c71b78a2fa873295954aa8cd1e033b4a831aef23b1b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_27955a0073d5c743e05eaf5c029e5c82e062aa11c1e4899ab641987dd9d438ef(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_28115edce64252a84e2780e45cb26427149c75c55e44cdc7997e95d6e86cb972(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_291895773567180b68987b78eb5ed86e2293e3a9461c90f8df2abe0ba30cff13(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 19u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..19u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_2b004626251b4f383b694bf4a3533e918f32a5b0a200bb8a936d3adea2e45818(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_2c01e01d58d97bcd09fa35d9dd060fcc05e733d2b674fbae1583647ec5c23263(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_2d830687ef0ed9588b4406385d54bf722351eb207a27bbdc8655d8f394209b20(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 26u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..26u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    24u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    25u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_2e2ae88f7413ea90df5f37afa337d7803642be912df15fd104c300e29cdc239c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_2f4724985c2c6fc9abd1240a430877a88daca080a94cbc9d02883fae8a95af82(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_84589ebeb4f4fd2f3b84cb0047400ab0776ad0322141507085862d907245330f(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_2fa39211d4cc5a610169647f43915933c1f5877194a14947c753871a4f98e1c5(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 15u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..15u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3264f8d4c3cb9a6596ab9fe841d6b28183bc61d240f3b69b5a569a6484448856(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3334b0d8d54baa2a3bfb9d0312fe3182512ba723dfd66fe60ac2d1fc45bca151(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_350c44b0d3caa5b8e58000d67f84d24941fbac6252fd1891eff2c0cdd72bb300(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 10u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..10u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_357ed61ab3d8d3403029a65950794d1434f1749154f3aa05d6c1c205be8b5983(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        projected = projection_repetitive_fx_nth(projected, usize::try_from(1u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_35da7bb05c9d7f269a1be75d782a1467d989c6bd83f0a0ec11b3a2f8ef3bad2a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 23u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..23u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3645c3add19fe1ad3d54e3c3be1c066aa2561fbe71b52ec06f7e6c4e4f6ce124(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_383bb235fdd24e77ebccd63e1483121a4f756b369221d0d67bb7ae6bd784d9f4(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 16u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..16u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3893bd2a262cf0e24b5da5224a3162b3650be1561d66627fe113802f6248c73c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 13u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..13u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_38c7ba156e81e2c7757d39c07b727cf163a2f090b5881767e5ddddfb35ded9dd(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 21u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..21u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3a183a754c64af9ff0b6e239eac012daffbca4ae7f3344ad266b314a912f605b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                return None;
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3bfa941a68ec253fe0556bb0a379b32c7313174ca493b1489dc36358e7288b79(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3c33b6ce908c0942146e355d3a5732e1b6e48d770e417c6a234761cfb17b3a0b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3deca5bd83265235ff2bfff42e64167b1038ad95769061af60a680e0745eeab2(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3e093326ea850d2ec3930096097352e28a716baa57cbcf193d89678ba1d20d0b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_3e3193a15858ed59121885f5ad578ebb8540c8181fcd9fa600c8e5ac2c4c17a8(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    5u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_40c32b38ff50a31ae31ed445b9f3de838007b18721d8caf74145862a34f5d2df(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_44ab58ae16e23f7f17d73a107891a606db1df9ee86767a1acbacda0faa5b527c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_47cf5dffd4c59ef38c0c11b13162e924e8dae8f81ed42a539e2fddaeadec41c3(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_48de0e34470c1bdeccd12d95e65a0b00dcfded8996e019d7644113e95ee5312b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_49580cf1bb7394d4cb37a9327b083fac21fa9fdfc60bfc6fd95fec5a3382c33d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_49c0e4b96ad090c79fabb68cb04ee0b3666a6370c6b493ee17afc89348fb00dc(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 18u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..18u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4adbbecaa853dd0a6186b0dc7367865595f219d5965014090c8377fefd2d9093(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4b49ec6b4399a1cca55422666b881a2aa2260673ebaab2b6938d65d47f74e93f(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4b6ed9d790f56c70f7705b5f5a1be7c02c3b4d4e402b7bfdf5355eec9e7c0558(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 17u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..17u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4b718fa67024d004119dbbd71fe2e40c5984db7f74be47be2aabdc50ba7a3c8d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4bf9f6ed672f640be2c7c42051a8b9b5d8b1b7c98b422cc80c4997035b6e12d4(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4cfcb6f17090d6c27844a085ab2af6259b4d6b641934d9032640d74feb466c1d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4d27c92e43aef9a0623ef2966a44b5eecf18d43f52179aec483936f80fb711b1(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4e8a791d737d5860ab63f6fe524d64776d5a7689f9c89b83f883def714f3777c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4f462de42b3ff4f2ebbd026a1b91857f7303fdeff41ec2c877964409d08db0dc(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_84589ebeb4f4fd2f3b84cb0047400ab0776ad0322141507085862d907245330f(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_4f79162c129440bde912534b4e15c8540be593d22eee52f763bdaaaa33f8d2e0(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_5093c0ef3217c993987b88dc8b666fc9f33bb35c0052deee245e973d074b64c8(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 17u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..17u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_50e7f4e81949b651fd9f3d3d5a1ec275a4bd734e7eefb0c5466a2fcc7a218a06(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_51140348e46ae414635875614b7117628bc3dffc822eb04f6e0026c13a7d4cba(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_5245574527ba856be2e577108e1f5a6c8d99d76b6658a5fab0a77c63913b05dd(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_536887e5a4f848da3b74b4fa3b4603ce56f53208e8ea073db9e006c0d2891d14(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_55174e0d4fed355b6300a44d69c0e67f632f3d15f7b38370f586cf1c7783acf6(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_5552bd424961d892e9d0795201c0b4c53c1a266962a087807e2857759cdddb0c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_55aae335cc33d996be85df05260e4c3ec029963da76c41e9d3e6f7a5587ad252(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_84589ebeb4f4fd2f3b84cb0047400ab0776ad0322141507085862d907245330f(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_569d234269dab852c64430a831ba2a49d3bd952b2842e664874cd6f934167d1e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_57ae20803c95e1dc0d9f298030ef884e86c0b13ed93a3d86b14a1f7e3e59c475(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_5837464bf17b2047aca6299489b1b3de4a223fa45a3cddfbb7aa438add9f989d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_d83ef264784e871110d1dfa7820f8d5e2fa70d37fe81053ed01b33867d45e87d(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_1275ea15050f78a414dfee575c323bb4365108d512d0dbcb10beb5d99231470e(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_f7309861545329d7d804559751090ee2d66e1fc769b2779ceb13e67b69cf3c47(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_587440a091284253146f04d5df8c0e968c17e72c73dfd7f85244f7012736cd13(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_5905c169f08c6bc7bbfb1d7247b9da097c43e21f5545d2f20021e66e069621a2(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_591fb2cf7460adbc4ad39c2ed69393be91f1a89e5e67bbb39cfcd2888ab4f322(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_5987f66735d62ab1d3e5b867168e8b24d46dd0328b1e9f719f36495e696fd6e3(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 27u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..27u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    24u32 => crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?,
                    25u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    26u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_5a8df7083d0a4206576d6cef9488ebe8677b6c673a12cda70a3505047dad2745(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_5b395d32e9665881345eb82e241292dd0ef8411bbcece831e6ccd9c844645495(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_d83ef264784e871110d1dfa7820f8d5e2fa70d37fe81053ed01b33867d45e87d(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_1275ea15050f78a414dfee575c323bb4365108d512d0dbcb10beb5d99231470e(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_5c3c58c538eefb6d307e9bc13e5ce7c44a2577bf741173d0a2ff80f8dd33aaff(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_67acfbe1513424037a40b282ceb12883244db023f2e0b0179b68159bd1559a76(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_684e7c4b2b8ab3536ac11cae92a6649391ba7b44216aaac823a3cfc454ffa089(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 23u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..23u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_69a9407d37dc6e1ac86ad3d7ebe6d4316a948aab74c80bfc979de8664897f6bd(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6adaf55c45ec6828a7a10468a00e20727691e42df363c218288e5fcc22b7a83c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6ae43f693e8f9904472fabb9eacc3df39e6036e6b633fd0c80b08ed1c1e6e5b2(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6b5f93f2a15b059e91b965e8e69e66cb07e8dd05ea84b825c800708bc82e0700(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6ba4b92f0d2364d010836cc3299e60a068c931906d67c7eae302f94e0c438b9a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 13u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..13u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6c048b20c0b5513bbc2b9e9ce07b852bd7e3fd764962f2f1a457c5e826707f10(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6c40fe3081733c2a351b4aba40a9004362a5d1e8e670a565425f485cc49a1dc1(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6c9705662a7acae8a3b91cdd0c0c0a1febb490b4f43d3888143f6136af4397df(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 10u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..10u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6d3ed5cced6c931a0ef808b0d98ed3101592894fa015a03ffd1f21a7198d494a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 27u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..27u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    24u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    25u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    26u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6d507a139b10568571b498a884eb85cb7be00431780fb77efbc4a14af836084b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6d65cde21fa71b33373233d01b07d9ef33e6132a7af2addf4bb630483f70d924(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_5757f3fdf8c7c44709136dc27cbafcc20dcbaf30f0b85217cb76cd1d71a33365(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(3u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_6ea0e27da0be1a0a12d221303854a3977167bc16dafe8a205bdb57cde8f36d31(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7044f6ec3d190c97b3cf784fba9475cbf2d04705a19c0798422dca756698d2dd(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_707ce162498c3d9bddccf466f19dd78f67dff3a19540d27f0c1b4c82f36a8eec(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 11u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..11u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_70a0412d69106c1c067473b31b0d379d93ccdea34c8133ca4505921caa2805a2(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_71cd6a80e96665daa8ac07c929807876af7db895406de50fa6b436238c9a67b9(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 17u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..17u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7627f4ee5ca96f351d9231aa8f1e602c6d4026862ff1906bc5119ddc3ab293f1(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_78910cc6fbd3a9478bf1a232b115878ff212305a7ed8a47d9bfa279bbd5006ad(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7905d4bc403bb0676d3f54c3258da96d2465e05ecc9d69754cc0a71306bed06c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7b75ce0d2758c16e3d5e18cee9b9146b53258b2904971afad1e029a444652240(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 10u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..10u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7b999e34f4a3363ccbc1fe69d53920b967ad898a94879f9fe0f86753bfeafd2f(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7c24e7bc7ed5ca05ef0803f05c83ab86d64914ea1e6b957b81b202f6de9f51f0(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7c44a9843abf8954da9ef0dcd7dc4a1e9a74d143159396264983b3c1fbd49ba2(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7cc40494461580080d6853a15ef2592a90b943bf0f9d51190fee9261f403d0d8(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7d0b6be368ff1d2e303d78298a55187a5cba0f3fda63293fbb23c77f085a870d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7d7ad3475a1654a54ccbc65c6ac0bfa854ab4bb77e7deb69f9af1bcbab223951(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 12u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..12u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7ecdc90ad891152454a3e28f9cc9874a71fe34e6f8c7eccbb47e2c3c8df249fa(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_7fa249eea25d50ad9e23f0e3cfaf18edbb7acbc963b6eabd78fbb27b34e42bd8(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        projected = projection_repetitive_fx_nth(projected, usize::try_from(3u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_800822f208eab41f737e57cfedb8cf80878c5adde64c6ead9e0d86c05611b9a2(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 13u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..13u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8094d90f7426358c7086cdbde95827bbd7ce58d6902d934029be1fcfab91ffce(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 11u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..11u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_812c80ed96e7e056b802437df394e8dc3da3d69b0b6fa6696343afc73dc012b7(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8266a0455f049bf6f488d356db4821305935ae8c28de70c3c8becb7321daa64d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 25u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..25u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    24u32 => crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8294893b1baaae9f508b9eca81c037bb60e17b6a140b4c9340f198df36d3aae7(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_830daa3db34d41163029a34c5e2b99940a9e95517a179cc5197c97a2292c4a83(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_863cf083f1eb0cebb83d2e1dfec1b31863fccd0079c69a963a9241d6f31e02dc(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_86d2b4c642b71690595e7d69a36dceacaf67fc555f8c983b8e12bcf75b2d2b31(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_86daf2f16a3f5d8e11cec800a637459d81f0b8394920f936064f678ca9d0d7a1(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 12u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..12u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_875b178a6b84725aad423c1ac83030e6b68afc24de6fb105198fd62f49622eb8(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8855508aade16ec573d21e6a485dfd0a7624085c1a14b5ecdd6485de0c6839a4(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let projected = raw;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8872b2d85adeddc6c4ed3db660665894933b3de2ada508c7acce1cfd1ee79f09(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_89a55af8377f09f19539b5b78d9a345e318674ac18e0cd65b7111553c3418e7e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8a0511313934f2fba68e9184b8855a6b2388e7dd8c8b2980c09a4ed7f903c8ae(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8a8006b7dafe38485f0ebf35b31aae3035bb5644d122232a1fa8de6e1247e80e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_84589ebeb4f4fd2f3b84cb0047400ab0776ad0322141507085862d907245330f(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8b8151f6bdbce08c307116465e1c5c7c84dddd3139e36a05c0f50809dd4ba370(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8bdae108289b0ee240415deef49104de86943a5d1df28b8dea9eed0c511de2b5(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8c5d1a35d82725cde3dfd6966a7355da78339bbc5e83f838a9d0669c898880ab(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8d5aa9ed2ec28b39ffacb331069d057e76fc5a729f70ac508e4d938c80bb75d9(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8dc8309b4468abe343d7cf343a03928c821ce163cabd4b21b8b129dc071560ac(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8e2862f525036b04b5b7dd2fef4f5596c9b71043e5eff1d7966526607a4f453b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_8e98d571a6ba7df71ea8c30962952502986b602f06778ce7f7c8f5b5451c6e8c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_918f06d63167e7c2906793912c64477f7c038a194e334884663346980d2187b5(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_91adb1467b8ccbb217ab67a466a7e36828fc288a0ada428fa4847577d0e83dfd(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_91b7f78b44f5ca121ba141c10e3ed10c0201a500be9e9316aecc7d3d09476df6(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 20u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..20u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_91ff2883531e68d69dfc15789fb3bc4abef79b56d31f1d6f8e8adf263840b377(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_9222b7e1f2de880152311ca7edea4c64ac67917ea7be7eca0adceb4e8bfdd1ec(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_926fee184324a7e0a267ff1289b681602e0952ec8849a77f143e8b35a688d7d5(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_92b6119f2071cd9572d956ac460842426276d25c7f0ddceee91c33d23d593513(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 10u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..10u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_93879ca19c1c62b970f2dd47e10307b4ee3a3090e1399dd3fb03a0fe84aaec8f(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_939c17d2e117aa005101387e93388f65b4c229a88ae3da85572956dd4f22f435(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_93cba4fff874467e2366833e614f3afdc3eac6a833dd7cf8a53aee0bf7b4a65a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 16u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..16u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_93df182648d110cb0a4979b076a56829267838fb8f9508cc6926a6f1422d4a78(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 12u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..12u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_94b8a7a10c57df1c16769c74dfd6cbd27c22762b4ba7b371c5bd41501c76bda5(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_94bb23f223c3a0d2d3c1af5c1ccf73c98992a0396efbc53228fc83006542e708(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 14u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..14u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_9529b18d1032f0c153922f77cb3b358bb8c269e595c7923f2b742f7aee25cf87(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_957b88b12730e646e0f33d3618b77dfa579e8231e3c59c7104be7165611c8027(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let projected = raw;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_96028c44b4b377bfcf51bb3f547cf0c747bfb4fbd0771e3dcb8e58dbe045364d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_d83ef264784e871110d1dfa7820f8d5e2fa70d37fe81053ed01b33867d45e87d(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_1275ea15050f78a414dfee575c323bb4365108d512d0dbcb10beb5d99231470e(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_964882870092ad065c30b15d634d6dd9a5a6435de02dea630266be77e649250c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 17u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..17u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_96b47af7f5091841b70e99963e2f335b584841fdac214a7b208576b1e175ea27(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_97e7052d8217552ca437c6c4e3fc43b7f432a815c0a224de832a4bec31e91dbf(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_5757f3fdf8c7c44709136dc27cbafcc20dcbaf30f0b85217cb76cd1d71a33365(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_97ea82795d8d5d0a2e4e6f95b9b92107c5b8e59e52b03441109f5885d2ca228b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_9889dbc53f08fdf166a9bc486645230fee2cc08966ceb494ac457cae3142b0e0(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_98b66747b437aceed288177eb253d950f9f546f8e2097cbd006efd1f0928a46e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_98f607275b98fdcd0106f117694eb11e90c9ccdd9ad11268a6dfd8ad340e5f51(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_99ebdc47985cfc3f91d6812c81e6f6c50fa1c94dc6785ed08572cf09de7a8d1c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_9a326448afd2679132161fcc9d17aa375359fb8287e7fa7a26a0d93b1e18a53d(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(2u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_9a72ab96d4113bd36fddbef56bba8d4f2e2ef18831f156a4bd46202164e17971(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_9b8d44f677f927c65b5590be013bfade78fa86303cc7eec8e98e47e0d932ad5d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_9c594e278acb28c4912bfabcecc76769807400d35cec14791e6a7781c728d270(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_9c76d5d9a134a3fd9a26c9ea6607b5e857fe55414c06f656cb38327b336ec602(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_9f74662539cf3df0528e04aa44b3fe44f895a93613151bfe77df115ce6a38c01(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a180120a06afea005a3ec28283ed6871f9c6e7707595de2e451b92e69f5cdea6(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a225454dd621a51f62ad4497f645f57640d9ff95dd2c65786ca65256196d7ec1(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_d83ef264784e871110d1dfa7820f8d5e2fa70d37fe81053ed01b33867d45e87d(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_1275ea15050f78a414dfee575c323bb4365108d512d0dbcb10beb5d99231470e(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(1u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a35ea30994a3856848d17b387233d7997aab2eee7f60feca7fb52cd466fc2b9c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a37ec3a53a3e612e8b515bf77200445bd49886579dc513a1e71eea9dd6a9ad27(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 16u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..16u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a439a850f56cc780d55308993a78300eee02b62c270793c5608686f527a6185a(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_5983417f85d8ec79fb98db25b86629416a73045c7adcb4300d687c6e9e78325f(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(6u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a5d785c28921feb3b854b611840a96f0be9fb305adccafa875a91e813533fca7(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a6e48e6e67c3e8da01242ca7b40f043264c552b0be898be4f6ecf40531ab5c11(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_9bdd14331f2177d6b5c752800ebf3dc1730bb2b968ef8543fa6146fc43ab9b0b(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_d83ef264784e871110d1dfa7820f8d5e2fa70d37fe81053ed01b33867d45e87d(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_1275ea15050f78a414dfee575c323bb4365108d512d0dbcb10beb5d99231470e(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_f7309861545329d7d804559751090ee2d66e1fc769b2779ceb13e67b69cf3c47(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(7u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a7502de9e9cea9f08d38cf5657c7867aa76e69c977e2f7c8c990382a88cafe50(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 13u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..13u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a8573674f9698812448bc148ec04e354fd0ba4a57c56ae9209eeeae82f3fe701(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a8cf3408559a6eb84fb3633c366f9502b99efb8a629bd2e53bd3f0b6bf295182(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_a94d76c7599911ee88bf33d39c8380e4f4ca47b6b59b3c7259117118b66255dd(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 24u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..24u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_aca669b67e3d8c5091e151dc6953a0107ae0835822abb1ddf18d2dbfd138fa1a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_acc8dba261f3fba9d40273fdf64067c6a00abba78ba7f42dee1d24f25bb45e4a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_afa641d78e5b4bc13cfa2a99ae8cb23fcbf4e533dd31a928ea0e442e51375255(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_aff072423726f6a3d1abc57607a1f4978e5523023707b37994b461cdce0925e3(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 25u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..25u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    24u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b29abc734b5bd35f1aa34d684d6419d033b17d00f58b56ae9365805fd6f329a5(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b4311475e76dbe4169c62d0bd92bb712a17ce80360107ce0a3f52c33d8ee7a5a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 15u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..15u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b5c716814dfb4e32baadaccb61279a039e743b861da9bdc22e9a0a8784ed4466(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b62e53bc0d9be4799c32114bbd593ac4b095fce0cd2927467fc90463d9e9794f(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 22u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..22u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b6385abed3d15cf633cb78777cf348e51c4c4762b414e595e9f383d3bc1d3320(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b6875f682ff8661031a8f76ac9c21a0e92923b5429aabf9c54be728373905796(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b6c0fe02b31476a7bbaf60a3f08dabf93472cf5464596926a1428ede2f21b863(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b7997aba7c2fc0a2d65a7f62b743ccc25dbb58a86daef146b13050cae5ed5eb5(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b87f683f7ba4cec4b641720c7c10d47811f4d59475bd98bf81d906850fbb1836(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 12u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..12u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b8b16a63b16cfe511f4ca2e14e5e8d997617e39efbf6f9595ec7a0c0d620e112(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_b8e3f4f34be677edccaabd6168182882b8e643d4de01cab58809579492aa9fbd(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_bbe9b973df7ca6fd90a971afa88a52fa3a047b4055d2f5feac4307d4db081306(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_bcbc9c000fc643c959efbe1be26eb9bd2c191530a8966937eae3487f7c48028a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_bd131fd2e363b35d725aae709e3ac64919ccff649c76895ee244e5c7ea8418aa(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 11u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..11u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(4u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_bfec1b171810fcb5bff8786804015186548d51c16ec72b843e3a32afccef63c1(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_bffa1ac7fc9d63a70336f7844a33182650222ed1bf9629c1003175dbb997e51d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 20u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..20u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c003618c859daed9b3cdfb6b0ec0d55c045b887423a96fe25b1e94a4b48bf379(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c0669bd6adb8c3f4971058003a4d293e6fad0737b3782332252aa8559a28fdab(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c11256278b8ee9b02b793d34eb0714b281c4e1c0fd4ee8a2ae2e2ffcbb31a9a0(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 15u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..15u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c2625ce18e67f33f1ce100e943bc697596cfc9fa0fc7840c97b2414a7015f038(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 21u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..21u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c275ce2a36db7d75a09b2fdcf744e21f97f4fe602ae2f5c5565188db4d404cf7(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(15u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c29924ac19df765c93578cbab2bd5338a783cc214779321ab81c986eed22098d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c43016696b7dc9f965b42da973d2b4a12a803af6b9f893133b63aec2a3f09adc(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 26u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..26u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    24u32 => crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?,
                    25u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c7445c31c1311ff29f323d0171995a2b108d0bac56c2224e85b2da8d52cc4e4b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c863b941923eb2dbcbe8ddaa2da0419d95b62d1fef48d3be21bf604220377e5b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c893781117b4b185c32aec7d4284918714893e6e2e50dddb849ce04b9f4bc44c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_c925ba84d7cc8413b30ff2adc68f7d74c1ee09214d20d93597ccdbe73cb69c28(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ca0892b332c5dddcc847d2af00732edb4f86d80ac83fe6a71e97a4879b976dc1(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 10u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..10u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_caf720660a5fd190edf9f295baece8876f4554e5af289282e7bd209855525680(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_cc5fd9a5842cbe74eb76224fc7328552be7c2591b63cd1e255ab512f455eb2df(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 15u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..15u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ccdf99f2497dddab635a8aed37b2daee1e374b23dfe4557980b7b76910f076a4(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_cdf7ad8582ed297c37fa52528f9558747468c2298766f2eb50b4887b9b0c0cec(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_cfa772fccd8d44206385861194017df67e65309a3170c63af92ad6638363e92b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d0154190e3d740b1026b1fd7b8164c37de3f2bfb2e7535ca540ba7cc6913932c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d052a3bb779d7f109fac1f406148b3cf7833a304b3ac96ab004e655e7614bc22(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d0ed47770d79cb6ef9df54dac36e815af3c4ace11802edbc5c1d2e923d8b8bf7(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d112605a03f0ea5d6605ca42b05257612f91befad38736365a3c829d22bab581(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d12f1d1bf75788bd191ff245d2d456a2c8a70d22ecfae7730091305794fd2668(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d1f48546a7013ce652ff5acf8acfd8b767c8a1f995cac866c0b3db1136942f4a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d2f82481272d0e09a24e411ebaa34ce8aea296406d34bcfd4362d5481fcd2ca6(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 14u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..14u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d3a5a44577e52f03636330b7c864a75066c27b1b552f42479c53adf7a9700904(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 13u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..13u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_9474ae4af47da34260421d93580e6330073e71306f8e4bfc87dcec10f546c1c5(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d5e76fea07073981929164c5dd1a4f72fa2dcc61e1ba9bbe5484d2da6dbc79df(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d630ddf23fee903d0fc30df81b3f1d335210c9e372763c1ffb3f64e4614c6667(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d9305bd7cf7fb869d8bb3ca4e07411a261553de060ea8620ad027684541381ad(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_84589ebeb4f4fd2f3b84cb0047400ab0776ad0322141507085862d907245330f(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_d9ef8cc076e151349786bcacbfb9d6904b7c47bf4721482bd2022c2cf0f3e2ea(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_da558146dcb7a5ddca901918002c00e0febe48b798a21a7d3012575a619a011c(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_da9814075b9e310ac532401bf805932b07ba4b2430920e2154eb261d25637557(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 6u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..6u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_db0cb480e2a65da4817dfac8eb15d160533dc63427ce73294880d45100d3c363(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 19u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..19u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_dc8608cdd2148928f32892a9e2a3b6c1b530ca9c80c47bc5cc6f2a13eb342922(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 18u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..18u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_dd105005f258d3e66f923440ba9fe991695872d8a05ed2a06a2196bd78ef9fd0(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 14u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..14u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_dd39d3541c59727dca8117dad928c7a1c213bd016f38d1961ab806ce3dd7c9d9(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_dd6d254eda703b98585a2a89e123b741eaf71bf7835c053df17f54465a03333e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 11u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..11u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ddc7b08519ed93f0d2cf0fa5281d7dbda4d3aab1a4bbb17b0325eae2857f9778(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_df74941fe30daabadf7bd738e5565b9a3f262a03718fd4ffaab3cb987b4a2a80(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_df99ffb67d974c26b2e08f475452eebcdbce9d721e105059a00a3bdd44853483(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 24u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..24u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(8u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_e43fd368ebe33d1509713c94200762e9306103d9c541b1bb53e3557ab0126a64(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_e46a100029928fdd7b09ce045e97339c6cce2f214e56a2c94e6c9ca46e28adf6(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_e5b0117779597cd8d5b5494d0d8d592996659e267d70023f5ee73fb093811082(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_e6a67a8bcc8dc9355a5139fa1952ecac94b2da0c9a21d584df4a1b06833f55f4(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_e770b5de46d21b27c546a19eb4eb68405087c4cf1e9eef8f37a28cf705d80772(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_84589ebeb4f4fd2f3b84cb0047400ab0776ad0322141507085862d907245330f(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_1757e6aba4d0b231a9bdb6c637830d52e713a8b6f62300d7ec113edee39aecd9(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_e7e7e6c5bc803f8b37dfe8d035b7b97452cc7cef0f8762475d96f177aabf5ca2(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 20u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..20u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_e8122230fd3e6aca8022637a1118ba87597479bf875fff7dd2f73e3c06c641a6(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(3u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 9u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..9u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_e8389d962d2748e810c9c1b61240162eb340fc96a7d8fd369bfa3a5a84fa837d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 28u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..28u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    22u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    23u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    24u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    25u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    26u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    27u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ead71990eda1c4975f182a7c4408bb7db5176c2808833d7dac34d5aff76fdd9f(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_eb00426b7e8f77641677963cb362d8ec70bf50bfe574a6a1a831c1e92d458032(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_eb6c36bb7b7a6003e1464baaa2d0099ec992eabeb2979d1493e9ad73896ff8dd(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 0u32) {
            return None;
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_47a658c1bc781b72cecfba14dab5d158af06d80165dad231f7453ba2fd0cc6af(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(8u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ebffa929ce0d979d50ed2fccc068e6a9a8939e4e628614f2ac8a6a56c2fbb30a(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 22u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..22u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    21u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ec473b8b213547a29a48b29b1ecb956bc257bdacb34e95a2a251dedf91022cde(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 19u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..19u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ed1d3c211a760a579bfba3c779aed6d1f63be97a785931c49eabbe433a123947(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ed2ac64aaa62c2b51900f6df28eed51c18b5cfafc34de19037d090a2c4fb005d(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_66f7a05b551db47bfdb35d201b52da40a39e09fdb986d7693829f81f6d41ecdf(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_f044adfc579f75cc3ff4a40552eb2d5ca4afa879a4436ad93300c34b59000742(raw: &[u8], element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 8u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..8u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        projected = projection_repetitive_regular_nth(projected, usize::try_from(15u32).ok()?, element_idx)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_f121a629a3d0abd1f1468799d5a3829b3a577aad556a32245bcd46d3969dadf3(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 7u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..7u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_f46d6dcb007b31158a94d33ab53b17f6d4e17617c8ab2740e2d6ebce3ef4e0fa(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_f4c12f7886197f64716064bc4f773ad9d83961e72b3256d3717aa6c2066bb98e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_fb7cf96e0f2f7269ce2be1f8694fcc6634fa5424622a0f1a75070ea5297cf089(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 1u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..1u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_fbd04811982847a566eb802fe26aee9ddd211baacd33a240fe8235fc3418db52(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_fcdf42d2310f3c380e81cce70423e9f7b42d1c318e910b681d38752a05de9b06(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 4u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..4u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_fd77e2999fa41dc4bcdcaecce28819b5078d660e549c959e73fda03017ef179f(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_cb6cd83be2d097b59160e31bbe94c6ce15526c23aaa3f2cae7e1f1f3321f3e92(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_fdecccd07360922cc5b49238e9f88a7a731047e4c784a4df139d6d432005d5fe(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 5u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..5u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_fe2120c6571a512c4e6d9f7392f9d5a6345a14e0b090f0da5d54cb114fd2ce03(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(4u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 10u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..10u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_ea6ac8c0df5c7123fe8ddcadaed1f9c69901abab72f31543fdf12ab3454a66c6(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_911ee5f6e83b88f1e152d99ac5d00bf07c046d5d2b646df27f7201a5dbaf532c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_41fb9cd658d32ea8006af930f02e893af74410433038e245828070d8d5ad924f(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_fea15fe533f2013b8d8c182744b7bf68a3551144d560d6ce124e217c1d30c99e(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(5u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 21u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..21u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    3u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    4u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    5u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    6u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    7u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    8u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    9u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    10u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    11u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    12u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    13u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    14u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    15u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    16u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    17u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    18u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    19u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    20u32 => crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_65d3da188a274daa63b0e8482a447cab6a99d0e44a2021664f13c3682cec543c(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ff0c52dfb69bf47298fb46b944e599e51066d06aea1d0212ab18717efd32b45b(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(1u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 2u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..2u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_140d7ff33802d3074a3707b5129e8d240da770a3dda1e860a4a32ac30d001472(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

    #[inline(always)]
    pub(crate) fn projection_helper_ff8d42a6287e74121f614cf85e78966b31e94316ddc0ad3c01b9a60f272d17ea(raw: &[u8], _element_idx: u32) -> Option<&[u8]> {
        let mut projected = raw;
        let mut compound_presence_0 = [0_u8; 32];
        let mut compound_cursor_0 = 0usize;
        let compound_map_len_0 = projection_take_compound_presence(projected, &mut compound_cursor_0, usize::try_from(2u32).ok()?, &mut compound_presence_0)?;
        if !projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], 3u32) {
            return None;
        }
        for compound_bit_idx_0 in 0..3u32 {
            if projection_compound_bit_set(&compound_presence_0[..compound_map_len_0], compound_bit_idx_0) {
                match compound_bit_idx_0 {
                    0u32 => crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?,
                    1u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    2u32 => crate::shared_typed_plans::projection_plan_363fde37eff4335008621f9ec6351a0b192a7f718613c257827b9ad19fe7e2d4(projected, &mut compound_cursor_0)?,
                    _ => return None,
                }
            }
        }
        let compound_target_start_0 = compound_cursor_0;
        crate::shared_typed_plans::projection_plan_a700a9696c3556bd8ced93598d58e2ccec7218e2f77291ae8cecda974edbaa90(projected, &mut compound_cursor_0)?;
        projected = projected.get(compound_target_start_0..compound_cursor_0)?;
        Some(projected)
    }

}
