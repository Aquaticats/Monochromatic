//! What:
//!     Mapping of stereo parameter rows between the 10,
//!     20 and 34 band resolutions
//!     (Tables 8.46/8.47 of the standard,
//!     the tables the original comment names).
//!     A stream can code its IID/ICC/phase parameters in a coarser band grid than the
//!     processing grid the mixer runs on;
//!     these functions copy,
//!     split or average the indices
//!     (and convert previously mixed matrix values when the frame's mode switches) onto the
//!     20-band or 34-band grid.
//!     A worked example of the index mapping:
//!     mapping 10 bands to 20 bands duplicates each band twice:
//!     band 0 becomes bands 0 and 1,
//!     band 1 becomes bands 2 and 3,
//!     and so on;
//!     in the 34-band grid band 0 becomes bands 0 to 2
//!     (three copies) and band 9 becomes bands 28 to 33 (six copies),
//!     matching the wider
//!     low-frequency bands of the 10-band table.
//!     Mapping 34 bands down to 20 averages neighbours where one 20-band band spans two or
//!     three 34-band bands:
//!     20-band band 4 is `(p[6] + p[7]) / 2`,
//!     and 20-band band 18 is
//!     `(p[28] + p[29] + p[30] + p[31]) / 4`.
//! Why:
//!     The bitstream can choose any of the three resolutions,
//!     while the decorrelator and mixer
//!     always need 20 or 34 parameter bands;
//!     remapping keeps the loudness,
//!     coherence and phase
//!     values aligned with the band each hybrid row reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ParRows = number[][]; // [envelope][band], int8 values
//! function remap(par: ParRows, numPar: number, numEnv: number, full: boolean, is34: boolean): ParRows;
//! ```

/// What:
///     From the parent module this file imports the shape limits `MAX_ENV` (five envelopes)
///     and `MAX_PAR` (34 bands) used to type the parameter rows.
/// Why:
///     The remap output keeps the same fixed-size row array as `PsState`,
///     so it uses the same
///     bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_ENV, MAX_PAR } from '../ps.ts';
/// ```
use super::{
    MAX_ENV,
    MAX_PAR,
};

/// What:
///     `map_idx_10_to_20` maps a 10-band row `par` into a 20-band row `out`:
///     when `full` is
///     true it duplicates bands 0 to 9 into pairs 0-1 through 18-19;
///     when `full` is false
///     (the phase-only range) it maps bands 0 to 4,
///     writes `out[10] = 0`,
///     and leaves the rest.
///     The loop runs backwards (`(0..=top).rev()`) so `out` can be written safely even if the
///     slices overlap,
///     though callers pass separate rows.
/// Why:
///     A 10-band stream's parameters must reach a mixer running on the 20-band grid;
///     `full`
///     distinguishes IID/ICC (all bands) from the fewer phase bands.
///     A worked example:
///     with `full = true` and `par = [3, 4, ...]`,
///     `out[0]` and `out[1]` become 3,
///     `out[2]` and
///     `out[3]` become 4;
///     with `full = false` only bands 0 to 4 are copied to `out[0..9]` and
///     `out[10]` is zeroed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mapIdx10To20(out: number[], par: number[], full: boolean): void {
///   const top = full ? 9 : (out[10] = 0, 4);
///   for (let b = top; b >= 0; b--) { out[2 * b] = par[b]; out[2 * b + 1] = par[b]; }
/// }
/// ```
fn map_idx_10_to_20(
    out: &mut [i8; MAX_PAR],
    par: &[i8; MAX_PAR],
    full: bool,
) {
    // What:     `top` is the highest source band to map: 9 when `full` is true, otherwise
    //           `out[10]` is set to zero and `top` is 4. The `if full { ... } else { ... }`
    //           expression yields the number 9 or 4; `out` is a mutable borrowed slice of 34
    //           `i8`s and `par` a shared borrowed slice of the same.
    // Why:      Phase parameters cover only 10 of the 20 bands' pairs, and the unused band 10
    //           needs a defined zero rather than stale data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const top = full ? 9 : (out[10] = 0, 4);
    // ```
    let top = if full {
        9
    } else {
        out[10] = 0;
        4
    };
    // What:     `for b in (0..=top).rev()` iterates `b` from `top` down to 0 (`0..=top` is an
    //           inclusive range, `.rev()` reverses it). Each iteration copies `par[b]` into two
    //           adjacent cells `out[2 * b]` and `out[2 * b + 1]`.
    // Why:      Each coarse band covers two finer bands; writing backwards matches the standard's
    //           table order and is harmless for distinct slices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let b = top; b >= 0; b--) { out[2 * b] = par[b]; out[2 * b + 1] = par[b]; }
    // ```
    for b in (0..=top).rev() {
        out[2 * b] = par[b];
        out[2 * b + 1] = par[b];
    }
}

