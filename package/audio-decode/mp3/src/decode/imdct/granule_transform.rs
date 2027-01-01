//! What:
//!     The per-granule hybrid IMDCT body:
//!     it walks the 32 subbands of one channel's 576 spectral lines,
//!     runs the short or long transform for each active subband,
//!     applies the block window,
//!     adds the previous granule's saved 18-sample tail,
//!     saves the new tail,
//!     applies frequency inversion to odd subbands,
//!     and skips the silent top subbands with a stored description of what silence would write.
//!     The public `hybrid` and crate-internal `hybrid_into` entry points live here and are re-exported by
//!     the `decode::imdct` module file.
//! Why:
//!     This is the one place that ties the tables,
//!     the dot-product kernels and the whole-subband SIMD kernels together into the MP3 hybrid synthesis stage.
//!     It also owns the overlap state contract:
//!     the first 18 samples of a block add the previous block's second half,
//!     and this block's second half becomes the next block's tail.
//!     The arithmetic and addition order are kept exact so every kernel twin and every fallback
//!     produces the same bits.
//!
//! What the sound gets:
//!     A tone held in one frequency line emerges as a steady wave across successive granules:
//!     each granule windows its 36 samples with the rising and falling MP3 window,
//!     adds the previous granule's faded tail to its own faded start,
//!     and saves its faded end for the granule after.
//!     For a long block with only frequency line 0 at amplitude 1 in subband 0 and zero overlap,
//!     the first output sample is `cos(19 * pi/72) * sin(pi/72)`,
//!     about `0.0295`,
//!     and the saved tail for the next granule starts with `cos(55 * pi/72) * sin(37 * pi/72)`,
//!     which is the other half of the same cross-fade.
//!     A short block uses three 12-point transforms placed 6 samples apart to follow a sharp transient,
//!     and odd subbands have their odd samples negated so the next alias reduction cancels the reflected band.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function hybrid(side: GranuleSideInfo, lines: Float32Array, overlap: Float32Array): Float32Array;
//! export function hybridInto(side: GranuleSideInfo, lines: Float32Array, live: number, overlap: Float32Array, out: Float32Array, above: Above): void;
//! ```

/// What:
///     `IMDCT_N` is the list of the 18 long-block output indices the direct transform computes,
///     and `kernels` returns the shared cosine and window tables.
///     Both come from the sibling table module:
///     `IMDCT_N` is `[usize; 18]`,
///     and `kernels` returns `&'static Kernels`.
/// Why:
///     The long branch needs the output row list for the mirror step and the shared tables for the short scalar path,
///     the window rows and the short AVX kernel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IMDCT_N, kernels } from './cosine_and_window_tables.ts';
/// ```
use super::cosine_and_window_tables::{
    IMDCT_N,
    kernels,
};

/// What:
///     `imdct36_scalar` and `imdct36_simd` are the 18 long-block dot-product functions:
///     the first uses portable `f32` arithmetic,
///     and the second dispatches to the architecture's SIMD twin when one exists.
///     Their output is 24 floats:
///     18 results in `IMDCT_N` order plus 6 padding lanes.
/// Why:
///     The scalar fallback branch of the long transform calls one of them depending on `simd`,
///     and the whole-subband kernels replace these calls on shipping SIMD builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { imdct36Scalar, imdct36Simd } from './long_block_dot_products.ts';
/// ```
use super::long_block_dot_products::{
    imdct36_scalar,
    imdct36_simd,
};

/// What:
///     `long_subband_avx` runs one whole long subband in AVX registers on x86-64,
///     from its 18 dot products through the window,
///     mirrors,
///     overlap-add and frequency inversion.
/// Why:
///     On x86-64 the long branch calls this instead of writing a scalar 36-float `samp` buffer,
///     which removes the store-to-load stall the scalar path paid.
///     The `#[cfg]` keeps this import off other architectures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { longSubbandAvx } from './long_subband_simd_kernels.ts';
/// ```
#[cfg(target_arch = "x86_64")]
use super::long_subband_simd_kernels::long_subband_avx;

/// What:
///     `short_subband_avx` runs one whole short subband in AVX registers on x86-64:
///     its three 12-point transforms,
///     windowing and 6-sample overlaps.
/// Why:
///     On x86-64 the short branch calls this for each active short subband instead of the scalar triple loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shortSubbandAvx } from './short_subband_avx_kernel.ts';
/// ```
#[cfg(target_arch = "x86_64")]
use super::short_subband_avx_kernel::short_subband_avx;

/// What:
///     `silent` checks whether one subband's 18 frequency lines are all zero.
/// Why:
///     The long transform uses it to choose the **D21** shortcut that writes the exact zero sign
///     pattern instead of running 18 dot products.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { silent } from './silent_subband.ts';
/// ```
use super::silent_subband::silent;

/// What:
///     `isa` is the decode module's instruction-set selection module.
///     `isa::use_simd()` answers whether the shipping path should run the SIMD kernels,
///     after checking the CPU and any test-only scalar override.
/// Why:
///     The granule transform resolves the answer once per granule before looping over subbands,
///     and chooses both the AVX entry body and the whole-subband versus scalar kernels from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { useSimd } from '../isa.ts';
/// ```
use crate::decode::isa;

/// What:
///     The frame module supplies the public record types and fixed sizes:
///     `BlockType` names the four window sequences,
///     `GRANULE_LINES` is 576 lines per granule,
///     `GranuleSideInfo` carries the block type and mixed flag,
///     `SUBBAND_LINES` is 18 lines per subband,
///     and `SUBBANDS` is 32 subbands.
/// Why:
///     The loop bounds,
///     array sizes and output layout are all fixed by these constants and record fields;
///     taking them from the frame module keeps the decoder stages agreeing on one set of numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BlockType, GranuleSideInfo } from '../../frame.ts';
/// const GRANULE_LINES = 576, SUBBAND_LINES = 18, SUBBANDS = 32;
/// ```
use crate::frame::{
    BlockType,
    GRANULE_LINES,
    GranuleSideInfo,
    SUBBAND_LINES,
    SUBBANDS,
};

