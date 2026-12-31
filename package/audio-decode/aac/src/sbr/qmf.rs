// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     The two complex Quadrature Mirror Filter (QMF) banks of SBR:
//!     the 32-band analysis bank that splits the core's time samples into 32 subbands,
//!     and the 64-band synthesis bank that turns 64 subbands back into time samples,
//!     plus the 32-band downsampled synthesis bank used when the stream halves the output rate.
//!     A QMF bank is a pair of filters that split sound into frequency bands that overlap at half power,
//!     so neighboring bands can be recombined without losing energy.
//!     The analysis bank runs on the core's decoded samples at the core rate;
//!     the synthesis bank runs on the subbands after SBR has filled in the high ones.
//! Why:
//!     SBR rebuilds the top half of the spectrum in the subband domain,
//!     where each band is one number per slot instead of hundreds of time samples.
//!     This module turns samples into subbands and back,
//!     and the SBR decoder in `dec.rs` works between the two calls.
//!
//! # How the analysis bank works
//!
//!     The standard (ISO/IEC 14496-3 section 4.6.18.4, the section the standard's SBR QMF banks are in)
//!     defines 32 output subbands as a weighted sum of 64 consecutive input samples,
//!     each multiplied by a window weight and a complex exponential.
//!     Writing the exponential out shows a 64-point Fourier transform in disguise:
//!     `e^{i*pi*(k+0.5)*(2n-0.5)/64} = e^{i*2*pi*k*n/64} * e^{-i*pi*k/128} * e^{i*pi*(2n-0.5)/128}`.
//!     So one slot becomes: window and fold the 320-sample history into 64 values,
//!     multiply by the pre-twiddle, run a 64-point inverse FFT,
//!     then multiply by the post-twiddle and keep the first 32 results.
//!     A worked example in numbers:
//!     a 1 kHz tone at 22050 Hz input has about 22.6 samples per period.
//!     After analysis the tone shows up as a large magnitude in QMF band 1 (the band around 1 kHz,
//!     because each of the 32 bands spans 22050 / 64 = 344.5 Hz of the doubled rate),
//!     and the other bands stay near zero; the time position inside the slot is kept in the phase of
//!     that complex number, which is why the subbands are complex.
//!
//! # How the synthesis bank works
//!
//!     The synthesis bank is the reverse: a 64-point matrix that the standard defines with the same
//!     exponential can be written as two 64-point DCT-IV transforms followed by a butterfly,
//!     and the result is multiplied by the window and summed over ten old slots.
//!     The downsampled bank is the same kernel with the upper 32 subbands left empty and every other
//!     output sample kept.
//!     The direct definitions are kept in `qmf_tests.rs` as the oracle the fast banks are tested against.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function qmfAnalysis(input: Float32Array, history: Float32Array, out: Cpx[][], nts: number): void;
//! export function qmfSynthesis(out: Float32Array, subbands: Cpx[][], state: QmfSynthState, nts: number, ds: boolean): void;
//! ```

/// What:
///     `QMF_WINDOW` is the standard's 640-entry prototype low-pass window;
///     both banks read it through the precomputed copies in `Plans`.
/// Why:
///     The filter weights are the same contract the encoder used,
///     so both banks read one table instead of each holding a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { QMF_WINDOW } from '../tables/qmf_prototype_window.ts';
/// ```
use super::tables::QMF_WINDOW;

/// What:
///     `Pow2Dct4` is the precomputed plan for a power-of-two type-IV discrete cosine transform
///     (a transform that maps `n` real numbers to `n` real numbers mixing cosine terms),
///     and `pow2_dct4(64)` builds the one for 64 points;
///     `Radix2Fft` is a plan for a power-of-two fast Fourier transform,
///     a transform that turns samples into a spectrum and back in `n log n` steps.
///     `crate::dsp` is this crate's transform module where all three live.
/// Why:
///     The synthesis matrixing is two 64-point DCT-IVs,
///     and the analysis modulation is one 64-point inverse FFT,
///     so the banks reuse the decoder's tested transforms instead of new code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pow2Dct4, Radix2Fft, pow2Dct4 } from '../../dsp.ts';
/// ```
use crate::dsp::{
    Pow2Dct4,
    Radix2Fft,
    pow2_dct4,
};

/// What:
///     `PI` is the mathematical constant pi in double precision (`f64`),
///     the circle constant the twiddle angles are built from.
///     Its siblings `std::f32::consts::PI` and a literal `3.14159` differ in precision;
///     `f64` pi keeps the twiddle angles exact enough that `cos` and `sin` stay accurate,
///     and the result is cast to `f32` once after computing the angle.
/// Why:
///     The pre- and post-twiddles are sines and cosines of pi times a fraction,
///     so this is the angle unit for `plans`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PI = Math.PI;
/// ```
use std::f64::consts::PI;

/// What:
///     `OnceLock` is a cell that is written once and then only read,
///     safe to share across threads.
///     Its siblings `static mut` (unsafe mutable global) and `lazy_static`/`LazyLock`
///     (which initialize through a closure too) differ in what they allow;
///     `OnceLock::get_or_init` lets the first caller build the plan and every later caller borrow it.
///     A plain `static` would need a `const` initializer,
///     which `cos`/`sin` calls are not.
/// Why:
///     Building the window copies and twiddle tables costs trigonometry once per process,
///     and every decoded frame of every stream reuses the same `Plans` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cachedPlans: Plans | undefined;
/// function plans(): Plans { return cachedPlans ??= buildPlans(); }
/// ```
use std::sync::OnceLock;

/// What:
///     `aarch64` holds the NEON twin of the synthesis window,
///     used only when a NEON build runs on an AArch64 CPU.
/// Why:
///     The file is compiled only for that architecture and feature,
///     and keeping the architecture-specific intrinsics in a module of their own keeps this file
///     free of conditional kernel bodies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as aarch64 from './qmf/aarch64.ts';
/// ```
mod aarch64;

/// What:
///     `scalar` holds the straightforward,
///     portable version of each filterbank step.
///     These are the oracles the SIMD twins are compared against bit for bit,
///     and also the fallback on CPUs without the SIMD instruction set.
/// Why:
///     One clear implementation per step is what lets the vectorized twins be verified,
///     and the fallback keeps the decoder correct on every CPU.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as scalar from './qmf/scalar.ts';
/// ```
mod scalar;

/// What:
///     `x86_64` holds the SSE and AVX twins of the scalar steps,
///     compiled only under the `simd` feature on x86-64.
/// Why:
///     These kernels handle eight lanes at once and are the reason the banks keep up with playback;
///     isolating them keeps the unsafe intrinsics in one file that `UNSAFE.md` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as x86_64 from './qmf/x86_64.ts';
/// ```
mod x86_64;

/// What:
///     `Cpx` is a complex number stored as a two-element `f32` array `[real, imaginary]`.
///     `f32` is a 32-bit floating point number (siblings `f64` and an integer type);
///     the arithmetic is in single precision because the standard's reference decoder uses `f32`
///     here and the SIMD kernels load eight `f32` lanes per instruction,
///     so `f64` would halve the SIMD width and change the rounding.
///     A two-element array rather than a named struct is used because the SIMD kernels reinterpret
///     consecutive values as a flat float buffer.
/// Why:
///     Every subband value in SBR is a complex number,
///     and both banks pass arrays of these around.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cpx = [number, number]; // [real, imaginary]
/// ```
type Cpx = [f32; 2];

