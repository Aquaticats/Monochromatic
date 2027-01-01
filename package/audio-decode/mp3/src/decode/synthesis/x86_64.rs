//! What:
//!     The x86-64 AVX twins of the synthesis filter bank's matrixing and window sums.
//!     AVX registers hold eight 32-bit floats,
//!     so each function here does eight outputs at once with the processor's vector instructions.
//! Why:
//!     Most desktop and server machines run x86-64 with AVX,
//!     and the window sum alone is the busiest part of decoding;
//!     every function is a twin of a scalar oracle (or of `matrixing_fast`) with
//!     the same products and the same addition order and no fused multiply-add,
//!     which keeps its bits identical to the scalar code the tests check against.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in to Rust's std::arch::x86_64 module; no Node module exposes AVX
//! // intrinsics to ordinary TypeScript.
//! ```

/// What:
///     `MaybeUninit` is Rust's wrapper for storage with room for an `f32` that may not hold a value yet.
///     Its siblings `f32` (always initialised) and `Option<f32>` (a value or
///     nothing) differ in that writing through `MaybeUninit` does not drop an old
///     value and the compiler trusts the writer to fill every slot.
/// Why:
///     The window kernels write 32 or 64 output samples straight into the decoder's output buffer,
///     which was never zeroed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing to import: a Float32Array always holds numbers.
/// ```
use std::mem::MaybeUninit;

/// What:
///     `SYNTH_D` is the standard's 512 window weights `D[]` from ISO/IEC 11172-3 Table 3-B.3 as an owned `[f32; 512]`.
///     Its sibling is a `&[f32]` slice (borrowed) or `f64` weights (more precision);
///     the decoder only reads them,
///     so a static array in `synth_window.rs` is what every kernel shares.
/// Why:
///     The two-channel AVX granule passes these weights to its window kernel for both channels at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SYNTH_D } from "../synth_window.ts";
/// ```
use crate::decode::synth_window::SYNTH_D;

/// What:
///     The frame layout constants:
///     `GRANULE_LINES` is 576 samples in a granule,
///     `SUBBAND_LINES` is 18 passes per granule,
///     and `SUBBANDS` is 32 frequency bands.
///     Their siblings are other integer types (`u32`,
///     `i32`);
///     array lengths need `usize` constants,
///     so these are that type.
/// Why:
///     The AVX granule entry takes arrays of these compile-time sizes;
///     naming them keeps the loop bounds and the function signatures in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRANULE_LINES, SUBBAND_LINES, SUBBANDS } from "../../frame.ts";
/// ```
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
    SUBBANDS,
};

/// What:
///     `polyphase_impl` is the parent module's one-channel synthesis body;
///     the AVX entry compiles that same body with AVX enabled so the AVX kernels beside it inline.
/// Why:
///     Keeping one body means the ordinary scalar path and the AVX path cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { polyphaseImpl } from "../synthesis.ts";
/// ```
use super::polyphase_impl;

/// What:
///     `half_dct_t` is the scalar module's transposed cosine table `ct[k][m] = cos(m * (2k + 1) * pi / 64)`;
///     for a fixed pair `k`,
///     the 32 output weights for `m` are 32 contiguous floats,
///     exactly four AVX loads.
/// Why:
///     The AVX matrixing keeps `m` as the lane and accumulates over `k`,
///     so it reads one contiguous row of this table per fold pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { halfDctT } from "./scalar.ts";
/// ```
use super::scalar::half_dct_t;

