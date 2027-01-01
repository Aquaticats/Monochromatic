//! What:
//!     The synthesis paths that only some AAC profiles use,
//!     kept beside the GA filterbank in `synth.rs`:
//!     ER AAC-LD with its optional low-overlap window,
//!     ER AAC-ELD with its four-frame low-delay window,
//!     and long-term prediction (LTP),
//!     which predicts a frame's time signal from an earlier pitch period
//!     and transforms that prediction into the coefficient domain so the decoder can add it to the residual.
//! Why:
//!     These functions share the window tables and the overlap window of the GA filterbank,
//!     but their formulas are larger than the GA path and are used by different audio object types.
//!     Splitting them keeps every source file within the repository's line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function imdctAndWindowLd(...): void;
//! export function imdctAndWindowEld(...): void;
//! export function ltpAnalysis(...): Float32Array;
//! export function ltpUpdate(...): void;
//! ```

// What:
//     `fmul_window` is the overlap helper re-exported by `synth.rs`;
//     `dsp` is the transform module with `imdct_half` and `mdct_fast`;
//     `WindowSequence` is the enum of the four window sequence names.
// Why:
//     The LD and ELD paths overlap through `fmul_window`, call the inverse and forward transforms,
//     and switch on the sequence name for LTP windowing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fmulWindow } from './synth_window_overlap.ts';
// import { imdctHalf, mdctFast } from './dsp.ts';
// import { WindowSequence } from './ics.ts';
// ```
/// What:
///     `fmul_window` is the overlap window helper re-exported by the parent `synth` module.
///     It fades a previous frame's half out while fading this frame's half in.
/// Why:
///     The ER AAC-LD long-window path and the irregular transitions call it to overlap two halves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fmulWindow } from './synth.ts';
/// ```
use super::fmul_window;
/// What:
///     `OUT_NORM` is the 1/32768 output scale,
///     `SynthIn` bundles one frame's synthesis inputs,
///     and `Windows` holds the four window tables.
/// Why:
///     The LD and LTP functions need the output scale,
///     the input record and the window selectors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OUT_NORM, SynthIn, Windows } from './synth.ts';
/// ```
use super::{
    OUT_NORM,
    SynthIn,
    Windows,
};
/// What:
///     `dsp` is the package's numerical module with `imdct_half` and `mdct_fast`.
/// Why:
///     The LD and ELD paths inverse-transform coefficients and LTP analysis forward-transforms time samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as dsp from './dsp.ts';
/// ```
use crate::dsp;
/// What:
///     `WindowSequence` is the enum of the four AAC window sequence names.
/// Why:
///     LTP windowing selects long or short regions according to the frame's sequence name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WindowSequence } from './ics.ts';
/// ```
use crate::ics::WindowSequence;