/// What:
///     `to_i8` turns an `i32` index into the `i8` storage type used by parameter rows,
///     wrapping to eight bits with `as i8`.
///     `#[inline]` suggests pasting it into the index
///     mapping calls.
/// Why:
///     The averaging formulas compute in `i32` (so intermediate sums do not overflow signed
///     8-bit cells) and then store the result back into `i8`;
///     this named helper replaced a
///     closure the linter rejected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toI8(v: number): number { return v; }
/// ```
#[inline]
fn to_i8(v: i32) -> i8 {
    // What:     `v as i8` narrows the 32-bit value to an 8-bit signed value and returns it.
    // Why:      The destination parameter rows are `[i8; MAX_PAR]`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return v;
    // ```
    return v as i8;
}

/// What:
///     `map_idx_34_to_20` maps a 34-band index row `p` into a 20-band row `out`.
///     Bands 0 to 3 blend groups of two or three neighbours (`(2*idx[0] + idx[1]) / 3`,
///     `(idx[1] + 2*idx[2]) / 3`,
///     and so on);
///     bands 4 to 10 take single values or two-band
///     halves;
///     when `full` is true bands 11 to 19 are filled too,
///     ending with the four-band
///     average at `out[18]` and the two-band average at `out[19]`.
///     `idx` copies the input `i8` cells widened to `i32` by `p.map(i32::from)` so the sums
///     use 32-bit arithmetic;
///     `to_i8` narrows each result back.
/// Why:
///     A 34-band stream must be mixed on the 20-band grid when the processing tables are
///     20-band;
///     the weights follow how the standard's band centres overlap.
///     A worked example:
///     with `p[0] = 6` and `p[1] = 9`,
///     `out[0] = (2*6 + 9) / 3 = 7` (integer division),
///     `out[4] = (p[6] + p[7]) / 2`,
///     and with `full` true `out[18]` averages four input bands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mapIdx34To20(out: number[], p: number[], full: boolean): void {
///   const idx = p.map(v => v);
///   out[0] = ((2 * idx[0] + idx[1]) / 3) | 0;
///   out[1] = ((idx[1] + 2 * idx[2]) / 3) | 0;
///   /* ... out[2]..out[19] as below ... */
/// }
/// ```
fn map_idx_34_to_20(
    out: &mut [i8; MAX_PAR],
    p: &[i8; MAX_PAR],
    full: bool,
) {
    // What:     `idx` is a 34-element array copy of `p` widened to `i32`; `p.map(i32::from)`
    //           passes the named function `i32::from` to the array's `map` method, applying it
    //           to each cell without a closure.
    // Why:      The weighted sums below add up to three 8-bit indices; widening to `i32` first
    //           avoids clipping intermediate values before dividing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const idx = p.map(v => v);
    // ```
    let idx = p.map(i32::from);
    // What:     these twenty assignments compute each output band's blended index with integer
    //           `/` and `to_i8`. For example `out[0]` is `to_i8((2 * idx[0] + idx[1]) / 3)` and
    //           `out[4]` is `to_i8((idx[6] + idx[7]) / 2)`. The `if full { ... }` block fills the
    //           remaining bands 11 to 19 only when mapping IID/ICC across all bands.
    // Why:      Each 20-band band weights the 34-band values by how much of their frequency
    //           range it covers; the truncated integer division matches the table's integer
    //           arithmetic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // out[0] = ((2 * idx[0] + idx[1]) / 3) | 0;
    // out[1] = ((idx[1] + 2 * idx[2]) / 3) | 0;
    // /* ... */
    // if (full) { out[11] = idx[17]; /* ... */ out[18] = ((idx[28]+idx[29]+idx[30]+idx[31]) / 4) | 0; }
    // ```
    out[0] = to_i8((2 * idx[0] + idx[1]) / 3);
    out[1] = to_i8((idx[1] + 2 * idx[2]) / 3);
    out[2] = to_i8((2 * idx[3] + idx[4]) / 3);
    out[3] = to_i8((idx[4] + 2 * idx[5]) / 3);
    out[4] = to_i8((idx[6] + idx[7]) / 2);
    out[5] = to_i8((idx[8] + idx[9]) / 2);
    out[6] = to_i8(idx[10]);
    out[7] = to_i8(idx[11]);
    out[8] = to_i8((idx[12] + idx[13]) / 2);
    out[9] = to_i8((idx[14] + idx[15]) / 2);
    out[10] = to_i8(idx[16]);
    if full {
        out[11] = to_i8(idx[17]);
        out[12] = to_i8(idx[18]);
        out[13] = to_i8(idx[19]);
        out[14] = to_i8((idx[20] + idx[21]) / 2);
        out[15] = to_i8((idx[22] + idx[23]) / 2);
        out[16] = to_i8((idx[24] + idx[25]) / 2);
        out[17] = to_i8((idx[26] + idx[27]) / 2);
        out[18] = to_i8((idx[28] + idx[29] + idx[30] + idx[31]) / 4);
        out[19] = to_i8((idx[32] + idx[33]) / 2);
    }
}

