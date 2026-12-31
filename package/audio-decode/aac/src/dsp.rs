//! What:
//!     The AAC decoder's numerical core:
//!     it turns one block's quantised spectral lines into PCM samples.
//!     Inverse quantization (ISO 14496-3 §10.3) maps an integer coefficient `q` to an amplitude
//!     by `sign(q) * |q|^(4/3)`,
//!     so `q = 8` becomes `16` and `q = -27` becomes `-81`.
//!     A scalefactor multiplies a band of those amplitudes by `2^(0.25*(sf - 100))`:
//!     scalefactor `100` is unity,
//!     `104` doubles the band and `96` halves it.
//!     The IMDCT (ISO 14496-3 §4.6.11.2) turns `N/2` spectral amplitudes into `N` wave samples:
//!     at the long block `1024` coefficients become `2048` samples,
//!     each coefficient `k` drawing a cosine with `k + 1/2` cycles in the block.
//!     The window then tapers each block's two halves and the overlap-add sums each sample from
//!     two consecutive blocks,
//!     where the window's `w[n]^2 + w[n+N/2]^2 = 1` property cancels the seam.
//!     The decoder's synthesis reads only the middle `L` samples of the `2L`-sample IMDCT
//!     (`imdct_half` in `dsp_mixed_radix`),
//!     and SBR's QMF banks reuse the same 64-point DCT-IV engine (`Pow2Dct4`).
//! Why:
//!     Any deviation here changes the decoded waveform or breaks compatibility with other decoders,
//!     and the tests check it through the MDCT-to-IMDCT perfect-reconstruction (TDAC) property.
//!     The direct O(N^2) formulas (`imdct`,
//!     `mdct`) stay as the oracles;
//!     the decoder runs the fast paths:
//!     a power-of-two DCT-IV in `dsp_pow2_dct4`
//!     and a mixed-radix DCT-IV for 960/480/120-frame lengths in `dsp_mixed_radix`.
//!     The two lookup tables this file builds hold one row per integer input:
//!     `pow43` holds `m^(4/3)` in `f32` for magnitude `m` in `0..8208`
//!     (every magnitude a legal stream reaches,
//!     from the ISO 14496-3 §10.3 rule),
//!     and the scalefactor table holds `2^(0.25*(sf - 100))` for `sf` in `0..256`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function dequant(q: number): number { return Math.sign(q) * Math.abs(q) ** (4 / 3); }
//! export function sfGain(sf: number): number { return 2 ** (0.25 * (sf - 100)); }
//! export function imdct(spec: Float32Array): Float32Array { /* direct cosine sum, N = 2 * spec.length */ }
//! export function imdctHalf(spec: Float32Array, out: Float32Array, gain: number): void { /* middle half */ }
//! export function sineWindow(n: number): Float32Array { /* sin(pi/N * (i + 0.5)) */ }
//! export function kbdWindow(n: number, alpha: number): Float32Array { /* ISO 14496-3 §4.6.11.2.4 */ }
//! ```

// These primitives are exercised by the tests now and wired into the decode
// path in the spectral/synthesis stages; allow until then.
#![allow(dead_code)]

/// What:
///     `PI` is the circle constant `3.14159...`,
///     the ratio of a circle's circumference to its diameter.
///     Its siblings are `TAU` (`2*PI`,
///     one full turn) and `FRAC_PI_2` (`PI/2`).
/// Why:
///     The transform cosines,
///     the window angles and the scalefactor formula all take radians.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Math.PI.
/// ```
use std::f64::consts::PI;
/// What:
///     `OnceLock<T>` is a cell that holds one value and builds it on the first call.
///     Its siblings `Mutex<T>` and `RwLock<T>` add locking for values that change;
///     `OnceLock` only lets the value be written once.
/// Why:
///     The two lookup tables in this file are built on first use and read for the life of the process,
///     so no band or coefficient recomputes a power function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a module-level `let cache: T | undefined`.
/// ```
use std::sync::OnceLock;

