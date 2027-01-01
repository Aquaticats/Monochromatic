//! What:
//!     The crate root of the MPEG audio frame decoder package `monochromatic-audio-decode-mp3`,
//!     derived from `rusty_mp3` 1.9.0 and modified for Monochromatic.
//!     It publishes the Layer III decoder,
//!     the Layer I and II decoder,
//!     the frame header parser,
//!     the shared frame types and constants,
//!     the bit reader,
//!     the standard tables,
//!     the error type and the output bound.
//!     The parent crate owns stream probing,
//!     tags,
//!     gapless playback and seeking.
//! Why:
//!     Both music players reach MP3 decoding through the shared music player reader,
//!     and that reader needs one stable crate surface for header parsing,
//!     frame decoding and error reporting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { Mp3Decode } from './decode/mod.ts';
//! export { Error, Result } from './error.ts';
//! export * as bitio from './bitio/mod.ts';
//! export * as decode from './decode/mod.ts';
//! export * as frame from './frame.ts';
//! export * as header from './header.ts';
//! export * as layer12 from './layer12.ts';
//! export * as tables from './tables.ts';
//! export const MAX_OUTPUT_AMPLITUDE: number;
//! ```
//!
//! ## What this crate offers to the outside
//!
//! - `decode::Mp3Decode`,
//!   also re-exported as `Mp3Decode` at the crate root,
//!   is the stateful Layer III decoder:
//!   one `decode_frame` call takes a parsed header,
//!   its side-information bytes and the frame's main data,
//!   and returns interleaved `f32` PCM samples.
//! - `header::FrameHeader` and `header::MpegVersion` parse and describe the four-byte
//!   Layer III header.
//! - `layer12::Layer12Header` and `layer12::Layer12Decode` do the same for MPEG Layer I and II.
//! - `frame` holds the shared constants (`GRANULE_LINES`,
//!   `SUBBANDS`,
//!   `SUBBAND_LINES`,
//!   `SFB_LONG`,
//!   `SFB_SHORT`) and the channel-mode,
//!   block-type,
//!   side-information and spectrum types.
//! - `tables` holds the constant tables from ISO/IEC 11172-3 and ISO/IEC 13818-3,
//!   including bitrates,
//!   sample rates and scalefactor band boundaries.
//! - `bitio::BitReader` reads MSB-first fields from a reassembled main-data buffer,
//!   and `bitio::BitWriter` exists only in tests.
//! - `Error` and `Result` are re-exported at the crate root and are the failure type of every
//!   public decode call.
//! - `MAX_OUTPUT_AMPLITUDE` is the public limit above which a decoded frame is refused.