/// What:
///     `map_idx_10_to_34` maps a 10-band row `p` into a 34-band row `out` by repeating each
///     source band over its range of 34-band cells:
///     `out[0..3]` from `p[0]`,
///     `out[3..6]` from
///     `p[1]`,
///     `out[6..10]` from `p[2]`,
///     `out[10..12]` from `p[3]`,
///     `out[12..16]` from `p[4]`,
///     and
///     when `full` is true `out[16..18]` from `p[5]` through `out[28..34]` from `p[9]`;
///     when
///     not full (phase only),
///     `out[16]` is zeroed and the upper bands stay untouched.
/// Why:
///     A 10-band stream played into the 34-band mixing grid needs its bands spread over the
///     finer grid;
///     `slice.fill(value)` writes the copied value across every cell of each
///     destination range in one call.
///     A worked example:
///     with `p = [3, 4, ...]`,
///     `out[0..3]` are all 3 and `out[3..6]` are all 4;
///     `out[28..34]`
///     would be `p[9]` in the full IID/ICC mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mapIdx10To34(out: number[], p: number[], full: boolean): void {
///   if (full) { out[28..34].fill(p[9]); /* ... */ out[16..18].fill(p[5]); }
///   else out[16] = 0;
///   out[12..16].fill(p[4]); /* ... */ out[0..3].fill(p[0]);
/// }
/// ```
fn map_idx_10_to_34(
    out: &mut [i8; MAX_PAR],
    p: &[i8; MAX_PAR],
    full: bool,
) {
    // What:     `if full { ... } else { out[16] = 0; }` handles the bands beyond the phase
    //           range only for IID/ICC mapping; `out[28..34].fill(p[9])` and the other `.fill`
    //           calls write one copied value into a half-open range of the mutable slice.
    // Why:      Each source band covers a different number of 34-band cells; filling ranges
    //           expresses the standard's repetition table with no loop overhead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (full) {
    //   out.fill(p[9], 28, 34); out.fill(p[8], 24, 28); out.fill(p[7], 20, 24);
    //   out.fill(p[6], 18, 20); out.fill(p[5], 16, 18);
    // } else {
    //   out[16] = 0;
    // }
    // ```
    if full {
        out[28..34].fill(p[9]);
        out[24..28].fill(p[8]);
        out[20..24].fill(p[7]);
        out[18..20].fill(p[6]);
        out[16..18].fill(p[5]);
    } else {
        out[16] = 0;
    }
    // What:     these five `.fill` calls write `p[4]` into `out[12..16]`, `p[3]` into
    //           `out[10..12]`, `p[2]` into `out[6..10]`, `p[1]` into `out[3..6]`, and `p[0]` into
    //           `out[0..3]`.
    // Why:      They map the five phase-range source bands onto their 34-band spans.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // out.fill(p[4], 12, 16); out.fill(p[3], 10, 12); out.fill(p[2], 6, 10);
    // out.fill(p[1], 3, 6); out.fill(p[0], 0, 3);
    // ```
    out[12..16].fill(p[4]);
    out[10..12].fill(p[3]);
    out[6..10].fill(p[2]);
    out[3..6].fill(p[1]);
    out[0..3].fill(p[0]);
}