/// Import the fast MDCT and IMDCT entry points.
/// What:
///     `mdct_fft` is the sibling module file declared below;
///     `mdct_fast` is the O(N log N) forward MDCT with the `2 * sum` normalisation of `mdct`.
/// Why:
///     `decode::synth::ltp_analysis` calls it as `crate::dsp::mdct_fast`,
///     the path it had before the split;
/// `imdct_fast` stays inside `mdct_fft` where only the tests reach it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { mdctFast } from './dsp_mdct_fft.ts';
/// ```
pub use mdct_fft::mdct_fast;
/// Declare the fast MDCT/IMDCT module.
/// What:
///     `mdct_fft` holds the f64 radix-2 FFT,
/// the twiddle plans and `mdct_fast`/`imdct_fast`.
/// Why:
///     The fast transforms have their own arithmetic and tables,
/// so they live in a file of their own
///     and this file keeps the direct formulas the tests compare them against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mdctFft from './dsp_mdct_fft.ts';
/// ```
#[path = "dsp_mdct_fft.rs"]
mod mdct_fft;
/// Import the half IMDCT and the general MDCT from the mixed-radix module.
/// What:
///     `imdct_half` is the middle-half inverse transform the synthesis window reads from.
/// Why:
///     `decode::synth` calls it as `crate::dsp::imdct_half`,
/// the path it had before the split;
///     `mdct_any` stays inside `mixed_radix` where only the tests reach it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { imdctHalf } from './dsp_mixed_radix.ts';
/// ```
pub use mixed_radix::imdct_half;
/// Declare the mixed-radix DCT-IV module.
/// What:
///     `mixed_radix` holds the recursive FFT plan,
/// the DCT-IV plan,
/// `imdct_half` and `mdct_any`.
/// Why:
///     Lengths such as 960 have no power-of-two FFT,
/// so the general factorisation of 2,
/// 3 and 5 lives in a sibling file and is shared by the IMDCT and the general MDCT.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mixedRadix from './dsp_mixed_radix.ts';
/// ```
#[path = "dsp_mixed_radix.rs"]
mod mixed_radix;
/// Import the power-of-two DCT-IV plan type and its cache lookup.
/// What:
///     `Pow2Dct4` is the allocation-free DCT-IV plan used by the IMDCT and the SBR QMF synthesis;
///     `pow2_dct4(l)` returns the cached plan for a power-of-two length.
/// Why:
///     The SBR QMF code in `sbr/qmf.rs` names both as `crate::dsp::Pow2Dct4` and `crate::dsp::pow2_dct4`,
///     and `imdct_half` dispatches the power-of-two lengths to `Pow2Dct4::imdct_half`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Pow2Dct4, pow2Dct4 } from './dsp_pow2_dct4.ts';
/// ```
pub use pow2_dct4::{
    Pow2Dct4,
    pow2_dct4,
};
/// Declare the power-of-two DCT-IV module.
/// What:
///     `pow2_dct4` holds the f32 pre/post rotations,
/// the SSE twins and the plan cache.
/// Why:
///     Both the decoder's IMDCT (lengths 1024,
/// 512 and their short partners) and SBR's QMF banks
///     (length 64) call it,
/// so it is the hottest arithmetic in the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pow2Dct4 from './dsp_pow2_dct4.ts';
/// ```
#[path = "dsp_pow2_dct4.rs"]
mod pow2_dct4;
/// Import the in-place radix-2 complex FFT type.
/// What:
///     `Radix2Fft` runs an in-place f32 FFT of a power-of-two length,
/// with AVX and NEON twins.
/// Why:
///     The SBR QMF banks build 64-point transforms as `crate::dsp::Radix2Fft`
///     and the power-of-two DCT-IV plan holds one for its pre-rotation core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Radix2Fft } from './dsp_radix2_fft.ts';
/// ```
pub use radix2_fft::Radix2Fft;
/// Declare the radix-2 FFT module.
/// What:
///     `radix2_fft` holds the scalar FFT stages and the bit-reversal tables;
///     the AVX and NEON twins are in its child module `dsp_radix2_fft_simd`.
/// Why:
///     The IMDCT and both SBR QMF banks spend nearly half of HE-AAC decoding time in this FFT,
///     so the scalar oracle and each processor's twin are kept in files of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as radix2Fft from './dsp_radix2_fft.ts';
/// ```
#[path = "dsp_radix2_fft.rs"]
mod radix2_fft;

/// What:
///     `dequant` applies inverse quantization to one spectral coefficient:
///     `x = sign(q) * |q|^(4/3)`.
///     `q` is the signed 32-bit integer the stream gave,
///     and the answer is an `f32`.
/// Why:
///     ISO 14496-3 §10.3 stores magnitudes as integers and the decoder turns them into linear amplitudes;
///     the cubic root spreads small values while large values grow faster than linearly.
///     Example:
///     `dequant(8) == 16`,
///     `dequant(-27) == -81`,
///     and `dequant(1) == 1`.
///     The scalefactor gain is a separate step (`sf_gain`),
///     so callers of a whole band multiply the two results.
///     The call reads a precomputed table rather than calling `powf` for each coefficient.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dequant(q: number): number { return q < 0 ? -dequantTable[-q] : dequantTable[q]; }
/// ```
pub fn dequant(q: i32) -> f32 {
    // What:
    //     `dequant_with(pow43_table(), q)` looks `|q|` up in the cached `|q|^(4/3)` table
    //     and applies the sign of `q`.
    // Why:
    //     The table was precomputed once with the same `f64` `powf` formula,
    //     and the sign flip is exact for floats, so the lookup is bit-identical to the formula
    //     while avoiding a libm call per coefficient (about 40 percent of LC decode time in the original crate).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return dequantWith(pow43Table(), q);
    // ```
    return dequant_with(pow43_table(), q);
}

