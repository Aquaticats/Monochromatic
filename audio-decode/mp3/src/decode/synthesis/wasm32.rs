//! What:
//!     The WebAssembly `simd128` twins of the synthesis filter bank's matrixing
//!     and window sums.
//!     A `simd128` register holds four 32-bit floats,
//!     so these functions are the
//!     four-lane counterparts of the NEON kernels and produce the same bits as the scalar arithmetic.
//! Why:
//!     A browser build enables WebAssembly's fixed-width SIMD as a compile-time feature,
//!     and decoding sound in a web player needs the same fast filter bank the native apps use;
//!     the feature cannot be checked at run time on WebAssembly,
//!     so the whole file is compiled in or left out by its target feature gate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in to Rust's std::arch::wasm32 module; JavaScript has no access to
//! // webassembly SIMD intrinsics without a WebAssembly module.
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
///     The frame layout constants:
///     `GRANULE_LINES` is 576 samples in a granule and `SUBBAND_LINES` is 18 passes per granule.
///     Their siblings are other integer types (`u32`,
///     `i32`);
///     array lengths need `usize` constants,
///     so these are that type.
/// Why:
///     The wasm matrixing and window functions index the 576-sample granule and its 18 passes by these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRANULE_LINES, SUBBAND_LINES } from "../../frame.ts";
/// ```
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};

/// What:
///     `half_dct_t` is the scalar module's transposed cosine table `ct[k][m] = cos(m * (2k + 1) * pi / 64)`;
///     each of its 16 rows holds the 32 output weights for one fold pair.
/// Why:
///     The wasm matrixing keeps four passes or four outputs in a vector and reads
///     contiguous groups of four cosine weights from this table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { halfDctT } from "./scalar.ts";
/// ```
use super::scalar::half_dct_t;

/// What:
///     `matrixing1_wasm` is the wasm `simd128` twin of `matrixing1_neon`:
///     it computes the 32 sums `G[m]` for one pass `v` into `g[m]` with the lane being output `m`,
///     four lanes taking `[plus, minus, plus, minus]` of fold pair `k` multiplied
///     by the four cosine weights of that group.
/// Why:
///     The four-pass kernel leaves the last two passes of an 18-pass granule,
///     so this one-pass kernel finishes them;
///     every `G[m]` sums its 16 terms in `k` order with separate multiply and add,
///     so the output is bit-identical to `matrixing_fast`.
///
/// # Safety
///     `simd128` is a compile-time feature here;
///     the code asserts `v < SUBBAND_LINES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixing1Wasm(time: Float32Array, v: number, g: Float32Array): void;
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn matrixing1_wasm(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [f32; 32],
) {
    /// What:
    ///     `use std::arch::wasm32::*;` brings the WebAssembly `simd128` intrinsics
    ///     and vector type `v128` into scope:
    ///     `f32x4_splat` fills four lanes with one value,
    ///     `f32x4` makes a four-lane vector from four floats,
    ///     `f32x4_add`/`f32x4_mul` add and multiply four lanes,
    ///     `v128_load`/`v128_store` move sixteen bytes.
    /// Why:
    ///     The star import names every intrinsic directly in the bodies;
    ///     these names exist only on wasm32 builds with this feature.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::wasm32 module.
    /// ```
    use std::arch::wasm32::*;
    // What:
    //     `assert!(v < SUBBAND_LINES)` checks the pass index is inside the 18
    //     passes.
    // Why:
    //     `time[(31 - k) * 18 + v]` must stay inside the 576 samples;
    //     the assertion panics early and proves the bound to the optimizer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(v < 18)) throw new Error("pass out of range");
    // ```
    assert!(v < SUBBAND_LINES);
    // What:
    //     `ct` borrows the transposed cosine table.
    // Why:
    //     Each output group `q` loads four contiguous weights from `ct[k]`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = halfDctT();
    // ```
    let ct = half_dct_t();
    // What:
    //     `acc` is eight four-lane accumulators covering the 32 outputs `G[m]`,
    //     all starting at positive zero.
    // Why:
    //     Eight vectors of four lanes hold the 32 outputs independently;
    //     starting at `+0.0` matches the scalar sum on signed zeros.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acc = Array.from({ length: 8 }, () => f32x4_splat(0));
    // ```
    let mut acc = [f32x4_splat(0.0); 8];
    // What:
    //     `k` walks the 16 fold pairs; for each, read `a` and `b` from the two
    //     mirror subbands at pass `v`,
    //     build `src = [a + b, a - b, a + b, a - b]`,
    //     and update all eight accumulators with their four cosine weights.
    // Why:
    //     Outputs in each group of four alternate even and odd,
    //     so the alternating `plus`/`minus` vector picks the fold source;
    //     separate `f32x4_mul` and `f32x4_add` keep the rounding identical to the
    //     scalar kernel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 16; k++) {
    //   const a = time[k * 18 + v], b = time[(31 - k) * 18 + v];
    //   const src = f32x4(a + b, a - b, a + b, a - b);
    //   for (let q = 0; q < 8; q++) acc[q] = f32x4_add(acc[q], f32x4_mul(load4(ct[k], q * 4), src));
    // }
    // ```
    for k in 0..16 {
        let (a, b) = (
            time[k * SUBBAND_LINES + v],
            time[(31 - k) * SUBBAND_LINES + v],
        );
        let src = f32x4(a + b, a - b, a + b, a - b);
        // What:
        //     `acc.iter_mut().enumerate()` walks the eight accumulators with group
        //     index `q`, loading `c` from `ct[k]` at `q * 4` and adding the
        //     lane-wise product with `src`.
        // Why:
        //     Each accumulator covers four outputs and one load supplies their four
        //     weights for this fold pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let q = 0; q < 8; q++) {
        //   const c = load4(ct[k], q * 4);
        //   acc[q] = f32x4_add(acc[q], f32x4_mul(c, src));
        // }
        // ```
        for (q, accq) in acc.iter_mut().enumerate() {
            // SAFETY: `ct[k]` is 32 floats and `q * 4 + 4 <= 32`.
            let c = unsafe { v128_load(ct[k].as_ptr().add(q * 4).cast()) };
            *accq = f32x4_add(*accq, f32x4_mul(c, src));
        }
    }
    // What:
    //     The final loop stores each of the eight accumulators to `g` at `q * 4`,
    //     writing all 32 sums.
    // Why:
    //     The outputs were kept in registers for the whole 16-pair sum;
    //     each four-float store initialises its part of `g`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let q = 0; q < 8; q++) store4(g, q * 4, acc[q]);
    // ```
    for (q, accq) in acc.iter().enumerate() {
        // SAFETY: `q * 4 + 4 <= 32`.
        unsafe { v128_store(g.as_mut_ptr().add(q * 4).cast(), *accq) };
    }
}

