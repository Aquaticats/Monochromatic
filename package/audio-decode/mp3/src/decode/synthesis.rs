//! What:
//!     Hybrid synthesis stage 2:
//!     the polyphase synthesis filterbank that turns
//!     the 32 frequency bands of an MPEG audio frame back into one line of PCM samples.
//!     Before this stage the decoder has already split the sound into 32 bands from low to high;
//!     these files mix those bands back into the samples a speaker plays.
//! Why:
//!     The MPEG audio format codes 32 subbands per time slot because each band can be quantised on its own;
//!     a listener needs one sample stream at the end,
//!     and that conversion is the same fixed 32-band filterbank for Layers I,
//!     II and III,
//!     so it lives here once.
//!
//! # What the sound looks like when it arrives
//!
//!     A granule gives 18 time slots, called passes in this file,
//!     and each pass holds 32 numbers:
//!     one amplitude for each band,
//!     band 0 the lowest frequencies and band 31 the highest.
//!     One pass becomes 32 PCM samples,
//!     so an 18-pass granule becomes 576 samples,
//!     which at 44,100 samples a second is about 13 milliseconds of sound.
//!     For a 1 kHz tone at 44,100 samples a second the period is about 44 samples,
//!     and most of its energy sits in band 1 (the bands are about
//!     44,100 / 64 = 689 Hz wide):
//!     a pass of that tone looks roughly like `[0.0, 1.0, 0.0, ..., 0.0]`.
//!
//! # Step 1: the cosine matrixing (32 bands to 64 history values)
//!
//!     The standard's matrixing defines 64 history values
//!     `V[i] = sum over k of cos((16 + i) * (2k + 1) * pi / 64) * s[k]`,
//!     for `i` from 0 to 63,
//!     where `s[k]` is band `k`'s value in this pass.
//!     In words: every history value is a weighted sum of the 32 band values,
//!     with 32 of the 64 weights being cosine values at fixed angles
//!     (that table is what `N[i][k]` means in the standard's description).
//!     The matrix has two exact symmetries,
//!     which `matrixing_fast` uses to do 512 multiplications instead of 2,048:
//!     inside one sum the term for band `31 - k` is the term for band `k`
//!     multiplied by `(-1)^m`,
//!     where `m = 16 + i`,
//!     and across `i` the 64 rows are signed copies of only 32 distinct sums.
//!     A worked example in numbers:
//!     if a pass has 1.0 in band 1 and 0.0 in every other band,
//!     then `V[0] = cos(16 * 3 * pi / 64) = cos(0.75 pi) = -0.7071`,
//!     `V[16] = cos(32 * 3 * pi / 64) = cos(1.5 pi) = 0`,
//!     and `V[32] = cos(48 * 3 * pi / 64) = cos(2.25 pi) = 0.7071`.
//!     The 64 new values are pushed into a 1,024-value history ring `V[]`
//!     that keeps the last 16 passes (16 times 64 values).
//!
//! # Step 2: the 512-tap window sum (history to 32 samples)
//!
//!     Each of the 32 output samples `j` of this pass is a sum of 16 products:
//!     `sum over i from 0 to 7 of V[128 i + j] * D[64 i + j]
//!     plus V[128 i + 96 + j] * D[64 i + 32 + j]`,
//!     with `V[0]` the newest history value.
//!     In words: the newest history plus 15 older slices are each multiplied by
//!     the standard's 512 window weights `D[]` and summed,
//!     which makes every output sample a smooth blend of the recent band values
//!     so the 32 bands join without clicks at their edges.
//!     A worked example in numbers:
//!     if the newest 64 history values are all zero except `V[1] = 1.0`,
//!     then output sample 1 of this pass is
//!     `1.0 * D[1] = 1.0 * -0.000015259 = -0.000015259`
//!     (the first entries of `D[]` are in `synth_window.rs`),
//!     and the other 31 output samples are zero.
//!     The window table `D[]` is the same 512 numbers for every pass;
//!     `synth_window.rs` holds the table and explains it once,
//!     and this module reads it as `SYNTH_D`.
//!
//! # How the arithmetic is arranged for speed
//!
//!     The straightforward sums above are the truth every faster version is
//!     checked against.
//!     `scalar.rs` holds those plain loops;
//!     `x86_64.rs`,
//!     `aarch64.rs` and `wasm32.rs` hold vector-instruction twins that produce the
//!     same bits by keeping each output in its own lane and adding its terms in
//!     the same order;
//!     `batched_passes.rs` runs four passes at once on NEON and WebAssembly SIMD;
//!     `layer_one.rs` feeds Layer I's twelve-slot frames through the same maths;
//!     and `dct32.rs` groups the cosine matrixing the way FFmpeg's `dct32` does
//!     on AArch64,
//!     which changes only rounding (within one signed 16-bit sample step).
//!     This file keeps the entry points the decoders call,
//!     the circular history ring and the dispatch to the fastest kernel present.
//!     The ring is circular rather than shifted: advancing the history by 64 values
//!     is a change of one index `head`,
//!     not a move of 960 numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function polyphase(time: Float32Array, fifo: Float32Array): Float32Array;
//! export function polyphaseInto(time: Float32Array, fifo: Float32Array, head: number, out: Float32Array): void;
//! export function polyphaseBlocks(blocks: Float32Array[], fifo: Float32Array, pcm: Float32Array, stride: number): void;
//! export function polyphaseStereo(time: [Float32Array, Float32Array], fifo: [Float32Array, Float32Array], out: Float32Array): void;
//! ```