/// What:
///     `pow43_table` returns the process-wide table of `|q|^(4/3)` values as a borrowed slice.
///     The slice has `POW43_LEN` entries indexed by magnitude:
///     entry `m` is `m^(4/3)` in `f32`.
/// Why:
///     Callers in `decode/spectral.rs` and `decode/channel.rs` hoist it out of coefficient loops,
///     so each coefficient loop avoids the function call and the `OnceLock` check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pow43Table(): Float32Array { return pow43Cache ??= buildPow43Table(); }
/// ```
pub fn pow43_table() -> &'static [f32] {
    /// What:
    ///     `POW43` holds the table until the process ends,
    ///     built by `build_pow43_table`.
    /// Why:
    ///     The first call builds one table of 8208 entries and every later call returns its slice,
    ///     so dequantisation never calls `powf` after start-up.
    ///     The sibling `OnceLock<Vec<f64>>` would store twice as wide values as the `f32` coefficients need.
    static POW43: OnceLock<Vec<f32>> = OnceLock::new();
    // What:
    //     `POW43.get_or_init(build_pow43_table)` returns the stored table, calling the named
    //     builder only if this is the first call.
    // Why:
    //     A named function passes the repository's closure check, and the table is filled once in index order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return POW43.value ??= buildPow43Table();
    // ```
    return POW43.get_or_init(build_pow43_table);
}

/// What:
///     `build_pow43_table` fills the `|q|^(4/3)` lookup table for magnitudes `0..POW43_LEN`.
///     It returns an owned growable `Vec<f32>`;
///     the sibling `&[f32]` would borrow and the fixed `[f32; N]` cannot be sized by a run-time constant.
/// Why:
///     `OnceLock::get_or_init` takes a named function where the closure check rejects a closure.
///     The table covers every magnitude a legal stream reaches:
///     escape codes up to 8191 and pulse counts up to 15 extra,
///     so 8208 entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPow43Table(): number[] {
///   const t: number[] = [];
///   for (let m = 0; m < POW43_LEN; ++m) t.push(dequantFormula(m));
///   return t;
/// }
/// ```
fn build_pow43_table() -> Vec<f32> {
    // What:
    //     `Vec::with_capacity(POW43_LEN)` reserves room for every entry and starts with length zero.
    // Why:
    //     The loop pushes exactly `POW43_LEN` values, so pre-sizing avoids reallocating the table.
    let mut table: Vec<f32> = Vec::with_capacity(POW43_LEN);
    // What:
    //     `for magnitude in 0..POW43_LEN` walks each table index in the order the table stores them.
    // Why:
    //     Entry `magnitude` must hold the value of `dequant_formula(magnitude as i32)`.
    for magnitude in 0..POW43_LEN {
        // `table.push(...)` appends one computed value after the previous one.
        table.push(dequant_formula(magnitude as i32));
    }
    // What:     `return table;` hands the finished vector to `OnceLock`, which stores it for every caller.
    // Why:      The stored vector's slice is what `pow43_table` returns from then on.
    return table;
}

/// What:
///     `dequant_with` is `dequant` against a table the caller already fetched:
///     it reads `t[|q|]`,
///     and if `|q|` lies past the table it falls back to `dequant_formula(q)`.
///     `t` is a borrowed slice `&[f32]`;
///     `q` is the signed coefficient;
///     the answer is an `f32`.
/// Why:
///     The decoder's band loops apply the same table to thousands of coefficients,
///     so fetching it once per loop saves a lock check per coefficient.
///     Magnitudes past `POW43_LEN` only come from damaged streams,
///     and computing the formula there keeps even those coefficients finite instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dequantWith(t: Float32Array, q: number): number {
///   const m = t[Math.abs(q)];
///   if (m !== undefined) return q < 0 ? -m : m;
///   return dequantFormula(q);
/// }
/// ```
pub fn dequant_with(
    t: &[f32],
    q: i32,
) -> f32 {
    // What:
    //     `match t.get(q.unsigned_abs() as usize)` looks up the magnitude in the slice.
    //     `q.unsigned_abs()` is the absolute value as an unsigned 32-bit integer, without overflow at `i32::MIN`;
    //     `as usize` widens it for indexing; `t.get(index)` returns `Some(&value)` or `None`.
    // Why:
    //     `Some` and `None` are the two `Option` variants;
    //     a table hit carries the magnitude value by a shared borrow, and a miss takes the formula branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const m = t[Math.abs(q)];
    // ```
    match t.get(q.unsigned_abs() as usize) {
        // `Some(&m)` reads the stored `f32` out of the shared borrow by value.
        Some(&m) => {
            // What:
            //     `if q < 0 { return -m; } else { return m; }` restores the coefficient's sign.
            // Why:
            //     The table holds only magnitudes, so a negative input is negated on the way out;
            //     both branches return directly, and the sign of zero stays zero.
            if q < 0 {
                return -m;
            } else {
                return m;
            }
        }
        // What:
        //     `None => return dequant_formula(q)` computes the formula for a magnitude past the table.
        // Why:
        //     A corrupt stream can carry larger escape values; the formula keeps the decoder total
        //     and matches the table's own definition bit for bit.
        None => return dequant_formula(q),
    }
}

