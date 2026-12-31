//! What:
//!     The per-band inverse filter of SBR high-band generation
//!     (ISO/IEC 14496-3 section 4.6.18.6.2,
//!     the covariance-method LPC of order 2),
//!     and the two window-sum helpers it and the envelope estimator use.
//!     "LPC of order 2" means fitting a two-tap predictor:
//!     each slot of a low band is predicted from the two slots before it,
//!     with two complex coefficients `alpha0` and `alpha1` per band.
//!     A worked example in numbers:
//!     a low band that is a steady tone has a large lag-1 correlation and a smaller lag-2 one;
//!     solving the 2-by-2 covariance equations from the five window sums gives coefficients
//!     that predict the tone from its two predecessors,
//!     and `hf_gen` adds that prediction to the copied band,
//!     which flattens the band's spectral shape before it is moved to a higher frequency.
//!     For a simple band with covariance entries `phi22 = phi11 = 1`,
//!     `phi12 = phi00 = 0.5` and `phi01 = 0.5`:
//!     `dk = 1 - 0.25/1.000001 = 0.750` and `alpha1 = (0.5*0.5 - 0.5*1) / 0.750 = -0.333`;
//!     `alpha0 = -(1 + (-0.333)*0.5) / 1 = -0.833`.
//! Why:
//!     Copying a low band unchanged to a high frequency would copy its spectral tilt too;
//!     the standard's inverse filter estimates and cancels that tilt so the high band sounds
//!     like the original instrument's upper harmonics instead of a dull mirror image.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function hfInverseFilter(xLow: Cpx[][], bandCount: number, alpha0: Cpx[], alpha1: Cpx[]): void;
//! function hfSumsScalar(x: Cpx[]): [number, number, number, number, number];
//! function sumSquare(row: Cpx[], lo: number, hi: number): number;
//! ```

/// What:
///     `Cpx` is the parent module's complex-number type `[f32; 2]`:
///     one real and one imaginary 32-bit float.
/// Why:
///     Every low-band slot and every filter coefficient is a complex QMF value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Cpx } from '../dec.ts';
/// ```
use super::Cpx;

/// What:
///     `hf_sums_avx` is the AVX twin of `hf_sums_scalar` from `inverse_filter_avx.rs`,
///     available only on x86-64 builds with the `simd` feature.
///     `#[cfg(all(feature = "simd", target_arch = "x86_64"))]` compiles the import only on that
///     target and feature combination,
///     so other CPUs do not reference the AVX function.
/// Why:
///     `hf_inverse_filter` calls it for eight bands at a time when AVX is detected;
///     the scalar function remains the fallback and the bit-exact oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Only on x86-64 with SIMD: import { hfSumsAvx } from './inverse_filter_avx.ts';
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
use super::inverse_filter_avx::hf_sums_avx;