/// What:
///     `pub mod bitio` makes the bit I/O module public.
///     It offers `BitReader` for reading MSB-first fields from the main-data bitstream,
///     and in tests `BitWriter` for building one.
/// Why:
///     The Layer III and Layer I/II decoders import the reader through this path,
///     and the module's own entry file explains the split into `bit_reader.rs` and `bit_writer.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as bitio from './bitio/mod.ts';
/// ```
pub mod bitio;
/// What:
///     `pub mod decode` makes the Layer III decode pipeline public.
///     It holds the stateful `Mp3Decode`,
///     the per-stage modules (side information,
///     reservoir,
///     Huffman,
///     scalefactors,
///     requantization,
///     stereo,
///     antialias,
///     inverse transform and synthesis),
///     and the instruction-set selection helpers.
/// Why:
///     The parent reader constructs `Mp3Decode` and calls its frame decoder,
///     while tests and the crate root also reach the pipeline stages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as decode from './decode/mod.ts';
/// ```
pub mod decode;
/// What:
///     `mod dmath` is the private module of copied math functions from the upstream libm source.
///     `#[allow(clippy::all, clippy::pedantic, clippy::nursery)]` suppresses every Clippy and
///     style lint inside it,
///     because the functions are kept as close to the original as possible for comparison;
///     their style,
///     digits and conversions stay unchanged on purpose.
/// Why:
///     The power and trigonometry helpers need the exact upstream arithmetic for bit-identical
///     output,
///     and keeping the copied style untouched makes a later comparison straightforward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal math helpers copied from libm
/// ```
// Copied maths functions, kept as close to the original as possible so that the
// two can be compared: its own style, digits and conversions stay.
#[allow(clippy::all, clippy::pedantic, clippy::nursery)]
mod dmath;
/// What:
///     `pub mod error` makes the crate's error type public.
///     It offers `Error` with `InvalidData` and `Unsupported` variants and the `Result<T>` alias.
/// Why:
///     Callers of every decode and header function need the same failure type,
///     and the crate root re-exports both names for short signatures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as error from './error.ts';
/// ```
pub mod error;
/// What:
///     `pub mod frame` makes the shared MP3 data types and structural constants public.
///     It offers `GRANULE_LINES`,
///     `SUBBANDS`,
///     `SUBBAND_LINES`,
///     `SFB_LONG`,
///     `SFB_SHORT`,
///     `ChannelMode`,
///     `BlockType`,
///     `GranuleSideInfo`,
///     `SideInfo` and `GranuleSpectrum`.
/// Why:
///     The decoder's public functions take and return these types,
///     and the parent reader uses the constants for packet boundaries and timing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as frame from './frame.ts';
/// ```
pub mod frame;
/// What:
///     `pub mod header` makes the Layer III frame header parser public.
///     It offers `FrameHeader` with `parse`,
///     `frame_size` and `side_info_len`,
///     and `MpegVersion` with `granules` and `samples_per_frame`.
/// Why:
///     The parent reader validates frame boundaries and derives sample counts without decoding
///     audio,
///     so the header parser is part of the crate's external surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as header from './header.ts';
/// ```
pub mod header;
/// What:
///     `mod lanes` is a private module of SIMD lane wrappers and scalar fallbacks.
///     It is not public because the decoder kernels are the public contract,
///     not their vector instruction implementation.
/// Why:
///     The transform kernels share lane arithmetic across x86-64,
///     AArch64 and wasm,
///     and keeping the wrappers private lets the instruction selection stay inside the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal SIMD lane helpers
/// ```
mod lanes;
/// What:
///     `pub mod layer12` makes the MPEG Layer I and II parser and decoder public.
///     It offers `Layer12Header`,
///     `Layer12Decode`,
///     `Layer`,
///     `Layer12Mode` and the free-format frame size limits.
/// Why:
///     The parent reader decodes earlier MPEG audio layers as well as Layer III,
///     and it matches on the same `Layer` enum when packets arrive in a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as layer12 from './layer12.ts';
/// ```
pub mod layer12;
/// What:
///     `mod powers` is a private module of tables for the `x^(4/3)` power law.
///     It is not public because the requantizer is the only caller and the table layout may
///     change with optimization.
/// Why:
///     Requantization needs fast power values for every Huffman magnitude,
///     and hiding the table keeps the precomputed values an implementation detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal power tables
/// ```
mod powers;
/// What:
///     `pub mod tables` makes the standard constant tables public.
///     It offers bitrate and sample-rate tables,
///     scalefactor-band offsets,
///     the preflag table and the scalefactor parameter helpers.
/// Why:
///     The parent reader uses the bitrate tables to bound frame sizes,
///     and tests compare the tables with the standard's values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as tables from './tables.ts';
/// ```
pub mod tables;
/// What:
///     `pub use decode::Mp3Decode;` re-exports the stateful Layer III decoder at the crate root,
///     so callers write `monochromatic_audio_decode_mp3::Mp3Decode`
///     (the parent crate aliases the package as `rusty_mp3`).
/// Why:
///     The shared music player reader imports `Mp3Decode` directly from the crate root,
///     and re-exporting keeps that public path even though the type is defined in `decode/mod.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Mp3Decode } from './decode/mod.ts';
/// ```
pub use decode::Mp3Decode;
/// What:
///     `pub use error::{ Error, Result };` re-exports both the failure enum and the result alias
///     at the crate root.
///     `Error` is the enum;
///     `Result<T>` is the crate's alias fixing `Error` as the failure type.
/// Why:
///     Callers write `rusty_mp3::Error` and `rusty_mp3::Result<Vec<f32>>`,
///     and the parent reader converts the error into its own I/O error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Error, Result } from './error.ts';
/// ```
pub use error::{
    Error,
    Result,
};