/// What:
///     `Plans` holds everything both QMF banks compute once and reuse:
///     the Fourier transform plan for analysis,
///     the cosine transform plan for synthesis,
///     the pre- and post-twiddle complex factors,
///     the reversed analysis window,
///     the decimated synthesis window,
///     and,
///     on x86-64 SIMD builds,
///     whether the CPU has AVX.
/// Why:
///     Computing sines,
///     cosines and window copies per frame would cost far more than the filters themselves;
///     keeping them in one borrowed struct lets every call read them without copying.
///     The struct is built once in `plans` and never mutated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Plans = {
///   fft64: Radix2Fft;
///   dct64: Pow2Dct4;
///   anaPre: Cpx[];
///   anaPost: Cpx[];
///   anaWin: Float32Array;
///   dsWin: Float32Array;
///   avx?: boolean;
/// };
/// ```
struct Plans {
    /// What:
    ///     `fft64` is the shared 64-point Fourier transform plan,
    ///     set up with scale `1.0` so it computes the unscaled transform;
    ///     its accessor `bitrev` reports where each output index maps after bit reversal.
    /// Why:
    ///     The analysis bank calls it once per slot after the fold has written the pre-twiddled
    ///     values in bit-reversed order.
    fft64: Radix2Fft,
    /// What:
    ///     `dct64` is a borrowed reference to the process-wide 64-point DCT-IV plan.
    ///     `&'static` is a reference that lives for the whole program (siblings `Box<Pow2Dct4>`
    ///     and a plain value):
    ///     the plan is owned by `crate::dsp`'s cache,
    ///     so borrowing it avoids duplicating a transform table per QMF channel.
    /// Why:
    ///     The synthesis bank runs two DCT-IV transforms per slot,
    ///     so it borrows the already-built plan.
    dct64: &'static Pow2Dct4,
    /// What:
    ///     `ana_pre` holds 64 complex factors `e^{i*pi*(2n-0.5)/128}` for `n` from 0 to 63,
    ///     the pre-twiddle of the analysis fold.
    /// Why:
    ///     Folding the windowed history into 64 values leaves a phase ramp that this factor cancels
    ///     so the following Fourier transform sees a plain spectrum.
    ana_pre: Vec<Cpx>,
    /// What:
    ///     `ana_post` holds 32 complex factors `2*e^{-i*pi*k/128}` for `k` from 0 to 31,
    ///     the post-twiddle of the analysis bank;
    ///     the factor 2 is the analysis gain.
    /// Why:
    ///     The Fourier transform output needs this phase correction and gain before it is a
    ///     subband value the standard defines.
    ana_post: Vec<Cpx>,
    /// What:
    ///     `ana_win` holds the even-indexed window weights `c(2m)` in reverse time order,
    ///     so entry `q` is `QMF_WINDOW[2 * (319 - q)]`.
    /// Why:
    ///     The analysis fold reads the newest sample first and multiplies it by the window in reverse;
    ///     pre-reversing here saves an index computation per sample in the inner loop.
    ana_win: Vec<f32>,
    /// What:
    ///     `ds_win` holds `c(2m)` for `m` from 0 to 319 in forward order,
    ///     the decimated window used by the downsampled 32-band synthesis bank.
    /// Why:
    ///     The downsampled bank reads every other window weight from the start,
    ///     and copying them once avoids striding by two in the hot loop.
    ds_win: Vec<f32>,
    /// What:
    ///     `avx` records whether the CPU supports AVX,
    ///     detected once while building the plan.
    ///     It exists only on x86-64 SIMD builds (`#[cfg(all(feature = "simd", target_arch = "x86_64"))]`);
    ///     a plain `bool` is enough because there are only two states.
    /// Why:
    ///     The AVX kernels are called behind an `unsafe` block that is sound only when the CPU has
    ///     the instruction set,
    ///     so the check runs once here rather than per call.
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    avx: bool,
}

/// What:
///     `plans` returns the one shared `Plans` value,
///     building it on first call.
///     The static `P` holds the value inside a `OnceLock`,
///     so concurrent first calls synchronize;
///     `get_or_init` runs the closure only once and hands back a reference for the process lifetime.
/// Why:
///     The twiddle angles,
///     window copies and AVX check cost real time,
///     and every slot of every channel reads the same values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plans(): Plans {
///   return cached ??= {
///     fft64: new Radix2Fft(64, 1.0),
///     dct64: pow2Dct4(64),
///     anaPre: Array.from({ length: 64 }, (_, n) => tw(Math.PI * (2 * n - 0.5) / 128, 1)),
///     anaPost: Array.from({ length: 32 }, (_, k) => tw(-Math.PI * k / 128, 2)),
///     anaWin: Float32Array.from({ length: 320 }, (_, q) => QMF_WINDOW[2 * (319 - q)]),
///     dsWin: Float32Array.from({ length: 320 }, (_, m) => QMF_WINDOW[2 * m]),
///     avx: hasAvx(),
///   };
/// }
/// ```
/// What:
///     `twiddle` returns the complex number `[cos(angle) * scale, sin(angle) * scale]`
///     as two `f32`s:
///     a rotation by `angle` radians with magnitude `scale`.
///     `angle` is an `f64` (a 64-bit float,
///     siblings `f32` and an integer) because the angle
///     formula needs more than 24 bits of fraction to keep `cos` and `sin` accurate;
///     the result is narrowed to `f32` once,
///     matching the precision the kernels use.
/// Why:
///     Both twiddle tables in `Plans` are the same formula with different angles and gains,
///     and one named function keeps them consistent and gives each field a clear meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function twiddle(angle: number, scale: number): Cpx {
///   return [Math.cos(angle) * scale, Math.sin(angle) * scale];
/// }
/// ```
fn twiddle(
    angle: f64,
    scale: f64,
) -> Cpx {
    // What:     `angle.cos()` and `angle.sin()` are `f64` methods; the array literal wraps the
    //           two scaled results, and `as f32` narrows each double to a single-precision float.
    // Why:      The array is the complex number `Cpx` the analysis and synthesis math expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [Math.cos(angle) * scale, Math.sin(angle) * scale];
    // ```
    return [(angle.cos() * scale) as f32, (angle.sin() * scale) as f32];
}

/// What:
///     `analysis_pre_twiddle` returns the pre-twiddle factor for fold index `n`:
///     `e^{i*pi*(2n-0.5)/128}` with magnitude 1,
///     the phase ramp of the analysis bank.
///     `usize` is the unsigned machine-width integer every index uses (siblings `u32`,
///     `u64`,
///     `i32`);
///     it needs no cast to index the fold loop and comes from `(0..64)`.
/// Why:
///     The analysis fold multiplies each of the 64 folded values by this factor so that the
///     following Fourier transform sees a plain spectrum instead of a half-band shifted one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function analysisPreTwiddle(n: number): Cpx {
///   return twiddle(Math.PI * (2.0 * n - 0.5) / 128.0, 1.0);
/// }
/// ```
fn analysis_pre_twiddle(n: usize) -> Cpx {
    // What:     `f64::from(n)` widens the index to `f64` for the angle division by 128.0;
    //           `2.0 * ... - 0.5` places the sample half a slot off centre.
    // Why:      The `0.5` offset is what makes the bands overlap at half power; without it the
    //           filter bank would be shifted by half a band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return twiddle(Math.PI * (2.0 * n - 0.5) / 128.0, 1.0);
    // ```
    return twiddle(PI * (2.0 * n as f64 - 0.5) / 128.0, 1.0);
}