/// What:
///     `hf_inverse_filter` computes `alpha0` and `alpha1` for every low band below `band_count`:
///     it first gets each band's five covariance window sums `[r0, r1, i1, r2, i2]`,
///     then combines them with the band's first and last two slots into the five covariance entries `phi00`,
///     `phi01`,
///     `phi11`,
///     `phi12`,
///     `phi22`,
///     solves the two-tap prediction equations for `a1` and `a0`,
///     and rejects a filter whose coefficient magnitudes squared reach 16.0
///     (storing zeros instead,
///     because such a predictor would make the high band unstable).
///     `x_low: &[[Cpx; 40]]` borrows the 32 low-band rows of 40 slots read-only;
///     `band_count` is the number of bands to filter,
///     and `alpha0: &mut [Cpx; 64]` / `alpha1: &mut [Cpx; 64]` are exclusive borrows of the
///     coefficient arrays written per band.
/// Why:
///     The high-band copy stage reads these coefficients for every copied band;
///     keeping the solver in one function lets the SIMD path only accelerate the window sums
///     while the algebra stays one scalar implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hfInverseFilter(xLow: Cpx[][], bandCount: number, alpha0: Cpx[], alpha1: Cpx[]): void
/// ```
pub(super) fn hf_inverse_filter(
    x_low: &[[Cpx; 40]],
    band_count: usize,
    alpha0: &mut [Cpx; 64],
    alpha1: &mut [Cpx; 64],
) {
    // What:     `sums` is the array of five-number covariance sums per band:
    //           64 fixed rows of `[f32; 5]`, zero-initialized.
    //           `[[0f32; 5]; 64]` is two nested fixed inline arrays; its siblings
    //           `Vec<[f32; 5]>` and a flat array would need heap storage or manual index math.
    // Why:      The SIMD and scalar loops write each band's five sums here,
    //           and the solve loop below reads them by band index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sums: number[][] = Array.from({ length: 64 }, () => [0, 0, 0, 0, 0]);
    // ```
    let mut sums = [[0f32; 5]; 64];
    // What:     `k0` clamps the band count to the coefficient array size 64 and the number of
    //           rows actually present in `x_low`, so no loop can index past either.
    //           `band_count.min(64).min(x_low.len())` chains two `min` comparisons.
    // Why:      The masked decoder may call with a header count that exceeds what the
    //           coefficient arrays or the window hold; clamping keeps every later index in bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const k0 = Math.min(bandCount, 64, xLow.length);
    // ```
    let k0 = band_count.min(64).min(x_low.len());
    // What:     On x86-64 with the `simd` feature this block computes the window sums for as
    //           many whole groups of eight bands as AVX can take:
    //           `k` counts the bands covered;
    //           `std::is_x86_feature_detected!("avx")` asks the CPU at runtime whether AVX exists;
    //           the `while k + 8 <= k0` loop slices eight rows and eight sums,
    //           and the `unsafe` block calls the AVX kernel.
    //           The `// SAFETY:` comment states the two facts that make the unchecked call sound:
    //           AVX was just detected and both slices are exactly eight entries.
    //           `k` is the result of the block, the first `k` bands already done.
    // Why:      AVX does eight bands at once and is the hot path on x86-64;
    //           the detection is cached in the CPU's feature query rather than recomputed per band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let k = 0;
    // if (hasAvx()) {
    //   while (k + 8 <= k0) { hfSumsAvx(xLow.slice(k, k + 8), sums.slice(k, k + 8)); k += 8; }
    // }
    // ```
    // Gotcha:   The comment and `unsafe` block are two separate items in Rust: the comment
    //           documents the promise and `unsafe { ... }` is the compiler's marker that the
    //           caller checked it. Without the comment the code still compiles, but `UNSAFE.md`
    //           requires every unsafe block to carry one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // SAFETY: AVX detected just above; rows and out are exactly eight entries.
    // ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    let k = {
        // What:     `k` is this block's result: the number of bands the AVX loop handled.
        //           `let mut k = 0` starts before the first band.
        // Why:      The scalar loop below must start at the first band not yet summed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let k = 0;
        // ```
        let mut k = 0;
        // What:     `if std::is_x86_feature_detected!("avx")` is a runtime check of a CPU flag;
        //           when true, the loop runs while at least eight bands remain.
        // Why:      The function may run on an x86-64 CPU without AVX,
        //           and the unsafe kernel is sound only when the feature exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cpuHasAvx()) {
        // ```
        if std::is_x86_feature_detected!("avx") {
            // What:     The `while` condition keeps eight whole rows inside `k0`.
            // Why:      The AVX kernel always reads exactly eight bands;
            //           a partial group stays for the scalar loop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (k + 8 <= k0) {
            // ```
            while k + 8 <= k0 {
                // What:     `rows` is the shared slice of the next eight `x_low` rows,
                //           `out` the exclusive slice of their eight sum rows.
                //           `&x_low[k..k + 8]` and `&mut sums[k..k + 8]` borrow the two ranges
                //           without copying, and the pattern binds them by shared/exclusive reference.
                // Why:      The AVX kernel reads `rows` and writes `out`, so the two slices must
                //           be split before the borrow checker allows the mutable sum slice.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const rows = xLow.slice(k, k + 8);
                // const out = sums.slice(k, k + 8);
                // ```
                let (rows, out) = (&x_low[k..k + 8], &mut sums[k..k + 8]);
                // What:     `unsafe { hf_sums_avx(rows, out) }` calls the unchecked AVX kernel
                //           inside the `unsafe` block; the comment above states its contract.
                // Why:      The kernel uses AVX intrinsics that the compiler requires this marker
                //           to call, and the detection above is what makes the call valid.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // hfSumsAvx(rows, out);
                // ```
                // SAFETY: AVX detected just above; `rows` and `out` are exactly
                // the eight entries `hf_sums_avx` reads and writes.
                unsafe { hf_sums_avx(rows, out) };
                // What:     `k += 8` advances past the eight bands just summed.
                // Why:      The next loop turn handles the following eight.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // k += 8;
                // ```
                k += 8;
            }
        }
        // What:     The block's final expression `k` (no `;`) becomes the value of the block.
        // Why:      The scalar loop below reads it to know where to continue.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // k;
        // ```
        k
    };
    // What:     On every other target or without the `simd` feature this `let k = 0;` takes the
    //           place of the AVX block: no bands were handled by the SIMD path, so the scalar
    //           loop starts at band 0.
    // Why:      The two `#[cfg]` bindings give the scalar loop below one variable on every target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const k = 0;
    // ```
    #[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
    let k = 0;
    // What:     The scalar loop runs over the remaining rows `x_low[k..k0]` zipped with their
    //           sum rows `&mut sums[k..k0]`: for each pair its row is passed to `hf_sums_scalar`
    //           and the returned five-number array is stored into `*out`.
    //           `zip` walks both slices in step without an index.
    // Why:      Bands not handled by AVX (or every band on other CPUs) use the same arithmetic
    //           as the AVX oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = k; i < k0; i++) sums[i] = hfSumsScalar(xLow[i]);
    // ```
    for (x, out) in x_low[k..k0].iter().zip(&mut sums[k..k0]) {
        // What:     Assigns the five sums returned by the scalar oracle into this band's row.
        //           `*out` writes through the mutable reference.
        // Why:      The solve loop reads every band's row from `sums`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // *out = hfSumsScalar(x);
        // ```
        *out = hf_sums_scalar(x);
    }
    // What:     `for (band, x) in x_low.iter().enumerate().take(k0)` walks the filtered bands
    //           with their index `band` and row `x`, stopping at `k0`.
    // Why:      The coefficients are written into `alpha0[band]` and `alpha1[band]`,
    //           so the loop needs the matching band index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let band = 0; band < k0; band++) {
    //   const x = xLow[band];
    // ```
    for (band, x) in x_low.iter().enumerate().take(k0) {
        // What:     `[r0, r1, i1, r2, i2] = sums[band]` destructures the band's five sums:
        //           `r0` is the energy sum, `(r1, i1)` the lag-1 complex sum,
        //           and `(r2, i2)` the lag-2 complex sum.
        // Why:      The covariance entries below are sums plus the two edge slots,
        //           so naming the five parts makes each formula readable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [r0, r1, i1, r2, i2] = sums[band];
        // ```
        let [r0, r1, i1, r2, i2] = sums[band];
        // What:     `phi01` is the complex covariance of slot `i + 2` with slot `i` across the
        //           window: the lag-2 sum `(r2, i2)` plus the edge product `x[0]` with `x[2]`.
        //           The two-element array is a `Cpx`; `x[0][0]` is real part, `x[0][1]` imaginary.
        // Why:      It is the right-hand side of the first normal equation in the standard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const phi01: Cpx = [r2 + x[0][0] * x[2][0] + x[0][1] * x[2][1], i2 + x[0][0] * x[2][1] - x[0][1] * x[2][0]];
        // ```
        let phi01 = [
            r2 + x[0][0] * x[2][0] + x[0][1] * x[2][1],
            i2 + x[0][0] * x[2][1] - x[0][1] * x[2][0],
        ];
        // What:     `phi22` is the energy sum `r0` plus the energy of the first slot `x[0]`,
        //           a real number (the imaginary part of a lag-0 correlation is zero).
        // Why:      It is one diagonal entry of the 2-by-2 covariance matrix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const phi22 = r0 + x[0][0] * x[0][0] + x[0][1] * x[0][1];
        // ```
        let phi22 = r0 + x[0][0] * x[0][0] + x[0][1] * x[0][1];
        // What:     `phi11` is the same energy sum plus the energy of the last slot `x[38]`.
        // Why:      It is the other diagonal entry of the covariance matrix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const phi11 = r0 + x[38][0] * x[38][0] + x[38][1] * x[38][1];
        // ```
        let phi11 = r0 + x[38][0] * x[38][0] + x[38][1] * x[38][1];
        // What:     `phi12` is the lag-1 covariance `(r1, i1)` plus the edge product of `x[0]`
        //           and `x[1]`; a complex pair with clear real and imaginary formulas.
        // Why:      It is the off-diagonal entry connecting the two predictor taps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const phi12: Cpx = [r1 + x[0][0] * x[1][0] + x[0][1] * x[1][1], i1 + x[0][0] * x[1][1] - x[0][1] * x[1][0]];
        // ```
        let phi12 = [
            r1 + x[0][0] * x[1][0] + x[0][1] * x[1][1],
            i1 + x[0][0] * x[1][1] - x[0][1] * x[1][0],
        ];
        // What:     `phi00` is the lag-1 covariance plus the edge product of the last two slots
        //           `x[38]` and `x[39]`; the first diagonal term of the equations.
        // Why:      Like the other entries it completes the covariance matrix used to solve for
        //           the predictor coefficients.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const phi00: Cpx = [r1 + x[38][0] * x[39][0] + x[38][1] * x[39][1], i1 + x[38][0] * x[39][1] - x[38][1] * x[39][0]];
        // ```
        let phi00 = [
            r1 + x[38][0] * x[39][0] + x[38][1] * x[39][1],
            i1 + x[38][0] * x[39][1] - x[38][1] * x[39][0],
        ];
        // What:     `dk` is the determinant of the 2-by-2 system scaled by the standard's
        //           regularisation: `phi22 * phi11 - |phi12|^2 / 1.000001`.
        //           `|phi12|^2` is `phi12[0]^2 + phi12[1]^2`; the `1.000001` factor keeps the
        //           determinant just off zero for a perfectly predictable band.
        // Why:      Dividing by `dk` solves the equations, and the tiny regularisation keeps the
        //           coefficients finite instead of dividing by zero on a pure tone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dk = phi22 * phi11 - (phi12[0] * phi12[0] + phi12[1] * phi12[1]) / 1.000001;
        // ```
        let dk = phi22 * phi11 - (phi12[0] * phi12[0] + phi12[1] * phi12[1]) / 1.000_001;
        // What:     `a1` is the first predictor coefficient, a `Cpx`:
        //           when `dk == 0.0` it is `[0.0, 0.0]`,
        //           otherwise `tr` and `ti` are the real and imaginary numerator terms
        //           (`phi00 * phi12 - phi01 * phi11`, with the complex product expanded)
        //           divided by `dk`.
        //           `if ... { ... } else { ... }` is an expression whose value is assigned to `a1`.
        // Why:      `a1` weights the slot two positions back in the copy stage;
        //           a zero determinant means no usable prediction, so zero is the safe answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let a1: Cpx = [0, 0];
        // if (dk !== 0) {
        //   const tr = phi00[0] * phi12[0] - phi00[1] * phi12[1] - phi01[0] * phi11;
        //   const ti = phi00[0] * phi12[1] + phi00[1] * phi12[0] - phi01[1] * phi11;
        //   a1 = [tr / dk, ti / dk];
        // }
        // ```
        let a1 = if dk == 0.0 {
            [0.0, 0.0]
        } else {
            // What:     `tr` and `ti` are the real and imaginary parts of the first equation's
            //           numerator: `phi00 * phi12 - phi01 * phi11`, expanded into scalar terms.
            // Why:      They are divided by `dk` right below to give `a1`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const tr = phi00[0] * phi12[0] - phi00[1] * phi12[1] - phi01[0] * phi11;
            // ```
            let tr = phi00[0] * phi12[0] - phi00[1] * phi12[1] - phi01[0] * phi11;
            // What:     `ti` is the imaginary part of the same numerator.
            // Why:      The complex division by the real `dk` divides both parts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ti = phi00[0] * phi12[1] + phi00[1] * phi12[0] - phi01[1] * phi11;
            // ```
            let ti = phi00[0] * phi12[1] + phi00[1] * phi12[0] - phi01[1] * phi11;
            // What:     The tail expression of this `else` block is the complex quotient
            //           `[tr / dk, ti / dk]`.
            // Why:      It becomes the value of `a1` when the determinant is nonzero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // [tr / dk, ti / dk];
            // ```
            [tr / dk, ti / dk]
        };
        // What:     `a0` is the second predictor coefficient, computed from the first equation:
        //           when `phi11 == 0.0` it is `[0.0, 0.0]`, else `-(phi00 + a1 * phi12) / phi11`
        //           with the complex product expanded into `tr` and `ti`.
        // Why:      `a0` weights the immediately previous slot in the copy stage;
        //           zero `phi11` means the band has no energy, so no prediction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let a0: Cpx = [0, 0];
        // if (phi11 !== 0) {
        //   const tr = phi00[0] + a1[0] * phi12[0] + a1[1] * phi12[1];
        //   const ti = phi00[1] + a1[1] * phi12[0] - a1[0] * phi12[1];
        //   a0 = [-tr / phi11, -ti / phi11];
        // }
        // ```
        let a0 = if phi11 == 0.0 {
            [0.0, 0.0]
        } else {
            // What:     `tr` is the real part of `phi00 + a1 * phi12`; `a1 * phi12` expands to
            //           `(a1[0]*phi12[0] + a1[1]*phi12[1])` real and
            //           `(a1[0]*phi12[1] - a1[1]*phi12[0])` imaginary.
            // Why:      The first normal equation gives `-tr / phi11` for `a0`'s real part.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const tr = phi00[0] + a1[0] * phi12[0] + a1[1] * phi12[1];
            // ```
            let tr = phi00[0] + a1[0] * phi12[0] + a1[1] * phi12[1];
            // What:     `ti` is the imaginary part of the same expression.
            // Why:      Divided by `phi11` with a minus sign it gives `a0`'s imaginary part.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ti = phi00[1] + a1[1] * phi12[0] - a1[0] * phi12[1];
            // ```
            let ti = phi00[1] + a1[1] * phi12[0] - a1[0] * phi12[1];
            // What:     The tail expression is `[-tr / phi11, -ti / phi11]`, the second coefficient.
            // Why:      It becomes `a0` when the band has energy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // [-tr / phi11, -ti / phi11];
            // ```
            [-tr / phi11, -ti / phi11]
        };
        // What:     The condition tests the squared magnitudes `|a1|^2` and `|a0|^2` against
        //           16.0 (a magnitude of 4). If either reaches the bound, the band gets zero
        //           coefficients; otherwise it keeps `a0` and `a1`.
        // Why:      A predictor with magnitude 4 or more would amplify the copied band without
        //           bound over slots; the standard clamps it out to keep the output finite.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (a1[0]*a1[0] + a1[1]*a1[1] >= 16 || a0[0]*a0[0] + a0[1]*a0[1] >= 16) {
        //   alpha0[band] = [0, 0]; alpha1[band] = [0, 0];
        // } else {
        //   alpha0[band] = a0; alpha1[band] = a1;
        // }
        // ```
        if a1[0] * a1[0] + a1[1] * a1[1] >= 16.0 || a0[0] * a0[0] + a0[1] * a0[1] >= 16.0 {
            // What:     Writes zero coefficients for this band into both arrays.
            // Why:      An unstable predictor is replaced by "no filtering".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // alpha0[band] = [0, 0]; alpha1[band] = [0, 0];
            // ```
            alpha0[band] = [0.0, 0.0];
            alpha1[band] = [0.0, 0.0];
        } else {
            // What:     Stores the solved coefficients for this band.
            // Why:      `hf_gen` reads them by copied low band index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // alpha0[band] = a0; alpha1[band] = a1;
            // ```
            alpha0[band] = a0;
            alpha1[band] = a1;
        }
    }
}

