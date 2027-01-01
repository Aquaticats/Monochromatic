//! What:
//!     Huffman decoding of the quantized spectrum of one MP3 granule and channel.
//!     MP3 does not store the 576 frequency-line values directly;
//!     it stores the ones that are not zero as variable-length codes,
//!     giving the most common numbers the shortest bit strings.
//!     This module turns those bit strings back into signed integers,
//!     and in the fused paths multiplies each one by its band's gain on the way out.
//!     The spectrum is split in two regions:
//!     `big_values` holds pairs `(x, y)` drawn from up to three regions,
//!     each with one of 32 ISO pair codebooks,
//!     and `count1` holds groups of four values `(v, w, x, y)`,
//!     each value is minus one or zero or plus one,
//!     from one of two quad codebooks.
//!     The remaining lines up to 576 are zero and are not stored at all.
//!     For example,
//!     in pair codebook 1 the codeword `000` means `(1, 1)`;
//!     the next two bits are the signs of `x` and `y`,
//!     so `000 1 0` reads `(-1, +1)`.
//!     In quad codebook B the codeword `0101` is index 10 = `(1, 0, 1, 0)`;
//!     the two following sign bits `1 0` turn it into `(-1, 0, +1, 0)`.
//! Why:
//!     This is the first step that recovers musical signal from a compressed frame.
//!     A wrong code length or sign flips the spectrum and is audible immediately as noise.
//!     Keeping the bit reader,
//!     the codebook lookup tables and the two output sinks in separate files lets a reader check one rule at a time:
//!     bits in,
//!     symbols out,
//!     then values scaled into floats.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // decode.ts re-exports the decoder entry points used by the frame pipeline.
//! export { decode, decodeDequantLong, decodeDequantCoded, decodeDequantShort } from './granule_decoder.ts';
//! ```

// What:
//     `#![warn(...)]` turns on three Clippy lints for every file under this module.
//     The lints watch casts from a wider integer to a narrower one (`cast_possible_truncation`),
//     from a negative signed integer to an unsigned one (`cast_sign_loss`),
//     and from an unsigned or wider integer to a signed one that can change sign (`cast_possible_wrap`).
// Why:
//     Huffman data comes from untrusted bytes;
//     keeping these lints on forces every narrowing cast to be masked, bounded or justified,
//     so malformed input cannot silently wrap into a wrong coefficient.
//
// In TS you'd write (pseudocode):
// ```ts
// // TypeScript has no narrowing cast lint; numeric conversions are explicit helpers here.
// ```
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `bit_cache` holds the 64-bit bit window used by the fast decoder.
/// Why:
///     Reading one bit at a time through a bounds-checked byte slice is slow,
///     and the fast pair and quad loops take several fields per codeword.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitCache } from './huffman/bit_cache.ts';
/// ```
mod bit_cache;

/// What:
///     `canonical_codebook` holds `HuffBook`,
///     the prefix-free codebook with a one-level lookup table and a second-level table for long codes,
///     and the slow bit-by-bit scan kept as the test oracle.
/// Why:
///     Both pair and quad tables are books of codewords;
///     one implementation of prefix code lookup serves all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { HuffBook } from './huffman/canonical_codebook.ts';
/// ```
mod canonical_codebook;

/// What:
///     `fast_pair_table` builds and caches the flat lookup table for a pair codebook,
///     including sign bits in its slots where they fit.
/// Why:
///     The hot path resolves a whole pair in one table lookup;
///     building the table from the canonical arrays happens lazily once per book.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { FastPair, fastPair, buildPair } from './huffman/fast_pair_table.ts';
/// ```
mod fast_pair_table;

/// What:
///     `fast_quad_table` builds and caches the flat 10-bit lookup table for the two count1 quad codebooks.
/// Why:
///     A quad codeword plus four sign bits fits in 10 bits,
///     so one lookup resolves all four values and their signs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { fastQuad } from './huffman/fast_quad_table.ts';
/// ```
mod fast_quad_table;

/// What:
///     `granule_decoder` holds the production `decode_dequant_coded` entry point,
///     the test-only `decode` and `decode_dequant_long` references,
///     and the shared `decode_into` loop that drives pair and quad decoding.
/// Why:
///     Production needs already-scaled lines for long blocks,
///     while tests need plain coefficients and a zero-filled two-pass reference;
///     one shared loop with a sink trait keeps the paths on the same bit rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { decode, decodeDequantLong, decodeDequantCoded } from './huffman/granule_decoder.ts';
/// ```
mod granule_decoder;

/// What:
///     `line_sinks` holds the `LineSink` trait and its two long-block implementations,
///     one writing integer coefficients (`IntSink`) and one writing dequantized floats (`DeqSink`).
/// Why:
///     The decode loop needs to hand out each decoded value without knowing whether the caller wants integers or floats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { LineSink, IntSink, DeqSink } from './huffman/line_sinks.ts';
/// ```
mod line_sinks;

/// What:
///     `lut_filling` holds the two helpers that fill lookup-table slots and apply sign bits to magnitudes.
/// Why:
///     The pair and quad table builders both turn a codeword prefix into all matching table slots;
///     one shared helper keeps that bit spread identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { fill, applySigns } from './huffman/lut_filling.ts';
/// ```
mod lut_filling;