/// What:
///     `analysis_post_twiddle` returns the post-twiddle factor for band `k`:
///     `2 * e^{-i*pi*k/128}`,
///     magnitude 2 and phase `-pi*k/128`.
///     `usize` holds the band index `k` (siblings `u32`,
///     `i64`,
///     `i32`);
///     it is the index type of the output loop so no cast is needed.
/// Why:
///     After the Fourier transform,
///     each band needs this phase correction and the standard's
///     analysis gain of 2 before it is the complex subband value the SBR decoder expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function analysisPostTwiddle(k: number): Cpx {
///   return twiddle(-Math.PI * k / 128.0, 2.0);
/// }
/// ```
fn analysis_post_twiddle(k: usize) -> Cpx {
    // What:     the angle is negative and the scale 2.0; `f64::from(k)` widens the band index.
    // Why:      The negative angle corrects the transform's half-sample delay and the 2 is the
    //           analysis gain the synthesis bank later divides by 32768.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return twiddle(-Math.PI * k / 128.0, 2.0);
    // ```
    return twiddle(-PI * k as f64 / 128.0, 2.0);
}

/// What:
///     `analysis_window_weight` returns the analysis window weight at position `q` (0 to 319),
///     which is the even-indexed prototype weight `QMF_WINDOW[2 * (319 - q)]` in reverse time order.
///     `usize` is the position type (siblings `u32`,
///     `i32`) because it indexes an array directly.
/// Why:
///     The analysis fold multiplies the newest sample by the first window weight and the oldest by the last,
///     so the reverse index is computed once here rather than inside the hot loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function analysisWindowWeight(q: number): number { return QMF_WINDOW[2 * (319 - q)]; }
/// ```
fn analysis_window_weight(q: usize) -> f32 {
    // What:     `2 * (319 - q)` picks every other prototype weight starting from the end;
    //           the array indexing returns a copied `f32`.
    // Why:      Only the even-indexed weights of the 640-entry prototype belong to each of the two
    //           window phases; the analysis bank uses this phase.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return QMF_WINDOW[2 * (319 - q)];
    // ```
    return QMF_WINDOW[2 * (319 - q)];
}

/// What:
///     `downsampled_window_weight` returns the even-indexed prototype weight `QMF_WINDOW[2 * m]`
///     in forward order for `m` from 0 to 319,
///     the decimated synthesis window.
///     `usize` is the position type (siblings `u32`,
///     `i32`) because it indexes an array directly.
/// Why:
///     The downsampled 32-band synthesis bank reads every other prototype weight from the start;
///     pre-picking them avoids a stride of two in the inner loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function downsampledWindowWeight(m: number): number { return QMF_WINDOW[2 * m]; }
/// ```
fn downsampled_window_weight(m: usize) -> f32 {
    // What:     `2 * m` picks every other prototype weight from the beginning.
    // Why:      The decimated bank runs at half the rate, so its window uses the even phase in
    //           forward order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return QMF_WINDOW[2 * m];
    // ```
    return QMF_WINDOW[2 * m];
}

/// What:
///     `build_plans` constructs the one `Plans` value from the trig formulas and window table.
///     Every field is filled by name;
///     the `#[cfg]` field `avx` exists only on x86-64 SIMD builds.
/// Why:
///     It is the initializer function `plans` hands to `OnceLock`;
///     a named function can be passed directly where a closure would otherwise be written,
///     and keeps the initialization in one readable place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPlans(): Plans {
///   return {
///     fft64: new Radix2Fft(64, 1.0),
///     dct64: pow2Dct4(64),
///     anaPre: Array.from({ length: 64 }, (_, n) => analysisPreTwiddle(n)),
///     anaPost: Array.from({ length: 32 }, (_, k) => analysisPostTwiddle(k)),
///     anaWin: Array.from({ length: 320 }, (_, q) => analysisWindowWeight(q)),
///     dsWin: Array.from({ length: 320 }, (_, m) => downsampledWindowWeight(m)),
///     avx: isX86FeatureDetected('avx'),
///   };
/// }
/// ```
fn build_plans() -> Plans {
    // What:     `Plans { ... }` is a struct literal; each field expression is evaluated once.
    //           `(0..64).map(analysis_pre_twiddle).collect()` maps the named function over 0..63
    //           and gathers the `Cpx` results into a `Vec<Cpx>`, like `Array.from({length: 64},
    //           (_, n) => analysisPreTwiddle(n))`.
    // Why:      One place fills every table, so adding a field means adding it here once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   fft64: new Radix2Fft(64, 1.0),
    //   dct64: pow2Dct4(64),
    //   anaPre: Array.from({ length: 64 }, (_, n) => analysisPreTwiddle(n)),
    //   anaPost: Array.from({ length: 32 }, (_, k) => analysisPostTwiddle(k)),
    //   anaWin: Array.from({ length: 320 }, (_, q) => analysisWindowWeight(q)),
    //   dsWin: Array.from({ length: 320 }, (_, m) => downsampledWindowWeight(m)),
    //   avx: isX86FeatureDetected('avx'),
    // };
    // ```
    return Plans {
        // What:     `Radix2Fft::new(64, 1.0)` builds a 64-point transform plan with scale 1.
        // Why:      The analysis Fourier transform is unscaled; the gain 2 lives in the post-twiddle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fft64: new Radix2Fft(64, 1.0),
        // ```
        fft64: Radix2Fft::new(64, 1.0),
        // What:     `pow2_dct4(64)` returns `Option<&'static Pow2Dct4>`; `.expect("...")` unwraps the
        //           present case and panics with the message if it were `None`.
        //           The sibling `unwrap()` would panic without the explanation, and `match` would
        //           need a panic arm; `expect` names the invariant in the message.
        // Why:      The plan is shared process-wide, so this file borrows the `'static` reference
        //           instead of building a second one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // dct64: pow2Dct4(64)!, // 64 is a power of two
        // ```
        dct64: pow2_dct4(64).expect("64 is a power of two"),
        // What:     `(0..64).map(analysis_pre_twiddle).collect()` builds the 64 pre-twiddle complex
        //           factors, one per fold index `n`.
        // Why:      The analysis fold multiplies each folded value by its factor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // anaPre: Array.from({ length: 64 }, (_, n) => analysisPreTwiddle(n)),
        // ```
        ana_pre: (0..64).map(analysis_pre_twiddle).collect(),
        // What:     the same over `0..32` for the 32 post-twiddle factors.
        // Why:      Only the 32 positive bands are kept after the transform.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // anaPost: Array.from({ length: 32 }, (_, k) => analysisPostTwiddle(k)),
        // ```
        ana_post: (0..32).map(analysis_post_twiddle).collect(),
        // What:     `(0..320).map(analysis_window_weight).collect()` builds the reversed even
        //           window weights the analysis fold reads.
        // Why:      The fold's newest-first indexing expects the reversed order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // anaWin: Array.from({ length: 320 }, (_, q) => analysisWindowWeight(q)),
        // ```
        ana_win: (0..320).map(analysis_window_weight).collect(),
        // What:     `(0..320).map(downsampled_window_weight).collect()` builds the forward even
        //           window weights for the downsampled synthesis bank.
        // Why:      That bank runs at half rate and reads the even phase in forward order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // dsWin: Array.from({ length: 320 }, (_, m) => downsampledWindowWeight(m)),
        // ```
        ds_win: (0..320).map(downsampled_window_weight).collect(),
        // What:     the macro `std::is_x86_feature_detected!("avx")` returns whether the CPU has AVX;
        //           the field itself only exists on x86-64 SIMD builds via `#[cfg(...)]`.
        // Why:      The AVX kernels may only run when the CPU has the instruction set, and the check
        //           runs once here instead of per call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // avx: isX86FeatureDetected('avx'),
        // ```
        #[cfg(all(feature = "simd", target_arch = "x86_64"))]
        avx: std::is_x86_feature_detected!("avx"),
    };
}

