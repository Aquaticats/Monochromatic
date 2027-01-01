//! What:
//!     Cross-subband alias reduction for the MP3 hybrid filterbank.
//!     The inverse MDCT reconstructs each subband from 18 pitches,
//!     and its cosine basis makes a little of each band appear as a mirrored alias across the
//!     boundary from its neighbor.
//!     Eight butterflies at each subband boundary rotate pairs of frequency lines across that boundary
//!     with weights derived from the eight `ci` coefficients of ISO/IEC 11172-3 Table B.9,
//!     cancelling the mirror leakage before the inverse transform.
//!     The reduction applies to long blocks and to the two long subbands of a mixed block;
//!     a pure short block skips it.
//! Why:
//!     Without the rotation a listener hears spectral leakage smear between adjacent bands,
//!     which is especially audible as rough or hollow tone edges when the encoder coded strong bands
//!     next to quiet ones.
//!     The butterflies are orthogonal rotations:
//!     they preserve the total energy of every pair while mixing the two sides with opposite signs,
//!     and doing this before the IMDCT makes the aliasing cancel in the reconstructed wave.
//!
//! What the sound gets:
//!     Take the nearest pair around one boundary with `bu = 1` on the lower side and `bd = 0` on the upper side.
//!     The first coefficient is `ci = -0.6`,
//!     so `d = sqrt(1 + 0.36) = 1.1662`,
//!     `cs = 1 / d = 0.85749`,
//!     and `ca = -0.6 / d = -0.51450`.
//!     The rotation changes the pair to `bu' = 1 * cs - 0 * ca = 0.85749` and `bd' = 0 * cs + 1 * ca = -0.51450`.
//!     The energy before is `1^2 + 0^2 = 1`,
//!     and after it is `0.85749^2 + 0.51450^2 = 1`.
//!     The upper band now carries an equal and opposite copy of the leaked energy that the
//!     neighbor's transform produced,
//!     so the mirror cancels instead of adding to the sound;
//!     the steepest rotation is at the boundary (`ci = -0.6`),
//!     while the eighth coefficient (`ci = -0.0037`) barely moves the line eight places away.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function reduce(gi: GranuleSideInfo, lines: Float32Array): void;
//! export function reduceLive(gi: GranuleSideInfo, lines: Float32Array, live: number): number;
//! ```

/// What:
///     `use std::sync::OnceLock;` imports a thread-safe cell filled once,
///     like a lazily initialized module global.
///     Its siblings are `std::sync::LazyLock` and `static mut`;
///     `OnceLock::new()` is a `const` constructor so it can initialize a static without running code,
///     and `get_or_init` runs the weight computation on first access under synchronization.
/// Why:
///     The eight `(cs, ca)` pairs derive from the constant table by a square root each,
///     and every granule of every channel reads the same pairs.
///     Caching them once avoids repeated square roots in the hot path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, using a module-level cache:
/// let weightsCache: [Float32Array, Float32Array] | undefined;
/// ```
use std::sync::OnceLock;

/// What:
///     `crate::frame` supplies the shapes and block-type names of a granule:
///     `BlockType` distinguishes Long,
///     Start,
///     Short and Stop,
///     `GRANULE_LINES` is the 576 spectral lines of one granule,
///     `GranuleSideInfo` carries the block type and mixed flag,
///     `SUBBAND_LINES` is 18 lines per subband,
///     and `SUBBANDS` is 32 subbands.
/// Why:
///     Alias reduction works across subband boundaries every 18 lines,
///     decides by block type whether to run,
///     and returns how far a silence watermark moved through the 32 subbands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BlockType, GranuleSideInfo } from '../frame.ts';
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
///     `crate::lanes` provides the lane abstraction used by the butterfly loop:
///     `Here` is the register type the current CPU always has,
///     and `Lanes` is the trait whose operations load,
///     reverse,
///     multiply,
///     subtract,
///     add,
///     and store eight `f32`s together.
///     Its siblings are `Plain`,
///     a safe array implementation,
///     and `Avx`,
///     the eight-lane AVX implementation;
///     the generic loop compiles once for the baseline register type and once for AVX.
/// Why:
///     Writing the eight butterflies once against `Lanes` gives a bit-identical safe implementation
///     for every target and a second AVX-compiled copy without duplicating the formula.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: plain arrays and a SIMD library behind the same lane interface.
/// ```
use crate::lanes::{
    Here,
    Lanes,
};

