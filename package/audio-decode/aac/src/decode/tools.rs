//! Spectral tools applied between dequantisation and synthesis:
//! M/S and intensity stereo,
//! TNS (synthesis filter,
//! and the analysis form LTP needs),
//! AAC-Main backward-adaptive prediction,
//! and channel coupling.
//!
//! What:
//!     These are the operations AAC applies to a channel's dequantised
//!     spectrum before the inverse transform:
//!     mid/side (M/S) stereo recovers
//!     left and right from a couple's sum-like and difference-like channels,
//!     intensity stereo copies one channel into the right channel's
//!     high-frequency bands at a signed scale,
//!     TNS filters the spectrum along frequency (all-pole for decoding,
//!     its
//!     moving-average inverse for LTP's prediction input),
//!     AAC-Main backward-adaptive prediction adds a lattice predictor's
//!     output per spectral line,
//!     and coupling adds a coupling channel's scaled spectrum or time signal
//!     into its target channels.
//! Why:
//!     A single-channel decoder only has to dequantise and transform;
//!     the
//!     tools are what make a stereo couple,
//!     a TNS-coded frame,
//!     a Main-profile
//!     stream or a coupled multichannel program decode to the same sound as
//!     the reference decoder.
//!     Keeping the tools in one file lets the frame
//!     reader call them at the exact point each tool belongs in the pipeline
//!     (M/S and intensity after both channels are dequantised,
//!     prediction
//!     before intensity,
//!     TNS and coupling just before synthesis).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function applyMs(ics, msMask, c0, c1): void;
//! function applyIs(ics1, msPresent, msMask, c0, c1): void;
//! function applyTns(coef, tns, ics, decode): void;
//! function applyPrediction(ics, sfIndex, coeffs, ps, initialized): void;
//! function applyDependentCoupling(cceIcs, cce, gains, target): void;
//! ```

/// What:
///     `ChannelData` is one channel's dequantised payload (band types,
///     scalefactors and the coefficient spectrum);
///     `Ics` is its block layout
///     and TNS/prediction side information;
///     `Tns` is the parsed filter lists.
/// Why:
///     Every tool in this file reads the block layout and the channel
///     spectrum;
///     the channel module owns those records,
///     and the tools only
///     transform the arrays in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ChannelData, Ics, Tns } from './channel.ts';
/// ```
use super::channel::{
    ChannelData,
    Ics,
    Tns,
};
/// What:
///     The two intensity-stereo band markers `INTENSITY_HCB` (15,
///     positive
///     copy) and `INTENSITY_HCB2` (14,
///     negative copy),
///     and the noise marker
///     `NOISE_HCB` (13) which M/S must leave alone.
/// Why:
///     `apply_is` detects the right channel's intensity bands by their
///     marker,
///     and `apply_ms` skips every band whose marker is at or above
///     `NOISE_HCB` because M/S on a noise band means noise correlation,
///     not a
///     mid/side rotation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { INTENSITY_HCB, INTENSITY_HCB2, NOISE_HCB } from '../codebook.ts';
/// ```
use crate::codebook::{
    INTENSITY_HCB,
    INTENSITY_HCB2,
    NOISE_HCB,
};
/// What:
///     `WindowSequence` is the block-shape enum;
///     `apply_prediction` compares
///     it with `EightShort` to reset the predictors for short blocks.
/// Why:
///     Main prediction is defined for long windows only;
///     an eight-short block
///     clears predictor state rather than predicting short-window lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { WindowSequence } from '../ics.ts';
/// ```
use crate::ics::WindowSequence;
/// What:
///     `AAC_PRED_SFB_MAX` is the highest scalefactor band Main prediction
///     predicts at each sampling-frequency index (for example 40 at 44.1 kHz,
///     33 at 96 kHz).
/// Why:
///     `apply_prediction` stops its band loop at this per-rate limit and at
///     the block's actual band count,
///     whichever is smaller,
///     so a stream's
///     `max_sfb` cannot drive prediction into bands the profile excludes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { AAC_PRED_SFB_MAX } from '../tables_ext.ts';
/// ```
use crate::tables_ext::AAC_PRED_SFB_MAX;