/// What:
///     `POW43_LEN` is the number of entries in the `pow43` table:
///     `8192 + 16` magnitudes,
///     or 8208.
///     `usize` is chosen over `u32` because it is used as a loop bound and a capacity.
/// Why:
///     Escape codes reach 8191 and up to 15 pulses can add to a coefficient,
///     so the largest legal magnitude is 8206,
///     just inside 8208 entries;
///     the extra entries let the table cover every legal stream without a bounds question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POW43_LEN = 8192 + 16;
/// ```
const POW43_LEN: usize = 8192 + 16;

/// What:
///     `dequant_formula` evaluates the defining formula `sign(q) * |q|^(4/3)` in `f64`
///     and rounds the result to `f32`.
/// Why:
///     It is both the source of the `pow43` table entries and the fallback for magnitudes past the table,
///     and the tests compare the table against it bit for bit.
///     The `powf` call costs a libm call per coefficient,
///     which is why the table exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dequantFormula(q: number): number { return Math.sign(q) * Math.abs(q) ** (4 / 3); }
/// ```
fn dequant_formula(q: i32) -> f32 {
    // What:
    //     `let m = f64::from(q.unsigned_abs()).powf(4.0 / 3.0);` computes `|q|^(4/3)` in double precision.
    //     `f64::from` widens the unsigned magnitude exactly; `4.0 / 3.0` is the exponent as a float.
    // Why:
    //     Raising to the one-third power in `f32` would lose precision before the cube;
    //     the `f64` intermediate matches the standard's real-valued formula closely.
    let m = f64::from(q.unsigned_abs()).powf(4.0 / 3.0);
    // What:
    //     `(f64::from(q.signum()) * m) as f32` multiplies by the sign (`-1`, `0` or `1`)
    //     and narrows the result to `f32`.
    // Why:
    //     `q.signum()` gives the sign without a branch, and `0` maps to `+0.0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.sign(q) * m;
    // ```
    return (f64::from(q.signum()) * m) as f32;
}

/// What:
///     `sf_gain` returns the scalefactor gain `2^(0.25 * (sf - 100))` for one scalefactor value.
///     `sf` is the signed integer scalefactor from the stream;
///     the answer is an `f32` gain.
/// Why:
///     ISO 14496-3 §4.6.2 scales each scalefactor band by this factor,
///     in quarter-dB steps:
///     `sf = 100` gives `1.0`,
///     `sf = 104` gives `2.0`,
///     `sf = 96` gives `0.5`,
///     and `sf = 101` gives `2^0.25 = 1.1892`.
///     The usual range `0..255` is tabulated;
///     values outside it take the formula.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sfGain(sf: number): number { return sfGainTable[sf] ?? sfGainFormula(sf); }
/// ```
pub fn sf_gain(sf: i32) -> f32 {
    /// What:
    ///     `T` holds the gain for scalefactors `0..=255`,
    ///     built once by `build_sf_gain_table`.
    /// Why:
    ///     Every band of every frame would otherwise call `powf`;
    ///     the table turns the usual range into one indexed read.
    ///     The sibling `OnceLock<Vec<f32>>` would allocate a growable list where a fixed 256-entry array fits.
    static T: OnceLock<[f32; 256]> = OnceLock::new();
    // `let t = T.get_or_init(build_sf_gain_table);` fetches the table, building it on the first call.
    let t = T.get_or_init(build_sf_gain_table);
    // What:
    //     `match t.get(sf as usize)` looks the scalefactor up in the table.
    //     The guard `if sf >= 0` rejects negative scalefactors before the table value is used,
    //     because a negative `i32` cast to `usize` would be a huge index (and `None` here anyway).
    // Why:
    //     `Some(&g)` is the table hit for a legal scalefactor; `_` covers negatives and values above 255.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const g = sf >= 0 ? table[sf] : undefined;
    // return g ?? sfGainFormula(sf);
    // ```
    match t.get(sf as usize) {
        Some(&g) if sf >= 0 => return g,
        _ => return sf_gain_formula(sf),
    }
}

/// What:
///     `build_sf_gain_table` fills the 256-entry gain table for scalefactors `0..=255`.
/// Why:
///     `OnceLock::get_or_init` takes a named function where the closure check rejects a closure,
///     and `std::array::from_fn` fills a fixed array by calling one named per-index helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildSfGainTable(): number[] { return Array.from({ length: 256 }, (_, i) => sfGainFormula(i)); }
/// ```
fn build_sf_gain_table() -> [f32; 256] {
    // What:
    //     `std::array::from_fn(sf_gain_at_index)` builds a `[f32; 256]` by calling the named
    //     function once per index and storing its answer.
    // Why:
    //     A named function satisfies the closure check; the fixed array needs no heap allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Array.from({ length: 256 }, (_, i) => sfGainAt(i));
    // ```
    return std::array::from_fn(sf_gain_at_index);
}

/// What:
///     `sf_gain_at_index` computes the gain for table slot `index`,
///     read as scalefactor `index as i32`.
///     `usize` is used because `std::array::from_fn` passes an index.
/// Why:
///     `build_sf_gain_table` needs one function of the slot index to pass to `std::array::from_fn`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sfGainAtIndex(index: number): number { return sfGainFormula(index); }
/// ```
fn sf_gain_at_index(index: usize) -> f32 {
    // `sf_gain_formula(index as i32)` evaluates the formula for this slot's scalefactor.
    return sf_gain_formula(index as i32);
}

