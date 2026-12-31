//! What:
//!     The fast forward MDCT and the fast IMDCT,
//!     built on one radix-2 complex FFT.
//!     The MDCT takes a block of `N` time samples and answers `N/2` spectral coefficients;
//!     the IMDCT does the reverse,
//!     producing `N` time samples from `N/2` coefficients.
//! Why:
//!     A direct MDCT or IMDCT multiplies every output by every input,
//!     which at the AAC long block (`N = 2048`) is `2048 * 1024 = 2,097,152` multiply-adds per transform.
//!     The factorization here needs one complex FFT of only `M = N/4 = 512` points,
//!     about five times fewer operations per point (`5 * 512 * log2(512) = 23,040` butterflies).
//!     The direct formulas in `dsp` stay as the oracles the tests compare these fast paths against.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function mdctFast(x: number[]): number[] { /* fold, pre-rotate, M-point FFT, post-rotate */ }
//! export function imdctFast(spec: number[]): number[] { /* pre-rotate, M-point FFT, unfold */ }
//! ```

/// Import the direct inverse MDCT oracle.
/// What:
///     `imdct` is the direct O(N^2) inverse transform kept in the `dsp` module as the oracle.
/// Why:
///     Blocks shorter than eight samples take the direct formula instead of the FFT factorisation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { imdct } from './dsp.ts';
/// ```
use super::imdct;
/// Import the direct forward MDCT oracle.
/// What:
///     `super` names the `dsp` module that declares this file;
///     `mdct` is the direct O(N^2) forward transform kept there as the correctness oracle.
/// Why:
///     Blocks shorter than four samples take the direct formula instead of the FFT factorisation.
///     The sibling `imdct` is the direct inverse transform imported below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mdct } from './dsp.ts';
/// ```
use super::mdct;

/// What:
///     `PI` is the circle constant `3.14159...`,
///     the ratio of a circle's circumference to its diameter.
///     Its siblings are `TAU` (`2*PI`,
///     one full turn) and `FRAC_PI_2` (`PI/2`).
/// Why:
///     The twiddle tables of the FFT and the pre- and post-rotations all take angles in radians,
///     and the constants module supplies `PI` without a re-declaration.
/// Gotcha:
///     The standard's formulas mix a half turn with a full turn,
///     so a stray factor of two here changes the frequencies that every coefficient stands for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Math.PI.
/// ```
use std::f64::consts::PI;
/// What:
///     `OnceLock<T>` is a cell that holds one value and builds it on the first call.
///     Its siblings `Mutex<T>` and `RwLock<T>` add locking for changing values;
///     `OnceLock` only ever lets the value be written once.
/// Why:
///     The twiddle tables of the two AAC block sizes are computed once per process,
///     and every later transform reads the same tables without trig calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a module-level `let cache: T | undefined` filled on first use.
/// ```
use std::sync::OnceLock;

/// What:
///     `mdct_fold` reads one folded time-domain sample `mm` of a block `x` of `N = 2L` samples.
///     The fold adds or subtracts two mirrored halves of the block,
///     leaving `L` values for the DCT-IV.
///     The numbers are held as `f64`,
///     a 64-bit floating point number;
///     its sibling `f32` holds about seven decimal digits instead of sixteen.
///     `x` is a borrowed slice `&[f32]`:
///     the caller keeps ownership and this function only reads it.
///     The siblings of `mm`,
///     `l2` and `l32` are `u32`,
///     `i32` and `u64`;
///     they are `usize` because they are used directly as slice indices.
/// Why:
///     The fast MDCT and the mixed-radix MDCT fold their input the same way;
///     a named function lets both callers share it without a closure,
///     which the repository linter forbids.
///     `f64` is kept here because folding adds values from two halves of a 16-bit-scale block,
///     and the wider mantissa lets the cancellation match the direct oracle.
///     `usize` is chosen over `u64` because indexing a slice and comparing lengths need this platform width.
/// Gotcha:
///     The two branches of the `if` are not symmetric:
///     the first negates both sums while the second negates only the second term.
///     That asymmetry is what cancels the time-domain aliasing of adjacent blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mdctFold(x: number[], l2: number, l32: number, mm: number): number {
///   if (mm < l2) return -x[l32 - 1 - mm] - x[mm + l32];
///   return x[mm - l2] - x[l32 - 1 - mm];
/// }
/// ```
#[inline(always)]
pub(super) fn mdct_fold(
    x: &[f32],
    l2: usize,
    l32: usize,
    mm: usize,
) -> f64 {
    // What:
    //     `if mm < l2` branches on which half of the folded block `mm` lies in.
    // Why:
    //     The two halves read different mirror pairs of the `N` input samples.
    if mm < l2 {
        // What:
        //     `-f64::from(x[l32 - 1 - mm]) - f64::from(x[mm + l32])` adds the two mirrored
        //     input samples (each widened from `f32` to `f64` by `f64::from`) and negates the result.
        // Why:
        //     The first `L/2` folded values are the negated sum of the last quarter and its mirror.
        //     `f64::from` is an explicit widening conversion; `as f64` would look the same but
        //     `f64::from` states that every `f32` widens without loss.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return -x[l32 - 1 - mm] - x[mm + l32];
        // ```
        return -f64::from(x[l32 - 1 - mm]) - f64::from(x[mm + l32]);
    } else {
        // What:
        //     The second folded half subtracts the mirrored sample from the first sample.
        // Why:
        //     The second `L/2` values are the difference of the first half and its mirror,
        //     which is the pair the DCT-IV expects before its pre-rotation.
        return f64::from(x[mm - l2]) - f64::from(x[l32 - 1 - mm]);
    }
}