/// What:
///     `matrixing4_wasm` is the wasm `simd128` twin of `matrixing4_neon`:
///     it runs the cosine matrixing for four consecutive passes `v..v + 4` at once,
///     the pass being the vector lane,
///     and writes each pass's 32 sums `G[m]` into `g[pass][m]`.
///     The sixteen accumulators are named locals `e0..e7` and `o0..o7` (even `m` multiply the pair sums,
///     odd `m` the pair differences) rather than an array indexed in a loop,
///     because LLVM kept the array in linear memory and chose the source with a select;
///     each `G[m]` still sums its 16 terms in `k` order with separate `f32x4_mul` and `f32x4_add`,
///     so it is bit-identical to `matrixing_fast`.
/// Why:
///     Four passes per vector matches the NEON kernel's speed and makes the two
///     architectures share one driver in `batched_passes`;
///     naming the accumulators is what makes wasm keep them in registers.
///
/// # Safety
///     `simd128` is a compile-time feature here;
///     the code asserts `v + 4 <= SUBBAND_LINES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixing4Wasm(time: Float32Array, v: number, g: Float32Array[]): void;
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn matrixing4_wasm(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [[f32; 32]; 4],
) {
    /// What:
    ///     `use std::arch::wasm32::*;` brings the wasm SIMD intrinsics into scope again,
    ///     this time also `f32x4_sub` and `i32x4_shuffle` for the transposition at the end.
    /// Why:
    ///     The kernel's body is four-lane loads,
    ///     arithmetic and lane shuffles.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::wasm32 module.
    /// ```
    use std::arch::wasm32::*;
    // What:
    //     `assert!(v + 4 <= SUBBAND_LINES)` checks the four-pass group fits inside
    //     the 18-pass granule.
    // Why:
    //     The loads read four consecutive passes of a subband, ending at index 575
    //     only when `v <= 14`;
    //     the assertion panics early and proves the bound to the optimizer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(v + 4 <= 18)) throw new Error("pass group out of range");
    // ```
    assert!(v + 4 <= SUBBAND_LINES);
    // What:
    //     `ct` borrows the transposed cosine table.
    // Why:
    //     Each fold pair `k` needs the 16 weights of one half of the outputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = halfDctT();
    // ```
    let ct = half_dct_t();
    // What:
    //     `half` runs 0 and 1, selecting the first and second 16 outputs `m`.
    // Why:
    //     Sixteen named accumulators are the register budget;
    //     the 32 outputs run as two halves of 16.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let half = 0; half < 2; half++) { ... }
    // ```
    for half in 0..2 {
        // What:
        //     `z` is four positive zeros, the starting value of all 16
        //     accumulators.
        // Why:
        //     Starting at `+0.0` matches the scalar sum on signed zeros.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const z = f32x4_splat(0.0);
        // ```
        let z = f32x4_splat(0.0);
        // What:
        //     `e0..e7` are the eight even-output accumulators and `o0..o7` the eight
        //     odd-output ones, each holding four passes.
        // Why:
        //     Even outputs multiply the fold pair's sum and odd outputs its
        //     difference;
        //     keeping them as named locals instead of an array keeps LLVM from
        //     spilling them to linear memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let [e0, e1, e2, e3, e4, e5, e6, e7] = [z, z, z, z, z, z, z, z];
        // let [o0, o1, o2, o3, o4, o5, o6, o7] = [z, z, z, z, z, z, z, z];
        // ```
        let (mut e0, mut e1, mut e2, mut e3, mut e4, mut e5, mut e6, mut e7) =
            (z, z, z, z, z, z, z, z);
        let (mut o0, mut o1, mut o2, mut o3, mut o4, mut o5, mut o6, mut o7) =
            (z, z, z, z, z, z, z, z);
        // What:
        //     `k` walks the 16 fold pairs; for each, load the four-pass samples of
        //     subbands `k` and `31 - k`, form `plus` and `minus`, and update the 16
        //     named accumulators with the 16 cosine weights `r[0..16]`.
        // Why:
        //     The loads are four contiguous floats per subband;
        //     `r` is the half of the cosine row for this `half`, and each `e`/`o`
        //     accumulator adds one multiply per fold pair with separate multiply and
        //     add.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 16; k++) {
        //   const a = load4(time, k * 18 + v), b = load4(time, (31 - k) * 18 + v);
        //   const plus = f32x4_add(a, b), minus = f32x4_sub(a, b);
        //   const r = ct[k].subarray(half * 16, half * 16 + 16);
        //   e0 = add(e0, mul(plus, splat(r[0]))); o0 = add(o0, mul(minus, splat(r[1]))); // ... through e7/o7
        // }
        // ```
        for k in 0..16 {
            // SAFETY: `k * 18 + v + 4 <= 31 * 18 + 18 = 576` by the assert above.
            let (a, b) = unsafe {
                (
                    v128_load(time.as_ptr().add(k * SUBBAND_LINES + v).cast()),
                    v128_load(time.as_ptr().add((31 - k) * SUBBAND_LINES + v).cast()),
                )
            };
            // What:
            //     `plus` and `minus` are the vector sums and differences of the two
            //     mirror subbands across the four passes.
            // Why:
            //     Even outputs multiply `plus` and odd outputs `minus`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const plus = f32x4_add(a, b), minus = f32x4_sub(a, b);
            // ```
            let (plus, minus) = (f32x4_add(a, b), f32x4_sub(a, b));
            // What:
            //     `r` is the 16-float slice of `ct[k]` for this half (`0..16` or
            //     `16..32`).
            // Why:
            //     `first_chunk::<16>` turns the slice into a fixed-length reference
            //     so each `r[i]` below is known in bounds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const r = ct[k].subarray(half * 16, half * 16 + 16);
            // ```
            let r = ct[k][half * 16..].first_chunk::<16>().expect("half of 32");
            // What:
            //     Each pair of updates multiplies `plus` by an even weight and
            //     `minus` by the next odd weight and adds the result into `e` and `o`
            //     accumulators.
            // Why:
            //     This is the scalar `G[m]` sum unrolled over the 16 outputs of this
            //     half with the pass as the vector lane;
            //     separate `f32x4_mul` and `f32x4_add` keep the bits identical.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // e0 = add(e0, mul(plus, splat(r[0]))); o0 = add(o0, mul(minus, splat(r[1])));
            // // ... repeated for e1/o1 .. e7/o7 with r[2..15]
            // ```
            e0 = f32x4_add(e0, f32x4_mul(plus, f32x4_splat(r[0])));
            o0 = f32x4_add(o0, f32x4_mul(minus, f32x4_splat(r[1])));
            e1 = f32x4_add(e1, f32x4_mul(plus, f32x4_splat(r[2])));
            o1 = f32x4_add(o1, f32x4_mul(minus, f32x4_splat(r[3])));
            e2 = f32x4_add(e2, f32x4_mul(plus, f32x4_splat(r[4])));
            o2 = f32x4_add(o2, f32x4_mul(minus, f32x4_splat(r[5])));
            e3 = f32x4_add(e3, f32x4_mul(plus, f32x4_splat(r[6])));
            o3 = f32x4_add(o3, f32x4_mul(minus, f32x4_splat(r[7])));
            e4 = f32x4_add(e4, f32x4_mul(plus, f32x4_splat(r[8])));
            o4 = f32x4_add(o4, f32x4_mul(minus, f32x4_splat(r[9])));
            e5 = f32x4_add(e5, f32x4_mul(plus, f32x4_splat(r[10])));
            o5 = f32x4_add(o5, f32x4_mul(minus, f32x4_splat(r[11])));
            e6 = f32x4_add(e6, f32x4_mul(plus, f32x4_splat(r[12])));
            o6 = f32x4_add(o6, f32x4_mul(minus, f32x4_splat(r[13])));
            e7 = f32x4_add(e7, f32x4_mul(plus, f32x4_splat(r[14])));
            o7 = f32x4_add(o7, f32x4_mul(minus, f32x4_splat(r[15])));
        }
        // What:
        //     `acc` gathers the 16 named accumulators in output order `0..15` of
        //     this half (even then odd alternating).
        // Why:
        //     The transposition loop below indexes them in groups of four.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const acc = [e0, o0, e1, o1, e2, o2, e3, o3, e4, o4, e5, o5, e6, o6, e7, o7];
        // ```
        let acc = [
            e0, o0, e1, o1, e2, o2, e3, o3, e4, o4, e5, o5, e6, o6, e7, o7,
        ];
        // What:
        //     For each of the four groups `q` of four outputs, transpose the four
        //     pass-lane vectors into four pass rows with six `i32x4_shuffle`
        //     operations and store each row into `g[pass][m..m + 4]`.
        // Why:
        //     The accumulators hold four passes for four `m`;
        //     the caller wants pass-major rows of 32 sums;
        //     the shuffle chain performs that 4-by-4 transpose in registers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let q = 0; q < 4; q++) {
        //   const [a, b, c, d] = acc.slice(q * 4, q * 4 + 4);
        //   const t0 = shuffle(a, b, 0, 4, 1, 5), t1 = shuffle(a, b, 2, 6, 3, 7);
        //   const t2 = shuffle(c, d, 0, 4, 1, 5), t3 = shuffle(c, d, 2, 6, 3, 7);
        //   const rows = [shuffle(t0, t2, 0, 1, 4, 5), shuffle(t0, t2, 2, 3, 6, 7),
        //                 shuffle(t1, t3, 0, 1, 4, 5), shuffle(t1, t3, 2, 3, 6, 7)];
        //   for (let pass = 0; pass < 4; pass++) store4(g[pass], half * 16 + q * 4, rows[pass]);
        // }
        // ```
        for q in 0..4 {
            // What:
            //     `a`, `b`, `c`, `d` are the four accumulators of this output group,
            //     each holding four passes for one output `m`.
            // Why:
            //     The transposition needs the four vectors side by side.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [a, b, c, d] = [acc[q * 4], acc[q * 4 + 1], acc[q * 4 + 2], acc[q * 4 + 3]];
            // ```
            let [a, b, c, d] = [acc[q * 4], acc[q * 4 + 1], acc[q * 4 + 2], acc[q * 4 + 3]];
            // What:
            //     `t0`, `t1` are pairwise interleaves of `a` with `b`, and `t2`, `t3`
            //     of `c` with `d` (low halves and high halves).
            // Why:
            //     The first stage of the 4-by-4 transpose pairs the outputs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const t0 = shuffle(a, b, [0, 4, 1, 5]), t1 = shuffle(a, b, [2, 6, 3, 7]);
            // const t2 = shuffle(c, d, [0, 4, 1, 5]), t3 = shuffle(c, d, [2, 6, 3, 7]);
            // ```
            let (t0, t1) = (
                i32x4_shuffle::<0, 4, 1, 5>(a, b),
                i32x4_shuffle::<2, 6, 3, 7>(a, b),
            );
            let (t2, t3) = (
                i32x4_shuffle::<0, 4, 1, 5>(c, d),
                i32x4_shuffle::<2, 6, 3, 7>(c, d),
            );
            // What:
            //     `rows[pass]` holds the four sums of one pass after the second
            //     transpose stage, for passes 0 to 3.
            // Why:
            //     These four vectors are what each pass's four consecutive `G[m]`
            //     values should be.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rows = [shuffle(t0, t2, [0, 1, 4, 5]), shuffle(t0, t2, [2, 3, 6, 7]),
            //               shuffle(t1, t3, [0, 1, 4, 5]), shuffle(t1, t3, [2, 3, 6, 7])];
            // ```
            let rows = [
                i32x4_shuffle::<0, 1, 4, 5>(t0, t2),
                i32x4_shuffle::<2, 3, 6, 7>(t0, t2),
                i32x4_shuffle::<0, 1, 4, 5>(t1, t3),
                i32x4_shuffle::<2, 3, 6, 7>(t1, t3),
            ];
            // What:
            //     For each pass, store its four outputs into `g[pass]` at
            //     `m = half * 16 + q * 4`.
            // Why:
            //     This writes the pass-major layout the windowing reads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let pass = 0; pass < 4; pass++) store4(g[pass], half * 16 + q * 4, rows[pass]);
            // ```
            for (row, r) in g.iter_mut().zip(rows) {
                // SAFETY: `half * 16 + q * 4 + 4 <= 32`.
                unsafe { v128_store(row.as_mut_ptr().add(half * 16 + q * 4).cast(), r) };
            }
        }
    }
}