/// What:
///     `sf_gain_formula` evaluates the defining formula `2^(0.25 * (sf - 100))` in `f64`
///     and narrows the answer to `f32`.
/// Why:
///     It is the table's source and the fallback outside `0..=255`,
///     and the tests compare the table against it bit for bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sfGainFormula(sf: number): number { return 2 ** (0.25 * (sf - 100)); }
/// ```
fn sf_gain_formula(sf: i32) -> f32 {
    // What:
    //     `2f64.powf(0.25 * (f64::from(sf) - 100.0)) as f32` computes the power of two
    //     with `f64::from` widening `sf` and `as f32` narrowing the result.
    // Why:
    //     The exponent is in quarter-dB steps, and double precision keeps the table's
    //     rounding identical to the direct formula.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 2 ** (0.25 * (sf - 100));
    // ```
    return 2f64.powf(0.25 * (f64::from(sf) - 100.0)) as f32;
}

/// What:
///     `imdct` is the direct O(N^2) inverse MDCT from ISO 14496-3 §4.6.11.2:
///     `out[i] = (2/N) * sum_k spec[k] * cos((2*pi/N) * (i + n0) * (k + 1/2))`,
///     with `n0 = (N/2 + 1)/2`,
///     for `N/2` spectral coefficients `spec` and `N` output samples.
///     `spec` is a borrowed slice of `f32`;
///     the answer is a new owned `Vec<f32>` of `N` samples.
/// Why:
///     This is the correctness oracle the fast IMDCTs and the tests compare against;
///     each coefficient `k` contributes a cosine with `k + 1/2` cycles per block,
///     so the output has the odd half-bin frequencies the windowed overlap-add cancels aliasing with.
///     Keeping the literal formula makes a fast-path error visible at the sample level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdct(spec: Float32Array): Float32Array {
///   const n = spec.length * 2, n0 = (n / 2 + 1) / 2, scale = 2 / n, w = 2 * Math.PI / n;
///   const out = new Float32Array(n);
///   for (let i = 0; i < n; ++i) {
///     let acc = 0;
///     for (let k = 0; k < spec.length; ++k) acc += spec[k] * Math.cos(w * (i + n0) * (k + 0.5));
///     out[i] = scale * acc;
///   }
///   return out;
/// }
/// ```
pub fn imdct(spec: &[f32]) -> Vec<f32> {
    // What:
    //     `let half = spec.len();` is the number of spectral coefficients and `let n = half * 2;`
    //     the number of output samples.
    // Why:
    //     The IMDCT doubles the length, so every formula below is expressed in `n`.
    let half = spec.len();
    let n = half * 2;
    // What:
    //     `if n == 0 { return Vec::new(); }` answers an empty input with an empty vector.
    // Why:
    //     With no coefficients there are no samples, and the division below would divide by zero.
    if n == 0 {
        // In TS you'd write (pseudocode): `return new Float32Array(0);`
        return Vec::new();
    }
    // What:
    //     `let n0 = (n / 2 + 1) as f64 / 2.0;` is the time offset `N/4 + 1/2` of the standard's formula.
    //     The integer division `n / 2 + 1` is halved in `f64` because `N/4` is a half-integer when `N/2` is odd.
    // Why:
    //     The `+ 1/2` inside `n0` is the half-sample shift that makes the transform anti-symmetric
    //     at the block edges; dropping it would move every cosine by half a sample.
    let n0 = (n / 2 + 1) as f64 / 2.0; // N/4 + 1/2
    // `let scale = 2.0 / n as f64;` is the spec's `2/N` output scale; `as f64` widens `n`.
    let scale = 2.0 / n as f64;
    // `let w = 2.0 * PI / n as f64;` is the base angle step `2*pi/N` in radians.
    let w = 2.0 * PI / n as f64;
    // What:
    //     `let mut out = vec![0f32; n];` allocates the `n` zero-initialised output samples.
    // Why:
    //     The outer loop writes every sample once by index.
    let mut out = vec![0f32; n];
    // What:
    //     `for (i, o) in out.iter_mut().enumerate()` walks each output sample together with
    //     a mutable reference `o` to its slot and its index `i`.
    //     `&mut` lets the loop assign the computed sample through `*o`.
    // Why:
    //     Every sample `i` sums the same coefficient terms with its own cosine angle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < n; ++i) {
    // ```
    for (i, o) in out.iter_mut().enumerate() {
        // What:
        //     `let mut acc = 0f64;` starts the double-precision sum for sample `i`.
        // Why:
        //     Summing up to 1024 products in `f32` would drift; the oracle accumulates in `f64`
        //     and narrows only the final sample.
        let mut acc = 0f64;
        // `let a = w * (i as f64 + n0);` is the sample's base angle in radians, before the `k + 1/2` factor.
        let a = w * (i as f64 + n0);
        // What:
        //     `for (k, &s) in spec.iter().enumerate()` walks each coefficient with its index `k`;
        //     `&s` copies the `f32` coefficient out of the shared slice.
        // Why:
        //     Each coefficient `k` multiplies `cos(a * (k + 1/2))`, the half-bin cosine of the formula.
        for (k, &s) in spec.iter().enumerate() {
            // `acc += f64::from(s) * (a * (k as f64 + 0.5)).cos();` adds one coefficient's term.
            acc += f64::from(s) * (a * (k as f64 + 0.5)).cos();
        }
        // What:
        //     `*o = (scale * acc) as f32;` scales the sum by `2/N`, narrows it and stores it through `o`.
        // Why:
        //     `*o` writes through the mutable reference and the scaling finishes the formula.
        *o = (scale * acc) as f32;
    }
    // What:     `return out;` gives the caller the `N` time samples.
    // Why:      The tests compare this output with `imdct_fast` and `imdct_half`.
    return out;
}