/// What:
///     `MAX_OUTPUT_AMPLITUDE: f32` is the largest sample magnitude a decoded frame may hold:
///     8x (18 dB over) full scale,
///     the same bound the encoder puts on its input (`MAX_INPUT_AMPLITUDE`).
///     `f32` is the decoder's sample type (its sibling `f64` would not match the PCM buffers);
///     the value is a constant so both decoder paths compare against the same number.
///     A frame with a sample beyond it,
///     or a non-finite one,
///     is refused and dropped like a frame with invalid side information,
///     and the filterbank memory is cleared.
///     This is the backstop behind the validity checks for damage that is still valid syntax:
///     bytes that only look like frames can ask for every Layer I/II subband at its ceiling
///     (about 64x full scale after synthesis) or for Layer III's largest gain on its largest
///     Huffman values (beyond 1e9).
///     It is not a clamp:
///     real audio is not touched.
///     Decoded PCM is deliberately not limited to `[-1, 1]`,
///     like FFmpeg's float decoder and unlike minimp3's and FFmpeg's 16-bit outputs,
///     because lossy coding overshoots full scale routinely (a full-scale Layer II stream peaks
///     near 1.07) and those samples are the stream's.
/// Why:
///     The bound lets the decoder drop plausible-looking but wildly out-of-range frames before they
///     reach the speakers,
///     without changing valid loud passages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAX_OUTPUT_AMPLITUDE = 8.0;
/// // decoded frames with any |sample| > 8 or NaN are rejected
/// ```
pub const MAX_OUTPUT_AMPLITUDE: f32 = 8.0;

/// What:
///     `alike(a, b)` returns true when two slices of `f32` samples have the same length and the
///     same bits at every position.
///     `&[f32]` borrows a slice of samples (its siblings are an owned `Vec<f32>` and a fixed
///     `[f32; N]`;
///     the comparison needs any length without copying).
///     The loop XORs each pair's `to_bits` views and ORs the differences into one `u32`;
///     `to_bits` treats floats as raw bit patterns,
///     so NaNs compare equal only if their bits match.
///     `return difference == 0` is the final comparison.
/// Why:
///     The decoder skips recomputing the second channel when both channels' spectra and history
///     are identical,
///     and exact bit comparison is the condition for that shortcut.
///     Different bit patterns mostly show at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function alike(a: Float32Array, b: Float32Array): boolean {
///   if (a.length !== b.length) return false;
///   let difference = 0;
///   for (let i = 0; i < a.length; i++) {
///     difference |= floatBits(a[i]) ^ floatBits(b[i]);
///   }
///   return difference === 0;
/// }
/// ```
pub(crate) fn alike(
    a: &[f32],
    b: &[f32],
) -> bool {
    // What:
    //     `if a.len() != b.len() { return false; }` compares the slice lengths first;
    //     `a.len()` and `b.len()` return `usize` counts,
    //     and `!=` is inequality.
    // Why:
    //     Two buffers of different lengths cannot hold the same samples,
    //     and returning early avoids zipping mismatched lengths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (a.length !== b.length) return false;
    // ```
    if a.len() != b.len() {
        return false;
    }
    // What:
    //     `let mut difference = 0u32;` creates a mutable 32-bit unsigned accumulator holding
    //     the bitwise OR of every sample difference;
    //     `0u32` is an unsigned 32-bit literal.
    // Why:
    //     ORing differences keeps the comparison branch-free inside the loop,
    //     so the compiler can vectorize it over sample lanes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let difference = 0;
    // ```
    let mut difference = 0u32;
    // What:
    //     `for (left, right) in a.iter().zip(b) { difference |= left.to_bits() ^ right.to_bits(); }`
    //     walks both slices together:
    //     `a.iter()` yields `&f32` references,
    //     `.zip(b)` pairs each with the same-position element of `b`,
    //     the pattern `(left, right)` binds both references,
    //     `.to_bits()` converts each float to its raw `u32` bit pattern,
    //     `^` is bitwise XOR,
    //     and `|=` ORs that difference into `difference`.
    // Why:
    //     One pass over the samples ORs every differing bit;
    //     any single difference leaves a nonzero bit in the accumulator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < a.length; i++) {
    //   difference |= floatBits(a[i]) ^ floatBits(b[i]);
    // }
    // ```
    for (left, right) in a.iter().zip(b) {
        difference |= left.to_bits() ^ right.to_bits();
    }
    // What:
    //     `return difference == 0;` is the tail expression that returns true only when every
    //     ORed difference bit is zero.
    // Why:
    //     The caller gets the exact bit equality needed for the identical-channels shortcut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return difference === 0;
    // ```
    return difference == 0;
}