/// What:
///     `plans` returns the one shared `Plans` value,
///     building it the first time it is asked for.
/// Why:
///     The trig tables,
///     window copies and AVX check cost real time once per process,
///     and every slot of every channel reads the same immutable value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plans(): Plans { return cached ??= buildPlans(); }
/// ```
fn plans() -> &'static Plans {
    /// What:
    ///     `static P` is a global cell of type `OnceLock<Plans>`.
    ///     `OnceLock::new()` starts it empty;
    ///     the call below fills it once.
    /// Why:
    ///     The tables belong to the whole process,
    ///     not to one channel or frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const P: OnceLock<Plans> = new OnceLock();
    /// ```
    static P: OnceLock<Plans> = OnceLock::new();
    // What:     `P.get_or_init(build_plans)` returns a `&'static Plans`, running `build_plans` on the
    //           first call and only reading the stored value later.
    // Why:      Passing the named function instead of a closure states that nothing changes between
    //           two initializations, and the lock keeps concurrent first calls safe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return P.getOrInit(buildPlans);
    // ```
    return P.get_or_init(build_plans);
}

/// What:
///     `cmul` multiplies two complex numbers `a` and `b`
///     as `(a0*b0 - a1*b1, a0*b1 + a1*b0)`.
///     `#[inline]` asks the compiler to paste the body at each call site,
///     since it is four multiplies.
/// Why:
///     The scalar analysis post-twiddle and the tests multiply complex numbers;
///     the formula is written once so both use the same order of operations.
///     In TS you'd write:
/// ```ts
/// function cmul(a: Cpx, b: Cpx): Cpx {
///   return [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
/// }
/// ```
#[inline]
fn cmul(
    a: Cpx,
    b: Cpx,
) -> Cpx {
    // What:     the array literal `[...]` builds the result: real part `a0*b0 - a1*b1`,
    //           imaginary part `a0*b1 + a1*b0`.
    // Why:      This is the standard complex product, used wherever a twiddle multiplies a value.
    return [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
}

/// What:
///     `qmf_analysis` runs the 32-band analysis bank over `2 * nts` slots of 32 samples each.
///     `input` holds `64 * nts` new samples at the core rate (already scaled to +/-1.0 floats);
///     `buf` is a caller-owned buffer of `288 + 1024` samples holding the last 288 samples from the
///     previous call at its front,
///     followed by room for the new ones;
///     `w` receives one array of 32 complex subbands per slot;
///     `nts` is the number of SBR time slots in this frame (16 for a 1024-sample core frame).
///     Output subband values are in the +/-32768 scale the standard's internal arithmetic uses.
/// Why:
///     The SBR decoder works on subbands,
///     so every core frame starts here.
///     The history stays in `buf` and the shift at the end carries the last 288 samples into the next call,
///     so no sample is copied in and out of a separate history buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qmfAnalysis(input: Float32Array, buf: Float32Array, w: Cpx[][], nts: number): void {
///   const ns = 64 * nts;
///   for (let i = 0; i < ns; i++) buf[288 + i] = input[i] * 32768.0;
///   const a: Cpx[] = Array.from({ length: 64 }, () => [0, 0]);
///   for (let l = 0; l < 2 * nts; l++) {
///     anaFold(p, buf.subarray(32 * l, 32 * l + 320), a);
///     p.fft64.runBitrev(a);
///     anaPost(p, a, w[l]);
///   }
///   buf.copyWithin(0, ns, ns + 288);
/// }
/// ```
pub(super) fn qmf_analysis(
    input: &[f32],
    buf: &mut [f32],
    w: &mut [[Cpx; 32]; 32],
    nts: usize,
) {
    // What:     `plans()` borrows the process-wide plan struct as `&Plans`.
    // Why:      Every slot needs the windows, twiddles and transform plans from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const p = plans();
    // ```
    let p = plans();
    // What:     `ns` is the number of new samples in this call, `64 * nts` because each of the
    //           `2 * nts` slots advances the filter by 32 samples.
    // Why:      It is both the loop bound for scaling and the offset the shift copies from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ns = 64 * nts;
    // ```
    let ns = 64 * nts;
    // What:     `&mut buf[..288 + ns]` re-borrows `buf` as a mutable slice of exactly the 288 history
    //           samples plus `ns` new ones; `&mut` is a unique borrow, so no other reference to
    //           `buf` can exist while `buf_slice` is used.
    // Why:      The per-slot fold indexes a window of 320 samples over this region, and slicing to
    //           the exact length lets the compiler check bounds once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bufSlice = buf.subarray(0, 288 + ns);
    // ```
    let buf_slice = &mut buf[..288 + ns];
    // What:     `.iter_mut()` yields mutable references to the new-sample region `buf_slice[288..]`;
    //           `.zip(&input[..ns])` pairs each with a borrowed input sample;
    //           inside the loop `*b = s * 32768.0` writes the scaled sample through the reference.
    //           A `for` loop over `zip` is the TS `for (let i = 0; i < ns; i++)`.
    // Why:      The core decodes in +/-1 floats while the SBR standard's subband arithmetic works in
    //           the +/-32768 range, so each new sample is scaled once as it enters the history buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < ns; i++) bufSlice[288 + i] = input[i] * 32768.0;
    // ```
    for (b, &s) in buf_slice[288..].iter_mut().zip(&input[..ns]) {
        *b = s * 32768.0;
    }
    // What:     `a` is a 64-element array of complex numbers, zero-initialized by `[0f32; 2]`.
    //           It is the work buffer one slot's fold and Fourier transform write into.
    // Why:      Each slot overwrites all 64 entries before reading, so one reused array per call
    //           avoids allocating per slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const a: Cpx[] = Array.from({ length: 64 }, () => [0, 0]);
    // ```
    let mut a = [[0f32; 2]; 64];
    // What:     `.iter_mut().enumerate()` walks `w` (up to 32 slots) with an index `l`;
    //           `.take(2 * nts)` stops after this frame's slots.
    //           `slot` is `&mut [Cpx; 32]`, the 32 subband outputs of one slot.
    //           `&buf_slice[32 * l..32 * l + 320]` borrows the 320-sample window for slot `l`.
    // Why:      Each slot advances by 32 samples and looks back 320 samples, so consecutive slots
    //           overlap by 288 samples, which is why the history at the front of `buf` is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let l = 0; l < 2 * nts; l++) {
    //   anaFold(p, bufSlice.subarray(32 * l, 32 * l + 320), a);
    //   p.fft64.runBitrev(a);
    //   anaPost(p, a, w[l]);
    // }
    // ```
    for (l, slot) in w.iter_mut().enumerate().take(2 * nts) {
        // What:     `ana_fold` windows and folds the 320-sample segment into 64 complex values,
        //           written to `a` in the bit-reversed order the next call expects.
        // Why:      Folding turns the 640-tap filter into a 64-point transform.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // anaFold(p, bufSlice.subarray(32 * l, 32 * l + 320), a);
        // ```
        ana_fold(p, &buf_slice[32 * l..32 * l + 320], &mut a);
        // What:     `run_bitrev` runs the in-place 64-point inverse Fourier transform over `a`,
        //           taking its input in bit-reversed order, so no separate reorder pass is needed.
        // Why:      The transform is what the exponential definition turns into; `a` still holds `a`
        //           as `&mut` to pass it to the method.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // p.fft64.runBitrev(a);
        // ```
        p.fft64.run_bitrev(&mut a);
        // What:     `ana_post` multiplies the first 32 transform outputs by the post-twiddle and
        //           writes them into `slot`.
        // Why:      This applies the remaining phase factor and the gain 2 to give the subband values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // anaPost(p, a, slot);
        // ```
        ana_post(p, &a, slot);
    }
    // What:     `copy_within(ns..ns + 288, 0)` copies the 288 samples that will be the history of the
    //           next call to the front of the buffer; the source and destination may overlap and the
    //           copy is equivalent to `memmove`.
    // Why:      Each call advances the analysis filter by `ns` samples, so the last 288 of the old
    //           window must move to the front before the next call appends new samples at offset 288.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bufSlice.copyWithin(0, ns, ns + 288);
    // ```
    buf_slice.copy_within(ns..ns + 288, 0);
}

/// What:
///     `ana_post` applies the analysis post-twiddle to the first 32 Fourier outputs:
///     `out[k] = a[k] * 2*e^{-i*pi*k/128}` for `k` from 0 to 31.
///     It dispatches to the AVX kernel when the CPU has AVX,
///     and to the scalar oracle otherwise.
/// Why:
///     This is the last step of one analysis slot;
///     the dispatch keeps one call site while the fast path is chosen once per call.
///     A worked example:
///     `a[k]` is the Fourier output for band `k`;
///     multiplying by the factor with magnitude 2 doubles the amplitude,
///     and the angle `-pi*k/128` rotates band `k` by a phase that grows linearly with the band index,
///     compensating the half-sample offsets in the exponential.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anaPost(p: Plans, a: Cpx[], out: Cpx[]): void {
///   if (p.avx) return anaPostAvx(p, a, out);
///   return anaPostScalar(p, a, out);
/// }
/// ```
#[inline]
fn ana_post(
    p: &Plans,
    a: &[Cpx; 64],
    out: &mut [Cpx; 32],
) {
    // What:     `#[cfg(all(feature = "simd", target_arch = "x86_64"))]` compiles the whole `if`
    //           block only when SIMD is enabled and the target is x86-64.
    // Why:      The AVX twin and the `avx` field exist only on that target, so the branch proves to
    //           the compiler that the field is present there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // compiled only on x86-64 with SIMD
    // ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if p.avx {
        // What:     `unsafe { ... }` is a block that promises the caller checked the invariants the
        //           compiler cannot: here AVX is present (checked in `plans`), `a` has 64 entries,
        //           `out` 32 and `p.ana_post` 32 (built in `plans`).
        //           `x86_64::ana_post_avx` is the eight-lane twin; `return` ends `ana_post` here.
        // Why:      SIMD intrinsics are unsafe in Rust because loading lanes past the end would be
        //           memory corruption; the SAFETY comment records why these lengths are sufficient.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (p.avx) { anaPostAvx(p, a, out); return; }
        // ```
        // SAFETY: AVX detected in `plans()`; `a` holds 64 entries, `out` 32 and
        // `ana_post` 32 (built in `plans()`), the lengths `ana_post_avx` reads.
        unsafe { x86_64::ana_post_avx(p, a, out) };
        // What:     `return;` leaves the function after the AVX path finished.
        // Why:      The scalar path below must not run on top of the already-written output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     the scalar fallback writes the same 32 outputs with a plain loop.
    // Why:      It keeps the decoder correct on CPUs without AVX.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // anaPostScalar(p, a, out);
    // ```
    scalar::ana_post_scalar(p, a, out);
}

/// What:
///     `ana_fold` is the analysis front end for one slot:
///     it multiplies the 320-sample segment by the reversed window,
///     folds the product into 64 values by summing every 64th sample,
///     and multiplies each fold value by the pre-twiddle,
///     writing the 64 complex results into `a` in the Fourier transform's bit-reversed order.
///     It dispatches to the AVX kernel when the CPU has AVX.
/// Why:
///     The standard sums 640 windowed samples per band;
///     folding reduces that to 64 values and the
///     pre-twiddle lets one 64-point inverse Fourier transform compute all 32 bands at once.
///     A worked example:
///     with a 1 kHz tone,
///     all 32 bands would need 32 sums of 320 samples each;
///     after folding,
///     the single transform reuses the same 64 values for every band.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anaFold(p: Plans, seg: Float32Array, a: Cpx[]): void {
///   if (p.avx) { anaFoldAvx(p, seg, a); return; }
///   anaFoldScalar(p, seg, a);
/// }
/// ```
#[inline]
fn ana_fold(
    p: &Plans,
    seg: &[f32],
    a: &mut [Cpx; 64],
) {
    // What:     `&seg[..320]` re-borrows the segment as a 320-sample slice;
    //           the caller always passes exactly 320 samples, and this states the length the kernels
    //           and the scalar oracle rely on.
    // Why:      The fold reads all 320 positions, so fixing the length here makes the bounds visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segSlice = seg.subarray(0, 320);
    // ```
    let seg_slice = &seg[..320];
    // What:     on x86-64 SIMD builds with AVX present, call the AVX fold and return.
    // Why:      Same reasoning as `ana_post`: one dispatch, eight lanes of work per step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (p.avx) { anaFoldAvx(p, segSlice, a); return; }
    // ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if p.avx {
        // SAFETY: AVX detected in `plans()`; `seg_slice`, `ana_win` (320) and
        // `ana_pre` (64) are exactly the lengths `ana_fold_avx` reads.
        unsafe { x86_64::ana_fold_avx(p, seg_slice, a) };
        // What:     stop after the AVX path wrote all 64 outputs.
        // Why:      The scalar oracle would otherwise overwrite the result.
        return;
    }
    // What:     the scalar oracle handles every other CPU.
    // Why:      It is the definition the AVX twin is checked against.
    scalar::ana_fold_scalar(p, seg_slice, a);
}