/// What:
///     `map_idx_20_to_34` maps a 20-band row `p` into a 34-band row `out`.
///     For the first bands it assigns single cells or copies one 20-band value into a range
///     (`out[32..34]` from `p[19]`,
///     and so on down to `out[17] = p[11]` when `full`),
///     then
///     fills bands 0 to 16 from the lower 20-band values,
///     averaging two neighbours at
///     `out[1]` and `out[4]` (`(p[0] + p[1]) / 2` and `(p[2] + p[3]) / 2`).
/// Why:
///     A 20-band stream in the 34-band processing grid needs its bands split to the finer
///     resolution;
///     the two averaged cells are where a 34-band boundary falls inside one
///     20-band span.
///     A worked example:
///     with `p = [4, 6, ...]`,
///     `out[0] = 4`,
///     `out[1] = (4 + 6) / 2 = 5`,
///     and `out[2] = 6`;
///     `out[32]` and `out[33]` copy `p[19]` in full mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mapIdx20To34(out: number[], p: number[], full: boolean): void {
///   if (full) { out[32..34].fill(p[19]); /* ... */ out[17] = p[11]; }
///   out[16] = p[10]; out[15] = p[9]; out[14] = p[9]; /* ... */
///   out[4] = ((p[2] + p[3]) / 2) | 0; out[3] = p[2]; out[2] = p[1];
///   out[1] = ((p[0] + p[1]) / 2) | 0; out[0] = p[0];
/// }
/// ```
fn map_idx_20_to_34(
    out: &mut [i8; MAX_PAR],
    p: &[i8; MAX_PAR],
    full: bool,
) {
    // What:     `if full { ... }` maps the upper 20-band values into 34-band ranges with
    //           `.fill` and single assignments `out[19] = p[13]`, `out[18] = p[12]`,
    //           `out[17] = p[11]`; those upper cells are used only for IID/ICC, not phase.
    // Why:      Phase parameters cover fewer bands, so `full` decides whether the upper mapping
    //           runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (full) {
    //   out.fill(p[19], 32, 34); out.fill(p[18], 28, 32); out.fill(p[17], 26, 28);
    //   out.fill(p[16], 24, 26); out.fill(p[15], 22, 24); out.fill(p[14], 20, 22);
    //   out[19] = p[13]; out[18] = p[12]; out[17] = p[11];
    // }
    // ```
    if full {
        out[32..34].fill(p[19]);
        out[28..32].fill(p[18]);
        out[26..28].fill(p[17]);
        out[24..26].fill(p[16]);
        out[22..24].fill(p[15]);
        out[20..22].fill(p[14]);
        out[19] = p[13];
        out[18] = p[12];
        out[17] = p[11];
    }
    // What:     these assignments map the lower 20-band values to 34-band cells 16 down to 0,
    //           with `out[4]` and `out[1]` computed by averaging two `i8`s widened to `i32` and
    //           narrowed with `as i8`. Several source bands appear in two adjacent cells.
    // Why:      The 34-band grid is denser at low frequencies, so one 20-band value can cover
    //           two cells; the two averaged cells fill the fractional boundary positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // out[16] = p[10]; out[15] = p[9]; out[14] = p[9]; out[13] = p[8]; out[12] = p[8];
    // out[11] = p[7]; out[10] = p[6]; out[9] = p[5]; out[8] = p[5]; out[7] = p[4];
    // out[6] = p[4]; out[5] = p[3]; out[4] = ((p[2] + p[3]) / 2) | 0; out[3] = p[2];
    // out[2] = p[1]; out[1] = ((p[0] + p[1]) / 2) | 0; out[0] = p[0];
    // ```
    out[16] = p[10];
    out[15] = p[9];
    out[14] = p[9];
    out[13] = p[8];
    out[12] = p[8];
    out[11] = p[7];
    out[10] = p[6];
    out[9] = p[5];
    out[8] = p[5];
    out[7] = p[4];
    out[6] = p[4];
    out[5] = p[3];
    out[4] = ((i32::from(p[2]) + i32::from(p[3])) / 2) as i8;
    out[3] = p[2];
    out[2] = p[1];
    out[1] = ((i32::from(p[0]) + i32::from(p[1])) / 2) as i8;
    out[0] = p[0];
}

