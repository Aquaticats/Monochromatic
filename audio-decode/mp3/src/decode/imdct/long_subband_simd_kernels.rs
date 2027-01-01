//! What:
//!     One long subband's whole hybrid IMDCT pass in registers,
//!     written three times for the three SIMD instruction sets this crate supports:
//!     AVX on x86-64,
//!     wasm SIMD128 on wasm32,
//!     and NEON on AArch64.
//!     Each function runs the 18 dot products,
//!     the window and its two mirrors,
//!     the overlap-add,
//!     the new overlap and the frequency inversion without writing the 36-sample windowed buffer
//!     back to memory between steps.
//! Why:
//!     A long subband's transform is 18 cosine dot products followed by a window and an overlap-add.
//!     The older scalar path wrote each windowed sample into a 36-float local and then read it back
//!     in vector loads to add the overlap;
//!     the core cannot forward a vector load from a series of single-float stores,
//!     and a measurement with the mirror and window stubbed out read 1.17 times the whole decode time.
//!     Keeping the window and mirrors in the same registers as the dot-product accumulators removes
//!     that store-to-load stall while keeping every multiplication and addition in the scalar order.
//!
//! What the sound gets:
//!     For a long block,
//!     one frequency line at the bottom of a subband gives a rising then falling 36-sample wave.
//!     With the long window `w[n] = sin(pi/36 * (n + 0.5))`,
//!     line `k = 0` at amplitude 1 gives first sample `cos(19 * pi/72) * w[0]`,
//!     about `0.6756 * 0.0436`,
//!     about `0.0295`,
//!     and the waveform reaches its largest magnitude near the middle where the window is near 1.
//!     The second 18 samples are saved as the overlap for the next granule;
//!     when that granule's first 18 samples are added to this saved tail,
//!     the two halves of the window cross-fade so a steady tone stays steady instead of pulsing.
//!     On every odd subband the kernel negates every odd output sample,
//!     flipping the band's upper half so the next alias-reduction step can cancel its mirror image.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function longSubbandAvx(lines: Float32Array, win: Float32Array, overlap: Float32Array, out: Float32Array, odd: boolean): void;
//! function longSubbandWasm(lines: Float32Array, win: Float32Array, overlap: Float32Array, out: Float32Array, odd: boolean): void;
//! function longSubbandNeon(lines: Float32Array, win: Float32Array, overlap: Float32Array, out: Float32Array, odd: boolean): void;
//! ```

/// What:
///     `use super::cosine_and_window_tables::cos36_t_avx;` imports the cached long cosine table
///     transposed into the lane order these kernels expect.
///     The table is `[[f32; 24]; 18]`:
///     row `k` is frequency line `k`,
///     columns `0..8` are outputs 0..7,
///     columns `8..16` are outputs 18..25,
///     columns `16` and `17` are outputs 8 and 26,
///     and columns `18..24` pad to three 8-lane vectors.
/// Why:
///     Every kernel in this file accumulates outputs in this lane order so that the mirrored half of
///     the window can be produced with one register reversal;
///     the sibling `cos36_t` uses the older order for the scalar and dot-product oracle.
///     The `#[cfg]` attribute keeps this import out of targets with none of the three SIMD twins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cos36TAvx } from './cosine_and_window_tables.ts';
/// ```
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
use super::cosine_and_window_tables::cos36_t_avx;