/// What:
///     `CI: [f32; 8]` is the eight alias-reduction coefficients from ISO/IEC 11172-3 Table B.9,
///     ordered from the line nearest the subband boundary (`-0.6`) to the one eight places away
///     (`-0.0037`).
///     Its siblings are a `Vec<f32>` or a `[f64; 8]`;
///     the length is fixed by the table,
///     so an array avoids a heap allocation,
///     and `f32` is the decoder's sample precision so the derived weights match the imported
///     decoder's rounded arithmetic.
/// Why:
///     The table is the standard's fixed contract between the encoder's alias cancellation and this decoder's,
///     so every value must be the table's number and in the table's distance order.
///     A wrong sign or distance order would fail the energy test and change decoded samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CI = [-0.6, -0.535, -0.33, -0.185, -0.095, -0.041, -0.0142, -0.0037];
/// ```
const CI: [f32; 8] = [
    -0.6, -0.535, -0.33, -0.185, -0.095, -0.041, -0.0142, -0.0037,
];

/// What:
///     `weights` computes and caches the two 8-element `f32` arrays `(cs, ca)` used by every butterfly:
///     for each table index `i`,
///     `d = sqrt(1 + ci[i]^2)`,
///     `cs[i] = 1 / d`,
///     and `ca[i] = ci[i] / d`.
///     Its siblings are recomputing those eight square roots per granule or storing the weights as `f64`;
///     the returned tuple is borrowed as `&'static ([f32; 8], [f32; 8])`,
///     so callers read the two arrays without copying.
/// Why:
///     The rotation matrix for pair `i` is built from `cs` and `ca`:
///     `bu' = bu * cs - bd * ca`,
///     `bd' = bd * cs + bu * ca`.
///     Computing the square roots once per process keeps the hot loop to loads and multiplies,
///     and the borrow lets every subband read the same immutable pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function weights(): readonly [Float32Array, Float32Array] {
///   return cached ??= [
///     Float32Array.from(CI, ci => 1 / Math.sqrt(1 + ci * ci)),
///     Float32Array.from(CI, ci => ci / Math.sqrt(1 + ci * ci)),
///   ];
/// }
/// ```
fn weights() -> &'static ([f32; 8], [f32; 8]) {
    /// What:
    ///     `static T: OnceLock<([f32; 8], [f32; 8])> = OnceLock::new();` is the process-wide empty
    ///     cell that will hold the two weight arrays.
    ///     `OnceLock::new()` constructs it empty at compile time;
    ///     its siblings are a mutable global and a `LazyLock`,
    ///     and `OnceLock` lets this function hand its initialization closure directly.
    /// Why:
    ///     Every butterfly call reads the same two arrays and must see them fully initialized without a data race.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const T = new OnceLock<[Float32Array, Float32Array]>();
    /// ```
    static T: OnceLock<([f32; 8], [f32; 8])> = OnceLock::new();
    // What:
    //     `T.get_or_init(|| { ... })` returns the cached `&'static ([f32; 8], [f32; 8])` and runs the
    //     enclosed closure exactly once, on the first call.
    // Why:
    //     The closure builds both arrays from `CI` and then every later caller skips the square roots.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T.getOrInit(() => {
    //   const cs = new Float32Array(8), ca = new Float32Array(8);
    //   for (let i = 0; i < 8; i++) {
    //     const d = Math.sqrt(1 + CI[i] * CI[i]);
    //     cs[i] = 1 / d;
    //     ca[i] = CI[i] / d;
    //   }
    //   return [cs, ca];
    // });
    // ```
    return T.get_or_init(|| {
        // What:
        //     `let mut cs = [0f32; 8];` and `let mut ca = [0f32; 8];` allocate the two fixed arrays that
        //     will hold the cosine-like and sine-like rotation weights for the eight distances.
        //     They are `mut` because the loop below fills each slot.
        // Why:
        //     `cs` and `ca` are returned together as one tuple and moved into the `OnceLock` once
        //     filled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cs = new Float32Array(8);
        // const ca = new Float32Array(8);
        // ```
        let mut cs = [0f32; 8];
        let mut ca = [0f32; 8];
        // What:
        //     `for i in 0..8` walks the eight coefficient indices,
        //     `let d = (1.0 + CI[i] * CI[i]).sqrt();` computes the denominator `sqrt(1 + ci^2)`,
        //     `cs[i] = 1.0 / d;` stores the cosine weight,
        //     and `ca[i] = CI[i] / d;` stores the sine-like weight with the negative table sign.
        //     `.sqrt()` is the `f32` square-root method.
        // Why:
        //     Dividing by `d` makes each pair's rotation matrix orthogonal,
        //     so `cs^2 + ca^2 = 1` and the butterfly preserves energy;
        //     the negative `CI[i]` gives `ca` its opposite sign to the cosine,
        //     which is what cancels the transform's mirror leakage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 8; i++) {
        //   const d = Math.sqrt(1 + CI[i] * CI[i]);
        //   cs[i] = 1 / d;
        //   ca[i] = CI[i] / d;
        // }
        // ```
        for i in 0..8 {
            let d = (1.0 + CI[i] * CI[i]).sqrt();
            cs[i] = 1.0 / d;
            ca[i] = CI[i] / d;
        }
        // What:
        //     `return (cs, ca);` packages both finished arrays into a tuple and returns it as the
        //     closure's value,
        //     which `get_or_init` stores in `T`.
        //     The parentheses form a tuple, Rust's fixed group of two values.
        // Why:
        //     The butterfly loader needs both arrays together,
        //     and borrowing one tuple gives two slice references from one lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [cs, ca];
        // ```
        return (cs, ca);
    });
}