/// What:
///     `half_sum` returns `(a + b) * 0.5`,
///     the average of two `f32` values;
///     `#[inline]`
///     suggests pasting it into the value-mapping calls.
/// Why:
///     In-place value remapping averages neighbouring `f32` matrix coefficients;
///     the named
///     function replaced a let-bound closure the linter rejected and is as fast after inlining.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function halfSum(a: number, b: number): number { return (a + b) * 0.5; }
/// ```
#[inline]
fn half_sum(
    a: f32,
    b: f32,
) -> f32 {
    // What:     the multiply-by-0.5 tail expression returns the average of both arguments.
    // Why:      Many averaged cells share this exact arithmetic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (a + b) * 0.5;
    // ```
    return (a + b) * 0.5;
}

/// What:
///     `map_val_34_to_20` maps a 34-band row of already-dequantized `f32` matrix values in
///     place down to 20 bands:
///     the first eight cells average two or three neighbours with
///     weights 2/3 and 1/3 (for example `par[0] = (2.0 * par[0] + par[1]) * 0.333_333_33`),
///     cells 4 to 13 copy or average pairs,
///     and cell 18 averages four neighbours with weight
///     0.25.
///     Each assignment reads only source indices not yet overwritten (it writes low indices
///     from higher ones left to right),
///     so it is safe in place.
/// Why:
///     When a stream switches from 34-band to 20-band mode,
///     the persisted mixing matrices `h`
///     from the previous frame must be converted to the new band resolution before
///     interpolating this frame's matrices;
///     this applies the same band overlaps as the index
///     map to the numeric coefficients.
///     A worked example:
///     with `par[0] = 1.0` and `par[1] = 4.0`,
///     `par[0]` becomes `(2 + 4) / 3 = 2.0`;
///     with
///     `par[6] = 2.0` and `par[7] = 4.0`,
///     `par[4]` becomes `3.0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mapVal34To20(par: number[]): void {
///   par[0] = (2.0 * par[0] + par[1]) * 0.33333333;
///   /* ... writes par[1] to par[19] as below ... */
/// }
/// ```
pub(super) fn map_val_34_to_20(par: &mut [f32; MAX_PAR]) {
    // What:     these nineteen assignments rewrite `par` in place from index 0 up to 19. The
    //           weights `0.333_333_33` (one third) and `0.25` (one quarter) compress the
    //           triangular weightings into one multiply each; `half_sum` handles two-band
    //           averages. `par` is a mutable borrowed slice of 34 floats.
    // Why:      The old 34-band coefficient values must be combined exactly as the band
    //           mapping tables dictate before the mixer uses them at 20 bands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // par[0] = (2.0 * par[0] + par[1]) * 0.33333333;
    // par[1] = (par[1] + 2.0 * par[2]) * 0.33333333;
    // par[2] = (2.0 * par[3] + par[4]) * 0.33333333;
    // par[3] = (par[4] + 2.0 * par[5]) * 0.33333333;
    // par[4] = halfSum(par[6], par[7]); par[5] = halfSum(par[8], par[9]);
    // par[6] = par[10]; par[7] = par[11];
    // par[8] = halfSum(par[12], par[13]); par[9] = halfSum(par[14], par[15]);
    // par[10] = par[16]; par[11] = par[17]; par[12] = par[18]; par[13] = par[19];
    // par[14] = halfSum(par[20], par[21]); par[15] = halfSum(par[22], par[23]);
    // par[16] = halfSum(par[24], par[25]); par[17] = halfSum(par[26], par[27]);
    // par[18] = (par[28] + par[29] + par[30] + par[31]) * 0.25;
    // par[19] = halfSum(par[32], par[33]);
    // ```
    par[0] = (2.0 * par[0] + par[1]) * 0.333_333_33;
    par[1] = (par[1] + 2.0 * par[2]) * 0.333_333_33;
    par[2] = (2.0 * par[3] + par[4]) * 0.333_333_33;
    par[3] = (par[4] + 2.0 * par[5]) * 0.333_333_33;
    par[4] = half_sum(par[6], par[7]);
    par[5] = half_sum(par[8], par[9]);
    par[6] = par[10];
    par[7] = par[11];
    par[8] = half_sum(par[12], par[13]);
    par[9] = half_sum(par[14], par[15]);
    par[10] = par[16];
    par[11] = par[17];
    par[12] = par[18];
    par[13] = par[19];
    par[14] = half_sum(par[20], par[21]);
    par[15] = half_sum(par[22], par[23]);
    par[16] = half_sum(par[24], par[25]);
    par[17] = half_sum(par[26], par[27]);
    par[18] = (par[28] + par[29] + par[30] + par[31]) * 0.25;
    par[19] = half_sum(par[32], par[33]);
}