/// What:
///     `fft` is an in-place radix-2 Cooley-Tukey FFT over `f64` complex numbers.
///     It takes the real parts in `re` and the imaginary parts in `im`,
///     applies the bit-reversal permutation listed in `swaps`,
///     and multiplies by the twiddle tables `tw_c` (cosine) and `tw_s` (sine),
///     which are flattened over the stages.
///     Its result is the forward transform `sum_j x[j] * exp(-2*pi*i*j*k/N)`.
///     `re` and `im` are mutable borrows `&mut [f64]`:
///     the caller keeps ownership while the function reads and overwrites the elements.
///     `swaps` is a borrowed slice of index pairs `(u32, u32)`;
///     `u32` is an unsigned 32-bit integer,
///     with siblings `usize`,
///     `i32` and `u64`,
///     chosen because a transform here has at most a few thousand points.
/// Why:
///     One `N`-point FFT is the shared engine behind both the MDCT's `M`-point complex transform
///     and the IMDCT's `M`-point complex transform.
///     The bit reversal arrives precomputed so the loop does no bit arithmetic per element,
///     and the first stage has no inner loop and no twiddle indexing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fft(re: number[], im: number[], twC: number[], twS: number[], swaps: [number, number][]): void {
///   for (const [i, j] of swaps) { swap(re, i, j); swap(im, i, j); }
///   // first radix-2 stage, then each later stage over split halves
/// }
/// ```
fn fft(
    re: &mut [f64],
    im: &mut [f64],
    tw_c: &[f64],
    tw_s: &[f64],
    swaps: &[(u32, u32)],
) {
    // What:
    //     `let n = re.len();` is the number of complex points to transform.
    //     `usize` is used for the loop bounds and slice lengths; `u32` would truncate on 64-bit.
    // Why:
    //     Every stage length and mid-point is derived from `n`.
    let n = re.len();
    // What:
    //     `let im_data = &mut im[..n];` re-borrows the imaginary slice to exactly `n` entries.
    //     `im` is a mutable borrow of the caller's buffer;
    //     the range `..n` cuts off any extra entries the caller passed, so the two slices match.
    // Why:
    //     The butterfly loop indexes `re` and `im_data` with the same indices,
    //     and matching lengths prove both accesses stay in bounds together.
    let im_data = &mut im[..n];
    // What:
    //     `for &(i, j) in swaps` walks the borrowed list of pairs.
    //     The pattern `&(i, j)` reads each pair by value out of the shared borrow.
    //     `re.swap(i as usize, j as usize)` trades the two elements at those discrete indices;
    //     `as usize` widens the stored `u32` to an index.
    // Why:
    //     Bit reversal puts each input sample where its output frequency expects it,
    //     and doing it as swaps touches only the pairs that actually change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [i, j] of swaps) { [re[i], re[j]] = [re[j], re[i]]; [im[i], im[j]] = [im[j], im[i]]; }
    // ```
    for &(i, j) in swaps {
        re.swap(i as usize, j as usize);
        im_data.swap(i as usize, j as usize);
    }
    // What:
    //     `if n < 2 { return; }` leaves a one-point transform unchanged.
    // Why:
    //     A single sample is already its own DFT, and the stage loop below would divide nothing.
    if n < 2 {
        return;
    }
    // What:
    //     The first stage (length 2) applies one twiddle to every pair in one loop.
    //     `let (tw_c_first, tw_s_first) = (tw_c[0], tw_s[0]);` copies the two twiddle values out
    //     of the shared borrow.
    // Why:
    //     Stage one has a single twiddle for every butterfly,
    //     so hoisting it out avoids an indexed load in the inner loop.
    let (tw_c_first, tw_s_first) = (tw_c[0], tw_s[0]);
    // What:
    //     `re.as_chunks_mut::<2>().0` views the real slice as `&mut [[f64; 2]]` chunks of two,
    //     so a chunk holds the real parts of two consecutive complex points,
    //     exactly the two inputs of one first-stage butterfly.
    //     `.iter_mut()` walks those pairs mutably;
    //     `.zip(im_data.as_chunks_mut::<2>().0.iter_mut())` pairs each real chunk with its imaginary twin.
    //     `let tr = ...` and `let ti = ...` compute the rotated second point.
    // Why:
    //     With chunks the compiler knows each pair has exactly two elements,
    //     so `r[0]` and `r[1]` need no bounds check in this hottest short loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < n; k += 2) {
    //   const tr = twC[0] * re[k + 1] - twS[0] * im[k + 1];
    //   const ti = twC[0] * im[k + 1] + twS[0] * re[k + 1];
    //   const r0 = re[k] + tr, i0 = im[k] + ti;
    //   re[k + 1] = re[k] - tr; im[k + 1] = im[k] - ti;
    //   re[k] = r0; im[k] = i0;
    // }
    // ```
    for (r, i) in re
        .as_chunks_mut::<2>()
        .0
        .iter_mut()
        .zip(im_data.as_chunks_mut::<2>().0.iter_mut())
    {
        // What:
        //     `tw_c_first * r[1] - tw_s_first * i[1]` is the real part of the first point
        //     after the twiddle; `tw_c_first * i[1] + tw_s_first * r[1]` is its imaginary part.
        // Why:
        //     The twiddle multiplication is one complex multiply by `e^{-i 2*pi*k/N}`.
        let tr = tw_c_first * r[1] - tw_s_first * i[1];
        let ti = tw_c_first * i[1] + tw_s_first * r[1];
        // What:
        //     The four assignments write the butterfly's two outputs back into memory.
        // Why:
        //     The inputs were read into `tr`, `ti` and the old `r[0]`, `i[0]` first,
        //     so the writes can overwrite them safely.
        r[1] = r[0] - tr;
        i[1] = i[0] - ti;
        r[0] += tr;
        i[0] += ti;
    }
    // What:
    //     `let mut off = 1usize;` is the first offset into the flattened twiddle tables,
    //     and `let mut len = 4usize;` is the first stage length after the length-2 stage.
    //     `usize` is chosen because these values feed slice range indices.
    // Why:
    //     Each later stage of half-length `half` consumes `half` twiddle entries,
    //     so `off` advances by `half` after each stage.
    let mut off = 1usize;
    let mut len = 4usize;
    // What:
    //     The `while len <= n` loop runs one iteration per stage, doubling `len` each time.
    // Why:
    //     A radix-2 FFT divides the work into `log2(n)` stages of lengths 2, 4, 8, ... up to `n`.
    while len <= n {
        // What:
        //     `half` is the number of butterflies in one block of this stage.
        let half = len / 2;
        // What:
        //     `(wc, ws) = (&tw_c[off..off + half], &tw_s[off..off + half])` borrows exactly this
        //     stage's cosine and sine twiddles as sub-slices.
        //     The range `[off..off+half]` is half-open, like a TS `Array.prototype.slice(off, off + half)`.
        // Why:
        //     The flattened tables hold one stage after another, and slicing gives the inner loop
        //     a shorter slice to walk without tracking the global offset again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wc = twC.slice(off, off + half), ws = twS.slice(off, off + half);
        // ```
        let (wc, ws) = (&tw_c[off..off + half], &tw_s[off..off + half]);
        // What:
        //     `re.chunks_exact_mut(len)` splits the real slice into consecutive blocks of `len`;
        //     `.zip(im_data.chunks_exact_mut(len))` pairs each real block with the same imaginary block.
        //     The `for (re_block, im_block)` loop runs once per block of the stage.
        // Why:
        //     Each block is an independent butterfly group of this stage.
        for (re_block, im_block) in re.chunks_exact_mut(len).zip(im_data.chunks_exact_mut(len)) {
            // What:
            //     `re_block.split_at_mut(half)` splits a block into its lower half and upper half.
            //     `ra` borrows the lower half while `rb_low` borrows the upper half,
            //     so both halves can be written at once without borrowing the whole block twice.
            //     The imaginary block splits the same way into `ia` and `ib_low`.
            // Why:
            //     A butterfly pairs element `k` of the lower half with element `k` of the upper half;
            //     splitting the halves lets Rust prove those two mutable accesses never overlap.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ra = reBlock.slice(0, half), rb = reBlock.slice(half);
            // ```
            let (ra, rb_low) = re_block.split_at_mut(half);
            let (ia, ib_low) = im_block.split_at_mut(half);
            // What:
            //     The chained `zip` pairs each lower real with its upper real,
            //     each lower imaginary with its upper imaginary,
            //     and the pair with a `(cos, sin)` twiddle.
            //     `&tw_c_stage` and `&tw_s_stage` read the twiddle pair by value from the shared slice.
            // Why:
            //     One trip of the loop is exactly one butterfly: two complex inputs and one twiddle.
            let lanes = ra.iter_mut().zip(rb_low).zip(ia.iter_mut().zip(ib_low));
            for (((ar, br), (ai, bi)), (&tw_c_stage, &tw_s_stage)) in lanes.zip(wc.iter().zip(ws)) {
                // `*ar` reads through the mutable borrow; the four writes below store the outputs.
                let tr = tw_c_stage * *br - tw_s_stage * *bi;
                let ti = tw_c_stage * *bi + tw_s_stage * *br;
                *br = *ar - tr;
                *bi = *ai - ti;
                *ar += tr;
                // `*ai += ti` completes the butterfly for the lower point.
                *ai += ti;
            }
        }
        // What:
        //     `off += half` advances to the next stage's twiddles; `len <<= 1` doubles the stage length.
        //     `<<=` is a left shift by one bit, which doubles an integer exactly.
        // Why:
        //     The next stage of a radix-2 FFT has twice as many butterflies per block and twice the length.
        off += half;
        // In TS you'd write: `len *= 2;`.
        len <<= 1;
    }
}