/// What:
///     `MaybeUninit` is Rust's wrapper for memory that has room for a value but has not been given one yet,
///     so writing a fresh sample through a pointer to it does not drop an old value.
///     Its siblings `f32` (always holds a number) and `Option<f32>` (holds a
///     number or `None`) differ in that reading uninitialised memory is unsafe;
///     the kernels here write every slot before anyone reads it.
/// Why:
///     The decoder appends a granule into a buffer it just reserved,
///     and zeroing those 576 or 1,152 slots first cost stores that nothing read;
///     a `MaybeUninit` slice lets the kernels write each sample once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing to import: TypeScript arrays are always initialised.
/// // A Float32Array arrives allocated and zero-filled.
/// ```
use std::mem::MaybeUninit;

/// What:
///     `SYNTH_D` is the standard's 512 window weights `D[]` from ISO/IEC 11172-3 Table 3-B.3,
///     stored as a fixed array of 32-bit floats (`f32`).
///     Its sibling is `f64` (more precision,
///     twice the memory) and a `&[f32]` slice (borrowed instead of owned);
///     the decoder only reads these weights,
///     so a borrowed static array is enough and stays in the read-only data of the program.
/// Why:
///     Every pass multiplies history values by these weights;
///     the table lives in `decode/synth_window.rs` so this file reads one copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SYNTH_D } from "./synth_window.ts";
/// ```
use crate::decode::synth_window::SYNTH_D;

/// What:
///     Three fixed sizes of the MPEG frame layout:
///     `GRANULE_LINES` is 576,
///     the number of samples one Layer III granule produces (18 passes of 32);
///     `SUBBAND_LINES` is 18,
///     the number of passes in a granule (12 for Layer I,
///     36 for Layer II);
///     `SUBBANDS` is 32,
///     the number of frequency bands.
///     Their siblings are `usize` variables and other integer types
///     (`u16`,
///     `u32`);
///     the frame sizes are compile-time constants used as array lengths,
///     so `usize` constants are what Rust arrays require.
/// Why:
///     Array lengths like `[f32; GRANULE_LINES]` must be known while compiling;
///     naming the three numbers once stops the loops and signatures from disagreeing.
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

// Monochromatic: factor the Layer III transform on AArch64. The plain dot
// product in scalar.rs remains the bitwise control for the direct-kernel tests.
/// What:
///     `mod dct32` declares a child file that holds four 32-point cosine transforms run side by side,
///     adapted from FFmpeg.
/// Why:
///     The plain dot product in scalar.rs remains the bitwise control in the tests,
///     while AArch64 uses the grouped transform for speed;
///     only AArch64 and x86-64 compile it because those are the targets with a four-lane type to feed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as dct32 from "./synthesis/dct32.ts"; // only on arm64 and x64
/// ```
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
mod dct32;

/// What:
///     `aarch64` is the child file holding this filterbank's AArch64 NEON kernels:
///     the four-pass and one-pass cosine matrixing and the window sums
///     for one and two channels.
/// Why:
///     Android phones and Apple silicon run AArch64 where NEON is always present;
///     keeping its intrinsics in their own file leaves this root free of
///     architecture-specific bodies and lets the unsafe inventory name one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as aarch64 from "./synthesis/aarch64.ts";
/// ```
#[cfg(target_arch = "aarch64")]
mod aarch64;

/// What:
///     `batched_passes` is the child file holding the loop that runs several
///     channels' 18 passes side by side on NEON and WebAssembly `simd128`,
///     mixing four passes at a time.
/// Why:
///     Both architectures have four-lane float vectors and no AVX-style runtime check,
///     so they share one driver;
///     the file names the kernels it calls so the ordering of passes matches the scalar version exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as batchedPasses from "./synthesis/batched_passes.ts";
/// ```
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
mod batched_passes;

/// What:
///     `layer_one` is the child file holding Layer I's twelve-block synthesis:
///     four time slots at a time through the cosine transform,
///     then the same window sum,
///     keeping the history head between packets.
/// Why:
///     Layer I frames carry twelve slots rather than Layer III's eighteen,
///     so they need their own block loop and a head that survives from frame to
///     frame instead of rotating 1,024 samples every packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as layerOne from "./synthesis/layer_one.ts";
/// ```
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod layer_one;

/// What:
///     `scalar` is the child file holding the plain,
///     one-operation-at-a-time arithmetic of the filterbank and its 512-tap window.
/// Why:
///     These functions are both the fallback on CPUs without vector instructions
///     and the oracle the fast twins are compared against bit for bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as scalar from "./synthesis/scalar.ts";
/// ```
mod scalar;

/// What:
///     `wasm32` is the child file holding the WebAssembly `simd128` kernels:
///     one-pass and four-pass cosine matrixing,
///     the expansion to 64 history values and the window sums for one and two channels.
/// Why:
///     A browser build enables `simd128` as a compile-time feature;
///     the intrinsics live together in one file so the shared driver in `batched_passes` can call them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as wasm32 from "./synthesis/wasm32.ts";
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod wasm32;

/// What:
///     `x86_64` is the child file holding this filterbank's x86-64 AVX kernels:
///     the eight-lane cosine matrixing and window sums for one and two channels,
///     plus the AVX entry point for a whole granule.
/// Why:
///     Most desktop machines run x86-64 with AVX;
///     keeping the intrinsics here lets `polyphase_into` call one AVX function per granule so the kernels inline,
///     and its arithmetic stays bit-identical to the scalar formula.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as x86_64 from "./synthesis/x86_64.ts";
/// ```
#[cfg(target_arch = "x86_64")]
mod x86_64;

/// What:
///     Re-export of `window_neon` so this root can dispatch the one-channel window sum to the NEON twin on AArch64.
/// Why:
///     The dispatch function below picks a kernel by target and CPU;
///     importing the name here keeps the `#[cfg]` selection out of the calling code and out of the other targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowNeon } from "./synthesis/aarch64.ts";
/// ```
#[cfg(target_arch = "aarch64")]
use self::aarch64::window_neon;

