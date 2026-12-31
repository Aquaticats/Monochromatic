//! What:
//!     The hybrid filterbank of Parametric Stereo (ISO/IEC 14496-3 section 8.6.4.3,
//!     the
//!     section the original file cites):
//!     hybrid analysis splits the few lowest QMF bands into finer sub-subbands so stereo
//!     parameters can vary more finely than one QMF band at low frequencies,
//!     and hybrid synthesis sums those sub-subbands back into the 64 QMF bands.
//!     A QMF band is one narrow slice of the spectrum with its complex amplitude and phase;
//!     splitting it into,
//!     say,
//!     8 sub-subbands costs a 13-slot complex filter convolution per
//!     output slot and yields 8 rows where there was one.
//!     In 20-band mode band 0 becomes 6 rows (the standard's reordered combinations of 8 filter
//!     outputs),
//!     bands 1 and 2 each become 2 rows through a simple symmetric splitter,
//!     and bands
//!     3 to 63 pass through unchanged,
//!     giving 71 rows.
//!     In 34-band mode bands 0 to 4 split into 12,
//!     8,
//!     4,
//!     4 and 4 rows and bands 5 to 63 pass
//!     through,
//!     giving 91 rows.
//!     A worked example:
//!     the symmetric 2-band splitter has centre tap 0.5 at tap 6 and odd taps 0.01899, -0.07293
//!     and 0.30597 at taps 1,
//!     3 and 5.
//!     On a window whose centre value is 2.0 and whose odd symmetric sums are 0,
//!     the centre
//!     term is 0.5 * 2.0 = 1.0 and both outputs are 1.0;
//!     if the taps around it add 0.2,
//!     one
//!     output is 1.0 + 0.2 = 1.2 and the other is 1.0 - 0.2 = 0.8,
//!     the two frequency halves.
//! Why:
//!     The stereo parameters (IID/ICC/phase) are coded per parameter band,
//!     and the standard’s
//!     low parameter bands are far narrower than a single QMF band.
//!     The analysis rows let the mixer give each narrow low-frequency slice its own stereo
//!     image;
//!     synthesis must then recombine the rows so the QMF bank receives the normal
//!     64-band frame again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method of PsState
//! hybridAnalysis(out: Cpx[][], l: Cpx[][], is34: boolean): void;
//! function hybridSynthesis(out: Cpx[][], inp: Cpx[][], is34: boolean, len: number): void;
//! ```

/// What:
///     `Cpx` is the parent module's complex-number type `[f32; 2]` (real and imaginary
///     single-precision floats),
///     shared with the QMF grids and the mixing matrices.
/// Why:
///     Both filterbanks move complex subband values;
///     using the parent type avoids conversion
///     and keeps the grid element layout identical to the caller's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cpx } from '../ps.ts';
/// ```
use super::Cpx;

/// What:
///     `PsState` is the parent PS state whose `hybrid_analysis` method this file adds;
///     that
///     method reads and updates the state's `in_buf` sliding history and `slots` count.
/// Why:
///     The analysis needs per-stream history between frames,
///     so it lives on the state while
///     the pure synthesis function takes its buffers directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PsState } from '../ps.ts';
/// ```
use super::PsState;

/// What:
///     `tables` from the sibling `derived_tables` file returns the cached complex filter
///     banks `f20_0_8`,
///     `f34_0_12`,
///     `f34_1_8` and `f34_2_4` that analysis uses for each QMF
///     band.
/// Why:
///     The filter coefficients are derived once per process from the standard's prototypes;
///     this file only reads the finished backward-compatible filters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tables } from './derived_tables.ts';
/// ```
use super::derived_tables::tables;

/// What:
///     `G1_Q2` is the real 2-band split filter for the 20-band mode's extra two low bands:
///     seven `f32` taps with the centre tap 0.5 at index 6 and only the odd taps 1,
///     3 and 5
///     nonzero (`0.018_994_875`,
///     `-0.072_931_394`,
///     `0.305_966_32`).
///     `f32` matches the sample precision;
///     an `[f32; 7]` fixed array is enough because the
///     tap count is a constant (sibling `Vec` would allocate).
/// Why:
///     It turns one QMF band into two rows with half the band's width each:
///     the sum of the
///     centre and odd-tap symmetric sums is one half and their difference is the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const G1_Q2 = [0, 0.018994875, 0, -0.072931394, 0, 0.30596632, 0.5];
/// ```
const G1_Q2: [f32; 7] = [
    0.0,
    0.018_994_875,
    0.0,
    -0.072_931_394,
    0.0,
    0.305_966_32,
    0.5,
];