/// What:
///     `matrixing_avx` is the AVX twin of `matrixing_fast`:
///     it turns one pass's 32 band values into 64 history values with 8 of the
///     32 sums `G[m]` in each of four accumulator registers.
/// Why:
///     One pass of the filterbank runs the cosine matrixing,
///     and eight lanes per instruction is what keeps real-time decoding cheap;
///     `m` is the lane,
///     so every output `G[m]` still adds its 16 terms in the
///     original `k` order with separate multiply and add (no FMA),
///     making the result bit-identical to `matrixing_fast`
///     (pinned by `matrixing_simd_matches_scalar`).
///
/// # Safety
///     The caller must have verified AVX is available (for example through
///     `isa::simd_available`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixingAvx(s: Float32Array, dst: Float32Array): void { /* 4 x 8 lanes */ }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
pub(super) unsafe fn matrixing_avx(
    s: &[f32; SUBBANDS],
    dst: &mut [f32; 64],
) {
    /// What:
    ///     `use std::arch::x86_64::*;` brings the x86-64 intrinsic functions and vector register types (`__m256`,
    ///     `__m128`) into scope:
    ///     `_mm256_setzero_ps` makes eight zero floats,
    ///     `_mm256_set1_ps` copies one float into all eight lanes,
    ///     `_mm256_blend_ps` picks lanes from two registers,
    ///     `_mm256_mul_ps` and `_mm256_add_ps` multiply and add eight lanes,
    ///     and `_mm256_storeu_ps` writes eight floats.
    /// Why:
    ///     The star import lists every intrinsic by its own name in the body without one `use` per name;
    ///     these names exist only on x86-64,
    ///     which this module is gated on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::x86_64 module.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     `ct` borrows the transposed cosine table `ct[k][m]`.
    // Why:
    //     Each fold pair `k` reads one 32-float row, which is four 8-lane loads
    //     across the four accumulator groups.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = halfDctT();
    // ```
    let ct = half_dct_t();
    // What:
    //     `plus` and `minus` fold each mirror band pair:
    //     `plus[k] = s[k] + s[31 - k]` for the even sums `G[m]`,
    //     `minus[k] = s[k] - s[31 - k]` for the odd ones.
    // Why:
    //     The cosine symmetry relates bands `k` and `31 - k` by a sign that depends
    //     on whether `m` is even or odd;
    //     folding them once halves every dot product from 32 products to 16.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plus = new Float32Array(16), minus = new Float32Array(16);
    // for (let k = 0; k < 16; k++) {
    //   plus[k] = s[k] + s[31 - k];
    //   minus[k] = s[k] - s[31 - k];
    // }
    // ```
    let mut plus = [0f32; 16];
    let mut minus = [0f32; 16];
    // What:
    //     `k` walks the 16 fold pairs; for each, fill `plus[k]` and `minus[k]`.
    // Why:
    //     Both arrays are built in one pass over the input bands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 16; k++) {
    //   plus[k] = s[k] + s[31 - k];
    //   minus[k] = s[k] - s[31 - k];
    // }
    // ```
    for k in 0..16 {
        // What:
        //     `plus[k]` is the pair sum and `minus[k]` the pair difference.
        // Why:
        //     Even outputs multiply the sum and odd outputs the difference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // plus[k] = s[k] + s[31 - k];
        // minus[k] = s[k] - s[31 - k];
        // ```
        plus[k] = s[k] + s[31 - k];
        minus[k] = s[k] - s[31 - k];
    }
    // What:
    //     `acc` is four AVX accumulators, each holding eight `G[m]` values
    //     (`acc[v]` holds `G[8v..8v + 8]`), all starting at positive zero.
    // Why:
    //     Starting at `+0.0` (not `-0.0`) makes a sum of negative-zero products
    //     come out `+0.0` as the scalar accumulator does;
    //     the `#[allow(unused_unsafe)]` admits the register-constant call kept
    //     inside an `unsafe` block for the crate's minimum Rust version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acc = [zero8(), zero8(), zero8(), zero8()];
    // ```
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { _mm256_setzero_ps() }; 4];
    // What:
    //     Outer loop over the 16 fold pairs `k`; each iteration reads one row
    //     `ct[k]` and contributes it to all 32 outputs.
    // Why:
    //     Accumulating `k` outer keeps every output's 16 terms in the original
    //     order while the 32 outputs stay independent in their lanes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 16; k++) { ... }
    // ```
    for k in 0..16 {
        // What:
        //     The `unsafe { ... }` block permits the intrinsic calls whose bounds
        //     and ISA this function's contract guarantees;
        //     inside it, `src` broadcasts `plus[k]` to the eight lanes and blends
        //     in `minus[k]` on the odd lanes (`0xAA` is alternating bits
        //     `10101010`).
        // Why:
        //     Lane `m` must take the sum-folded value when `m` is even and the
        //     difference when odd;
        //     every group of eight starts at a multiple of eight, which is even, so
        //     one blend mask works for all four groups.
        //     The inner loop over `acc` loads eight cosines and does one multiply
        //     and one add per accumulator, never a fused multiply-add.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const src = blend(set1(plus[k]), set1(minus[k]), 0xaa);
        // for (let v = 0; v < 4; v++) {
        //   const c = load8(ct[k], v * 8);
        //   acc[v] = add(acc[v], mul(c, src));
        // }
        // ```
        // SAFETY: `ct[k]` is `[f32; 32]` (`half_dct_t`); `v * 8 + 8 <= 32` for `v < 4`.
        unsafe {
            // Lane m takes plus[k] when m is even, minus[k] when odd. Each group
            // of 8 starts at a multiple of 8, hence always even, so one mask does.
            let src = _mm256_blend_ps(_mm256_set1_ps(plus[k]), _mm256_set1_ps(minus[k]), 0xAA);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = _mm256_loadu_ps(ct[k].as_ptr().add(v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(c, src));
            }
        }
    }
    // What:
    //     Call `expand_g_avx(&acc, dst)` to turn the 32 sums into the 64 history
    //     values.
    // Why:
    //     The expansion is pure sign and index movement done in registers, shared
    //     with the two-channel matrixing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expandGAvx(acc, dst);
    // ```
    // SAFETY: AVX per this fn's contract.
    unsafe { expand_g_avx(&acc, dst) };
}

/// What:
///     `reverse_avx_lanes` reverses the eight lanes of one AVX register:
///     lane 0 becomes lane 7 and so on.
///     It reverses inside each 128-bit half with one instruction and swaps the halves with the next.
/// Why:
///     `expand_g_avx` maps the 32 sums `G` to the 64 history values by walking them backwards with a minus sign;
///     this helper does the lane reversal in two register operations.
///
/// # Safety
///     AVX must be available.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reverseAvxLanes(x: Vec8): Vec8 { return [x[7], x[6], x[5], x[4], x[3], x[2], x[1], x[0]]; }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
#[inline]
unsafe fn reverse_avx_lanes(x: std::arch::x86_64::__m256) -> std::arch::x86_64::__m256 {
    /// What:
    ///     `use std::arch::x86_64::*;` brings the same intrinsics into scope in this small helper.
    /// Why:
    ///     It calls `_mm256_permute_ps` (shuffle four lanes within each half) and
    ///     `_mm256_permute2f128_ps` (swap the two 128-bit halves).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::x86_64 module.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     The `unsafe` block performs the two register shuffles and returns the
    //     reversed register; `0x1B` reverses four lanes inside a half and `0x01`
    //     swaps halves.
    // Why:
    //     Nothing is loaded or stored, so the only promise needed is the AVX
    //     instruction set named by the signature.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = permute4(x, [3, 2, 1, 0]);
    // return permuteHalves(r, [r.hi, r.lo]);
    // ```
    // SAFETY: AVX per this fn's contract; both intrinsics are register-only.
    #[allow(unused_unsafe)]
    // Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    unsafe {
        let r = _mm256_permute_ps(x, 0x1B);
        return _mm256_permute2f128_ps(r, r, 0x01);
    }
}