/// What:
///     `imdct_and_window_ld` runs ER AAC-LD synthesis for a frame of `n` samples (512 or 480;
///     long windows only):
///     it fills `buf` with the inverse transform of `coeffs`,
///     overlaps it with the saved half of the previous frame into `out`,
///     and stores the new overlap half in `saved`.
///     When `prev_low_overlap` is `true`,
///     the previous frame used the low-overlap window of length `lo`
///     (128 or 120),
///     so the first `flat = (n - lo) / 2` samples (192 or 180) pass through unchanged,
///     the middle `lo` samples get a short fade through `short_sine_lo`,
///     and the last `(n - flat - lo)` samples come straight from this frame's transform.
///     Otherwise both halves fade through the full long window `long_sine`,
///     like a long AAC frame.
///     `prev_low_overlap` is controlled by the frame's KBD flag in the decoder.
/// Why:
///     ER AAC-LD (low delay) uses a shorter frame (512 instead of 1024 samples) to cut algorithmic delay,
///     and a low-overlap window shortens the fade for streams that request it.
///     The two branches keep the saved-half bookkeeping identical to the GA filterbank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdctAndWindowLd(
///   longSine: Float32Array, shortSineLo: Float32Array, n: number, coeffs: Float32Array,
///   prevLowOverlap: boolean, buf: Float32Array, saved: Float32Array, out: Float32Array,
/// ): void;
/// ```
#[allow(
    clippy::too_many_arguments,
    reason = "the two windows, the frame and the three state buffers are all distinct borrows of the decoder"
)]
pub fn imdct_and_window_ld(
    long_sine: &[f32],
    short_sine_lo: &[f32],
    n: usize,
    coeffs: &[f32],
    prev_low_overlap: bool,
    buf: &mut [f32],
    saved: &mut [f32],
    out: &mut [f32],
) {
    // What:
    //     `dsp::imdct_half(&coeffs[..n], &mut buf[..n], OUT_NORM)` transforms the first `n` spectral coefficients
    //     into the middle `n` time samples of a 2n-sample inverse transform, scaled to float range [-1, 1].
    // Why:
    //     Every AAC filterbank starts from the middle `n` samples of the inverse transform;
    //     the window and overlap-add use them to rebuild the waveform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // imdctHalf(coeffs.subarray(0, n), buf.subarray(0, n), OUT_NORM);
    // ```
    dsp::imdct_half(&coeffs[..n], &mut buf[..n], OUT_NORM);
    // What:
    //     `if prev_low_overlap` selects the low-overlap transition:
    //     `lo = short_sine_lo.len()` is the short window length (128, or 120 at 480),
    //     `flat = (n - lo) / 2` the flat part on each side (192 or 180).
    //     `out[..flat]` copies `saved[..flat]` unchanged;
    //     `fmul_window(&mut out[flat..], &saved[flat..], buf, short_sine_lo, lo / 2)` overlaps
    //     the fading `lo / 2` samples of the saved tail with the first `lo / 2` samples of `buf`;
    //     and `out[flat + lo..n]` receives the flat part of `buf` from `lo / 2` onward.
    //     Otherwise `fmul_window(out, saved, buf, long_sine, n / 2)` windows the whole frame with the long window.
    // Why:
    //     The low-overlap window turns the fade into a short 128-sample slope surrounded by flat copies,
    //     which costs fewer delayed samples across the frame boundary than a full-window fade.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (prevLowOverlap) {
    //   const lo = shortSineLo.length;
    //   const flat = (n - lo) / 2;
    //   out.set(saved.subarray(0, flat), 0);
    //   fmulWindow(out.subarray(flat), saved.subarray(flat), buf, shortSineLo, lo / 2);
    //   out.set(buf.subarray(lo / 2, lo / 2 + (n - flat - lo)), flat + lo);
    // } else {
    //   fmulWindow(out, saved, buf, longSine, n / 2);
    // }
    // ```
    if prev_low_overlap {
        let lo = short_sine_lo.len(); // 128 (or 120 at 480)
        let flat = (n - lo) / 2; // 192 / 180
        out[..flat].copy_from_slice(&saved[..flat]);
        fmul_window(&mut out[flat..], &saved[flat..], buf, short_sine_lo, lo / 2);
        out[flat + lo..n].copy_from_slice(&buf[lo / 2..lo / 2 + (n - flat - lo)]);
    } else {
        fmul_window(out, saved, buf, long_sine, n / 2);
    }
    // What:
    //     `saved[..n / 2].copy_from_slice(&buf[n / 2..n])` stores the second half of this frame's transform
    //     as the next frame's overlap state.
    // Why:
    //     The next frame's windowed first half must overlap with the unwindowed second half of this transform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // saved.set(buf.subarray(n / 2, n), 0);
    // ```
    saved[..n / 2].copy_from_slice(&buf[n / 2..n]);
}