/// What:
///     `reduce` applies cross-subband alias-cancellation butterflies in place to a full 576-line
///     spectrum for the given granule side information.
///     Its sibling `reduce_live` takes the silent-top watermark and returns its new value;
///     this wrapper passes `SUBBANDS` (32),
///     meaning no subband is promised silent.
/// Why:
///     `antialias_tests.rs` and `decode_tests.rs` have a complete spectrum and call this wrapper;
///     the production decoder calls `reduce_live` from `decode/mod.rs::TransformState::granule_to_pcm`
///     so it can skip top subbands already known to be zero.
///     This wrapper exists only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function reduce(gi: GranuleSideInfo, lines: Float32Array): void {
///   reduceLive(gi, lines, 32);
/// }
/// ```
#[cfg(test)]
pub fn reduce(
    gi: &GranuleSideInfo,
    lines: &mut [f32; GRANULE_LINES],
) {
    // What:
    //     `reduce_live(gi, lines, SUBBANDS);` calls the watermark-aware implementation with
    //     `live = SUBBANDS = 32`,
    //     borrowing `lines` mutably so the butterflies write in place.
    //     The returned `usize` is discarded because the caller did not track a watermark.
    // Why:
    //     Passing 32 makes every long-block boundary eligible,
    //     which is the plain full-spectrum alias reduction this wrapper promises.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reduceLive(gi, lines, SUBBANDS);
    // ```
    reduce_live(gi, lines, SUBBANDS);
}