/// What:
///     `bitrev_swaps` builds the list of index swaps that put an `n`-point array into bit-reversed order.
///     Only pairs with `i < reversed` are listed because swapping a pair once is enough.
///     `n` and the returned length are `usize` (index-sized);
///     the stored indices are `u32`,
///     because a transform here is never more than a few thousand points.
/// Why:
///     The FFT reads its input in bit-reversed order;
///     precomputing the swaps lets every transform reuse the same list instead of reversing bits per call.
///     `u32` keeps each swap eight bytes,
///     half the size of `usize` on a 64-bit machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bitrevSwaps(n: number): [number, number][] {
///   const swapList: [number, number][] = [];
///   for (let i = 1; i < n; ++i) { const j = reverseBits(i, log2(n)); if (i < j) swapList.push([i, j]); }
///   return swapList;
/// }
/// ```
pub(super) fn bitrev_swaps(n: usize) -> Vec<(u32, u32)> {
    // What:
    //     `let bits = n.trailing_zeros();` counts the zero bits at the low end of `n`,
    //     which for a power of two is `log2(n)`.
    // Why:
    //     The reversal shifts out the unused high bits by `32 - bits`.
    let bits = n.trailing_zeros();
    // What:
    //     `let mut swaps: Vec<(u32, u32)> = Vec::new();` creates an empty growable list of pairs.
    //     `Vec<T>` is Rust's heap-allocated array; its siblings `&[T]` borrow and `[T; N]` have a fixed length.
    // Why:
    //     The number of swaps depends on `n`, so the list grows as the loop finds pairs.
    //     `&[T]` could not grow, and the fixed `[T; N]` cannot know `N` at compile time here.
    let mut swaps: Vec<(u32, u32)> = Vec::new();
    // What:
    //     `for i in 1..n` walks every index except zero, whose reversal is itself.
    // Why:
    //     Index zero never swaps with anything, so starting at one skips a useless comparison.
    for i in 1..n {
        // What:
        //     `(i as u32).reverse_bits() >> (32 - bits)` reverses the 32 bits of `i`
        //     and shifts the top `bits` down to the low end,
        //     which is the `log2(n)`-bit reversal of `i`.
        //     `as u32` narrows the index; `>>` shifts right.
        // Why:
        //     A radix-2 decimation-in-time FFT needs the input at the index its bits read backwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const j = Number(BigInt.asUintN(Math.log2(n), bitReverse(i)));
        // ```
        let j = ((i as u32).reverse_bits() >> (32 - bits)) as usize;
        // What:
        //     `if i < j { swaps.push((i as u32, j as u32)); }` records the pair only when the
        //     forward index is below its reversal, so each pair appears once.
        // Why:
        //     The swap loop swaps both ends; recording both would undo the permutation.
        if i < j {
            swaps.push((i as u32, j as u32));
        }
    }
    // What:
    //     `return swaps;` hands the finished list back to the caller.
    // Why:
    //     The caller stores it in the plan so every later transform of this size reuses it.
    return swaps;
}

