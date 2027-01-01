//! What:
//!     Hybrid synthesis stage one of the MP3 decoder:
//!     each granule stores 576 frequency lines as 32 subbands of 18 lines each,
//!     and this stage turns each subband's 18 pitches into 36 time-domain samples,
//!     fades them with the MP3 window,
//!     adds the previous granule's saved tail,
//!     and keeps the second half for the next granule.
//!     A granule is the 576-sample stretch of one channel between two transform steps,
//!     so a stereo MPEG-1 frame has four granules,
//!     two per channel.
//!     This stage is called the inverse modified discrete cosine transform (IMDCT) with
//!     windowing and overlap-add;
//!     it sits between alias reduction,
//!     which removes neighboring-band leakage,
//!     and the polyphase synthesis filterbank,
//!     which turns the 32 subband streams into PCM.
//! Why:
//!     The encoder packs sound as pitches in bands so it can throw away what hearing hides;
//!     the listener hears time samples again only after this inverse transform rebuilds each band's wave,
//!     fades every block's edges so adjacent blocks join without a click,
//!     and overlaps the blocks so their time-domain aliasing cancels.
//!     The arithmetic is the inverse modified discrete cosine transform and windowing the imported
//!     decoder carried from ISO/IEC 11172-3.
//!     The exact bit-level output is kept equal to the scalar definition because the player's
//!     speed and conformance comparisons check samples bit for bit.
//!
//! What the sound gets:
//!     A single frequency line at the lowest pitch of the lowest subband,
//!     with amplitude 1 in a long block and no earlier tail,
//!     comes out as a smooth low-frequency wave of 36 samples whose first sample is
//!     `cos(pi/72 * 19) * sin(pi/36 * 0.5)`,
//!     about `0.0295`,
//!     multiplied by the rising long window.
//!     Its second half rises while the next granule's first half falls,
//!     so the two overlap to a steady amplitude instead of a series of steps.
//!     A short block does the same with three 12-point transforms placed 6 samples apart,
//!     which changes pitch in time more sharply around a drum hit or a plucked string.
//!     For every odd subband,
//!     this stage also negates every odd time sample:
//!     that frequency inversion flips the upper side of each band so the alias reduction of the
//!     next granule cancels the spectral mirror that the cosine transform leaves behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function hybrid(side: GranuleSideInfo, lines: Float32Array, overlap: Float32Array): Float32Array;
//! export function hybridInto(side: GranuleSideInfo, lines: Float32Array, live: number, overlap: Float32Array, out: Float32Array, above: Above): void;
//! ```
//!
//! The files this module is made of,
//! in dependency order:
//! - `cosine_and_window_tables.rs`:
//!   the cosine tables and window tables every kernel reads.
//! - `long_block_dot_products.rs`:
//!   one long-block dot product per output,
//!   scalar and SIMD.
//! - `long_subband_simd_kernels.rs`:
//!   a whole long subband end to end in AVX,
//!   wasm SIMD or NEON.
//! - `short_subband_avx_kernel.rs`:
//!   a whole short subband end to end in AVX.
//! - `silent_subband.rs`:
//!   the test whether a subband's 18 lines are all zero.
//! - `granule_transform.rs`:
//!   the loop over subbands,
//!   windowing,
//!   overlap-add and frequency inversion.

/// What:
///     `cosine_and_window_tables` is the private child module that builds and caches the 36-point and
///     12-point cosine tables and the Long,
///     Start,
///     Stop and Short window tables.
/// Why:
///     Every kernel in this folder reads the same tables,
///     so building them once in one file keeps the arithmetic of the tables beside the formulas that
///     define them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cosineAndWindowTables from './imdct/cosine_and_window_tables.ts';
/// ```
mod cosine_and_window_tables;

/// What:
///     `granule_transform` is the private child module that holds `hybrid`,
///     `hybrid_into`,
///     `Above`,
///     `quiet` and `hybrid_impl`:
///     the per-granule loop that calls the kernels and does windowing,
///     overlap-add and frequency inversion.
/// Why:
///     The public entry points need to stay at `decode::imdct::hybrid` and `decode::imdct::hybrid_into`,
///     so this file re-exports them from here while the body lives in its own file under the code-line
///     budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as granuleTransform from './imdct/granule_transform.ts';
/// ```
mod granule_transform;