/// What:
///     `within_output_bound(pcm)` returns true when every sample of a decoded frame is finite
///     and its absolute value is at most [`MAX_OUTPUT_AMPLITUDE`].
///     `pcm: &[f32]` borrows the sample slice read-only.
///     `#[inline]` places the small dispatch in the caller;
///     on x86-64 the function checks `decode::isa::use_simd()` once and calls the AVX-compiled
///     twin when AVX is available,
///     otherwise it runs the portable `all_within_output_bound`.
///     The sibling of the SIMD path is the scalar path;
///     both compute the same answer bit for bit.
/// Why:
///     This check runs once per decoded frame as the backstop against damage that parses as valid
///     syntax but produces absurd samples,
///     and the AVX version vectorizes the scan over eight floats at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function withinOutputBound(pcm: Float32Array): boolean {
///   if (hasAvx()) return withinOutputBoundAvx(pcm);
///   return allWithinOutputBound(pcm);
/// }
/// ```
#[inline]
pub(crate) fn within_output_bound(pcm: &[f32]) -> bool {
    // What:
    //     `#[cfg(target_arch = "x86_64")]` compiles this branch only on x86-64 targets;
    //     `if decode::isa::use_simd()` asks the decode module's instruction-set selector whether
    //     this process may take the AVX kernels.
    // Why:
    //     Only x86-64 has the AVX twin here,
    //     and other architectures fall straight through to the portable loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.arch === "x64" && useSimd()) { /* ... */ }
    // ```
    #[cfg(target_arch = "x86_64")]
    if decode::isa::use_simd() {
        // What:
        //     `return unsafe { within_output_bound_avx(pcm) };` calls the AVX function inside an
        //     `unsafe` block because that function requires the AVX instruction set to be present;
        //     `// SAFETY:` states the caller's proof:
        //     on x86-64 `use_simd()` is true only when AVX was detected.
        //     The braces wrap the call that returns the bool.
        // Why:
        //     Compiling the scan with the AVX target feature lets the compiler vectorize it with
        //     eight-lane instructions while keeping the call checked here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return withinOutputBoundAvx(pcm);
        // ```
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        return unsafe { within_output_bound_avx(pcm) };
    }
    // What:
    //     `return all_within_output_bound(pcm);` runs the portable scalar scan when the AVX path
    //     is unavailable or not selected.
    // Why:
    //     Every CPU gets the same correctness check even without AVX.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return allWithinOutputBound(pcm);
    // ```
    return all_within_output_bound(pcm);
}