/// What:
///     `expand_g_wasm` is the wasm `simd128` twin of `expand_g_neon`:
///     it maps the 32 sums `G` onto the 64 history values `V` by the same signs,
///     reversals and positive zero in `V[16]`,
///     with four-lane vector stores.
/// Why:
///     The windowing reads the slot back as vectors,
///     and a vector load cannot be forwarded from separate scalar stores;
///     the result is bit-identical to `expand_g` because negation flips only the
///     sign bit and the zero is written as `+0.0`.
///
/// # Safety
///     `simd128` is a compile-time feature here;
///     all accesses stay inside the fixed 32- and 64-float arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expandGWasm(g: Float32Array, slot: Float32Array): void;
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn expand_g_wasm(
    g: &[f32; 32],
    slot: &mut [f32; 64],
) {
    /// What:
    ///     `use std::arch::wasm32::*;` brings the wasm loads,
    ///     stores,
    ///     negation and shuffle intrinsics into scope.
    /// Why:
    ///     This function is pure register shuffling between the two arrays.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::wasm32 module.
    /// ```
    use std::arch::wasm32::*;
    // What:
    //     The `unsafe` block fills `slot` in two phases:
    //     first copies `g[16..32]` into `slot[0..16]` and negated copies of
    //     `g[0..16]` into `slot[48..64]` in four-float groups,
    //     then fills `slot[16..48]` with eight reversed negated runs,
    //     patching the first lane to `+0.0` for `V[16]`.
    // Why:
    //     This is the scalar `expand_g` map grouped into `simd128` stores;
    //     every offset is a four-float run inside `g` (32) or `slot` (64).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let t = 0; t < 4; t++) {
    //   store4(slot, t * 4, load4(g, 16 + t * 4));
    //   store4(slot, 48 + t * 4, neg4(load4(g, t * 4)));
    // }
    // // reversed negated middle (below)
    // ```
    // SAFETY: every offset below is a four-float run inside `g` (32) or `slot` (64).
    unsafe {
        let (gp, sp) = (g.as_ptr(), slot.as_mut_ptr());
        for t in 0..4 {
            v128_store(sp.add(t * 4).cast(), v128_load(gp.add(16 + t * 4).cast()));
            v128_store(
                sp.add(48 + t * 4).cast(),
                f32x4_neg(v128_load(gp.add(t * 4).cast())),
            );
        }
        // What:
        //     `before` is the previous reversed group of four `g` values, starting
        //     as four positive zeros.
        // Why:
        //     Each reversed run crosses a group boundary and needs the last lane of
        //     the previous group.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let before = f32x4_splat(0.0);
        // ```
        let mut before = f32x4_splat(0.0);
        // What:
        //     `t` walks the eight four-lane groups filling `slot[16..48]`:
        //     `x` loads four values at `28 - 4 * t`,
        //     `now` reverses their lanes,
        //     `v` combines `before`'s top lane with `now`'s first three lanes and
        //     negates them,
        //     `t == 0` patches lane 0 to `+0.0` for `V[16]`,
        //     and the store writes the group.
        // Why:
        //     Every middle value of `V` is a negated reversed `G` entry;
        //     the first lane must be a positive zero bit pattern.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let t = 0; t < 8; t++) {
        //   const now = shuffle(load4(g, 28 - 4 * t), reversed);
        //   let v = neg4(shiftInTop(before, now));
        //   if (t === 0) v[0] = 0.0;
        //   store4(slot, 16 + 4 * t, v);
        //   before = now;
        // }
        // ```
        for t in 0..8 {
            let x = v128_load(gp.add(28 - 4 * t).cast());
            let now = i32x4_shuffle::<3, 2, 1, 0>(x, x);
            let mut v = f32x4_neg(i32x4_shuffle::<3, 4, 5, 6>(before, now));
            if t == 0 {
                v = f32x4_replace_lane::<0>(v, 0.0);
            }
            v128_store(sp.add(16 + 4 * t).cast(), v);
            before = now;
        }
    }
}