/// What:
///     `reduce_live` applies the butterflies for a spectrum whose lines are known to be positive zero
///     from subband `live` up,
///     and returns the subband index from which the lines are positive zero afterwards.
///     `gi` decides whether alias reduction runs at all and how many boundaries:
///     a pure short block wants none,
///     a mixed short block wants one,
///     and a long or Start/Stop block wants all 31.
///     `lines` is modified in place;
///     `live` is clamped through the boundary count.
/// Why:
///     The decoder tracks the highest non-silent subband to skip work above it.
///     Edges between two positive-zero subbands stay positive zero under the butterflies,
///     because `0 * cs - 0 * ca` is `0 - (-0) = +0` and `0 * cs + 0 * ca` is `0 + (-0) = +0` with `ca < 0 < cs`.
///     So only the boundaries below the live region need to run,
///     and the boundary just above the last live subband can carry a nonzero value into the next subband,
///     so the returned watermark can rise by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function reduceLive(gi: GranuleSideInfo, lines: Float32Array, live: number): number {
///   const isShort = gi.windowSwitching && gi.blockType === BlockType.Short;
///   const wanted = isShort ? (gi.mixedBlock ? 1 : 0) : 31;
///   const boundaries = Math.min(wanted, live);
///   butterflies(lines, boundaries);
///   return boundaries > 0 ? Math.min(Math.max(live, boundaries + 1), 32) : live;
/// }
/// ```
pub(super) fn reduce_live(
    gi: &GranuleSideInfo,
    lines: &mut [f32; GRANULE_LINES],
    live: usize,
) -> usize {
    // What:
    //     `let is_short = gi.window_switching && gi.block_type == BlockType::Short;` is true for a
    //     short block with window switching enabled.
    // Why:
    //     Pure short blocks use a different alias structure and skip alias reduction,
    //     while the mixed and non-short cases take the boundary counts below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isShort = gi.windowSwitching && gi.blockType === BlockType.Short;
    // ```
    let is_short = gi.window_switching && gi.block_type == BlockType::Short;
    // What:
    //     `let wanted = if is_short { usize::from(gi.mixed_block) } else { 31 };` chooses how many
    //     subband boundaries the block type wants:
    //     a pure short block wants 0,
    //     a mixed short block wants 1 (the edge between its two long subbands 0 and 1),
    //     and every Long, Start or Stop block wants all 31 edges.
    //     `usize::from(bool)` converts `true` to 1 and `false` to 0.
    //     The plain comment above states the same three cases.
    // Why:
    //     Alias reduction is defined for long subbands;
    //     a mixed block has only its lowest two subbands long,
    //     so only their shared edge is reduced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = isShort ? (gi.mixedBlock ? 1 : 0) : 31;
    // ```
    // Subband boundaries to butterfly: none for pure short, 1 for the long part
    // of a mixed block, all 31 for long blocks.
    let wanted = if is_short {
        usize::from(gi.mixed_block)
    } else {
        31
    };
    // What:
    //     `let boundaries = wanted.min(live);` limits the wanted edge count to `live`,
    //     the number of subbands that may be nonzero.
    // Why:
    //     An edge whose lower side is already beyond `live` lies between two positive-zero subbands,
    //     where a butterfly would leave every bit unchanged,
    //     so skipping it saves work without changing the result.
    //     With `live = 0` no edge runs;
    //     with `live = 1` the first edge runs even if only subband 0 holds values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundaries = Math.min(wanted, live);
    // ```
    let boundaries = wanted.min(live);
    // What:
    //     `butterflies(lines, boundaries);` applies the butterfly loop to the first `boundaries`
    //     subband edges of `lines`,
    //     modifying the spectrum in place.
    // Why:
    //     This is the one call that mixes adjacent bands; the wrapper functions around it only decide
    //     how many edges and where the silent watermark ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // butterflies(lines, boundaries);
    // ```
    butterflies(lines, boundaries);
    // What:
    //     `if boundaries > 0 { return live.max(boundaries + 1).min(SUBBANDS); } return live;`
    //     raises the watermark when at least one boundary ran:
    //     the edge just above the last live subband can carry a value across,
    //     so the output is known zero only from `boundaries + 1` up,
    //     and taking `max(live, boundaries + 1)` keeps the watermark from moving down.
    //     The `.min(SUBBANDS)` clamps the result to 32.
    //     For example,
    //     `live = 1` with a long block runs boundary 0 and returns `max(1, 2) = 2`;
    //     `live = 32` runs 31 boundaries and returns 32;
    //     `live = 0` runs none and returns 0.
    // Why:
    //     The caller uses the returned watermark to tell the IMDCT which top subbands are silent;
    //     overstating it would skip writing a subband that just received a nonzero value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (boundaries > 0) return Math.min(Math.max(live, boundaries + 1), 32);
    // return live;
    // ```
    // The edge above the last live subband carries values across it.
    if boundaries > 0 {
        return live.max(boundaries + 1).min(SUBBANDS);
    }
    return live;
}

