//! What:
//!     The AAC synthesis filterbank that turns each frame's spectral coefficients into sound samples.
//!     It first runs a half-length inverse modified discrete cosine transform (IMDCT):
//!     a 1024-sample block carries 1024 spectral coefficients,
//!     and the transform produces 2048 time samples of which only the middle 1024 are needed.
//!     Each frame's 1024 samples are then windowed and overlapped with the second half of the previous frame,
//!     which is why one decoded AAC frame of 1024 coefficients yields 1024 PCM samples once the two halves are summed.
//!     For an example,
//!     a 440 Hz tone at 44.1 kHz with amplitude 0.5 becomes one strong coefficient pair
//!     near frequency bin `440 * 1024 / 44100 = 10.2` and small values elsewhere;
//!     the inverse transform of that pair is a cosine wave of the right frequency,
//!     and the window fades its ends so the join with the next frame has no click.
//!     This file holds the window tables,
//!     the window-sequence types,
//!     the GA (general audio) filterbank for long and eight-short blocks,
//!     and re-exports the ER AAC-LD and ELD and long-term-prediction (LTP) helpers from a sibling file.
//! Why:
//!     The sound a listener hears is these samples;
//!     a wrong window length,
//!     slope or overlap sum is an audible click or a wrong timbre.
//!     The formulas follow ISO/IEC 14496-3 section 4.6.11,
//!     and the overlap discipline matches the reference decoder so seeking and LTP history stay exact.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Windows { longSine: Float32Array; longKbd: Float32Array; shortSine: Float32Array; shortKbd: Float32Array; }
//! export function imdctAndWindow(w: Windows, len: number, s: SynthIn, buf: Float32Array, saved: Float32Array, out: Float32Array): void;
//! ```

/// What:
///     The re-export makes the ER AAC-LD,
///     ELD and long-term-prediction (LTP) functions reachable
///     under the `decode::synth` module path the decoder already calls.
///     `imdct_and_window_ld` runs the ER AAC-LD frame transform and window,
///     `imdct_and_window_eld` the four-frame low-delay window,
///     `ltp_analysis` turns a predicted time signal into spectral coefficients,
///     and `ltp_update` stores the history the next predicted frame reads.
/// Why:
///     Those functions live in `synth_er_and_ltp.rs` to keep each source file inside the repository line budget;
///     re-exporting them means callers in `decode/mod.rs` need no changed path.
///     They need the window type and overlap helper defined in this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { imdctAndWindowLd, imdctAndWindowEld, ltpAnalysis, ltpUpdate } from './synth_er_and_ltp.ts';
/// ```
pub use self::synth_er_and_ltp::{
    imdct_and_window_eld,
    imdct_and_window_ld,
    ltp_analysis,
    ltp_update,
};
/// What:
///     `fmul_window` is the overlap helper from `synth_window_overlap.rs`:
///     it fades the previous frame's tail out while fading this frame's head in,
///     returning `2 * len` overlapped samples as one mixed buffer.
///     The re-export makes it reachable as `decode::synth::fmul_window`,
///     the path the profiler benchmark in `dsp.rs` already uses.
/// Why:
///     The GA filterbank needs the one-pass overlap for every regular transition,
///     and the overlap code lives in its own file to keep each source file inside the repository line budget.
///     A re-export keeps existing callers unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { fmulWindow } from './synth_window_overlap.ts';
/// ```
pub use self::synth_window_overlap::fmul_window;
/// What:
///     `dsp` is this package's numerical module;
///     this file calls `dsp::imdct_half` to turn spectral coefficients into time samples
///     and reads the window builders `dsp::sine_window` and `dsp::kbd_window` in `Windows::new`.
/// Why:
///     The inverse transform is the one part of synthesis shared by every codec profile,
///     so it lives in `dsp.rs` beside the forward transforms and their oracles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as dsp from './dsp.ts';
/// ```
use crate::dsp;
/// What:
///     `WindowSequence` is the enum of the four AAC window sequence names:
///     `OnlyLong` (one long window),
///     `LongStart` (long rise,
///     short fall),
///     `EightShort` (eight short windows),
///     and `LongStop` (short rise,
///     long fall).
/// Why:
///     The filterbank branches on this enum to pick the transform count and the overlap slope;
///     a struct field in `SynthIn` and function arguments carry it through the call chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WindowSequence } from './ics.ts';
/// ```
use crate::ics::WindowSequence;