/// What:
///     `imdct_and_window_eld` runs ER AAC-ELD synthesis for a frame of `n` samples (512 or 480):
///     it first reorders the spectral coefficients in place (swapping each mirror pair and flipping signs),
///     then inverse-transforms them into `buf`,
///     flips the sign of every second time sample,
///     applies the low-delay window of length `4n` across this frame and the three frames kept in `saved` (`3n` samples),
///     and shifts the history so the newest frame is at `saved[..n]`.
///     The window is 4n long,
///     so each output sample is a weighted sum of four samples spaced n apart:
///     for `n = 512` the 2048-sample window averages the current frame with the previous three frames,
///     spreading any change over four frames (about 46 ms at 44.1 kHz) instead of two.
/// Why:
///     ELD trades a longer overlap for a low algorithmic delay:
///     the center of the window is shifted toward the start so sound starts sooner while the aliasing still cancels.
///     The coefficient shuffle and the even-sample sign flip are the standard's way to express the
///     low-delay transform with the same core inverse transform the other profiles use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdctAndWindowEld(
///   window: Float32Array, n: number, coeffs: Float32Array,
///   buf: Float32Array, saved: Float32Array, out: Float32Array,
/// ): void;
/// ```
pub fn imdct_and_window_eld(
    window: &[f32],
    n: usize,
    coeffs: &mut [f32],
    buf: &mut [f32],
    saved: &mut [f32],
    out: &mut [f32],
) {
    // What:
    //     `n2 = n / 2`, `n4 = n / 4`, and `index` starts at zero.
    //     The loop runs while `index < n2` in steps of two and swaps two pairs per iteration:
    //     `first = coeffs[index]` is saved, `coeffs[index] = -coeffs[n - 1 - index]`,
    //     `coeffs[n - 1 - index] = first`;
    //     `second = -coeffs[index + 1]`, `coeffs[index + 1] = coeffs[n - 2 - index]`,
    //     `coeffs[n - 2 - index] = second`.
    // Why:
    //     The ELD filterbank's input is the spectrum with mirror groups reversed and signs alternating;
    //     doing it in place saves an array allocation of n floats per frame.
    // Gotcha:
    //     The second swap reads `coeffs[index + 1]` after the first swap wrote only indices `index` and `n - 1 - index`,
    //     which are distinct for frame length 512 or 480.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // while (index < n2) {
    //   const first = coeffs[index];
    //   coeffs[index] = -coeffs[n - 1 - index];
    //   coeffs[n - 1 - index] = first;
    //   const second = -coeffs[index + 1];
    //   coeffs[index + 1] = coeffs[n - 2 - index];
    //   coeffs[n - 2 - index] = second;
    //   index += 2;
    // }
    // ```
    let n2 = n / 2;
    let n4 = n / 4;
    let mut index = 0;
    while index < n2 {
        let first = coeffs[index];
        coeffs[index] = -coeffs[n - 1 - index];
        coeffs[n - 1 - index] = first;
        let second = -coeffs[index + 1];
        coeffs[index + 1] = coeffs[n - 2 - index];
        coeffs[n - 2 - index] = second;
        index += 2;
    }
    // What:
    //     `dsp::imdct_half(&coeffs[..n], &mut buf[..n], OUT_NORM)` transforms the shuffled spectrum
    //     into the middle n time samples.
    // Why:
    //     The ELD window needs this frame's time samples alongside the three saved frames.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // imdctHalf(coeffs.subarray(0, n), buf.subarray(0, n), OUT_NORM);
    // ```
    dsp::imdct_half(&coeffs[..n], &mut buf[..n], OUT_NORM);
    // What:
    //     `for v in buf[..n].iter_mut().step_by(2) { *v = -*v; }` flips the sign of every even-indexed sample.
    //     `iter_mut` borrows each element mutably in turn and `step_by(2)` visits indices 0, 2, 4, ...;
    //     `*v = -*v` changes the float behind the borrow.
    // Why:
    //     The ELD transform folds the alternating sign into the time domain after the inverse transform
    //     (the float reference's `(USE_FIXED + 1)` factor is 1).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < n; i += 2) buf[i] = -buf[i];
    // ```
    // Even outputs change sign (the float reference's (USE_FIXED + 1) factor is 1).
    for v in buf[..n].iter_mut().step_by(2) {
        *v = -*v;
    }
    // What:
    //     The first loop fills `out[0..n4]` for `i` in `n4..n2` from four windowed terms:
    //     `buf[n2 - 1 - i]` with `window[i - n4]`,
    //     `saved[i + n2]` with `window[i + n - n4]`,
    //     `-saved[n + n2 - 1 - i]` with `window[i + 2 * n - n4]`,
    //     and `-saved[2 * n + n2 + i]` with `window[i + 3 * n - n4]`.
    //     The second loop fills `out[n4..n2 + n4]` for `i` in `0..n2` from four different window positions,
    //     and the third fills `out[n2 + n4..n]` for `i` in `0..n4` from three terms.
    //     Each `window[...]` offset is one quarter-turn of the 4n window;
    //     for `n = 512` the four terms sit at window points 128, 640, 1152 and 1664 apart from an offset.
    // Why:
    //     A 4n-sample window spans four frames; each output sample multiplies one current sample by one four-frame
    //     weighting curve. The three loops split the n outputs into the three window regions
    //     (the rising quarter, the middle half with both outer wings, and the falling quarter).
    // Gotcha:
    //     The alternating minus signs are part of the standard's ELD folding, not a correction of the data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = n4; i < n2; i++) {
    //   out[i - n4] = buf[n2 - 1 - i] * window[i - n4]
    //     + saved[i + n2] * window[i + n - n4]
    //     - saved[n + n2 - 1 - i] * window[i + 2 * n - n4]
    //     - saved[2 * n + n2 + i] * window[i + 3 * n - n4];
    // }
    // for (let i = 0; i < n2; i++) {
    //   out[n4 + i] = buf[i] * window[i + n2 - n4]
    //     - saved[n - 1 - i] * window[i + n2 + n - n4]
    //     - saved[n + i] * window[i + n2 + 2 * n - n4]
    //     + saved[2 * n + n - 1 - i] * window[i + n2 + 3 * n - n4];
    // }
    // for (let i = 0; i < n4; i++) {
    //   out[n2 + n4 + i] = buf[i + n2] * window[i + n - n4]
    //     - saved[n2 - 1 - i] * window[i + 2 * n - n4]
    //     - saved[n + n2 + i] * window[i + 3 * n - n4];
    // }
    // ```
    for i in n4..n2 {
        out[i - n4] = buf[n2 - 1 - i] * window[i - n4]
            + saved[i + n2] * window[i + n - n4]
            + -saved[n + n2 - 1 - i] * window[i + 2 * n - n4]
            + -saved[2 * n + n2 + i] * window[i + 3 * n - n4];
    }
    for i in 0..n2 {
        out[n4 + i] = buf[i] * window[i + n2 - n4]
            + -saved[n - 1 - i] * window[i + n2 + n - n4]
            + -saved[n + i] * window[i + n2 + 2 * n - n4]
            + saved[2 * n + n - 1 - i] * window[i + n2 + 3 * n - n4];
    }
    for i in 0..n4 {
        out[n2 + n4 + i] = buf[i + n2] * window[i + n - n4]
            + -saved[n2 - 1 - i] * window[i + 2 * n - n4]
            + -saved[n + n2 + i] * window[i + 3 * n - n4];
    }
    // What:
    //     `saved.copy_within(0..2 * n, n)` shifts two frames up by n inside the same buffer,
    //     then `saved[..n].copy_from_slice(&buf[..n])` writes this frame at the front.
    //     `copy_within` is the in-place overlapping copy that `slice.copy` cannot do across overlapping ranges.
    // Why:
    //     The next frame's ELD window reads four frames (current plus the three kept here);
    //     shifting drops the oldest frame and keeps the newest three.
    // Gotcha:
    //     `copy_within(0..2 * n, n)` copies 2n elements to index n, so the destination overlaps the source
    //     from index n to 2n; Rust's `copy_within` handles the overlap by copying in the right direction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // saved.copyWithin(n, 0, 2 * n);
    // saved.set(buf.subarray(0, n), 0);
    // ```
    saved.copy_within(0..2 * n, n);
    saved[..n].copy_from_slice(&buf[..n]);
}

