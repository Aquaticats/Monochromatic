//! What:
//!     Issue #208 check:
//!     the production GA filterbank (`imdct_and_window`) against a straightforward
//!     ISO/IEC 14496-3 section 4.6.11 filterbank written directly from the standard's text.
//!     The oracle uses a direct-formula `f64` inverse MDCT:
//!     `N/2` coefficients to `N` time samples by summing cosines,
//!     the full `2N`-sample window of each window sequence (left half in the previous shape,
//!     right half in the current shape),
//!     and an explicit overlap-add `out[n] = z_cur[n] + z_prev[n + N/2]`.
//!     Every previous-to-current sequence pair (all 16,
//!     legal or not) is tried,
//!     with both shapes on both sides and both frame lengths 1024 and 960.
//! Why:
//!     The production path folds a regular transition into one `fmul_window` call and treats irregular
//!     transitions in a separate function;
//!     this independent implementation proves both paths match the standard at every boundary.
//!     The test comment beside the tolerance says the single-slope shortcut misses by about 1e-2,
//!     so this check catches the issue that prompted it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('every GA window transition matches the ISO overlap-add', () => { ... });
//! ```
#![allow(clippy::cast_possible_truncation, reason = "test data generators")]

/// What:
///     Imports the production types and function under test from `synth.rs`:
///     `SynthIn` describes one frame's inputs,
///     `Windows` builds the four window tables,
///     and `imdct_and_window` is the production GA filterbank.
/// Why:
///     The test drives the same entry point the decoder calls for every AAC-LC frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SynthIn, Windows, imdctAndWindow } from './synth.ts';
/// ```
use crate::decode::synth::{
    SynthIn,
    Windows,
    imdct_and_window,
};
/// What:
///     `WindowSequence` is the enum of the four sequence names,
///     and `EightShort`,
///     `LongStart`,
///     `LongStop`,
///     `OnlyLong` are its variants imported by name so the oracle can build every sequence directly.
/// Why:
///     The test loops over all four sequences for both the previous and the current frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WindowSequence } from './ics.ts';
/// const { EightShort, LongStart, LongStop, OnlyLong } = WindowSequenceNames;
/// ```
use crate::ics::WindowSequence::{
    self,
    EightShort,
    LongStart,
    LongStop,
    OnlyLong,
};
/// What:
///     `PI` is the mathematical constant pi as a 64-bit float (`f64`),
///     imported from the standard library.
/// Why:
///     The direct cosine formula and the sine window both need pi in their angle arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PI = Math.PI;
/// ```
use std::f64::consts::PI;

/// What:
///     `SEQS` lists all four window sequences in one fixed array of length 4,
///     so the nested loops below can try every pair without spelling 16 cases.
///     `[T; N]` is a fixed-size array whose length is known at compile time,
///     the sibling of `Vec<T>` (growable heap array) and `&[T]` (borrowed slice);
///     a plain array keeps the constant iteration order and lets `for prev in SEQS` copy its four values.
/// Why:
///     The oracle must cover all legal and illegal sequence pairs at both frame lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEQS: WindowSequence[] = ['ONLY_LONG', 'LONG_START', 'EIGHT_SHORT', 'LONG_STOP'];
/// ```
const SEQS: [WindowSequence; 4] = [OnlyLong, LongStart, EightShort, LongStop];