/// What:
///     `hybrid` runs the hybrid IMDCT for one channel's granule into a freshly allocated output array.
///     `gi` borrows the granule's side information (block type and mixed flag),
///     `lines` borrows the 576 spectral lines,
///     and `overlap` borrows the previous granule's 576-line tail,
///     updating it to this granule's new tail on return.
///     It returns 576 subband time samples in subband-major order.
///     Its sibling is `hybrid_into`,
///     which writes into a caller-owned buffer and shares the silent-top bookkeeping across granules.
/// Why:
///     `decode_tests.rs` and `imdct_tests.rs` call this
///     wrapper because they need a self-contained result with no persistent `Above` state,
///     and it gives them that by allocating the output and using a fresh default `Above` with all 32
///     subbands marked live.
///     The production decoder calls `hybrid_into` from `decode/mod.rs::TransformState::granule_to_pcm`
///     instead to reuse its buffers and skipped subbands.
///     This wrapper exists only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function hybrid(gi: GranuleSideInfo, lines: Float32Array, overlap: Float32Array): Float32Array {
///   const out = new Float32Array(576);
///   hybridInto(gi, lines, 32, overlap, out, defaultAbove());
///   return out;
/// }
/// ```
#[cfg(test)]
pub fn hybrid(
    gi: &GranuleSideInfo,
    lines: &[f32; GRANULE_LINES],
    overlap: &mut [f32; GRANULE_LINES],
) -> [f32; GRANULE_LINES] {
    // What:
    //     `let mut out = [0f32; GRANULE_LINES];` allocates the 576-float output array on the stack,
    //     zero-initialized and mutable.
    //     Its type is a fixed `[f32; 576]` array, not a `Vec<f32>`,
    //     so no heap allocation happens per call and every output slot is defined by value semantics.
    // Why:
    //     `hybrid_into` writes every one of these 576 slots before returning,
    //     and this wrapper returns the array by value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = new Float32Array(576);
    // ```
    let mut out = [0f32; GRANULE_LINES];
    // What:
    //     `hybrid_into(gi, lines, SUBBANDS, overlap, &mut out, &mut Above::default());` calls the
    //     shared body with `live = SUBBANDS`,
    //     borrowing `out` mutably,
    //     and borrowing a temporary default `Above` mutably.
    //     `SUBBANDS` is 32,
    //     meaning no subband is promised silent.
    // Why:
    //     Passing `live = 32` makes `quiet` skip nothing and the loop visit every subband,
    //     so a fresh default `Above` is consistent even though its fields start at zero.
    //     `&mut` is a unique borrow that lets `hybrid_into` write through the reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hybridInto(gi, lines, SUBBANDS, overlap, out, defaultAbove());
    // ```
    hybrid_into(
        gi,
        lines,
        SUBBANDS,
        overlap,
        &mut out,
        &mut Above::default(),
    );
    // What:
    //     `return out;` moves the fully written 576-float array to the caller as the function result.
    // Why:
    //     The caller receives the granule's 576 subband samples for the synthesis stage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}

/// What:
///     `Above` records what the previous granule left in the subbands above its live spectrum,
///     so the next granule can leave that region alone instead of recomputing and rewriting it.
///     `tail` is the subband index from which `overlap` is known to be positive zero;
///     `still` is the count of highest subbands in `out` that hold the exact silence pattern,
///     all positive zero except negative zero in the odd samples of odd subbands.
///     The derived `Clone`,
///     `Copy` and `Default` traits let the decoder copy it for the twin-channel
///     shortcut and start a channel at `tail = 0`,
///     `still = 0`.
///     Its siblings would be storing a boolean per subband or writing every output every time;
///     two `usize` values fit one record per channel and update in constant time.
/// Why:
///     Encoders low-pass most subbands,
///     so many granules end with a long run of all-zero lines at the top.
///     Remembering how far the overlap is zero and which top outputs are already the silence
///     pattern lets the next granule write only the changed region,
///     while every output bit still matches the scalar definition.
///     For example,
///     after a long granule whose live lines reach subband 10,
///     `tail` is 10 and `still` is 22,
///     meaning `overlap[10..32]` is positive zero and `out[10..32]` is already the silence pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Above = { tail: number; still: number };
/// ```
#[derive(Clone, Copy, Default)]
pub(crate) struct Above {
    /// What:
    ///     `tail: usize` is the lowest subband index from which `overlap` is all positive zero.
    ///     Its siblings are a `u8` or `u32`,
    ///     which would need casts to index the 32 subband blocks;
    ///     `usize` is the indexing type and `0..=32` fits without truncation.
    /// Why:
    ///     A granule with all-zero lines from subband `live` up leaves overlap zero from `live` up,
    ///     so the next granule's `quiet` only has to read and clear overlap below this index.
    ///     A default record starts at `0`,
    ///     claiming the whole overlap is zero as it is at decoder start.
    tail: usize,
    /// What:
    ///     `still: usize` is how many of the highest subbands of `out` already hold the silence
    ///     pattern that silence after silence produces:
    ///     positive zero everywhere except negative zero in the odd samples of odd subbands.
    ///     Its siblings are a per-subband bitmap or a start index;
    ///     one count works because the silent region is always the top contiguous run.
    /// Why:
    ///     The next `quiet` must rewrite only the subbands from `live` up to the start of this known region,
    ///     and the decoder can leave the rest untouched and still have every output defined.
    ///     For example,
    ///     a previous call with `live = 10` and `tail` at most 10 leaves `still = 22`,
    ///     so subbands 10 through 31 are known outputs from that call.
    still: usize,
}

/// What:
///     `hybrid_into` runs the hybrid IMDCT for one channel's granule into a caller-owned `out` array,
///     for a spectrum whose lines are positive zero from subband `live` up.
///     It updates `overlap` with the new 576-line tail,
///     updates `above` to describe the new silent top,
///     and guarantees all 576 slots of `out` are defined afterwards,
///     either written in this call or known from the previous call.
///     `live` is the subband index from which `lines` is all positive zero,
///     as computed by the caller after alias reduction;
///     `above` is the state shared with the previous granule of the same channel.
/// Why:
///     `decode/mod.rs::TransformState::granule_to_pcm` calls this for every granule instead of
///     allocating an output and resetting the silent-top state each time.
///     If `live` is below 32,
///     `quiet` writes the exact zero pattern for the silent top subbands from `live` up to the boundary that changed,
///     and the loop below only visits subbands `0..live`.
///     That skips the dot products and windowing of the silent top while keeping the bits exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function hybridInto(
///   gi: GranuleSideInfo, lines: Float32Array, live: number,
///   overlap: Float32Array, out: Float32Array, above: Above,
/// ): void {
///   quiet(gi, live, overlap, out, above);
///   for (let sb = 0; sb < Math.min(live, 32); sb++) { /* transform subband sb */ }
/// }
/// ```
pub(crate) fn hybrid_into(
    gi: &GranuleSideInfo,
    lines: &[f32; GRANULE_LINES],
    live: usize,
    overlap: &mut [f32; GRANULE_LINES],
    out: &mut [f32; GRANULE_LINES],
    above: &mut Above,
) {
    // What:
    //     `let simd = isa::use_simd();` asks the decode module's instruction-set gate once,
    //     returning a copied `bool`.
    //     `use_simd()` checks that the CPU has the SIMD instructions and that the test-only
    //     `MP3_ISA=scalar` override is not set in an `env-tuning` build.
    // Why:
    //     The answer is the same for every subband of the granule,
    //     so resolving it once here avoids repeated checks in the 32-subband loop and inside each
    //     kernel dispatch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const simd = useSimd();
    // ```
    let simd = isa::use_simd();
    // What:
    //     The `#[cfg(target_arch = "x86_64")] if simd { ... }` block enters `hybrid_avx` on x86-64
    //     when AVX is available and returns its result immediately.
    //     The `unsafe { hybrid_avx(...) }` call is wrapped with a SAFETY comment because
    //     `hybrid_avx` is compiled with `#[target_feature(enable = "avx")]`.
    //     The plain comment above the block explains why the target-feature boundary is at the whole
    //     granule: a target-feature function cannot inline into a caller that lacks the feature,
    //     so a per-subband call boundary would pay a real call for each long subband;
    //     putting the loop inside the AVX-compiled copy lets every kernel inline.
    //     NEON is baseline on AArch64, so that architecture never had this boundary.
    // Why:
    //     On x86-64 this gives the whole granule body an AVX-compiled copy where all the intrinsic
    //     kernels inline,
    //     and `use_simd()` truth is the exact condition under which those instructions are safe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isX86_64() && simd) {
    //   return hybridAvx(gi, lines, live, overlap, out, above);
    // }
    // ```
    // The `#[target_feature]` boundary sits HERE, once per granule, not inside the
    // subband loop: a target-feature function cannot inline into a caller that
    // lacks the feature, so calling `imdct36_avx` from the plain body paid a real
    // call per long subband (32 per granule). Entering an AVX-compiled copy of the
    // whole body lets the kernel inline (codec-vectorize-kernel: put the LOOP
    // inside the `#[target_feature]` function). NEON is baseline, so aarch64 never
    // had the boundary.
    #[cfg(target_arch = "x86_64")]
    if simd {
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        return unsafe { hybrid_avx(gi, lines, live, overlap, out, above) };
    }
    // What:
    //     `hybrid_impl(gi, lines, live, overlap, out, above, simd);` runs the common body in this
    //     function's own compilation,
    //     passing the resolved `simd` flag so the body can choose its kernels.
    //     There is no `return` before it because the call's unit result is the function's end.
    // Why:
    //     On every other architecture (and on x86-64 when `use_simd` is false) the plain body
    //     executes,
    //     and its `simd` parameter keeps the NEON, wasm or scalar choice correct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hybridImpl(gi, lines, live, overlap, out, above, simd);
    // ```
    hybrid_impl(gi, lines, live, overlap, out, above, simd);
}

/// What:
///     `hybrid_avx` is an AVX-compiled entry that calls `hybrid_impl` with `simd = true`.
///     On x86-64,
///     `#[target_feature(enable = "avx")]` lets the compiler compile the entire inlined
///     body and its kernel calls for AVX instructions.
/// Why:
///     The `#[inline(always)]` body contains calls to the AVX kernels;
///     compiling the loop inside a target-feature function is what lets those calls inline instead of
///     paying a non-inlined target-feature boundary per subband.
///
/// # Safety
///     The caller must have checked that AVX is available on the CPU,
///     because calling this function on a CPU without AVX would execute invalid instructions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hybridAvx(...args): void {
///   hybridImpl(...args, true);
/// }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn hybrid_avx(
    gi: &GranuleSideInfo,
    lines: &[f32; GRANULE_LINES],
    live: usize,
    overlap: &mut [f32; GRANULE_LINES],
    out: &mut [f32; GRANULE_LINES],
    above: &mut Above,
) {
    // What:
    //     `hybrid_impl(gi, lines, live, overlap, out, above, true);` runs the shared granule body
    //     with the SIMD flag set to true,
    //     inside this AVX-enabled function.
    // Why:
    //     Passing `true` selects the AVX whole-subband kernels in the inlined body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hybridImpl(gi, lines, live, overlap, out, above, true);
    // ```
    hybrid_impl(gi, lines, live, overlap, out, above, true);
}