/// What:
///     `apply_ms` undoes mid/side stereo coding (ISO/IEC 14496-3 §4.6.8.1)
///     on a common-window channel pair:
///     for every group-band whose `ms_mask`
///     bit is set and whose two bands are below the noise marker
///     (`band_type < NOISE_HCB`,
///     so zero and ordinary codebook bands),
///     it replaces the pair `(m, s)` with
///     `c0 = m + s` and `c1 = m - s`.
/// Why:
///     M/S coding stores one mid channel (similar to left + right) and one
///     side channel (similar to left - right);
///     decoding recovers left and
///     right with one add and one subtract per coefficient.
///     For example
///     m = 3.0 and s = 1.0 give left = 4.0 and right = 2.0.
///     Bands carrying
///     perceptual noise or intensity markers are skipped because on those
///     bands the mask means shared noise,
///     not a rotation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyMs(ics: Ics, msMask: boolean[], c0: ChannelData, c1: ChannelData): void {
///   for (const [g, glen] of groups(ics.info)) for (let sfb = 0; sfb < maxSfb; sfb++) {
///     if (msMask[g*maxSfb+sfb] && c0.bandType[idx] < 13 && c1.bandType[idx] < 13)
///       for (const w of windows) for (let i = base+s; i < base+e; i++) {
///         const [m, sd] = [c0.coeffs[i], c1.coeffs[i]]; c0.coeffs[i] = m + sd; c1.coeffs[i] = m - sd;
///       }
///   }
/// }
/// ```
pub fn apply_ms(
    ics: &Ics,
    ms_mask: &[bool],
    c0: &mut ChannelData,
    c1: &mut ChannelData,
) {
    // `ics.info` is the pair's shared block layout.
    let info = &ics.info;
    // `max_sfb` is the number of coded bands per group.
    let max_sfb = info.max_sfb as usize;
    // `wbase` counts completed windows so group g's first window index is it.
    let mut wbase = 0usize;
    // Visit every group with its window count and group index.
    for (g, &group_len) in info
        .window_group_length
        .iter()
        .enumerate()
        .take(info.num_window_groups)
    {
        // `as usize` widens the per-group window count.
        let glen = group_len as usize;
        // Every band of the group shares the mask row.
        for sfb in 0..max_sfb {
            // Flattened group-band index.
            let idx = g * max_sfb + sfb;
            // Apply M/S only when the mask bit is set and neither band is a
            // noise or intensity marker (`band_type < NOISE_HCB` covers 0 and
            // codebooks 1..=12; a zero band contributes zeros either way).
            if ms_mask[idx] && c0.band_type[idx] < NOISE_HCB && c1.band_type[idx] < NOISE_HCB {
                // `(s, e)` are the band's coefficient boundaries.
                let (s, e) = (ics.swb[sfb] as usize, ics.swb[sfb + 1] as usize);
                // Each window in the group repeats the band.
                for w in 0..glen {
                    // Base offset of window w (128 coefficients per window).
                    let base = (wbase + w) * 128;
                    // Visit every coefficient of the band slice.
                    for i in base + s..base + e {
                        // `(m, sd)` copies the two channel coefficients before
                        // either is overwritten.
                        let (m, sd) = (c0.coeffs[i], c1.coeffs[i]);
                        // Left = mid + side.
                        c0.coeffs[i] = m + sd;
                        // Right = mid - side.
                        c1.coeffs[i] = m - sd;
                    }
                }
            }
        }
        // Advance past this group's windows.
        wbase += glen;
    }
}

/// What:
///     `apply_is` rebuilds the right channel's intensity-stereo bands
///     (ISO/IEC 14496-3 §4.6.8.2.3) from the left channel:
///     for every band of `c1` whose band type is `INTENSITY_HCB` or
///     `INTENSITY_HCB2`,
///     it writes
///     `c1 = sign * 2^(-pos/4) * c0` over the band's coefficients.
///     The sign is positive for `INTENSITY_HCB`,
///     negative for
///     `INTENSITY_HCB2`,
///     and flips again for bands whose `ms_mask` bit is set
///     when M/S is present.
/// Why:
///     At high frequencies stereo image width matters more than exact
///     waveform,
///     so the encoder sends only an intensity position instead of
///     the right channel's coefficients.
///     Example:
///     position 4 gives a scale of
///     `2^(-1) = 0.5`;
///     `INTENSITY_HCB` with M/S on that band gives +0.5,
///     `INTENSITY_HCB2` gives -0.5,
///     and with the M/S sign flip they swap.
///     `ics1` and the `c0` coefficients carry the pair's layout and source
///     spectrum,
///     and only `c1` is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyIs(ics1: Ics, msPresent: boolean, msMask: boolean[], c0: ChannelData, c1: ChannelData): void {
///   for each group-band of c1 where bandType is 14 or 15:
///     let c = bandType === 15 ? +1 : -1;
///     if (msPresent && msMask[idx]) c = -c;
///     const scale = c * 2 ** (-0.25 * c1.sfo[idx]);
///     for each coefficient: c1.coeffs[i] = scale * c0.coeffs[i];
/// }
/// ```
pub fn apply_is(
    ics1: &Ics,
    ms_present: bool,
    ms_mask: &[bool],
    c0: &ChannelData,
    c1: &mut ChannelData,
) {
    // The right channel's ICS supplies the shared band layout.
    let info = &ics1.info;
    // Number of coded bands per group.
    let max_sfb = info.max_sfb as usize;
    // `wbase` counts completed windows.
    let mut wbase = 0usize;
    // Visit groups and their bands.
    for (g, &group_len) in info
        .window_group_length
        .iter()
        .enumerate()
        .take(info.num_window_groups)
    {
        // `as usize` widens the per-group window count.
        let glen = group_len as usize;
        // Every band of this group.
        for sfb in 0..max_sfb {
            // Flattened group-band index.
            let idx = g * max_sfb + sfb;
            // The right channel's band type decides whether the band is intensity-coded.
            let bt = c1.band_type[idx];
            // Only the two intensity markers rebuild the band from c0.
            if bt == INTENSITY_HCB || bt == INTENSITY_HCB2 {
                // `c: f32` starts at +1 for INTENSITY_HCB (15) and -1 for
                // INTENSITY_HCB2 (14); the annotation names the float type.
                let mut c: f32 = if bt == INTENSITY_HCB { 1.0 } else { -1.0 };
                // Under M/S the intensity sign is inverted for bands in the
                // M/S mask; `get(idx).copied().unwrap_or(false)` reads the mask
                // bit safely for a possibly shorter mask (outside the mask is
                // false).
                if ms_present && ms_mask.get(idx).copied().unwrap_or(false) {
                    // Flip the sign for an M/S-coded intensity band.
                    c = -c;
                }
                // `2f32.powf(-0.25 * position)` is the amplitude scale
                // (`as f32` converts the signed position to float); multiply
                // by the sign `c`.
                let scale = c * 2f32.powf(-0.25 * c1.sfo[idx] as f32);
                // `(s, e)` are the band's coefficient boundaries.
                let (s, e) = (ics1.swb[sfb] as usize, ics1.swb[sfb + 1] as usize);
                // Repeat the band in every window of the group.
                for w in 0..glen {
                    // Base offset of window w.
                    let base = (wbase + w) * 128;
                    // Copy the scaled left-channel band into the right.
                    for i in base + s..base + e {
                        // `c0` is borrowed read-only; `c1` is written in place.
                        c1.coeffs[i] = scale * c0.coeffs[i];
                    }
                }
            }
        }
        // Advance past this group's windows.
        wbase += glen;
    }
}