/// What:
///     `shift_avx_up_one_lane(x, p)` moves the eight lanes of `x` up one position and puts `p`'s top lane into lane 0:
///     `[p7, x0, x1, x2, x3, x4, x5, x6]`.
/// Why:
///     `expand_g_avx` fills the reversed negated runs by shifting each register
///     one lane and feeding the next register's top lane in;
///     three cheap shuffles and a blend do that without memory traffic.
///
/// # Safety
///     AVX must be available.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shiftAvxUpOneLane(x: Vec8, p: Vec8): Vec8 { return [p[7], x[0], x[1], x[2], x[3], x[4], x[5], x[6]]; }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
#[inline]
unsafe fn shift_avx_up_one_lane(
    x: std::arch::x86_64::__m256,
    p: std::arch::x86_64::__m256,
) -> std::arch::x86_64::__m256 {
    /// What:
    ///     `use std::arch::x86_64::*;` brings the shuffle and blend intrinsics into scope.
    /// Why:
    ///     The helper uses `_mm256_permute2f128_ps`,
    ///     `_mm256_permute_ps` and `_mm256_blend_ps` only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::x86_64 module.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     The `unsafe` block computes `[p7, x0..x6]` in four register steps:
    //     `t` puts `p`'s high half before `x`'s low half,
    //     the two `permute_ps` shuffle rotate each half by one lane,
    //     and the blend picks the top lane of `p` into lane 0.
    // Why:
    //     All four operations are register-only;
    //     the AVX feature is this function's contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t = [p.hi, x.lo];
    // const rx = rotateEachHalfRight(x);
    // const rt = rotateEachHalfRight(t);
    // return blend(rx, rt, lanes 0 and 4);
    // ```
    // SAFETY: AVX per this fn's contract; all three intrinsics are register-only.
    #[allow(unused_unsafe)]
    // Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    unsafe {
        let t = _mm256_permute2f128_ps(x, p, 0x03);
        let rx = _mm256_permute_ps(x, 0x93);
        let rt = _mm256_permute_ps(t, 0x93);
        return _mm256_blend_ps(rx, rt, 0x11);
    }
}

/// What:
///     `expand_g_avx` is the AVX twin of `expand_g`:
///     it maps the 32 sums `G[m]` (four AVX accumulators of eight lanes each)
///     onto the 64 history values `V` by reversal,
///     one-lane shifts and sign flips,
///     storing eight full vectors.
///     Every output is one `G[m]`,
///     its negation (an XOR of the sign bit,
///     which is exactly what `f32` negation does),
///     or the `+0.0` of `V[16]`.
/// Why:
///     The scalar map stored `V` one float at a time and the next readers loaded it eight at a time,
///     which the core cannot forward from eight separate stores;
///     measured as a ceiling probe this was about 25% of the whole decode.
///     It is pinned bit for bit by `expand_g_avx_matches_scalar`.
///
/// # Safety
///     The caller must have verified AVX is available.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expandGAvx(acc: Vec8[], dst: Float32Array): void { /* 8 vector stores */ }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
pub(super) unsafe fn expand_g_avx(
    acc: &[std::arch::x86_64::__m256; 4],
    dst: &mut [f32; 64],
) {
    /// What:
    ///     `use std::arch::x86_64::*;` brings the AVX register operations into scope again,
    ///     this time for the sign flip,
    ///     stores and shifts.
    /// Why:
    ///     The function writes eight vectors and reads only registers and pointers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::x86_64 module.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     The `unsafe` block moves register data into the 64 output slots:
    //     `sign` is eight copies of `-0.0` for sign-bit XORs,
    //     `zero` is eight copies of `+0.0` for `V[16]`,
    //     `n[v]` is `-reverse(G[8v..8v + 8])`,
    //     and the eight stores write `V[0..8]`, `V[8..16]`, `V[16..24]`, ...,
    //     `V[56..64]` with the signs and shifts the scalar `expand_g` produces.
    // Why:
    //     Pure register movement and eight aligned-size stores cover all 64 output
    //     values;
    //     `dst` is a fixed `[f32; 64]` so every store offset is known in bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sign = set1(-0.0), zero = zero8();
    // const n = [xor(reverse8(acc[0]), sign), ..., xor(reverse8(acc[3]), sign)];
    // store8(dst, 0, acc[2]); store8(dst, 8, acc[3]);
    // store8(dst, 16, shift1(n[3], zero)); ... store8(dst, 56, xor(acc[1], sign));
    // ```
    // SAFETY: register-only operations; AVX per this fn's contract. The stores
    // write `dst[8t..8t + 8]` for `t < 8`, inside the `[f32; 64]`.
    unsafe {
        let sign = _mm256_set1_ps(-0.0);
        let zero = _mm256_setzero_ps();
        // What:
        //     `n` holds the four reversed and sign-flipped groups of eight sums:
        //     `n[v] = -reverse(G[8v..8v + 8])`.
        // Why:
        //     `V[17..]` walks the sums backwards with a minus sign;
        //     preparing the reversed negated groups once lets the four stores that
        //     need them shift lanes instead of repeating the reversal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const n = [0, 1, 2, 3].map(v => xor(reverse8(acc[v]), sign));
        // ```
        // N[v] = -reverse(G[8v..8v + 8]).
        let n: [__m256; 4] = [
            _mm256_xor_ps(reverse_avx_lanes(acc[0]), sign),
            _mm256_xor_ps(reverse_avx_lanes(acc[1]), sign),
            _mm256_xor_ps(reverse_avx_lanes(acc[2]), sign),
            _mm256_xor_ps(reverse_avx_lanes(acc[3]), sign),
        ];
        // What:
        //     `d` is a raw pointer to the first output float so the stores can use
        //     constant offsets.
        // Why:
        //     The eight stores write successive 8-float runs at `d`, `d + 8`, ...,
        //     `d + 56`; a pointer avoids borrow-slicing overhead in each store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = dst; // index 0, then d.add(8), ...
        // ```
        let d = dst.as_mut_ptr();
        // What:
        //     The eight stores fill `V` in four runs:
        //     `V[0..16] = G[16..32]` (two plain stores),
        //     `V[16..48]` from the shifted negated `n` groups,
        //     and `V[48..64] = -G[0..16]` (two sign-flip stores).
        // Why:
        //     These are the exact formula of `expand_g` with no arithmetic beyond
        //     sign XORs and lane shifts;
        //     each store writes eight output floats inside the 64-element array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // store8(d, 0, acc[2]); store8(d, 8, acc[3]);
        // store8(d, 16, shift1(n[3], zero));
        // store8(d, 24, shift1(n[2], n[3]));
        // store8(d, 32, shift1(n[1], n[2]));
        // store8(d, 40, shift1(n[0], n[1]));
        // store8(d, 48, xor(acc[0], sign)); store8(d, 56, xor(acc[1], sign));
        // ```
        _mm256_storeu_ps(d, acc[2]); // V[0..8]   = G[16..24]
        _mm256_storeu_ps(d.add(8), acc[3]); // V[8..16]  = G[24..32]
        _mm256_storeu_ps(d.add(16), shift_avx_up_one_lane(n[3], zero)); // [+0, -G31 .. -G25]
        _mm256_storeu_ps(d.add(24), shift_avx_up_one_lane(n[2], n[3])); // [-G24 .. -G17]
        _mm256_storeu_ps(d.add(32), shift_avx_up_one_lane(n[1], n[2])); // [-G16 .. -G9]
        _mm256_storeu_ps(d.add(40), shift_avx_up_one_lane(n[0], n[1])); // [-G8 .. -G1]
        _mm256_storeu_ps(d.add(48), _mm256_xor_ps(acc[0], sign)); // -G[0..8]
        _mm256_storeu_ps(d.add(56), _mm256_xor_ps(acc[1], sign)); // -G[8..16]
    }
}