/// What:
///     `MdctTwiddles` holds the precomputed factors for one block size `N`:
///     the pre-rotation angles,
///     the post-rotation angles,
///     the FFT's per-stage twiddles,
///     and the FFT's bit-reversal swaps.
///     Every table is a growable list of `f64` (`Vec<f64>`) owned by this struct.
///     The siblings of `Vec<f64>` are the borrowed `&[f64]` and the fixed `[f64; N]`.
/// Why:
///     One plan per block size is built once and read by every MDCT and IMDCT,
///     so no transform calls `cos` or `sin` at run time.
///     `Vec` is used because the tables' lengths are `N/4` and `N/4 - 1`,
///     known only at run time;
///     `&[f64]` could not own them and `[f64; N]` cannot be sized by a run-time block length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MdctTwiddles = { preC: number[]; preS: number[]; postC: number[]; postS: number[];
///   fftC: number[]; fftS: number[]; swaps: [number, number][] };
/// ```
struct MdctTwiddles {
    /// What:
    ///     `pre_c` holds the cosine of each pre-rotation angle,
    ///     one per `M = N/4` packed complex pair.
    /// Why:
    ///     The pre-rotation multiplies each packed pair by `e^{-i*theta}`,
    ///     which is one cosine and one sine.
    ///     The sibling `Vec<f32>` would round the table below the `f64` arithmetic's precision.
    pre_c: Vec<f64>,
    /// What:
    ///     `pre_s` holds the sine of each pre-rotation angle,
    ///     paired with `pre_c`.
    /// Why:
    ///     The same rotation needs both components;
    ///     storing them side by side lets the loop read both.
    pre_s: Vec<f64>,
    /// What:
    ///     `post_c` holds the cosine of each post-rotation angle,
    ///     one per `M` complex pair.
    /// Why:
    ///     The post-rotation unpacks the FFT result with one multiply per cosine and sine.
    post_c: Vec<f64>,
    /// What:
    ///     `post_s` holds the sine of each post-rotation angle.
    /// Why:
    ///     The unpacked odd outputs need the sine that the even outputs do not.
    post_s: Vec<f64>,
    /// What:
    ///     `fft_c` holds the cosine part of the `M`-point FFT's twiddles,
    ///     flattened over its stages.
    /// Why:
    ///     The FFT reads one contiguous stage slice per loop;
    ///     a flat list keeps that layout simple.
    fft_c: Vec<f64>,
    /// What:
    ///     `fft_s` holds the sine part of the FFT's twiddles in the same stage order.
    /// Why:
    ///     Every FFT twiddle is a complex pair;
    ///     the two tables hold one component each.
    fft_s: Vec<f64>,
    /// What:
    ///     `swaps` holds the bit-reversal swap pairs of the `M`-point FFT.
    ///     Each pair is a tuple `(u32, u32)` of transform indices.
    /// Why:
    ///     The permutation depends only on `M`,
    ///     so it is computed with the twiddles and reused.
    swaps: Vec<(u32, u32)>,
}