/// What:
///     `split_slot` takes the bands of one synthesis slot and writes
///     the real parts into `xr[k] = Re X[k]` and the sign-alternated imaginary parts into
///     `xi[k] = (-1)^k * Im X[k]` for `k` below `slot.len()`;
///     entries of `xr` and `xi` beyond that are left untouched.
///     It dispatches to the AVX kernel when the CPU has AVX and the band count is a multiple of 8.
/// Why:
///     The synthesis matrixing is written as two real DCT-IV transforms:
///     one of the real parts and one of the imaginary parts with alternating signs.
///     This step prepares those two real inputs from the complex subbands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitSlot(p: Plans, slot: Cpx[], xr: Float32Array, xi: Float32Array): void {
///   const bands = Math.min(slot.length, 64);
///   if (p.avx && bands % 8 === 0) { splitSlotAvx(slot.subarray(0, bands), xr, xi); return; }
///   splitSlotScalar(slot.subarray(0, bands), xr, xi);
/// }
/// ```
#[inline]
fn split_slot(
    p: &Plans,
    slot: &[Cpx],
    xr: &mut [f32; 64],
    xi: &mut [f32; 64],
) {
    // What:     `slot.len().min(64)` clamps the count to 64, the size of the output arrays.
    // Why:      The caller may pass a 32-band slot for downsampled synthesis or a 64-band one;
    //           clamping keeps every index inside the fixed arrays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bands = Math.min(slot.length, 64);
    // ```
    let bands = slot.len().min(64);
    // What:     on x86-64 SIMD builds with AVX and a band count divisible by eight,
    //           `&slot[..bands]` passes exactly `bands` complex values to the AVX kernel.
    // Why:      The AVX kernel processes eight bands per step, so only a multiple of eight is safe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (p.avx && bands % 8 === 0) { splitSlotAvx(slot.subarray(0, bands), xr, xi); return; }
    // ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if p.avx && bands % 8 == 0 {
        // SAFETY: AVX detected in `plans()`; `bands <= 64` complex values are
        // read and `bands` floats written to each 64-float output.
        unsafe { x86_64::split_slot_avx(&slot[..bands], xr, xi) };
        // What:     stop after the AVX path wrote the outputs.
        // Why:      The scalar loop must not run over the same arrays.
        return;
    }
    // What:     `let _ = p;` consumes the unused `p` parameter on builds without the x86-64 kernel,
    //           so no unused-variable warning appears there.
    // Why:      The signature keeps `p` on every target for the dispatch above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void p;
    // ```
    let _ = p;
    // What:     the scalar oracle prepares the two real arrays for every band count.
    // Why:      It is the definition the AVX twin is checked against.
    scalar::split_slot_scalar(&slot[..bands], xr, xi);
}