/// What:
///     `apply_tns` applies one channel's TNS filters (ISO/IEC 14496-3
///     §4.6.9.3) to its spectrum,
///     or its analysis form.
///     With `decode = true` each filter runs the all-pole synthesis filter
///     `y[n] = x[n] - sum(lpc[i] * y[n - i])` over the coefficients of its
///     band span,
///     starting from the low-frequency end when `direction` is
///     false and from the high-frequency end when true.
///     With `decode = false` it runs the matching moving-average analysis
///     filter `y[n] = x[n] + sum(lpc[i] * x[n - i])` using a short history
///     array,
///     which is what LTP applies to its predicted time signal.
/// Why:
///     TNS shapes where quantisation noise lands in time:
///     the all-pole
///     synthesis filter extends encoded transients' noise over neighbouring
///     samples,
///     where it is masked.
///     The filter order is bounded by the
///     profile (at most 20,
///     and 21 history slots),
///     and `ics.tns_max_bands`
///     caps the span to the bands where TNS is defined so a corrupt filter
///     cannot reach the uncoded tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyTns(coef: number[], tns: Tns, ics: Ics, decode: boolean): void {
///   const mmm = Math.min(ics.tnsMaxBands, ics.info.maxSfb);
///   if (mmm === 0 || tns.windows.length !== ics.info.numWindows) return;
///   for each window w, filter f (top..bottom band range):
///     if (decode) for m in 0..size: y = coef[p] - sum_{i<=min(m,order)} coef[p-i*inc]*lpc[i]; coef[p] = y; p += inc;
///     else for m in 0..size: y = coef[p] + sum tmp[i]*lpc[i]; coef[p] = y; shift tmp; p += inc;
/// }
/// ```
pub fn apply_tns(
    coef: &mut [f32],
    tns: &Tns,
    ics: &Ics,
    decode: bool,
) {
    // `ics.info` supplies band boundaries, window count and max_sfb.
    let info = &ics.info;
    // `mmm` is the highest band a TNS filter may reach: the profile's limit
    // clipped to the block's coded band count.
    let mmm = (ics.tns_max_bands as usize).min(info.max_sfb as usize);
    // TNS data is only meaningful against the window layout it was parsed
    // for; no bands or a stale window count means nothing to filter.
    if mmm == 0 || tns.windows.len() != info.num_windows {
        // Leave the spectrum untouched.
        return;
    }
    // `enumerate` gives the window index `w` (its coefficient base is
    // `w * 128`) and each window's filter list.
    for (w, filters) in tns.windows.iter().enumerate() {
        // `bottom` starts above the highest band; each filter steps it down
        // by its band length, so filters cover the top bands downward.
        let mut bottom = info.num_swb;
        // Each filter in this window is applied in order.
        for f in filters {
            // `top` is the bottom of the previous (higher) filter, or the
            // window's top band for the first filter.
            let top = bottom;
            // `saturating_sub` stops at 0 instead of wrapping when a corrupt
            // length exceeds the remaining bands.
            bottom = top.saturating_sub(f.length);
            // `order` is the number of taps; order 0 skips the filter.
            let order = f.order;
            // An order-0 filter entry still occupies syntax bits but filters nothing.
            if order == 0 {
                // Next filter (if any).
                continue;
            }
            // `start` and `end` are the coefficient range: band boundaries at
            // `bottom` and `top`, each clipped to `mmm` so the filter cannot
            // enter bands where TNS is undefined.
            let start = ics.swb[bottom.min(mmm)] as usize;
            let end = ics.swb[top.min(mmm)] as usize;
            // An empty span has nothing to filter.
            if end <= start {
                // Next filter.
                continue;
            }
            // `size` is the number of coefficients in the span.
            let size = end - start;
            // `p` is the current coefficient index, moved by `inc` (+1 upward
            // or -1 downward) so `direction` chooses the traversal order.
            // `isize` is signed because downward `p += inc` subtracts and
            // because `p - i * inc` must be computed signed before the index
            // cast.
            let (mut p, inc): (isize, isize) = if f.direction {
                // High-to-low traversal starts at the top coefficient `end - 1`.
                ((end - 1) as isize, -1)
            } else {
                // Low-to-high traversal starts at `start`.
                (start as isize, 1)
            };
            // `w * 128` offsets the traversal into this window of the
            // 1024-coefficient spectrum; `as isize` keeps it signed.
            p += (w * 128) as isize;
            // Synthesis mode: all-pole recursive filter over the coefficients.
            if decode {
                // `m` counts processed coefficients from the starting edge.
                for m in 0..size {
                    // `y` starts as this coefficient's input value.
                    let mut y = coef[p as usize];
                    // `i` runs from 1 to the smaller of already seen
                    // coefficients and the filter order; `1..=...` is an
                    // inclusive range.
                    for i in 1..=m.min(order) {
                        // Subtract `lpc[i] * y[n - i]`: `p - i * inc` steps
                        // back into already filtered samples; the signed
                        // arithmetic picks the neighbour on the traversal side.
                        y -= coef[(p - i as isize * inc) as usize] * f.lpc[i];
                    }
                    // Write the filtered value back in place.
                    coef[p as usize] = y;
                    // Advance to the next coefficient.
                    p += inc;
                }
            } else {
                // `tmp` is a fixed 21-slot history (the largest filter order
                // is 20, plus slot 0 for the current sample); `[0f32; 21]`
                // is an inline zero array on the stack.
                let mut tmp = [0f32; 21];
                // `m` counts processed coefficients.
                for m in 0..size {
                    // `tmp[0]` holds the current input sample; `coef[p]` reads
                    // it before `y` starts from it.
                    tmp[0] = coef[p as usize];
                    // `y` starts as the input sample and accumulates the
                    // moving-average prediction.
                    let mut y = coef[p as usize];
                    // `i` runs from 1 to the smaller of already seen samples
                    // and the filter order.
                    for i in 1..=m.min(order) {
                        // Add `lpc[i] * x[n - i]` (the analysis form's plus
                        // sign and the history in `tmp`).
                        y += tmp[i] * f.lpc[i];
                    }
                    // Store the analysis-filtered value.
                    coef[p as usize] = y;
                    // Shift the history right one slot so `tmp[i]` is the
                    // sample `i` steps back next time; `(1..=order).rev()`
                    // walks downward so each write reads a not-yet-moved slot.
                    for i in (1..=order).rev() {
                        // Copy the previous slot into slot i.
                        tmp[i] = tmp[i - 1];
                    }
                    // Advance to the next coefficient.
                    p += inc;
                }
            }
        }
    }
}