/// What:
///     `hf_sums_scalar` computes one band's five covariance window sums
///     `[r0, r1, i1, r2, i2]` over slots `i = 1..=37`:
///     `r0 = Σ (x[i].re² + x[i].im²)`,
///     `(r1, i1)` accumulates the product of `x[i]` with the next slot `x[i + 1]`
///     (real `x.re·y.re + x.im·y.im`,
///     imaginary `x.re·y.im - x.im·y.re`),
///     and `(r2, i2)` the same with slot `x[i + 2]`.
///     `#[inline]` asks the compiler to paste the body into callers,
///     removing a call per band.
/// Why:
///     It is the scalar oracle the AVX kernel is compared against bit for bit,
///     and the fallback on CPUs without AVX;
///     the additions happen in exactly the order written so the floating-point rounding matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hfSumsScalar(x: Cpx[]): [number, number, number, number, number] {
///   let [r0, r1, i1, r2, i2] = [0, 0, 0, 0, 0];
///   for (let i = 1; i < 38; i++) {
///     r0 += x[i][0]*x[i][0] + x[i][1]*x[i][1];
///     r1 += x[i][0]*x[i+1][0] + x[i][1]*x[i+1][1];
///     i1 += x[i][0]*x[i+1][1] - x[i][1]*x[i+1][0];
///     r2 += x[i][0]*x[i+2][0] + x[i][1]*x[i+2][1];
///     i2 += x[i][0]*x[i+2][1] - x[i][1]*x[i+2][0];
///   }
///   return [r0, r1, i1, r2, i2];
/// }
/// ```
#[inline]
pub(super) fn hf_sums_scalar(x: &[Cpx; 40]) -> [f32; 5] {
    // What:     `(mut r0, mut r1, mut i1, mut r2, mut i2)` is a tuple pattern binding five
    //           mutable `f32` accumulators, all initialized to 0.0.
    //           `mut` marks each variable as assignable; the tuple lets one `let` declare them.
    // Why:      The loop adds into all five at every slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let [r0, r1, i1, r2, i2] = [0, 0, 0, 0, 0];
    // ```
    let (mut r0, mut r1, mut i1, mut r2, mut i2) = (0f32, 0f32, 0f32, 0f32, 0f32);
    // What:     `for i in 1..38` loops `i` over 1 up to but not including 38
    //           (the Rust range `1..38` is the same as TS `i = 1; i < 38`).
    // Why:      Slot 0 and slots 38, 39 are added separately by the covariance edges,
    //           so the window sums cover the middle slots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 1; i < 38; i++) {
    // ```
    for i in 1..38 {
        // What:     `r0 += x[i][0] * x[i][0] + x[i][1] * x[i][1]` adds the slot's squared
        //           magnitude (real part squared plus imaginary part squared) to the energy sum.
        // Why:      `r0` is the lag-0 covariance (band energy) of the window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // r0 += x[i][0] * x[i][0] + x[i][1] * x[i][1];
        // ```
        r0 += x[i][0] * x[i][0] + x[i][1] * x[i][1];
        // What:     Adds the real part of the lag-1 product to `r1`.
        // Why:      `r1` and `i1` together are the complex lag-1 correlation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // r1 += x[i][0] * x[i + 1][0] + x[i][1] * x[i + 1][1];
        // ```
        r1 += x[i][0] * x[i + 1][0] + x[i][1] * x[i + 1][1];
        // What:     Adds the imaginary part `x.re*y.im - x.im*y.re` of the lag-1 product to `i1`.
        // Why:      It completes the complex lag-1 correlation with `r1`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // i1 += x[i][0] * x[i + 1][1] - x[i][1] * x[i + 1][0];
        // ```
        i1 += x[i][0] * x[i + 1][1] - x[i][1] * x[i + 1][0];
        // What:     Adds the real part of the lag-2 product (slot `i` with `i + 2`) to `r2`.
        // Why:      The order-2 predictor needs the lag-2 correlation as well as lag-1.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // r2 += x[i][0] * x[i + 2][0] + x[i][1] * x[i + 2][1];
        // ```
        r2 += x[i][0] * x[i + 2][0] + x[i][1] * x[i + 2][1];
        // What:     Adds the imaginary part of the lag-2 product to `i2`.
        // Why:      It completes the complex lag-2 correlation with `r2`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // i2 += x[i][0] * x[i + 2][1] - x[i][1] * x[i + 2][0];
        // ```
        i2 += x[i][0] * x[i + 2][1] - x[i][1] * x[i + 2][0];
    }
    // What:     `return [r0, r1, i1, r2, i2];` packs the five accumulators into a fixed array
    //           and returns it to the caller.
    // Why:      The solve loop destructures this array; one array avoids five out-parameters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [r0, r1, i1, r2, i2];
    // ```
    return [r0, r1, i1, r2, i2];
}