/// What:
///     `mdct` is the direct O(N^2) forward MDCT paired with [`imdct`]:
///     `N` time samples become `N/2` coefficients by `out[k] = 2 * sum_i time[i] * cos(w*(i+n0)*(k+1/2))`.
///     `time` is a borrowed slice of `f32` samples;
///     the answer is an owned `Vec<f32>` of `N/2` coefficients.
/// Why:
///     The factor `2.0` makes this the exact inverse of the spec's `2/N` IMDCT under Princen-Bradley windows,
///     so `imdct(mdct(x))` with overlap-add returns `x`.
///     It is the oracle for `mdct_fast` and `mdct_any`,
///     and the analysis side an encoder would use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mdct(time: Float32Array): Float32Array {
///   const n = time.length, half = n / 2, n0 = (n / 2 + 1) / 2, w = 2 * Math.PI / n;
///   const out = new Float32Array(half);
///   for (let k = 0; k < half; ++k) {
///     let acc = 0;
///     for (let i = 0; i < n; ++i) acc += time[i] * Math.cos(w * (i + n0) * (k + 0.5));
///     out[k] = 2 * acc;
///   }
///   return out;
/// }
/// ```
pub fn mdct(time: &[f32]) -> Vec<f32> {
    // What:
    //     `let n = time.len();` is the block length and `let half = n / 2;` the coefficient count.
    // Why:
    //     The forward transform halves the length, the opposite of the IMDCT.
    let n = time.len();
    let half = n / 2;
    // `if n == 0 { return Vec::new(); }` answers an empty block with an empty coefficient list.
    if n == 0 {
        return Vec::new();
    }
    // What:
    //     `let n0 = (n / 2 + 1) as f64 / 2.0;` is the same `N/4 + 1/2` time offset as in `imdct`.
    // Why:
    //     The pair of transforms must share the offset so their cosines match under windowing.
    let n0 = (n / 2 + 1) as f64 / 2.0;
    // `let w = 2.0 * PI / n as f64;` is the base angle step in radians.
    let w = 2.0 * PI / n as f64;
    // What:
    //     `let mut out = vec![0f32; half];` allocates the `N/2` zero-initialised output coefficients.
    // Why:
    //     The loop below writes each coefficient by index.
    let mut out = vec![0f32; half];
    // What:
    //     `for (k, o) in out.iter_mut().enumerate()` walks each output coefficient with
    //     its index `k` and a mutable reference `o` to its slot.
    // Why:
    //     Coefficient `k` sums every input sample against the cosine of its half-bin frequency.
    for (k, o) in out.iter_mut().enumerate() {
        // `let mut acc = 0f64;` starts this coefficient's double-precision sum.
        let mut acc = 0f64;
        // What:
        //     `for (i, &t) in time.iter().enumerate()` walks every input sample with its index `i`;
        //     `&t` copies the `f32` sample out of the shared slice.
        // Why:
        //     Each sample `i` contributes `t * cos(w * (i + n0) * (k + 1/2))`.
        for (i, &t) in time.iter().enumerate() {
            // `acc += f64::from(t) * (w * (i as f64 + n0) * (k as f64 + 0.5)).cos();` adds one term.
            acc += f64::from(t) * (w * (i as f64 + n0) * (k as f64 + 0.5)).cos();
        }
        // What:
        //     `*o = (2.0 * acc) as f32;` applies the factor `2.0`, narrows and stores the coefficient.
        // Why:
        //     The factor makes this transform the exact inverse pair of the spec's `2/N` IMDCT.
        *o = (2.0 * acc) as f32;
    }
    // What:     `return out;` hands the `N/2` coefficients to the caller.
    // Why:      The tests use it to check perfect reconstruction and the fast MDCTs against it.
    return out;
}

