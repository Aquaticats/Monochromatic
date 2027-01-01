//! What:
//!     Turning the coded envelope and noise indices into linear loudness gains.
//!     The bitstream stores logarithms:
//!     an envelope index `q` is a power of two,
//!     so small changes in loudness need few bits.
//!     `dequant` maps a single channel's index `q` to `2^(q + 6)` at 3.0 dB resolution,
//!     and to `2^(q/2 + 6)` at 1.5 dB resolution (an odd `q` adds the factor √2):
//!     `q = 0` gives 64,
//!     `q = 2` gives 256 at 3 dB but 128 at 1.5 dB,
//!     and `q = 1` at 1.5 dB gives `64 * √2 ≈ 90.5`.
//!     Noise indices run the other way:
//!     `2^(6 - q)`,
//!     so `q = 6` gives 1 and `q = 12` gives 1/64.
//!     For a coupled channel pair the two indices are the sum and the panning balance:
//!     with `q0 = 0`,
//!     `q1 = 12` at 3 dB the left factor is `128 / (1 + 1) = 64` and the right is `64 * 1 = 64`,
//!     equal channels;
//!     with `q1 = 11` the right becomes `64 * 2 = 128`,
//!     so a 1 step change in the panning index shifts 6 dB between the channels.
//! Why:
//!     The later gain stage multiplies and divides energies,
//!     so it needs linear factors;
//!     doing the exponentiation once per frame per band keeps the per-slot work to multiplies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function dequant(self: SbrChannelState, idAac: number): void;
//! ```

/// What:
///     `SbrChannelState` is the element state from `state.rs` whose `dequant` method
///     reads the coded index tables and writes the linear gain tables.
/// Why:
///     `dequant` is a method on the state because it reads and writes several of its fields in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannelState } from './state.ts';
/// ```
use super::state::SbrChannelState;

/// What:
///     `TYPE_CPE` is the element type byte of a Channel Pair Element (two channels).
///     Its siblings are `TYPE_SCE` (a single channel) and `TYPE_CCE` (a coupling channel);
///     only the pair case has coupled panning here.
/// Why:
///     The coupled dequantisation branch applies only to a pair element with `bs_coupling` set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TYPE_CPE } from '../../decode/layout.ts';
/// ```
use crate::decode::layout::TYPE_CPE;

/// What:
///     `NOISE_FLOOR_OFFSET` is the constant 6 added to the inverted noise index:
///     `noise_facs = 2^(6 - q)`,
///     so an index of 6 corresponds to a linear factor of 1.
///     It is an `i32` (signed 32-bit integer,
///     siblings `u32`,
///     `usize`,
///     `i64`) because it is subtracted from another signed index.
/// Why:
///     The standard fixes this offset so that the coded noise index has its neutral point at 6.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOISE_FLOOR_OFFSET = 6;
/// ```
const NOISE_FLOOR_OFFSET: i32 = 6;

/// What:
///     `exp2i` returns `2^x` for a signed integer exponent `x`,
///     as an `f32` (32-bit float;
///     siblings `f64` and an integer).
///     `2f32.powi(x)` raises the float `2f32` to the integer power `x`.
///     `#[inline]` pastes the one-line function into its callers,
///     removing a call per band.
/// Why:
///     The gain tables are powers of two with an integer exponent;
///     one function names the formula and is inlined into the loops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exp2i(x: number): number {
///   return 2 ** x;
/// }
/// ```
#[inline]
fn exp2i(x: i32) -> f32 {
    // What:     `2f32.powi(x)` computes 2 to the power `x` in single precision and returns it.
    // Why:      The envelope and noise indices are exponents of base two, not of ten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.pow(2, x);
    // ```
    return 2f32.powi(x);
}