/// What:
///     `long_block_dot_products` is the private child module that holds the scalar 36-point dot products
///     and their AVX,
///     NEON and wasm SIMD twins.
/// Why:
///     The long-block transform is the hot arithmetic of every non-short subband,
///     and keeping each architecture's twin beside the scalar oracle makes the bit-identical claim
///     checkable in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as longBlockDotProducts from './imdct/long_block_dot_products.ts';
/// ```
mod long_block_dot_products;

/// What:
///     `long_subband_simd_kernels` is the private child module that runs one whole long subband in one
///     call,
///     on x86-64 with AVX,
///     on wasm with SIMD128,
///     or on AArch64 with NEON,
///     from the dot products through the window,
///     overlap-add and frequency inversion.
/// Why:
///     It is compiled only for architectures whose SIMD twin exists,
///     so other targets do not compile unused intrinsic code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as longSubbandSimdKernels from './imdct/long_subband_simd_kernels.ts';
/// ```
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
mod long_subband_simd_kernels;

/// What:
///     `short_subband_avx_kernel` is the private child module that runs one whole short subband in AVX
///     registers,
///     computing its three 12-point transforms,
///     windowing and overlap-add together.
/// Why:
///     Only x86-64 has this AVX kernel,
///     so the module is compiled only on that architecture and the other targets keep the scalar short
///     path in `granule_transform`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shortSubbandAvxKernel from './imdct/short_subband_avx_kernel.ts';
/// ```
#[cfg(target_arch = "x86_64")]
mod short_subband_avx_kernel;

/// What:
///     `silent_subband` is the private child module that answers whether all 18 lines of one subband are
///     zero,
///     scalar on most targets and four lanes at a time with wasm SIMD128.
/// Why:
///     Encoders low-pass the top subbands to silence,
///     and the long transform skips the dot products for a silent subband only after proving that every
///     line is zero.
///     That check is shared between the transform body and its tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as silentSubband from './imdct/silent_subband.ts';
/// ```
mod silent_subband;

/// What:
///     `hybrid` re-exports the public entry point from `granule_transform.rs` so callers keep importing
///     `decode::imdct::hybrid`.
///     It takes one channel's granule side information,
///     its 576 spectral lines and the previous tail,
///     and returns the 576 subband time samples for synthesis.
/// Why:
///     Splitting the body into files must not change the path that `decode_tests.rs` and `imdct_tests.rs` import,
///     so the re-export keeps the old name in the old place in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only: export { hybrid } from './imdct/granule_transform.ts';
/// ```
#[cfg(test)]
pub use self::granule_transform::hybrid;

/// What:
///     `Above` re-exports the crate-internal record of which top subbands the last granule left silent,
///     and `hybrid_into` re-exports the entry point that writes into a caller-owned buffer and updates that
///     record.
/// Why:
///     `decode/mod.rs` stores one `Above` per channel in `TransformState` and calls `hybrid_into` for every
///     granule,
///     so these crate-internal paths must stay at `decode::imdct::Above` and `decode::imdct::hybrid_into`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Above, hybridInto as hybrid_into } from './imdct/granule_transform.ts';
/// ```
pub(crate) use self::granule_transform::{
    Above,
    hybrid_into,
};

/// What:
///     `tests` is the sidecar test module in `imdct_tests.rs` beside this file.
///     It holds the scalar-oracle tests for the tables and kernels,
///     and the bitwise comparisons of the shipping transform against the pre-optimization bodies.
/// Why:
///     The repository keeps unit tests in sidecar files so the production files stay inside the code-line
///     budget and a reader of the transform does not have to step over test fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './imdct_tests.ts'; // only in the test runner
/// ```
#[cfg(test)]
#[path = "imdct_tests.rs"]
mod tests;