/// What:
///     `long_subband_avx` runs one long subband end to end in AVX registers:
///     it computes the 18 dot products for `lines[0..18]` in the lane order of `cos36_t_avx`,
///     windows and mirrors them with `win[0..36]`,
///     adds `overlap[0..18]` to the first 18 windowed samples into `out[0..18]`,
///     leaves the second 18 windowed samples in `overlap[0..18]` for the next granule,
///     and negates odd samples when `odd` is true.
///     Its siblings are [`long_subband_wasm`] and [`long_subband_neon`],
///     and it is the **D15** whole-subband form that replaces calling the dot-product kernel and then
///     writing a scalar `samp` buffer.
/// Why:
///     The scalar body produced every value in this order:
///     `samp[n] = acc * w[n]`,
///     `samp[17 - n] = (-acc) * w[17 - n]` for the first-half mirror,
///     `samp[53 - n] = acc * w[53 - n]` for the second-half mirror,
///     then `out[n] = samp[n] + overlap[n]`,
///     and finally `-out[n]` on odd samples of odd subbands.
///     The negation is done as a sign-bit XOR before the multiply,
///     exactly as unary minus flips the sign bit in the scalar form;
///     every multiply and add performs the same separate operations in the same order.
///     The tests `hybrid_matches_reference_bitwise` and `hybrid_matches_reference_hostile` pin the result bit for bit.
///
/// # Safety
///     The caller must have checked that the CPU supports AVX before calling this function.
///     `lines`,
///     `overlap` and `out` are 18 floats each,
///     and `win` is 36 floats;
///     every vector load or store starts at 0 or 10 and reads or writes 8 floats,
///     which stays inside 18.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longSubbandAvx(
///   lines: Float32Array, win: Float32Array, overlap: Float32Array, out: Float32Array, odd: boolean,
/// ): void {
///   // dot products in cos36T_avx lane order; window; mirror; overlap-add; frequency inversion
/// }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
pub(super) unsafe fn long_subband_avx(
    lines: &[f32; 18],
    win: &[f32; 36],
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    /// What:
    ///     `use std::arch::x86_64::*;` imports the x86-64 AVX intrinsics,
    ///     including `_mm256_setzero_ps`,
    ///     `_mm256_set1_ps`,
    ///     `_mm256_loadu_ps`,
    ///     `_mm256_mul_ps`,
    ///     `_mm256_add_ps`,
    ///     `_mm256_xor_ps`,
    ///     `_mm256_permute_ps`,
    ///     `_mm256_permute2f128_ps` and `_mm256_storeu_ps`.
    ///     Its siblings are the x86-64 SSE module and the AArch64 or wasm intrinsic modules;
    ///     only x86-64 compiles this import.
    /// Why:
    ///     The kernel needs explicit 8-lane operations to keep each lane's arithmetic order identical
    ///     to the scalar path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in, using an x86-64 AVX SIMD library mapping to these intrinsics.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     `let ct = cos36_t_avx();` borrows the cached 18-by-24 cosine table in AVX lane order.
    // Why:
    //     Its row `k` is the 24-lane cosine vector for frequency line `k`,
    //     already ordered so outputs 0..7, 18..25 and the pair 8 and 26 land where the code below
    //     reads them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = cos36TAvx();
    // ```
    let ct = cos36_t_avx();
    // What:
    //     The `unsafe { ... }` block below wraps all raw pointer loads, stores and AVX intrinsics in
    //     this kernel.
    //     Its leading `SAFETY` comment records the bounds proof:
    //     `ct` rows are 24 floats and the loads read at offsets 0, 8 and 16;
    //     `win` is 36 floats and the loads read at 0, 10, 18 and 28;
    //     `overlap` and `out` are 18 floats and their 8-float spans start at 0 and 10.
    // Why:
    //     Keeping every load and store inside one clearly bounded block makes the safety obligation
    //     visible beside the types that satisfy it.
    //
    // SAFETY: AVX per this fn's contract; every load/store below is inside a
    // fixed-size array (`ct` rows are 24, `win` 36, `overlap`/`out` 18: the
    // 8-float spans start at 0 or 10, and 10 + 8 = 18).
    // In TS you'd write (pseudocode):
    // ```ts
    // // All following vector and pointer operations are in this unsafe block.
    // ```
    unsafe {
        // What:
        //     `let mut acc = [_mm256_setzero_ps(); 3];` makes three 8-lane zero vectors,
        //     the accumulators for the three lane groups of `cos36_t_avx`.
        //     `_mm256_setzero_ps()` creates a zero vector and `[value; 3]` repeats it three times in a
        //     fixed array;
        //     `mut` allows the loop below to replace each vector.
        // Why:
        //     Each accumulator owns 8 outputs and starts at positive zero so the sign of a zero result
        //     matches the scalar dot product.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let acc = [vec8(0), vec8(0), vec8(0)];
        // ```
        let mut acc = [_mm256_setzero_ps(); 3];
        // What:
        //     `for (k, row) in ct.iter().enumerate()` walks the 18 frequency rows with index `k`,
        //     and `let x = _mm256_set1_ps(lines[k]);` broadcasts frequency line `k` into all eight
        //     lanes of `x`.
        // Why:
        //     The outer loop keeps `k` in order for every output,
        //     and the broadcast feeds all three accumulator groups with the same frequency line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 18; k++) {
        //   const x = splat8(lines[k]);
        // ```
        for (k, row) in ct.iter().enumerate() {
            // What:
            //     `let x = _mm256_set1_ps(lines[k]);` copies frequency line `k` into an 8-lane vector.
            // Why:
            //     Every lane in row `k` multiplies by this same line value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   const x = splat8(lines[k]);
            // ```
            let x = _mm256_set1_ps(lines[k]);
            // What:
            //     `for (v, accv) in acc.iter_mut().enumerate()` walks the three accumulator vectors,
            //     with `v = 0, 1, 2` choosing which eight columns of `row` to load;
            //     `_mm256_loadu_ps(row.as_ptr().add(v * 8))` reads eight unaligned `f32`s from the
            //     table,
            //     and `*accv = _mm256_add_ps(*accv, _mm256_mul_ps(c, x))` adds the lane-wise product
            //     into the accumulator.
            // Why:
            //     This is the same dot product as `imdct36_avx`,
            //     now in the lane order whose outputs pair with the register reversal used for the
            //     window below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   for (let v = 0; v < 3; v++) {
            //     const c = load8(row, v * 8);
            //     acc[v] = add8(acc[v], mul8(c, x));
            //   }
            // }
            // ```
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = _mm256_loadu_ps(row.as_ptr().add(v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(c, x));
            }
        }
        // What:
        //     `let [a, b, c] = acc;` destructures the three finished accumulator vectors into `a`,
        //     `b` and `c`:
        //     `a` holds outputs 0..7,
        //     `b` holds outputs 18..25,
        //     and `c` holds outputs 8 and 26 in lanes 0 and 1,
        //     with padding in lanes 2..7.
        // Why:
        //     Naming each group makes the window equations below read like the scalar formulas.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [a, b, c] = acc;
        // ```
        let [a, b, c] = acc;
        // What:
        //     `let sign = _mm256_set1_ps(-0.0);` makes a vector whose every lane is negative zero,
        //     used as the XOR mask that flips sign bits.
        // Why:
        //     The scalar first-half mirror multiplies `-acc` by the window;
        //     XORing with `-0.0` produces `-acc` bit for bit,
        //     including for negative zero and infinity.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sign = splat8(-0);
        // ```
        let sign = _mm256_set1_ps(-0.0);
        // What:
        //     `let rev = |x: __m256| { let r = _mm256_permute_ps(x, 0x1B); return _mm256_permute2f128_ps(r, r, 0x01); };`
        //     defines a closure `rev` that reverses the eight lanes of an AVX vector.
        //     `_mm256_permute_ps(x, 0x1B)` reverses the four lanes inside each 128-bit half,
        //     and `_mm256_permute2f128_ps(r, r, 0x01)` swaps the two 128-bit halves;
        //     the explicit `return` sends the reversed vector back to the caller.
        //     `__m256` is the 8-lane AVX register type.
        // Why:
        //     In lane order `a = outputs 0..7`,
        //     reversing gives outputs 7..0,
        //     which are exactly the mirror partners `17 - n` for the first-half window in reverse
        //     sample position.
        //     Similarly reversing `b` gives outputs 25..18 for the second-half mirror.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rev = (x: Vec8): Vec8 => reverseLanes8(x);
        // ```
        let rev = |x: __m256| {
            let r = _mm256_permute_ps(x, 0x1B);
            return _mm256_permute2f128_ps(r, r, 0x01);
        };
        // What:
        //     `let w = win.as_ptr();` takes a raw read-only pointer to the 36-float window array.
        // Why:
        //     The window loads below use offsets like `w.add(10)` and `w.add(18)` into the exact
        //     window samples the scalar formulas name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const w = win;
        // ```
        let w = win.as_ptr();
        // What:
        //     `let mut cc = [0f32; 8];` allocates eight local floats to receive the `c` vector,
        //     and `_mm256_storeu_ps(cc.as_mut_ptr(), c);` stores its eight lanes into that local array.
        //     Then `let (acc8, acc26) = (cc[0], cc[1]);` copies out lane 0 (output 8) and lane 1
        //     (output 26).
        // Why:
        //     Those two outputs have their own scalar-multiply positions `samp[8]`,
        //     `samp[9]`, `samp[26]` and `samp[27]` outside the 8-wide groups,
        //     so extracting them once here keeps the rest of the window arithmetic fully vectorized.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cc = storeToArray8(c);
        // const acc8 = cc[0], acc26 = cc[1];
        // ```
        let mut cc = [0f32; 8];
        _mm256_storeu_ps(cc.as_mut_ptr(), c);
        let (acc8, acc26) = (cc[0], cc[1]);
        // What:
        //     `let s_lo = _mm256_mul_ps(a, _mm256_loadu_ps(w));` multiplies outputs 0..7 by window
        //     samples `w[0..8]`, giving `samp[0..8]`.
        //     `let s_hi = _mm256_mul_ps(_mm256_xor_ps(rev(a), sign), _mm256_loadu_ps(w.add(10)));`
        //     negates the reversed `a` (outputs 7..0),
        //     multiplies by window samples `w[10..18]`,
        //     giving `samp[10..18]` (samples 10 through 17 in order).
        //     The scalar rule for the first half is:
        //     for `n = 0..9`, `samp[n] = acc[n] * w[n]`,
        //     and for `n = 0..9`, `samp[17 - n] = -acc[n] * w[17 - n]`;
        //     `s_lo` covers `n = 0..7`,
        //     `s_hi` covers the mirrored `n = 7..0` at samples 10..17,
        //     and the two scalar lines below cover `n = 8` at samples 8 and 9.
        // Why:
        //     Reversing `a` before the multiply puts each output's cosine sum next to its mirror
        //     window sample,
        //     and XOR with `sign` performs the scalar's unary minus before multiplying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sLo = mul8(a, load8(w, 0));
        // const sHi = mul8(xor8(rev(a), sign), load8(w, 10));
        // ```
        let s_lo = _mm256_mul_ps(a, _mm256_loadu_ps(w));
        let s_hi = _mm256_mul_ps(_mm256_xor_ps(rev(a), sign), _mm256_loadu_ps(w.add(10)));
        // What:
        //     `let s8 = acc8 * win[8];` is the scalar product for output 8's own position,
        //     and `let s9 = -acc8 * win[9];` is output 8's mirrored position 9 with the minus applied
        //     to `acc8` first.
        // Why:
        //     In the scalar rule `samp[9] = -acc[8] * w[9]`,
        //     and unary minus before multiply matches the XOR sign flip used for the vector lanes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s8 = acc8 * win[8];
        // const s9 = -acc8 * win[9];
        // ```
        let s8 = acc8 * win[8];
        let s9 = -acc8 * win[9];
        // What:
        //     `let t_lo = _mm256_mul_ps(b, _mm256_loadu_ps(w.add(18)));` multiplies outputs 18..25
        //     by window samples 18..25 into the first eight samples of the new overlap.
        //     `let t_hi = _mm256_mul_ps(rev(b), _mm256_loadu_ps(w.add(28)));` multiplies the reversed
        //     outputs 25..18 by window samples 28..35 into the last eight samples of the new overlap.
        //     `let t8 = acc26 * win[26];` and `let t9 = acc26 * win[27];` fill the two middle scalar
        //     samples of the second half.
        //     The scalar second-half rule is `samp[53 - n] = acc[n] * w[53 - n]` for `n = 18..26`,
        //     with no minus sign;
        //     `t_lo` covers `n = 18..25` at samples 18..25,
        //     `t_hi` covers the mirrored `n = 25..18` at samples 28..35,
        //     and `t8`, `t9` cover `n = 26` at samples 26 and 27.
        // Why:
        //     Those sums are the new 18-sample tail for the next granule,
        //     and the second-half mirror has the same sign as the original because its cosine rows are
        //     symmetric.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tLo = mul8(b, load8(w, 18));
        // const tHi = mul8(rev(b), load8(w, 28));
        // const t8 = acc26 * win[26];
        // const t9 = acc26 * win[27];
        // ```
        let t_lo = _mm256_mul_ps(b, _mm256_loadu_ps(w.add(18)));
        let t_hi = _mm256_mul_ps(rev(b), _mm256_loadu_ps(w.add(28)));
        let t8 = acc26 * win[26];
        let t9 = acc26 * win[27];
        // What:
        //     `let ov = overlap.as_mut_ptr();` and `let o = out.as_mut_ptr();` take raw mutable
        //     pointers to the overlap tail and the output array.
        // Why:
        //     The overlap-add reads `ov` and then overwrites it with the new tail,
        //     and the stores to `out` proceed through `o`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ov = overlap;
        // const o = out;
        // ```
        let ov = overlap.as_mut_ptr();
        let o = out.as_mut_ptr();
        // What:
        //     `let mut o_lo = _mm256_add_ps(s_lo, _mm256_loadu_ps(ov));` adds overlap samples 0..7
        //     to `s_lo`,
        //     and `o_hi = _mm256_add_ps(s_hi, _mm256_loadu_ps(ov.add(10)))` adds overlap samples
        //     10..17 to `s_hi`.
        //     `let o8 = s8 + overlap[8];` adds overlap sample 8,
        //     and `let mut o9 = s9 + overlap[9];` adds overlap sample 9.
        //     The scalar loop does `out[n] = samp[n] + overlap[n]` for `n = 0..18`;
        //     together these cover all 18 output samples in the same addition order, `samp` first.
        // Why:
        //     The first 18 output samples are the current granule's windowed first half plus the
        //     previous granule's saved second half.
        //     Keeping them in `mut` variables lets the frequency inversion flip signs in registers
        //     before storing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let oLo = add8(sLo, load8(ov, 0));
        // let oHi = add8(sHi, load8(ov, 10));
        // const o8 = s8 + overlap[8];
        // let o9 = s9 + overlap[9];
        // ```
        let mut o_lo = _mm256_add_ps(s_lo, _mm256_loadu_ps(ov));
        let mut o_hi = _mm256_add_ps(s_hi, _mm256_loadu_ps(ov.add(10)));
        let o8 = s8 + overlap[8];
        let mut o9 = s9 + overlap[9];
        // What:
        //     `if odd { ... }` applies frequency inversion only when the subband index is odd.
        //     Inside, `odd_sign` is the vector `[0, -0, 0, -0, 0, -0, 0, -0]`;
        //     XORing `o_lo` and `o_hi` with it negates lanes 1, 3, 5 and 7.
        //     Because `o_lo` holds samples 0..7 and `o_hi` holds samples 10..17 (both starting at an
        //     even sample number),
        //     lanes 1, 3, 5 and 7 are exactly the odd samples 1, 3, 5, 7 and 11, 13, 15, 17.
        //     `o9 = -o9;` negates scalar sample 9, the remaining odd sample in 0..17.
        // Why:
        //     The scalar frequency-inversion loop negates odd indices of odd subbands after the
        //     overlap-add.
        //     XOR with `-0.0` is sign-bit negation and matches unary minus for every float bit pattern.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (odd) {
        //   const oddSign = [0, -0, 0, -0, 0, -0, 0, -0];
        //   oLo = xor8(oLo, oddSign);
        //   oHi = xor8(oHi, oddSign);
        //   o9 = -o9;
        // }
        // ```
        if odd {
            let odd_sign = _mm256_setr_ps(0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0);
            o_lo = _mm256_xor_ps(o_lo, odd_sign);
            o_hi = _mm256_xor_ps(o_hi, odd_sign);
            o9 = -o9;
        }
        // What:
        //     The next six statements store the finished first half into `out` and the new tail into
        //     `overlap`:
        //     `_mm256_storeu_ps(o, o_lo)` writes `out[0..8]`,
        //     `_mm256_storeu_ps(o.add(10), o_hi)` writes `out[10..18]`,
        //     `out[8] = o8` and `out[9] = o9` fill the two scalar positions,
        //     `_mm256_storeu_ps(ov, t_lo)` writes `overlap[0..8]` with `samp[18..26]`,
        //     `_mm256_storeu_ps(ov.add(10), t_hi)` writes `overlap[10..18]` with `samp[28..36]`,
        //     and `overlap[8] = t8`, `overlap[9] = t9` fill the two scalar overlap positions.
        // Why:
        //     After this store pass `out` holds the 18 samples for synthesis,
        //     and `overlap` holds the 18 samples the next granule will add to its own first half.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // store8(o, 0, oLo);
        // store8(o, 10, oHi);
        // out[8] = o8;
        // out[9] = o9;
        // store8(ov, 0, tLo);
        // store8(ov, 10, tHi);
        // overlap[8] = t8;
        // overlap[9] = t9;
        // ```
        _mm256_storeu_ps(o, o_lo);
        _mm256_storeu_ps(o.add(10), o_hi);
        out[8] = o8;
        out[9] = o9;
        _mm256_storeu_ps(ov, t_lo);
        _mm256_storeu_ps(ov.add(10), t_hi);
        overlap[8] = t8;
        overlap[9] = t9;
    }
}