/// What:
///     `PredState` is the state of one AAC-Main backward-adaptive lattice
///     predictor stage (ISO/IEC 14496-3 §4.6.7):
///     `r0` and `r1` are the last
///     two residual values (one and two steps back),
///     `cor0` and `cor1` the
///     exponentially decayed correlations for the two predictor stages,
///     and
///     `var0` and `var1` their exponentially decayed signal variances.
/// Why:
///     AAC Main predicts a spectral coefficient from the two previous
///     coefficients' prediction errors with two reflection coefficients
///     `k1 = cor0 / var0` and `k2 = cor1 / var1`,
///     adapting the state every
///     line as the block is scanned.
///     One `PredState` is kept per spectral
///     line across frames (672 at most) so the predictor learns from earlier
///     blocks.
///     `#[derive(Clone, Copy)]` lets the small six-float record be
///     copied into the predictor array and reset by value.
///     The state updates pass through the reference decoder's float16-like
///     rounding (`flt16_*`),
///     which keeps only the high 16 bits of each float
///     word so predictor output matches the reference bit for bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PredState = { r0: number; r1: number; cor0: number; cor1: number; var0: number; var1: number };
/// ```
#[derive(Clone, Copy)]
pub struct PredState {
    /// What:
    ///     `r0: f32` is the previous predicted-error residual (one line
    ///     back in the spectrum,
    ///     kept across frames).
    /// Why:
    ///     The predictor's first stage multiplies it by `k1` to form the
    ///     prediction;
    ///     after each line it is updated to `a * e0` where `e0`
    ///     is the latest residual.
    ///     `f32` is the decoder's float type (the sibling `f64` is unused by
    ///     this crate's kernels);
    ///     the reference's high-16-bit float rounding
    ///     functions below keep the updates reproducible.
    r0: f32,
    /// What:
    ///     `r1: f32` is the residual two lines back (the second predictor
    ///     stage's input).
    /// Why:
    ///     `k2 * r1` is the second half of the two-stage lattice prediction;
    ///     it is updated from `r0` and the first stage's error `e1`.
    r1: f32,
    /// What:
    ///     `cor0: f32` is the exponentially decayed correlation of the first
    ///     stage (`alpha * cor0 + r0 * e0`).
    /// Why:
    ///     `cor0 / var0` is the first reflection coefficient `k1`;
    ///     updating it
    ///     from each line lets the predictor follow the spectrum's local
    ///     periodicity without sending coefficients.
    cor0: f32,
    /// What:
    ///     `cor1: f32` is the same correlation for the second stage.
    /// Why:
    ///     `cor1 / var1` gives `k2`,
    ///     the second-stage coefficient used with
    ///     `r1`.
    cor1: f32,
    /// What:
    ///     `var0: f32` is the first stage's exponentially decayed variance
    ///     (`alpha * var0 + 0.5 * (r0^2 + e0^2)`),
    ///     starting at 1.0.
    /// Why:
    ///     It normalises `cor0` and must stay above 1.0 before prediction is
    ///     trusted (`predict` returns `k1 = 0` when `var0 <= 1.0`,
    ///     preventing a
    ///     division blow-up at silence);
    ///     the default 1.0 keeps the first
    ///     frame neutral.
    var0: f32,
    /// What:
    ///     `var1: f32` is the second stage's variance,
    ///     also starting at 1.0.
    /// Why:
    ///     It normalises `cor1` for `k2` and has the same guard against
    ///     dividing by a small variance.
    var1: f32,
}