/// What:
///     `impl MdctTwiddles` adds the constructor that fills the tables for one block size.
///     An `impl` block is where Rust writes the methods of a type;
///     in TS the same code lives in the class body or in functions taking the object.
/// Why:
///     The tables depend only on the block length,
///     so building them once in the constructor is clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MdctTwiddles {
///   constructor(readonly n: number) { /* fill tables */ }
/// }
/// ```
impl MdctTwiddles {
    /// What:
    ///     `MdctTwiddles::build(n)` computes every twiddle table for an `N`-sample MDCT block.
    ///     `l = n / 2` is the folded length,
    ///     `m = n / 4` is the complex FFT size.
    /// Why:
    ///     The fast MDCT is the factorisation `C = D * F`:
    ///     `F` folds `N` real samples to `L` values,
    ///     and `D` is an `L`-point DCT-IV computed by one `M = L/2` complex FFT.
    ///     Precomputing the angles for all three steps keeps a transform free of trig calls.
    /// Gotcha:
    ///     The pre-rotation swings through `4p + 1`,
    ///     not `4p`,
    ///     because the DCT-IV's half-bin offset `(k + 1/2)` turns into an extra quarter of a step in the packed FFT.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static build(n: number): MdctTwiddles {
    ///   const l = n / 2, m = n / 4;
    ///   const pre = (p: number) => Math.PI * (4 * p + 1) / (4 * l);
    ///   const post = (p: number) => Math.PI * p / l;
    ///   return new MdctTwiddles(/* tables from pre, post and the M-point FFT */);
    /// }
    /// ```
    fn build(n: usize) -> Self {
        // What:
        //     `let l = n / 2;` is the folded length and `let m = n / 4;` is the complex FFT length.
        // Why:
        //     Every table below has `m` entries and covers angles measured in units of `1/l`.
        let l = n / 2;
        let m = n / 4;
        // What:
        //     `(mut pre_c, mut pre_s) = (vec![0f64; m], vec![0f64; m])` allocates two lists of
        //     `m` zeros. `vec![value; count]` is Rust's array constructor;
        //     `mut` marks the binding as changeable.
        // Why:
        //     Each slot is written once in the loop below, and starting from zeros lets the
        //     loop assign by index `p` without pushing in a different order.
        let (mut pre_c, mut pre_s) = (vec![0f64; m], vec![0f64; m]);
        // What:
        //     `for p in 0..m` walks each packed complex pair's index.
        // Why:
        //     Each pair has its own pre-rotation angle.
        for p in 0..m {
            // What:
            //     `th = PI * (4.0 * p as f64 + 1.0) / (4.0 * l as f64)` is the pre-rotation angle
            //     for pair `p`, in radians; `as f64` widens the integer count.
            // Why:
            //     This is the post-rotation angle `PI*p/L` plus `PI/(4L)`,
            //     the DCT-IV's half-bin offset folded into the packed pairs.
            let th = PI * (4.0 * p as f64 + 1.0) / (4.0 * l as f64);
            // What:
            //     `pre_c[p] = th.cos(); pre_s[p] = th.sin();` stores the cosine and sine of the angle.
            // Why:
            //     The loop body needs both components of the rotation `e^{-i*th}` on every call.
            pre_c[p] = th.cos();
            pre_s[p] = th.sin();
        }
        // What:
        //     `(mut post_c, mut post_s)` allocates the two post-rotation tables of `m` zeros each.
        // Why:
        //     The unpacking step after the FFT needs one angle per complex pair, like the input side.
        let (mut post_c, mut post_s) = (vec![0f64; m], vec![0f64; m]);
        // What:
        //     `for p in 0..m` walks the same pair indices for the post-rotation angles.
        // Why:
        //     Pair `p` of the FFT output becomes two outputs `2p` and `L-1-2p`.
        for p in 0..m {
            // What:
            //     `ph = PI * p as f64 / l as f64` is the post-rotation angle of pair `p`, in radians.
            // Why:
            //     The unpacking after the FFT rotates each pair by this phase.
            let ph = PI * p as f64 / l as f64;
            // What:
            //     `post_c[p]` and `post_s[p]` store the cosine and sine of `ph`.
            // Why:
            //     Both are needed once per pair on every transform.
            post_c[p] = ph.cos();
            post_s[p] = ph.sin();
        }
        // What:
        //     `(mut fft_c, mut fft_s) = (Vec::new(), Vec::new())` starts two empty lists that
        //     are filled with the FFT stages' twiddles in stage order.
        // Why:
        //     The FFT's stage loop walks the flattened tables from the first stage upward,
        //     so appending stage by stage produces the order `fft` expects.
        let (mut fft_c, mut fft_s) = (Vec::new(), Vec::new());
        // What:
        //     `let mut len = 2usize;` starts the stage lengths at 2, the first radix-2 stage.
        // Why:
        //     The stage length of a radix-2 FFT runs 2, 4, 8, ..., up to `m`.
        let mut len = 2usize;
        // What:
        //     `while len <= m` builds one stage's twiddles each trip.
        // Why:
        //     An `m`-point FFT has `log2(m)` stages, and each stage has `len / 2` twiddles.
        while len <= m {
            // What:
            //     `for k in 0..len / 2` walks the butterflies of this stage.
            // Why:
            //     Each butterfly index `k` needs its own angle `-2*pi*k/len`.
            for k in 0..len / 2 {
                // What:
                //     `ang = -2.0 * PI * k as f64 / len as f64` is the forward twiddle's angle in radians.
                //     The negative sign makes the transform exp(-2*pi*i*kn/N), the forward direction.
                // Why:
                //     The MDCT factorisation uses a forward complex FFT of the packed pairs.
                let ang = -2.0 * PI * k as f64 / len as f64;
                // What:
                //     `fft_c.push(ang.cos())` and `fft_s.push(ang.sin())` append one twiddle pair.
                // Why:
                //     The FFT's inner loop reads consecutive entries and needs the sine beside the cosine.
                fft_c.push(ang.cos());
                fft_s.push(ang.sin());
            }
            // What:
            //     `len <<= 1` doubles the stage length for the next trip.
            // Why:
            //     The stages of a radix-2 transform double their block size each time.
            len <<= 1;
        }
        // What:
        //     `return Self { pre_c, pre_s, post_c, post_s, fft_c, fft_s, swaps: bitrev_swaps(m) };`
        //     packages the finished tables into the struct's fields.
        // Why:
        //     The caller receives one owned plan with every table and the shared swap list in place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { preC, preS, postC, postS, fftC, fftS, swaps: bitrevSwaps(m) };
        // ```
        return Self {
            pre_c,
            pre_s,
            post_c,
            post_s,
            fft_c,
            fft_s,
            swaps: bitrev_swaps(m),
        };
    }
}

/// What:
///     `mdct_twiddles(n)` answers the cached plan for a 2048- or 256-sample block,
///     and `None` for any other length.
///     `Option<&'static MdctTwiddles>` is a borrowed plan that lives for the whole program,
///     or nothing at all;
///     its sibling `Result<&MdctTwiddles, Error>` would carry an error,
///     which is not useful because an uncached size is no failure.
/// Why:
///     AAC has exactly two block lengths,
///     so the two plans are built at most once per process.
///     An arbitrary test length builds a fresh plan in the caller (`mdct_fast`),
///     and `Option` says which case happened without an error value.
/// Gotcha:
///     The `'static` lifetime says the reference points into a static cell that never moves;
///     it is not the same as leaking a per-call allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mdctTwiddles(n: number): MdctTwiddles | undefined {
///   if (n === 2048) return longPlan ??= MdctTwiddles.build(2048);
///   if (n === 256) return shortPlan ??= MdctTwiddles.build(256);
///   return undefined;
/// }
/// ```
fn mdct_twiddles(n: usize) -> Option<&'static MdctTwiddles> {
    /// What:
    ///     `LONG` holds the twiddle plan for the 2048-sample long blocks.
    /// Why:
    ///     Every long-block MDCT and IMDCT of the process reads the same plan.
    ///     The sibling `OnceLock<f32>`-table types are not used because the plain arithmetic is `f64`.
    static LONG: OnceLock<MdctTwiddles> = OnceLock::new();
    /// What:
    ///     `SHORT` holds the twiddle plan for the 256-sample short blocks.
    /// Why:
    ///     Short blocks get their own smaller plan and never rebuild it.
    static SHORT: OnceLock<MdctTwiddles> = OnceLock::new();
    // What:
    //     `match n` chooses the cached plan by block length, with `2048` and `256` as the two arms.
    // Why:
    //     Only those two lengths are AAC block sizes; anything else takes the `_` arm.
    match n {
        2048 => return Some(LONG.get_or_init(long_mdct_twiddles)),
        256 => return Some(SHORT.get_or_init(short_mdct_twiddles)),
        _ => return None,
    }
}

/// What:
///     `long_mdct_twiddles` builds the 2048-sample block's plan on demand.
/// Why:
///     `OnceLock::get_or_init` calls a named function;
///     the closure check forbids passing a closure.
fn long_mdct_twiddles() -> MdctTwiddles {
    // What: `MdctTwiddles::build(2048)` computes the long block's tables.
    // Why: The caller only needs the finished plan object.
    return MdctTwiddles::build(2048);
}

/// What:
///     `short_mdct_twiddles` builds the 256-sample block's plan on demand.
/// Why:
///     `OnceLock::get_or_init` calls a named function;
///     the closure check forbids passing a closure.
fn short_mdct_twiddles() -> MdctTwiddles {
    // What: `MdctTwiddles::build(256)` computes the short block's tables.
    // Why: The caller only needs the finished plan object.
    return MdctTwiddles::build(256);
}