/// What:
///     Re-exports of the two batched pass drivers so this root can call them on
///     NEON and WebAssembly `simd128` targets.
/// Why:
///     `polyphase_into` and `polyphase_stereo_into` choose between the SIMD path
///     and the plain path;
///     importing these names only where they exist lets the same function body
///     name them inside the matching `#[cfg]` branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { polyphaseBatched, polyphaseStereoBatched } from "./synthesis/batched_passes.ts";
/// ```
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
use self::batched_passes::{
    polyphase_batched,
    polyphase_stereo_batched,
};

/// What:
///     Re-export of Layer I's `layer1_blocks` under the path the Layer I/II
///     decoder already imports (`synthesis::layer1_blocks`).
/// Why:
///     Moving the function into its own file must not change any importing path;
///     a `pub(crate)` re-export keeps the old path working while the body lives beside the Layer I test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { layer1Blocks } from "./synthesis/layer_one.ts";
/// ```
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) use self::layer_one::layer1_blocks;

/// What:
///     Import of the three scalar helpers this root calls:
///     `matrixing_fast` turns 32 band values into 64 history values,
///     `window_scalar` sums one 32-sample block from the history,
///     and `window_scalar_into` writes that block into uninitialised storage.
/// Why:
///     These are the fallback kernels on every target and the reference the SIMD twins match;
///     naming them once at the top keeps the dispatch bodies short and shows the one place they are borrowed from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { matrixingFast, windowScalar, windowScalarInto } from "./synthesis/scalar.ts";
/// ```
use self::scalar::{
    matrixing_fast,
    window_scalar,
    window_scalar_into,
};

/// What:
///     Import of the WebAssembly `simd128` one-channel window sum for the target-specific branch of `window_simd`.
/// Why:
///     `window_simd` calls this twin only when `simd128` is enabled;
///     the `#[cfg]` on this import keeps the name out of other builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowWasm } from "./synthesis/wasm32.ts";
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
use self::wasm32::window_wasm;

/// What:
///     Imports of the x86-64 AVX kernel names this root calls:
///     `matrixing_avx` and `window_avx` for one pass,
///     `polyphase_avx` and `polyphase_stereo_avx` for a whole granule of one or two channels.
/// Why:
///     `polyphase_into` enters the AVX granule once so the AVX kernels inline;
///     the `#[cfg]` keeps these names on x86-64 only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { matrixingAvx, polyphaseAvx, polyphaseStereoAvx, windowAvx } from "./synthesis/x86_64.ts";
/// ```
#[cfg(target_arch = "x86_64")]
use self::x86_64::{
    matrixing_avx,
    polyphase_avx,
    polyphase_stereo_avx,
    window_avx,
};

/// What:
///     `matrixing_simd` calls this architecture's SIMD cosine matrixing for one pass:
///     AVX on x86-64,
///     and the plain `matrixing_fast` everywhere else
///     because NEON and wasm `simd128` process four passes at once in
///     `polyphase_batched` and never reach this one-pass helper.
/// Why:
///     The AVX path handles 8 lanes per instruction and produces the same bits as the scalar sum;
///     on other targets the one-pass path is only the forced-scalar arm,
///     so it calls the scalar function directly.
///
/// # Safety
///     Caller must have checked [`super::isa::simd_available`] so AVX exists on
///     x86-64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixingSimd(s: Float32Array, dst: Float32Array): void {
///   if (isX86_64) matrixingAvx(s, dst); else dst.set(matrixingFast(s));
/// }
/// ```
#[inline]
unsafe fn matrixing_simd(
    s: &[f32; SUBBANDS],
    dst: &mut [f32; 64],
) {
    // What:
    //     On x86-64 the call goes to `matrixing_avx`, which needs AVX present.
    // Why:
    //     This is the only architecture whose one-pass kernel is faster than the
    //     scalar sum; the target gate compiles the branch only into x86-64 builds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (targetX86_64) matrixingAvx(s, dst);
    // ```
    #[cfg(target_arch = "x86_64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        matrixing_avx(s, dst);
    }
    // What:
    //     On every other target the plain matrixing result is copied into `dst`.
    // Why:
    //     This branch is only reached on the scalar arm there, and `matrixing_fast`
    //     is the exact arithmetic the tests treat as truth.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // else dst.set(matrixingFast(s));
    // ```
    #[cfg(not(target_arch = "x86_64"))]
    {
        *dst = matrixing_fast(s);
    }
}

/// What:
///     `window_simd` calls this architecture's vector window sum for one pass of 32 samples:
///     AVX on x86-64,
///     NEON on AArch64,
///     `simd128` on WebAssembly
///     when enabled,
///     and the scalar sum elsewhere.
/// Why:
///     The window sum is the busiest loop of decoding and has a bit-identical vector twin on each supported CPU;
///     one dispatch name keeps `polyphase_impl` from naming three architectures.
///
/// # Safety
///     Caller must have checked [`super::isa::simd_available`] and `head` must be
///     a multiple of 64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowSimd(fifo: Float32Array, d: Float32Array, head: number, out: Float32Array): void;
/// ```
#[inline]
unsafe fn window_simd(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    // What:
    //     On x86-64 with AVX, call the eight-lane window sum.
    // Why:
    //     AVX is detected at run time; this target branch is the one desktop x86
    //     builds take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (targetX86_64) windowAvx(fifo, d, head, out);
    // ```
    #[cfg(target_arch = "x86_64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        window_avx(fifo, d, head, out);
    }
    // What:
    //     On AArch64 call the four-lane NEON window sum.
    // Why:
    //     NEON is part of every AArch64 CPU, so phones and Apple silicon always
    //     take this arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (targetAarch64) windowNeon(fifo, d, head, out);
    // ```
    #[cfg(target_arch = "aarch64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        window_neon(fifo, d, head, out)
    }
    // What:
    //     On a WebAssembly build compiled with `simd128`, call the four-lane
    //     wasm window sum.
    // Why:
    //     The feature is fixed at compile time on wasm, so no run-time check is
    //     needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (targetWasmSimd128) windowWasm(fifo, d, head, out);
    // ```
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    // SAFETY: forwards this fn's contract (`simd128` is enabled).
    unsafe {
        window_wasm(fifo, d, head, out);
    }
    // What:
    //     On targets without a vector twin, write the scalar window sum into the
    //     uninitialised output.
    // Why:
    //     Every other CPU still has to decode;
    //     this fallback is the same arithmetic the twins are tested against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // else windowScalarInto(fifo, d, head, out);
    // ```
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    )))]
    window_scalar_into(fifo, d, head, out)
}