/// What:
///     `impl Default for PredState` gives a neutral predictor state:
///     zero residuals and correlations,
///     and variance 1.0 for both stages.
/// Why:
///     Every new channel or reset predictor must start with no predicted
///     value and with `var0 = var1 = 1.0` so the `var > 1.0` guard disables
///     prediction until the spectrum supplies real energy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultPredState(): PredState { return { r0: 0, r1: 0, cor0: 0, cor1: 0, var0: 1, var1: 1 }; }
/// ```
impl Default for PredState {
    /// What:
    ///     `PredState::default()` returns the neutral state above.
    /// Why:
    ///     `apply_prediction` fills the predictor array with it on first use
    ///     and resets selected lines to it on a predictor reset group.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultPredState(): PredState { /* fields as on the struct */ }
    /// ```
    fn default() -> Self {
        // `Self { ... }` builds the six-field record; the variance fields are
        // 1.0 rather than 0.0 to avoid a zero denominator.
        return Self {
            r0: 0.0,
            r1: 0.0,
            cor0: 0.0,
            cor1: 0.0,
            var0: 1.0,
            var1: 1.0,
        };
    }
}

/// What:
///     `flt16_round` rounds a float to the reference decoder's 16-bit float
///     precision:
///     it keeps the sign,
///     exponent and top seven mantissa bits of
///     the 32-bit word (`& 0xFFFF_0000`),
///     rounding the dropped low 16 bits
///     half up by adding `0x0000_8000` before masking.
/// Why:
///     AAC-Main prediction's arithmetic must match the reference decoder bit
///     for bit;
///     that implementation truncates or rounds predictor state to a
///     16-bit float word before storing it.
///     An `f32` word has a sign bit,
///     an
///     8-bit exponent and 23 mantissa bits in its low bits,
///     so clearing the
///     low 16 bits discards most mantissa precision while keeping the
///     exponent range;
///     the reference's predictor and a plain `f32` predictor
///     would drift apart at the last places if these steps were omitted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flt16Round(x: number): number {
///   const bits = f32ToBits(x); return bitsToF32((bits + 0x8000) & 0xFFFF0000);
/// }
/// ```
#[inline]
fn flt16_round(x: f32) -> f32 {
    // `x.to_bits()` exposes the 32-bit layout; `wrapping_add(0x8000)` adds
    // the rounding half; `& 0xFFFF_0000` clears the low 16 bits; `from_bits`
    // reinterprets the word as a float.
    return f32::from_bits((x.to_bits().wrapping_add(0x0000_8000)) & 0xFFFF_0000);
}
/// What:
///     `flt16_even` rounds a float to the same 16-bit float precision with
///     round-to-nearest-even on exact ties:
///     it adds `0x7FFF` plus the lowest
///     kept bit before masking off the low 16 bits.
/// Why:
///     The reference predictor uses this form for the reciprocal terms
///     `a / var`;
///     round-to-even removes the small upward bias that
///     `flt16_round` has on exact ties,
///     matching the reference's arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flt16Even(x: number): number {
///   const bits = f32ToBits(x); return bitsToF32((bits + 0x7FFF + (bits & 1)) & 0xFFFF0000);
/// }
/// ```
#[inline]
fn flt16_even(x: f32) -> f32 {
    // `i` is the bit pattern; `i & 1` is the lowest kept mantissa bit,
    // `wrapping_add` adds the half-less tie-breaker, and the mask clears the
    // low 16 bits so ties round to the even kept bit.
    let i = x.to_bits();
    return f32::from_bits(i.wrapping_add(0x0000_7FFF).wrapping_add(i & 1) & 0xFFFF_0000);
}
/// What:
///     `flt16_trunc` truncates a float to 16-bit float precision by clearing
///     its low 16 bits.
/// Why:
///     The correlation and variance updates in `predict` keep their state in
///     the reference's truncated 16-bit-word form;
///     using truncation there
///     matches the reference's bit-exact predictor output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flt16Trunc(x: number): number { return bitsToF32(f32ToBits(x) & 0xFFFF0000); }
/// ```
#[inline]
fn flt16_trunc(x: f32) -> f32 {
    // `& 0xFFFF_0000` keeps sign, exponent and the top 7 mantissa bits (the
    // low 16 bits of the 32-bit word hold the bottom 16 mantissa bits).
    return f32::from_bits(x.to_bits() & 0xFFFF_0000);
}