/// What:
///     `mdct_fast` is the fast forward MDCT:
///     `N` time samples become `N/2` spectral coefficients,
///     with the same normalisation (`2 * sum`) as the direct [`super::mdct`] oracle.
///     In sound terms it maps one block of the waveform to the amplitudes of its frequencies;
///     a pure tone at frequency `f` concentrates into the coefficient near `f`.
///     `x` is a borrowed slice of `N` time samples,
///     and the return is a new owned `Vec<f32>` of `N/2` coefficients.
/// Why:
///     The decoder's long-term-prediction analysis windows a block and needs the forward transform
///     paired with the synthesis IMDCT,
///     and the TDAC tests check the pair;
///     the O(N log N) path keeps that analysis cheap.
///     `N` must be a power of two of at least 4,
///     because the packed FFT length `M = N/4` must be one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mdctFast(x: number[]): number[] {
///   const n = x.length, l = n / 2, m = n / 4;
///   // fold n samples to l, pack pairs with a pre-rotation, run an m-point FFT, post-rotate
///   return coefficients;
/// }
/// ```
pub fn mdct_fast(x: &[f32]) -> Vec<f32> {
    // What:
    //     `let n = x.len();` is the block length in time samples.
    // Why:
    //     Every size below (`l`, `m`, the fold offsets) is derived from it.
    let n = x.len();
    // What:
    //     `if n < 4 { return mdct(x); }` falls back to the direct O(N^2) oracle for blocks
    //     too short for an `M = N/4 >= 1` FFT to be worth it.
    // Why:
    //     Blocks smaller than four samples would have `m < 1`; the direct formula still applies.
    if n < 4 {
        return mdct(x);
    }
    // What:
    //     `(l, m) = (n / 2, n / 4)` are the folded length and the complex FFT length.
    // Why:
    //     The factorisation runs one `m`-point FFT instead of an `n`-point direct sum.
    let (l, m) = (n / 2, n / 4);
    // What:
    //     `let owned;` declares a variable that may stay uninitialised until the `else` branch below.
    // Why:
    //     Cached twiddles are borrowed from a static cell; an uncached length builds a plan
    //     that must live on this stack frame for as long as the transform reads it.
    let owned;
    // What:
    //     `let tw = if let Some(t) = mdct_twiddles(n) { t } else { owned = MdctTwiddles::build(n); &owned };`
    //     takes the cached plan as a shared reference `&'static MdctTwiddles`,
    //     or assigns a fresh plan to `owned` and borrows it.
    // Why:
    //     Both branches give the same `&MdctTwiddles` type, so the rest of the function reads
    //     the tables the same way whether they were cached or built for this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tw = mdctTwiddles(n) ?? MdctTwiddles.build(n);
    // ```
    let tw = if let Some(t) = mdct_twiddles(n) {
        t
    } else {
        owned = MdctTwiddles::build(n);
        &owned
    };
    // What:
    //     `(l2, l32) = (l / 2, 3 * l / 2)` are the two quarter boundaries of the block:
    //     `l2 = N/4` and `l32 = 3N/4`.
    // Why:
    //     The TDAC fold of `mdct_fold` mirrors around those two boundaries to build the `L` values.
    let (l2, l32) = (l / 2, 3 * l / 2);
    // What:
    //     `let (mut re, mut im) = (Vec::<f64>::with_capacity(m), Vec::<f64>::with_capacity(m));`
    //     allocates two buffers with room for `m` `f64`s but length zero.
    //     `Vec::with_capacity` asks for memory without filling it with zeros.
    //     `mut` lets the later `set_len` and the FFT write through them.
    // Why:
    //     Every one of the `m` entries is written by the pre-rotation loop below,
    //     so a zero fill would be wasted memory traffic.
    //     `Vec<f64>` owns the FFT input; the siblings `&mut [f64]` would need a borrowed buffer
    //     and `[f64; N]` cannot be sized by the run-time block length.
    let (mut re, mut im) = (Vec::<f64>::with_capacity(m), Vec::<f64>::with_capacity(m));
    // What:
    //     `(rp, ip) = (re.spare_capacity_mut(), im.spare_capacity_mut())` gives two mutable slices
    //     of `MaybeUninit<f64>` over the uninitialised spare capacity.
    //     `MaybeUninit<T>` is a slot that may hold an uninitialised `T`; its sibling `T` must always
    //     hold a valid value, which cannot exist before the loop computes one.
    //     Writing through `rp[p].write(value)` marks that slot initialised without a check.
    // Why:
    //     The pre-rotation writes each element exactly once; this lets the compiler write straight
    //     into the final allocation without a temporary zero-filled buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const re = new Float64Array(m), im = new Float64Array(m);
    // ```
    let (rp, ip) = (re.spare_capacity_mut(), im.spare_capacity_mut());
    // What:
    //     `for p in 0..m` walks each packed complex pair.
    // Why:
    //     Pair `p` combines folded samples `2p` and `L-1-2p` with the pre-rotation angle `theta_p`.
    for p in 0..m {
        // What:
        //     `let (yr, yi) = (mdct_fold(x, l2, l32, 2 * p), mdct_fold(x, l2, l32, l - 1 - 2 * p));`
        //     reads the two folded values that pair `p` packs into one complex number.
        // Why:
        //     The fold turns `N` real samples into `L` values, and the packing reads the even
        //     folded value as a real part and the odd mirrored one as an imaginary part.
        let (yr, yi) = (
            mdct_fold(x, l2, l32, 2 * p),
            mdct_fold(x, l2, l32, l - 1 - 2 * p),
        );
        // What:
        //     `rp[p].write(yr * tw.pre_c[p] + yi * tw.pre_s[p]);` writes the real part of
        //     `(yr + i*yi) * e^{-i*theta_p}` to the spare slot `p`.
        //     `ip[p].write(yi * tw.pre_c[p] - yr * tw.pre_s[p]);` writes the imaginary part.
        // Why:
        //     The DCT-IV's cosine factor is absorbed into the packed FFT by this rotation,
        //     so the FFT can then run a plain complex transform of half the size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // re[p] = yr * tw.preC[p] + yi * tw.preS[p];
        // im[p] = yi * tw.preC[p] - yr * tw.preS[p];
        // ```
        rp[p].write(yr * tw.pre_c[p] + yi * tw.pre_s[p]);
        ip[p].write(yi * tw.pre_c[p] - yr * tw.pre_s[p]);
    }
    // SAFETY: the loop wrote all `m` elements of both buffers.
    // What:     `unsafe { re.set_len(m); im.set_len(m); }` declares the first `m` slots as
    //           initialised, so the `Vec`s now have length `m`.
    // Why:      The FFT below reads slices of length `m`, which requires the length field to say so.
    // Gotcha:   `set_len` trusts the caller; if the loop wrote fewer than `m` entries, later reads
    //           would read uninitialised memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // no equivalent needed: a typed array always has its length
    // ```
    unsafe {
        re.set_len(m);
        im.set_len(m);
    }
    // What:
    //     `fft(&mut re, &mut im, &tw.fft_c, &tw.fft_s, &tw.swaps);` runs the in-place `m`-point FFT;
    //     `&mut re` lends the buffer for modification, `&tw.fft_c` borrows the twiddle tables read-only.
    // Why:
    //     This single complex FFT is the O(M log M) heart of the O(N log N) MDCT.
    fft(&mut re, &mut im, &tw.fft_c, &tw.fft_s, &tw.swaps);
    // What:
    //     `let mut out = Vec::<f32>::with_capacity(l);` allocates room for the `L` result coefficients.
    // Why:
    //     The post-rotation writes every output slot once, so no zero fill is needed.
    let mut out = Vec::<f32>::with_capacity(l);
    // What:
    //     `let op = out.spare_capacity_mut();` borrows mutable `MaybeUninit<f32>` slots over that room.
    // Why:
    //     `op[...].write(...)` stores each coefficient without first creating a valid `f32` in place.
    let op = out.spare_capacity_mut();
    // What:
    //     `for p in 0..m` walks each FFT output pair `(vr, vi) = (re[p], im[p])`.
    // Why:
    //     One complex output unpacks into the even coefficient `2p` and the odd coefficient `L-1-2p`.
    for p in 0..m {
        // What:
        //     `(vr, vi)` copies the real and imaginary parts of FFT output `p` out of the slices.
        // Why:
        //     The post-rotation multiplies both parts by the cosine and sine tables for pair `p`.
        let (vr, vi) = (re[p], im[p]);
        // What:
        //     `op[2 * p].write(...)` writes coefficient even slot `2p` as
        //     `2.0 * (vr * post_c[p] + vi * post_s[p])`, rounded to `f32` by `as f32`.
        //     `op[l - 1 - 2 * p].write(...)` writes the mirrored odd slot `L-1-2p` as
        //     `2.0 * (vr * post_s[p] - vi * post_c[p])`.
        // Why:
        //     The unscaling factor `2.0` turns the FFT's unnormalised result into this crate's
        //     `2 * sum` MDCT normalisation, and the two signs give the DCT-IV's mirrored outputs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out[2 * p] = 2 * (vr * tw.postC[p] + vi * tw.postS[p]);
        // out[l - 1 - 2 * p] = 2 * (vr * tw.postS[p] - vi * tw.postC[p]);
        // ```
        op[2 * p].write((2.0 * (vr * tw.post_c[p] + vi * tw.post_s[p])) as f32);
        op[l - 1 - 2 * p].write((2.0 * (vr * tw.post_s[p] - vi * tw.post_c[p])) as f32);
    }
    // SAFETY: L = 2M; 2p covers the even indices and L-1-2p the odd ones, so
    // the loop wrote all `l` elements.
    // What:     `unsafe { out.set_len(l) }` publishes the `L` written coefficients as the vector's length.
    // Why:      The caller receives an owned `Vec<f32>` of exactly `N/2` values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    unsafe { out.set_len(l) };
    // What:     `return out;` returns the vector of `L` coefficients as the function's result.
    // Why:      The caller reads the coefficients directly.
    return out;
}