/// What:
///     `hybrid_filter` filters a 13-tap complex window `x` with one complex 8-tap filter and
///     returns the complex output.
///     It multiplies the centre value `x[6]` by `filter[6]`'s real
///     part (the centre tap is real) and adds the symmetric pairs around the centre:
///     for `j` from 0 to 5,
///     `x[j]` and `x[12 - j]` are combined into even/odd sums and
///     differences and multiplied by the complex tap `filter[j]`,
///     accumulating real and
///     imaginary parts.
///     `#[inline]` asks the compiler to paste the short body into its callers,
///     which call it
///     once per filter per band per slot.
/// Why:
///     Hybrid analysis's inner work is this convolution of one low QMF band's history with a
///     complex prototype filter;
///     the symmetric indexing halves the tap reads by pairing
///     opposite ends of the window.
///     A worked example:
///     if the window has only `x[6] = 1` and all other taps zero,
///     the output is exactly
///     `filter[6] * 1`,
///     so the centre tap's real part `0.125` for the 20-band filter scales that
///     sample to `[0.125, 0]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hybridFilter(x: Cpx[], filter: Cpx[]): Cpx {
///   let re = filter[6][0] * x[6][0];
///   let im = filter[6][0] * x[6][1];
///   for (let j = 0; j < 6; j++) {
///     const inre0 = x[j][0] + x[12 - j][0];
///     const inre1 = x[j][1] - x[12 - j][1];
///     const inim0 = x[j][1] + x[12 - j][1];
///     const inim1 = x[j][0] - x[12 - j][0];
///     re += filter[j][0] * inre0 - filter[j][1] * inre1;
///     im += filter[j][0] * inim0 + filter[j][1] * inim1;
///   }
///   return [re, im];
/// }
/// ```
#[inline]
fn hybrid_filter(
    x: &[Cpx],
    filter: &[Cpx; 8],
) -> Cpx {
    // What:     `re` and `im` accumulate the complex output's real and imaginary parts as
    //           `f32`; `x` is a borrowed slice (the `&` lends it, no copy of the 13 taps) and
    //           `filter` is a borrowed 8-element array. The centre tap starts the sum.
    // Why:      Starting with the centre avoids adding zero for the middle term and matches the
    //           reference sum order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let re = filter[6][0] * x[6][0];
    // let im = filter[6][0] * x[6][1];
    // ```
    let mut re = filter[6][0] * x[6][0];
    let mut im = filter[6][0] * x[6][1];
    // What:     `for j in 0..6` loops over the six symmetric pairs around the centre. Each
    //           `inre0 = x[j][0] + x[12 - j][0]` etc. forms four real combinations; the
    //           complex product `filter[j] * in` gives the two accumulator updates:
    //           `filter[j][0] * inre0 - filter[j][1] * inre1` for the real part and
    //           `filter[j][0] * inim0 + filter[j][1] * inim1` for the imaginary part.
    // Why:      Pairing `j` with `12 - j` implements the symmetric 13-tap window while doing
    //           half as many complex multiplies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let j = 0; j < 6; j++) {
    //   const inre0 = x[j][0] + x[12 - j][0];
    //   const inre1 = x[j][1] - x[12 - j][1];
    //   const inim0 = x[j][1] + x[12 - j][1];
    //   const inim1 = x[j][0] - x[12 - j][0];
    //   re += filter[j][0] * inre0 - filter[j][1] * inre1;
    //   im += filter[j][0] * inim0 + filter[j][1] * inim1;
    // }
    // ```
    for j in 0..6 {
        let inre0 = x[j][0] + x[12 - j][0];
        let inre1 = x[j][1] - x[12 - j][1];
        let inim0 = x[j][1] + x[12 - j][1];
        let inim1 = x[j][0] - x[12 - j][0];
        re += filter[j][0] * inre0 - filter[j][1] * inre1;
        im += filter[j][0] * inim0 + filter[j][1] * inim1;
    }
    // What:     `return [re, im];` constructs the complex output array and returns it; the
    //           tail expression is spelled with `return` like the rest of this crate.
    // Why:      The caller stores this pair as one subband row's value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [re, im];
    // ```
    return [re, im];
}