/// What:
///     `imdct(spec)` is the direct O(N²) inverse MDCT of the standard:
///     it takes `N/2` spectral coefficients and returns `N` time samples in `f64`,
///     `x[i] = (2/N) * sum_k spec[k] * cos((2*pi/N) * (i + n0) * (k + 0.5))` with `n0 = (N/2 + 1) / 2 = N/4 + 0.5`.
///     For example with `N = 8` and a single nonzero coefficient `spec[1] = 1`,
///     each of the eight outputs is a scaled cosine sample at a different phase.
/// Why:
///     This is the definition from ISO/IEC 14496-3 section 4.6.11.2 before any fast-transform factorization;
///     keeping it in `f64` gives the oracle enough precision to tell a real window or overlap mistake
///     from float rounding in the production `f32` path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdct(spec: number[]): number[] { /* sum cosines in double precision */ }
/// ```
fn imdct(spec: &[f32]) -> Vec<f64> {
    // What:
    //     `n = 2 * spec.len()` is the output length: `spec` holds the `N/2` coefficients.
    //     `n0 = n as f64 / 4.0 + 0.5` is the time shift from the formula.
    // Why:
    //     The shift puts the cosine basis samples at half-sample offsets,
    //     which is what makes the MDCT's time-domain aliasing cancel across the overlap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const n = 2 * spec.length;
    // const n0 = n / 4 + 0.5;
    // ```
    let n = 2 * spec.len();
    let n0 = n as f64 / 4.0 + 0.5; // (N/2 + 1)/2
    // What:
    //     `(0..n).map(|i| { ... }).collect()` builds one output per time index `i`.
    //     Inside, `spec.iter().enumerate()` walks every coefficient `(k, &x)`,
    //     `.map(...)` computes `f64::from(x) * cos(...)`, and `.sum()` adds them in `acc`.
    //     The result is scaled by `2.0 / n as f64`.
    // Why:
    //     This is the literal definition of the inverse transform: one cosine sum per output sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Array.from({ length: n }, (_, i) => {
    //   let acc = 0;
    //   spec.forEach((x, k) => { acc += x * Math.cos((2 * PI / n) * (i + n0) * (k + 0.5)); });
    //   return (2 / n) * acc;
    // });
    // ```
    return (0..n)
        .map(|i| {
            let acc: f64 = spec
                .iter()
                .enumerate()
                .map(|(k, &x)| {
                    return f64::from(x)
                        * (2.0 * PI / n as f64 * (i as f64 + n0) * (k as f64 + 0.5)).cos();
                })
                .sum();
            return 2.0 / n as f64 * acc;
        })
        .collect();
}

/// What:
///     `bessel_i0(x)` computes the modified Bessel function of the first kind,
///     order zero,
///     as the series `sum_{k=0..} (x/2)^(2k) / (k!)^2`.
///     The loop runs at most 60 terms;
///     `term` is multiplied by `x / 2 / k` each step and squared.
/// Why:
///     The Kaiser-Bessel-derived window uses a Bessel function inside its exponent;
///     the oracle recomputes it from the series so the test does not call the production window builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function besselI0(x: number): number { let sum = 1, term = 1; for (let k = 1; k < 60; k++) { term *= x / 2 / k; sum += term * term; } return sum; }
/// ```
fn bessel_i0(x: f64) -> f64 {
    // What:
    //     `let (mut sum, mut term) = (1.0, 1.0)` starts the series with k = 0;
    //     `for k in 1..60` adds the next squared term each step.
    // Why:
    //     The first term of I0 is 1 and each later term is the previous term times `x / (2k)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sum = 1, term = 1;
    // for (let k = 1; k < 60; k++) {
    //   term *= x / 2 / k;
    //   sum += term * term;
    // }
    // return sum;
    // ```
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..60 {
        term *= x / 2.0 / f64::from(k);
        sum += term * term;
    }
    return sum;
}

/// What:
///     `rising(n_win, kbd)` builds the rising half (`n < N/2`) of the length-`N` window of one shape.
///     For the sine shape (`kbd == false`) each sample is `sin(pi / N * (n + 0.5))`.
///     For the KBD shape it computes a cumulative Kaiser window with `alpha` 6.0 for short windows (`N <= 256`)
///     and 4.0 for long windows,
///     then takes the square root of the normalized cumulative sum.
///     `n_win` is a `usize` window length;
///     `kbd` is `bool`,
///     `true` for KBD.
/// Why:
///     The oracle must derive both window shapes independently of `dsp::sine_window` and `dsp::kbd_window`,
///     so a formula or alpha error in the production tables would fail the comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rising(nWin: number, kbd: boolean): number[] { /* sine or cumulative Kaiser curve */ }
/// ```
fn rising(
    n_win: usize,
    kbd: bool,
) -> Vec<f64> {
    // What:
    //     `half = n_win / 2` is the number of rising samples.
    // Why:
    //     The standard stores the rise, and the fall is its mirror.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const half = nWin / 2;
    // ```
    let half = n_win / 2;
    // What:
    //     `if !kbd` returns the sine window samples `sin(pi / n_win * (n + 0.5))` for `n` in `0..half`.
    // Why:
    //     The sine window has a closed form, so it needs no helper function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!kbd) return Array.from({ length: half }, (_, n) => Math.sin(PI / nWin * (n + 0.5)));
    // ```
    if !kbd {
        return (0..half)
            .map(|n| return (PI / n_win as f64 * (n as f64 + 0.5)).sin())
            .collect();
    }
    // What:
    //     `alpha = if n_win <= 256 { 6.0 } else { 4.0 }` picks the Kaiser shape parameter;
    //     `q = n_win as f64 / 4.0` is the half-width of the argument;
    //     `k` holds `bessel_i0(pi * alpha * sqrt(1 - ((p - q) / q)^2))` for `p` in `0..=half`.
    //     `total = k.iter().sum()` sums those weights;
    //     the returned vector is `sqrt(cumulative / total)` over the first `half` samples.
    //     The mutable `acc` accumulates the sum as the iterator runs.
    // Why:
    //     The KBD window's definition is the square root of the normalized cumulative Kaiser window;
    //     this is the direct formula the standard states.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const alpha = nWin <= 256 ? 6.0 : 4.0;
    // const q = nWin / 4;
    // const k = Array.from({ length: half + 1 }, (_, p) => besselI0(PI * alpha * Math.sqrt(1 - ((p - q) / q) ** 2)));
    // const total = k.reduce((a, b) => a + b, 0);
    // let acc = 0;
    // return Array.from({ length: half }, (_, n) => { acc += k[n]; return Math.sqrt(acc / total); });
    // ```
    let alpha = if n_win <= 256 { 6.0 } else { 4.0 };
    let q = n_win as f64 / 4.0;
    let k: Vec<f64> = (0..=half)
        .map(|p| return bessel_i0(PI * alpha * (1.0 - ((p as f64 - q) / q).powi(2)).sqrt()))
        .collect();
    let total: f64 = k.iter().sum();
    let mut acc = 0.0;
    return (0..half)
        .map(|n| {
            acc += k[n];
            return (acc / total).sqrt();
        })
        .collect();
}