/// What:
///     `long_subband_wasm` is the wasm SIMD128 twin of [`long_subband_avx`]:
///     it runs the same dot products in [`cos36_t_avx`] lane order,
///     the same window and mirror equations,
///     overlap-add,
///     new overlap and frequency inversion,
///     four lanes at a time in five accumulators.
///     Its siblings are [`long_subband_avx`] and [`long_subband_neon`];
///     `simd128` is a compile-time feature,
///     so no runtime check is needed.
/// Why:
///     Wasm has 4-lane float vectors,
///     so the 18 outputs use five vectors:
///     `a0` and `a1` cover outputs 0..7,
///     `b0` and `b1` cover outputs 18..25,
///     and `c` covers outputs 8 and 26 in its first two lanes.
///     The scalar mirror,
///     window and overlap-add tail cost more on wasm than the dot products did,
///     which is why this whole-subband kernel exists there too.
///     It is pinned bit for bit by `hybrid_matches_reference_bitwise`,
///     `hybrid_matches_reference_hostile` and `long_subband_starts_from_positive_zero`.
///
/// # Safety
///     `simd128` is a compile-time feature here;
///     every vector access stays inside the fixed-size arrays:
///     `ct` rows are 24 floats and the loads read lanes 0..20,
///     `win` is 36 floats with loads at 0, 4, 10, 14, 18, 22, 28 and 32,
///     and `overlap` and `out` are 18 floats with spans at 0, 4, 10 and 14.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longSubbandWasm(
///   lines: Float32Array, win: Float32Array, overlap: Float32Array, out: Float32Array, odd: boolean,
/// ): void {
///   // five v128 accumulators; window; mirror; overlap-add; frequency inversion
/// }
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn long_subband_wasm(
    lines: &[f32; 18],
    win: &[f32; 36],
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    /// What:
    ///     `use std::arch::wasm32::*;` imports wasm SIMD128 intrinsics,
    ///     such as `f32x4_splat`,
    ///     `v128_load`,
    ///     `f32x4_mul`,
    ///     `f32x4_add`,
    ///     `i32x4_shuffle`,
    ///     `f32x4_extract_lane`,
    ///     `f32x4_neg` and `v128_store`.
    ///     Its siblings are the x86-64 and AArch64 intrinsic modules and scalar arithmetic;
    ///     only wasm32 builds with `simd128` compile it.
    /// Why:
    ///     The kernel performs every window,
    ///     mirror and overlap step in `v128` registers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in, using a wasm SIMD library mapping to these intrinsics.
    /// ```
    use std::arch::wasm32::*;
    // What:
    //     `let ct = cos36_t_avx();` borrows the shared lane-ordered long cosine table.
    // Why:
    //     Its row `k` supplies five 4-lane pieces that together cover the 24 padded columns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = cos36TAvx();
    // ```
    let ct = cos36_t_avx();
    // What:
    //     The `unsafe { ... }` block contains the raw pointer loads and stores;
    //     its `SAFETY` comment states the exact offsets into the fixed arrays.
    // Why:
    //     One block binds the wasm SIMD safety assumptions to the pointer arithmetic below.
    //
    // SAFETY: `ct` rows are 24 floats and the loads read lanes 0..20; `win` is
    // 36 and the loads start at 0, 4, 10, 14, 18, 22, 28 and 32; `overlap` and
    // `out` are 18 and the four-float spans start at 0, 4, 10 and 14.
    // In TS you'd write (pseudocode):
    // ```ts
    // // All following vector and pointer operations are in this unsafe block.
    // ```
    unsafe {
        // What:
        //     `let z = f32x4_splat(0.0);` makes one all-zero 4-lane vector,
        //     and `let (mut a0, mut a1, mut b0, mut b1, mut c) = (z, z, z, z, z);` declares the five
        //     dot-product accumulators all starting at positive zero.
        // Why:
        //     Five four-lane vectors cover the 24-column table in the same lane order the AVX kernel
        //     uses, and starting at positive zero preserves the scalar zero signs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const z = vec4(0);
        // let [a0, a1, b0, b1, c] = [z, z, z, z, z];
        // ```
        let z = f32x4_splat(0.0);
        let (mut a0, mut a1, mut b0, mut b1, mut c) = (z, z, z, z, z);
        // What:
        //     `for (k, row) in ct.iter().enumerate()` walks the 18 frequency rows,
        //     broadcasting `lines[k]` to four lanes in `x`,
        //     and adding the five 4-lane pieces of `row` into the five accumulators in one iteration.
        // Why:
        //     The five accumulator updates preserve the scalar `k` order,
        //     with separate `f32x4_mul` and `f32x4_add` that round twice like the scalar path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 18; k++) {
        //   const x = splat4(lines[k]);
        //   const r = ct[k];
        //   a0 = add4(a0, mul4(load4(r, 0), x));
        //   // ...same for a1, b0, b1, c...
        // }
        // ```
        for (k, row) in ct.iter().enumerate() {
            // What:
            //     `let x = f32x4_splat(lines[k]);` broadcasts frequency line `k` four ways,
            //     and `let r = row.as_ptr();` takes the raw pointer to row `k`'s first float.
            // Why:
            //     Every load below is at a fixed 4-float offset from `r`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   const x = splat4(lines[k]);
            //   const r = row;
            // ```
            let x = f32x4_splat(lines[k]);
            let r = row.as_ptr();
            // What:
            //     Each assignment updates one 4-lane accumulator:
            //     `a0` from `r + 0` (outputs 0..4),
            //     `a1` from `r + 4` (outputs 4..8),
            //     `b0` from `r + 8` (outputs 18..22),
            //     `b1` from `r + 12` (outputs 22..26),
            //     and `c` from `r + 16` (outputs 8 and 26 in lanes 0 and 1).
            //     Each `v128_load(r.add(offset).cast())` reads four floats as a 16-byte vector;
            //     `f32x4_mul` and `f32x4_add` are separate operations.
            // Why:
            //     This is the same lane-ordered dot product as the AVX kernel,
            //     split across five 4-lane registers instead of three 8-lane ones.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   a0 = add4(a0, mul4(load4(r, 0), x));
            //   a1 = add4(a1, mul4(load4(r, 4), x));
            //   b0 = add4(b0, mul4(load4(r, 8), x));
            //   b1 = add4(b1, mul4(load4(r, 12), x));
            //   c  = add4(c,  mul4(load4(r, 16), x));
            // ```
            a0 = f32x4_add(a0, f32x4_mul(v128_load(r.cast()), x));
            a1 = f32x4_add(a1, f32x4_mul(v128_load(r.add(4).cast()), x));
            b0 = f32x4_add(b0, f32x4_mul(v128_load(r.add(8).cast()), x));
            b1 = f32x4_add(b1, f32x4_mul(v128_load(r.add(12).cast()), x));
            c = f32x4_add(c, f32x4_mul(v128_load(r.add(16).cast()), x));
        }
        // What:
        //     `let acc8 = f32x4_extract_lane::<0>(c);` and `let acc26 = f32x4_extract_lane::<1>(c);`
        //     copy lane 0 and lane 1 out of the fifth accumulator into scalar `f32`s named `acc8`
        //     and `acc26`.
        //     The const generic `::<0>` and `::<1>` select the lane at compile time.
        // Why:
        //     These are the two outputs that sit outside the four-lane groups,
        //     the same two values the AVX kernel extracts from its `c` vector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const acc8 = extractLane(c, 0);
        // const acc26 = extractLane(c, 1);
        // ```
        let acc8 = f32x4_extract_lane::<0>(c);
        let acc26 = f32x4_extract_lane::<1>(c);
        // What:
        //     `let rev = |x: v128| return i32x4_shuffle::<3, 2, 1, 0>(x, x);` defines a closure that
        //     reverses four `f32` lanes by shuffling the 32-bit integer lanes in order `3, 2, 1, 0`.
        //     `v128` is the 16-byte wasm vector type and the const generic indices are compile-time
        //     lane positions.
        // Why:
        //     The mirror multiplies reversed accumulator lanes by forward window lanes,
        //     exactly as `rev` in the AVX kernel does for eight lanes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rev = (x: Vec4): Vec4 => reverseLanes4(x);
        // ```
        let rev = |x: v128| return i32x4_shuffle::<3, 2, 1, 0>(x, x);
        // What:
        //     `let w = win.as_ptr();` takes the raw pointer to the 36-float window,
        //     and `let ld = |p: *const f32| return v128_load(p.cast());` defines a closure that loads
        //     four floats from any pointer `p` as a `v128`.
        //     `*const f32` is a raw read pointer, and `.cast()` changes its element type for the
        //     vector load.
        // Why:
        //     The window and overlap logic needs many 4-float loads at fixed offsets;
        //     naming the load once keeps the equations below short and shows every offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const w = win;
        // const ld = (p: number): Vec4 => load4(w, p);
        // ```
        let w = win.as_ptr();
        let ld = |p: *const f32| return v128_load(p.cast());
        // What:
        //     The next six lines compute the first half's windowed samples:
        //     `s0 = a0 * w[0..4]`,
        //     `s1 = a1 * w[4..8]`,
        //     `s2 = -rev(a1) * w[10..14]`,
        //     `s3 = -rev(a0) * w[14..18]`,
        //     `s8 = acc8 * win[8]`,
        //     and `s9 = -acc8 * win[9]`.
        //     The scalar rule is `samp[n] = acc[n] * w[n]` and `samp[17 - n] = -acc[n] * w[17 - n]`;
        //     `s0` and `s1` cover outputs 0..7 at samples 0..7,
        //     `s2` covers reversed outputs 7..4 at samples 10..13,
        //     `s3` covers reversed outputs 3..0 at samples 14..17,
        //     and `s8`, `s9` cover output 8 at samples 8 and 9.
        // Why:
        //     These are the first 18 samples before overlap-add,
        //     computed with `f32x4_neg` as the sign flip before multiplying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s0 = mul4(a0, ld(w, 0));
        // const s1 = mul4(a1, ld(w, 4));
        // const s2 = mul4(neg4(rev(a1)), ld(w, 10));
        // const s3 = mul4(neg4(rev(a0)), ld(w, 14));
        // const s8 = acc8 * win[8];
        // const s9 = -acc8 * win[9];
        // ```
        let s0 = f32x4_mul(a0, ld(w));
        let s1 = f32x4_mul(a1, ld(w.add(4)));
        let s2 = f32x4_mul(f32x4_neg(rev(a1)), ld(w.add(10)));
        let s3 = f32x4_mul(f32x4_neg(rev(a0)), ld(w.add(14)));
        let s8 = acc8 * win[8];
        let s9 = -acc8 * win[9];
        // What:
        //     The next six lines compute the second half, which becomes the new overlap:
        //     `t0 = b0 * w[18..22]`,
        //     `t1 = b1 * w[22..26]`,
        //     `t2 = rev(b1) * w[28..32]`,
        //     `t3 = rev(b0) * w[32..36]`,
        //     `t8 = acc26 * win[26]`,
        //     and `t9 = acc26 * win[27]`.
        //     `t0` and `t1` cover outputs 18..25 at samples 18..25,
        //     `t2` covers reversed outputs 25..22 at samples 28..31,
        //     `t3` covers reversed outputs 21..18 at samples 32..35,
        //     and `t8`, `t9` cover output 26 at samples 26 and 27 with no minus sign.
        // Why:
        //     The second-half mirror has the same sign as its source,
        //     and these 18 values are stored into `overlap` for the next granule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t0 = mul4(b0, ld(w, 18));
        // const t1 = mul4(b1, ld(w, 22));
        // const t2 = mul4(rev(b1), ld(w, 28));
        // const t3 = mul4(rev(b0), ld(w, 32));
        // const t8 = acc26 * win[26];
        // const t9 = acc26 * win[27];
        // ```
        let t0 = f32x4_mul(b0, ld(w.add(18)));
        let t1 = f32x4_mul(b1, ld(w.add(22)));
        let t2 = f32x4_mul(rev(b1), ld(w.add(28)));
        let t3 = f32x4_mul(rev(b0), ld(w.add(32)));
        let t8 = acc26 * win[26];
        let t9 = acc26 * win[27];
        // What:
        //     `let ov = overlap.as_mut_ptr();` and `let o = out.as_mut_ptr();` take the raw pointers
        //     for reading the old overlap and writing the new output and overlap.
        // Why:
        //     The next statements add the old overlap into four vectors and later overwrite the same
        //     buffer with the new tail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ov = overlap;
        // const o = out;
        // ```
        let ov = overlap.as_mut_ptr();
        let o = out.as_mut_ptr();
        // What:
        //     Four `f32x4_add` results form the output:
        //     `q0 = s0 + ov[0..4]`,
        //     `q1 = s1 + ov[4..8]`,
        //     `q2 = s2 + ov[10..14]`,
        //     `q3 = s3 + ov[14..18]`,
        //     and the two scalar sums `o8 = s8 + overlap[8]` and `o9 = s9 + overlap[9]` fill
        //     positions 8 and 9.
        //     Together they cover all 18 output positions with the same `samp + overlap` order as the
        //     scalar loop.
        // Why:
        //     `q0` and `q1` cover samples 0..8,
        //     `q2` covers samples 10..14,
        //     `q3` covers samples 14..18,
        //     and the scalar positions fill the two gaps at 8 and 9;
        //     the `mut` bindings let frequency inversion flip their signs in registers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let q0 = add4(s0, ld(ov, 0));
        // let q1 = add4(s1, ld(ov, 4));
        // let q2 = add4(s2, ld(ov, 10));
        // let q3 = add4(s3, ld(ov, 14));
        // const o8 = s8 + overlap[8];
        // let o9 = s9 + overlap[9];
        // ```
        let mut q0 = f32x4_add(s0, ld(ov));
        let mut q1 = f32x4_add(s1, ld(ov.add(4)));
        let mut q2 = f32x4_add(s2, ld(ov.add(10)));
        let mut q3 = f32x4_add(s3, ld(ov.add(14)));
        let o8 = s8 + overlap[8];
        let mut o9 = s9 + overlap[9];
        // What:
        //     `if odd { ... }` builds `let m = f32x4(0.0, -0.0, 0.0, -0.0);` from four scalar lane
        //     values and XORs each output vector with `m`,
        //     flipping the sign bit of lanes 1 and 3.
        //     `q0` starts at sample 0 and `q1` at sample 4, so both start at even samples and lanes
        //     1 and 3 are odd samples 1, 3 and 5, 7;
        //     `q2` at sample 10 and `q3` at sample 14 likewise flip samples 11, 13 and 15, 17.
        //     `o9 = -o9;` flips the remaining odd sample 9.
        // Why:
        //     This is the frequency inversion of odd subbands applied after overlap-add,
        //     exactly as in the AVX and scalar forms.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (odd) {
        //   const m = vec4(0, -0, 0, -0);
        //   q0 = xor4(q0, m); q1 = xor4(q1, m); q2 = xor4(q2, m); q3 = xor4(q3, m);
        //   o9 = -o9;
        // }
        // ```
        if odd {
            let m = f32x4(0.0, -0.0, 0.0, -0.0);
            q0 = v128_xor(q0, m);
            q1 = v128_xor(q1, m);
            q2 = v128_xor(q2, m);
            q3 = v128_xor(q3, m);
            o9 = -o9;
        }
        // What:
        //     The stores write `q0`, `q1`, `q2`, `q3` into `out` at offsets 0, 4, 10 and 14,
        //     `o8` and `o9` into `out[8]` and `out[9]`,
        //     then `t0`, `t1`, `t2`, `t3` into `overlap` at offsets 0, 4, 10 and 14,
        //     and `t8`, `t9` into `overlap[8]` and `overlap[9]`.
        //     Each `v128_store` writes four floats through a cast pointer;
        //     the offsets together cover all 18 positions of each array.
        // Why:
        //     After these stores, `out` holds the first half for synthesis and `overlap` holds the
        //     second half for the next granule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // store4(o, 0, q0); store4(o, 4, q1); store4(o, 10, q2); store4(o, 14, q3);
        // out[8] = o8; out[9] = o9;
        // store4(ov, 0, t0); store4(ov, 4, t1); store4(ov, 10, t2); store4(ov, 14, t3);
        // overlap[8] = t8; overlap[9] = t9;
        // ```
        v128_store(o.cast(), q0);
        v128_store(o.add(4).cast(), q1);
        v128_store(o.add(10).cast(), q2);
        v128_store(o.add(14).cast(), q3);
        out[8] = o8;
        out[9] = o9;
        v128_store(ov.cast(), t0);
        v128_store(ov.add(4).cast(), t1);
        v128_store(ov.add(10).cast(), t2);
        v128_store(ov.add(14).cast(), t3);
        overlap[8] = t8;
        overlap[9] = t9;
    }
}