/// What:
///     `predict` runs one spectral line through one two-stage lattice
///     predictor:
///     it computes the prediction `pv = k1 * r0 + k2 * r1` with
///     reflection coefficients derived from the stored correlations and
///     variances,
///     adds `pv` to `*coef` when `output_enable` is true,
///     and then
///     updates the residuals,
///     correlations and variances with the reference's
///     16-bit-mantissa rounding.
/// Why:
///     AAC-Main prediction is backward-adaptive:
///     the decoder learns the
///     spectral envelope's short-term correlation while scanning the block,
///     so no predictor coefficients are sent.
///     The alpha = 0.90625 leak makes
///     the state forget old lines,
///     a = 0.953125 scales the residual history,
///     and the `var > 1.0` guard avoids division when a predictor stage has
///     almost no energy.
///     `k1`/`k2` use `flt16_even(a / var)` to reproduce the
///     reference's rounding exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function predict(ps: PredState, coef: { value: number }, outputEnable: boolean): void {
///   const a = 0.953125, alpha = 0.90625;
///   const k1 = ps.var0 > 1 ? ps.cor0 * flt16Even(a / ps.var0) : 0;
///   const k2 = ps.var1 > 1 ? ps.cor1 * flt16Even(a / ps.var1) : 0;
///   const pv = flt16Round(k1 * ps.r0 + k2 * ps.r1);
///   if (outputEnable) coef.value += pv;
///   const e0 = coef.value; const e1 = e0 - k1 * ps.r0;
///   ps.cor1 = flt16Trunc(alpha * ps.cor1 + ps.r1 * e1);
///   ps.var1 = flt16Trunc(alpha * ps.var1 + 0.5 * (ps.r1**2 + e1**2));
///   ps.cor0 = flt16Trunc(alpha * ps.cor0 + ps.r0 * e0);
///   ps.var0 = flt16Trunc(alpha * ps.var0 + 0.5 * (ps.r0**2 + e0**2));
///   ps.r1 = flt16Trunc(a * (ps.r0 - k1 * e0)); ps.r0 = flt16Trunc(a * e0);
/// }
/// ```
#[inline]
fn predict(
    ps: &mut PredState,
    coef: &mut f32,
    output_enable: bool,
) {
    // Adaptation factor `a` for the residual history; 0.953125 = 61/64.
    let a = 0.953125f32;
    // Decay factor `alpha` for correlations and variances; 0.90625 = 29/32.
    let alpha = 0.90625f32;
    // Copy the six state fields into locals so the update below can read the
    // old values while writing new ones; this is by-value copying of floats.
    let (r0, r1, cor0, cor1, var0, var1) = (ps.r0, ps.r1, ps.cor0, ps.cor1, ps.var0, ps.var1);
    // First reflection coefficient: correlation over variance times the
    // adapted `a`, rounded to 16-bit mantissa; zero when variance is too small.
    let k1 = if var0 > 1.0 {
        // `flt16_even` rounds `a / var0` to the reference precision.
        cor0 * flt16_even(a / var0)
    } else {
        // Variance guard: no prediction when the stage has negligible energy.
        0.0
    };
    // Second reflection coefficient from the second stage's correlation and variance.
    let k2 = if var1 > 1.0 {
        // Same guarded reciprocal for stage two.
        cor1 * flt16_even(a / var1)
    } else {
        // Guarded zero for stage two.
        0.0
    };
    // The two-stage prediction: each residual weighted by its stage coefficient,
    // rounded to 16-bit mantissa.
    let pv = flt16_round(k1 * r0 + k2 * r1);
    // Only bands flagged for Main prediction add the prediction to the
    // spectrum; unflagged lines still update the predictor state.
    if output_enable {
        // `*coef += pv` adds the prediction in place through the mutable borrow.
        *coef += pv;
    }
    // `e0` is the current coefficient value after any addition.
    let e0 = *coef;
    // `e1` is the first stage's error: current value minus the first stage's
    // contribution.
    let e1 = e0 - k1 * r0;
    // Update stage-two correlation: leak old correlation, add r1 * e1, truncate.
    ps.cor1 = flt16_trunc(alpha * cor1 + r1 * e1);
    // Update stage-two variance: leak old variance, add half the squared
    // residual and error, truncate.
    ps.var1 = flt16_trunc(alpha * var1 + 0.5 * (r1 * r1 + e1 * e1));
    // Update stage-one correlation with r0 * e0.
    ps.cor0 = flt16_trunc(alpha * cor0 + r0 * e0);
    // Update stage-one variance with half the squared residuals.
    ps.var0 = flt16_trunc(alpha * var0 + 0.5 * (r0 * r0 + e0 * e0));
    // Shift the residual history: r1 becomes the adapted first-stage error and
    // r0 the adapted current value.
    ps.r1 = flt16_trunc(a * (r0 - k1 * e0));
    ps.r0 = flt16_trunc(a * e0);
}