/// What:
///     `frame_time(coeffs, l, seq, kbd, prev_kbd)` returns the windowed 2L-sample time signal `z[0..2L]`
///     of one frame of length `l` under the standard's window rules:
///     an EIGHT_SHORT frame places eight short inverse transforms at `ov + w * sh`,
///     with the first rising slope in the previous shape and the rest in the current shape;
///     a long frame applies the full 2L-window whose left half follows `prev_kbd` and right half `kbd`,
///     including the zero and flat regions of LONG_STOP and LONG_START.
/// Why:
///     The overlap-add comparison needs each frame's own windowed output before summing the two frames;
///     building it from `rising()` keeps the oracle independent of the production window tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function frameTime(coeffs: Float32Array, l: number, seq: WindowSequence, kbd: boolean, prevKbd: boolean): number[];
/// ```
fn frame_time(
    coeffs: &[f32],
    l: usize,
    seq: WindowSequence,
    kbd: bool,
    prev_kbd: bool,
) -> Vec<f64> {
    // What:
    //     `sh = l / 8` is the short transform length and `ov = l / 2 - sh / 2` the frame offset of the first short window.
    //     `(ll, lr)` are the long rising halves in previous and current shape;
    //     `(sl, sr)` the short rising halves in previous and current shape.
    //     `z = vec![0f64; 2 * l]` is the 2L-sample windowed output, zero-filled.
    // Why:
    //     A long frame's first half uses the previous shape and its second half the current shape;
    //     the short frame starts at the overlap offset fixed by the standard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sh = l / 8, ov = l / 2 - sh / 2;
    // const ll = rising(2 * l, prevKbd), lr = rising(2 * l, kbd);
    // const sl = rising(2 * sh, prevKbd), sr = rising(2 * sh, kbd);
    // const z = new Float64Array(2 * l);
    // ```
    let sh = l / 8;
    let ov = l / 2 - sh / 2; // 448 / 420
    let (ll, lr) = (rising(2 * l, prev_kbd), rising(2 * l, kbd));
    let (sl, sr) = (rising(2 * sh, prev_kbd), rising(2 * sh, kbd));
    let mut z = vec![0f64; 2 * l];
    // What:
    //     `if seq == EightShort` takes each of the eight short transforms (`w` in `0..8`),
    //     inverse-transforms its `sh` coefficients from `coeffs[w * 128..]` (stride 128),
    //     and adds each of the `sh` samples to `z[ov + w * sh + n]` with the left slope for `n < sh`
    //     and the mirrored right slope for `n >= sh`. The loop returns `z` early.
    // Why:
    //     Eight short windows overlap each other inside one frame,
    //     so their contributions are summed into the same output range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (seq === 'EIGHT_SHORT') {
    //   for (let w = 0; w < 8; w++) {
    //     const y = imdct(coeffs.subarray(w * 128, w * 128 + sh));
    //     const left = w === 0 ? sl : sr;
    //     for (let n = 0; n < y.length; n++) {
    //       const win = n < sh ? left[n] : sr[2 * sh - 1 - n];
    //       z[ov + w * sh + n] += y[n] * win;
    //     }
    //   }
    //   return z;
    // }
    // ```
    if seq == EightShort {
        for w in 0..8 {
            let y = imdct(&coeffs[w * 128..w * 128 + sh]);
            let left = if w == 0 { &sl } else { &sr };
            for (n, &v) in y.iter().enumerate() {
                let win = if n < sh { left[n] } else { sr[2 * sh - 1 - n] };
                z[ov + w * sh + n] += v * win;
            }
        }
        return z;
    }
    // What:
    //     `y = imdct(&coeffs[..l])` transforms one long frame to `2l` samples;
    //     `for (n, zn) in z.iter_mut().enumerate()` walks the output positions and their slot `zn`.
    //     For `n < l` the window is the left half: for LONG_STOP it is 0 before `ov`, the previous short rise
    //     `sl[n - ov]` in `ov..ov + sh`, and 1 after; otherwise it is the previous long rise `ll[n]`.
    //     For `n >= l` (`m = n - l`) it is the right half: for LONG_START it is 1 before `ov`,
    //     the current short fall `sr[sh - 1 - (m - ov)]` in `ov..ov + sh`, and 0 after; otherwise the current long fall `lr[l - 1 - m]`.
    //     `*zn = y[n] * win` stores the weighted sample.
    // Why:
    //     This is the standard's window sequence table written as an if/match:
    //     each long frame's window is one full 2L curve with flat or zero regions at the start and end sequences.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const y = imdct(coeffs.subarray(0, l));
    // for (let n = 0; n < 2 * l; n++) {
    //   let win;
    //   if (n < l) {
    //     if (seq === 'LONG_STOP' && n < ov) win = 0;
    //     else if (seq === 'LONG_STOP' && n < ov + sh) win = sl[n - ov];
    //     else if (seq === 'LONG_STOP') win = 1;
    //     else win = ll[n];
    //   } else {
    //     const m = n - l;
    //     if (seq === 'LONG_START' && m < ov) win = 1;
    //     else if (seq === 'LONG_START' && m < ov + sh) win = sr[sh - 1 - (m - ov)];
    //     else if (seq === 'LONG_START') win = 0;
    //     else win = lr[l - 1 - m];
    //   }
    //   z[n] = y[n] * win;
    // }
    // ```
    let y = imdct(&coeffs[..l]);
    for (n, zn) in z.iter_mut().enumerate() {
        let win = if n < l {
            match seq {
                LongStop if n < ov => 0.0,
                LongStop if n < ov + sh => sl[n - ov],
                LongStop => 1.0,
                _ => ll[n],
            }
        } else {
            let m = n - l;
            match seq {
                LongStart if m < ov => 1.0,
                LongStart if m < ov + sh => sr[sh - 1 - (m - ov)],
                LongStart => 0.0,
                _ => lr[l - 1 - m],
            }
        };
        *zn = y[n] * win;
    }
    return z;
}