/// What:
///     `sum_square` sums the squared magnitude of slots `lo` up to but not including `hi`
///     in one band row `row: &[Cpx; 40]`:
///     real parts into `s0`,
///     imaginary parts into `s1`,
///     two slots per loop turn,
///     and returns `s0 + s1`.
///     `#[inline]` lets the compiler paste it into `env_estimate`,
///     which calls it per band.
///     `lo: usize, hi: usize` are inclusive-start,
///     exclusive-end bounds matching slice ranges.
/// Why:
///     The high-band envelope estimate needs each band's energy over one envelope's slots;
///     keeping real and imaginary squares in two accumulators and adding the unrolled pairs
///     makes the rounding order fixed and the scalar path fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sumSquare(row: Cpx[], lo: number, hi: number): number {
///   let s0 = 0, s1 = 0, i = lo;
///   while (i + 1 < hi) {
///     s0 += row[i][0]*row[i][0]; s1 += row[i][1]*row[i][1];
///     s0 += row[i+1][0]*row[i+1][0]; s1 += row[i+1][1]*row[i+1][1];
///     i += 2;
///   }
///   if (i < hi) { s0 += row[i][0]*row[i][0]; s1 += row[i][1]*row[i][1]; }
///   return s0 + s1;
/// }
/// ```
#[inline]
pub(super) fn sum_square(
    row: &[Cpx; 40],
    lo: usize,
    hi: usize,
) -> f32 {
    // What:     Two mutable `f32` accumulators `s0` (real squares) and `s1` (imaginary squares),
    //           both 0.0, and a mutable index `i` starting at `lo`.
    // Why:      The loop advances `i` by two and the tail handles one leftover slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let s0 = 0, s1 = 0, i = lo;
    // ```
    let (mut s0, mut s1) = (0f32, 0f32);
    let mut i = lo;
    // What:     The `while i + 1 < hi` loop runs while two whole slots remain in the range.
    // Why:      Pairing two slots per turn lets the compiler load both without a tail check
    //           inside the loop; the order of additions is kept exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (i + 1 < hi) {
    // ```
    while i + 1 < hi {
        // What:     Adds slot `i`'s real square to `s0` and imaginary square to `s1`.
        // Why:      These two sums together are the slot's squared magnitude.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // s0 += row[i][0] * row[i][0];
        // s1 += row[i][1] * row[i][1];
        // ```
        s0 += row[i][0] * row[i][0];
        s1 += row[i][1] * row[i][1];
        // What:     Adds slot `i + 1`'s real and imaginary squares to the same accumulators.
        // Why:      Unrolling the pair halves the loop-condition checks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // s0 += row[i + 1][0] * row[i + 1][0];
        // s1 += row[i + 1][1] * row[i + 1][1];
        // ```
        s0 += row[i + 1][0] * row[i + 1][0];
        s1 += row[i + 1][1] * row[i + 1][1];
        // What:     `i += 2` advances to the next pair of slots.
        // Why:      Two slots were just consumed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // i += 2;
        // ```
        i += 2;
    }
    // What:     When one slot remains (`i < hi`), the `if` adds its real and imaginary squares.
    // Why:      The loop stops when fewer than two slots are left, so the odd last slot still
    //           contributes to the energy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (i < hi) {
    //   s0 += row[i][0] * row[i][0];
    //   s1 += row[i][1] * row[i][1];
    // }
    // ```
    if i < hi {
        // What:     Adds the last slot's real square to `s0`.
        // Why:      Completes the energy sum when the range has odd length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // s0 += row[i][0] * row[i][0];
        // ```
        s0 += row[i][0] * row[i][0];
        // What:     Adds the last slot's imaginary square to `s1`.
        // Why:      Completes the imaginary energy part too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // s1 += row[i][1] * row[i][1];
        // ```
        s1 += row[i][1] * row[i][1];
    }
    // What:     `return s0 + s1;` adds the two partial sums and returns the band's energy.
    // Why:      The two-parts-in-two-accumulators order is part of the rounded result;
    //           adding at the end keeps that order while letting each accumulator be a tight sum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return s0 + s1;
    // ```
    return s0 + s1;
}