/// What:
///     `within_output_bound_avx(pcm)` is the AVX target-feature copy of
///     `all_within_output_bound`.
///     `#[cfg(target_arch = "x86_64")]` compiles it only on x86-64;
///     `#[target_feature(enable = "avx")]` tells the compiler it may emit AVX instructions in
///     this function;
///     `unsafe fn` marks the requirement that the CPU supports AVX,
///     which the caller proves before calling.
///     The doc `# Safety` section states that requirement.
/// Why:
///     With the AVX target feature enabled the same branch-free loop compiles to eight-lane
///     instructions instead of four-lane or scalar code,
///     inheriting the exact comparison without duplicating it.
///
/// # Safety
/// AVX must be available on the CPU running this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withinOutputBoundAvx(pcm: Float32Array): boolean {
///   return allWithinOutputBound(pcm);
/// }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn within_output_bound_avx(pcm: &[f32]) -> bool {
    // What:
    //     `return all_within_output_bound(pcm);` runs the shared loop inside this
    //     AVX-enabled function so the compiler compiles its body for the wider instruction set.
    // Why:
    //     One loop definition serves both the scalar and AVX paths and cannot drift between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return allWithinOutputBound(pcm);
    // ```
    return all_within_output_bound(pcm);
}

/// What:
///     `all_within_output_bound(pcm)` scans every float sample and returns true when all are
///     finite and within `MAX_OUTPUT_AMPLITUDE`.
///     `&[f32]` borrows the read-only sample slice;
///     the `for` loop iterates over every sample,
///     `s.abs()` takes the float absolute value,
///     `<=` compares it with the bound,
///     and `ok &= ...` computes a logical AND without a branch,
///     so a NaN fails the comparison and clears `ok`.
/// Why:
///     Keeping the loop branch-free lets the compiler auto-vectorize it on every target,
///     and a single false comparison (including from NaN) makes the whole frame fail the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allWithinOutputBound(pcm: Float32Array): boolean {
///   let ok = true;
///   for (const s of pcm) ok = ok && Math.abs(s) <= MAX_OUTPUT_AMPLITUDE;
///   return ok;
/// }
/// ```
#[inline]
fn all_within_output_bound(pcm: &[f32]) -> bool {
    // What:
    //     `let mut ok = true;` starts the accumulator as true (all samples so far are in range)
    //     and makes it mutable because the loop updates it.
    // Why:
    //     AND-ing each sample's test into one boolean gives a branch-free result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ok = true;
    // ```
    let mut ok = true;
    // What:
    //     `for s in pcm { ... }` walks each element of the borrowed slice as a reference;
    //     `s.abs()` computes the absolute value,
    //     `s.abs() <= MAX_OUTPUT_AMPLITUDE` is the range test,
    //     and `ok &= ...` ANDs that test into `ok` without short-circuiting.
    //     A NaN makes the comparison false because every comparison with NaN is false.
    // Why:
    //     The branch-free AND keeps the loop vectorizable and guarantees NaN and infinity are
    //     refused along with too-large values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const s of pcm) ok = ok && Math.abs(s) <= MAX_OUTPUT_AMPLITUDE;
    // ```
    for s in pcm {
        ok &= s.abs() <= MAX_OUTPUT_AMPLITUDE;
    }
    // What:
    //     `return ok;` returns the accumulator through the implicit tail expression.
    // Why:
    //     The frame is accepted only when every sample passed the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ok;
    // ```
    return ok;
}

/// What:
///     `tests` is the sidecar test module `lib_tests.rs` beside this file.
///     It checks that `UNSAFE.md` names every function with `unsafe` code and no function without it.
/// Why:
///     The safety inventory must follow the unsafe code that is in the package now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './lib_tests.ts'; // only in the test runner
/// ```
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