/// What:
///     `have_simd` reports whether a SIMD twin exists and this CPU can run it,
///     ignoring the `MP3_ISA` override,
///     for the tests that must run the kernel whichever arm production would pick.
/// Why:
///     The shipping path asks `use_simd()`,
///     which may be forced to scalar for a speed comparison;
///     a test that checks a SIMD kernel against its scalar twin must not be skipped by that override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function haveSimd(): boolean { return simdAvailable(); }
/// ```
#[cfg(test)]
fn have_simd() -> bool {
    // What:
    //     `super::isa::simd_available()` is the decoder's raw CPU check:
    //     AVX detected on x86-64, true on AArch64, `simd128` on wasm builds,
    //     false elsewhere.
    // Why:
    //     The oracle tests must know whether the vector code can run before
    //     calling it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return simdAvailable();
    // ```
    return super::isa::simd_available();
}

/// What:
///     `polyphase` runs the synthesis filterbank for one channel's granule and returns its 576 PCM samples.
///     `time` holds the granule subband-major:
///     the 32 band values of pass 0,
///     then the 32 values of pass 1,
///     and so on for 18 passes;
///     `fifo` is the persistent 1,024-value history ring `V[]`.
/// Why:
///     `decode_tests.rs` and `synthesis_tests.rs` call this returning form;
///     the decoder itself appends through `polyphase_into` in `decode/mod.rs` and `layer12.rs`.
///     It returns a new array and leaves the ring in the form the next call expects
///     (newest slot at index 0);
///     keeping the old shape lets the tests compare the carried-head form against it bit for bit.
///     This wrapper exists only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphase(time: Float32Array, fifo: Float32Array): Float32Array {
///   const pcm = new Float32Array(576);
///   polyphaseInto(time, fifo, 0, pcm);
///   fifo.copyWithin(0, fifo.length - 128); // rotate left by 896
///   return pcm;
/// }
/// ```
#[cfg(test)]
pub fn polyphase(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
) -> [f32; GRANULE_LINES] {
    // What:
    //     `pcm` is the 576-sample array this call fills.
    // Why:
    //     The caller receives the samples by value, and the kernels write every
    //     slot, so a zero-filled array is just initial storage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pcm = new Float32Array(576);
    // ```
    let mut pcm = [0f32; GRANULE_LINES];
    // What:
    //     Run the filterbank on `time` and `fifo` starting with ring head 0,
    //     treating the 576 slots of `pcm` as storage to write.
    // Why:
    //     This is the actual mixing;
    //     `as_uninit` lets the kernels write each sample once instead of zeroing
    //     first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // polyphaseInto(time, fifo, 0, asUninit(pcm));
    // ```
    polyphase_into::<false>(time, fifo, 0, as_uninit(&mut pcm));
    // What:
    //     Rotate the ring left by `head_after(0)` (896 positions) so the newest
    //     64-value slot is again at index 0.
    // Why:
    //     Callers of this returning form think of `fifo[0]` as the newest value;
    //     the head-based path inside keeps its own index and never moves data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fifo.set([...fifo.slice(896), ...fifo.slice(0, 896)]);
    // ```
    fifo.rotate_left(head_after(0));
    // What:
    //     Return the 576 samples just written.
    // Why:
    //     This form hands the decoded granule to its caller without borrowing
    //     their output buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pcm;
    // ```
    return pcm;
}

/// What:
///     `head_after` gives the ring head after one granule's 18 passes of 64 values each,
///     without moving the 1,024 history values.
/// Why:
///     The decoder carries `head` from granule to granule so the ring never rotates;
///     rotating after every granule moved 1,024 floats per channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headAfter(head: number): number {
///   return (head + 1024 * 2 - 64 * 18) & 1023;
/// }
/// ```
#[inline]
pub(crate) fn head_after(head: usize) -> usize {
    // What:
    //     Add 2,048 (two full rings) before subtracting 18 times 64 = 1,152 and
    //     mask with 1,023; this is `(head - 64 * 18) mod 1024` written without
    //     unsigned underflow.
    // Why:
    //     Each pass moves the head back by 64 modulo 1,024;
    //     after 18 passes the head is 896 positions before where it began.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (head + 1024 * 2 - 64 * 18) & 1023;
    // ```
    return (head + 1024 * 2 - 64 * SUBBAND_LINES) & 1023;
}