/// What:
///     The private `synth_er_and_ltp` module holds the ER AAC-LD,
///     ELD and LTP synthesis functions.
/// Why:
///     Those profile-specific paths live in their own file to keep each source file within the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as synthErAndLtp from './synth_er_and_ltp.ts';
/// ```
#[path = "synth_er_and_ltp.rs"]
mod synth_er_and_ltp;
/// What:
///     The sidecar test module `synth_filterbank_tests` (file `synth_filterbank_tests.rs`) checks every window-sequence
///     transition against a direct ISO/IEC 14496-3 filterbank.
/// Why:
///     The issue #208 oracle is its own file so the production filterbank stays within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // built in: vitest imports the test file directly
/// ```
#[cfg(test)]
#[path = "synth_filterbank_tests.rs"]
mod synth_filterbank_tests;
/// What:
///     The sidecar test module `synth_tests` (file `synth_tests.rs`) checks the SIMD overlap window against the
///     bit-exact scalar oracle.
/// Why:
///     Tests live in sidecar files by repository rule and stay children of this module to reach the overlap file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // built in: vitest imports the test file directly
/// ```
#[cfg(test)]
#[path = "synth_tests.rs"]
mod synth_tests;
/// What:
///     The private `synth_window_overlap` module holds `fmul_window` and its scalar,
///     SSE and NEON bodies;
///     `synth_window_overlap.rs` is loaded as a child of this module through the `#[path]` attribute.
/// Why:
///     The overlap arithmetic and its CPU-specific twins are a self-contained file so this filterbank stays under
///     the line budget,
///     and `#[path]` keeps the source file beside `synth.rs` without a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as synthWindowOverlap from './synth_window_overlap.ts';
/// ```
#[path = "synth_window_overlap.rs"]
mod synth_window_overlap;

/// What:
///     `OUT_NORM` scales inverse-transform output from the standard's 16-bit sample scale to the player's float range
///     `[-1, 1]`:
///     one standard inverse-transform output step of 1 becomes `1 / 32768`.
///     `f64` is a 64-bit floating point number;
///     its sibling `f32` is 32-bit and is what the sample buffers store.
/// Why:
///     The IMDCT routine multiplies its result by this gain before storing `f32` samples,
///     and `ltp_analysis` multiplies by the reciprocal `32768.0` to return to the coefficient domain.
///     Keeping the constant in `f64` lets the transform apply one full-precision multiply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OUT_NORM = 1.0 / 32768.0;
/// ```
pub(super) const OUT_NORM: f64 = 1.0 / 32768.0;

/// What:
///     `Windows` holds the four half-window tables a frame length needs:
///     a rising half for long sine and long Kaiser-Bessel-derived (KBD) windows,
///     and a rising half for short sine and short KBD windows.
///     A window is a fade curve:
///     the sine window rises smoothly from zero to one following half a sine wave,
///     and the KBD window is a steeper curve shaped by a Bessel function
///     that concentrates more energy in the middle to reduce spectral leakage (a winA/B tradeoff).
///     Each field is `Vec<f32>`,
///     a heap array owned by this struct,
///     the sibling of `&[f32]` (borrowed) and `[f32; N]` (fixed compile-time length).
/// Why:
///     `Vec<f32>` owns the tables once per decoder so many channels share them without copying.
///     The four tables cover both window shapes and both block lengths;
///     a stream chooses one per frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Windows = { longSine: Float32Array; longKbd: Float32Array; shortSine: Float32Array; shortKbd: Float32Array };
/// ```
pub struct Windows {
    /// What:
    ///     `long_sine` is the first `frame_len` samples of the 2048-sample sine window for long blocks.
    ///     Its values rise from about 0.0015 to 0.99999 over 1024 samples;
    ///     the falling half is the mirror and is not stored.
    /// Why:
    ///     A regular long-to-long transition windows both halves with this rising curve in one pass.
    pub long_sine: Vec<f32>,
    /// What:
    ///     `long_kbd` is the first `frame_len` samples of the Kaiser-Bessel-derived window for long blocks,
    ///     computed with alpha 4.0.
    /// Why:
    ///     Streams that signal `window_shape = 1` use KBD windows;
    ///     it is kept beside the sine table so a shape switch needs no allocation.
    pub long_kbd: Vec<f32>,
    /// What:
    ///     `short_sine` is the first `frame_len / 8` samples of the sine window for short blocks (128 samples at 1024).
    /// Why:
    ///     The eight short windows of an EIGHT_SHORT frame use this shorter rise.
    pub short_sine: Vec<f32>,
    /// What:
    ///     `short_kbd` is the first `frame_len / 8` samples of the KBD window for short blocks,
    ///     computed with alpha 6.0,
    ///     the steeper shape ISO/IEC 14496-3 uses for short blocks.
    /// Why:
    ///     Short frames with `window_shape = 1` fade through this curve instead of the sine curve.
    pub short_kbd: Vec<f32>,
}