/// What:
///     This `impl PsState` block adds `hybrid_analysis` to the PS state.
///     The method fills `out` (one row per hybrid sub-subband,
///     32 slots each) from the mono
///     QMF grid `l` (38 slots by 64 bands) using the current `slots` count and the
///     `is34` band-mode flag,
///     carrying the five low bands' history in `self.in_buf` between
///     frames.
/// Why:
///     The stereo mixer needs sub-subband rows below the first few QMF bands;
///     this method
///     produces the 71-row (20-band) or 91-row (34-band) layout and preserves the 13-tap
///     window history so consecutive frames join without a click.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // method of PsState
/// hybridAnalysis(out: Cpx[][], l: Cpx[][], is34: boolean): void;
/// ```
impl PsState {
    /// What:
    ///     `hybrid_analysis` splits the five lowest QMF bands of `l` into the finer sub-subband
    ///     rows of `out` and copies the higher QMF bands unchanged into the remaining rows.
    ///     The split patterns follow the standard's 20-band and 34-band layouts;
    ///     `in_buf` holds
    ///     six slots of history and twelve slots of current/lookahead window per low band,
    ///     and
    ///     after filling `out` the method slides that history forward by `slots` slots.
    /// Why:
    ///     Stereo parameters are finer than QMF bands at low frequencies;
    ///     this stage brings the
    ///     mono signal to the parameter resolution before the side signal and mixing exist.
    ///     A worked example of the layouts:
    ///     20-band mode writes rows 0 to 5 from band 0's 8 filter outputs,
    ///     rows 6 to 9 from
    ///     bands 1 and 2's 2-band splits,
    ///     and rows 10 to 70 from QMF bands 3 to 63.
    ///     34-band mode writes rows 0 to 31 from the five low bands (12 + 8 + 4 + 4 + 4) and
    ///     rows 32 to 90 from QMF bands 5 to 63.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hybridAnalysis(out: Cpx[][], l: Cpx[][], is34: boolean): void {
    ///   /* history update, one of the two layouts, history slide */
    /// }
    /// ```
    pub(super) fn hybrid_analysis(
        &mut self,
        out: &mut [[Cpx; 32]],
        l: &[[Cpx; 64]],
        is34: bool,
    ) {
        // What:     `t` borrows the cached derived tables (a shared `&'static` reference from
        //           `tables()`) and `len` copies the frame's slot count (30 or 32).
        // Why:      The filter banks come from those tables and every loop below runs over the
        //           frame's actual slots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = tables();
        // const len = this.slots;
        // ```
        let t = tables();
        let len = self.slots;
        // What:     `for i in 0..5` copies the five low QMF bands: for each slot index `j` up to
        //           `len + 6`, `self.in_buf[i][j + 6] = slot[i]` writes the slot's band-`i`
        //           complex value six positions later in the history buffer. `l.iter().enumerate()`
        //           yields `(j, slot)` (each `slot` is a 64-band row of `l`) and `.take(len + 6)`
        //           stops after the slots needed to cover the frame plus six lookahead slots.
        // Why:      Six history slots at the front plus the frame's slots and six lookahead
        //           slots give each output slot n a symmetric 13-tap window `n..n+13`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 5; i++) {
        //   for (let j = 0; j < len + 6; j++) this.inBuf[i][j + 6] = l[j][i];
        // }
        // ```
        for i in 0..5 {
            for (j, slot) in l.iter().enumerate().take(len + 6) {
                self.in_buf[i][j + 6] = slot[i];
            }
        }
        // What:     `if is34 { ... } else { ... }` picks the 34-band or 20-band splitting layout.
        // Why:      The two modes have different parameter-band resolutions and hybrid splits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (is34) { /* 34-band layout */ } else { /* 20-band layout */ }
        // ```
        if is34 {
            // What:     this `for (band, (filter, base)) in [...] .into_iter().enumerate()` walks
            //           five entries, each pairing a filter bank pointer with its starting output
            //           row: `f34_0_12` at 0, `f34_1_8` at 12, and `f34_2_4` three times at rows 20,
            //           24 and 28. `band` is the low QMF band index 0 to 4, `filter` is the borrowed
            //           filter vector, `base` its first output row, and `.enumerate()` supplies
            //           the band number. The outer array is converted to an iterator with
            //           `into_iter()`.
            // Why:      Each low band has a fixed filter shape and row offset; one table lists
            //           all five so the same nested loop fills 32 rows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const splits = [[t.f34_0_12, 0], [t.f34_1_8, 12], [t.f34_2_4, 20],
            //   [t.f34_2_4, 24], [t.f34_2_4, 28]];
            // for (let band = 0; band < 5; band++) {
            //   const [filter, base] = splits[band];
            // ```
            for (band, (filter, base)) in [
                (&t.f34_0_12, 0usize),
                (&t.f34_1_8, 12),
                (&t.f34_2_4, 20),
                (&t.f34_2_4, 24),
                (&t.f34_2_4, 28),
            ]
            .into_iter()
            .enumerate()
            {
                // What:     `for n in 0..len` computes every output slot of this band; `x` is
                //           the borrowed 13-tap window `&self.in_buf[band][n..n + 13]` and the
                //           inner loop writes `out[base + q][n] = hybrid_filter(x, f)` for each
                //           output filter `q` in the band's filter bank.
                // Why:      One window per slot feeds all output filters of the band; writing by
                //           `base + q` places them at the standard's row positions.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let n = 0; n < len; n++) {
                //   const x = this.inBuf[band].slice(n, n + 13);
                //   for (let q = 0; q < filter.length; q++) out[base + q][n] = hybridFilter(x, filter[q]);
                // }
                // ```
                for n in 0..len {
                    let x = &self.in_buf[band][n..n + 13];
                    for (q, f) in filter.iter().enumerate() {
                        out[base + q][n] = hybrid_filter(x, f);
                    }
                }
            }
            // What:     `for (i, row) in out.iter_mut().enumerate().take(91).skip(32)` walks output
            //           rows 32 to 90 with mutable references `row`; each `row[n] = l[n][i - 27]`
            //           copies QMF band `i - 27` (bands 5 to 63) for every slot `n`.
            // Why:      These bands are not split; row `i` is the same band as QMF band `i - 27`,
            //           so the high 59 bands pass through unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 32; i < 91; i++) {
            //   for (let n = 0; n < len; n++) out[i][n] = l[n][i - 27];
            // }
            // ```
            for (i, row) in out.iter_mut().enumerate().take(91).skip(32) {
                for n in 0..len {
                    row[n] = l[n][i - 27];
                }
            }
        } else {
            // What:     the 20-band branch first loops `for n in 0..len` on band 0: `x` is the
            //           13-tap window, `tmp` is an 8-element array of complex zeros, and the inner
            //           loop fills `tmp[q]` with `hybrid_filter(x, f)` for each of the 8 filters
            //           in `t.f20_0_8`. Then it writes the standard's 6-row reordering:
            //           rows 0 and 1 from `tmp[6]` and `tmp[7]`, rows 2 and 3 from `tmp[0]` and
            //           `tmp[1]`, row 4 from `tmp[2] + tmp[5]`, row 5 from `tmp[3] + tmp[4]`.
            // Why:      Band 0 is split into 8 filter outputs but the 20-band parameter layout
            //           uses 6 rows there; the standard pairs two output bands by adding them and
            //           lists the low-frequency rows in a non-sequential order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let n = 0; n < len; n++) {
            //   const x = this.inBuf[0].slice(n, n + 13);
            //   const tmp = t.f20_0_8.map(f => hybridFilter(x, f));
            //   out[0][n] = tmp[6]; out[1][n] = tmp[7]; out[2][n] = tmp[0]; out[3][n] = tmp[1];
            //   out[4][n] = add(tmp[2], tmp[5]); out[5][n] = add(tmp[3], tmp[4]);
            // }
            // ```
            for n in 0..len {
                let x = &self.in_buf[0][n..n + 13];
                let mut tmp = [[0f32; 2]; 8];
                for (q, f) in t.f20_0_8.iter().enumerate() {
                    tmp[q] = hybrid_filter(x, f);
                }
                out[0][n] = tmp[6];
                out[1][n] = tmp[7];
                out[2][n] = tmp[0];
                out[3][n] = tmp[1];
                out[4][n] = [tmp[2][0] + tmp[5][0], tmp[2][1] + tmp[5][1]];
                out[5][n] = [tmp[3][0] + tmp[4][0], tmp[3][1] + tmp[4][1]];
            }
            // What:     this loop walks the two remaining split bands as triples
            //           `(band, base, reverse)`: `(1, 6, true)` and `(2, 8, false)`. The boolean
            //           `reverse` says whether the two outputs are written in swapped order (band 1
            //           gets its upper half first, band 2 its lower half first).
            // Why:      Each band needs a 2-band split into starting rows 6 and 8; the standard
            //           lists band 1's pair in reverse order relative to band 2's.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [band, base, reverse] of [[1, 6, true], [2, 8, false]]) {
            // ```
            for (band, base, reverse) in [(1usize, 6usize, true), (2, 8, false)] {
                // What:     `for n in 0..len` processes each slot's 13-tap window `x` for this band.
                // Why:      Each slot needs its own filtered pair.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let n = 0; n < len; n++) {
                //   const x = this.inBuf[band].slice(n, n + 13);
                // ```
                for n in 0..len {
                    let x = &self.in_buf[band][n..n + 13];
                    // What:     `re_in` and `im_in` are the centre tap terms `G1_Q2[6] * x[6][0/1]`
                    //           (with centre tap 0.5), starting the two output halves' real and
                    //           imaginary parts.
                    // Why:      The split's centre contribution is shared by the sum and difference
                    //           outputs.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const reIn = G1_Q2[6] * x[6][0];
                    // const imIn = G1_Q2[6] * x[6][1];
                    // ```
                    let re_in = G1_Q2[6] * x[6][0];
                    let im_in = G1_Q2[6] * x[6][1];
                    // What:     `(mut re_op, mut im_op)` are the odd-tap symmetric sums, bound as a
                    //           tuple of two mutable `f32`s starting at zero. The `for j in
                    //           (0..6).step_by(2)` loop visits j = 0, 2, 4 only (the even indices);
                    //           each adds `G1_Q2[j + 1] * (x[j + 1] + x[12 - j - 1])` to the real
                    //           and the same combination of imaginary parts to the imaginary part.
                    // Why:      Only the odd filter taps are nonzero, so stepping by two visits
                    //           exactly taps 1, 3 and 5 and their symmetric partners 11, 9, 7.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let reOp = 0, imOp = 0;
                    // for (let j = 0; j < 6; j += 2) {
                    //   reOp += G1_Q2[j + 1] * (x[j + 1][0] + x[12 - j - 1][0]);
                    //   imOp += G1_Q2[j + 1] * (x[j + 1][1] + x[12 - j - 1][1]);
                    // }
                    // ```
                    let (mut re_op, mut im_op) = (0f32, 0f32);
                    for j in (0..6).step_by(2) {
                        re_op += G1_Q2[j + 1] * (x[j + 1][0] + x[12 - j - 1][0]);
                        im_op += G1_Q2[j + 1] * (x[j + 1][1] + x[12 - j - 1][1]);
                    }
                    // What:     `(a, b)` chooses output row indices from `reverse`: if true,
                    //           `(base + 1, base)`, otherwise `(base, base + 1)`; the `if reverse`
                    //           expression yields the tuple. Then `out[a][n]` receives the sum
                    //           `[re_in + re_op, im_in + im_op]` and `out[b][n]` the difference
                    //           `[re_in - re_op, im_in - im_op]`.
                    // Why:      One output is the band's lower half and the other its upper half;
                    //           their order in the hybrid row list is what `reverse` controls.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const [a, b] = reverse ? [base + 1, base] : [base, base + 1];
                    // out[a][n] = [reIn + reOp, imIn + imOp];
                    // out[b][n] = [reIn - reOp, imIn - imOp];
                    // ```
                    let (a, b) = if reverse {
                        (base + 1, base)
                    } else {
                        (base, base + 1)
                    };
                    out[a][n] = [re_in + re_op, im_in + im_op];
                    out[b][n] = [re_in - re_op, im_in - im_op];
                }
            }
            // What:     `for (i, row) in out.iter_mut().enumerate().take(71).skip(10)` walks rows
            //           10 to 70; `row[n] = l[n][i - 7]` copies QMF band `i - 7` (bands 3 to 63) for
            //           each slot.
            // Why:      Bands 3 to 63 are not split in 20-band mode, so they pass straight through
            //           to the last 61 rows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 10; i < 71; i++) {
            //   for (let n = 0; n < len; n++) out[i][n] = l[n][i - 7];
            // }
            // ```
            for (i, row) in out.iter_mut().enumerate().take(71).skip(10) {
                for n in 0..len {
                    row[n] = l[n][i - 7];
                }
            }
        }
        // What:     `for row in &mut self.in_buf { row.copy_within(len..len + 6, 0); }` slides each
        //           low band's history: `copy_within` moves the six slots at positions `len` to
        //           `len + 6` down to positions 0 to 6, in place without allocating.
        // Why:      Those six slots are the last history needed as the start of the next frame's
        //           13-tap windows; moving them to the front overwrites old history before new
        //           slots are written next frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const row of this.inBuf) row.copyWithin(0, len, len + 6);
        // ```
        for row in &mut self.in_buf {
            row.copy_within(len..len + 6, 0);
        }
    }
}