/// What:
///     `butterflies` runs the butterfly loop over the first `boundaries` subband edges of `lines`.
///     On x86-64 with SIMD enabled,
///     it calls the AVX-compiled copy `butterflies_avx`;
///     otherwise it calls `butterflies_on::<Here>`,
///     the safe generic implementation compiled for the target's baseline registers.
/// Why:
///     One dispatch point lets every caller use whichever implementation is fastest on this CPU,
///     while both implementations run the same safe lane code and produce bit-identical results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function butterflies(lines: Float32Array, boundaries: number): void {
///   if (isX86_64() && useSimd()) { butterfliesAvx(lines, boundaries); return; }
///   butterfliesOn<Here>(lines, boundaries);
/// }
/// ```
fn butterflies(
    lines: &mut [f32; GRANULE_LINES],
    boundaries: usize,
) {
    // What:
    //     The `#[cfg(target_arch = "x86_64")] if super::isa::use_simd() { ... }` block checks once
    //     whether this x86-64 CPU has AVX and the shipping path wants SIMD,
    //     then calls `butterflies_avx(lines, boundaries);` inside an `unsafe` block and returns.
    //     The SAFETY comment says `use_simd()` means AVX here.
    // Why:
    //     The AVX copy processes eight `f32`s per register instruction;
    //     `use_simd()` combines CPU feature detection with the test-only override,
    //     so no other target or scalar-forced test enters the unsafe call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isX86_64() && useSimd()) { butterfliesAvx(lines, boundaries); return; }
    // ```
    #[cfg(target_arch = "x86_64")]
    if super::isa::use_simd() {
        // SAFETY: `use_simd()` means AVX here.
        return unsafe { butterflies_avx(lines, boundaries) };
    }
    // What:
    //     `butterflies_on::<Here>(lines, boundaries);` runs the generic lane implementation with `L`
    //     set to `Here`,
    //     the target's always-available register lane type.
    //     The `::<Here>` syntax supplies the single generic type parameter explicitly,
    //     which Rust usually infers.
    // Why:
    //     On AArch64 and wasm this is the NEON or SIMD128 baseline path,
    //     and on x86-64 without AVX it is the SSE baseline path;
    //     the scalar targets use the `Plain` array implementation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // butterfliesOn(Here, lines, boundaries);
    // ```
    butterflies_on::<Here>(lines, boundaries);
}

/// What:
///     `butterflies_avx` is the AVX-compiled entry for the alias-reduction loop:
///     it calls `butterflies_on::<crate::lanes::Avx>(lines, boundaries)`.
///     Its sibling `butterflies` calls it only after checking SIMD availability.
/// Why:
///     `crate::lanes::Avx` implements the same `Lanes` operations with eight-lane `__m256` registers,
///     and compiling `butterflies_on` inside a `#[target_feature(enable = "avx")]` function lets
///     the compiler emit those instructions for the whole loop.
///     No raw intrinsic lives here:
///     the safe generic loop stays bounds-checked.
///
/// # Safety
///     The caller must have verified that the CPU supports AVX,
///     because calling this function on a CPU without AVX executes invalid instructions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function butterfliesAvx(lines: Float32Array, boundaries: number): void {
///   butterfliesOn(Avx, lines, boundaries);
/// }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn butterflies_avx(
    lines: &mut [f32; GRANULE_LINES],
    boundaries: usize,
) {
    // What:
    //     `butterflies_on::<crate::lanes::Avx>(lines, boundaries);` instantiates the generic loop
    //     with the AVX lane type.
    // Why:
    //     It reuses the one tested butterfly formula instead of writing a second AVX copy by hand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // butterfliesOn(Avx, lines, boundaries);
    // ```
    butterflies_on::<crate::lanes::Avx>(lines, boundaries);
}