/// What:
///     `long_subband_neon` is the AArch64 NEON twin of [`long_subband_wasm`]:
///     the same five 4-lane accumulator layout in [`cos36_t_avx`] lane order,
///     the same window,
///     mirror,
///     overlap-add,
///     new overlap and frequency inversion.
///     Its siblings are [`long_subband_avx`] and [`long_subband_wasm`];
///     NEON is baseline on AArch64 and needs no runtime feature check.
/// Why:
///     AArch64 gets the same whole-subband register path as x86-64 and wasm,
///     with separate `vmulq_f32` and `vaddq_f32` operations so every lane keeps the scalar rounding
///     order and matches the reference bit for bit,
///     pinned by `hybrid_matches_reference_bitwise`,
///     `hybrid_matches_reference_hostile` and `long_subband_starts_from_positive_zero`.
///
/// # Safety
///     NEON is baseline on AArch64;
///     every access is inside a fixed-size array:
///     `ct` rows are 24 floats with loads over lanes 0..20,
///     `win` is 36 floats with loads at 0, 4, 10, 14, 18, 22, 28 and 32,
///     and `overlap` and `out` are 18 floats with spans at 0, 4, 10 and 14.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longSubbandNeon(
///   lines: Float32Array, win: Float32Array, overlap: Float32Array, out: Float32Array, odd: boolean,
/// ): void {
///   // five float32x4 accumulators; window; mirror; overlap-add; frequency inversion
/// }
/// ```
#[cfg(target_arch = "aarch64")]
pub(super) unsafe fn long_subband_neon(
    lines: &[f32; 18],
    win: &[f32; 36],
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    /// What:
    ///     `use std::arch::aarch64::*;` imports the AArch64 NEON intrinsics,
    ///     including `vdupq_n_f32`,
    ///     `vld1q_f32`,
    ///     `vmulq_f32`,
    ///     `vaddq_f32`,
    ///     `vnegq_f32`,
    ///     `vrev64q_f32`,
    ///     `vextq_f32`,
    ///     `vgetq_lane_f32::<0>`,
    ///     `vgetq_lane_f32::<1>`,
    ///     `vst1q_f32` and the `vreinterpretq` and `veorq` sign-bit helpers.
    ///     Its siblings are the x86-64 and wasm intrinsic modules and portable arithmetic;
    ///     only AArch64 compiles this import.
    /// Why:
    ///     The kernel performs every window and mirror step in four-lane NEON registers,
    ///     with explicit separate multiply and add.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in, using an AArch64 NEON SIMD library mapping to these intrinsics.
    /// ```
    use std::arch::aarch64::*;
    // What:
    //     `let ct = cos36_t_avx();` borrows the shared lane-ordered long cosine table.
    // Why:
    //     Row `k` supplies the five four-lane cosine pieces covering the 24 padded columns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = cos36TAvx();
    // ```
    let ct = cos36_t_avx();
    // What:
    //     The `unsafe { ... }` block wraps the raw pointer loads and stores;
    //     its `SAFETY` comment states the exact offsets into the fixed arrays.
    // Why:
    //     One block binds the NEON safety assumptions to the pointer arithmetic below.
    //
    // SAFETY: as in `long_subband_wasm`: `ct` rows are 24 floats and the loads
    // read lanes 0..20; `win` is 36 and the loads start at 0, 4, 10, 14, 18, 22,
    // 28 and 32; `overlap` and `out` are 18 and the spans start at 0, 4, 10, 14.
    // In TS you'd write (pseudocode):
    // ```ts
    // // All following vector and pointer operations are in this unsafe block.
    // ```
    unsafe {
        // What:
        //     `let z = vdupq_n_f32(0.0);` makes one all-zero four-lane NEON vector,
        //     and `let (mut a0, mut a1, mut b0, mut b1, mut c) = (z, z, z, z, z);` starts the five
        //     dot-product accumulators at positive zero.
        // Why:
        //     Five four-lane vectors cover the 24 padded columns in the same lane order as the AVX
        //     and wasm kernels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const z = vec4(0);
        // let [a0, a1, b0, b1, c] = [z, z, z, z, z];
        // ```
        let z = vdupq_n_f32(0.0);
        let (mut a0, mut a1, mut b0, mut b1, mut c) = (z, z, z, z, z);
        // What:
        //     `for (k, row) in ct.iter().enumerate()` walks the 18 frequency rows of the table.
        //     `let x = vdupq_n_f32(lines[k]);` broadcasts line `k` to four lanes,
        //     and `let r = row.as_ptr();` points at the row's first float.
        // Why:
        //     Each row iteration updates all five accumulators in scalar `k` order with separate
        //     `vmulq_f32` and `vaddq_f32`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 18; k++) {
        //   const x = splat4(lines[k]);
        //   const r = ct[k];
        // ```
        for (k, row) in ct.iter().enumerate() {
            // What:
            //     `let x = vdupq_n_f32(lines[k]);` fills four lanes with frequency line `k`,
            //     and `let r = row.as_ptr();` takes a raw pointer to the row.
            // Why:
            //     Every load below is a fixed four-float offset from `r`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   const x = splat4(lines[k]);
            //   const r = row;
            // ```
            let x = vdupq_n_f32(lines[k]);
            let r = row.as_ptr();
            // What:
            //     The five assignments accumulate:
            //     `a0` from `r + 0` (outputs 0..4),
            //     `a1` from `r + 4` (outputs 4..8),
            //     `b0` from `r + 8` (outputs 18..22),
            //     `b1` from `r + 12` (outputs 22..26),
            //     and `c` from `r + 16` (outputs 8 and 26 in lanes 0 and 1).
            //     `vld1q_f32` loads four floats into a `float32x4_t`;
            //     `vmulq_f32` and `vaddq_f32` are the separated multiply and add.
            // Why:
            //     This keeps each output lane's 18 terms in order and matches the scalar bits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //   a0 = add4(a0, mul4(load4(r, 0), x));
            //   a1 = add4(a1, mul4(load4(r, 4), x));
            //   b0 = add4(b0, mul4(load4(r, 8), x));
            //   b1 = add4(b1, mul4(load4(r, 12), x));
            //   c  = add4(c,  mul4(load4(r, 16), x));
            // ```
            a0 = vaddq_f32(a0, vmulq_f32(vld1q_f32(r), x));
            a1 = vaddq_f32(a1, vmulq_f32(vld1q_f32(r.add(4)), x));
            b0 = vaddq_f32(b0, vmulq_f32(vld1q_f32(r.add(8)), x));
            b1 = vaddq_f32(b1, vmulq_f32(vld1q_f32(r.add(12)), x));
            c = vaddq_f32(c, vmulq_f32(vld1q_f32(r.add(16)), x));
        }
        // What:
        //     `let acc8 = vgetq_lane_f32::<0>(c);` and `let acc26 = vgetq_lane_f32::<1>(c);`
        //     copy lanes 0 and 1 of `c` into scalar `f32`s.
        //     The const generic `::<0>` and `::<1>` select the lane at compile time.
        // Why:
        //     Outputs 8 and 26 sit outside the four-lane output groups and are multiplied as scalars
        //     next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const acc8 = extractLane(c, 0);
        // const acc26 = extractLane(c, 1);
        // ```
        let acc8 = vgetq_lane_f32::<0>(c);
        let acc26 = vgetq_lane_f32::<1>(c);
        // What:
        //     `let rev = |x: float32x4_t| { let r = vrev64q_f32(x); return vextq_f32::<2>(r, r); };`
        //     defines a closure that reverses four floats:
        //     `vrev64q_f32` swaps the two floats in each 64-bit pair,
        //     and `vextq_f32::<2>(r, r)` takes the last two lanes of `r` followed by the first two,
        //     producing the full lane reversal.
        //     `float32x4_t` is the four-lane NEON float vector type.
        // Why:
        //     Reversing accumulator lanes pairs each output with its mirrored window sample,
        //     as in the AVX and wasm kernels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rev = (x: Vec4): Vec4 => reverseLanes4(x);
        // ```
        let rev = |x: float32x4_t| {
            let r = vrev64q_f32(x);
            return vextq_f32::<2>(r, r);
        };
        // What:
        //     `let w = win.as_ptr();` takes the raw pointer to the 36-float window.
        // Why:
        //     The window loads below use fixed offsets from this pointer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const w = win;
        // ```
        let w = win.as_ptr();
        // What:
        //     The first six products form the first half's windowed samples:
        //     `s0 = a0 * w[0..4]`,
        //     `s1 = a1 * w[4..8]`,
        //     `s2 = -rev(a1) * w[10..14]`,
        //     `s3 = -rev(a0) * w[14..18]`,
        //     `s8 = acc8 * win[8]`,
        //     and `s9 = -acc8 * win[9]`.
        //     `vnegq_f32` flips the sign of the reversed vector before the multiply,
        //     matching the scalar unary minus.
        // Why:
        //     These are samples 0..18 before overlap-add,
        //     including the first-half mirror at samples 10..18 with its minus sign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s0 = mul4(a0, load4(w, 0));
        // const s1 = mul4(a1, load4(w, 4));
        // const s2 = mul4(neg4(rev(a1)), load4(w, 10));
        // const s3 = mul4(neg4(rev(a0)), load4(w, 14));
        // const s8 = acc8 * win[8];
        // const s9 = -acc8 * win[9];
        // ```
        let s0 = vmulq_f32(a0, vld1q_f32(w));
        let s1 = vmulq_f32(a1, vld1q_f32(w.add(4)));
        let s2 = vmulq_f32(vnegq_f32(rev(a1)), vld1q_f32(w.add(10)));
        let s3 = vmulq_f32(vnegq_f32(rev(a0)), vld1q_f32(w.add(14)));
        let s8 = acc8 * win[8];
        let s9 = -acc8 * win[9];
        // What:
        //     The next six products form the second half, the new overlap:
        //     `t0 = b0 * w[18..22]`,
        //     `t1 = b1 * w[22..26]`,
        //     `t2 = rev(b1) * w[28..32]`,
        //     `t3 = rev(b0) * w[32..36]`,
        //     `t8 = acc26 * win[26]`,
        //     and `t9 = acc26 * win[27]`.
        //     There is no minus on the second-half mirror because those cosine rows are symmetric.
        // Why:
        //     These 18 values become the saved tail for the next granule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t0 = mul4(b0, load4(w, 18));
        // const t1 = mul4(b1, load4(w, 22));
        // const t2 = mul4(rev(b1), load4(w, 28));
        // const t3 = mul4(rev(b0), load4(w, 32));
        // const t8 = acc26 * win[26];
        // const t9 = acc26 * win[27];
        // ```
        let t0 = vmulq_f32(b0, vld1q_f32(w.add(18)));
        let t1 = vmulq_f32(b1, vld1q_f32(w.add(22)));
        let t2 = vmulq_f32(rev(b1), vld1q_f32(w.add(28)));
        let t3 = vmulq_f32(rev(b0), vld1q_f32(w.add(32)));
        let t8 = acc26 * win[26];
        let t9 = acc26 * win[27];
        // What:
        //     `let ov = overlap.as_mut_ptr();` and `let o = out.as_mut_ptr();` take raw pointers to the
        //     overlap and output arrays.
        // Why:
        //     The old overlap is read into `q0..q3` and later replaced by `t0..t3`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ov = overlap;
        // const o = out;
        // ```
        let ov = overlap.as_mut_ptr();
        let o = out.as_mut_ptr();
        // What:
        //     The four vector sums:
        //     `q0 = s0 + ov[0..4]`,
        //     `q1 = s1 + ov[4..8]`,
        //     `q2 = s2 + ov[10..14]`,
        //     `q3 = s3 + ov[14..18]`,
        //     plus `o8 = s8 + overlap[8]` and `o9 = s9 + overlap[9]`
        //     cover all 18 output positions with the scalar `samp + overlap` order.
        // Why:
        //     These are the first-half output samples before frequency inversion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let q0 = add4(s0, load4(ov, 0));
        // let q1 = add4(s1, load4(ov, 4));
        // let q2 = add4(s2, load4(ov, 10));
        // let q3 = add4(s3, load4(ov, 14));
        // const o8 = s8 + overlap[8];
        // let o9 = s9 + overlap[9];
        // ```
        let mut q0 = vaddq_f32(s0, vld1q_f32(ov));
        let mut q1 = vaddq_f32(s1, vld1q_f32(ov.add(4)));
        let mut q2 = vaddq_f32(s2, vld1q_f32(ov.add(10)));
        let mut q3 = vaddq_f32(s3, vld1q_f32(ov.add(14)));
        let o8 = s8 + overlap[8];
        let mut o9 = s9 + overlap[9];
        // What:
        //     `if odd { ... }` builds `let m = vreinterpretq_u32_f32(vld1q_f32([0.0, -0.0, 0.0, -0.0].as_ptr()));`
        //     from a temporary four-float mask array and reinterprets its bits as unsigned lanes;
        //     `let flip = |x: float32x4_t| { return vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(x), m)); };`
        //     XORs a vector with that mask and returns it as floats.
        //     Then `q0..q3 = flip(q0..q3)` flips lanes 1 and 3 of each four-sample group,
        //     and `o9 = -o9` flips scalar sample 9.
        // Why:
        //     Every odd subband negates its odd output samples after overlap-add;
        //     the reinterpret calls are bit-preserving casts to reach the integer XOR instruction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (odd) {
        //   const m = bitcastFloat4ToInt4([0, -0, 0, -0]);
        //   const flip = (x: Vec4): Vec4 => bitcastInt4ToFloat4(xorInt4(bitcastFloat4ToInt4(x), m));
        //   q0 = flip(q0); q1 = flip(q1); q2 = flip(q2); q3 = flip(q3);
        //   o9 = -o9;
        // }
        // ```
        if odd {
            let m = vreinterpretq_u32_f32(vld1q_f32([0.0, -0.0, 0.0, -0.0].as_ptr()));
            let flip = |x: float32x4_t| {
                return vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(x), m));
            };
            q0 = flip(q0);
            q1 = flip(q1);
            q2 = flip(q2);
            q3 = flip(q3);
            o9 = -o9;
        }
        // What:
        //     The store sequence writes `q0..q3` into `out` at offsets 0, 4, 10 and 14,
        //     `o8` and `o9` into `out[8]` and `out[9]`,
        //     then `t0..t3` into `overlap` at offsets 0, 4, 10 and 14,
        //     and `t8`, `t9` into `overlap[8]` and `overlap[9]`.
        //     Each `vst1q_f32` stores four floats to its cast pointer location.
        // Why:
        //     The output array receives the first half for synthesis and the overlap array receives
        //     the second half for the next granule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // store4(o, 0, q0); store4(o, 4, q1); store4(o, 10, q2); store4(o, 14, q3);
        // out[8] = o8; out[9] = o9;
        // store4(ov, 0, t0); store4(ov, 4, t1); store4(ov, 10, t2); store4(ov, 14, t3);
        // overlap[8] = t8; overlap[9] = t9;
        // ```
        vst1q_f32(o, q0);
        vst1q_f32(o.add(4), q1);
        vst1q_f32(o.add(10), q2);
        vst1q_f32(o.add(14), q3);
        out[8] = o8;
        out[9] = o9;
        vst1q_f32(ov, t0);
        vst1q_f32(ov.add(4), t1);
        vst1q_f32(ov.add(10), t2);
        vst1q_f32(ov.add(14), t3);
        overlap[8] = t8;
        overlap[9] = t9;
    }
}