/// What:
///     `add_cpx` adds two complex samples component by component,
///     returning `[a[0] + b[0],
///     a[1] + b[1]]` as a new `Cpx`.
///     `#[inline]` asks the compiler to paste it into the
///     synthesis loops.
/// Why:
///     Hybrid synthesis sums sub-subband rows back into QMF bands;
///     a named function replaces
///     the closure the linter rejected and is as fast after inlining.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addCpx(a: Cpx, b: Cpx): Cpx { return [a[0] + b[0], a[1] + b[1]]; }
/// ```
#[inline]
fn add_cpx(
    a: Cpx,
    b: Cpx,
) -> Cpx {
    // What:     the tail array expression builds the componentwise sum and returns it.
    // Why:      Every synthesis sum adds complex rows with this one operation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [a[0] + b[0], a[1] + b[1]];
    // ```
    return [a[0] + b[0], a[1] + b[1]];
}

/// What:
///     `sum_bands` adds the complex values `inp[i][n]` for each band index `i` in `range` at
///     slot `n`,
///     starting from zero,
///     and returns the sum.
///     `range` is a `std::ops::Range<usize>`,
///     the half-open `a..b` value Rust loops consume;
///     `inp` is a borrowed slice of 32-slot rows
///     and `n` the slot index.
/// Why:
///     The 34-band synthesis sums five groups of sub-subbands into QMF bands 0 to 4;
///     one named
///     function serves all five groups with the same addition order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sumBands(inp: Cpx[][], range: [number, number], n: number): Cpx {
///   let s: Cpx = [0, 0];
///   for (let i = range[0]; i < range[1]; i++) s = addCpx(s, inp[i][n]);
///   return s;
/// }
/// ```
#[inline]
fn sum_bands(
    inp: &[[Cpx; 32]],
    range: std::ops::Range<usize>,
    n: usize,
) -> Cpx {
    // What:     `s` is a running complex sum initialised to `[0f32; 2]`, a zero complex value.
    // Why:      Starting from zero and adding in increasing band order keeps the exact sum
    //           order of the original loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let s: Cpx = [0, 0];
    // ```
    let mut s = [0f32; 2];
    // What:     `for i in range` consumes the half-open band range and `s = add_cpx(s,
    //           inp[i][n])` adds each row's nth complex value into the running sum.
    // Why:      The range selects which sub-subbands belong to one QMF band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = range[0]; i < range[1]; i++) s = addCpx(s, inp[i][n]);
    // ```
    for i in range {
        s = add_cpx(s, inp[i][n]);
    }
    // What:     `return s;` hands the accumulated complex sum back.
    // Why:      The caller assigns it to one QMF band of the output grid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return s;
    // ```
    return s;
}