/// What:
///     `pair_decoder` holds the loop that decodes one region of big-value pairs from the bit cache,
///     including the fallback for a codeword longer than the fast table.
/// Why:
///     Pair decoding has its own bit-budget and linbits rules;
///     keeping it beside the shared decode body separates those rules from the quad loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { decodePairs } from './huffman/pair_decoder.ts';
/// ```
mod pair_decoder;

/// What:
///     `pair_table` holds `PairTable`:
///     the square codebook with its dimension and linbits count,
///     and the slow reference reader for one pair.
/// Why:
///     A pair symbol is an index into a square grid;
///     this type states the grid size and the escape width that index needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { PairTable } from './huffman/pair_table.ts';
/// ```
mod pair_table;

/// What:
///     `quad_table` holds `QuadTable`:
///     the 16-entry codebook for count1 quads,
///     and the slow reference reader for one quad.
/// Why:
///     The fast quad lookup is checked against this simple reader;
///     the type also carries the canonical code arrays used to build the fast table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { QuadTable } from './huffman/quad_table.ts';
/// ```
mod quad_table;

/// What:
///     `reference_decoder` holds the original bit-at-a-time decoder,
///     and is compiled only for tests.
/// Why:
///     `fast_decode_matches_reference` in `huffman_tests.rs` proves every fast path equal to this simple
///     version on every codeword and random streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { decodeReference } from './huffman/reference_decoder.ts';
/// ```
#[cfg(test)]
mod reference_decoder;

/// What:
///     `region_bounds` computes the line indices where the three pair-table regions start and end.
/// Why:
///     The stream selects a codebook per region;
///     long and window-switched blocks derive those boundaries by different rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { regionBounds } from './huffman/region_bounds.ts';
/// ```
mod region_bounds;

/// What:
///     `short_block_sink` holds the short-block fused decoder that reorders values into subband order as they are decoded.
/// Why:
///     Short blocks interleave three windows;
///     reordering during decode avoids a second pass over the spectrum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { decodeDequantShort } from './huffman/short_block_sink.ts';
/// ```
mod short_block_sink;

/// What:
///     `pub use canonical_codebook::HuffBook` re-exports the prefix-free codebook type at this module's path.
/// Why:
///     The codebook arrays in `codebooks.rs` and tests outside this module name `HuffBook` through `huffman`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { HuffBook } from './huffman/canonical_codebook.ts';
/// ```
pub use canonical_codebook::HuffBook;

/// What:
///     These re-exports expose the integer pair decoder and the fused long-block dequantizing decoder.
/// Why:
///     `fused_short_blocks_match_two_pass`,
///     `fused_dequant_matches_two_pass` and
///     `fast_decode_matches_reference` in `huffman_tests.rs` call these test-only references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only: export { decode, decodeDequantLong } from './huffman/granule_decoder.ts';
/// ```
#[cfg(test)]
pub use granule_decoder::{
    decode,
    decode_dequant_long,
};

/// What:
///     This re-export exposes the fused long-block decoder that leaves lines above its returned watermark untouched.
/// Why:
///     The frame decoder reuses its spectrum buffer and clears only the lines a granule touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { decodeDequantCoded } from './huffman/granule_decoder.ts'; // crate internal
/// ```
pub(crate) use granule_decoder::decode_dequant_coded;

/// What:
///     `pub use pair_table::PairTable` re-exports the big-value pair codebook type.
/// Why:
///     The codebook tables in `codebooks.rs` build values of this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { PairTable } from './huffman/pair_table.ts';
/// ```
pub use pair_table::PairTable;

/// What:
///     `pub use quad_table::QuadTable` re-exports the count1 quad codebook type.
/// Why:
///     The codebook tables and the test oracle name this type through `huffman`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { QuadTable } from './huffman/quad_table.ts';
/// ```
pub use quad_table::QuadTable;

/// What:
///     This re-export exposes the short-block fused decoder that reorders values into subband order.
/// Why:
///     The frame pipeline calls it for window-switched short blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { decodeDequantShort } from './huffman/short_block_sink.ts'; // crate internal
/// ```
pub(crate) use short_block_sink::decode_dequant_short;

/// What:
///     This re-export exposes the slow reference decoder to tests.
/// Why:
///     `fast_decode_matches_reference` in `huffman_tests.rs` compares the fast decoder against it
///     bit for bit;
///     it is compiled only for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { decodeReference } from './huffman/reference_decoder.ts'; // tests only
/// ```
#[cfg(test)]
pub use reference_decoder::decode_reference;

/// What:
///     These test-only imports bring `build_pair` and `fast_pair` into this module so the sidecar test can call them through `super::*`.
/// Why:
///     The test checks that codebooks sharing one fast table produce the same table as an individual build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildPair, fastPair } from './huffman/fast_pair_table.ts';
/// ```
#[cfg(test)]
use self::fast_pair_table::{
    build_pair,
    fast_pair,
};

/// What:
///     This test-only import brings `region_bounds` into this module so the sidecar test can call it through `super::*`.
/// Why:
///     The boundary test needs to check the region rules of long and short and start blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { regionBounds } from './huffman/region_bounds.ts';
/// ```
#[cfg(test)]
use self::region_bounds::region_bounds;

/// What:
///     `tests` declares the sidecar file `huffman_tests.rs` as the test module for these Huffman files.
/// Why:
///     Repository policy keeps unit tests in `_tests.rs` sidecars so the implementation files stay readable at a glance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './huffman_tests.ts'; // only in the test runner
/// ```
#[cfg(test)]
#[path = "huffman_tests.rs"]
mod tests;