/// What:
///     The `Windows` constructor block holds the builders that derive the four tables from one frame length.
/// Why:
///     All four tables derive from the same frame length and are created together once per stream,
///     so grouping the constructor and the two shape selectors keeps the choice logic in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Windows {
///   static new(frameLen: number): Windows;
///   long(kbd: boolean): Float32Array;
///   short(kbd: boolean): Float32Array;
/// }
/// ```
impl Windows {
    /// What:
    ///     `Windows::new(frame_len)` builds the four window tables for a frame of `frame_len` samples.
    ///     `frame_len` is 1024 or 960 for GA AAC,
    ///     512 or 480 for ER AAC-LD/ELD;
    ///     the short length is `frame_len / 8` and the window itself has `2 * frame_len` samples
    ///     of which only the rising half is stored.
    /// Why:
    ///     `dsp::sine_window(2 * frame_len)` produces a full symmetric window,
    ///     and slicing `[..frame_len]` keeps its rise;
    ///     the short tables use `frame_len / 8`,
    ///     the short transform length.
    ///     A decoder builds these once per stream and shares them across channels and frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const short = frameLen / 8;
    /// return {
    ///   longSine: sineWindow(2 * frameLen).subarray(0, frameLen),
    ///   longKbd: kbdWindow(2 * frameLen, 4.0).subarray(0, frameLen),
    ///   shortSine: sineWindow(2 * short).subarray(0, short),
    ///   shortKbd: kbdWindow(2 * short, 6.0).subarray(0, short),
    /// };
    /// ```
    pub fn new(frame_len: usize) -> Self {
        // What:
        //     `let short = frame_len / 8;` is the short transform length (128 when the frame is 1024, 120 when 960).
        // Why:
        //     Every short table and the `[..short]` slices in this function depend on this number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const short = frameLen / 8;
        // ```
        let short = frame_len / 8;
        // What:
        //     `[..frame_len].to_vec()` copies the rising half of a window into a new owned `Vec<f32>`.
        //     `.to_vec()` is a slice-to-owned-vector conversion, like `Array.from(slice)` in TS.
        // Why:
        //     The vector outlives the temporary window returned by `dsp::sine_window`,
        //     so the copy is required at construction time only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   longSine: sineWindow(2 * frameLen).slice(0, frameLen),
        //   longKbd: kbdWindow(2 * frameLen, 4.0).slice(0, frameLen),
        //   shortSine: sineWindow(2 * short).slice(0, short),
        //   shortKbd: kbdWindow(2 * short, 6.0).slice(0, short),
        // };
        // ```
        return Self {
            long_sine: dsp::sine_window(2 * frame_len)[..frame_len].to_vec(),
            long_kbd: dsp::kbd_window(2 * frame_len, 4.0)[..frame_len].to_vec(),
            short_sine: dsp::sine_window(2 * short)[..short].to_vec(),
            short_kbd: dsp::kbd_window(2 * short, 6.0)[..short].to_vec(),
        };
    }

    /// What:
    ///     `Windows::long(&self, kbd)` returns the long window's rising half for the requested `window_shape`:
    ///     the KBD table when `kbd` is `true`,
    ///     the sine table otherwise.
    ///     `bool` is a boolean,
    ///     `true` or `false`;
    ///     it is a value type here,
    ///     copied on the stack.
    /// Why:
    ///     Callers hold the frame's shape as one boolean flag from the bitstream,
    ///     and this method turns it into the matching slice without duplicating the branch at each call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// long(kbd: boolean): Float32Array { return kbd ? this.longKbd : this.longSine; }
    /// ```
    fn long(
        &self,
        kbd: bool,
    ) -> &[f32] {
        // What:
        //     `if kbd { return &self.long_kbd; } else { return &self.long_sine; }`
        //     returns a shared borrow of the selected table.
        //     `&self.long_kbd` coerces a `Vec<f32>` borrow to a slice borrow.
        // Why:
        //     The caller only reads the window; borrowing avoids a copy of up to 1024 floats per frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kbd) return this.longKbd;
        // return this.longSine;
        // ```
        if kbd {
            return &self.long_kbd;
        } else {
            return &self.long_sine;
        }
    }

    /// What:
    ///     `Windows::short(&self, kbd)` returns the short window's rising half for the requested `window_shape`,
    ///     the KBD table when `kbd` is `true` and the sine table otherwise.
    /// Why:
    ///     The eight-short path and the short-slope transitions need the shorter rise
    ///     selected by the same frame flag as the long half.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// short(kbd: boolean): Float32Array { return kbd ? this.shortKbd : this.shortSine; }
    /// ```
    fn short(
        &self,
        kbd: bool,
    ) -> &[f32] {
        // What:
        //     Returns the borrowed short KBD or sine slice according to `kbd`.
        // Why:
        //     Same reason as `long`: read-only use, so no copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kbd) return this.shortKbd;
        // return this.shortSine;
        // ```
        if kbd {
            return &self.short_kbd;
        } else {
            return &self.short_sine;
        }
    }
}

/// What:
///     `is_long_end(s)` is `true` when the window sequence ends its frame with a long falling slope:
///     ONLY_LONG and LONG_STOP end long,
///     while LONG_START and EIGHT_SHORT end short.
///     `matches!(s, A | B)` is Rust's pattern-matching shortcut that compares an enum against two variants.
///     `WindowSequence` is an enum,
///     a type with a fixed set of named values like a TS union of string literals.
/// Why:
///     The overlap decision in `imdct_and_window` compares the previous frame's ending slope
///     with this frame's starting slope;
///     this function names the previous half of that comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLongEnd(s: WindowSequence): boolean { return s === 'ONLY_LONG' || s === 'LONG_STOP'; }
/// ```
fn is_long_end(s: WindowSequence) -> bool {
    // What:
    //     `matches!(s, WindowSequence::OnlyLong | WindowSequence::LongStop)` is a boolean expression,
    //     true for the two sequences whose right half has the long falling slope.
    // Why:
    //     The previous frame's right slope decides how its saved half is windowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return s === 'ONLY_LONG' || s === 'LONG_STOP';
    // ```
    return matches!(s, WindowSequence::OnlyLong | WindowSequence::LongStop);
}