/// What:
///     `hybrid_synthesis` is the reverse of hybrid analysis:
///     for each slot `n` from 0 to
///     `len - 1`,
///     it sums the low hybrid sub-subbands back into QMF bands 0 to 4 (34-band mode)
///     or 0 to 2 (20-band mode),
///     and copies the high rows into the remaining QMF bands of `out`
///     (64 bands per slot).
/// Why:
///     The QMF synthesis bank expects the normal 64-band grid;
///     this turns the stereo-processed
///     hybrid rows back into that grid for both channels.
///     A worked example:
///     in 34-band mode,
///     output band 0 is the sum of rows 0 to 11,
///     band 1 sums rows 12 to 19,
///     band 2 sums rows 20 to 23,
///     band 3 sums rows 24 to 27,
///     band 4 sums rows 28 to 31,
///     and
///     output band 5 is copied from row 32,
///     continuing up to output band 63 from row 90.
///     In 20-band mode,
///     output band 0 sums rows 0 to 5,
///     band 1 sums rows 6 and 7,
///     band 2 sums
///     rows 8 and 9,
///     and band 3 onward copies rows 10 to 70.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hybridSynthesis(out: Cpx[][], inp: Cpx[][], is34: boolean, len: number): void {
///   for (let n = 0; n < len; n++) {
///     const o = out[n];
///     if (is34) {
///       o[0] = sumBands(inp, [0, 12], n); // ... four more groups
///       for (let i = 5; i < 64; i++) o[i] = inp[i + 27][n];
///     } else {
///       let s = inp[0][n];
///       for (let k = 1; k < 6; k++) s = addCpx(s, inp[k][n]);
///       o[0] = s; o[1] = addCpx(inp[6][n], inp[7][n]); o[2] = addCpx(inp[8][n], inp[9][n]);
///       for (let i = 3; i < 64; i++) o[i] = inp[i + 7][n];
///     }
///   }
/// }
/// ```
pub(super) fn hybrid_synthesis(
    out: &mut [[Cpx; 64]],
    inp: &[[Cpx; 32]],
    is34: bool,
    len: usize,
) {
    // What:     `for n in 0..len` processes every slot in the frame; `o` is a mutable borrow of
    //           the 64-band output row for this slot and `inp[i][n]` reads the matching slot of
    //           hybrid row `i`.
    // Why:      Both channels' grids are slot-major, so the synthesis writes one slot's 64 bands
    //           at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let n = 0; n < len; n++) {
    //   const o = out[n];
    // ```
    for n in 0..len {
        let o = &mut out[n];
        // What:     the `if is34` branch sums the 34-band layout's five low groups with
        //           `sum_bands(inp, 0..12, n)` etc. into `o[0]` to `o[4]`, then copies high rows
        //           `for i in 5..64 { o[i] = inp[i + 27][n]; }` (row 32 to output band 5, through
        //           row 90 to band 63).
        // Why:      Those are the inverse row groupings of the 34-band analysis layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (is34) {
        //   o[0] = sumBands(inp, [0, 12], n); o[1] = sumBands(inp, [12, 20], n);
        //   o[2] = sumBands(inp, [20, 24], n); o[3] = sumBands(inp, [24, 28], n);
        //   o[4] = sumBands(inp, [28, 32], n);
        //   for (let i = 5; i < 64; i++) o[i] = inp[i + 27][n];
        // }
        // ```
        if is34 {
            o[0] = sum_bands(inp, 0..12, n);
            o[1] = sum_bands(inp, 12..20, n);
            o[2] = sum_bands(inp, 20..24, n);
            o[3] = sum_bands(inp, 24..28, n);
            o[4] = sum_bands(inp, 28..32, n);
            for i in 5..64 {
                o[i] = inp[i + 27][n];
            }
        } else {
            // What:     in 20-band mode `s` starts as `inp[0][n]`, then
            //           `for slot in inp.iter().take(6).skip(1)` visits rows 1 to 5 and adds each
            //           into `s`; `o[0]` gets the sum. `o[1]` adds rows 6 and 7, `o[2]` rows 8 and
            //           9, and `for i in 3..64 { o[i] = inp[i + 7][n]; }` copies rows 10 to 70 into
            //           output bands 3 to 63.
            // Why:      That inverts the 20-band analysis layout where rows 0 to 5 were the six
            //           low sub-subbands and rows 6 to 9 were the two split pairs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let s = inp[0][n];
            // for (let k = 1; k < 6; k++) s = addCpx(s, inp[k][n]);
            // o[0] = s;
            // o[1] = addCpx(inp[6][n], inp[7][n]);
            // o[2] = addCpx(inp[8][n], inp[9][n]);
            // for (let i = 3; i < 64; i++) o[i] = inp[i + 7][n];
            // ```
            let mut s = inp[0][n];
            for slot in inp.iter().take(6).skip(1) {
                s = add_cpx(s, slot[n]);
            }
            o[0] = s;
            o[1] = add_cpx(inp[6][n], inp[7][n]);
            o[2] = add_cpx(inp[8][n], inp[9][n]);
            for i in 3..64 {
                o[i] = inp[i + 7][n];
            }
        }
    }
}