/// What:
///     `quiet` writes the silent top subbands from `live` up through the part of the previous call's
///     state that may have changed,
///     updates `above` to the new silent-top description,
///     and clears the corresponding overlap entries to positive zero.
///     `LONG` is the 18-sample zero pattern of a long subband:
///     positive zero in samples 0..9 and negative zero in samples 9..18,
///     because the scalar transform's mirrored first half negates an accumulator of positive zero.
///     `FLIP` is the sign-bit mask for odd subbands:
///     row 0 is all zero,
///     and row 1 has bit 31 set in every odd sample index.
/// Why:
///     The transform of silent lines is deterministic:
///     every accumulator is positive zero,
///     every windowed first-half sample is positive zero except the mirrored positions 9..17,
///     which are negative zero,
///     every second-half sample is positive zero,
///     and odd subbands flip the sign of odd output samples.
///     Writing that pattern directly is cheaper than computing 18 dot products,
///     and because the pattern is exact bit for bit it preserves every zero sign that later overlap-adds can observe.
///     `hybrid_impl` says which zero each case produces:
///     `LONG` holds positive zero then negative zero in the second half of the first half,
///     and short subbands use all positive zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quiet(gi: GranuleSideInfo, live: number, overlap: Float32Array, out: Float32Array, above: Above): void {
///   // write silence pattern for subbands live..written, clear their overlap, update above
/// }
/// ```
#[allow(clippy::inline_always)] // compiled for its caller's lanes
#[inline(always)]
fn quiet(
    gi: &GranuleSideInfo,
    live: usize,
    overlap: &mut [f32; GRANULE_LINES],
    out: &mut [f32; GRANULE_LINES],
    above: &mut Above,
) {
    /// What:
    ///     `const LONG: [f32; SUBBAND_LINES]` is an 18-sample compile-time array holding the exact
    ///     silent long-block first-half pattern:
    ///     samples 0 through 8 are `+0.0` and samples 9 through 17 are `-0.0`.
    ///     Its siblings are building this array at run time or filling a buffer in two calls;
    ///     a `const` array has no runtime allocation and its loop runs at compile time.
    /// Why:
    ///     The scalar transform of all-zero long lines gives `acc = +0.0` for every output,
    ///     `samp[n] = +0.0 * win[n] = +0.0` for `n = 0..9`,
    ///     and `samp[17 - n] = -(+0.0) * win[17 - n] = -0.0` for `n = 0..9`,
    ///     which fills samples 9 through 17 with negative zero.
    ///     Adding the old overlap later can turn `+0.0 + -0.0` into `+0.0` and `-0.0 + -0.0` into `-0.0`,
    ///     so the exact sign of each slot matters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const LONG = [0,0,0,0,0,0,0,0,0, -0,-0,-0,-0,-0,-0,-0,-0,-0];
    /// ```
    const LONG: [f32; SUBBAND_LINES] = {
        // What:
        //     The constant expression creates `let mut z = [0.0; SUBBAND_LINES];` in the compiler
        //     and runs `while n < SUBBAND_LINES { z[n] = -0.0; n += 1; }` starting at `n = 9`,
        //     filling the second nine slots with negative zero.
        // Why:
        //     The constant evaluator can run a plain loop,
        //     and writing the rule as a loop makes the split at sample 9 explicit instead of nine
        //     repeated literals.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const z = new Array(18).fill(0);
        // for (let n = 9; n < 18; n++) z[n] = -0;
        // return z;
        // ```
        let mut z = [0.0; SUBBAND_LINES];
        let mut n = 9;
        while n < SUBBAND_LINES {
            z[n] = -0.0;
            n += 1;
        }
        // What:
        //     `z` is the block's value: an `[f32; 18]` array with the tail loop already run.
        // Why:
        //     A `const` block's value must be a value expression at the end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return z;
        // ```
        z
    };
    /// What:
    ///     `const FLIP: [[u32; SUBBAND_LINES]; 2]` is the compile-time sign-bit mask table:
    ///     row 0 is all zeros for even subbands,
    ///     and row 1 has `1 << 31` (the float sign bit) at every odd sample index 1,
    ///     3, ..., 17.
    ///     Its siblings are a `[u32; 18]` used only for odd subbands or storing `-0.0` floats;
    ///     the two-row integer table lets the loop select the mask by `sb & 1` without a branch
    ///     and XOR directly on the bits.
    /// Why:
    ///     Frequency inversion negates odd samples of odd subbands after the overlap-add;
    ///     applying the sign-bit mask after adding the old tail reproduces that negation for the
    ///     silent pattern without a floating-point unary minus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const FLIP = [
    ///   new Array(18).fill(0),
    ///   Array.from({ length: 18 }, (_, n) => n % 2 === 1 ? 0x80000000 : 0),
    /// ];
    /// ```
    const FLIP: [[u32; SUBBAND_LINES]; 2] = {
        // What:
        //     The constant expression makes `let mut f = [[0; 18]; 2];`,
        //     then `let mut n = 1; while n < 18 { f[1][n] = 1 << 31; n += 2; }` sets the sign bit
        //     in every odd slot of the odd-subband row.
        // Why:
        //     The two rows share one constant table and the odd slots get the exact IEEE `f32` sign
        //     bit, `0x8000_0000`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const f = [[0, ...], [0, ...]];
        // for (let n = 1; n < 18; n += 2) f[1][n] = 0x80000000;
        // return f;
        // ```
        let mut f = [[0; SUBBAND_LINES]; 2];
        let mut n = 1;
        while n < SUBBAND_LINES {
            f[1][n] = 1 << 31;
            n += 2;
        }
        // What:
        //     `f` is the constant table's value.
        // Why:
        //     The block ends by returning the filled mask table to the `const`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return f;
        // ```
        f
    };
    // What:
    //     `let short = gi.window_switching && gi.block_type == BlockType::Short;` asks whether the
    //     granule is a pure or mixed short block,
    //     using logical AND so both bits of the side information must agree.
    // Why:
    //     Short subbands, except the two long subbands of a mixed block,
    //     have a different silent sign pattern from long subbands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const short = gi.windowSwitching && gi.blockType === BlockType.Short;
    // ```
    let short = gi.window_switching && gi.block_type == BlockType::Short;
    // What:
    //     `let first_short = if gi.mixed_block { 2 } else { 0 };` chooses the first subband that
    //     follows the short window:
    //     a mixed block keeps the lowest two subbands long, so the short pattern starts at index 2,
    //     while a pure block starts short at index 0.
    // Why:
    //     The zero-pattern selection below compares `sb` with this number when choosing between the
    //     long and short zero arrays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstShort = gi.mixedBlock ? 2 : 0;
    // ```
    let first_short = if gi.mixed_block { 2 } else { 0 };
    // What:
    //     `let written = above.tail.max(SUBBANDS - above.still);` computes the exclusive end index
    //     of the subbands this call must write:
    //     the larger of the old zero-overlap start `above.tail` and the start of the old known
    //     silence region `SUBBANDS - above.still`.
    // Why:
    //     Subbands below `live` are handled by the transform loop,
    //     subbands from `live` to `written` need their silence pattern and zero tail written here,
    //     and subbands from `written` to 32 already hold the correct pattern from the previous call.
    //     For example,
    //     with `above.tail = 10`, `above.still = 22`, and `live = 12`,
    //     `written = max(10, 10) = 10`,
    //     so this call writes nothing above subband 12 because the previous call already wrote
    //     subbands 10..32.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = Math.max(above.tail, 32 - above.still);
    // ```
    let written = above.tail.max(SUBBANDS - above.still);
    // What:
    //     `let (tail_blocks, _) = overlap.as_chunks_mut::<SUBBAND_LINES>();` splits the 576-float
    //     overlap slice into a slice of 32 fixed-size 18-float chunks and a leftover slice,
    //     ignoring the leftover.
    //     `out.as_chunks_mut::<SUBBAND_LINES>()` does the same for `out`.
    //     `as_chunks_mut` is a slice method that gives compile-time chunk types `&mut [[f32; 18]]`,
    //     unlike `chunks_mut` which yields variable-length slices;
    //     the sibling `chunks_mut` would need a length check inside each block.
    // Why:
    //     Both arrays are exactly 32 subbands of 18 samples,
    //     so the chunked views let the loop work one subband block at a time with indices typed to
    //     the exact 18-sample width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tailBlocks = chunk18(overlap); // 32 chunks
    // const outBlocks = chunk18(out);     // 32 chunks
    // ```
    let (tail_blocks, _) = overlap.as_chunks_mut::<SUBBAND_LINES>();
    let (out_blocks, _) = out.as_chunks_mut::<SUBBAND_LINES>();
    // What:
    //     `for (sb, (tail_block, out_block)) in tail_blocks.iter_mut().zip(out_blocks).enumerate().take(written).skip(live)`
    //     walks subbands `live..written` in order.
    //     `.zip(out_blocks)` pairs each mutable overlap chunk with the matching output chunk;
    //     `.enumerate()` supplies the subband index `sb`;
    //     `.take(written)` stops at the written boundary;
    //     `.skip(live)` starts at the first silent subband.
    // Why:
    //     For each subband in this range the function computes the silence output from the old
    //     overlap tail and clears that tail to positive zero for the next granule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let sb = live; sb < written; sb++) {
    //   const tailBlock = overlapBlocks[sb];
    //   const outBlock = outBlocks[sb];
    // ```
    for (sb, (tail_block, out_block)) in tail_blocks
        .iter_mut()
        .zip(out_blocks)
        .enumerate()
        .take(written)
        .skip(live)
    {
        // What:
        //     `let flip = &FLIP[sb & 1];` borrows the sign-bit mask row for this subband's parity:
        //     row 0 for even subbands and row 1 for odd subbands.
        //     `sb & 1` is the low bit of the subband index and is 1 exactly for odd subbands.
        // Why:
        //     The same loop writes both even and odd subbands,
        //     and the borrow selects the correct frequency-inversion mask without a branch inside the
        //     sample loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const flip = FLIP[sb & 1];
        // ```
        let flip = &FLIP[sb & 1];
        // What:
        //     `let zero = if short && sb >= first_short { &[0.0; SUBBAND_LINES] } else { &LONG };`
        //     chooses the 18-float zero pattern for this subband:
        //     a short subband (short block and index at or above the first short subband) uses an
        //     all-positive-zero template,
        //     while a long subband uses `LONG` with negative zeros at indices 9..17.
        //     The temporary `&[0.0; 18]` is a reference to a constant all-zero array.
        // Why:
        //     The short transform sums windowed products into a positive-zeroed buffer with `+=`,
        //     so `+0.0 + -0.0` stays positive zero for every sample;
        //     a long transform negates the mirrored first half and keeps negative zero at 9..17.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const zero = short && sb >= firstShort ? positiveZero18 : LONG;
        // ```
        let zero = if short && sb >= first_short {
            &[0.0; SUBBAND_LINES]
        } else {
            &LONG
        };
        // What:
        //     `for n in 0..SUBBAND_LINES` walks all 18 samples of this silent subband.
        //     Each output slot becomes
        //     `f32::from_bits((zero[n] + tail_block[n]).to_bits() ^ flip[n])`:
        //     add the old tail to the zero template in `f32` arithmetic,
        //     read the resulting 32-bit pattern with `.to_bits()`,
        //     XOR it with the sign mask,
        //     and interpret the bits back as `f32` with `f32::from_bits`.
        // Why:
        //     Adding the old tail preserves the audible decay of the previous granule when its tail
        //     was nonzero,
        //     and XORing the odd mask performs the same frequency inversion as unary minus on odd
        //     samples of odd subbands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   for (let n = 0; n < 18; n++) {
        //     const bits = floatToBits(zero[n] + tailBlock[n]);
        //     outBlock[n] = bitsToFloat(bits ^ flip[n]);
        //   }
        // ```
        for n in 0..SUBBAND_LINES {
            out_block[n] = f32::from_bits((zero[n] + tail_block[n]).to_bits() ^ flip[n]);
        }
        // What:
        //     `tail_block.fill(0.0);` overwrites all 18 samples of the overlap chunk with positive
        //     zero.
        // Why:
        //     The next granule's overlap from this subband up must be positive zero,
        //     which is the invariant `above.tail` advertises.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   tailBlock.fill(0);
        // ```
        tail_block.fill(0.0);
    }
    // What:
    //     `above.still = SUBBANDS - above.tail.max(live).min(SUBBANDS);` updates the count of highest
    //     subbands in `out` that now hold the silence pattern:
    //     the earliest guaranteed silent start is `max(old_tail, live)`,
    //     clamped to 32,
    //     so the count is 32 minus that start.
    //     `above.tail = live;` records that `overlap` is positive zero from subband `live` up.
    // Why:
    //     After this call, subbands below `live` were transformed,
    //     subbands from `live` to `written` were written here,
    //     and subbands above `written` already held the exact silence pattern;
    //     from `max(old_tail, live)` up, every output and overlap is the silence pattern,
    //     so the next call can leave those subbands alone.
    //     The clamping with `.min(SUBBANDS)` keeps a caller that passes an out-of-range `live`
    //     from underflowing the subtraction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // above.still = 32 - Math.min(Math.max(above.tail, live), 32);
    // above.tail = live;
    // ```
    above.still = SUBBANDS - above.tail.max(live).min(SUBBANDS);
    above.tail = live;
}