/// What:
///     `SynthIn<'a>` bundles the read-only inputs to one channel's synthesis:
///     `coeffs` is this frame's spectral coefficients slice,
///     `seq` is this frame's window sequence,
///     `prev_seq` is the previous frame's window sequence,
///     `kbd` is this frame's window shape flag and `prev_kbd` the previous frame's.
///     `'a` is a lifetime marker:
///     it says `coeffs` borrows the coefficient buffer and must not outlive it.
///     The fields are read by the filterbank for only one call,
///     so borrowing avoids copying 1024 floats.
/// Why:
///     Several parameters belong to the same frame description;
///     grouping them in one struct keeps the filterbank function signatures short
///     and makes it hard to pass this frame's shape where the previous frame's belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SynthIn = { coeffs: Float32Array; seq: WindowSequence; prevSeq: WindowSequence; kbd: boolean; prevKbd: boolean };
/// ```
pub struct SynthIn<'a> {
    /// What:
    ///     `coeffs: &'a [f32]` is a borrowed slice of this frame's spectral coefficients,
    ///     already dequantized and scaled by the scalefactor gain.
    ///     For a long frame it holds 1024 values;
    ///     for EIGHT_SHORT it holds eight windows of 128 coefficients
    ///     packed at a stride of 128 even when the frame length is 960.
    /// Why:
    ///     The inverse transform reads it once and must not own or copy it
    ///     because the caller reuses the channel's coefficient buffer for the next frame.
    pub coeffs: &'a [f32],
    /// What:
    ///     `seq: WindowSequence` is this frame's window sequence name from `ics_info`.
    /// Why:
    ///     It chooses between one long transform and eight short transforms,
    ///     and which left slope (long rise,
    ///     short rise or flat) windows this frame's first half.
    pub seq: WindowSequence,
    /// What:
    ///     `prev_seq: WindowSequence` is the previous frame's window sequence name,
    ///     used only to learn how the previous frame's saved half was shaped.
    /// Why:
    ///     The falling slope of the previous frame must match the rising slope of this frame in a regular transition,
    ///     and `short_left` / `irregular_overlap` need to know whether that slope was long or short.
    pub prev_seq: WindowSequence,
    /// What:
    ///     `kbd: bool` is this frame's `window_shape` bit:
    ///     `true` selects the KBD window,
    ///     `false` the sine window.
    /// Why:
    ///     The right half of this frame's window and the next frame's left half depend on it,
    ///     and the frame may switch shape from its predecessor.
    pub kbd: bool,
    /// What:
    ///     `prev_kbd: bool` is the previous frame's `window_shape` bit.
    /// Why:
    ///     ISO/IEC 14496-3 windows the rising half with the previous frame's shape,
    ///     so a shape switch must still fade in with the old shape.
    pub prev_kbd: bool,
}