/// What:
///     `window_avx` is the AVX twin of `window_scalar`:
///     it computes 32 output samples from the 1,024-value history `fifo`,
///     the 512 window weights `d`
///     and the ring head `start`,
///     eight outputs per AVX lane.
///     Each output `j` stays in its lane and sums its 16 taps in the original order (i ascending,
///     the `a` term before the `b` term) with separate multiply and add,
///     so it is bit-identical to the scalar oracle rather than merely close (pinned by `window_simd_matches_scalar`).
/// Why:
///     The compiler did not auto-vectorize the scalar loop (an assembly count
///     showed 0 packed operations against 1,698 scalar ones),
///     and this window sum is the busiest loop of decoding;
///     doing eight outputs per instruction makes it fast while keeping the bits the tests rely on.
///
/// # Safety
///     The caller must have verified AVX is available.
///     All memory bounds are established inside (fixed-size arrays, and `head`
///     is masked to a multiple of 64).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowAvx(fifo: Float32Array, d: Float32Array, start: number, out: Float32Array): void;
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
pub(super) unsafe fn window_avx(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    /// What:
    ///     `use std::arch::x86_64::*;` brings the AVX loads,
    ///     multiply-add and stores into scope again.
    /// Why:
    ///     This function's inner loop is all AVX loads and two-operand multiply and add.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::x86_64 module.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     `head` masks `start` down to a multiple of 64.
    // Why:
    //     Callers always pass a multiple of 64;
    //     masking here makes the bounds argument hold for any argument, so the
    //     kernel's soundness is local to this function (one `and`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = start & ~63;
    // ```
    let head = start & !63;
    // What:
    //     `acc` is four AVX accumulators, one per group of eight outputs, all
    //     starting at positive zero.
    // Why:
    //     Each output keeps its own lane and its own running sum;
    //     starting at `+0.0` matches the scalar `out.fill(0.0)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acc = [zero8(), zero8(), zero8(), zero8()];
    // ```
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { _mm256_setzero_ps() }; 4];
    // What:
    //     `i` walks the 8 tap pairs (16 window taps) that feed all 32 outputs.
    // Why:
    //     Each pass of the window formula is one `i`;
    //     the history slice `fa`/`fb` and window rows `da`/`db` are fixed per `i`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 8; i++) { ... }
    // ```
    for i in 0..8 {
        // What:
        //     `a = (head + i * 128) & 0x3C0` (960) and
        //     `b = (head + i * 128 + 96) & 1023` are the two circular history
        //     offsets for this tap pair;
        //     the narrower `a` mask is valid because `head + i * 128` is 64-aligned,
        //     while `b` adds 96 (32 mod 64) and needs the full 1023 mask.
        // Why:
        //     These masks keep both 32-float spans inside the 1,024-float history
        //     and prove to the compiler that `a <= 960` and `b <= 992`;
        //     a refuted change that narrowed `b`'s mask too destroyed signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = (head + i * 128) & 0x3c0;
        // const b = (head + i * 128 + 96) & 1023;
        // ```
        let a = (head + i * 128) & 0x3C0; // 960
        let b = (head + i * 128 + 96) & 1023;
        // What:
        //     `acc.iter_mut().enumerate()` walks the four accumulators with their
        //     group index `v` (outputs `8v..8v + 8`).
        // Why:
        //     Every group loads its own eight history and window floats and adds its
        //     two products for this tap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let v = 0; v < 4; v++) { ... }
        // ```
        for (v, accv) in acc.iter_mut().enumerate() {
            // What:
            //     The `unsafe` block loads and multiplies eight floats at a time:
            //     `fa` from the history at `a + v * 8` and `da` from the window at
            //     `i * 64 + v * 8` are multiplied and added to `accv`,
            //     then `fb` and `db` from `b + v * 8` and
            //     `i * 64 + 32 + v * 8` do the same.
            // Why:
            //     Separate `_mm256_mul_ps` and `_mm256_add_ps` round twice as the
            //     scalar does (an FMA would round once and change the bits);
            //     the `a` product comes before the `b` product to preserve the order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // acc[v] = add(acc[v], mul(load8(fifo, a + v * 8), load8(d, i * 64 + v * 8)));
            // acc[v] = add(acc[v], mul(load8(fifo, b + v * 8), load8(d, i * 64 + 32 + v * 8)));
            // ```
            // SAFETY: `head` is masked to a multiple of 64 above, so `a <= 960` and `b` is 32 mod 64 with `b <= 992`: both 32-float spans (`+ v * 8 + 8 <= + 32`) end inside `fifo` (1024). `d` offsets reach `7 * 64 + 32 + 24 + 8 = 512`, its length.
            unsafe {
                let fa = _mm256_loadu_ps(fifo.as_ptr().add(a + v * 8));
                let da = _mm256_loadu_ps(d.as_ptr().add(i * 64 + v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(fa, da));
                let fb = _mm256_loadu_ps(fifo.as_ptr().add(b + v * 8));
                let db = _mm256_loadu_ps(d.as_ptr().add(i * 64 + 32 + v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(fb, db));
            }
        }
    }
    // What:
    //     The final loop stores the four accumulators to `out` at offsets
    //     `v * 8`, writing all 32 samples.
    // Why:
    //     The outputs were kept in registers for the whole 16-tap sum;
    //     one eight-float store per group initialises the uninitialised block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < 4; v++) store8(out, v * 8, acc[v]);
    // ```
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` holds 32 f32 slots; `v * 8 + 8 <= 32` for `v < 4`.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr().cast::<f32>().add(v * 8), *accv) };
    }
}

/// What:
///     `polyphase_avx` is the AVX entry for one channel's whole granule:
///     it calls `polyphase_impl` with `simd = true` inside this function's
///     AVX target feature so the AVX kernel calls do not cross a call boundary per pass.
/// Why:
///     `polyphase_impl` is one `#[target_feature]` boundary per granule,
///     so its AVX matrixing and window calls inline instead of being called 36 times.
///
/// # Safety
///     AVX must be available.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphaseAvx(time: Float32Array, fifo: Float32Array, head: number, out: Float32Array): void {
///   polyphaseImpl(time, fifo, head, out, true);
/// }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
pub(super) unsafe fn polyphase_avx(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    head: usize,
    out: &mut [MaybeUninit<f32>; GRANULE_LINES],
) {
    // What:
    //     Call the shared synthesis body with the vector kernels enabled.
    // Why:
    //     Compiling that body under this function's AVX target feature lets the
    //     calls inside inline and use AVX everywhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // polyphaseImpl(time, fifo, head, out, true);
    // ```
    polyphase_impl(time, fifo, head, out, true);
}

/// What:
///     `polyphase_stereo_avx` runs the synthesis filter bank for both channels
///     of a stereo granule and writes interleaved PCM into `out[2 * n + ch]`.
///     Each pass gathers both channels' 32 band values,
///     mixes both into their history rings with `matrixing2_avx`,
///     and windows both channels together with `window2_avx`.
/// Why:
///     Running the channels side by side in one AVX kernel keeps eight
///     independent accumulators live per channel (instead of four),
///     loads the shared cosine and window rows once for both,
///     and interleaves with two shuffles per eight samples;
///     per channel the samples are exactly `polyphase`'s,
///     pinned by `polyphase_stereo_matches_two_mono_passes`.
///
/// # Safety
///     AVX must be available.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphaseStereoAvx(time: [Float32Array, Float32Array], fifo: [Float32Array, Float32Array], head: number, out: Float32Array): void;
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
pub(super) unsafe fn polyphase_stereo_avx(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    mut head: usize,
    out: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES],
) {
    // What:
    //     Split the two history references into left `f0` and right `f1`, both
    //     mutable.
    // Why:
    //     Both rings advance together; separate names let the loop borrow each
    //     independently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [f0, f1] = fifo;
    // ```
    let [f0, f1] = fifo;
    // What:
    //     `d` borrows the shared 512 window weights.
    // Why:
    //     Both channels use the same window rows, loaded once for both inside
    //     `window2_avx`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const d = SYNTH_D;
    // ```
    let d = &SYNTH_D;
    // What:
    //     `v` walks the 18 passes of the granule; for each, gather both channels'
    //     32 band values, advance `head` by 64, matrix both channels into their
    //     new slots, and window both into the interleaved output block `o`.
    // Why:
    //     This is the circular-history loop of `polyphase_impl` doubled to both
    //     channels;
    //     the head advances once per pass for both rings so they stay aligned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < 18; v++) {
    //   const s0 = gather(time[0], v), s1 = gather(time[1], v);
    //   head = (head + 1024 - 64) & 0x3c0;
    //   const d0 = f0.subarray(head, head + 64), d1 = f1.subarray(head, head + 64);
    //   matrixing2Avx(s0, s1, d0, d1);
    //   const o = out.subarray(v * 64, v * 64 + 64);
    //   window2Avx(f0, f1, d, head, o);
    // }
    // ```
    // See `polyphase_impl` (D2): circular FIFO, both channels advance together.
    for v in 0..SUBBAND_LINES {
        // What:
        //     `s0` and `s1` are this pass's 32 band values for the left and right
        //     channels.
        // Why:
        //     The matrixing takes one 32-value column per channel;
        //     the gather loop below fills them from the subband-major `time`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s0 = new Float32Array(32), s1 = new Float32Array(32);
        // ```
        let mut s0 = [0f32; SUBBANDS];
        let mut s1 = [0f32; SUBBANDS];
        // What:
        //     For each band `k`, copy both channels' sample at pass `v`.
        // Why:
        //     The decoder delivers subband-major arrays;
        //     this transpose gives the 32-band column both matrixing kernels expect.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 32; k++) {
        //   s0[k] = time[0][k * 18 + v];
        //   s1[k] = time[1][k * 18 + v];
        // }
        // ```
        for k in 0..SUBBANDS {
            s0[k] = time[0][k * SUBBAND_LINES + v];
            s1[k] = time[1][k * SUBBAND_LINES + v];
        }
        // What:
        //     Move the ring head back 64 positions (a multiple of 64) for both
        //     channels.
        // Why:
        //     One subtraction advances both circular histories 64 values, the same
        //     head arithmetic as `polyphase_impl`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // head = (head + 1024 - 64) & 0x3c0;
        // ```
        head = (head + 1024 - 64) & 0x3C0;
        // What:
        //     `d0` and `d1` borrow the new 64-value slots at `head` in each
        //     channel's history as exact-length arrays.
        // Why:
        //     `matrixing2_avx` writes both channels' 64 history values into these
        //     slots;
        //     `try_into` turns each slice into `&mut [f32; 64]` and `expect` names
        //     the alignment invariant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d0 = f0.subarray(head, head + 64), d1 = f1.subarray(head, head + 64);
        // ```
        let d0: &mut [f32; 64] = (&mut f0[head..head + 64])
            .try_into()
            .expect("64-aligned slot");
        let d1: &mut [f32; 64] = (&mut f1[head..head + 64])
            .try_into()
            .expect("64-aligned slot");
        // What:
        //     Matrix both channels' 32 band values into their 64-value history
        //     slots in one AVX pass.
        // Why:
        //     The dual kernel loads each cosine row once for both channels while
        //     keeping each channel's accumulation order identical to the mono one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // matrixing2Avx(s0, s1, d0, d1);
        // ```
        // SAFETY: AVX per this fn's contract.
        unsafe { matrixing2_avx(&s0, &s1, d0, d1) };
        // What:
        //     `o` borrows the 64-slot interleaved output block for this pass
        //     (32 left/right pairs) from the uninitialised `out`.
        // Why:
        //     `window2_avx` fills all 64 slots in interleaved order;
        //     a fixed-size reference removes bounds checks and lets it store full
        //     vectors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const o = out.subarray(v * 64, v * 64 + 64);
        // ```
        let o: &mut [MaybeUninit<f32>; 64] = out[v * 64..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 2 x 32");
        // What:
        //     Window both channels into `o` with the shared window rows.
        // Why:
        //     The two-channel window kernel produces the same sums as two mono
        //     passes and writes them interleaved in one step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // window2Avx(f0, f1, d, head, o);
        // ```
        // SAFETY: AVX per this fn's contract; `head` is a multiple of 64.
        unsafe { window2_avx(f0, f1, d, head, o) };
    }
}

/// What:
///     `matrixing2_avx` runs `matrixing_avx` for two channels in one pass:
///     the lane-wise sums have the same `k` order and separate multiply and add as the single-channel kernel,
///     with the cosine rows loaded once and used for both channels.
/// Why:
///     A stereo granule can share the cosine loads between its two channels;
///     each channel's output is bit-identical to running the monophonic kernel.
///
/// # Safety
///     The caller must have verified AVX is available.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixing2Avx(s0: Float32Array, s1: Float32Array, d0: Float32Array, d1: Float32Array): void;
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn matrixing2_avx(
    s0: &[f32; SUBBANDS],
    s1: &[f32; SUBBANDS],
    d0: &mut [f32; 64],
    d1: &mut [f32; 64],
) {
    /// What:
    ///     `use std::arch::x86_64::*;` brings the AVX intrinsics into scope for this two-channel matrixing.
    /// Why:
    ///     It uses the same zero,
    ///     broadcast,
    ///     blend,
    ///     load,
    ///     multiply and add intrinsics as `matrixing_avx`,
    ///     twice per row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::x86_64 module.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     `ct` borrows the transposed cosine table.
    // Why:
    //     Both channels read the same 32 weights for each fold pair `k`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = halfDctT();
    // ```
    let ct = half_dct_t();
    // What:
    //     `p0`, `m0` are the left channel's 16 pair sums and differences and
    //     `p1`, `m1` the right channel's.
    // Why:
    //     All four folded arrays are filled in one loop so the two channels share
    //     the same input loads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [p0, m0, p1, m1] = [new Float32Array(16), new Float32Array(16), new Float32Array(16), new Float32Array(16)];
    // ```
    let (mut p0, mut m0, mut p1, mut m1) = ([0f32; 16], [0f32; 16], [0f32; 16], [0f32; 16]);
    // What:
    //     For each fold pair `k`, fill both channels' sum and difference.
    // Why:
    //     The fold halves each channel's dot product from 32 terms to 16.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 16; k++) {
    //   p0[k] = s0[k] + s0[31 - k]; m0[k] = s0[k] - s0[31 - k];
    //   p1[k] = s1[k] + s1[31 - k]; m1[k] = s1[k] - s1[31 - k];
    // }
    // ```
    for k in 0..16 {
        p0[k] = s0[k] + s0[31 - k];
        m0[k] = s0[k] - s0[31 - k];
        p1[k] = s1[k] + s1[31 - k];
        m1[k] = s1[k] - s1[31 - k];
    }
    // What:
    //     `a0` and `a1` are four AVX accumulators for the left and four for the
    //     right channel, each holding eight sums `G[m]`, all at positive zero.
    // Why:
    //     Starting at `+0.0` matches the scalar accumulation on signed zeros;
    //     the allow mirrors `matrixing_avx` for the crate's minimum Rust version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const a0 = [zero8(), zero8(), zero8(), zero8()], a1 = [zero8(), zero8(), zero8(), zero8()];
    // ```
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let (mut a0, mut a1) = unsafe { ([_mm256_setzero_ps(); 4], [_mm256_setzero_ps(); 4]) };
    // What:
    //     Outer loop over the 16 fold pairs `k`, applying one cosine row to both
    //     channels' accumulators.
    // Why:
    //     Loading the cosine vector once and multiplying it by two channel inputs
    //     halves the cosine memory traffic compared with two mono passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 16; k++) { ... }
    // ```
    for k in 0..16 {
        // What:
        //     Inside the `unsafe` block, `x0` and `x1` blend each channel's fold
        //     sum and difference into the even and odd lanes,
        //     then each of the four accumulator groups loads the same cosine
        //     vector `c` and adds one multiply for each channel.
        // Why:
        //     Even/odd lane selection is the same `0xAA` mask as the single-channel
        //     kernel;
        //     the cosine row is loaded once per group and reused for both channels,
        //     with separate multiply and add to keep the bits identical.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const x0 = blend(set1(p0[k]), set1(m0[k]), 0xaa);
        // const x1 = blend(set1(p1[k]), set1(m1[k]), 0xaa);
        // for (let v = 0; v < 4; v++) {
        //   const c = load8(ct[k], v * 8);
        //   a0[v] = add(a0[v], mul(c, x0));
        //   a1[v] = add(a1[v], mul(c, x1));
        // }
        // ```
        // SAFETY: `ct[k]` is `[f32; 32]` (`half_dct_t`); `v * 8 + 8 <= 32` for `v < 4`.
        unsafe {
            // Even lanes take the sum-folded input, odd lanes the difference.
            let x0 = _mm256_blend_ps(_mm256_set1_ps(p0[k]), _mm256_set1_ps(m0[k]), 0xAA);
            let x1 = _mm256_blend_ps(_mm256_set1_ps(p1[k]), _mm256_set1_ps(m1[k]), 0xAA);
            for v in 0..4 {
                let c = _mm256_loadu_ps(ct[k].as_ptr().add(v * 8));
                a0[v] = _mm256_add_ps(a0[v], _mm256_mul_ps(c, x0));
                a1[v] = _mm256_add_ps(a1[v], _mm256_mul_ps(c, x1));
            }
        }
    }
    // What:
    //     Expand each channel's accumulated sums into its 64-value history slot.
    // Why:
    //     The expansion is the same register movement for both channels, writing
    //     into `d0` and `d1`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expandGAvx(a0, d0);
    // expandGAvx(a1, d1);
    // ```
    // SAFETY: AVX per this fn's contract.
    unsafe {
        expand_g_avx(&a0, d0);
        expand_g_avx(&a1, d1);
    }
}

/// What:
///     `window2_avx` is the two-channel AVX window sum:
///     for each channel it produces the same 32 samples as `window_avx`
///     (i ascending,
///     the `a` product before the `b` product,
///     separate multiply and add),
///     loads each window row once for both channels,
///     and writes the result interleaved as left/right pairs.
/// Why:
///     The stereo decoder wants interleaved output;
///     sharing the window loads cuts the window memory traffic in half and two
///     register shuffles per eight samples produce the interleaving.
///
/// # Safety
///     The caller must have verified AVX is available.
///     Bounds are local, as in `window_avx`: `start` is masked to a multiple of
///     64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function window2Avx(f0: Float32Array, f1: Float32Array, d: Float32Array, start: number, out: Float32Array): void;
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn window2_avx(
    f0: &[f32; 1024],
    f1: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 64],
) {
    /// What:
    ///     `use std::arch::x86_64::*;` brings the AVX loads,
    ///     unpack and shuffle intrinsics into scope for this two-channel window.
    /// Why:
    ///     The function does two channels' loads per tap and then interleaves the two result registers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::x86_64 module.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     `head` masks `start` to a multiple of 64 as in `window_avx`.
    // Why:
    //     The mask makes the span bounds independent of the caller's promise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = start & ~63;
    // ```
    let head = start & !63;
    // What:
    //     `a0` and `a1` are four accumulators each: eight left outputs and eight
    //     right outputs per group, all starting at positive zero.
    // Why:
    //     Eight channels' worth of independent accumulators per step keeps the
    //     add chains independent and matches the scalar start at `+0.0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const a0 = [zero8(), zero8(), zero8(), zero8()], a1 = [zero8(), zero8(), zero8(), zero8()];
    // ```
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let (mut a0, mut a1) = unsafe { ([_mm256_setzero_ps(); 4], [_mm256_setzero_ps(); 4]) };
    // What:
    //     `i` walks the 8 tap pairs, computing both channels' 16-tap sums into
    //     `a0` and `a1`.
    // Why:
    //     Each `i` gives one `a` pair of offsets and one `b` pair;
    //     the window rows `da`/`db` are loaded once and multiplied by both
    //     channels' history values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 8; i++) {
    //   const a = (head + i * 128) & 0x3c0, b = (head + i * 128 + 96) & 1023;
    //   for (let v = 0; v < 4; v++) {
    //     const da = load8(d, i * 64 + v * 8), db = load8(d, i * 64 + 32 + v * 8);
    //     a0[v] = add(a0[v], mul(load8(f0, a + v * 8), da));
    //     a1[v] = add(a1[v], mul(load8(f1, a + v * 8), da));
    //     a0[v] = add(a0[v], mul(load8(f0, b + v * 8), db));
    //     a1[v] = add(a1[v], mul(load8(f1, b + v * 8), db));
    //   }
    // }
    // ```
    for i in 0..8 {
        // What:
        //     `a` and `b` are the circular history offsets for this tap pair, with
        //     the same deliberate mask asymmetry as `window_avx`.
        // Why:
        //     They keep both 32-float history spans inside the 1,024 floats.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = (head + i * 128) & 0x3c0;
        // const b = (head + i * 128 + 96) & 1023;
        // ```
        let a = (head + i * 128) & 0x3C0;
        let b = (head + i * 128 + 96) & 1023;
        // What:
        //     For each of the four output groups `v`, load the two window rows
        //     `da`/`db` once and multiply them by both channels' history values.
        // Why:
        //     Sharing the window loads halves their traffic;
        //     each channel's two additions stay in the scalar order (i ascending,
        //     `a` before `b`) and use separate multiply and add.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let v = 0; v < 4; v++) { ... }
        // ```
        for v in 0..4 {
            // What:
            //     The `unsafe` block multiplies and adds eight lanes at a time:
            //     `da`/`db` come from the shared window table,
            //     `fa0`/`fa1` are left and right history values at `a`, and
            //     `fb0`/`fb1` at `b`.
            // Why:
            //     All four loads per channel group are 32-float spans inside their
            //     fixed arrays;
            //     the two `add` calls per channel preserve the exact scalar order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const da = load8(d, i * 64 + v * 8), db = load8(d, i * 64 + 32 + v * 8);
            // a0[v] = add(a0[v], mul(load8(f0, a + v * 8), da));
            // a1[v] = add(a1[v], mul(load8(f1, a + v * 8), da));
            // a0[v] = add(a0[v], mul(load8(f0, b + v * 8), db));
            // a1[v] = add(a1[v], mul(load8(f1, b + v * 8), db));
            // ```
            // SAFETY: as in `window_avx`: both 32-float spans end inside each FIFO (1024), and the `d` offsets reach at most 512, its length.
            unsafe {
                let da = _mm256_loadu_ps(d.as_ptr().add(i * 64 + v * 8));
                let db = _mm256_loadu_ps(d.as_ptr().add(i * 64 + 32 + v * 8));
                let fa0 = _mm256_loadu_ps(f0.as_ptr().add(a + v * 8));
                let fa1 = _mm256_loadu_ps(f1.as_ptr().add(a + v * 8));
                a0[v] = _mm256_add_ps(a0[v], _mm256_mul_ps(fa0, da));
                a1[v] = _mm256_add_ps(a1[v], _mm256_mul_ps(fa1, da));
                let fb0 = _mm256_loadu_ps(f0.as_ptr().add(b + v * 8));
                let fb1 = _mm256_loadu_ps(f1.as_ptr().add(b + v * 8));
                a0[v] = _mm256_add_ps(a0[v], _mm256_mul_ps(fb0, db));
                a1[v] = _mm256_add_ps(a1[v], _mm256_mul_ps(fb1, db));
            }
        }
    }
    // What:
    //     For each group `v`, interleave the left and right eight-sample vectors
    //     into sixteen output floats: `[l0, r0, l1, r1, ..., l7, r7]`.
    // Why:
    //     The decoder's stereo PCM is interleaved;
    //     `unpacklo`/`unpackhi` pair the low and high halves and the two
    //     `permute2f128` stores put the pairs in order with two full stores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < 4; v++) {
    //   const lo = unpackLo(a0[v], a1[v]), hi = unpackHi(a0[v], a1[v]);
    //   store8(out, v * 16, lo.lo + hi.lo);
    //   store8(out, v * 16 + 8, lo.hi + hi.hi);
    // }
    // ```
    for v in 0..4 {
        // Interleave L/R: [l0 r0 l1 r1 .. l7 r7] for this lane group of eight.
        // SAFETY: `out` holds 64 f32 slots; `v * 16 + 16 <= 64` for `v < 4`.
        unsafe {
            let lo = _mm256_unpacklo_ps(a0[v], a1[v]);
            let hi = _mm256_unpackhi_ps(a0[v], a1[v]);
            // What:
            //     `o` is the pointer to this group's 16 interleaved output slots.
            // Why:
            //     Two stores write the 16 floats: the low halves first, then the
            //     high halves, giving `[l0,r0,...,l7,r7]` in output order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const o = out.subarray(v * 16, v * 16 + 16);
            // ```
            let o = out.as_mut_ptr().cast::<f32>().add(v * 16);
            _mm256_storeu_ps(o, _mm256_permute2f128_ps(lo, hi, 0x20));
            _mm256_storeu_ps(o.add(8), _mm256_permute2f128_ps(lo, hi, 0x31));
        }
    }
}
