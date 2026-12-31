//! What:
//!     The Layer II bit-allocation and quantization tables and the rule that chooses one of
//!     the five allocation tables for a frame.
//!     Each allocation table lists,
//!     for each subband up to `sblimit`,
//!     how many bits the frame's allocation field takes (`nbal`,
//!     2,
//!     3 or 4)
//!     and which quantization class qindex each nonzero allocation value selects.
//!     The quantization class table gives each qindex its number of steps and codeword width;
//!     a negative width marks a grouped class with three samples in one codeword.
//!     A small example in numbers:
//!     a 192 kbps stereo MPEG-1 Layer II stream at 44.1 kHz has 96 kbps per channel,
//!     so it selects table 1 (30 subbands,
//!     ISO/IEC 11172-3 Table 3-B.2b).
//!     A 128 kbps stereo stream at 44.1 kHz has 64 kbps per channel,
//!     falls in the 56..=80 range and selects table 0 (27 subbands,
//!     Table 3-B.2a).
//! Why:
//!     Layer II's allocation field width and class mapping depend on the chosen table;
//!     the reader cannot parse the allocation bits without it,
//!     and a wrong table choice would shift every following bit and turn the frame into noise.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const QUANT_STEPS: number[] = [3, 5, 7, 9, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 16383, 32767, 65535];
//! const QUANT_BITS: number[] = [-5, -7, 3, -10, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
//! function selectTable(bitrateKbps: number, channels: number, sampleRate: number, lsf: boolean): number;
//! ```