/// What:
///     `map_val_20_to_34` maps a 20-band row of `f32` matrix values up to 34 bands in place:
///     it writes `par[33]` down to `par[20]` by duplicating each high source value two or four
///     times,
///     and maps the low bands with copies and two `half_sum` averages at `par[4]` and
///     `par[1]`.
///     It writes high indices from lower source values right to left,
///     so it reads
///     old values before overwriting them.
/// Why:
///     When the stream switches from 20-band to 34-band mode,
///     the previous frame's persisted
///     mixing matrices must be spread onto the finer 34-band grid before this frame's values
///     are interpolated.
///     A worked example:
///     with `par[0] = 1.0` and `par[1] = 4.0`,
///     `par[1]` becomes `2.5` and `par[0]` stays 1.0;
///     `par[19]` and `par[18]` are present,
///     and `par[33]` and `par[32]` both copy `par[19]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mapVal20To34(par: number[]): void {
///   par[33] = par[19]; par[32] = par[19]; /* ... descending copies ... */
///   par[4] = halfSum(par[2], par[3]); par[3] = par[2]; par[2] = par[1];
///   par[1] = halfSum(par[0], par[1]); /* par[0] unchanged */
/// }
/// ```
pub(super) fn map_val_20_to_34(par: &mut [f32; MAX_PAR]) {
    // What:     these thirty-three assignments rewrite `par` in place, starting at index 33
    //           and descending to 1. Most copy a lower source cell to one or two higher cells;
    //           `par[4]` and `par[1]` average two neighbours with `half_sum`.
    // Why:      The order descends so every source cell still holds its 20-band value when it
    //           is read; the result is the old matrix at 34-band resolution.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // par[33] = par[19]; par[32] = par[19]; par[31] = par[18]; par[30] = par[18];
    // par[29] = par[18]; par[28] = par[18]; par[27] = par[17]; par[26] = par[17];
    // par[25] = par[16]; par[24] = par[16]; par[23] = par[15]; par[22] = par[15];
    // par[21] = par[14]; par[20] = par[14]; par[19] = par[13]; par[18] = par[12];
    // par[17] = par[11]; par[16] = par[10]; par[15] = par[9]; par[14] = par[9];
    // par[13] = par[8]; par[12] = par[8]; par[11] = par[7]; par[10] = par[6];
    // par[9] = par[5]; par[8] = par[5]; par[7] = par[4]; par[6] = par[4]; par[5] = par[3];
    // par[4] = halfSum(par[2], par[3]); par[3] = par[2]; par[2] = par[1];
    // par[1] = halfSum(par[0], par[1]);
    // ```
    par[33] = par[19];
    par[32] = par[19];
    par[31] = par[18];
    par[30] = par[18];
    par[29] = par[18];
    par[28] = par[18];
    par[27] = par[17];
    par[26] = par[17];
    par[25] = par[16];
    par[24] = par[16];
    par[23] = par[15];
    par[22] = par[15];
    par[21] = par[14];
    par[20] = par[14];
    par[19] = par[13];
    par[18] = par[12];
    par[17] = par[11];
    par[16] = par[10];
    par[15] = par[9];
    par[14] = par[9];
    par[13] = par[8];
    par[12] = par[8];
    par[11] = par[7];
    par[10] = par[6];
    par[9] = par[5];
    par[8] = par[5];
    par[7] = par[4];
    par[6] = par[4];
    par[5] = par[3];
    par[4] = half_sum(par[2], par[3]);
    par[3] = par[2];
    par[2] = par[1];
    par[1] = half_sum(par[0], par[1]);
}

