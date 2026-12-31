// ---- Layer II allocation tables ----------------------------------------------

/// Quantization classes,
/// by "qindex":
/// the number of steps and the codeword
/// width.
/// A negative width marks a GROUPED class (three samples in one
/// codeword of that many bits).
/// ISO/IEC 11172-3 Table 3-B.4.
pub(super) const QUANT_STEPS: [u32; 17] = [
    3, 5, 7, 9, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 16383, 32767, 65535,
];
pub(super) const QUANT_BITS: [i8; 17] =
    [-5, -7, 3, -10, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

/// One subband's allocation row:
/// `nbal` (the allocation field width) and the
/// qindex each nonzero allocation value selects (`classes[alloc - 1]`).
pub(super) struct AllocRow {
    pub(super) nbal: u32,
    pub(super) classes: &'static [u8],
}

// The distinct rows of Tables 3-B.2a-d (MPEG-1) and B.1 (MPEG-2 LSF).
/// 3-B.2a/b subbands 0-2.
const ROW_A: AllocRow = AllocRow {
    nbal: 4,
    classes: &[0, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
};
/// 3-B.2a/b subbands 3-10.
const ROW_B: AllocRow = AllocRow {
    nbal: 4,
    classes: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16],
};
/// 3-B.2a/b subbands 11-22.
const ROW_C: AllocRow = AllocRow {
    nbal: 3,
    classes: &[0, 1, 2, 3, 4, 5, 16],
};
/// 3-B.2a/b subbands 23 and up.
const ROW_D: AllocRow = AllocRow {
    nbal: 2,
    classes: &[0, 1, 16],
};
/// 3-B.2c/d subbands 0-1.
const ROW_E: AllocRow = AllocRow {
    nbal: 4,
    classes: &[0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
};
/// 3-B.2c/d subbands 2 and up;
/// LSF subbands 4-10.
const ROW_F: AllocRow = AllocRow {
    nbal: 3,
    classes: &[0, 1, 3, 4, 5, 6, 7],
};
/// LSF subbands 0-3.
const ROW_G: AllocRow = AllocRow {
    nbal: 4,
    classes: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14],
};
/// LSF subbands 11 and up.
const ROW_H: AllocRow = AllocRow {
    nbal: 2,
    classes: &[0, 1, 3],
};

/// A Layer II allocation table:
/// `sblimit` subbands,
/// each with its row.
pub(super) struct AllocTable {
    pub(super) rows: [&'static AllocRow; 30],
    pub(super) sblimit: usize,
}

const fn table(
    rows: [&'static AllocRow; 30],
    sblimit: usize,
) -> AllocTable {
    return AllocTable {
        rows,
        sblimit,
    };
}

/// Fill `n` row slots:
/// `[a; i] ++ [b; j] ++ ...` without a const-generic dance.
const fn rows(spans: &[(usize, &'static AllocRow)]) -> [&'static AllocRow; 30] {
    let mut out = [&ROW_D; 30];
    let mut at = 0;
    let mut s = 0;
    while s < spans.len() {
        let (n, row) = spans[s];
        let mut i = 0;
        while i < n && at < 30 {
            out[at] = row;
            at += 1;
            i += 1;
        }
        s += 1;
    }
    return out;
}

/// Tables 3-B.2a (27 subbands),
/// 3-B.2b (30),
/// 3-B.2c (8),
/// 3-B.2d (12) and the
/// MPEG-2 LSF Table B.1 (30),
/// in FFmpeg's order (`ff_mpa_l2_select_table`).
pub(super) static ALLOC_TABLES: [AllocTable; 5] = [
    table(
        rows(&[(3, &ROW_A), (8, &ROW_B), (12, &ROW_C), (7, &ROW_D)]),
        27,
    ),
    table(
        rows(&[(3, &ROW_A), (8, &ROW_B), (12, &ROW_C), (7, &ROW_D)]),
        30,
    ),
    table(rows(&[(2, &ROW_E), (28, &ROW_F)]), 8),
    table(rows(&[(2, &ROW_E), (28, &ROW_F)]), 12),
    table(rows(&[(4, &ROW_G), (7, &ROW_F), (19, &ROW_H)]), 30),
];

/// Choose the Layer II allocation table (ISO/IEC 11172-3 2.4.3.3.1,
/// as
/// FFmpeg's `ff_mpa_l2_select_table` encodes it):
/// MPEG-2/2.5 always use the
/// LSF table;
/// MPEG-1 picks by bitrate per channel and sample rate.
pub(super) fn select_table(
    bitrate_kbps: u32,
    channels: usize,
    sample_rate: u32,
    lsf: bool,
) -> usize {
    if lsf {
        return 4;
    }
    let ch_bitrate = bitrate_kbps / u32::try_from(channels.max(1)).unwrap_or(1);
    if (sample_rate == 48_000 && ch_bitrate >= 56) || (56..=80).contains(&ch_bitrate) {
        return 0;
    } else if sample_rate != 48_000 && ch_bitrate >= 96 {
        return 1;
    } else if sample_rate != 32_000 && ch_bitrate <= 48 {
        return 2;
    } else {
        return 3;
    }
}

#[cfg(test)]
#[path = "layer2_allocation_tables_tests.rs"]
mod tests;