/// What:
///     `polyphase_into` is the head-based synthesis for one channel's granule,
///     writing 576 samples into storage that need not be initialised.
///     `FACTORED` chooses the AArch64 grouped cosine transform instead of the scalar-form matrixing;
///     `head` is the physical index in `fifo` of this granule's first (newest) 64-value slot,
///     a multiple of 64.
/// Why:
///     The decoder appends granules into a vector it just grew and carries the ring head between granules;
///     writing straight into uninitialised storage avoids zeroing 576 floats nobody reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphaseInto<Factored extends boolean>(
///   time: Float32Array, fifo: Float32Array, head: number, out: Float32Array,
/// ): void;
/// ```
pub(crate) fn polyphase_into<const FACTORED: bool>(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    head: usize,
    out: &mut [MaybeUninit<f32>; GRANULE_LINES],
) {
    // What:
    //     `simd` records whether this process may use the vector kernels,
    //     resolved once per granule rather than once per pass.
    // Why:
    //     Looking up the choice inside the 18-pass loop would add a branch to
    //     every pass;
    //     one read at the top is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const simd = useSimd();
    // ```
    let simd = super::isa::use_simd();
    // What:
    //     On x86-64 with AVX available, call the AVX granule function and return.
    // Why:
    //     One `#[target_feature]` boundary per granule lets the AVX matrixing and
    //     window kernels inline inside it instead of being called 36 times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (targetX86_64 && simd) { polyphaseAvx(time, fifo, head, out); return; }
    // ```
    #[cfg(target_arch = "x86_64")]
    if simd {
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        unsafe { polyphase_avx(time, fifo, head, out) };
        return;
    }
    // What:
    //     On AArch64 or WebAssembly with `simd128`, call the batched driver with
    //     this granule and return.
    // Why:
    //     NEON and wasm process four passes at a time, one length-32 output block
    //     per pass; `FACTORED` selects the grouped transform on AArch64.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((targetAarch64 || targetWasmSimd128) && simd) {
    //   polyphaseBatched<Factored>(time, fifo, head, out); return;
    // }
    // ```
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    if simd {
        // SAFETY: `use_simd()` means NEON or simd128 here; `head` is a multiple of 64.
        unsafe { polyphase_batched::<FACTORED>(time, fifo, head, out) };
        return;
    }
    // What:
    //     Otherwise run the plain body, which chooses scalar or one-pass SIMD
    //     kernels from `simd`.
    // Why:
    //     This is the path on x86-64 without AVX, on wasm without `simd128`, and
    //     on the forced-scalar arm used for speed comparisons.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // polyphaseImpl(time, fifo, head, out, simd);
    // ```
    polyphase_impl(time, fifo, head, out, simd);
}