/// What:
///     `apply_prediction` runs AAC-Main frequency-domain prediction
///     (ISO/IEC 14496-3 §4.6.7) over one channel's spectrum:
///     on the first
///     frame it initialises all predictor states,
///     then for every long-window
///     band up to the sampling rate's limit it calls `predict` on each line
///     (adding the prediction when the band is flagged),
///     and finally resets
///     the lines selected by `predictor_reset_group` (every 30th line
///     starting at group - 1).
///     An eight-short block resets all predictors and
///     predicts nothing.
/// Why:
///     Main's backward predictor carries state across frames per spectral
///     line;
///     the reset group lets an encoder clear predictor history at a
///     known spacing so a decoder recovering from a damaged frame stays in
///     step.
///     The `k < ps.len()` and band-count guards keep a corrupt `max_sfb`
///     from indexing outside the predictor array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyPrediction(ics: Ics, sfIndex: number, coeffs: number[], ps: PredState[], initialized: { value: boolean }): void {
///   if (!initialized.value) { ps.fill(defaultPredState()); initialized.value = true; }
///   if (ics.info.windowSequence !== WindowSequence.EightShort) {
///     const n = AAC_PRED_SFB_MAX[sfIndex];
///     for (let sfb = 0; sfb < Math.min(n, ics.swb.length - 1); sfb++) {
///       const used = ics.predictorPresent && ics.predictionUsed[sfb];
///       for (let k = ics.swb[sfb]; k < ics.swb[sfb+1]; k++) if (k < ps.length) predict(ps[k], { value: coeffs[k] }, used);
///     }
///     if (ics.predictorResetGroup > 0) for (let i = ics.predictorResetGroup - 1; i < ps.length; i += 30) ps[i] = defaultPredState();
///   } else ps.fill(defaultPredState());
/// }
/// ```
pub fn apply_prediction(
    ics: &Ics,
    sf_index: u8,
    coeffs: &mut [f32],
    ps: &mut [PredState],
    initialized: &mut bool,
) {
    // First frame for this channel: start every line from the neutral state
    // and remember that the array is now valid.
    if !*initialized {
        // `ps.fill(...)` overwrites every element with a copy of the default
        // predictor; `*initialized` reads/writes the flag through its borrow.
        ps.fill(PredState::default());
        // Mark the array initialised so later frames keep accumulated state.
        *initialized = true;
    }
    // Long windows predict; an eight-short block has no prediction and clears
    // stale long-window state instead.
    if ics.info.window_sequence != WindowSequence::EightShort {
        // `as usize` widens the rate's highest predicted band index.
        let n = AAC_PRED_SFB_MAX[sf_index as usize] as usize;
        // Predict each band below both the rate's limit and the band table's
        // actual band count (`swb.len() - 1`).
        for sfb in 0..n.min(ics.swb.len() - 1) {
            // A band predicts only when the block signalled predictor data and
            // this band's flag is set; otherwise `predict` still updates state
            // but does not add its prediction to the spectrum.
            let used = ics.predictor_present && ics.prediction_used[sfb];
            // Visit every spectral line of the band.
            for k in ics.swb[sfb] as usize..ics.swb[sfb + 1] as usize {
                // The predictor array has at most MAX_PREDICTORS entries; a
                // line beyond it (only possible with a damaged layout) is left
                // unpredicted instead of panicking.
                if k < ps.len() {
                    // `&mut ps[k]` lends this line's state; `&mut coeffs[k]`
                    // lends its spectrum value; `?`/`used` says whether to add.
                    predict(&mut ps[k], &mut coeffs[k], used);
                }
            }
        }
        // A Main stream can signal a predictor reset group (1..=30): every
        // 30th line starting at group - 1 has its predictor reset.
        if ics.predictor_reset_group > 0 {
            // `as usize` widens the 5-bit group number to an index; subtract 1
            // because the syntax numbers groups 1..=30 while lines start at 0.
            let mut i = ics.predictor_reset_group as usize - 1;
            // Step by 30 across the predictor array.
            while i < ps.len() {
                // Restore the neutral state on this line.
                ps[i] = PredState::default();
                // Every 30th line belongs to the same reset group.
                i += 30;
            }
        }
    } else {
        // Eight-short blocks carry no Main prediction; clear the state so the
        // next long block does not predict from an unrelated short block.
        ps.fill(PredState::default());
    }
}

/// What:
///     `Coupling` is a coupling channel element's decoded side information:
///     the application `point` (before TNS,
///     between TNS and inverse MDCT,
///     or
///     after the inverse MDCT),
///     the list of target elements with their
///     channel selectors (`targets`),
///     and the coupling gains per target and
///     band (`gains`).
/// Why:
///     A CCE element sends a coupling channel plus per-target gain tables;
///     the synthesis pipeline applies it at the point the syntax names.
///     One
///     record per CCE lets the frame parser fill it once and the coupling
///     stage read it when each target element reaches that point.
///     `#[derive(Clone, Default)]` gives copying and an empty record for
///     elements without coupling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Coupling = { point: number; targets: [number, number, number][]; gains: number[][] };
/// ```
#[derive(Clone, Default)]
pub struct Coupling {
    /// What:
    ///     `point: u8` is the coupling application point:
    ///     one of
    ///     `BEFORE_TNS` (0),
    ///     `BETWEEN_TNS_AND_IMDCT` (1) or `AFTER_IMDCT` (3);
    ///     the value 2 is not produced by the syntax.
    /// Why:
    ///     Dependent coupling must add the coupling spectrum before the
    ///     target's TNS and transform run,
    ///     while independent coupling adds a
    ///     time-domain signal after the transform;
    ///     the synthesis code calls
    ///     `apply_coupling` at each point and matches this field.
    ///     `u8` holds the three small values;
    ///     its wider siblings `u16`/`usize`
    ///     would not change the code and the syntax field is 2 bits.
    pub point: u8,
    /// What:
    ///     `targets: Vec<(u8, u8, u8)>` lists the coupled elements,
    ///     one tuple
    ///     per target:
    ///     `(element type, element tag, ch_select)` where type is
    ///     SCE/CPE/CCE/LFE,
    ///     tag is the 4-bit instance tag,
    ///     and `ch_select`
    ///     selects the target channels:
    ///     for a CPE,
    ///     0 applies one gain to both
    ///     channels,
    ///     1 couples only the second channel,
    ///     2 only the first,
    ///     and
    ///     3 couples both with separate gain rows;
    ///     for a single-channel
    ///     element the value 2 selects its one channel.
    /// Why:
    ///     One CCE can couple into several elements;
    ///     the parser pushes one
    ///     tuple per `num_coupled + 1` entry and `apply_coupling` matches them
    ///     against the element being rendered to pick the right gains.
    ///     The outer `Vec` owns a variable-length list sized by a 3-bit field;
    ///     it is `Clone`d with the element when coupling runs.
    pub targets: Vec<(u8, u8, u8)>,
    /// What:
    ///     `gains: Vec<Vec<f32>>` holds one 128-entry gain row per gain set
    ///     (per target and its CPE second channel when present),
    ///     indexed by
    ///     `group * max_sfb + band` for dependent coupling or by 0 for
    ///     independent coupling applied after the inverse MDCT.
    /// Why:
    ///     The coupling channel's spectrum is multiplied by these gains before
    ///     being added to a target channel,
    ///     so the same coupling signal can
    ///     shape each target differently.
    ///     The nested vectors own a
    ///     variable-number of rows and per-band floats parsed from the CCE
    ///     syntax.
    pub gains: Vec<Vec<f32>>,
}