/// What:
///     `ParRows` is the type of a parameter table:
///     five envelope rows (`MAX_ENV`) of 34 signed
///     bytes (`MAX_PAR`),
///     matching the state's `iid_par`,
///     `icc_par`,
///     `ipd_par` and `opd_par`.
///     The alias gives the `remap` signature a short readable name.
/// Why:
///     `remap` returns a whole parameter table copy,
///     so writing `ParRows` keeps the type
///     explicit without repeating the nested array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParRows = number[][]; // [5][34]
/// ```
type ParRows = [[i8; MAX_PAR]; MAX_ENV];

/// What:
///     `remap` copies a parameter table `par` and maps each of the first `num_env` envelope
///     rows from the stream's coded resolution `num_par` to the processing grid chosen by
///     `is34` (20 bands when false,
///     34 when true);
///     `full` says whether every band (IID/ICC)
///     or only the phase range is mapped,
///     and selects `map_idx_*`'s upper-band branch.
///     The `match (is34, num_par)` covers the four conversion pairs;
///     any already-matching
///     count (or combination) leaves the copied row unchanged via `_ => {}`.
/// Why:
///     Stereo processing always runs on the 20 or 34 band grid;
///     this adapts coded parameters
///     from 10,
///     20 or 34 bands (and phase's 5,
///     11 or 17) to that grid while leaving envelopes
///     beyond `num_env` untouched.
///     A worked example:
///     a 10-band IID row with `is34 = false` and `full = true` takes the `(false, 10 | 5)` arm,
///     which duplicates each of the ten values into 20 bands;
///     `num_env = 1` remaps only row 0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remap(par: ParRows, numPar: number, numEnv: number, full: boolean, is34: boolean): ParRows {
///   const out = par.map(row => row.slice());
///   for (let e = 0; e < numEnv; e++) {
///     if (is34 && (numPar === 20 || numPar === 11)) mapIdx20To34(out[e], par[e], full);
///     else if (is34 && (numPar === 10 || numPar === 5)) mapIdx10To34(out[e], par[e], full);
///     else if (!is34 && (numPar === 34 || numPar === 17)) mapIdx34To20(out[e], par[e], full);
///     else if (!is34 && (numPar === 10 || numPar === 5)) mapIdx10To20(out[e], par[e], full);
///   }
///   return out;
/// }
/// ```
pub(super) fn remap(
    par: &ParRows,
    num_par: usize,
    num_env: usize,
    full: bool,
    is34: bool,
) -> ParRows {
    // What:     `out` is a copy of the whole parameter table `par` (`*par` copies the fixed
    //           array); the loop `for e in 0..num_env` then rewrites the active envelopes.
    // Why:      Starting from a copy preserves envelopes beyond `num_env` and the untouched
    //           cells inside each row exactly as the caller stored them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = par.map(row => row.slice());
    // ```
    let mut out = *par;
    // What:     this loop calls the matching index-mapping function for each envelope `e` and
    //           the pair `(is34, num_par)`; `&mut out[e]` borrows the output row mutably and
    //           `&par[e]` borrows the source row read-only. Rust match patterns like
    //           `(true, 20 | 11)` combine the bool and either band count with `|`; the final
    //           `_ => {}` arm does nothing when the row already matches the grid.
    // Why:      One dispatch covers all four coded-to-grid conversions and leaves matching rows
    //           unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let e = 0; e < numEnv; e++) {
    //   switch (`${is34}:${numPar}`) {
    //     case 'true:20': case 'true:11': mapIdx20To34(out[e], par[e], full); break;
    //     /* ... other three arms ... */
    //   }
    // }
    // ```
    for e in 0..num_env {
        match (is34, num_par) {
            (true, 20 | 11) => map_idx_20_to_34(&mut out[e], &par[e], full),
            (true, 10 | 5) => map_idx_10_to_34(&mut out[e], &par[e], full),
            (false, 34 | 17) => map_idx_34_to_20(&mut out[e], &par[e], full),
            (false, 10 | 5) => map_idx_10_to_20(&mut out[e], &par[e], full),
            _ => {}
        }
    }
    // What:     `return out;` hands the mapped table copy back; its tail expression is spelled
    //           with `return` as this crate's style does.
    // Why:      The caller uses the remapped rows to index mixing matrices and gains.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}