/// What:
///     `short_left` builds this frame's first half when it starts with a short rising slope:
///     the previous frame's saved samples are copied flat up to the short overlap,
///     the short overlap is windowed through the previous short window,
///     and then either four more short windows (EIGHT_SHORT) or a flat body (LONG_STOP) follow.
///     `temp` receives the overlap of the last short window whose second half seeds the next `saved` buffer.
///     For frame length 1024,
///     `sh = 128`,
///     `hs = 64` and `ov = 448`:
///     samples `0..448` are flat,
///     `448..512` is the first short overlap,
///     and the remaining short windows sit at 128-sample strides from 576 onward.
/// Why:
///     This is the single-pass regular path for a short-to-short or long-to-short transition
///     where both sides share the same short slope.
///     It also serves `irregular_overlap` as one of its two halves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortLeft(out, saved, buf, temp, swinPrev, swin, l, seq): void;
/// ```
#[allow(
    clippy::too_many_arguments,
    reason = "the two windows, the frame geometry and the four buffers are distinct borrows"
)]
#[inline(always)]
fn short_left(
    out: &mut [f32],
    saved: &[f32],
    buf: &[f32],
    temp: &mut [f32],
    swin_prev: &[f32],
    swin: &[f32],
    l: usize,
    seq: WindowSequence,
) {
    // What:
    //     `sh = l / 8` is the short transform length (128, or 120 at 960);
    //     `hs = sh / 2` its half-window length (64, or 60);
    //     `ov = l / 2 - hs` the flat part before the short overlap begins (448, or 420).
    // Why:
    //     These three lengths place every slice in this function;
    //     they are the geometry that the ISO standard fixes for an eight-short frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sh = l / 8, hs = sh / 2, ov = l / 2 - hs;
    // ```
    let sh = l / 8;
    let hs = sh / 2;
    let ov = l / 2 - hs;
    // What:
    //     `out[..ov].copy_from_slice(&saved[..ov])` copies the flat saved samples into the output without windowing;
    //     `fmul_window(&mut out[ov..], &saved[ov..], buf, swin_prev, hs)` overlaps the last `hs` samples of
    //     the saved half with the first `hs` samples of this frame using the previous short window.
    //     `&mut out[ov..]` is a mutable subslice view; `copy_from_slice` copies equal-length slices.
    // Why:
    //     Samples before the overlap are the previous frame's tail that is already flat (window value one);
    //     the overlap itself is where old and new frames fade into each other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // out.set(saved.subarray(0, ov), 0);
    // fmulWindow(out.subarray(ov), saved.subarray(ov), buf, swinPrev, hs);
    // ```
    out[..ov].copy_from_slice(&saved[..ov]);
    fmul_window(&mut out[ov..], &saved[ov..], buf, swin_prev, hs);
    // What:
    //     `if seq == WindowSequence::EightShort` checks whether this frame has eight short transforms.
    // Why:
    //     An EIGHT_SHORT frame needs four more short windows and a saved tail from window four,
    //     while a LONG_STOP frame has one flat body after the first overlap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (seq === 'EIGHT_SHORT') { ... } else { ... }
    // ```
    if seq == WindowSequence::EightShort {
        // What:
        //     The next comment line narrates that the sources are read straight from `buf`:
        //     `buf` is the full inverse-transform output, and the destinations (`out`, `temp`, `saved`) never alias it.
        //     `for k in 1..4` runs `k = 1, 2, 3`;
        //     each pair `(a, b) = ((k - 1) * sh + hs, k * sh)` gives the start of the previous short window's
        //     falling half and this window's rising half.
        // Why:
        //     Copying each window into a temporary `.to_vec()` was pure overhead;
        //     slicing `buf` directly keeps the loop allocation-free.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 1; k < 4; k++) {
        //   const a = (k - 1) * sh + hs, b = k * sh;
        //   fmulWindow(out.subarray(ov + k * sh), buf.subarray(a, a + hs), buf.subarray(b, b + hs), swin, hs);
        // }
        // ```
        // The sources are read straight from `buf`: the destinations
        // (`out`, `temp`, `saved`) never alias it, so the per-window
        // `.to_vec()` copies were pure overhead.
        for k in 1..4 {
            let (a, b) = ((k - 1) * sh + hs, k * sh);
            fmul_window(
                &mut out[ov + k * sh..],
                &buf[a..a + hs],
                &buf[b..b + hs],
                swin,
                hs,
            );
        }
        // What:
        //     `fmul_window(temp, &buf[3 * sh + hs..4 * sh], &buf[4 * sh..4 * sh + hs], swin, hs)`
        //     overlaps the falling half of short window four with its rising half
        //     and writes the 128-sample result into `temp`;
        //     then `out[ov + 4 * sh..ov + 4 * sh + hs]` receives the first `hs` samples of that result.
        // Why:
        //     The first half of `temp` belongs to this frame's output,
        //     while its second half seeds `saved` for the next frame's overlap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fmulWindow(temp, buf.subarray(3 * sh + hs, 4 * sh), buf.subarray(4 * sh, 4 * sh + hs), swin, hs);
        // out.set(temp.subarray(0, hs), ov + 4 * sh);
        // ```
        fmul_window(
            temp,
            &buf[3 * sh + hs..4 * sh],
            &buf[4 * sh..4 * sh + hs],
            swin,
            hs,
        );
        out[ov + 4 * sh..ov + 4 * sh + hs].copy_from_slice(&temp[..hs]);
    } else {
        // What:
        //     `out[ov + sh..ov + sh + ov].copy_from_slice(&buf[hs..hs + ov])` copies the flat body
        //     of a LONG_STOP frame from the inverse-transform buffer into the output.
        // Why:
        //     A LONG_STOP frame's window is one after the initial short slope,
        //     so the time samples pass unmodified to the output before the frame's long tail begins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.set(buf.subarray(hs, hs + ov), ov + sh);
        // ```
        out[ov + sh..ov + sh + ov].copy_from_slice(&buf[hs..hs + ov]);
    }
}