/// What:
///     `BEFORE_TNS` is application point 0:
///     coupling is added to the target's
///     spectrum before its TNS filter runs.
/// Why:
///     The CCE syntax's first point bit value 0 means dependent coupling
///     before TNS;
///     `apply_coupling` matches this constant when the synthesis
///     loop reaches that stage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEFORE_TNS = 0;
/// ```
pub const BEFORE_TNS: u8 = 0;
/// What:
///     `BETWEEN_TNS_AND_IMDCT` is application point 1:
///     coupling is added to
///     the target's spectrum after TNS and before the inverse MDCT.
/// Why:
///     It is the usual dependent coupling position,
///     so the coupling spectrum
///     is transformed together with the target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BETWEEN_TNS_AND_IMDCT = 1;
/// ```
pub const BETWEEN_TNS_AND_IMDCT: u8 = 1;
/// What:
///     `AFTER_IMDCT` is application point 3:
///     coupling is added to the
///     target's time-domain samples after the inverse MDCT (independent
///     coupling).
/// Why:
///     An independent CCE runs its own transform and is mixed after the
///     target's transform;
///     the value 3 comes from the syntax's
///     `2 * bit + flag` encoding (value 2 never occurs),
///     and the synthesis
///     step compares against this constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AFTER_IMDCT = 3;
/// ```
pub const AFTER_IMDCT: u8 = 3;

/// What:
///     `apply_dependent_coupling` adds a coupling channel element's scaled
///     spectrum into one target channel's spectrum:
///     for every group-band where the CCE's `band_type` is not zero,
///     and for
///     every window of the group,
///     it does
///     `target[k] += gains[idx] * cce.coeffs[k]`.
/// Why:
///     Dependent coupling shares one coded spectrum between several channels
///     (for example the centre and surrounds) so stereo/multichannel
///     redundancy is not coded twice.
///     Example:
///     with gain 0.5,
///     a coupling
///     coefficient of 4.0 adds 2.0 to the target line.
///     Only non-zero bands of
///     the CCE are coupled because zero-coded bands carry no coupling signal.
///     The target slice is borrowed mutably so the sum happens in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyDependentCoupling(cceIcs: Ics, cce: ChannelData, gains: number[], target: number[]): void {
///   for each group-band idx where cce.bandType[idx] !== 0:
///     const gain = gains[idx];
///     for each window w: for k in base+s..base+e: target[k] += gain * cce.coeffs[k];
/// }
/// ```
pub fn apply_dependent_coupling(
    cce_ics: &Ics,
    cce: &ChannelData,
    gains: &[f32],
    target: &mut [f32],
) {
    // The CCE's layout supplies group lengths, max_sfb and band boundaries.
    let info = &cce_ics.info;
    // Number of coded bands per group.
    let max_sfb = info.max_sfb as usize;
    // `wbase` counts completed windows.
    let mut wbase = 0usize;
    // Visit groups and their bands.
    for (g, &group_len) in info
        .window_group_length
        .iter()
        .enumerate()
        .take(info.num_window_groups)
    {
        // `as usize` widens the per-group window count.
        let glen = group_len as usize;
        // Every band of this group.
        for sfb in 0..max_sfb {
            // Flattened group-band index.
            let idx = g * max_sfb + sfb;
            // Only bands with a non-zero codebook carry coupling coefficients.
            if cce.band_type[idx] != 0 {
                // Per-band coupling gain from the target's gain row.
                let gain = gains[idx];
                // `(s, e)` are the band's coefficient boundaries.
                let (s, e) = (cce_ics.swb[sfb] as usize, cce_ics.swb[sfb + 1] as usize);
                // Every window of the group repeats the band.
                for w in 0..glen {
                    // Base offset of window w.
                    let base = (wbase + w) * 128;
                    // Add the scaled coupling coefficient into the target's line.
                    for k in base + s..base + e {
                        // `+=` adds to the existing target coefficient; `*`
                        // multiplies gain by the CCE coefficient.
                        target[k] += gain * cce.coeffs[k];
                    }
                }
            }
        }
        // Advance past this group's windows.
        wbase += glen;
    }
}