/// What:
///     `sine_window(n)` returns the AAC sine window of length `n`:
///     `w[i] = sin(pi/n * (i + 1/2))` for `i` in `0..n`,
///     as a new owned `Vec<f32>`.
///     The window rises from about `0` to `1` over its first half and falls back over the second.
/// Why:
///     AAC's long and short blocks may signal a sine window (ISO 14496-3 §4.6.11.2.4's sibling window);
///     for `n = 4`,
///     `w = [0.3827, 0.9239, 0.9239, 0.3827]`,
///     and `w[0]^2 + w[2]^2 = 1`,
///     which is the Princen-Bradley condition the overlap-add needs.
///     The decoder calls this once per frame length when it builds its window tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sineWindow(n: number): Float32Array {
///   const w = new Float32Array(n);
///   for (let i = 0; i < n; ++i) w[i] = Math.sin(Math.PI / n * (i + 0.5));
///   return w;
/// }
/// ```
pub fn sine_window(n: usize) -> Vec<f32> {
    // What:
    //     `let mut window: Vec<f32> = Vec::with_capacity(n);` reserves the `n` window entries.
    // Why:
    //     The loop pushes exactly `n` entries, then the vector is returned to the caller.
    let mut window: Vec<f32> = Vec::with_capacity(n);
    // What:
    //     `for i in 0..n` walks each window sample index.
    // Why:
    //     Sample `i` sits at angle `pi/n * (i + 0.5)`; the half-sample shift is what makes
    //     the two halves of the window satisfy `w[i]^2 + w[i + n/2]^2 = 1`.
    for i in 0..n {
        // What:
        //     `window.push((PI / n as f64 * (i as f64 + 0.5)).sin() as f32);` evaluates the
        //     sine in `f64`, widens the integer counts with `as f64`, and narrows the result with `as f32`.
        // Why:
        //     Computing the angle in `f64` keeps the table accurate to the last `f32` bit.
        window.push((PI / n as f64 * (i as f64 + 0.5)).sin() as f32);
    }
    // What:     `return window;` hands the window to the caller.
    // Why:      The decoder keeps the first half of it as its block's window table.
    return window;
}

/// What:
///     `bessel_i0` evaluates the modified Bessel function of the first kind of order zero,
///     `I0(x) = sum_{k=0}^{inf} (x/2)^(2k) / (k!)^2`,
///     by its power series.
///     `x` is a non-negative `f64`;
///     the answer is `I0(x)` as an `f64`.
/// Why:
///     The Kaiser-Bessel-derived window needs `I0` at each of its `n/2` points;
///     the series converges in fewer than 50 terms for the arguments here
///     (`x` up to `pi * alpha`,
///     about `19` for `alpha = 6`).
///     Stopping when a term is below `1e-12` of the sum keeps the result at double precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function besselI0(x: number): number {
///   let sum = 1, term = 1; const halfX = x / 2;
///   for (let k = 1; k < 50; ++k) {
///     term *= (halfX / k) ** 2; sum += term; if (term < 1e-12 * sum) break;
///   }
///   return sum;
/// }
/// ```
fn bessel_i0(x: f64) -> f64 {
    // What:
    //     `let mut sum = 1.0;` is the running sum starting with the `k = 0` term,
    //     and `let mut term = 1.0;` is the current term, also 1 at `k = 0`.
    // Why:
    //     The series adds one term per step; keeping the term lets each step multiply the previous one
    //     instead of recomputing factorials.
    let mut sum = 1.0;
    let mut term = 1.0;
    // What:
    //     `let half_x = x / 2.0;` is the `x/2` base of the series' terms.
    // Why:
    //     Every term holds `(x/2)^(2k)`, so the halved argument is computed once.
    let half_x = x / 2.0;
    // What:
    //     `for k in 1..50` runs the recurrence; the language's `for` loop over a range is `for (let k = 1; k < 50;
    // ++k)`.
    // Why:
    //     Fifty terms is more than enough for the largest window argument (`x` around 19)
    //     and the break below usually stops much earlier.
    for k in 1..50 {
        // What:
        //     `term *= (half_x / f64::from(k)).powi(2);` scales the previous term by `(x/2k)^2`,
        //     the ratio between consecutive series terms; `powi(2)` squares as a float.
        // Why:
        //     `(k!)^2` grows by `k^2` each step, so the term changes by `(x/2)^2 / k^2`.
        term *= (half_x / f64::from(k)).powi(2);
        // `sum += term;` adds the new term to the running sum.
        sum += term;
        // What:
        //     `if term < 1e-12 * sum { break; }` stops once the term is too small to change
        //     the `f64` sum at its twelfth digit.
        // Why:
        //     The series converges fast; without the break the loop would square small numbers
        //     down to underflow for nothing.
        if term < 1e-12 * sum {
            break;
        }
    }
    // What:     `return sum;` answers the finished `I0(x)`.
    // Why:      The KBD window divides each cumulative sum by its final value, which uses this result.
    return sum;
}