/// What:
///     `QUANT_STEPS` maps each qindex 0..=16 to the number of quantization levels in that class:
///     3,
///     5,
///     7,
///     9,
///     15,
///     31,
///     63,
///     127,
///     255,
///     511,
///     1023,
///     2047,
///     4095,
///     8191,
///     16383,
///     32767, 65535.
///     It is the `steps` column of ISO/IEC 11172-3 Table 3-B.4.
///     `u32` is an unsigned 32-bit integer (siblings `u16`,
///     `u8`,
///     `usize`);
///     the largest step count 65,535 would fit `u16`,
///     but `u32` matches the division arithmetic
///     in the requantization code and avoids casts.
/// Why:
///     The requantizer needs the step count to choose the grouped 3/5/9-level table
///     and to subtract `steps / 2` when centring a grouped digit.
pub(super) const QUANT_STEPS: [u32; 17] = [
    3, 5, 7, 9, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 16383, 32767, 65535,
];
/// What:
///     `QUANT_BITS` maps each qindex 0..=16 to the codeword width in bits:
///     a positive value is the bits of one sample,
///     and a negative value marks a GROUPED class whose absolute value is the bits of a codeword
///     holding three samples (`-5`,
///     `-7` and `-10` for the 3-,
///     5- and 9-step classes).
///     It is the `bits` column of ISO/IEC 11172-3 Table 3-B.4.
///     `i8` is a signed 8-bit integer (siblings `u8`,
///     `i32`);
///     the values range from `-10` to `16`,
///     so `i8` holds the sign and magnitude in one byte.
/// Why:
///     The reader uses the sign to tell grouped from ungrouped classes and the magnitude
///     to read the right number of bits.
pub(super) const QUANT_BITS: [i8; 17] =
    [-5, -7, 3, -10, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

/// What:
///     `AllocRow` is one subband's allocation row:
///     `nbal` is the width in bits of the frame's bit-allocation field for that subband (2,
///     3 or 4),
///     and `classes` maps each nonzero allocation value `alloc` to its qindex at `classes[alloc - 1]`.
///     The slice is borrowed (`&'static [u8]`) from one of the eight static row constants below,
///     because rows are fixed data in the binary and borrowing avoids both an owned array per subband
///     and a `Vec` allocation.
///     `u32` for `nbal` matches the bit-reader width argument;
///     `u8` holds qindex values 0..=16.
/// Why:
///     A Layer II table repeats a handful of distinct rows across its 27 or 30 subbands;
///     naming each distinct row once and pointing at it keeps the table small and readable.
pub(super) struct AllocRow {
    /// What:
    ///     `nbal` is the bit width of this subband's allocation field:
    ///     4 bits for the first subbands,
    ///     3 for the middle ones and 2 for the highest ones.
    ///     `u32` matches the count that `BitReader::read_u8` takes (siblings `u8`,
    ///     `usize`).
    /// Why:
    ///     The frame reader reads exactly this many bits before it can look up the class.
    pub(super) nbal: u32,
    /// What:
    ///     `classes` maps a nonzero allocation value to a qindex:
    ///     value 1 selects `classes[0]`,
    ///     value 2 `classes[1]`,
    ///     and so on.
    ///     It is a borrowed static slice `&'static [u8]` of length `2^nbal - 1`;
    ///     an owned `[u8; N]` would need a separate length and a `Vec` would allocate.
    /// Why:
    ///     The allocation value is a table index,
    ///     and the row translates it into the shared
    ///     quantization class table.
    pub(super) classes: &'static [u8],
}

// The distinct rows of Tables 3-B.2a-d (MPEG-1) and B.1 (MPEG-2 LSF).
/// What:
///     `ROW_A` is the allocation row for subbands 0 to 2 of ISO/IEC 11172-3 Tables 3-B.2a and 3-B.2b:
///     four allocation bits,
///     selecting classes `0, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16`
///     for values 1..=15.
/// Why:
///     The lowest three subbands are the most important for sound,
///     so they get four allocation bits and no low-step grouped classes.
const ROW_A: AllocRow = AllocRow {
    nbal: 4,
    classes: &[0, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
};
/// What:
///     `ROW_B` is the allocation row for subbands 3 to 10 of Tables 3-B.2a and 3-B.2b:
///     four allocation bits,
///     selecting classes `0, 1, 2, ..., 13, 16`.
/// Why:
///     These subbands can also use the finer classes,
///     including the 3-step and 5-step grouped ones
///     (qindex 0 and 1) at the lowest allocation values.
const ROW_B: AllocRow = AllocRow {
    nbal: 4,
    classes: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16],
};
/// What:
///     `ROW_C` is the allocation row for subbands 11 to 22 of Tables 3-B.2a and 3-B.2b:
///     three allocation bits,
///     selecting classes `0, 1, 2, 3, 4, 5, 16`.
/// Why:
///     Higher subbands need fewer levels,
///     and three bits cover the seven possible values.
const ROW_C: AllocRow = AllocRow {
    nbal: 3,
    classes: &[0, 1, 2, 3, 4, 5, 16],
};
/// What:
///     `ROW_D` is the allocation row for subbands 23 and up of Tables 3-B.2a and 3-B.2b:
///     two allocation bits,
///     selecting classes `0, 1, 16`.
/// Why:
///     Only three choices are useful at these high frequencies,
///     so two bits suffice.
const ROW_D: AllocRow = AllocRow {
    nbal: 2,
    classes: &[0, 1, 16],
};
/// What:
///     `ROW_E` is the allocation row for subbands 0 and 1 of the low-rate tables 3-B.2c and 3-B.2d:
///     four allocation bits,
///     selecting classes `0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15`
///     (note qindex 2,
///     the 7-step class,
///     is absent).
/// Why:
///     The low-rate tables start with a different class list from Table 3-B.2a.
const ROW_E: AllocRow = AllocRow {
    nbal: 4,
    classes: &[0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
};
/// What:
///     `ROW_F` is the allocation row for subbands 2 and up of Tables 3-B.2c and 3-B.2d
///     and for subbands 4 to 10 of the MPEG-2 LSF Table B.1:
///     three allocation bits,
///     selecting classes `0, 1, 3, 4, 5, 6, 7`.
/// Why:
///     Both the low-rate MPEG-1 tables and the middle subbands of the LSF table use this same
///     seven-value list.
const ROW_F: AllocRow = AllocRow {
    nbal: 3,
    classes: &[0, 1, 3, 4, 5, 6, 7],
};
/// What:
///     `ROW_G` is the allocation row for subbands 0 to 3 of the MPEG-2 LSF Table B.1 (ISO/IEC 13818-3):
///     four allocation bits,
///     selecting classes `0` through `14` (no qindex 15 or 16).
/// Why:
///     The LSF table gives its lowest four subbands the fine classes while keeping levels limited
///     for the lower sampling rates.
const ROW_G: AllocRow = AllocRow {
    nbal: 4,
    classes: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14],
};
/// What:
///     `ROW_H` is the allocation row for subbands 11 and up of the MPEG-2 LSF Table B.1:
///     two allocation bits,
///     selecting classes `0, 1, 3`.
/// Why:
///     The highest LSF subbands use only two bits and skip the 7-step class 2.
const ROW_H: AllocRow = AllocRow {
    nbal: 2,
    classes: &[0, 1, 3],
};

/// What:
///     `AllocTable` is one complete Layer II allocation table:
///     thirty row-slots (some unused above `sblimit`) plus the number `sblimit` of subbands
///     the table defines:
///     27,
///     30,
///     8,
///     12 or 30.
///     Each row is a borrowed `&'static AllocRow`;
///     `usize` for `sblimit` matches loop bounds and
///     slice indexing.
/// Why:
///     The frame reader asks one table for its sblimit and the row of each subband,
///     so both values travel together in one value.
pub(super) struct AllocTable {
    /// What:
    ///     `rows` is the fixed 30-entry array of borrowed row references,
    ///     indexed by subband number 0..=sblimit-1.
    ///     It is a fixed array because every Layer II table covers at most 32 subbands,
    ///     and 30 is the largest `sblimit` in the five tables;
    ///     a `Vec` would allocate at run time.
    /// Why:
    ///     The frame reader indexes rows by subband in bitstream order.
    pub(super) rows: [&'static AllocRow; 30],
    /// What:
    ///     `sblimit` is the number of subbands this table actually codes,
    ///     and therefore how many allocation fields and subbands the frame carries.
    ///     `usize` matches loop and slice-bound types (siblings `u8`,
    ///     `u32`).
    /// Why:
    ///     Subbands above `sblimit` stay silent and are not read from the bitstream;
    ///     the frame reader loops `0..sblimit` and leaves the rest zero.
    pub(super) sblimit: usize,
}

/// What:
///     `table` builds one `AllocTable` const from a row array and an sblimit.
///     It is a `const fn` so the five tables can be written as static initializers.
/// Why:
///     A small constructor keeps the five table literals short and readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function table(rows: AllocRow[], sblimit: number): AllocTable { return { rows, sblimit }; }
/// ```
const fn table(
    rows: [&'static AllocRow; 30],
    sblimit: usize,
) -> AllocTable {
    // What: `return AllocTable { rows, sblimit };` constructs the struct value;
    // the explicit `return` is the crate's implicit-return lint style.
    // Why: It groups the row array and its coded subband count as one table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { rows, sblimit };
    // ```
    return AllocTable {
        rows,
        sblimit,
    };
}

/// What:
///     `rows` fills a 30-slot row array from a list of `(count, row)` spans:
///     three slots of ROW_A followed by eight of ROW_B and so on,
///     leaving the unused tail filled with `ROW_D` references.
///     `spans` is a borrowed slice of tuples `(usize, &'static AllocRow)`.
///     It is a `const fn` so the static tables can be built at compile time.
/// Why:
///     Writing thirty `&ROW_X` entries for each of the five tables by hand would be error-prone;
///     a list of run lengths states the same layout compactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rows(spans: [number, AllocRow][]): AllocRow[] {
///   const out = Array(30).fill(ROW_D); let at = 0;
///   for (const [n, row] of spans) for (let i = 0; i < n && at < 30; i++, at++) out[at] = row;
///   return out;
/// }
/// ```
const fn rows(spans: &[(usize, &'static AllocRow)]) -> [&'static AllocRow; 30] {
    // What: `out` is the fixed 30-slot array being filled, initialised with `&ROW_D` references
    // for any slots the spans do not reach.
    // Why: It is the const-compatible output value, and its length matches `AllocTable::rows`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = Array(30).fill(ROW_D);
    // ```
    let mut out = [&ROW_D; 30];
    // What: `at` is the next slot index to fill.
    // Why: It advances across the spans so each row starts where the previous one ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 0;
    // ```
    let mut at = 0;
    // What: `s` counts the spans from 0 to `spans.len() - 1`.
    // Why: It is the outer loop index over the run-length list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let s = 0;
    // ```
    let mut s = 0;
    // What: `while s < spans.len()` walks the span list.
    // Why: The number of spans differs per table, so the loop bound is the slice length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (s < spans.length) {
    // ```
    while s < spans.len() {
        // What: `(n, row) = spans[s]` destructures the span into its row count `n`
        // and its borrowed row reference `row`.
        // Why: The inner loop repeats `row` for `n` subband slots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [n, row] = spans[s];
        // ```
        let (n, row) = spans[s];
        // What: `i` counts the slots filled for this span.
        // Why: It runs from 0 to `n - 1`, or stops early if `at` reaches 30.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let i = 0;
        // ```
        let mut i = 0;
        // What: `while i < n && at < 30` fills one slot per iteration with `row`
        // and advances both counters.
        // Why: The `at < 30` guard keeps an over-long span from writing past the array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (i < n && at < 30) { out[at] = row; at += 1; i += 1; }
        // ```
        while i < n && at < 30 {
            // What: `out[at] = row` stores the span's borrowed row reference in the current slot.
            // Why: The frame reader will look up this subband's allocation row by index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // out[at] = row;
            // ```
            out[at] = row;
            // What: `at += 1` advances to the next row slot.
            // Why: Each filled slot moves the write position by one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // at += 1;
            // ```
            at += 1;
            // What: `i += 1` counts this span's filled slots.
            // Why: The inner loop stops after `n` slots.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // i += 1;
            // ```
            i += 1;
        }
        // What: `s += 1` advances to the next span.
        // Why: The outer loop stops after `spans.len()` entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // s += 1;
        // ```
        s += 1;
    }
    // What: `return out` hands the filled 30-slot array back to the table builder.
    // Why: The returned array is the row list of one `AllocTable`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}

/// What:
///     `ALLOC_TABLES` holds the five Layer II allocation tables in FFmpeg's order
///     (`ff_mpa_l2_select_table`):
///     index 0 is ISO/IEC 11172-3 Table 3-B.2a (27 subbands),
///     index 1 is Table 3-B.2b (30),
///     index 2 is Table 3-B.2c (8),
///     index 3 is Table 3-B.2d (12),
///     and index 4 is the MPEG-2 LSF Table B.1 (30).
///     It is a `static` array of `AllocTable` values rather than a `const` because
///     the tables are referenced by `&'static` row pointers built in each entry.
/// Why:
///     The frame reader selects one table per frame by bitrate,
///     channels,
///     sample rate and LSF flag,
///     and looks up each subband's allocation width and classes in it.
pub(super) static ALLOC_TABLES: [AllocTable; 5] = [
    // What: Table 0 is Table 3-B.2a: 3 rows of A, 8 of B, 12 of C and 7 of D, limited to 27 subbands.
    // Why: 27 subbands is the MPEG-1 low-bitrate layout (no subbands above 26).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table(rows([[3, ROW_A], [8, ROW_B], [12, ROW_C], [7, ROW_D]]), 27),
    // ```
    table(
        rows(&[(3, &ROW_A), (8, &ROW_B), (12, &ROW_C), (7, &ROW_D)]),
        27,
    ),
    // What: Table 1 is Table 3-B.2b: the same row layout as table 0, but with all 30 subbands coded.
    // Why: This is the standard MPEG-1 layout at higher bitrates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table(rows([[3, ROW_A], [8, ROW_B], [12, ROW_C], [7, ROW_D]]), 30),
    // ```
    table(
        rows(&[(3, &ROW_A), (8, &ROW_B), (12, &ROW_C), (7, &ROW_D)]),
        30,
    ),
    // What: Table 2 is Table 3-B.2c: 2 rows of E and 28 of F, limited to 8 subbands.
    // Why: At very low bitrates only the lowest eight subbands are coded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table(rows([[2, ROW_E], [28, ROW_F]]), 8),
    // ```
    table(rows(&[(2, &ROW_E), (28, &ROW_F)]), 8),
    // What: Table 3 is Table 3-B.2d: the same row layout as table 2, limited to 12 subbands.
    // Why: The 12-subband variant covers the low-bitrate layout with four more coded subbands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table(rows([[2, ROW_E], [28, ROW_F]]), 12),
    // ```
    table(rows(&[(2, &ROW_E), (28, &ROW_F)]), 12),
    // What: Table 4 is the MPEG-2 LSF Table B.1: 4 rows of G, 7 of F and 19 of H, 30 subbands.
    // Why: MPEG-2 and MPEG-2.5 Layer II always select this table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table(rows([[4, ROW_G], [7, ROW_F], [19, ROW_H]]), 30),
    // ```
    table(rows(&[(4, &ROW_G), (7, &ROW_F), (19, &ROW_H)]), 30),
];

/// What:
///     `select_table` chooses the index 0..=4 of the Layer II allocation table for a frame,
///     following ISO/IEC 11172-3 2.4.3.3.1 as FFmpeg's `ff_mpa_l2_select_table` encodes it:
///     MPEG-2 and MPEG-2.5 (`lsf` true) always use table 4;
///     MPEG-1 picks by bitrate per channel `ch_bitrate = bitrate_kbps / channels`:
///     table 0 when the rate is 48 kHz and `ch_bitrate >= 56`,
///     or `ch_bitrate` is 56..=80;
///     otherwise table 1 when the rate is not 48 kHz and `ch_bitrate >= 96`;
///     otherwise table 2 when the rate is not 32 kHz and `ch_bitrate <= 48`;
///     otherwise table 3.
///     `layer2_frame_reader.rs::read_layer2` calls it for each frame to index `ALLOC_TABLES`.
///     `bitrate_kbps` is the frame's kbps (from the header or free-format length),
///     `channels` the coded channel count,
///     `sample_rate` the output sample rate in Hz and `lsf` true
///     for MPEG-2/2.5.
///     The return is a `usize` index into `ALLOC_TABLES`.
/// Why:
///     The allocation table decides both the allocation field widths and which class each value
///     means,
///     and an encoder chose the table from these same numbers,
///     so the decoder must match it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectTable(bitrateKbps: number, channels: number, sampleRate: number, lsf: boolean): number {
///   if (lsf) return 4;
///   const ch = Math.floor(bitrateKbps / Math.max(channels, 1));
///   if ((sampleRate === 48000 && ch >= 56) || (ch >= 56 && ch <= 80)) return 0;
///   if (sampleRate !== 48000 && ch >= 96) return 1;
///   if (sampleRate !== 32000 && ch <= 48) return 2;
///   return 3;
/// }
/// ```
pub(super) fn select_table(
    bitrate_kbps: u32,
    channels: usize,
    sample_rate: u32,
    lsf: bool,
) -> usize {
    // What: `if lsf { return 4; }` sends every MPEG-2 or MPEG-2.5 frame to the LSF table.
    // Why: The standard defines one LSF Layer II table for every LSF bitrate and rate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lsf) return 4;
    // ```
    if lsf {
        return 4;
    }
    // What: `u32::try_from(channels.max(1)).unwrap_or(1)` turns the channel count into a `u32`,
    // clamping a zero channel count to 1 and falling back to 1 if the conversion fails;
    // `bitrate_kbps / ...` gives the bitrate per channel.
    // Why: The standard's table rule is stated per channel, and the division must never be by zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chBitrate = Math.floor(bitrateKbps / Math.max(channels, 1));
    // ```
    let ch_bitrate = bitrate_kbps / u32::try_from(channels.max(1)).unwrap_or(1);
    // What: The four-branch `if`/`else if`/`else` returns table 0, 1, 2 or 3:
    // the first condition combines the 48 kHz high-rate case and the 56..=80 kbps/channel band
    // using `(56..=80).contains(&ch_bitrate)`.
    // Why: This branch order and the exact numeric bounds reproduce FFmpeg's selector and
    // ISO/IEC 11172-3 Table 3-B.2a-d selection rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((sampleRate === 48000 && chBitrate >= 56) || (chBitrate >= 56 && chBitrate <= 80)) return 0;
    // else if (sampleRate !== 48000 && chBitrate >= 96) return 1;
    // else if (sampleRate !== 32000 && chBitrate <= 48) return 2;
    // else return 3;
    // ```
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

/// What:
///     `tests` is the sidecar test module `layer2_allocation_tables_tests.rs` beside this file.
///     `#[cfg(test)]` excludes it from the shipped binary,
///     and `#[path = "layer2_allocation_tables_tests.rs"]` points at the file beside this one.
/// Why:
///     The table-selection and row-shape tests stay out of the source file's line budget
///     while remaining a child module that reaches the private tables and selector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { describe, it, expect } from 'vitest';
/// ```
#[cfg(test)]
#[path = "layer2_allocation_tables_tests.rs"]
mod tests;