/// What:
///     `window_wasm` is the wasm `simd128` twin of `window_neon`:
///     it computes one block of 32 windowed outputs with four outputs per lane,
///     eight accumulators,
///     and the same tap order (i ascending,
///     the `a` product
///     before the `b` product) with separate multiply and add.
/// Why:
///     The window sum is the busiest loop of decoding,
///     and the wasm twin produces bit-identical results to the scalar oracle.
///
/// # Safety
///     `simd128` is a compile-time feature here;
///     the ring head is masked inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowWasm(fifo: Float32Array, d: Float32Array, start: number, out: Float32Array): void;
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn window_wasm(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    /// What:
    ///     `use std::arch::wasm32::*;` brings the wasm loads,
    ///     arithmetic and stores into scope for the one-channel window.
    /// Why:
    ///     The body is an inner loop of four-lane loads and multiply-adds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::wasm32 module.
    /// ```
    use std::arch::wasm32::*;
    // What:
    //     `head` masks `start` to a multiple of 64.
    // Why:
    //     Callers pass a multiple of 64, and masking makes the span bounds hold for
    //     any argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = start & ~63;
    // ```
    let head = start & !63;
    // What:
    //     `acc` is eight four-lane accumulators covering the 32 outputs, all
    //     starting at positive zero.
    // Why:
    //     Each output keeps its own lane and running sum, matching the scalar
    //     start at `+0.0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acc = Array.from({ length: 8 }, () => f32x4_splat(0));
    // ```
    let mut acc = [f32x4_splat(0.0); 8];
    // What:
    //     `i` walks the 8 tap pairs (16 window taps) feeding the 32 outputs.
    // Why:
    //     Each `i` fixes the two circular history offsets and the two window rows.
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
        //     the narrow mask for `a` is valid because the first offset is
        //     64-aligned, while `b` adds 96 (32 mod 64) and needs the full mask.
        // Why:
        //     Both 32-float spans stay inside the 1,024-float history, and narrowing
        //     `b`'s mask would clear a signal-carrying bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = (head + i * 128) & 0x3c0;
        // const b = (head + i * 128 + 96) & 1023;
        // ```
        let a = (head + i * 128) & 0x3C0;
        let b = (head + i * 128 + 96) & 1023;
        // What:
        //     `acc.iter_mut().enumerate()` walks the eight accumulators with index
        //     `v` (outputs `4v..4v + 4`).
        // Why:
        //     Each accumulator loads its own four history and window floats and adds
        //     the two products for this tap pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let v = 0; v < 8; v++) { ... }
        // ```
        for (v, accv) in acc.iter_mut().enumerate() {
            // What:
            //     The `unsafe` block loads four floats `fa` from `fifo[a + v * 4]`
            //     and `da` from `d[i * 64 + v * 4]`, adds their product to `accv`,
            //     then loads `fb` and `db` from the `b` offsets and adds that product.
            // Why:
            //     The `a` term comes before the `b` term and multiply and add stay
            //     separate, so each output rounds exactly as the scalar loop does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // acc[v] = add4(acc[v], mul4(load4(fifo, a + v * 4), load4(d, i * 64 + v * 4)));
            // acc[v] = add4(acc[v], mul4(load4(fifo, b + v * 4), load4(d, i * 64 + 32 + v * 4)));
            // ```
            // SAFETY: as in `window_neon`: `a <= 960`, `b <= 992`, `d` offsets end by 512.
            unsafe {
                let fa = v128_load(fifo.as_ptr().add(a + v * 4).cast());
                let da = v128_load(d.as_ptr().add(i * 64 + v * 4).cast());
                *accv = f32x4_add(*accv, f32x4_mul(fa, da));
                let fb = v128_load(fifo.as_ptr().add(b + v * 4).cast());
                let db = v128_load(d.as_ptr().add(i * 64 + 32 + v * 4).cast());
                *accv = f32x4_add(*accv, f32x4_mul(fb, db));
            }
        }
    }
    // What:
    //     The final loop stores the eight accumulators to `out` at `v * 4`,
    //     writing all 32 samples.
    // Why:
    //     The sums stayed in registers; four-float stores initialise the
    //     uninitialised output block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < 8; v++) store4(out, v * 4, acc[v]);
    // ```
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` holds 32 f32 slots; `v * 4 + 4 <= 32` for `v < 8`.
        unsafe { v128_store(out.as_mut_ptr().cast::<f32>().add(v * 4).cast(), *accv) };
    }
}

/// What:
///     `window2_wasm` is the two-channel wasm `simd128` window:
///     it computes both channels' 32 outputs and writes them interleaved
///     (`out[2 * j + ch]`).
///     Each output sums the same products in the same order as `window_wasm`;
///     the window rows are loaded once for both channels and the interleaving uses two shuffles per four outputs.
/// Why:
///     A stereo granule windows both channels together,
///     sharing the window loads
///     and writing the interleaved pairs the decoder's PCM format wants.
///
/// # Safety
///     `simd128` is a compile-time feature here;
///     the ring head is masked inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function window2Wasm(f0: Float32Array, f1: Float32Array, d: Float32Array, start: number, out: Float32Array): void;
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn window2_wasm(
    f0: &[f32; 1024],
    f1: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 64],
) {
    /// What:
    ///     `use std::arch::wasm32::*;` brings the wasm intrinsics into scope for the
    ///     two-channel window and its interleaving shuffles.
    /// Why:
    ///     The function loads both channels and shuffles the two vectors together.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::wasm32 module.
    /// ```
    use std::arch::wasm32::*;
    // What:
    //     `head` masks `start` to a multiple of 64, making the bounds local.
    // Why:
    //     Same bound argument as `window_wasm`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = start & ~63;
    // ```
    let head = start & !63;
    // What:
    //     `half` runs 0 and 1, selecting outputs 0..16 and 16..32 of the block.
    // Why:
    //     Each half needs eight accumulators (four per channel) to hold its 16
    //     outputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let half = 0; half < 2; half++) { ... }
    // ```
    for half in 0..2 {
        // What:
        //     `z` is four positive zeros and `l`, `r` are four accumulator vectors
        //     for the left and right channels of this half, all starting at `z`.
        // Why:
        //     Starting at `+0.0` matches the scalar sum on signed zeros.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const z = f32x4_splat(0.0), l = [z, z, z, z], r = [z, z, z, z];
        // ```
        let z = f32x4_splat(0.0);
        let (mut l, mut r) = ([z; 4], [z; 4]);
        // What:
        //     `i` walks the 8 tap pairs; for each, both channels' four output groups
        //     add their `a` and `b` products.
        // Why:
        //     The window rows are shared between the channels and each channel's
        //     additions stay in the scalar order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 8; i++) {
        //   const a = (head + i * 128) & 0x3c0, b = (head + i * 128 + 96) & 1023;
        //   for (let q = 0; q < 4; q++) {
        //     const v = half * 16 + q * 4;
        //     const da = load4(d, i * 64 + v), db = load4(d, i * 64 + 32 + v);
        //     l[q] = add4(l[q], mul4(load4(f0, a + v), da));
        //     r[q] = add4(r[q], mul4(load4(f1, a + v), da));
        //     l[q] = add4(l[q], mul4(load4(f0, b + v), db));
        //     r[q] = add4(r[q], mul4(load4(f1, b + v), db));
        //   }
        // }
        // ```
        for i in 0..8 {
            // What:
            //     `a` and `b` are this tap pair's circular history offsets with the
            //     same mask asymmetry as `window_wasm`.
            // Why:
            //     They keep both four-float spans inside the 1,024-float histories.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const a = (head + i * 128) & 0x3c0;
            // const b = (head + i * 128 + 96) & 1023;
            // ```
            let a = (head + i * 128) & 0x3C0;
            let b = (head + i * 128 + 96) & 1023;
            // What:
            //     For each of the four output groups `q` in this half, add the `a`
            //     product and then the `b` product for both channels.
            // Why:
            //     Each window load is reused by left and right, and the accumulation
            //     order matches the scalar loop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let q = 0; q < 4; q++) { ... }
            // ```
            for q in 0..4 {
                let v = half * 16 + q * 4;
                // What:
                //     The `unsafe` block loads four window weights `da`/`db`, four
                //     history values per channel at `a + v` and four at `b + v`,
                //     and updates `l[q]` and `r[q]` with separate multiply and add.
                // Why:
                //     This is the scalar window formula for both channels with shared
                //     window loads.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const da = load4(d, i * 64 + v), db = load4(d, i * 64 + 32 + v);
                // l[q] = add4(l[q], mul4(load4(f0, a + v), da));
                // r[q] = add4(r[q], mul4(load4(f1, a + v), da));
                // l[q] = add4(l[q], mul4(load4(f0, b + v), db));
                // r[q] = add4(r[q], mul4(load4(f1, b + v), db));
                // ```
                // SAFETY: as in `window_wasm`: `a <= 960` and `b <= 992` with
                // `v + 4 <= 32`, and the `d` offsets end by 512.
                unsafe {
                    let da = v128_load(d.as_ptr().add(i * 64 + v).cast());
                    let db = v128_load(d.as_ptr().add(i * 64 + 32 + v).cast());
                    let la = v128_load(f0.as_ptr().add(a + v).cast());
                    let ra = v128_load(f1.as_ptr().add(a + v).cast());
                    l[q] = f32x4_add(l[q], f32x4_mul(la, da));
                    r[q] = f32x4_add(r[q], f32x4_mul(ra, da));
                    let lb = v128_load(f0.as_ptr().add(b + v).cast());
                    let rb = v128_load(f1.as_ptr().add(b + v).cast());
                    l[q] = f32x4_add(l[q], f32x4_mul(lb, db));
                    r[q] = f32x4_add(r[q], f32x4_mul(rb, db));
                }
            }
        }
        // What:
        //     Store each output group `q` interleaved: two four-lane shuffles mix
        //     `l[q]` and `r[q]` into `[l0, r0, l1, r1, l2, r2, l3, r3]` and write
        //     the eight floats at `out[2 * (half * 16 + q * 4)]`.
        // Why:
        //     The stereo decoder's PCM pairs left and right samples;
        //     two stores per group write all eight interleaved values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let q = 0; q < 4; q++) {
        //   const at = 2 * (half * 16 + q * 4), o = out.subarray(at, at + 8);
        //   store4(o, 0, shuffle(l[q], r[q], [0, 4, 1, 5]));
        //   store4(o, 4, shuffle(l[q], r[q], [2, 6, 3, 7]));
        // }
        // ```
        for q in 0..4 {
            let at = 2 * (half * 16 + q * 4);
            // SAFETY: `at + 8 <= 64`.
            unsafe {
                let o = out.as_mut_ptr().cast::<f32>().add(at);
                v128_store(o.cast(), i32x4_shuffle::<0, 4, 1, 5>(l[q], r[q]));
                v128_store(o.add(4).cast(), i32x4_shuffle::<2, 6, 3, 7>(l[q], r[q]));
            }
        }
    }
}