/// What:
///     `dct_post` is the butterfly after the two 64-point DCT-IV transforms of the synthesis bank:
///     `v[i] = (s1[63-i] - s0[i]) / 64` and `v[127-i] = (s1[63-i] + s0[i]) / 64` for `i` from 0 to 63.
///     `s0` is the transform of the real parts and `s1` the transform of the sign-alternated imaginary parts.
///     It dispatches to the AVX kernel when the CPU has AVX.
/// Why:
///     Each of the 128 output values of one synthesis slot is either the sum or the difference of two
///     transform outputs,
///     with a factor 1/64 that turns the unscaled DCT-IV into the standard's matrix.
///     The 64 in the denominator comes from the synthesis matrix having 64 bands.
///     A worked example:
///     if `s0` and `s1` were both 64 at index 0 and zero elsewhere,
///     then `v[0] = (64 - 64)/64 = 0` and `v[127] = (64 + 64)/64 = 2`:
///     the two transform halves double up in the upper output and cancel in the lower one,
///     which is how the cosine halves join into a smooth filter bank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dctPost(p: Plans, s0: Float32Array, s1: Float32Array, v: Float32Array): void {
///   if (p.avx) { dctPostAvx(s0, s1, v); return; }
///   dctPostScalar(s0, s1, v);
/// }
/// ```
#[inline]
fn dct_post(
    p: &Plans,
    s0: &[f32; 64],
    s1: &[f32; 64],
    v: &mut [f32; 128],
) {
    // What:     on x86-64 SIMD builds with AVX, run the eight-lane butterfly and return.
    // Why:      The butterfly is 128 multiplies per slot, and the AVX twin does eight at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (p.avx) { dctPostAvx(s0, s1, v); return; }
    // ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if p.avx {
        // SAFETY: AVX detected in `plans()`; fixed-size arrays.
        unsafe { x86_64::dct_post_avx(s0, s1, v) };
        // What:     stop once the AVX butterfly filled `v`.
        // Why:      The scalar loop would otherwise run again on the same output.
        return;
    }
    // What:     consume `p` on targets without the AVX twin so the parameter is not reported unused.
    // Why:      The signature is shared across targets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void p;
    // ```
    let _ = p;
    // What:     the scalar butterfly writes all 128 outputs.
    // Why:      It is the oracle the AVX twin is checked against.
    scalar::dct_post_scalar(s0, s1, v);
}

