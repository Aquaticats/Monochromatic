use super::layout::{
    BL,
    BR,
    BFL,
    BFR,
    BC,
    BFC,
    FC,
    FL,
    FLC,
    FR,
    FRC,
    LFE,
    LFE2,
    NONE,
    POS_FRONT,
    POS_LFE,
    POS_SIDE,
    SL,
    SR,
    TC,
    TBL,
    TBC,
    TBR,
    TFL,
    TFC,
    TFR,
    TSL,
    TSR,
    TYPE_CPE,
    TYPE_SCE,
    UNUSED,
    Tag,
};

/// Speaker assignment per height layer and position group.
const CHANNEL_MAP: [[[i16; 6]; 4]; 3] = [
    [
        [FC, FLC, FRC, FL, FR, NONE],
        [UNUSED, SL, SR, NONE, NONE, NONE],
        [UNUSED, SL, SR, BL, BR, BC],
        [LFE, LFE2, NONE, NONE, NONE, NONE],
    ],
    [
        [TFC, NONE, NONE, TFL, TFR, NONE],
        [UNUSED, TSL, TSR, NONE, NONE, TC],
        [UNUSED, NONE, NONE, TBL, TBR, TBC],
        [NONE, NONE, NONE, NONE, NONE, NONE],
    ],
    [
        [BFC, NONE, NONE, BFL, BFR, NONE],
        [NONE, NONE, NONE, NONE, NONE, NONE],
        [NONE, NONE, NONE, NONE, NONE, NONE],
        [NONE, NONE, NONE, NONE, NONE, NONE],
    ],
];

pub(super) const LAYOUT_22POINT2: u64 = (1 << FL)
    | (1 << FR)
    | (1 << FC)
    | (1 << LFE)
    | (1 << BL)
    | (1 << BR)
    | (1 << FLC)
    | (1 << FRC)
    | (1 << BC)
    | (1 << SL)
    | (1 << SR)
    | (1 << TC)
    | (1 << TFL)
    | (1 << TFC)
    | (1 << TFR)
    | (1 << TBL)
    | (1 << TBC)
    | (1 << TBR)
    | (1u64 << LFE2)
    | (1u64 << TSL)
    | (1u64 << TSR)
    | (1u64 << BFC)
    | (1u64 << BFL)
    | (1u64 << BFR);

#[derive(Clone, Copy)]
pub(super) struct E2c {
    pub(super) av_position: u64,
    pub(super) syn_ele: u8,
    pub(super) elem_id: u8,
    pub(super) aac_position: u8,
}

pub(super) const E2C_ZERO: E2c = E2c {
    av_position: 0,
    syn_ele: 0,
    elem_id: 0,
    aac_position: 0,
};

fn bit(ch: i16) -> u64 {
    if ch < 0 {
        return u64::MAX;
    } else {
        return 1u64 << ch;
    }
}

fn count_paired_channels(
    map: &[Tag],
    pos: u8,
    current: usize,
) -> i32 {
    let (mut n, mut first_cpe, mut sce_parity) = (0i32, false, false);
    for row in &map[current..] {
        if row.pos != pos {
            break;
        }
        if row.syn_ele == TYPE_CPE {
            if sce_parity {
                if pos == POS_FRONT && !first_cpe {
                    sce_parity = false;
                } else {
                    return -1;
                }
            }
            n += 2;
            first_cpe = true;
        } else {
            n += 1;
            sce_parity ^= pos != POS_LFE;
        }
    }
    if sce_parity && pos == POS_FRONT && first_cpe {
        return -1;
    }
    return n;
}

fn assign_pair(
    e2c: &mut [E2c],
    map: &[Tag],
    off: usize,
    left: u64,
    right: u64,
    pos: u8,
    layout: &mut u64,
) -> usize {
    if map[off].syn_ele == TYPE_CPE {
        e2c[off] = E2c {
            av_position: left | right,
            syn_ele: TYPE_CPE,
            elem_id: map[off].id,
            aac_position: pos,
        };
        if e2c[off].av_position != u64::MAX {
            *layout |= e2c[off].av_position;
        }
        return 1;
    } else {
        e2c[off] = E2c {
            av_position: left,
            syn_ele: TYPE_SCE,
            elem_id: map[off].id,
            aac_position: pos,
        };
        e2c[off + 1] = E2c {
            av_position: right,
            syn_ele: TYPE_SCE,
            elem_id: map[off + 1].id,
            aac_position: pos,
        };
        if left != u64::MAX {
            *layout |= left;
        }
        if right != u64::MAX {
            *layout |= right;
        }
        return 2;
    }
}

/// Returns Err(()) for FFmpeg's "-1" (layout cannot be sniffed).
pub(super) fn assign_channels(
    e2c: &mut [E2c],
    map: &[Tag],
    layout: &mut u64,
    layer: usize,
    pos: u8,
    current: &mut usize,
) -> Result<(), ()> {
    let mut i = *current;
    let mut nb = count_paired_channels(map, pos, i);
    if !(0..=5).contains(&nb) {
        return Ok(());
    }
    let cm = &CHANNEL_MAP[layer][(pos - 1) as usize];
    if pos == POS_LFE {
        let mut j = 0;
        while nb > 0 {
            if cm[j] == NONE {
                return Err(());
            }
            e2c[i] = E2c {
                av_position: bit(cm[j]),
                syn_ele: map[i].syn_ele,
                elem_id: map[i].id,
                aac_position: pos,
            };
            *layout |= e2c[i].av_position;
            i += 1;
            j += 1;
            nb -= 1;
        }
        *current = i;
        return Ok(());
    }
    while nb & 1 == 1 {
        if cm[0] == NONE {
            return Err(());
        }
        if cm[0] == UNUSED {
            break;
        }
        e2c[i] = E2c {
            av_position: bit(cm[0]),
            syn_ele: map[i].syn_ele,
            elem_id: map[i].id,
            aac_position: pos,
        };
        *layout |= e2c[i].av_position;
        i += 1;
        nb -= 1;
    }
    let mut j = if pos != POS_SIDE && nb <= 3 { 3 } else { 1 };
    while nb >= 2 {
        if cm[j] == NONE || cm[j + 1] == NONE {
            return Err(());
        }
        i += assign_pair(e2c, map, i, bit(cm[j]), bit(cm[j + 1]), pos, layout);
        j += 2;
        nb -= 2;
    }
    while nb & 1 == 1 {
        if cm[5] == NONE {
            return Err(());
        }
        e2c[i] = E2c {
            av_position: bit(cm[5]),
            syn_ele: map[i].syn_ele,
            elem_id: map[i].id,
            aac_position: pos,
        };
        *layout |= e2c[i].av_position;
        i += 1;
        nb -= 1;
    }
    if nb != 0 {
        return Err(());
    }
    *current = i;
    return Ok(());
}