/// What:
///     `butterflies_on<L: Lanes>` runs the alias-reduction butterfly loop over the first `boundaries`
///     subband edges using lane type `L`.
///     It loads the eight `(cs, ca)` weights into two lane registers,
///     then for each edge takes the eight lines below the edge nearest first and the eight lines
///     above it nearest first,
///     and replaces them with the rotation:
///     `below' = below * cs - above * ca`,
///     `above' = above * cs + below * ca`.
///     Its sibling implementations are not duplicated per CPU because `L` provides `load`,
///     `reversed`,
///     `mul`,
///     `sub`,
///     `add` and `store` for `Plain`,
///     `Here` and `Avx`.
/// Why:
///     Each adjacent pair near a boundary is a leak of one band's mirror into the other;
///     rotating the pair by the table's orthonormal angle mixes an equal and opposite copy into the
///     neighbor so the inverse transform's mirror cancels it.
///     The generic loop is safe:
///     slice indexing and `split_first_chunk_mut` check all bounds,
///     and the lane operations only carry bits to and from those checked chunks.
///     The AVX entry calls this same function inside a target-feature function,
///     so the SIMD type adds vector width without a second formula to review.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function butterfliesOn<L>(lines: Float32Array, boundaries: number): void {
///   const [csW, caW] = weights();
///   const cs = L.load(csW), ca = L.load(caW);
///   for (let edge = 0; edge < boundaries; edge++) {
///     const below = lines.subarray(10 + 18 * edge, 18 + 18 * edge);
///     const above = lines.subarray(18 + 18 * edge, 26 + 18 * edge);
///     const a = L.reversed(L.load(below));
///     const b = L.load(above);
///     L.store(below, L.reversed(L.sub(L.mul(a, cs), L.mul(b, ca))));
///     L.store(above, L.add(L.mul(b, cs), L.mul(a, ca)));
///   }
/// }
/// ```
#[allow(clippy::inline_always)] // compiled for its caller's lanes
#[inline(always)]
fn butterflies_on<L: Lanes>(
    lines: &mut [f32; GRANULE_LINES],
    boundaries: usize,
) {
    // What:
    //     `let (cs_weights, ca_weights) = weights();` destructures the borrowed pair of weight arrays.
    //     `let cs = L::load(cs_weights);` and `let ca = L::load(ca_weights);` load the eight weights
    //     into two lane registers of type `L`.
    //     `L::load` takes `&[f32; 8]` and returns the lane type;
    //     `cs_weights` and `ca_weights` are borrowed slices that coerce to that fixed array reference.
    // Why:
    //     The weights are identical for every subband edge,
    //     so loading them once before the loop avoids re-reading them for each of the 31 boundaries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [csWeights, caWeights] = weights();
    // const cs = L.load(csWeights);
    // const ca = L.load(caWeights);
    // ```
    let (cs_weights, ca_weights) = weights();
    let cs = L::load(cs_weights);
    let ca = L::load(ca_weights);
    // What:
    //     `for edge in lines[10..].chunks_mut(SUBBAND_LINES).take(boundaries)` splits the slice
    //     starting at line 10 into mutable 18-line chunks and walks the first `boundaries` chunks.
    //     Chunk `k` starts at line `10 + 18k`:
    //     its first 8 lines are the lines below boundary `k + 1` nearest first in reverse order of
    //     distance,
    //     and the next chunk offset starts exactly one subband later,
    //     because `10 = 18 - 8`.
    //     For example,
    //     boundary 0 between subbands 0 and 1 has its below lines 10..17 and above lines 18..25,
    //     all inside the first 18-line chunk starting at line 10.
    // Why:
    //     Each subband edge needs only the eight lines closest to it on each side;
    //     the chunk shape matches those 8 below lines plus the 8 above lines inside one 18-line
    //     window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let edge = 0; edge < boundaries; edge++) {
    //   const chunk = lines.subarray(10 + 18 * edge, 28 + 18 * edge);
    // ```
    for edge in lines[10..].chunks_mut(SUBBAND_LINES).take(boundaries) {
        // What:
        //     `let Some((below, rest)) = edge.split_first_chunk_mut::<8>() else { return; };`
        //     splits the 18-line chunk into its first 8 lines as a fixed `&mut [f32; 8]` reference
        //     named `below` and the remaining 10 lines as `rest`.
        //     The `let ... else` returns early if the chunk is shorter than 8 lines;
        //     this cannot happen for a full 18-line chunk but keeps the type fixed without a panic.
        //     The dot-dot pattern `let Some((below, rest))` destructures the `Option` tuple returned
        //     by `split_first_chunk_mut`.
        // Why:
        //     The first 8 lines of the chunk are the `below` side of this boundary;
        //     fixed-size references let `L::load` and `L::store` work on exact 8-float arrays with no
        //     bounds checks inside the lane operations.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const below = chunk.subarray(0, 8);
        //   const rest = chunk.subarray(8);
        // ```
        let Some((below, rest)) = edge.split_first_chunk_mut::<8>() else {
            return;
        };
        // What:
        //     `let Some(above) = rest.first_chunk_mut::<8>() else { return; };` takes the first 8 lines
        //     of `rest` as the fixed `&mut [f32; 8]` reference `above`.
        //     It again returns early when `rest` is shorter than 8,
        //     which cannot happen for the 18-line chunk but keeps the type sound.
        // Why:
        //     Those 8 lines are the `above` side of the boundary;
        //     the chunk starts at line `18k + 10`,
        //     so `below` covers lines `18k + 10 .. 18k + 18` (last 8 of subband `k`),
        //     and `above` covers lines `18k + 18 .. 18k + 26` (first 8 of subband `k + 1`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const above = rest.subarray(0, 8);
        // ```
        let Some(above) = rest.first_chunk_mut::<8>() else {
            return;
        };
        // What:
        //     `let (a, b) = (L::load(below).reversed(), L::load(above));` loads both sides into lane
        //     vectors and reverses the `below` vector:
        //     `L::load(below)` reads the 8 below lines in memory order from farthest to nearest,
        //     `.reversed()` puts the nearest line (index 17 of the subband) in lane 0 and the farthest
        //     (index 10) in lane 7;
        //     `L::load(above)` keeps the above lines in nearest-first order (index 18 in lane 0,
        //     index 25 in lane 7).
        //     So lane `i` of both `a` and `b` is the pair at distance `i` from the boundary.
        // Why:
        //     The table's coefficient `cs[i]` and `ca[i]` must multiply the pair at distance `i`;
        //     reversing the below side aligns that lane order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const a = L.reversed(L.load(below));
        //   const b = L.load(above);
        // ```
        let (a, b) = (L::load(below).reversed(), L::load(above));
        // What:
        //     `a.mul(cs).sub(b.mul(ca)).reversed().store(below);` computes the new below side:
        //     lane `i` becomes `a[i] * cs[i] - b[i] * ca[i]`;
        //     `.reversed()` puts the lanes back into memory order and `.store(below)` writes them into
        //     the 8-line `below` chunk.
        //     `b.mul(cs).add(a.mul(ca)).store(above);` computes the new above side:
        //     lane `i` becomes `b[i] * cs[i] + a[i] * ca[i]` and stores it directly in nearest-first
        //     order.
        //     With `bu = 1` below and `bd = 0` above at the nearest line,
        //     the below value becomes `0.85749` and the above value becomes `-0.51450`;
        //     the pair's squared energy stays 1.
        // Gotcha:
        //     The `.reversed()` before `.store(below)` belongs to the output because the input was
        //     reversed; forgetting it would put the farthest pair's result at the nearest line.
        // Why:
        //     This rotation is the alias-reduction butterfly itself:
        //     `bu' = bu * cs - bd * ca`,
        //     `bd' = bd * cs + bu * ca`.
        //     Its opposite signs cancel the mirrored leakage and its orthogonal weights preserve energy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   L.store(below, L.reversed(L.sub(L.mul(a, cs), L.mul(b, ca))));
        //   L.store(above, L.add(L.mul(b, cs), L.mul(a, ca)));
        // }
        // ```
        a.mul(cs).sub(b.mul(ca)).reversed().store(below);
        b.mul(cs).add(a.mul(ca)).store(above);
    }
}

/// What:
///     `tests` is the sidecar test module in `antialias_tests.rs` beside this file.
///     It checks that the orthogonal butterflies preserve a long block's energy and that a pure short
///     block is left unchanged.
/// Why:
///     The repository keeps unit tests in sidecar files so the production alias-reduction code stays
///     short and a reader does not have to pass test fixtures before seeing the butterflies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './antialias_tests.ts'; // only in the test runner
/// ```
#[cfg(test)]
#[path = "antialias_tests.rs"]
mod tests;