/// What:
///     `irregular_overlap` sums this frame's first half with the previous frame's second half
///     when the previous frame's falling slope and this frame's rising slope have different lengths.
///     An example is ONLY_LONG followed by EIGHT_SHORT:
///     the previous frame's tail falls on a long 1024-sample slope,
///     while this frame starts with a short 128-sample rise.
///     Each frame is windowed by its own window sequence,
///     and the two halves are added sample by sample,
///     `out = prev_right(saved) + cur_left(buf)`.
///     Both slopes take the previous frame's window shape,
///     as the standard requires.
/// Why:
///     The one-pass `fmul_window` shortcut assumes both slopes have the same length.
///     ISO/IEC 14496-3 section 4.6.11.3 (and the reference decoder and FAAD2) window each frame separately
///     in this case;
///     folding them into one slope as FFmpeg does would be audibly wrong (issue #208).
///     The overlap state written afterwards depends on this frame alone,
///     so `saved` keeps its meaning for the next frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function irregularOverlap(out, saved, buf, temp, lwinPrev, swinPrev, swin, l, prevLong, seq): void;
/// ```
#[allow(
    clippy::too_many_arguments,
    reason = "the three windows, the frame geometry and the four buffers are distinct borrows"
)]
#[cold]
#[inline(never)]
fn irregular_overlap(
    out: &mut [f32],
    saved: &[f32],
    buf: &[f32],
    temp: &mut [f32],
    lwin_prev: &[f32],
    swin_prev: &[f32],
    swin: &[f32],
    l: usize,
    prev_long: bool,
    seq: WindowSequence,
) {
    // What:
    //     `half = l / 2` is the number of samples in one window half (512 at frame length 1024).
    //     `zeros_array = [0f32; 1024]` is a fixed 1024-element array of zero floats on the stack,
    //     and `zeros = &zeros_array[..l]` borrows the first `l` elements;
    //     `prev_array` and `prev` are the same size and hold the previous frame's reconstructed right half.
    // Why:
    //     `fmul_window` needs a partner buffer of the same shape as the real half;
    //     passing zeros lets it window one frame alone, and the stack arrays avoid a heap allocation per rare transition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const half = l / 2;
    // const zeros = new Float32Array(l);
    // const prev = new Float32Array(l);
    // ```
    let half = l / 2;
    let zeros_array = [0f32; 1024];
    let zeros = &zeros_array[..l];
    let mut prev_array = [0f32; 1024];
    let prev = &mut prev_array[..l];
    // What:
    //     `if prev_long` chooses which frame of the pair has the long slope:
    //     when the previous frame ended long, `saved` is unwindowed, so it is windowed with the long falling curve,
    //     and this frame's left half is built by `short_left` from zeros with the short slope.
    //     Otherwise the previous frame ended short, so `short_left` reconstructs its flat part and short fall,
    //     and this frame's left half is the long rising curve `fmul_window(out, zeros, buf, lwin_prev, half)`.
    // Why:
    //     Both cases produce two `l`-sample halves that are then added;
    //     the branch only decides which half uses the long window.
    // Gotcha:
    //     Both halves use `lwin_prev` / `swin_prev`, the previous frame's window shape,
    //     even for the current frame's rising slope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (prevLong) {
    //   fmulWindow(prev, saved, zeros, lwinPrev, half);
    //   shortLeft(out, zeros, buf, temp, swinPrev, swin, l, seq);
    // } else {
    //   shortLeft(prev, saved, zeros, temp, swinPrev, swin, l, 'LONG_STOP');
    //   fmulWindow(out, zeros, buf, lwinPrev, half);
    // }
    // ```
    if prev_long {
        // What:
        //     The first comment restates the case: the previous ONLY_LONG / LONG_STOP frame saved an unwindowed
        //     right half that falls across the whole frame on the long slope.
        //     `fmul_window(prev, saved, zeros, lwin_prev, half)` windows it alone into `prev`.
        //     `short_left(out, zeros, buf, temp, swin_prev, swin, l, seq)` builds this frame's left half
        //     with no previous overlap state.
        // Why:
        //     Each half is windowed independently in this irregular transition.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fmulWindow(prev, saved, zeros, lwinPrev, half);
        // shortLeft(out, zeros, buf, temp, swinPrev, swin, l, seq);
        // ```
        // Previous ONLY_LONG / LONG_STOP: `saved` is its unwindowed right half,
        // falling on the long slope across the whole frame.
        fmul_window(prev, saved, zeros, lwin_prev, half);
        // This LONG_STOP / EIGHT_SHORT frame's left half (zeros, short slope,
        // flat body or short windows), with no overlap state.
        short_left(out, zeros, buf, temp, swin_prev, swin, l, seq);
    } else {
        // What:
        //     The previous frame ended short, so `saved` holds its flat part and unwindowed short falling slope,
        //     followed by zeros; `short_left(prev, saved, zeros, ..., WindowSequence::LongStop)` reconstructs it,
        //     and `fmul_window(out, zeros, buf, lwin_prev, half)` windows this frame's long rising half.
        // Why:
        //     `LongStop` tells `short_left` to use the flat body after the short overlap,
        //     which is exactly the saved shape of a LONG_START or EIGHT_SHORT frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // shortLeft(prev, saved, zeros, temp, swinPrev, swin, l, 'LONG_STOP');
        // fmulWindow(out, zeros, buf, lwinPrev, half);
        // ```
        // Previous LONG_START / EIGHT_SHORT: `saved` holds its flat (or already
        // windowed) part and the unwindowed short falling slope; zeros follow.
        short_left(
            prev,
            saved,
            zeros,
            temp,
            swin_prev,
            swin,
            l,
            WindowSequence::LongStop,
        );
        // This ONLY_LONG / LONG_START frame's left half: the long rising slope.
        fmul_window(out, zeros, buf, lwin_prev, half);
    }
    // What:
    //     `for (o, p) in out[..l].iter_mut().zip(prev.iter())` walks both halves in lockstep
    //     and `*o += *p;` adds the previous frame's tail into this frame's first half.
    //     `*o` dereferences the mutable borrow so the value can be changed.
    // Why:
    //     Overlap-add is the final step that combines the two windowed frames into the listener's samples.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < l; i++) out[i] += prev[i];
    // ```
    for (o, p) in out[..l].iter_mut().zip(prev.iter()) {
        *o += *p;
    }
}