/// What:
///     `polyphase_impl` is the body of the one-channel filterbank:
///     eighteen passes,
///     each mixing one 32-band column into the history and windowing it into 32 output samples.
///     `simd` chooses the vector twins or the scalar kernels.
/// Why:
///     It can be compiled twice:
///     once as ordinary code and once inside the AVX entry so the vector kernels inline;
///     keeping the body in one function stops the two arms from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphaseImpl(time: Float32Array, fifo: Float32Array, head: number, pcm: Float32Array, simd: boolean): void;
/// ```
// Load-bearing: the body must inline INTO the `#[target_feature]` entry so the
// kernels inline with it (docs/plans/mp3-kernel-ledger.md, brick 4).
#[allow(clippy::inline_always)]
#[inline(always)]
fn polyphase_impl(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    mut head: usize,
    pcm: &mut [MaybeUninit<f32>; GRANULE_LINES],
    simd: bool,
) {
    // What:
    //     `d` is a borrowed view of the 512 window weights `D[]`.
    // Why:
    //     Every pass multiplies by the same table;
    //     naming it once here avoids repeating the static path in the loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const d = SYNTH_D;
    // ```
    let d = &SYNTH_D;

    // What:
    //     The history ring is addressed circularly: logical index 0 (the newest
    //     value) sits at physical `head`, logical index `L` at `(head + L) & 1023`,
    //     so advancing the ring by 64 values is a subtraction on `head` rather
    //     than a move of 960 values.
    // Why:
    //     The earlier form moved 960 floats on each of 18 passes (17,280 moves per
    //     granule per channel); carrying `head` between calls moves nothing.
    //     Every 32-value run stays contiguous because `head` is a multiple of 64
    //     and 1,024 is a multiple of 32, so no run wraps mid-block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // logical V[L] is fifo[(head + L) & 1023]
    // ```
    for v in 0..SUBBAND_LINES {
        // What:
        //     `s` gathers the 32 band values of pass `v` from the subband-major
        //     `time` array: `time[k * 18 + v]` is band `k` at this pass.
        // Why:
        //     The matrixing takes one 32-element column, not a strided view;
        //     collecting it makes the arithmetic below read as the formula.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s: number[] = Array.from({ length: 32 }, (_, k) => time[k * 18 + v]);
        // ```
        let mut s = [0f32; SUBBANDS];
        // What:
        //     For each band `k`, copy its sample at pass `v` into `s[k]`.
        // Why:
        //     This is the transpose from subband-major decoder output to the
        //     32-band column the cosine matrix wants for this pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 32; k++) s[k] = time[k * 18 + v];
        // ```
        for (k, sv) in s.iter_mut().enumerate() {
            *sv = time[k * SUBBAND_LINES + v];
        }
        // What:
        //     Advance `head` by 64 positions backwards around the ring and take
        //     the 64-float slice at `head` as the slot for this pass's new values.
        // Why:
        //     Moving `head` claims the oldest 64 history values' room for the new
        //     history; `&mut fifo[head..head + 64]` is a fixed-length reference so
        //     the writes below need no bounds checks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // head = (head + 1024 - 64) & 0x3c0;
        // const slot = fifo.subarray(head, head + 64);
        // ```
        head = (head + 1024 - 64) & 0x3C0;
        // What:
        //     `slot` borrows the 64 floats at `head` as an exact length-64 array.
        // Why:
        //     The matrixing functions take `&mut [f32; 64]`;
        //     `try_into` turns the slice into that fixed-size reference, and the
        //     `expect` message names the invariant that makes it always fit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = fifo.subarray(head, head + 64) as Float32Array & { length: 64 };
        // ```
        let slot: &mut [f32; 64] = (&mut fifo[head..head + 64])
            .try_into()
            .expect("head is a multiple of 64 below 1024");
        // What:
        //     If vector kernels are allowed, call this architecture's SIMD
        //     matrixing into `slot`; otherwise compute the scalar result and copy
        //     it into `slot`.
        // Why:
        //     Both paths produce the same 64 values in the same order;
        //     the branch is hoisted outside the arithmetic so each pass takes one
        //     check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (simd) matrixingSimd(s, slot); else slot.set(matrixingFast(s));
        // ```
        if simd {
            // SAFETY: `simd` came from `use_simd()` above.
            unsafe { matrixing_simd(&s, slot) };
        } else {
            *slot = matrixing_fast(&s);
        }
        // What:
        //     Take this pass's 32-sample output slot from the uninitialised `pcm`
        //     array and write the 32 samples formed from `fifo`, `d` and `head`.
        // Why:
        //     `window_simd` or `window_scalar_into` fills all 32 slots;
        //     working on a fixed-size reference again removes bounds checks and
        //     lets the SIMD kernel store full vectors.
        //     The window sum visits the history in "i outer, j inner" order so each
        //     of the four operands is a contiguous 32-float run, and keeps the
        //     original accumulation order (i ascending, `a` term before `b` term),
        //     so it is bit-identical to the scalar formula.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out = pcm.subarray(v * 32, v * 32 + 32);
        // if (simd) windowSimd(fifo, d, head, out); else windowScalarInto(fifo, d, head, out);
        // ```
        let out: &mut [MaybeUninit<f32>; 32] = pcm[v * 32..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 32");
        if simd {
            // SAFETY: `simd` was resolved from `use_simd()` before the loop;
            // `head` is a multiple of 64 so both spans leave 32 floats in bounds.
            unsafe { window_simd(fifo, d, head, out) };
        } else {
            window_scalar_into(fifo, d, head, out);
        }
    }
}

/// What:
///     `polyphase_blocks` runs the filterbank over any number of passes for one channel:
///     each block of 32 band values becomes 32 PCM samples written to `pcm[(block * 32 + j) * stride]`.
///     `stride` 1 writes contiguous samples;
///     `stride` 2 interleaves a stereo frame when `pcm` starts at the channel's first slot.
///     `fifo` is the persistent 1,024-value history.
/// Why:
///     Layer I delivers twelve blocks per frame and Layer II thirty-six rather
///     than Layer III's eighteen,
///     so they cannot use `polyphase`'s granule shape.
///     `layer12.rs`'s `synthesize_blocks` calls this on targets other than x86-64
///     and AArch64 (where Layer I uses `layer1_blocks` instead),
///     and the synthesis tests use it as the direct reference.
///     This entry runs the same scalar matrixing and window sums and produces
///     exactly what `polyphase` produces for the same passes,
///     pinned by `polyphase_blocks_matches_polyphase`.
///     It stays on the scalar twins so it adds no `unsafe`,
///     and samples that would land past the end of `pcm` are dropped.
///
/// # Panics
///     Never: the one `expect` takes a 64-float run of the 1,024-float history at
///     a `head` that is always a multiple of 64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphaseBlocks(blocks: number[][], fifo: Float32Array, pcm: Float32Array, stride: number): void;
/// ```
pub fn polyphase_blocks(
    blocks: &[[f32; SUBBANDS]],
    fifo: &mut [f32; 1024],
    pcm: &mut [f32],
    stride_in: usize,
) {
    // What:
    //     `d` borrows the 512 window weights and `stride` is the caller's spacing,
    //     at least 1.
    // Why:
    //     Every block uses the same window table;
    //     clamping the stride keeps a mistaken zero from writing every sample to
    //     one slot while leaving 1 and 2 unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const d = SYNTH_D;
    // const stride = Math.max(strideIn, 1);
    // ```
    let d = &SYNTH_D;
    let stride = stride_in.max(1);
    // What:
    //     `head` is the circular ring index, `out` a scratch block of 32 samples.
    // Why:
    //     As in `polyphase_impl`, the head starts at 0 (newest slot at index 0)
    //     and advances back 64 per block; the scratch block is reused for each
    //     pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let head = 0;
    // const out = new Float32Array(32);
    // ```
    let mut head = 0usize;
    let mut out = [0f32; 32];
    // What:
    //     For each block `v` and its 32 band values `s`, advance the head, mix
    //     `s` into the new 64-value slot, window 32 samples into `out`, and copy
    //     the samples that fit into `pcm` at the requested stride.
    // Why:
    //     This is the Layer I/II entry's whole loop; per-sample `get_mut` keeps
    //     short callers from panicking and the final rotation returns the ring to
    //     the newest-first form the next call expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < blocks.length; v++) {
    //   head = (head + 1024 - 64) & 1023;
    //   fifo.set(matrixingFast(blocks[v]), head);
    //   windowScalar(fifo, d, head, out);
    //   for (let j = 0; j < 32; j++) {
    //     const at = (v * 32 + j) * stride;
    //     if (at < pcm.length) pcm[at] = out[j];
    //   }
    // }
    // fifo.set([...fifo.slice(head), ...fifo.slice(0, head)]);
    // ```
    for (v, s) in blocks.iter().enumerate() {
        head = (head + 1024 - 64) & 1023;
        // What:
        //     Borrow the new 64-value slot at `head` as an exact array.
        // Why:
        //     `matrixing_fast` writes into that fixed length, and the head being
        //     a multiple of 64 keeps the slice inside the 1,024-value ring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = fifo.subarray(head, head + 64);
        // ```
        let slot: &mut [f32; 64] = (&mut fifo[head..head + 64])
            .try_into()
            .expect("head is a multiple of 64 below 1024");
        // What:
        //     Mix the block's 32 band values into the 64 history values in `slot`.
        // Why:
        //     This is the same cosine matrixing `polyphase_impl` uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // slot.set(matrixingFast(s));
        // ```
        *slot = matrixing_fast(s);
        // What:
        //     Sum this block's 32 output samples from the history and window into
        //     `out`.
        // Why:
        //     The scalar window sum is the exact arithmetic the SIMD twins copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // windowScalar(fifo, d, head, out);
        // ```
        window_scalar(fifo, d, head, &mut out);
        // What:
        //     Write the 32 samples at the requested stride, skipping any that
        //     fall past the end of `pcm`.
        // Why:
        //     `get_mut` handles a short buffer by dropping those samples instead
        //     of panicking, as the documentation promises.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let j = 0; j < 32; j++) {
        //   const at = (v * 32 + j) * stride;
        //   if (at < pcm.length) pcm[at] = out[j];
        // }
        // ```
        for (j, &x) in out.iter().enumerate() {
            // What:
            //     `get_mut` returns the sample slot at `(v * 32 + j) * stride`, or
            //     `None` when that position lies beyond the buffer.
            // Why:
            //     Optional storage lets the loop drop out-of-range samples quietly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const p = ((v * 32 + j) * stride < pcm.length) ? pcm[(v * 32 + j) * stride] : undefined;
            // ```
            if let Some(p) = pcm.get_mut((v * 32 + j) * stride) {
                // What:
                //     Store this sample at that position.
                // Why:
                //     The block's output now lives in the caller's interleaved PCM.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pcm[(v * 32 + j) * stride] = x;
                // ```
                *p = x;
            }
        }
    }
    // What:
    //     Rotate the ring left by `head` so the newest slot returns to index 0.
    // Why:
    //     This form's callers keep a newest-first ring between calls, as
    //     `polyphase` does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fifo.set([...fifo.slice(head), ...fifo.slice(0, head)]);
    // ```
    fifo.rotate_left(head);
}

/// What:
///     `polyphase_stereo` runs the synthesis filterbank for both channels of a
///     stereo granule and writes interleaved PCM into `out` at `out[2 * n + ch]`.
///     `time` holds each channel's subband-major granule and `fifo` each channel's persistent history ring.
/// Why:
///     `synthesis_tests.rs` calls the returning form in `polyphase_stereo_matches_two_mono_passes`;
///     the stereo decoder in `decode/mod.rs` and `layer12.rs` appends through `polyphase_stereo_into`.
///     Running the two channels side by side lets the AVX kernel load each cosine
///     and window row once and interleave with two shuffles per eight samples.
///     Per channel the result is exactly what `polyphase` gives.
///     This wrapper exists only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphaseStereo(time: [Float32Array, Float32Array], fifo: [Float32Array, Float32Array], out: Float32Array): void;
/// ```
#[cfg(test)]
pub fn polyphase_stereo(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    out: &mut [f32; 2 * GRANULE_LINES],
) {
    // What:
    //     Split the pair of mutable history references into `f0` (left) and `f1`
    //     (right) so each can be reborrowed for the call and rotated afterwards.
    // Why:
    //     The array form owns the two borrows;
    //     binding them separately lets the call lend both and then rotate each
    //     ring.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [f0, f1] = fifo;
    // ```
    let [f0, f1] = fifo;
    // What:
    //     Run the stereo filterbank with ring head 0, writing through `out` as
    //     uninitialised storage.
    // Why:
    //     This returning form of the API treats index 0 as the newest history
    //     slot for both channels and writes every one of the 1,152 samples.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // polyphaseStereoInto<false>(time, [f0, f1], 0, asUninit(out));
    // ```
    polyphase_stereo_into::<false>(time, [&mut *f0, &mut *f1], 0, as_uninit(out));
    // Rotate both rings back so index 0 is the newest slot again, as in
    // `polyphase`.
    // What:
    //     Rotate the left history ring left by `head_after(0)`.
    // Why:
    //     The head-based call left the newest slot at index 896; the caller of
    //     this returning form expects index 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // f0.set([...f0.slice(896), ...f0.slice(0, 896)]);
    // ```
    f0.rotate_left(head_after(0));
    // What:
    //     Rotate the right history ring left by the same amount.
    // Why:
    //     Both channels share the same ring alignment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // f1.set([...f1.slice(896), ...f1.slice(0, 896)]);
    // ```
    f1.rotate_left(head_after(0));
}

/// What:
///     `as_uninit` reinterprets a borrowed mutable array of `f32` as the same array of `MaybeUninit<f32>`,
///     which the kernels fill through free of cost.
/// Why:
///     Rust's `MaybeUninit<f32>` has exactly the layout of `f32`;
///     the decoder only ever writes every slot through the result before reading it,
///     so the reinterpretation avoids zeroing or copying the buffer.
///
/// # Safety
///     The caller must write every element through the returned reference before
///     reading it as an initialised `f32`; this function itself is safe because
///     it only changes the type of the borrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asUninit(x: Float32Array): Float32Array { return x; }
/// ```
pub(crate) fn as_uninit<const N: usize>(x: &mut [f32; N]) -> &mut [MaybeUninit<f32>; N] {
    // What:
    //     `std::ptr::from_mut(x)` turns the mutable reference into a raw pointer
    //     to the first element, `.cast()` changes the pointee type to
    //     `MaybeUninit<f32>` with the same layout, and `&mut *` makes it a
    //     mutable reference again.
    // Why:
    //     `MaybeUninit<f32>` is guaranteed the same size and alignment as `f32`;
    //     the kernels write `f32`s through the pointer and never leave a slot
    //     uninitialised.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // In TypeScript this is the identity; Rust needs the pointer cast to
    // // promise it will initialise every slot.
    // return x;
    // ```
    // SAFETY: `MaybeUninit<f32>` has the layout of `f32`, and the borrow is the
    // caller's. The kernels below write `f32`s through it and nothing else, so no
    // element of `x` is ever left uninitialised.
    unsafe { return &mut *std::ptr::from_mut(x).cast() }
}

/// What:
///     `polyphase_stereo_into` is the head-based stereo synthesis:
///     one granule of two channels written interleaved into uninitialised storage.
///     `FACTORED` selects the AArch64 grouped cosine transform;
///     `head` is the physical ring index both channels share,
///     a multiple of 64.
/// Why:
///     The stereo decoder appends each granule straight into its output vector
///     and carries one ring head for both channels;
///     the head form avoids rotating the rings and zeroing the output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function polyphaseStereoInto<Factored extends boolean>(
///   time: [Float32Array, Float32Array],
///   fifo: [Float32Array, Float32Array],
///   head: number,
///   out: Float32Array,
/// ): void;
/// ```
pub(crate) fn polyphase_stereo_into<const FACTORED: bool>(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    head: usize,
    out: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES],
) {
    // What:
    //     `simd` records whether this process may use the vector kernels.
    // Why:
    //     Resolved once per granule, as in `polyphase_into`, so the 18 passes
    //     take one branch instead of eighteen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const simd = useSimd();
    // ```
    let simd = super::isa::use_simd();
    // What:
    //     On x86-64 with AVX, call the two-channel AVX granule and return.
    // Why:
    //     The AVX dual kernel keeps eight accumulators live and loads the shared
    //     cosine and window rows once for both channels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (targetX86_64 && simd) { polyphaseStereoAvx(time, fifo, head, out); return; }
    // ```
    #[cfg(target_arch = "x86_64")]
    if simd {
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        unsafe { polyphase_stereo_avx(time, fifo, head, out) };
        return;
    }
    // What:
    //     On AArch64 or WebAssembly `simd128`, call the batched two-channel
    //     driver and return.
    // Why:
    //     That driver runs both channels' passes through the shared batched loop
    //     and its interleaving window sum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((targetAarch64 || targetWasmSimd128) && simd) {
    //   polyphaseStereoBatched<Factored>(time, fifo, head, out); return;
    // }
    // ```
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    if simd {
        // SAFETY: `use_simd()` means NEON or simd128 here; `head` is a multiple of 64.
        unsafe { polyphase_stereo_batched::<FACTORED>(time, fifo, head, out) };
        return;
    }
    // What:
    //     Elsewhere, run each channel through the mono filterbank into temporary
    //     arrays and interleave the two results.
    // Why:
    //     A CPU without a two-channel vector kernel still produces exactly the
    //     same samples; the extra two arrays are small (576 floats each) and only
    //     used on the fallback arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [f0, f1] = fifo;
    // const a = new Float32Array(576), b = new Float32Array(576);
    // polyphaseInto(time[0], f0, head, asUninit(a));
    // polyphaseInto(time[1], f1, head, asUninit(b));
    // for (let n = 0; n < 576; n++) { out[2 * n] = a[n]; out[2 * n + 1] = b[n]; }
    // ```
    // Elsewhere: two mono passes and an interleave.
    let [f0, f1] = fifo;
    let (mut a, mut b) = ([0f32; GRANULE_LINES], [0f32; GRANULE_LINES]);
    // What:
    //     Run the left channel through the mono filterbank into `a`.
    // Why:
    //     This fallback has no dual kernel, so each channel uses the existing
    //     mono path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // polyphaseInto(time[0], f0, head, asUninit(a));
    // ```
    polyphase_into::<false>(time[0], f0, head, as_uninit(&mut a));
    // What:
    //     Run the right channel through the mono filterbank into `b`.
    // Why:
    //     Same reason as the left channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // polyphaseInto(time[1], f1, head, asUninit(b));
    // ```
    polyphase_into::<false>(time[1], f1, head, as_uninit(&mut b));
    // What:
    //     `out.as_chunks_mut::<2>().0` views `out` as 576 pairs;
    //     zipping with left samples `l` and right samples `r` writes each pair's
    //     two slots.
    // Why:
    //     This is the interleave the stereo decoder asks for:
    //     `out[2 * n] = l`, `out[2 * n + 1] = r`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let n = 0; n < 576; n++) { out[2 * n] = a[n]; out[2 * n + 1] = b[n]; }
    // ```
    for ((o, &l), &r) in out.as_chunks_mut::<2>().0.iter_mut().zip(&a).zip(&b) {
        // What:
        //     `o[0].write(l)` stores the left sample into the pair's first
        //     uninitialised slot.
        // Why:
        //     `MaybeUninit::write` initialises the slot without reading or
        //     dropping its old contents.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // o[0] = l;
        // ```
        o[0].write(l);
        // What:
        //     `o[1].write(r)` stores the right sample into the pair's second slot.
        // Why:
        //     Same as the left slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // o[1] = r;
        // ```
        o[1].write(r);
    }
}

/// What:
///     `tests` is the sidecar test module `synthesis_tests.rs` beside this file.
///     It checks the carrying ring head against the rotating form,
///     the stereo kernel against two mono passes,
///     and each SIMD dispatch against its scalar twin.
/// Why:
///     The tests stay out of this module so the filterbank code reads without fixtures,
///     and the repository's sidecar rule requires them in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./synthesis_tests.ts"; // only in the test runner
/// ```
#[cfg(test)]
#[path = "synthesis_tests.rs"]
mod tests;