/// What:
///     `qmf_synthesis` runs the 64-band (or downsampled 32-band) synthesis bank over `2 * nts` slots.
///     `out` receives the time samples (`2 * nts * bands` of them);
///     `xs` holds one array of 64 complex subbands per slot (the upper 32 are ignored when `ds` is set);
///     `v` is the synthesis FIFO state holding the last ten slots' matrix outputs;
///     `ds` selects the downsampled bank,
///     which keeps every other sample and uses the decimated window.
/// What it does to the sound:
///     Each subband value is one frequency band's complex amplitude for one slot.
///     The bank applies the inverse of the analysis transform:
///     it maps 64 bands back to 128 time values per slot,
///     multiplies by the window and sums the ten overlapping slots,
///     then divides by the analysis gain 32768.
///     With all 64 bands present this turns a 22050 Hz core into 44100 Hz
///     samples (the top 32 bands carry the reconstructed high band);
///     with the upper 32 bands empty and `ds` set it reconstructs the same sound at the core rate.
/// Why:
///     This is the last step of SBR decoding:
///     everything the decoder rebuilt in the subband domain becomes audible samples here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qmfSynthesis(out: Float32Array, xs: Cpx[][], v: QmfSynthState, nts: number, ds: boolean): void {
///   const bands = ds ? 32 : 64;
///   const vlen = 2 * bands;
///   const win = ds ? p.dsWin : QMF_WINDOW;
///   for (let l = 0; l < 2 * nts; l++) {
///     /* wrap the FIFO when its offset gets low, then make room for one slot */
///     splitSlot(p, xs[l].subarray(0, bands), xr, xi);
///     p.dct64.dct4(xr, s0, scratch);
///     p.dct64.dct4(xi, s1, scratch);
///     dctPost(p, s0, s1, v64);
///     /* store v64 (or its even samples when ds) into the FIFO slot */
///     qmfWindow(p, out.subarray(l * bands, (l + 1) * bands), v.buf.subarray(off, off + span), win);
///   }
/// }
/// ```
pub(super) fn qmf_synthesis(
    out: &mut [f32],
    xs: &[[Cpx; 64]],
    v: &mut QmfSynthState,
    nts: usize,
    ds: bool,
) {
    // What:     borrow the shared plan struct.
    // Why:      The synthesis needs the DCT-IV plan, the window and the AVX flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const p = plans();
    // ```
    let p = plans();
    // What:     `bands` is 32 for the downsampled bank and 64 otherwise; `vlen = 2 * bands` is the
    //           number of matrix values one slot contributes to the FIFO (128 or 64).
    // Why:      Both the FIFO layout and the window length follow from these two numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bands = ds ? 32 : 64;
    // const vlen = 2 * bands;
    // ```
    let bands = if ds { 32 } else { 64 };
    let vlen = 2 * bands;
    // What:     `span` is the 10 slots of history the window sums over (`10 * vlen`).
    // Why:      The synthesis window `c` spans ten slots, so the FIFO must keep at least that many.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const span = 10 * vlen;
    // ```
    let span = 10 * vlen;
    // What:     `win` borrows either the decimated window (`p.ds_win`) or the full 640-entry
    //           `QMF_WINDOW`; the two branches must have the same `&[f32]` slice type.
    // Why:      The downsampled bank reads every other prototype weight, which is exactly `ds_win`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const win: Float32Array = ds ? p.dsWin : QMF_WINDOW;
    // ```
    let win: &[f32] = if ds { &p.ds_win } else { &QMF_WINDOW };
    // What:     `(xr, xi)` are two 64-float arrays the per-slot split writes into;
    //           `(s0, s1)` two 64-float arrays the two DCT-IVs write into;
    //           `v64` a 128-float array the butterfly writes into;
    //           `scratch` a 32-complex workspace the DCT-IV plan requires.
    //           Destructuring `let (mut xr, mut xi) = ([0f32; 64], [0f32; 64]);` declares two
    //           mutable locals at once; all five are reused across slots so no allocation happens
    //           per slot.
    // Why:      A frame has up to 32 slots and the arrays are identical in size each time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const xr = new Float32Array(64), xi = new Float32Array(64);
    // const s0 = new Float32Array(64), s1 = new Float32Array(64);
    // const v64 = new Float32Array(128);
    // const scratch: Cpx[] = Array.from({ length: 32 }, () => [0, 0]);
    // ```
    let (mut xr, mut xi) = ([0f32; 64], [0f32; 64]);
    let (mut s0, mut s1) = ([0f32; 64], [0f32; 64]);
    let mut v64 = [0f32; 128];
    let mut scratch = [[0f32; 2]; 32];
    // What:     walk this frame's slots with their index `l`, via `iter().enumerate().take(2 * nts)`.
    // Why:      Each slot is written into the FIFO and produces `bands` output samples at offset
    //           `l * bands`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let l = 0; l < 2 * nts; l++) {
    // ```
    for (l, slot) in xs.iter().enumerate().take(2 * nts) {
        // What:     `if v.off < vlen` tests whether the FIFO offset is too low to subtract a slot;
        //           when true, the newest `span - vlen` samples are copied to the far end of the
        //           buffer with `copy_within`, and `v.off` jumps to `len - keep`.
        // Why:      The FIFO shrinks by `vlen` per slot; moving the live span to the end gives room
        //           for many more slots without shifting every slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (v.off < vlen) {
        //   const keep = span - vlen, len = v.buf.length;
        //   v.buf.copyWithin(len - keep, v.off, v.off + keep);
        //   v.off = len - keep;
        // }
        // ```
        if v.off < vlen {
            // What:     `keep` is the number of samples of the live span that remain after making
            //           room for one more slot; `len` is the buffer length.
            // Why:      The copy source is `v.off..v.off + keep` and the destination ends exactly at
            //           the buffer's end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const keep = span - vlen;
            // const len = v.buf.length;
            // ```
            let keep = span - vlen;
            let len = v.buf.len();
            // What:     `.copy_within(v.off..v.off + keep, len - keep)` moves the live samples to the
            //           end of the buffer; `v.off = len - keep` records the new start.
            // Why:      This is the wrap step of the FIFO; it happens once every few dozen slots.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // v.buf.copyWithin(len - keep, v.off, v.off + keep);
            // v.off = len - keep;
            // ```
            v.buf.copy_within(v.off..v.off + keep, len - keep);
            v.off = len - keep;
        }
        // What:     `v.off -= vlen` moves the FIFO start back by one slot so the new slot can be
        //           written before the old ones; `off` copies the value for later indexing.
        // Why:      The window reads the newest slot first, so the write position precedes the old
        //           span.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // v.off -= vlen;
        // const off = v.off;
        // ```
        v.off -= vlen;
        let off = v.off;
        // What:     `split_slot` separates the first `bands` subbands of this slot into real and
        //           sign-alternated imaginary arrays `xr` and `xi`.
        // Why:      The two DCT-IV transforms need real input arrays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // splitSlot(p, slot.subarray(0, bands), xr, xi);
        // ```
        split_slot(p, &slot[..bands], &mut xr, &mut xi);
        // What:     `p.dct64.dct4(&xr, &mut s0, &mut scratch)` runs a 64-point DCT-IV of the real
        //           parts into `s0`, using `scratch` as workspace; the second call does the same for
        //           `xi` into `s1`.
        // Why:      The synthesis matrix is two DCT-IVs plus the butterfly, which is why this costs
        //           two transforms instead of a dense 64-by-128 matrix multiply.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // p.dct64.dct4(xr, s0, scratch);
        // p.dct64.dct4(xi, s1, scratch);
        // ```
        p.dct64.dct4(&xr, &mut s0, &mut scratch);
        p.dct64.dct4(&xi, &mut s1, &mut scratch);
        // What:     `dct_post` combines `s0` and `s1` into the 128 matrix values `v64`.
        // Why:      This is the standard's butterfly joining the two transform halves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // dctPost(p, s0, s1, v64);
        // ```
        dct_post(p, &s0, &s1, &mut v64);
        // What:     `&mut v.buf[off..off + vlen]` borrows the FIFO range for this slot as `dst`.
        // Why:      The slot's matrix values are written at the front of the live span.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dst = v.buf.subarray(off, off + vlen);
        // ```
        let dst = &mut v.buf[off..off + vlen];
        // What:     in the downsampled bank, copy every other value of `v64` into `dst`
        //           (`*d = v64[2 * n]`); otherwise copy all 128 values with `copy_from_slice`.
        // Why:      The downsampled bank keeps half the matrix outputs because it outputs at the
        //           core rate; the full bank keeps all of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ds) { for (let n = 0; n < dst.length; n++) dst[n] = v64[2 * n]; }
        // else dst.set(v64);
        // ```
        if ds {
            for (n, d) in dst.iter_mut().enumerate() {
                *d = v64[2 * n];
            }
        } else {
            dst.copy_from_slice(&v64);
        }
        // What:     `qmf_window` multiplies the newest ten blocks of the FIFO by their window
        //           weights and sums them into `out[l * bands..(l + 1) * bands]`; the `&win[..10 * bands]`
        //           slice passes the first ten blocks' weights.
        // Why:      The window overlaps ten consecutive slots, smoothing the transition between them
        //           so the output has no clicks at slot boundaries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // qmfWindow(p, out.subarray(l * bands, (l + 1) * bands), v.buf.subarray(off, off + span), win.subarray(0, 10 * bands));
        // ```
        qmf_window(
            p,
            &mut out[l * bands..(l + 1) * bands],
            &v.buf[off..off + span],
            &win[..10 * bands],
        );
    }
}

