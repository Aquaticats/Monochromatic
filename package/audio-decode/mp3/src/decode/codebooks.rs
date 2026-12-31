//! What:
//!     The canonical ISO/IEC 11172-3 Table B.7 Huffman codebook numbers.
//!     MP3 assigns short bit codes to the numbers that occur most often in a spectrum.
//!     There are 32 pair codebooks for big-value pairs `(x, y)`,
//!     each a square grid of side `dim` whose symbol index is `x * dim + y`,
//!     and two quad codebooks for count1 values `(v, w, x, y)` whose 16 indices are the four magnitude bits.
//!     For example pair codebook 1 is a 2 by 2 grid where index 3 means `(1, 1)`.
//!     Pair tables 16 through 23 all use codebook 13 with different linbits escape widths,
//!     and tables 24 through 31 all use codebook 14 with different linbits widths.
//!     Table indices 0 and 4 and 14 are empty placeholders.
//!     The numbers below were emitted from the standard table by `scratchpad/mp3emit.py` in the imported source;
//!     `all_codebooks_complete_and_prefix_free` in `huffman_tests.rs` checks every book is complete and prefix-free.
//!     That test also guards the transcribed numbers against many transcription mistakes.
//! Why:
//!     The decoder never reads these numbers from the stream;
//!     they are fixed standard data shared by every encoder and decoder.
//!     Splitting the data from the table definitions keeps both files under the repository code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { PAIR_TABLES } from './codebooks/pair_tables.ts';
//! export { QUAD_A, QUAD_B } from './codebooks/quad_tables.ts';
//! ```

// What:
//     `#![allow(clippy::all)]` turns off Clippy lints for this generated-data module.
// Why:
//     The arrays are generated numbers and must keep their emitted line wrapping and spellings;
//     the repository's readability lints do not apply to numeric tables.
//
// In TS you'd write (pseudocode):
// ```ts
// // No TypeScript analogue; the data has no lint exceptions to carry.
// ```
#![allow(clippy::all)]

/// What:
///     `pair_codebook_data` holds the raw codeword and bit-length arrays for pair tables.
/// Why:
///     The pair table definitions build their `PairTable` values from this standard data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as pairCodebookData from './codebooks/pair_codebook_data.ts';
/// ```
mod pair_codebook_data;

/// What:
///     `pair_tables` pairs each codebook array with its grid dimension and linbits width and exposes `PAIR_TABLES`.
/// Why:
///     The decoder selects a pair table by its 5-bit side-information index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { PAIR_TABLES } from './codebooks/pair_tables.ts';
/// ```
mod pair_tables;

/// What:
///     `quad_tables` defines the two count1 quad codebooks `QUAD_A` and `QUAD_B`.
/// Why:
///     The count1 table-selection bit picks one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { QUAD_A, QUAD_B } from './codebooks/quad_tables.ts';
/// ```
mod quad_tables;

/// What:
///     `PAIR_TABLES` is the public array of 32 borrowed pair tables indexed by table selection.
/// Why:
///     Big-value decoding and the reference oracle both look up by that index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { PAIR_TABLES } from './codebooks/pair_tables.ts';
/// ```
pub use pair_tables::PAIR_TABLES;

/// What:
///     `QUAD_A` and `QUAD_B` are the public two count1 quad tables.
/// Why:
///     The side information's count1 table bit selects one of these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { QUAD_A, QUAD_B } from './codebooks/quad_tables.ts';
/// ```
pub use quad_tables::{
    QUAD_A,
    QUAD_B,
};