/// What:
///     `scale_ltp_coefficient(value: &f32) -> f32` multiplies one MDCT coefficient by `32768.0`
///     and returns the result as `f32`.
///     `&f32` is a borrowed 32-bit float,
///     the type `Iterator::map` passes from `.iter()` on a `Vec<f32>`;
///     its sibling `f32` by value would not match the iterator's item type without a dereference closure.
/// Why:
///     `ltp_analysis` passes this function by path to `.map(scale_ltp_coefficient)`,
///     which scales every coefficient with no capturing closure and no extra pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scaleLtpCoefficient = (value: number): number => value * 32768.0;
/// ```
fn scale_ltp_coefficient(value: &f32) -> f32 {
    // What:
    //     `return *value * 32768.0;` dereferences the borrowed coefficient and multiplies it by the scale factor.
    // Why:
    //     The synthesis path divides by 32768, so the prediction path multiplies by the same constant
    //     to return to the coefficient domain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value * 32768.0;
    // ```
    return *value * 32768.0;
}

/// What:
///     `ltp_analysis(w, s, input)` turns the long-term prediction's predicted time signal into
///     an array of 1024 spectral coefficients.
///     It windows the first 1024 time samples with the previous frame's long window
///     (or,
///     for a LONG_STOP frame,
///     zeroes the first 448 samples and applies the previous short window to the next 128),
///     windows the second 1024 samples with this frame's long window reversed
///     (or,
///     for a LONG_START frame,
///     the short window at 448 and zeros after 576),
///     runs the forward MDCT `dsp::mdct_fast(input)` (2048 time samples to 1024 coefficients),
///     and multiplies every coefficient by 32768.0.
///     A steady 440 Hz predicted tone of amplitude 0.5 becomes one strong coefficient near bin 10
///     after this transform,
///     the same units the residual coefficients use.
/// Why:
///     AAC-LTP (long-term prediction) predicts a frame from an earlier pitch period of decoded sound.
///     The decoder predicts in the time domain (history samples times a lag coefficient)
///     but adds the prediction to spectral residual coefficients,
///     so this forward transform with the frame's own window shape is how the prediction enters the coefficient domain.
///     Multiplying by 32768 cancels the `1 / 32768` scaling `imdct_half` applies on the way out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ltpAnalysis(w: Windows, s: SynthIn, input: Float32Array): Float32Array;
/// ```
pub fn ltp_analysis(
    w: &Windows,
    s: &SynthIn,
    input: &mut [f32],
) -> Vec<f32> {
    // What:
    //     `lwin` and `swin` are this frame's long and short windows selected by `s.kbd`;
    //     `lwin_prev` and `swin_prev` are the previous frame's windows selected by `s.prev_kbd`.
    // Why:
    //     The rising half uses the previous window shape while the falling half uses this frame's shape,
    //     mirroring the synthesis filterbank's rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lwin = w.long(s.kbd), swin = w.short(s.kbd);
    // const lwinPrev = w.long(s.prevKbd), swinPrev = w.short(s.prevKbd);
    // ```
    let lwin = w.long(s.kbd);
    let swin = w.short(s.kbd);
    let lwin_prev = w.long(s.prev_kbd);
    let swin_prev = w.short(s.prev_kbd);
    // What:
    //     `if s.seq != WindowSequence::LongStop` applies the previous long window to the first 1024 samples;
    //     otherwise the first 448 samples are zeroed and `input[448 + i]` is multiplied by `swin_prev[i]` for `i < 128`.
    //     `input[i] *= lwin_prev[i]` multiplies in place.
    // Why:
    //     The first half of an LTP frame's time signal uses the previous frame's right slope:
    //     long for a regular or LONG_START frame, short and preceded by a flat zero region for LONG_STOP.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (s.seq !== 'LONG_STOP') {
    //   for (let i = 0; i < 1024; i++) input[i] *= lwinPrev[i];
    // } else {
    //   input.fill(0, 0, 448);
    //   for (let i = 0; i < 128; i++) input[448 + i] *= swinPrev[i];
    // }
    // ```
    if s.seq != WindowSequence::LongStop {
        for i in 0..1024 {
            input[i] *= lwin_prev[i];
        }
    } else {
        input[..448].fill(0.0);
        for i in 0..128 {
            input[448 + i] *= swin_prev[i];
        }
    }
    // What:
    //     `if s.seq != WindowSequence::LongStart` applies this frame's long window reversed
    //     (`lwin[1023 - i]`) to samples `1024..2048`;
    //     otherwise samples `1024 + 448..1024 + 576` are multiplied by `swin[127 - i]`
    //     and everything from `1024 + 576` on is zeroed.
    // Why:
    //     The second half of the time signal is the falling slope of this frame's window:
    //     a reversed long window by default, or a reversed short slope with zeros after it for LONG_START.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (s.seq !== 'LONG_START') {
    //   for (let i = 0; i < 1024; i++) input[1024 + i] *= lwin[1023 - i];
    // } else {
    //   for (let i = 0; i < 128; i++) input[1024 + 448 + i] *= swin[127 - i];
    //   input.fill(0, 1024 + 576);
    // }
    // ```
    if s.seq != WindowSequence::LongStart {
        for i in 0..1024 {
            input[1024 + i] *= lwin[1023 - i];
        }
    } else {
        for i in 0..128 {
            input[1024 + 448 + i] *= swin[127 - i];
        }
        input[1024 + 576..].fill(0.0);
    }
    // What:
    //     `dsp::mdct_fast(input).iter().map(scale_ltp_coefficient).collect()` forward-transforms the windowed
    //     2048-sample buffer to 1024 coefficients, passes each borrowed coefficient to the named function
    //     `scale_ltp_coefficient`, and collects the scaled values into a `Vec<f32>`.
    // Why:
    //     The forward MDCT is the inverse of the IMDCT's middle half and scaling by 32768 cancels the `1 / 32768`
    //     that `imdct_half` applies; passing a function path to `.map` needs no closure and no second buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mdctFast(input).map(scaleLtpCoefficient);
    // ```
    // Our coefficient domain: synthesis output = imdct(c)/32768, so the inverse is
    // 32768 · mdct(time).
    return dsp::mdct_fast(input)
        .iter()
        .map(scale_ltp_coefficient)
        .collect();
}