/// What:
///     `kbd_window(n, alpha)` builds the Kaiser-Bessel-derived window of length `n`
///     (ISO 14496-3 §4.6.11.2.4):
///     a Kaiser window accumulated over the first half,
///     normalised by its total,
///     square-rooted,
///     and mirrored into the second half.
///     `n` is the window length in samples;
///     `alpha` is the Kaiser shape parameter:
///     `4` for long blocks (`N = 2048`) and `6` for short blocks (`N = 256`).
///     The answer is an owned `Vec<f32>` of `n` samples.
/// Why:
///     AAC lets a block signal a KBD window instead of the sine window;
///     the KBD window has lower spectral leakage for the same tail,
///     which helps a block whose frequency content is already narrow.
///     The shape is symmetric and satisfies Princen-Bradley (`w[i]^2 + w[i+n/2]^2 = 1`),
///     so the overlap-add still reconstructs the signal.
///     The decoder builds it once per frame length and window type (`decode/synth.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kbdWindow(n: number, alpha: number): Float32Array {
///   const half = n / 2, cum: number[] = [0]; let running = 0;
///   for (let p = 0; p <= half; ++p) {
///     const r = 2 * p / half - 1; running += besselI0(Math.PI * alpha * Math.sqrt(Math.max(0, 1 - r * r)));
/// cum.push(running);
///   }
///   const total = cum[half]; const w = new Float32Array(n);
///   for (let i = 0; i < half; ++i) { w[i] = Math.sqrt(cum[i] / total); w[n - 1 - i] = w[i]; }
///   return w;
/// }
/// ```
pub fn kbd_window(
    n: usize,
    alpha: f64,
) -> Vec<f32> {
    // What:
    //     `let half = n / 2;` is the number of window samples in each half.
    // Why:
    //     The Kaiser sequence is built over the first half and mirrored to the second.
    let half = n / 2;
    // What:
    //     `let mut cumulative = vec![0f64; half + 1];` allocates the running sums over
    //     `half + 1` points (the last is the total), and `let mut running = 0.0;` starts the accumulator.
    // Why:
    //     The KBD window is the square root of the normalised cumulative sum of the Kaiser terms,
    //     so every prefix sum is stored before the normalisation.
    let mut cumulative = vec![0f64; half + 1];
    let mut running = 0.0;
    // What:
    //     `for (p, slot) in cumulative.iter_mut().enumerate()` walks each cumulative slot with
    //     its index `p` and a mutable reference `slot`.
    // Why:
    //     Point `p` adds the Kaiser term at the window position `r = 2p/half - 1` in `[-1, 1]`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let p = 0; p <= half; ++p) {
    // ```
    for (p, slot) in cumulative.iter_mut().enumerate() {
        // What:
        //     `let r = 2.0 * p as f64 / half as f64 - 1.0;` maps point `p` to the Kaiser argument `r`
        //     running from `-1` to `+1` across the half window.
        // Why:
        //     The Kaiser shape is symmetric about `r = 0` and reaches `sqrt(1 - r^2)` terms at the edges.
        let r = 2.0 * p as f64 / half as f64 - 1.0; // -1..1
        // What:
        //     `running += bessel_i0(PI * alpha * (1.0 - r * r).max(0.0).sqrt());` adds the Kaiser
        //     weight at `r` to the accumulator. `.max(0.0)` keeps the square root defined at rounding edges,
        //     and `.sqrt()` is the root inside the Bessel argument.
        // Why:
        //     The Kaiser window at point `p` is `I0(pi*alpha*sqrt(1 - r^2)) / I0(pi*alpha)`;
        //     accumulating the `I0` terms and dividing by the total at the end does the normalisation.
        running += bessel_i0(PI * alpha * (1.0 - r * r).max(0.0).sqrt());
        // `*slot = running;` stores the prefix sum through the mutable slot.
        *slot = running;
    }
    // `let total = cumulative[half];` copies the final prefix sum out of the slice.
    let total = cumulative[half];
    // What:
    //     `let mut w = vec![0f32; n];` allocates the `n`-sample window.
    // Why:
    //     Each sample is written once: the first half from the cumulative sums and the second by mirror.
    let mut w = vec![0f32; n];
    // What:
    //     `for i in 0..half` walks the first half's samples.
    // Why:
    //     Sample `i` is the square root of `cumulative[i] / total`,
    //     and the mirror writes the same value to `w[n - 1 - i]`.
    for i in 0..half {
        // What:
        //     `w[i] = (cumulative[i] / total).sqrt() as f32;` normalises the prefix sum,
        //     takes its square root and narrows it to `f32` into the output.
        // Why:
        //     The square root is what turns the cumulative Kaiser shape into the window
        //     whose square is linear in the cumulative sum, giving the Princen-Bradley property.
        w[i] = (cumulative[i] / total).sqrt() as f32;
        // `w[n - 1 - i] = w[i];` mirrors that sample into the second half.
        w[n - 1 - i] = w[i];
    }
    // What:     `return w;` hands the symmetric `n`-sample window to the caller.
    // Why:      The decoder keeps the first half as its block's KBD window table.
    return w;
}

/// Declare the unit tests for the numerical core in a sidecar file.
/// What:
///     `dsp_tests` holds the oracle tests (MDCT against IMDCT,
/// tables against formulas,
/// windows) and the f64 FFT reference comparison;
///     the sidecar carries no rustdoc because the linter exempts `*_tests.rs`.
/// Why:
///     The repository's linter requires unit tests in sidecar files,
///     and keeping them out of this file leaves room for the numerical core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In the test runner: import './dsp_tests.ts'; (only under test)
/// ```
#[cfg(test)]
#[path = "dsp_tests.rs"]
mod tests;