/// What:
///     `exp2_half` returns `2^(q/2 + base)` for the 1.5 dB resolution:
///     the integer division `q >> 1` halves the exponent,
///     and an odd `q` adds a factor of √2
///     (`std::f64::consts::SQRT_2`),
///     because half a power-of-two step is one square root of two.
///     The multiplication is done in `f64` (64-bit float,
///     siblings `f32`) and narrowed to `f32` once with `as f32`.
///     `q: i32` is the signed index and `base: i32` the offset (6 for uncoupled channels,
///     7 for the coupled sum term,
///     0 for the coupled panning term).
///     `#[inline]` removes the call per band.
/// Why:
///     1.5 dB resolution lets the encoder code finer loudness changes;
///     computing the half step in double keeps the √2 product accurate,
///     then storing to `f32` matches the single-precision state arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exp2Half(q: number, base: number): number {
///   const odd = (q & 1) === 1 ? Math.SQRT2 : 1;
///   return Math.fround(Math.pow(2, (q >> 1) + base) * odd);
/// }
/// ```
#[inline]
fn exp2_half(
    q: i32,
    base: i32,
) -> f32 {
    // What:     `odd` is the `f64` value √2 when `q` is odd (`q & 1 == 1`), else 1.0;
    //           the `if ... else` expression assigns the chosen double to `odd`.
    //           `std::f64::consts::SQRT_2` is the standard library's double-precision square root
    //           of two constant; `1.0` is written as a float literal (not an integer).
    // Why:      An odd index represents a half step of the power-of-two scale;
    //           √2 is exactly `2^(1/2)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const odd = (q & 1) === 1 ? Math.SQRT2 : 1.0;
    // ```
    let odd = if q & 1 == 1 {
        std::f64::consts::SQRT_2
    } else {
        1.0
    };
    // What:     The `return` computes the power with the halved exponent plus `base`,
    //           widens the `f32` result to `f64` with `f64::from`, multiplies by `odd`,
    //           and narrows the product back to `f32` with `as f32`.
    // Why:      The multiply in double keeps `2^7 * √2` accurate before storing as a 32-bit float.
    // Gotcha:   `as f32` can round a double that is not representable in single precision;
    //           this is the intended single rounding step to the state array's type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.fround(Number(exp2i((q >> 1) + base)) * odd);
    // ```
    return (f64::from(exp2i((q >> 1) + base)) * odd) as f32;
}