/// What:
///     `ltp_update` stores the history that the next AAC-LTP frame's prediction reads.
///     It builds a 1024-sample `saved_ltp` array for this frame's second half:
///     for EIGHT_SHORT it copies `saved[..512]`,
///     for LONG_START it copies `buf[512..960]`,
///     and both then window `buf[960..1024]` with `swin[127 - i]` and `buf[1023 - i]` with `swin[63 - i]`;
///     for ONLY_LONG and LONG_STOP it windows `buf[512..1024]` with `lwin[1023 - i]` and `buf[1023 - i]` with `lwin[511 - i]`.
///     Then `ltp_state` (a 3 * 1024-sample history) shifts its middle block to the front,
///     receives `output[..1024]` in its middle block,
///     and receives `saved_ltp` in its last block.
///     So after the update,
///     `ltp_state[0..1024]` is the older decoded frame,
///     `[1024..2048]` is this frame's output,
///     and `[2048..3072]` is this frame's windowed second half.
/// Why:
///     The next frame's prediction copies samples starting at `ltp_state[i + 2048 - lag]` for lag in 16..2048,
///     reading from the newest windowed half back into the output history.
///     Keeping the windowed half beside the output lets the prediction reproduce the synthesis filterbank's
///     TDAC tail for short and start frames.
///     `ltp_state` is `&mut [f32]`:
///     the caller's history buffer,
///     changed in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ltpUpdate(
///   w: Windows, seq: WindowSequence, kbd: boolean,
///   buf: Float32Array, saved: Float32Array, output: Float32Array, ltpState: Float32Array,
/// ): void;
/// ```
pub fn ltp_update(
    w: &Windows,
    seq: WindowSequence,
    kbd: bool,
    buf: &[f32],
    saved: &[f32],
    output: &[f32],
    ltp_state: &mut [f32],
) {
    // What:
    //     `lwin = w.long(kbd)` and `swin = w.short(kbd)` are the window tables for this frame's shape.
    // Why:
    //     The second-half reconstruction needs the same windows synthesis just used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lwin = w.long(kbd), swin = w.short(kbd);
    // ```
    let lwin = w.long(kbd);
    let swin = w.short(kbd);
    // What:
    //     `saved_ltp = [0f32; 1024]` is a stack array of 1024 zeros that receives this frame's second-half history.
    // Why:
    //     Filling a fresh fixed array avoids a heap allocation per frame and is copied into the history.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const savedLtp = new Float32Array(1024);
    // ```
    let mut saved_ltp = [0f32; 1024];
    // What:
    //     `match seq` chooses how the second half is reconstructed:
    //     EIGHT_SHORT and LONG_START take the first branch, where EIGHT_SHORT copies `saved[..512]`
    //     and LONG_START copies `buf[512..960]`;
    //     both then multiply `buf[960 + i]` by `swin[127 - i]` into `saved_ltp[448 + i]`
    //     and `buf[1023 - i]` by `swin[63 - i]` into `saved_ltp[512 + i]`;
    //     the `_` arm handles ONLY_LONG and LONG_STOP by windowing the two halves of `buf[512..1024]` with `lwin`.
    // Why:
    //     The history must reproduce what this frame's right half actually played,
    //     and a short-tail frame saves the previous flat/overlap samples with a short fall,
    //     while a long frame saves two long-windowed quarters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (seq === 'EIGHT_SHORT' || seq === 'LONG_START') {
    //   if (seq === 'EIGHT_SHORT') savedLtp.set(saved.subarray(0, 512), 0);
    //   else savedLtp.set(buf.subarray(512, 960), 0);
    //   for (let i = 0; i < 64; i++) savedLtp[448 + i] = buf[960 + i] * swin[127 - i];
    //   for (let i = 0; i < 64; i++) savedLtp[512 + i] = buf[1023 - i] * swin[63 - i];
    // } else {
    //   for (let i = 0; i < 512; i++) savedLtp[i] = buf[512 + i] * lwin[1023 - i];
    //   for (let i = 0; i < 512; i++) savedLtp[512 + i] = buf[1023 - i] * lwin[511 - i];
    // }
    // ```
    match seq {
        WindowSequence::EightShort | WindowSequence::LongStart => {
            // What:
            //     `if seq == WindowSequence::EightShort` copies the stored overlap tail from `saved[..512]`;
            //     the `else` branch copies `buf[512..960]` for LONG_START.
            // Why:
            //     An EIGHT_SHORT frame's second half is already in the `saved` overlap state,
            //     while a LONG_START frame has a flat body in `buf`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (seq === 'EIGHT_SHORT') savedLtp.set(saved.subarray(0, 512), 0);
            // else savedLtp.set(buf.subarray(512, 960), 0);
            // ```
            if seq == WindowSequence::EightShort {
                saved_ltp[..512].copy_from_slice(&saved[..512]);
            } else {
                saved_ltp[..448].copy_from_slice(&buf[512..960]);
            }
            // What:
            //     The first `for i in 0..64` loop multiplies `buf[960 + i]` by the reversed short window `swin[127 - i]`
            //     into `saved_ltp[448 + i]`;
            //     the second loop multiplies `buf[1023 - i]` by `swin[63 - i]` into `saved_ltp[512 + i]`.
            // Why:
            //     These two 64-sample loops window the two quarters of the short falling slope of the frame's end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < 64; i++) savedLtp[448 + i] = buf[960 + i] * swin[127 - i];
            // for (let i = 0; i < 64; i++) savedLtp[512 + i] = buf[1023 - i] * swin[63 - i];
            // ```
            for i in 0..64 {
                saved_ltp[448 + i] = buf[960 + i] * swin[127 - i];
            }
            for i in 0..64 {
                saved_ltp[i + 512] = buf[1023 - i] * swin[63 - i];
            }
        }
        _ => {
            // What:
            //     For ONLY_LONG and LONG_STOP, `saved_ltp[0..512]` receives `buf[512 + i] * lwin[1023 - i]`
            //     and `saved_ltp[512..1024]` receives `buf[1023 - i] * lwin[511 - i]`.
            // Why:
            //     The falling half of a long window is the rising half read backwards;
            //     these two 512-sample loops apply it to the two halves of the middle transform buffer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < 512; i++) savedLtp[i] = buf[512 + i] * lwin[1023 - i];
            // for (let i = 0; i < 512; i++) savedLtp[512 + i] = buf[1023 - i] * lwin[511 - i];
            // ```
            for i in 0..512 {
                saved_ltp[i] = buf[512 + i] * lwin[1023 - i];
            }
            for i in 0..512 {
                saved_ltp[i + 512] = buf[1023 - i] * lwin[511 - i];
            }
        }
    }
    // What:
    //     `ltp_state.copy_within(1024..2048, 0)` moves the middle 1024-sample block to the front;
    //     `ltp_state[1024..2048].copy_from_slice(&output[..1024])` stores this frame's PCM output;
    //     `ltp_state[2048..3072].copy_from_slice(&saved_ltp)` stores the windowed second half.
    // Why:
    //     The history is a fixed three-block buffer that every LTP frame slides by one block,
    //     and `copy_within` moves the first block in place without allocating a temporary array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ltpState.copyWithin(0, 1024, 2048);
    // ltpState.set(output.subarray(0, 1024), 1024);
    // ltpState.set(savedLtp, 2048);
    // ```
    ltp_state.copy_within(1024..2048, 0);
    ltp_state[1024..2048].copy_from_slice(&output[..1024]);
    ltp_state[2048..3072].copy_from_slice(&saved_ltp);
}