/// What:
///     `hybrid_impl` is the shared hybrid IMDCT body:
///     it calls `quiet` for the silent top,
///     then walks subbands `0..live.min(SUBBANDS)`,
///     computing each subband's 36 windowed samples through the short scalar or AVX path,
///     or the long silent,
///     whole-subband SIMD or dot-product path,
///     and finally does overlap-add and frequency inversion.
///     `simd` carries the caller's kernel choice:
///     true means use the architecture's SIMD twin,
///     and false means forced scalar.
///     On x86-64 only `hybrid_avx` passes true,
///     because the `target_feature` entry must compile this body with AVX enabled.
/// Why:
///     The body is marked `#[inline(always)]` so `hybrid_avx` can inline it and then inline the AVX kernels inside it;
///     the non-x86 SIMD paths call their NEON or wasm whole-subband kernels directly.
///     The two-level branch structure keeps the long and short formulas next to their exact
///     symmetries and zero-sign rules,
///     while the whole-subband kernels stay in their own files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hybridImpl(
///   gi: GranuleSideInfo, lines: Float32Array, live: number,
///   overlap: Float32Array, out: Float32Array, above: Above, simd: boolean,
/// ): void {
///   quiet(gi, live, overlap, out, above);
///   for (let sb = 0; sb < Math.min(live, 32); sb++) { /* transform and overlap-add */ }
/// }
/// ```
// Load-bearing: the body must inline INTO the `#[target_feature]` entry so the
// kernels inline with it (docs/plans/mp3-kernel-ledger.md, brick 4).
#[allow(clippy::inline_always)]
#[inline(always)]
pub(super) fn hybrid_impl(
    gi: &GranuleSideInfo,
    lines: &[f32; GRANULE_LINES],
    live: usize,
    overlap: &mut [f32; GRANULE_LINES],
    out: &mut [f32; GRANULE_LINES],
    above: &mut Above,
    simd: bool,
) {
    // What:
    //     `let t = kernels();` borrows the cached `Kernels` bundle,
    //     containing the long and short cosine tables and the four window rows.
    // Why:
    //     Every subband of this granule reads those tables,
    //     so one borrowed reference avoids looking them up again per subband.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t = kernels();
    // ```
    let t = kernels();
    // What:
    //     `let is_short = gi.window_switching && gi.block_type == BlockType::Short;`
    //     is true when window switching is on and the block type field says Short.
    // Why:
    //     Short blocks use three 12-point transforms,
    //     while Long, Start and Stop use one 36-point transform, except that a mixed block's lowest
    //     two subbands stay long;
    //     this flag drives that choice for every subband.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isShort = gi.windowSwitching && gi.blockType === BlockType.Short;
    // ```
    let is_short = gi.window_switching && gi.block_type == BlockType::Short;
    // What:
    //     `quiet(gi, live, overlap, out, above);` fills the silent top subbands from `live` up and
    //     updates the silent-top record before the active loop runs.
    // Why:
    //     Every output slot must be defined after the call,
    //     even slots for subbands the loop below never visits because their lines are zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // quiet(gi, live, overlap, out, above);
    // ```
    quiet(gi, live, overlap, out, above);
    // What:
    //     `for sb in 0..live.min(SUBBANDS)` walks the subbands that may contain nonzero lines,
    //     indexing the loop variable `sb` from 0 up to the smaller of `live` and 32.
    // Why:
    //     Subbands beyond `live` were just handled by `quiet`,
    //     and clamping to `SUBBANDS` keeps a larger caller value from indexing beyond the arrays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let sb = 0; sb < Math.min(live, 32); sb++) {
    // ```
    for sb in 0..live.min(SUBBANDS) {
        // What:
        //     `let base = sb * SUBBAND_LINES;` computes the first line index of subband `sb`
        //     in the 576-line granule arrays.
        // Why:
        //     Every array slice for this subband starts at `base` and is 18 samples wide,
        //     so one multiplication names the offset once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const base = sb * SUBBAND_LINES;
        // ```
        let base = sb * SUBBAND_LINES;
        // What:
        //     `let mut samp: [f32; 36];` declares a local array of 36 `f32` samples that will hold
        //     the windowed transform output:
        //     first 18 samples for the overlap-add output,
        //     second 18 for the next overlap.
        //     It is declared without an initializer and filled by whichever branch runs below;
        //     the branches that write straight into `out` and `continue` do not read it.
        // Why:
        //     Both the short and long paths need the same 36-sample windowed block before the common
        //     overlap-add and frequency-inversion code;
        //     keeping it outside the branch lets that code run once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   let samp: number[];
        // ```
        let mut samp: [f32; 36];
        // What:
        //     `let short_here = is_short && !(gi.mixed_block && sb < 2);` is true for a short
        //     subband:
        //     a short block that is either not mixed or is above the lowest two subbands.
        // Why:
        //     A mixed block keeps subbands 0 and 1 on the long transform even though its other 30
        //     subbands use short windows;
        //     this single condition steers those two subbands to the long branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const shortHere = isShort && !(gi.mixedBlock && sb < 2);
        // ```
        let short_here = is_short && !(gi.mixed_block && sb < 2);
        // What:
        //     `if short_here { ... } else { ... }` chooses the three 12-point short transform for
        //     short subbands and the 36-point long transform for all other subbands.
        // Why:
        //     The two formulas produce the same 36-sample windowed block layout but use different
        //     cosine tables, window shapes and kernel paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   if (shortHere) {
        //     // three 12-point transforms
        //   } else {
        //     // one 36-point transform
        //   }
        // ```
        if short_here {
            // What:
            //     On x86-64, `if simd` takes the AVX short-subband path:
            //     `let l: &[f32; 18] = lines[base..base + 18].try_into().expect("18 lines");`
            //     borrows the 18 lines as a fixed-size slice reference,
            //     `let ov` and `let o` borrow the matching 18-sample slices from `overlap` and `out`,
            //     and then `unsafe { short_subband_avx(l, t, ov, o, sb & 1 == 1) }` runs the whole
            //     short subband in AVX and `continue`s to the next subband.
            //     `try_into()` converts the variable-length slice reference into `&[f32; 18]`;
            //     `.expect("18 lines")` unwraps the success case and would panic with that message if
            //     the range were ever not 18 elements long;
            //     the range `base..base + 18` is always inside the 576-float arrays because `sb < 32`.
            //     The `&mut` slice borrows are the exclusive references the kernel writes through.
            // Why:
            //     The AVX kernel needs fixed-size references to remove bounds checks and to run all
            //     three short transforms without writing intermediate samples to memory;
            //     `continue` skips the scalar short loop and the common overlap-add because the kernel
            //     already did both.
            //     The last argument `sb & 1 == 1` enables frequency inversion for odd subbands.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //     if (simdOnX86_64) {
            //       shortSubbandAvx(lines.slice(base, base + 18), t, overlap.slice(base, base + 18), out.slice(base, base + 18), sb % 2 === 1);
            //       continue;
            //     }
            // ```
            #[cfg(target_arch = "x86_64")]
            if simd {
                let l: &[f32; 18] = lines[base..base + 18].try_into().expect("18 lines");
                let ov: &mut [f32; 18] = (&mut overlap[base..base + 18])
                    .try_into()
                    .expect("18 lines");
                let o: &mut [f32; 18] = (&mut out[base..base + 18]).try_into().expect("18 lines");
                // SAFETY: `simd` came from `use_simd()`, which on x86_64 means AVX.
                unsafe { short_subband_avx(l, t, ov, o, sb & 1 == 1) };
                continue;
            }
            // What:
            //     `samp = [0f32; 36];` resets the 36-sample block to positive zero before summing the
            //     three short windows into it.
            // Why:
            //     Each short window contributes 12 windowed samples overlapping its neighbors by 6,
            //     and the scalar loop adds them into this zeroed buffer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //     samp = new Array(36).fill(0);
            // ```
            samp = [0f32; 36];
            // What:
            //     `for w in 0..3` walks the three short windows of a short block.
            //     Each window `w` reads frequency lines `w + 3 * k` for `k = 0..6`
            //     and contributes its 12 samples starting at sample `6 + w * 6` of the 36-sample
            //     block.
            // Why:
            //     The encoder interleaved the 18 subband lines across the three short transforms by
            //     stride 3;
            //     summing the windowed short outputs at 6-sample spacing produces the full 36-sample
            //     block.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //     for (let w = 0; w < 3; w++) {
            // ```
            for w in 0..3 {
                // What:
                //     `let mut y = [0f32; 12];` allocates one 12-sample windowed short transform
                //     output, starting at positive zero and filled by the two mirror loops below.
                // Why:
                //     The transform's 12 outputs are then added into `samp` at the offset for window
                //     `w`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //       let y = new Array(12).fill(0);
                // ```
                let mut y = [0f32; 12];
                // What:
                //     `for n in 0..3` walks the first three short outputs.
                //     `let mut acc = 0f32;` starts an accumulator at positive zero;
                //     `for k in 0..6 { acc += lines[base + w + 3 * k] * t.cos12[n][k]; }` sums the
                //     six frequency-line products in `k` order;
                //     `y[n] = acc * t.win_short[n];` stores the windowed output,
                //     and `y[5 - n] = -acc * t.win_short[5 - n];` stores its mirror with a minus on
                //     `acc`.
                //     This uses the short cosine table's exact antisymmetry
                //     `cos12[5 - n][k] == -cos12[n][k]`,
                //     so outputs 3, 4 and 5 need no second dot product.
                // Why:
                //     The 12-point inverse MDCT for these three outputs costs three dot products,
                //     and the mirror rule cuts the table work in half while keeping the exact float
                //     sign because negation and multiplication distribute exactly in IEEE arithmetic.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //       for (let n = 0; n < 3; n++) {
                //         let acc = 0;
                //         for (let k = 0; k < 6; k++) acc += lines[base + w + 3 * k] * t.cos12[n][k];
                //         y[n] = acc * t.winShort[n];
                //         y[5 - n] = -acc * t.winShort[5 - n];
                //       }
                // ```
                for n in 0..3 {
                    let mut acc = 0f32;
                    for k in 0..6 {
                        acc += lines[base + w + 3 * k] * t.cos12[n][k];
                    }
                    y[n] = acc * t.win_short[n];
                    y[5 - n] = -acc * t.win_short[5 - n];
                }
                // What:
                //     `for n in 6..9` walks the other three independent short outputs.
                //     It sums `acc` over the same six lines and `t.cos12[n][k]`,
                //     stores `y[n] = acc * t.win_short[n]`,
                //     and stores the second-half mirror
                //     `y[17 - n] = acc * t.win_short[17 - n]` with no minus sign.
                //     This uses the exact symmetry `cos12[17 - n][k] == cos12[n][k]`,
                //     so outputs 9, 10 and 11 reuse outputs 8, 7 and 6.
                // Why:
                //     The remaining 6 of the 12 transform outputs need only three more dot products,
                //     and the symmetry has the same sign,
                //     matching the scalar short transform bit for bit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //       for (let n = 6; n < 9; n++) {
                //         let acc = 0;
                //         for (let k = 0; k < 6; k++) acc += lines[base + w + 3 * k] * t.cos12[n][k];
                //         y[n] = acc * t.winShort[n];
                //         y[17 - n] = acc * t.winShort[17 - n];
                //       }
                // ```
                for n in 6..9 {
                    let mut acc = 0f32;
                    for k in 0..6 {
                        acc += lines[base + w + 3 * k] * t.cos12[n][k];
                    }
                    y[n] = acc * t.win_short[n];
                    y[17 - n] = acc * t.win_short[17 - n];
                }
                // What:
                //     `for n in 0..12 { samp[6 + w * 6 + n] += y[n]; }` adds all 12 windowed samples
                //     of window `w` into `samp` starting at sample `6 + w * 6`.
                //     So window 0 fills samples 6..18,
                //     window 1 adds to samples 12..24,
                //     window 2 adds to samples 18..30;
                //     samples 0..6 and 30..36 stay positive zero.
                // Why:
                //     This is the short-block overlap-add placement:
                //     each consecutive pair of short windows overlaps by 6 samples and sums into one
                //     36-sample block whose first and last 6 samples are zero.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //       for (let n = 0; n < 12; n++) samp[6 + w * 6 + n] += y[n];
                //     }
                // ```
                for n in 0..12 {
                    samp[6 + w * 6 + n] += y[n];
                }
            }
        } else {
            // What:
            //     `let wt = if gi.mixed_block && sb < 2 { 0 } else { match gi.block_type { BlockType::Start => 1, BlockType::Stop => 3, _ => 0 } };`
            //     picks the window row index:
            //     row 0 for Long or for a mixed block's lowest two subbands,
            //     row 1 for Start,
            //     row 3 for Stop,
            //     and row 0 as the fallback.
            //     The plain comment above records that the mixed flag on any window-switching block
            //     makes its two lowest subbands use the normal window,
            //     per ISO 11172-3 2.4.2.7 and FFmpeg's `win_idx = switch_point && j < 2 ? 0 :
            //     block_type`;
            //     without that rule a Start or Stop block with the flag set put its start or stop
            //     window on subbands 0 and 1, which the ISO test stream `l3-si_block` penalizes as
            //     error in subbands 0 and 1.
            // Why:
            //     The window row must match the block transition:
            //     Start fades long to short, Stop fades short to long, and Long is used inside either
            //     long stretch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //     const wt = gi.mixedBlock && sb < 2 ? 0
            //       : gi.blockType === BlockType.Start ? 1
            //       : gi.blockType === BlockType.Stop ? 3 : 0;
            // ```
            // The mixed flag is not exclusive to short blocks: on ANY
            // window-switching block its two lowest subbands use the NORMAL window
            // (ISO 11172-3 2.4.2.7; FFmpeg `win_idx = switch_point && j < 2 ? 0 :
            // block_type`). A Start/Stop block with the flag set put its start/stop
            // window on subbands 0..1 -- ISO l3-si_block, all error in subband 0-1.
            let wt = if gi.mixed_block && sb < 2 {
                0
            } else {
                match gi.block_type {
                    BlockType::Start => 1,
                    BlockType::Stop => 3,
                    _ => 0,
                }
            };
            // What:
            //     `if silent(lines[base..base + 18].try_into().expect("18 lines"))` borrows the 18
            //     lines as a fixed-size reference and asks the shared check whether they are all
            //     zero.
            //     When true, `samp = [0f32; 36];` zeroes the block and `samp[9..18].fill(-0.0);`
            //     fills the second half of the first 18 samples with negative zero.
            //     The **D21** comment above states the exact reason:
            //     lines of either zero sign give every accumulator positive zero because
            //     `+0 + ±0 == +0` under round-to-nearest,
            //     so the windowed samples are positive zero except the negated mirror positions
            //     17 - n for n < 9,
            //     which are negative zero,
            //     and the second-half tail is positive zero.
            //     Writing that pattern is bit-identical to computing it on every kernel twin,
            //     pinned by `hybrid_matches_reference_bitwise` whose granules carry silent subbands of
            //     both zero signs.
            // Why:
            //     Encoders low-pass the top subbands, so nearly every long granule has silent subbands
            //     whose 18 dot products and window multiplies can be skipped without changing any bit.
            //     For an all-zero long subband,
            //     `samp[0..9]` is `+0.0`,
            //     `samp[9..18]` is `-0.0`,
            //     and `samp[18..36]` is `+0.0`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            //     if (silent(lines.slice(base, base + 18))) {
            //       samp = new Array(36).fill(0);
            //       for (let n = 9; n < 18; n++) samp[n] = -0;
            //     } else {
            // ```
            // The **D21** rule says a silent subband costs no dot products. Lines that are all
            // ±0.0 give every accumulator exactly +0.0 (`+0 + ±0 == +0` under
            // round-to-nearest), so the windowed samples are +0.0 except the negated
            // mirror `17 - n` (n < 9), which is -0.0; the tail becomes +0.0. Writing
            // that pattern is bit-identical to computing it, on every kernel twin
            // (pinned by `hybrid_matches_reference_bitwise`, whose granules carry
            // silent subbands of both zero signs). Encoders low-pass, so the top
            // subbands are silent in nearly every long granule.
            if silent(lines[base..base + 18].try_into().expect("18 lines")) {
                samp = [0f32; 36];
                samp[9..18].fill(-0.0);
            } else {
                // What:
                //     The **D3** comment records that the long cosine table has two bit-exact
                //     symmetries:
                //     `cos36[17 - n][k] == -cos36[n][k]` for the first half,
                //     and `cos36[53 - n][k] == +cos36[n][k]` for the second half.
                //     Because IEEE multiplication and round-to-nearest-even are sign-symmetric,
                //     the sum of `lines[k] * (-c[k])` is exactly the negation of the sum of
                //     `lines[k] * c[k]`,
                //     so computing only the 18 rows in `IMDCT_N` gives all 36 output samples
                //     bit-identically,
                //     cutting 36 by 18 multiplies down to 18 by 18.
                //     The **D6** part records that those 18 dot products run with the output index as
                //     the SIMD lane,
                //     so each output still accumulates over `k` in the original order and stays
                //     bit-identical rather than merely close.
                // Why:
                //     Half the dot products are free,
                //     and keeping the lane order over `k` preserves every rounded bit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     // D3: compute 18 rows, mirror the other 18.
                //     // D6: lane = output, k accumulates in order.
                // ```
                // The **D3** rule says half the dot products are free. The kernel has two exact
                // symmetries, and they hold BIT-EXACTLY in the stored f32 tables
                // (pinned by `imdct_kernel_symmetries_are_bit_exact`):
                //
                //   cos36[17−n][k] == −cos36[n][k]   (first half, antisymmetric)
                //   cos36[53−n][k] == +cos36[n][k]   (second half, symmetric)
                //
                // Because IEEE multiplication and round-to-nearest-even are both
                // sign-symmetric, `Σ lines[k]·(−c[k])` is EXACTLY `−Σ lines[k]·c[k]`.
                // So the mirrored output is bit-identical to computing its own dot
                // product, not an approximation of it: 36×18 MACs become 18×18.
                //
                // The **D6** rule says those 18 dot products now run 8-wide with the OUTPUT index
                // as the lane, so each still accumulates over `k` in the original
                // order and the result is bit-identical (not merely close).
                // What:
                //     On x86-64 with SIMD, the next three statements borrow this subband's
                //     18 lines, 18 overlap samples and 18 output samples as fixed-size references
                //     using `try_into().expect("18 lines")`,
                //     then `unsafe { long_subband_avx(l, &t.win[wt], ov, o, sb & 1 == 1) }` runs
                //     the whole long subband in AVX with the chosen window row and `continue`s
                //     to the next subband.
                // Why:
                //     This is the shipping x86-64 long path:
                //     the kernel performs the dot products, window, mirrors, overlap-add and
                //     frequency inversion in registers,
                //     and `continue` skips the scalar `samp` buffer and common overlap code below.
                //     The SAFETY comment records that `simd` came from `use_simd()`, which on
                //     x86-64 means AVX is available.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     if (simd) {
                //       longSubbandAvx(lines.slice(base, base + 18), t.win[wt], overlap.slice(base, base + 18), out.slice(base, base + 18), sb % 2 === 1);
                //       continue;
                //     }
                // ```
                #[cfg(target_arch = "x86_64")]
                if simd {
                    let l: &[f32; 18] = lines[base..base + 18].try_into().expect("18 lines");
                    let ov: &mut [f32; 18] = (&mut overlap[base..base + 18])
                        .try_into()
                        .expect("18 lines");
                    let o: &mut [f32; 18] =
                        (&mut out[base..base + 18]).try_into().expect("18 lines");
                    // SAFETY: `simd` came from `use_simd()`, which on x86_64 means AVX.
                    unsafe { long_subband_avx(l, &t.win[wt], ov, o, sb & 1 == 1) };
                    continue;
                }
                // What:
                //     On AArch64 and wasm32 with SIMD, `if simd { ... }` borrows the same three
                //     18-sample slices,
                //     selects `long_subband_neon` or `long_subband_wasm` through a compile-time local
                //     `use ... as long_subband` alias,
                //     and calls the whole-subband kernel with the chosen window and odd flag before
                //     `continue`.
                //     The inner `use` statements are compiled only on their own architecture;
                //     `#[cfg]` keeps the other alias out of the file.
                // Why:
                //     NEON and wasm get the same whole-subband register path as AVX,
                //     and the local alias lets one call site name both twins.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     if (simd) {
                //       longSubbandNeonOrWasm(lines.slice(base, base + 18), t.win[wt], overlap.slice(base, base + 18), out.slice(base, base + 18), sb % 2 === 1);
                //       continue;
                //     }
                // ```
                #[cfg(any(
                    target_arch = "aarch64",
                    all(target_arch = "wasm32", target_feature = "simd128")
                ))]
                if simd {
                    /// What:
                    ///     `use super::long_subband_simd_kernels::long_subband_neon as long_subband;`
                    ///     imports the AArch64 NEON kernel under the local name `long_subband` on AArch64 builds.
                    ///     Its siblings are the wasm alias and the direct import path;
                    ///     only AArch64 compiles it because of the `#[cfg]` below.
                    /// Why:
                    ///     One `long_subband` call below reaches the architecture's twin without naming
                    ///     both function names.
                    ///
                    /// In TS you'd write (pseudocode):
                    /// ```ts
                    /// // import { longSubbandNeon as longSubband } from './long_subband_simd_kernels.ts';
                    /// ```
                    #[cfg(target_arch = "aarch64")]
                    use super::long_subband_simd_kernels::long_subband_neon as long_subband;
                    /// What:
                    ///     The wasm counterpart imports `long_subband_wasm` under the same local name
                    ///     on wasm32 SIMD builds.
                    /// Why:
                    ///     It keeps the single `long_subband(...)` call below working on both architectures.
                    ///
                    /// In TS you'd write (pseudocode):
                    /// ```ts
                    /// // import { longSubbandWasm as longSubband } from './long_subband_simd_kernels.ts';
                    /// ```
                    #[cfg(target_arch = "wasm32")]
                    use super::long_subband_simd_kernels::long_subband_wasm as long_subband;
                    let l: &[f32; 18] = lines[base..base + 18].try_into().expect("18 lines");
                    let ov: &mut [f32; 18] = (&mut overlap[base..base + 18])
                        .try_into()
                        .expect("18 lines");
                    let o: &mut [f32; 18] =
                        (&mut out[base..base + 18]).try_into().expect("18 lines");
                    // SAFETY: NEON is baseline on AArch64 and `simd128` a compile-time
                    // feature on wasm32.
                    unsafe { long_subband(l, &t.win[wt], ov, o, sb & 1 == 1) };
                    continue;
                }
                // What:
                //     The scalar and dot-product fallback starts a fresh `samp = [0f32; 36];` block and
                //     a 24-float `dp` array for the direct dot products.
                //     `if simd` calls `unsafe { imdct36_simd(&lines[base..base + 18], &mut dp) }` with a
                //     SAFETY comment that `simd` came from `use_simd()`,
                //     and the `else` calls `imdct36_scalar(&lines[base..base + 18], &mut dp)`.
                //     `dp` receives 18 meaningful outputs in `IMDCT_N` order plus 6 padding lanes.
                // Why:
                //     The fallback keeps the decoder correct on CPUs without a whole-subband kernel and
                //     when `MP3_ISA=scalar` forces the scalar arm;
                //     the same code also serves as the oracle pinned by the tests.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     samp = new Array(36).fill(0);
                //     const dp = new Array(24).fill(0);
                //     if (simd) imdct36Simd(lines.slice(base, base + 18), dp);
                //     else imdct36Scalar(lines.slice(base, base + 18), dp);
                // ```
                samp = [0f32; 36];
                // What:
                //     `let mut dp = [0f32; 24];` allocates the 24-float dot-product result array
                //     that receives 18 meaningful values plus 6 padding lanes.
                // Why:
                //     Both the SIMD and scalar dot-product functions write this same layout so the
                //     window loop below reads one uniform array.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     const dp = new Array(24).fill(0);
                // ```
                let mut dp = [0f32; 24];
                // What:
                //     `if simd` calls the architecture's SIMD dot-product oracle through
                //     `unsafe { imdct36_simd(&lines[base..base + 18], &mut dp) }`;
                //     the `else` calls `imdct36_scalar(&lines[base..base + 18], &mut dp)`.
                //     The SAFETY comment records that `simd` came from `use_simd()` before the loop.
                // Why:
                //     On builds without a whole-subband kernel, or with the scalar override active,
                //     this chooses the fastest correct dot-product implementation while keeping the
                //     same results.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     if (simd) imdct36Simd(lines.slice(base, base + 18), dp);
                //     else imdct36Scalar(lines.slice(base, base + 18), dp);
                // ```
                if simd {
                    // SAFETY: `simd` came from `use_simd()` before the loop.
                    unsafe { imdct36_simd(&lines[base..base + 18], &mut dp) };
                } else {
                    imdct36_scalar(&lines[base..base + 18], &mut dp);
                }
                // What:
                //     `for (j, &n) in IMDCT_N.iter().enumerate()` walks the 18 chosen output rows,
                //     pairing transposed dot-product index `j` with original row `n`.
                //     `let acc = dp[j];` copies that row's sum.
                //     If `n < 9`, it writes `samp[n] = acc * t.win[wt][n]` and its first-half mirror
                //     `samp[17 - n] = -acc * t.win[wt][17 - n]`;
                //     otherwise (for `n` in 18..27) it writes `samp[n] = acc * t.win[wt][n]` and its
                //     second-half mirror `samp[53 - n] = acc * t.win[wt][53 - n]`.
                //     For example, `n = 0` fills samples 0 and 17 with the opposite sign,
                //     and `n = 18` fills samples 18 and 35 with the same sign;
                //     the 18 entries cover all 36 samples.
                // Why:
                //     This applies the selected window and expands the 18 computed dot products into the
                //     full 36-sample block using the two exact sign symmetries of the cosine table,
                //     with the same operations and signs as the comment above.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                //     for (let j = 0; j < 18; j++) {
                //       const n = IMDCT_N[j];
                //       const acc = dp[j];
                //       if (n < 9) {
                //         samp[n] = acc * t.win[wt][n];
                //         samp[17 - n] = -acc * t.win[wt][17 - n];
                //       } else {
                //         samp[n] = acc * t.win[wt][n];
                //         samp[53 - n] = acc * t.win[wt][53 - n];
                //       }
                //     }
                // ```
                for (j, &n) in IMDCT_N.iter().enumerate() {
                    let acc = dp[j];
                    if n < 9 {
                        samp[n] = acc * t.win[wt][n];
                        samp[17 - n] = -acc * t.win[wt][17 - n];
                    } else {
                        samp[n] = acc * t.win[wt][n];
                        samp[53 - n] = acc * t.win[wt][53 - n];
                    }
                }
            }
        }

        // What:
        //     `for n in 0..18` walks the common first 18 samples in order:
        //     `out[base + n] = samp[n] + overlap[base + n];` adds the saved tail to the windowed
        //     first half, writing through `out`;
        //     then `overlap[base + n] = samp[n + 18];` stores the windowed second half as the next
        //     granule's tail.
        // Why:
        //     The scalar definition's overlap-add is `samp[n] + overlap[n]` for the first half and
        //     `samp[n + 18]` for the new overlap;
        //     doing it in this one loop works for both short and long scalar branches,
        //     while the whole-subband kernels have already done the same steps inside registers and
        //     `continue`d before reaching here.
        // Gotcha:
        //     The addition order is `samp` first and `overlap` second;
        //     swapping addends is exact for ordinary floats but could change NaN payload propagation,
        //     and the bitwise tests compare NaN apart from payload but keep this operation order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let n = 0; n < 18; n++) {
        //   out[base + n] = samp[n] + overlap[base + n];
        //   overlap[base + n] = samp[n + 18];
        // }
        // ```
        for n in 0..18 {
            out[base + n] = samp[n] + overlap[base + n];
            overlap[base + n] = samp[n + 18];
        }
        // What:
        //     `if sb & 1 == 1 { let mut i = 1; while i < 18 { out[base + i] = -out[base + i]; i += 2; } }`
        //     walks odd indices 1, 3, ..., 17 of `out[base..base + 18]` and negates each sample,
        //     but only when the subband index `sb` is odd.
        // Why:
        //     Frequency inversion for odd subbands flips the sign of odd time samples after
        //     overlap-add,
        //     aligning the band with the synthesis filterbank and the next alias-reduction stage.
        //     The `while` loop steps by two so it visits only odd sample positions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sb % 2 === 1) {
        //   for (let i = 1; i < 18; i += 2) out[base + i] = -out[base + i];
        // }
        // ```
        if sb & 1 == 1 {
            let mut i = 1;
            while i < 18 {
                out[base + i] = -out[base + i];
                i += 2;
            }
        }
    }
}