/// What:
///     `imdct_and_window(w, l, s, buf, saved, out)` runs one GA AAC frame of length `l` (1024 or 960):
///     it fills `buf` with the half inverse transform of `s.coeffs`,
///     overlaps the windowed halves into `out` (the frame's PCM samples,
///     `l` of them),
///     and writes the next frame's overlap half into `saved` (`l / 2` samples).
///     `buf` is reused by long-term prediction so it is returned to the caller.
/// Why:
///     AAC-LC and AAC Main decode every frame through this one function;
///     it handles all four window sequences,
///     both window shapes and both regular and irregular transitions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdctAndWindow(w: Windows, l: number, s: SynthIn, buf: Float32Array, saved: Float32Array, out: Float32Array): void;
/// ```
pub fn imdct_and_window(
    w: &Windows,
    l: usize,
    s: &SynthIn,
    buf: &mut [f32],
    saved: &mut [f32],
    out: &mut [f32],
) {
    // What:
    //     `sh = l / 8` is the short transform length, `hs = sh / 2` the short half-window,
    //     `ov = l / 2 - hs` the flat overlap length (448 or 420);
    //     `swin` and `swin_prev` are the short windows for this and the previous shape,
    //     `lwin_prev` is the previous frame's long window.
    // Why:
    //     Every slice in the windowing is placed by these lengths,
    //     and the previous shape is needed on the rising side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sh = l / 8, hs = sh / 2, ov = l / 2 - hs;
    // const swin = w.short(s.kbd), swinPrev = w.short(s.prevKbd), lwinPrev = w.long(s.prevKbd);
    // ```
    let sh = l / 8; // short transform length (128/120)
    let hs = sh / 2;
    let ov = l / 2 - hs; // 448 / 420
    let swin = w.short(s.kbd);
    let swin_prev = w.short(s.prev_kbd);
    let lwin_prev = w.long(s.prev_kbd);

    // What:
    //     `if s.seq == WindowSequence::EightShort` runs eight short inverse transforms of `sh` coefficients each;
    //     otherwise it runs one long inverse transform of `l` coefficients.
    //     Each call `dsp::imdct_half(&coefficients, &mut destination, OUT_NORM)` writes the middle `l` or `sh` samples
    //     scaled by `OUT_NORM` (1/32768).
    //     For a long block of 1024 coefficients, the returned array has 1024 time samples:
    //     a steady 440 Hz tone concentrates the coefficients near bin 10 and the transform returns its cosine wave.
    // Why:
    //     The inverse transform is the step that changes frequency content into a waveform;
    //     the window and overlap-add that follow only shape its edges.
    // Gotcha:
    //     Short blocks are read at a stride of 128 coefficients per window even when `sh` is 120 (frame length 960).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (s.seq === 'EIGHT_SHORT') {
    //   for (let i = 0; i < 8; i++) {
    //     imdctHalf(s.coeffs.subarray(i * 128, i * 128 + sh), buf.subarray(i * sh, (i + 1) * sh), OUT_NORM);
    //   }
    // } else {
    //   imdctHalf(s.coeffs.subarray(0, l), buf.subarray(0, l), OUT_NORM);
    // }
    // ```
    if s.seq == WindowSequence::EightShort {
        for i in 0..8 {
            // Coefficients are laid out at a stride of 128 per window even when
            // the short transform is 120 long.
            dsp::imdct_half(
                &s.coeffs[i * 128..i * 128 + sh],
                &mut buf[i * sh..(i + 1) * sh],
                OUT_NORM,
            );
        }
    } else {
        dsp::imdct_half(&s.coeffs[..l], &mut buf[..l], OUT_NORM);
    }

    // What:
    //     `temp_array` is a stack array of 128 floats; `temp = &mut temp_array[..sh]` borrows the first `sh` elements.
    //     It receives the overlap of short window four whose second half seeds `saved`.
    // Why:
    //     A stack array avoids a zeroed heap `vec!` allocation per call;
    //     only the eight-short path writes and reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temp = new Float32Array(sh);
    // ```
    // Short-window scratch: a stack array (sh <= 128), not a zeroed heap `vec!`
    // per call - and only the eight-short path writes and reads it.
    let mut temp_array = [0f32; 128];
    let temp = &mut temp_array[..sh];

    // What:
    //     `prev_long = is_long_end(s.prev_seq)` says whether the previous frame's right slope was long,
    //     and `cur_long = matches!(s.seq, OnlyLong | LongStart)` says whether this frame's left slope is long.
    //     The overlap slope type on each side of the frame boundary decides the following branch:
    //     the previous frame's right slope is long for ONLY_LONG / LONG_STOP and short for LONG_START / EIGHT_SHORT;
    //     this frame's left slope is long for ONLY_LONG / LONG_START and short for LONG_STOP / EIGHT_SHORT.
    // Why:
    //     Equal slopes can be windowed and summed in one pass; unequal slopes need each frame windowed separately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prevLong = isLongEnd(s.prevSeq);
    // const curLong = s.seq === 'ONLY_LONG' || s.seq === 'LONG_START';
    // ```
    let prev_long = is_long_end(s.prev_seq);
    let cur_long = matches!(s.seq, WindowSequence::OnlyLong | WindowSequence::LongStart);
    // What:
    //     `if prev_long == cur_long` picks the regular transition:
    //     both halves share one slope, so `cur_long` selects `fmul_window(out, saved, buf, lwin_prev, l / 2)`
    //     for a long slope, and `short_left(...)` for a short slope.
    //     Otherwise `irregular_overlap(...)` runs.
    // Why:
    //     Regular transitions are the common case and use the fast one-pass window;
    //     irregular ones are rare and isolated in a cold function so the branch predictor pays little for them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (prevLong === curLong) {
    //   if (curLong) fmulWindow(out, saved, buf, lwinPrev, l / 2);
    //   else shortLeft(out, saved, buf, temp, swinPrev, swin, l, s.seq);
    // } else {
    //   irregularOverlap(out, saved, buf, temp, lwinPrev, swinPrev, swin, l, prevLong, s.seq);
    // }
    // ```
    if prev_long == cur_long {
        // What:
        //     `if cur_long` chooses the long one-pass window or the short-left builder.
        // Why:
        //     Both regular slopes are handled by their corresponding helper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (curLong) fmulWindow(out, saved, buf, lwinPrev, l / 2);
        // else shortLeft(out, saved, buf, temp, swinPrev, swin, l, s.seq);
        // ```
        if cur_long {
            fmul_window(out, saved, buf, lwin_prev, l / 2);
        } else {
            short_left(out, saved, buf, temp, swin_prev, swin, l, s.seq);
        }
    } else {
        // What:
        //     `irregular_overlap(...)` handles the unequal-slope transition by windowing both halves separately.
        // Why:
        //     Some transitions (such as ONLY_LONG to EIGHT_SHORT) have no shared slope.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // irregularOverlap(out, saved, buf, temp, lwinPrev, swinPrev, swin, l, prevLong, s.seq);
        // ```
        irregular_overlap(
            out, saved, buf, temp, lwin_prev, swin_prev, swin, l, prev_long, s.seq,
        );
    }

    // What:
    //     The `match s.seq` writes the next frame's overlap half into `saved`:
    //     for EIGHT_SHORT, the second half of `temp` followed by three more short overlaps from `buf`,
    //     then the flat tail of short window seven;
    //     for LONG_START, the flat part and the short tail of this frame;
    //     for the other sequences, the second half of `buf` unwindowed.
    // Why:
    //     The next frame's left half must overlap with the exact samples this frame would have played,
    //     windowed by the slope its sequence ended with.
    //     `copy_from_slice` copies equal-length slices; `copy_within` is not used here.
    // Gotcha:
    //     The default arm `_ =>` covers ONLY_LONG and LONG_STOP, both of which save `buf[l / 2..l]` unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (s.seq) {
    //   case 'EIGHT_SHORT': /* temp tail and three overlaps */ break;
    //   case 'LONG_START': /* flat plus short tail */ break;
    //   default: saved.set(buf.subarray(l / 2, l)); break;
    // }
    // ```
    match s.seq {
        WindowSequence::EightShort => {
            // What:
            //     `saved[..hs].copy_from_slice(&temp[hs..sh])` copies the second half of window four's overlap;
            //     `for k in 0..3` overlaps windows five through seven into `saved[hs + k * sh..]` with the pairs
            //     `a = (4 + k) * sh + hs` and `b = (5 + k) * sh`;
            //     `saved[ov..ov + hs]` receives the unwindowed tail of the last short window.
            // Why:
            //     These samples are the exact second halves that the next frame will overlap against.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // saved.set(temp.subarray(hs, sh), 0);
            // for (let k = 0; k < 3; k++) {
            //   const a = (4 + k) * sh + hs, b = (5 + k) * sh;
            //   fmulWindow(saved.subarray(hs + k * sh), buf.subarray(a, a + hs), buf.subarray(b, b + hs), swin, hs);
            // }
            // saved.set(buf.subarray(7 * sh + hs, 8 * sh), ov);
            // ```
            saved[..hs].copy_from_slice(&temp[hs..sh]);
            for k in 0..3 {
                let (a, b) = ((4 + k) * sh + hs, (5 + k) * sh);
                fmul_window(
                    &mut saved[hs + k * sh..],
                    &buf[a..a + hs],
                    &buf[b..b + hs],
                    swin,
                    hs,
                );
            }
            saved[ov..ov + hs].copy_from_slice(&buf[7 * sh + hs..8 * sh]);
        }
        WindowSequence::LongStart => {
            // What:
            //     `saved[..ov]` receives the flat middle of `buf` and `saved[ov..ov + hs]` the last short slope tail.
            // Why:
            //     A LONG_START frame has a long rising slope and a short falling slope;
            //     its saved half is flat followed by that short fall.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // saved.set(buf.subarray(l / 2, l / 2 + ov), 0);
            // saved.set(buf.subarray(l - hs, l), ov);
            // ```
            saved[..ov].copy_from_slice(&buf[l / 2..l / 2 + ov]);
            saved[ov..ov + hs].copy_from_slice(&buf[l - hs..l]);
        }
        _ => saved[..l / 2].copy_from_slice(&buf[l / 2..l]),
    }
}