/// What:
///     `SbrChannelState` has one method here,
///     `dequant`,
///     which converts the coded index tables
///     `env_facs_q` and `noise_facs_q` of one or two channels into the linear tables `env_facs` and `noise_facs`.
///     There are two branches:
///     a coupled channel pair distributes one envelope and one panning value over both channels,
///     and every other case scales each channel's own index.
/// Why:
///     This is the first processing step after payload reading;
///     the high-band mapping and gain stages read only the linear tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method dequant(idAac: number): void on class SbrChannelState
/// ```
impl SbrChannelState {
    /// What:
    ///     `dequant` takes the element type `id_aac` and fills `env_facs` and `noise_facs`:
    ///     for a coupled pair it combines both channels' indices into a shared factor `fac`;
    ///     otherwise it scales each channel's own indices.
    ///     `&mut self` borrows the element state for writing;
    ///     `pub(super)` keeps it visible in the `dec` module and its submodules.
    /// Why:
    ///     `apply` calls it once per frame after a payload sets `ready_for_dequant`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dequant(idAac: number): void
    /// ```
    pub(super) fn dequant(
        &mut self,
        id_aac: u8,
    ) {
        // What:     `n` copies the two-entry band-count array `[low, high]` and `n_q` the noise
        //           band count into locals, so the loops below read them without re-borrowing
        //           `self` while `self.data` is borrowed mutably.
        //           `[usize; 2]` is a fixed array copied by value (`Copy`).
        // Why:      `self.data` is borrowed as two mutable channels in the branches below,
        //           and reading other `self` fields at the same time would conflict.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const n = self.n;
        // const nQ = self.nQ;
        // ```
        let n = self.n;
        let n_q = self.n_q;
        // What:     The condition is true for a Channel Pair Element with `bs_coupling` set:
        //           both channels were coded as a sum and a panning channel, so their gain tables
        //           are derived together.
        //           `&&` is short-circuit boolean and: the right side is read only when the left
        //           is true.
        // Why:      A coupled pair's right channel stores panning indices, not independent gains;
        //           treating them as independent would give wrong loudness.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (idAac === TYPE_CPE && self.bsCoupling) {
        // ```
        if id_aac == TYPE_CPE && self.bs_coupling {
            // What:     `amp` is the first channel's amplitude-resolution flag (true = 3.0 dB,
            //           false = 1.5 dB).
            //           `pan_offset` is the exponent offset for the panning index: 12 at 3.0 dB,
            //           24 at 1.5 dB (twice as many steps).
            //           `if amp { 12 } else { 24 }` is the ternary-style expression.
            // Why:      The panning index is scaled by the same resolution as the sum index,
            //           and the offset places its neutral point so both channels get equal gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const amp = self.data[0].bsAmpRes;
            // const panOffset = amp ? 12 : 24;
            // ```
            let amp = self.data[0].bs_amp_res;
            let pan_offset = if amp { 12 } else { 24 };
            // What:     `let [d0, d1] = &mut self.data;` destructures the two-element array of
            //           channels into two mutable references: `d0` borrows channel 0 and `d1`
            //           channel 1 at the same time.
            //           `&mut` is an exclusive borrow; the array pattern lets the borrow checker see
            //           that the two references point to different elements.
            // Why:      The combined envelope reads both channels' indices and writes both
            //           channels' gains in the same loop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [d0, d1] = self.data;
            // ```
            let [d0, d1] = &mut self.data;
            // What:     `for e in 1..=d0.bs_num_env` loops over the envelope rows, from 1 up to and
            //           including `bs_num_env` (`..=` is an inclusive range; row 0 holds the
            //           previous frame's envelope, which is not recomputed).
            // Why:      Only this frame's envelopes need linear gains.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let e = 1; e <= d0.bsNumEnv; e++) {
            // ```
            for e in 1..=d0.bs_num_env {
                // What:     `for k in 0..n[d0.bs_freq_res[e] as usize]` loops over the bands of
                //           envelope `e`; `d0.bs_freq_res[e]` is a `u8` resolution code (0 low or
                //           1 high), narrowed to `usize` with `as usize` to index `n`.
                // Why:      Each envelope uses its own resolution's band count.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let k = 0; k < n[d0.bsFreqRes[e]]; k++) {
                // ```
                for k in 0..n[d0.bs_freq_res[e] as usize] {
                    // What:     `q0` and `q1` are the two channels' coded envelope indices for
                    //           envelope `e`, band `k`; the tuple pattern reads both at once as
                    //           signed `i32` values.
                    // Why:      In a coupled pair `q0` is the sum energy and `q1` the panning.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const [q0, q1] = [d0.envFacsQ[e][k], d1.envFacsQ[e][k]];
                    // ```
                    let (q0, q1) = (d0.env_facs_q[e][k], d1.env_facs_q[e][k]);
                    // What:     `t1` and `t2` are the two power-of-two terms:
                    //           at 3.0 dB, `t1 = 2^(q0 + 7)` and `t2 = 2^(pan_offset - q1)`;
                    //           at 1.5 dB, `t1 = exp2_half(q0, 7)` and `t2 = exp2_half(pan_offset - q1, 0)`.
                    //           `t1` is mutable because the guard below may reset it.
                    // Why:      `t1` is the pair's total energy scale and `t2` the right channel's
                    //           share of it; the formulas follow the standard's coupled dequantisation.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let t1 = amp ? exp2i(q0 + 7) : exp2Half(q0, 7);
                    // const t2 = amp ? exp2i(panOffset - q1) : exp2Half(panOffset - q1, 0);
                    // ```
                    let (mut t1, t2) = if amp {
                        (exp2i(q0 + 7), exp2i(pan_offset - q1))
                    } else {
                        (exp2_half(q0, 7), exp2_half(pan_offset - q1, 0))
                    };
                    // What:     `if t1 > 1e20 { t1 = 1.0; }` clamps an extremely large `t1`:
                    //           `1e20` is a float literal one times ten to the twentieth.
                    // Why:      A very large coded index reaches the single-precision limit;
                    //           resetting the factor to 1.0 matches the standard's guard and avoids
                    //           an infinite or denormal gain in the division below.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (t1 > 1e20) t1 = 1.0;
                    // ```
                    if t1 > 1e20 {
                        t1 = 1.0;
                    }
                    // What:     `fac` is `t1 / (1.0 + t2)`, the shared factor of the left (or mono)
                    //           channel; the right channel's factor is `fac * t2`.
                    //           Both are stored into `env_facs` for envelope `e`, band `k`.
                    // Why:      `t1` is total energy and `1 + t2` normalises the split so the two
                    //           channels together carry it; the panning term `t2` simply scales the
                    //           right channel.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const fac = t1 / (1.0 + t2);
                    // d0.envFacs[e][k] = fac;
                    // d1.envFacs[e][k] = fac * t2;
                    // ```
                    let fac = t1 / (1.0 + t2);
                    d0.env_facs[e][k] = fac;
                    d1.env_facs[e][k] = fac * t2;
                }
            }
            // What:     `for e in 1..=d0.bs_num_noise` loops over the noise floors,
            //           and `for k in 0..n_q` over their noise bands.
            // Why:      Noise uses the same coupling rule but a different offset and its own index
            //           table `noise_facs_q`, one row per noise floor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let e = 1; e <= d0.bsNumNoise; e++) {
            //   for (let k = 0; k < nQ; k++) {
            // ```
            for e in 1..=d0.bs_num_noise {
                for k in 0..n_q {
                    // What:     `t1` is the first channel's noise factor:
                    //           `2^(NOISE_FLOOR_OFFSET - q + 1)` (one extra step relative to the
                    //           uncoupled formula); `t2` the right channel's panning factor
                    //           `2^(12 - q)`.
                    //           The exponent arithmetic uses the signed indices; `exp2i` returns `f32`.
                    // Why:      Coupled noise floors share one total level and a panning factor,
                    //           exactly like the envelopes with their own offsets.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const t1 = exp2i(NOISE_FLOOR_OFFSET - d0.noiseFacsQ[e][k] + 1);
                    // const t2 = exp2i(12 - d1.noiseFacsQ[e][k]);
                    // ```
                    let t1 = exp2i(NOISE_FLOOR_OFFSET - d0.noise_facs_q[e][k] + 1);
                    let t2 = exp2i(12 - d1.noise_facs_q[e][k]);
                    // What:     `fac` is the shared noise factor `t1 / (1.0 + t2)`, written to
                    //           channel 0 as `fac` and channel 1 as `fac * t2`.
                    // Why:      It splits the coupled noise level between the two channels.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const fac = t1 / (1.0 + t2);
                    // d0.noiseFacs[e][k] = fac;
                    // d1.noiseFacs[e][k] = fac * t2;
                    // ```
                    let fac = t1 / (1.0 + t2);
                    d0.noise_facs[e][k] = fac;
                    d1.noise_facs[e][k] = fac * t2;
                }
            }
        } else {
            // What:     `nch` is the number of channels to dequantise:
            //           `usize::from(id_aac == TYPE_CPE)` converts the boolean pair test to 0 or 1
            //           and `+ 1` makes 1 for a single element or 2 for a pair.
            // Why:      A mono element has only channel 0; a stereo pair has both.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const nch = (idAac === TYPE_CPE ? 1 : 0) + 1;
            // ```
            let nch = usize::from(id_aac == TYPE_CPE) + 1;
            // What:     `for d in self.data.iter_mut().take(nch)` walks each channel to process:
            //           `iter_mut` yields `&mut SbrChannel` values, `take(nch)` stops after one or
            //           two, and `d` is the mutable reference.
            // Why:      Uncoupled channels are scaled independently with the same formulas.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let c = 0; c < nch; c++) {
            //   const d = self.data[c];
            // ```
            for d in self.data.iter_mut().take(nch) {
                // What:     The outer loop walks envelope rows `1..=bs_num_env`.
                // Why:      Row 0 is the previous frame's last envelope, kept for the delta reader.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let e = 1; e <= d.bsNumEnv; e++) {
                // ```
                for e in 1..=d.bs_num_env {
                    // What:     The inner loop walks the bands of envelope `e` using its frequency
                    //           resolution `bs_freq_res[e]`.
                    // Why:      One coded index per band becomes one linear gain per band.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (let k = 0; k < n[d.bsFreqRes[e]]; k++) {
                    // ```
                    for k in 0..n[d.bs_freq_res[e] as usize] {
                        // What:     `q` is the coded index and `v` the linear gain:
                        //           `exp2i(q + 6)` if `bs_amp_res` is true (3.0 dB),
                        //           else `exp2_half(q, 6)` (1.5 dB).
                        // Why:      The resolution flag chooses the exponent step, the 6 offset is
                        //           the standard's neutral point (index 0 gives 64).
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const q = d.envFacsQ[e][k];
                        // const v = d.bsAmpRes ? exp2i(q + 6) : exp2Half(q, 6);
                        // ```
                        let q = d.env_facs_q[e][k];
                        let v = if d.bs_amp_res {
                            exp2i(q + 6)
                        } else {
                            exp2_half(q, 6)
                        };
                        // What:     The condition clamps `v` above `1e20` back to 1.0, then assigns
                        //           the result to `env_facs[e][k]`.
                        // Why:      Same overflow guard as the coupled branch prevents an astronomically
                        //           large envelope gain from reaching the audio.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // d.envFacs[e][k] = v > 1e20 ? 1.0 : v;
                        // ```
                        d.env_facs[e][k] = if v > 1e20 { 1.0 } else { v };
                    }
                }
                // What:     The noise loop walks noise floors `1..=bs_num_noise` and noise bands
                //           `0..n_q`, writing `2^(NOISE_FLOOR_OFFSET - q)` into `noise_facs[e][k]`.
                // Why:      The inverted exponent makes a larger coded noise index mean a quieter
                //           noise floor, matching the standard's coding of noise levels.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let e = 1; e <= d.bsNumNoise; e++) {
                //   for (let k = 0; k < nQ; k++) {
                //     d.noiseFacs[e][k] = exp2i(NOISE_FLOOR_OFFSET - d.noiseFacsQ[e][k]);
                //   }
                // }
                // ```
                for e in 1..=d.bs_num_noise {
                    for k in 0..n_q {
                        d.noise_facs[e][k] = exp2i(NOISE_FLOOR_OFFSET - d.noise_facs_q[e][k]);
                    }
                }
            }
        }
    }
}