/// What:
///     `imdct_fast` is the fast inverse MDCT:
///     `N/2` spectral coefficients become `N` time samples,
///     matching the direct [`super::imdct`] oracle scaled by `2/N`.
///     In sound terms it turns the spectral amplitudes of one block back into the block's waveform;
///     the window and overlap-add outside this function then join it smoothly to its neighbours.
///     `spec` is a borrowed slice of `L = N/2` coefficients and the return is an owned `Vec<f32>` of `N` samples.
/// Why:
///     The decoder's whole filterbank is this transform at `N = 2048` or `N = 256`,
///     and the direct O(N^2) form would cost two million multiply-adds per block.
///     The derivation is the transposed MDCT:
///     the fold `F` of `mdct_fast` becomes an unfold `F^T`,
///     and the same pre-rotation,
///     `M`-point FFT
///     and post-rotation run on the coefficients instead.
/// Gotcha:
///     `imdct_fast` returns the full `N` samples,
///     not the `L` middle samples the decoder's synthesis consumes;
///     [`super::imdct_half`] is the cheaper form for the synthesis path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdctFast(spec: number[]): number[] {
///   const l = spec.length, n = 2 * l, m = n / 4;
///   // pre-rotate, run the m-point FFT, scale by 1/n, unfold to n samples
///   return samples;
/// }
/// ```
pub fn imdct_fast(spec: &[f32]) -> Vec<f32> {
    // What:
    //     `let l = spec.len();` is the coefficient count and `let n = l * 2;` the output sample count.
    // Why:
    //     The IMDCT doubles the length: `L` coefficients become `N = 2L` samples.
    let l = spec.len();
    let n = l * 2;
    // What:
    //     `if n < 8 { return imdct(spec); }` falls back to the direct oracle for very short blocks.
    // Why:
    //     With `n < 8` the packed `m = n/4` transform has fewer than two points and the direct formula is simpler.
    if n < 8 {
        return imdct(spec);
    }
    // What:
    //     `let m = n / 4;` is the complex FFT length, one quarter of the output samples.
    // Why:
    //     The IMDCT shares the MDCT's factorisation, so its complex transform has `M = L/2` points.
    let m = n / 4;
    // What:
    //     `let owned;` and the `if let Some(t) = mdct_twiddles(n)` selection below
    //     take the cached plan for this block size or build a fresh one that lives in `owned`.
    // Why:
    //     Both block sizes reuse the same tables as the forward MDCT.
    let owned;
    let tw = if let Some(t) = mdct_twiddles(n) {
        t
    } else {
        owned = MdctTwiddles::build(n);
        &owned
    };
    // What:
    //     `let (mut re, mut im) = (vec![0f64; m], vec![0f64; m]);` makes two zero-filled
    //     `f64` buffers of `m` entries for the packed complex input.
    // Why:
    //     Each entry is assigned once by the pre-rotation loop below, which is cheap enough
    //     here that the initial zero fill is not a concern.
    let (mut re, mut im) = (vec![0f64; m], vec![0f64; m]);
    // What:
    //     `for p in 0..m` walks the packed pairs.
    // Why:
    //     Each pair combines coefficient `2p` with its mirrored partner `L-1-2p`.
    for p in 0..m {
        // What:
        //     `(yr, yi) = (f64::from(spec[2 * p]), f64::from(spec[l - 1 - 2 * p]))` reads
        //     the two coefficients of pair `p` and widens them to `f64`.
        // Why:
        //     The coefficients enter the FFT as the real and imaginary parts of a complex number.
        let (yr, yi) = (f64::from(spec[2 * p]), f64::from(spec[l - 1 - 2 * p]));
        // `re[p] = ...` stores the pre-rotated real part, `im[p] = ...` the imaginary part.
        re[p] = yr * tw.pre_c[p] + yi * tw.pre_s[p];
        im[p] = yi * tw.pre_c[p] - yr * tw.pre_s[p];
    }
    // What:
    //     `fft(&mut re, &mut im, &tw.fft_c, &tw.fft_s, &tw.swaps);` runs the `m`-point complex FFT
    //     on the pre-rotated coefficients.
    // Why:
    //     The FFT is the shared O(M log M) core of both fast transforms.
    fft(&mut re, &mut im, &tw.fft_c, &tw.fft_s, &tw.swaps);
    // What:
    //     `let scale = 1.0 / n as f64;` is the spec's `2/N` factor after the core's factors
    //     of `2` from the post-rotation and `0.5` from the mirror combine, leaving `1/N`.
    //     `as f64` widens `n` before the division.
    // Why:
    //     One multiply at the end is cheaper than dividing every sample.
    let scale = 1.0 / n as f64;
    // What:
    //     `let mut z = vec![0f64; l];` allocates the `L` scaled DCT-IV outputs.
    // Why:
    //     The post-rotation writes two outputs per pair `p`, covering all `L` slots after the loop.
    let mut z = vec![0f64; l];
    // What:
    //     `for p in 0..m` walks each FFT output pair `(vr, vi) = (re[p], im[p])`.
    // Why:
    //     Each pair unpacks into `z[2p]` and `z[L-1-2p]` with the post-rotation and the `1/N` scale folded in.
    for p in 0..m {
        // `(vr, vi)` copies the FFT output pair out of the two slices.
        let (vr, vi) = (re[p], im[p]);
        // What:
        //     `z[2 * p] = 2.0 * (vr * post_c[p] + vi * post_s[p]) * scale;` writes one
        //     post-rotated, scaled value to the even slot; the next line writes the odd mirror.
        // Why:
        //     The two rotations and the `1/N` scale turn the FFT output into the DCT-IV result of the IMDCT.
        z[2 * p] = 2.0 * (vr * tw.post_c[p] + vi * tw.post_s[p]) * scale;
        z[l - 1 - 2 * p] = 2.0 * (vr * tw.post_s[p] - vi * tw.post_c[p]) * scale;
    }
    // What:
    //     `(l2, l32) = (l / 2, 3 * l / 2)` repeat the fold's quarter boundaries for the unfold.
    // Why:
    //     The unfold scatters each `z` value back to the input positions the fold read from.
    let (l2, l32) = (l / 2, 3 * l / 2);
    // What:
    //     `let mut out = vec![0f32; n];` allocates the `N` output samples.
    // Why:
    //     Every sample is written by the unfold loop below, and it is returned to the caller.
    let mut out = vec![0f32; n];
    // What:
    //     `for (mm, &v) in z.iter().enumerate()` walks each folded value with its index `mm`.
    //     The `&v` pattern copies the `f64` out of the shared borrow.
    // Why:
    //     `mm` selects which input pair the fold had read; the unfold writes `v` (negated where the
    //     fold had subtracted) to both mirror positions.
    for (mm, &v) in z.iter().enumerate() {
        // What:
        //     `if mm < l2` mirrors `mdct_fold`'s two branches in reverse.
        // Why:
        //     The first half's fold was a negated sum, so the unfold writes the negated value to both positions.
        if mm < l2 {
            // `out[l32 - 1 - mm]` and `out[mm + l32]` store the two mirrored time samples.
            out[l32 - 1 - mm] = -v as f32;
            out[mm + l32] = -v as f32;
        } else {
            // The second half's fold was a difference, so the first sample keeps its sign.
            out[mm - l2] = v as f32;
            // The negated mirror keeps the sign the fold subtracted with.
            out[l32 - 1 - mm] = -v as f32;
        }
    }
    // What:     `return out;` hands the `N` time samples back to the caller.
    // Why:      The caller either compares them with the direct oracle or windows them.
    return out;
}

/// Declare the unit tests for the fast MDCT,
/// the fast IMDCT and the f64 FFT reference check.
/// What:
///     `dsp_mdct_fft_tests` holds `fft_matches_reference_bit_exact`;
///     the sidecar carries no rustdoc because the linter exempts `*_tests.rs`.
/// Why:
///     The test reads this module's private `MdctTwiddles`,
/// `fft`,
/// `fft_ref` and `bitrev_swaps`,
///     which a child test module can reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In the test runner: import './dsp_mdct_fft_tests.ts'; (only under test)
/// ```
#[cfg(test)]
#[path = "dsp_mdct_fft_tests.rs"]
mod tests;