/// What:
///     `coeffs(seed)` generates 1024 pseudo-random spectral coefficients for one frame:
///     a linear congruential generator `s = s * 1664525 + 1013904223` produces `u` in about `[-0.5, 0.5]`,
///     scaled by `4.0e6 / (1 + (k % 128) / 16.0)` so the spectrum is broadband and decays with frequency
///     but has repeated peaks every 128 bins.
///     After the 1/32768 output scale,
///     samples peak around 0.5.
/// Why:
///     A deterministic seed makes failures reproducible,
///     and a broadband decaying spectrum exercises low and high frequency bins and all short windows,
///     unlike a single tone that might happen to vanish under one window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coeffs(seed: number): Float32Array { /* LCG and frequency decay */ }
/// ```
fn coeffs(seed: u32) -> Vec<f32> {
    // What:
    //     `let mut s = seed;` holds the generator state, updated by `wrapping_mul` and `wrapping_add`
    //     so overflow is defined without panicking.
    //     `(0..1024).map(|k| ...).collect()` builds the 1024 coefficients.
    //     `(s >> 8) as f32 / (1u32 << 24) as f32 - 0.5` turns the top 24 bits into a signed fraction.
    // Why:
    //     Deterministic pseudo-random coefficients let the test run without a fixture file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let s = seed;
    // return Array.from({ length: 1024 }, (_, k) => {
    //   s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    //   const u = (s >>> 8) / 2 ** 24 - 0.5;
    //   return u * 4e6 / (1 + (k % 128) / 16);
    // });
    // ```
    // Deterministic, broadband, decaying with frequency; peaks O(0.5) after
    // the 1/32768 output scale.
    let mut s = seed;
    return (0..1024)
        .map(|k| {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let u = (s >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
            return u * 4.0e6 / (1.0 + (k % 128) as f32 / 16.0);
        })
        .collect();
}

/// What:
///     `every_transition_matches_iso_overlap_add` runs the production filterbank on two frames (sequence `prev`
///     followed by `cur`) for both frame lengths,
///     all 16 sequence pairs and all four shape combinations.
///     After the second production call `out` holds the overlapped sound of frame B;
///     the oracle sums `(zb[n] + za[n + l]) / 32768.0` and the test asserts the maximum absolute difference
///     is below `1e-5` of full scale,
///     about one third of a 16-bit least significant bit.
///     It also tracks and prints the worst regular and irregular error.
/// Why:
///     This compares the whole window sequence table,
///     both direct and folded paths and both shapes,
///     against the standard's own overlap-add.
///     The tolerance is small enough that the old single-slope shortcut,
///     which missed by about 1e-2,
///     would fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyTransitionMatchesIsoOverlapAdd(): void { /* nested loops and compare */ }
/// ```
#[test]
fn every_transition_matches_iso_overlap_add() {
    // What:
    //     `(ca, cb) = (coeffs(1), coeffs(2))` are two different deterministic spectra,
    //     and `worst_regular` / `worst_irregular` are running maxima of the absolute error,
    //     held as `f64` for the report.
    // Why:
    //     Two different frames are needed to see an overlap between an old and a new spectrum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ca = coeffs(1), cb = coeffs(2);
    // let worstRegular = 0, worstIrregular = 0;
    // ```
    let (ca, cb) = (coeffs(1), coeffs(2));
    let mut worst_regular = 0f64;
    let mut worst_irregular = 0f64;
    // What:
    //     `for l in [1024usize, 960]` runs the whole matrix at both GA frame lengths.
    //     Inside, `Windows::new(l)` builds the production window tables,
    //     and four nested `for` loops iterate `prev` over `SEQS`, `cur` over `SEQS`,
    //     `prev_kbd` and `kbd` over `[false, true]`.
    // Why:
    //     All 16 previous/current sequence pairs and all four shape combinations at both lengths
    //     are the complete state space the filterbank can see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const l of [1024, 960]) {
    //   const w = Windows.new(l);
    //   for (const prev of SEQS) for (const cur of SEQS)
    //     for (const prevKbd of [false, true]) for (const kbd of [false, true]) { ... }
    // }
    // ```
    for l in [1024usize, 960] {
        let w = Windows::new(l);
        for prev in SEQS {
            for cur in SEQS {
                for prev_kbd in [false, true] {
                    for kbd in [false, true] {
                        // What:
                        //     `buf`, `saved` and `out` are fresh zero-filled buffers for this case:
                        //     `buf` is the length-l transform output, `saved` the l/2 overlap state,
                        //     and `out` the length-l PCM output.
                        // Why:
                        //     Each sequence and shape pair starts from the same clean state as the decoder does
                        //     at stream start, so the result is reproducible and independent of the previous case.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const buf = new Float32Array(l), saved = new Float32Array(l / 2), out = new Float32Array(l);
                        // ```
                        let mut buf = vec![0f32; l];
                        let mut saved = vec![0f32; l / 2];
                        let mut out = vec![0f32; l];
                        // What:
                        //     `sa = SynthIn { coeffs: &ca, seq: prev, prev_seq: prev, kbd: prev_kbd, prev_kbd }`
                        //     describes frame A: its left half is irrelevant, only the overlap state it leaves matters.
                        //     `imdct_and_window(&w, l, &sa, &mut buf, &mut saved, &mut out)` runs it once.
                        // Why:
                        //     The first call primes `saved` with frame A's second half,
                        //     exactly as a decoder does before frame B arrives.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const sa = { coeffs: ca, seq: prev, prevSeq: prev, kbd: prevKbd, prevKbd };
                        // imdctAndWindow(w, l, sa, buf, saved, out);
                        // ```
                        // Frame A (`prev`): its own left half is irrelevant;
                        // only the overlap state it leaves matters.
                        let sa = SynthIn {
                            coeffs: &ca,
                            seq: prev,
                            prev_seq: prev,
                            kbd: prev_kbd,
                            prev_kbd,
                        };
                        imdct_and_window(&w, l, &sa, &mut buf, &mut saved, &mut out);
                        // What:
                        //     `sb` describes frame B with `seq: cur`, `prev_seq: prev`, `kbd` and `prev_kbd`;
                        //     the second production call writes frame B's overlapped PCM to `out`.
                        // Why:
                        //     This is the frame whose sound the oracle will compare against.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const sb = { coeffs: cb, seq: cur, prevSeq: prev, kbd, prevKbd };
                        // imdctAndWindow(w, l, sb, buf, saved, out);
                        // ```
                        let sb = SynthIn {
                            coeffs: &cb,
                            seq: cur,
                            prev_seq: prev,
                            kbd,
                            prev_kbd,
                        };
                        imdct_and_window(&w, l, &sb, &mut buf, &mut saved, &mut out);

                        // What:
                        //     `za` and `zb` are the oracle's windowed 2L-sample time signals for frames A and B;
                        //     the error is the maximum over `n` in `0..l` of `|out[n] - (zb[n] + za[n + l]) / 32768|`.
                        //     `f64::from(out[n])` widens the production `f32` sample to double precision for the subtraction.
                        // Why:
                        //     The second frame's audible samples are its own first half plus frame A's second half,
                        //     divided by the same 32768 the production transform used.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const za = frameTime(ca, l, prev, prevKbd, prevKbd);
                        // const zb = frameTime(cb, l, cur, kbd, prevKbd);
                        // const err = Math.max(...Array.from({ length: l }, (_, n) => Math.abs(out[n] - (zb[n] + za[n + l]) / 32768)));
                        // ```
                        let za = frame_time(&ca, l, prev, prev_kbd, prev_kbd);
                        let zb = frame_time(&cb, l, cur, kbd, prev_kbd);
                        let err = (0..l)
                            .map(|n| {
                                let want = (zb[n] + za[n + l]) / 32768.0;
                                return (f64::from(out[n]) - want).abs();
                            })
                            .fold(0f64, f64::max);
                        // What:
                        //     `regular` is true when the previous frame ends with a long slope iff the current frame
                        //     starts with one, matching the production branch;
                        //     the error updates `worst_regular` or `worst_irregular`.
                        //     `assert!(err < 1e-5, ...)` fails with the lengths, sequences, shapes and error otherwise.
                        // Why:
                        //     Separating regular and irregular worst errors shows which path dominates the residual error,
                        //     and the assertion pins the standard's overlap-add as the reference.
                        // Gotcha:
                        //     1e-5 of full scale is a third of one 16-bit LSB;
                        //     the single-slope shortcut misses by about 1e-2 here, so a regression of issue #208 fails this test.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const regular = isLongEnd(prev) === (cur === 'ONLY_LONG' || cur === 'LONG_START');
                        // if (regular) worstRegular = Math.max(worstRegular, err); else worstIrregular = Math.max(worstIrregular, err);
                        // assert(err < 1e-5, `l=${l} ${prev}(kbd=${prevKbd}) -> ${cur}(kbd=${kbd}): max err ${err}`);
                        // ```
                        let regular = matches!(prev, OnlyLong | LongStop)
                            == matches!(cur, OnlyLong | LongStart);
                        if regular {
                            worst_regular = worst_regular.max(err);
                        } else {
                            worst_irregular = worst_irregular.max(err);
                        }
                        // 1e-5 of full scale is a third of one 16-bit LSB;
                        // the single-slope shortcut misses by ~1e-2 here.
                        assert!(
                            err < 1e-5,
                            "l={l} {prev:?}(kbd={prev_kbd}) -> {cur:?}(kbd={kbd}): max err {err:e}"
                        );
                    }
                }
            }
        }
    }
    // What:
    //     `eprintln!("worst |err|: regular {worst_regular:e}, irregular {worst_irregular:e}")`
    //     prints the two running maxima to test standard error for a human reading the log.
    // Why:
    //     A passing run still reports how close the two paths came to the tolerance,
    //     so a future change that nearly doubles the error is visible before it fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(`worst |err|: regular ${worstRegular}, irregular ${worstIrregular}`);
    // ```
    eprintln!("worst |err|: regular {worst_regular:e}, irregular {worst_irregular:e}");
}