/// What:
///     `qmf_window` is the synthesis window step:
///     `o[j] = (sum over i of va_i[j]*wa_i[j] + vb_i[j]*wb_i[j]) / 32768`
///     summed in that order over the five block pairs of `vb`,
///     where `o` has `bands` entries, `vb` has `20 * bands` and `win` has `10 * bands`.
///     It dispatches to the AVX, SSE or NEON kernel when the CPU has one and `bands` is a multiple of
///     eight, and to the scalar oracle otherwise.
/// Why:
///     This is where the ten overlapping slots are blended by the prototype window and where the
///     +/-32768 internal scale becomes the +/-1.0 float the player plays.
///     A worked example: at a slot boundary the oldest slot's weight has decayed to nearly zero while
///     the newest is near its peak, so a constant tone passes through at constant amplitude and the
///     10-slot overlap prevents a step at every 32-sample slot edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qmfWindow(p: Plans, o: Float32Array, vb: Float32Array, win: Float32Array): void {
///   const bands = o.length;
///   const vbSlice = vb.subarray(0, 20 * bands), winSlice = win.subarray(0, 10 * bands);
///   if (bands % 8 === 0) {
///     if (onX86 && p.avx) return qmfWindowAvx(o, vbSlice, winSlice);
///     if (onX86) return qmfWindowSse(o, vbSlice, winSlice);
///     if (onArm) return qmfWindowNeon(o, vbSlice, winSlice);
///   }
///   qmfWindowScalar(o, vbSlice, winSlice);
/// }
/// ```
#[inline]
fn qmf_window(
    p: &Plans,
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    // What:     `bands` is the number of output samples per slot, taken from `o.len()`;
    //           `vb_slice` and `win_slice` re-borrow exactly `20 * bands` and `10 * bands` entries.
    // Why:      The safety contracts of the SIMD kernels name those exact lengths, and re-bounding
    //           here makes them true at the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bands = o.length;
    // const vbSlice = vb.subarray(0, 20 * bands), winSlice = win.subarray(0, 10 * bands);
    // ```
    let bands = o.len();
    let (vb_slice, win_slice) = (&vb[..20 * bands], &win[..10 * bands]);
    // What:     the comment explains why there are SIMD twins at all:
    //           the scalar loop adds ten terms into `o[j]` one at a time, reloading and storing the
    //           column each time; the twins keep eight columns in registers across all ten terms,
    //           with the same products and the same add order per column, so the bits match.
    //           `crate::prof::count(Kernel::QmfWindow, true, bands)` records that the vectorized
    //           kernel handled `bands` columns, for the profiling feature.
    // Why:      The dispatch order picks the widest available kernel that can run on this CPU.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // same per-column multiply/add order as the scalar loop, eight columns at once
    // profCount(Kernel.QmfWindow, true, bands);
    // ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if bands % 8 == 0 && p.avx {
        crate::prof::count(crate::prof::Kernel::QmfWindow, true, bands);
        // SAFETY: AVX detected in `plans()`; bounds as for the SSE twin below.
        unsafe { x86_64::qmf_window_avx(o, vb_slice, win_slice) };
        // What:     stop after the AVX kernel filled `o`.
        // Why:      The slower paths below must not run on the same output.
        return;
    }
    // What:     on x86-64 without AVX, SSE is always available on that architecture, so the SSE
    //           twin runs when the band count is a multiple of eight.
    // Why:      SSE is baseline on x86-64 and handles four lanes at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bands % 8 === 0) return qmfWindowSse(o, vbSlice, winSlice);
    // ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if bands % 8 == 0 {
        crate::prof::count(crate::prof::Kernel::QmfWindow, true, bands);
        // SAFETY: SSE is baseline on x86-64; `vb_slice`/`win_slice` are
        // re-bounded above to the 20·bands / 10·bands that `qmf_window_sse`
        // reads.
        unsafe { x86_64::qmf_window_sse(o, vb_slice, win_slice) };
        // What:     stop after the SSE kernel wrote `o`.
        // Why:      The scalar path must not overwrite it.
        return;
    }
    // What:     on AArch64, NEON is baseline, so the NEON twin runs for multiples of eight.
    // Why:      It is the architecture's only SIMD path here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bands % 8 === 0) return qmfWindowNeon(o, vbSlice, winSlice);
    // ```
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if bands % 8 == 0 {
        crate::prof::count(crate::prof::Kernel::QmfWindow, true, bands);
        // SAFETY: NEON is baseline on aarch64; bounds as above.
        unsafe { aarch64::qmf_window_neon(o, vb_slice, win_slice) };
        // What:     stop after the NEON kernel filled `o`.
        // Why:      The scalar path must not run on the same output.
        return;
    }
    // What:     `let _ = p;` marks `p` used on targets where no SIMD branch exists.
    // Why:      Only the x86-64 branches consult `p.avx`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void p;
    // ```
    let _ = p;
    // What:     `prof::count(..., false, bands)` records the scalar fallback with `false`.
    // Why:      The profiler can then show how much of the work ran vectorized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // profCount(Kernel.QmfWindow, false, bands);
    // ```
    crate::prof::count(crate::prof::Kernel::QmfWindow, false, bands);
    // What:     the scalar oracle computes the window sum with plain loops.
    // Why:      It is the definition the SIMD twins are tested against.
    scalar::qmf_window_scalar(o, vb_slice, win_slice);
}

/// What:
///     `QmfSynthState` is the synthesis filter's history:
///     a circular FIFO of matrix values `buf` and the index `off` where the current live span begins.
///     One slot contributes `2 * bands` values (128 or 64),
///     so the buffer holds enough for the ten
///     slots the window reads plus room for 32 more slots before a wrap copy is needed.
///     `#[derive(Clone)]` writes the code that copies the struct and its buffer.
/// Why:
///     The synthesis window sums across ten consecutive slots,
///     so the filter must remember the previous nine slots' values between calls;
///     the FIFO lets the newest slot be written before
///     the old ones and shifts only when the buffer ceiling is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QmfSynthState = { buf: Float32Array; off: number };
/// ```
#[derive(Clone)]
pub(super) struct QmfSynthState {
    /// What:
    ///     `buf: Vec<f32>` is the owned growable float buffer holding the matrix values;
    ///     `Vec<f32>` (siblings `&[f32]` and `[f32; N]`) is used because its length is decided at
    ///     construction and the struct owns it for the whole stream,
    ///     while a borrowed slice would need a lifetime and a fixed array could not be sized from runtime values.
    /// Why:
    ///     The filter writes into this buffer every slot,
    ///     so it must be owned and mutable.
    buf: Vec<f32>,
    /// What:
    ///     `off: usize` is the index of the first live value in `buf`.
    ///     `usize` (siblings `u32`,
    ///     `u64`,
    ///     `i64`) is the type every `Vec` index and slice offset uses,
    ///     so it needs no casts;
    ///     it appears as a big negative number on the wrap step,
    ///     so an unsigned type is required and `u32` would not be the native index width.
    /// Why:
    ///     Slots are written at the front of the live span and the span moves down by one slot each time,
    ///     so the state keeps this moving start index instead of shifting the data.
    off: usize,
}

/// What:
///     `QmfSynthState::new` creates a fresh synthesis history with a large enough buffer.
///     The buffer length is `1280 + 32 * 128`:
///     1280 floats is the ten 128-value slots the 64-band window spans,
///     and `32 * 128` gives room for 32 more slots before the wrap copy.
///     The starting `off` is `len - 1280`,
///     so the first slots fill the tail of the buffer and the first wrap happens only after the extra room is used up.
/// Why:
///     Every stream and every channel needs its own history,
///     and starting with a zeroed buffer means
///     the first ten slots blend in from silence instead of from stale samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newQmfSynthState(): QmfSynthState {
///   const len = 1280 + 32 * 128;
///   return { buf: new Float32Array(len), off: len - 1280 };
/// }
/// ```
impl QmfSynthState {
    /// What:
    ///     `new` builds the state;
    ///     constructors in this codebase are named `new` by convention and return `Self`,
    ///     the type being constructed.
    /// Why:
    ///     A decoder allocates this once per channel,
    ///     and the fields stay private to the module.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new(): QmfSynthState
    /// ```
    pub(super) fn new() -> Self {
        // What:     `len` is the buffer size, ten full slots plus 32 spare slots.
        // Why:      The spare slots make the wrap copy rare while still bounded in memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const len = 1280 + 32 * 128;
        // ```
        let len = 1280 + 32 * 128;
        // What:     `Self { buf: vec![0.0; len], off: len - 1280 }` allocates the zeroed buffer and
        //           starts the live span at its far end. `vec![0.0; len]` makes a `Vec<f32>` of `len`
        //           zeros, a `Vec` construction macro.
        // Why:      The downsampled bank needs only half the slot width, but the same buffer size
        //           works for both variants, so one constructor covers them both.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { buf: new Float32Array(len), off: len - 1280 };
        // ```
        return Self {
            buf: vec![0.0; len],
            off: len - 1280,
        };
    }
}

/// What:
///     `tests` is the sidecar test module `qmf_tests.rs` beside this file.
///     It checks each SIMD twin against its scalar oracle and the fast banks against the direct
///     definitions from the standard.
/// Why:
///     The tests stay out of this module so the filterbank code reads without test fixtures,
///     and the sidecar rule of the repository requires them in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './qmf_tests.ts'; // only in the test runner
/// ```
#[cfg(test)]
#[path = "qmf_tests.rs"]
mod tests;
