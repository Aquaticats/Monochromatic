//! What:
//!     Spectral Huffman decoding down to signed tuples and their dequantised coefficients.
//!     AAC compresses a band of 2 or 4 quantized spectral values into one variable-length Huffman codeword,
//!     optionally followed by one sign bit per nonzero value (unsigned books) or a variable-length escape value (book 11).
//!     For example in book 7 the codeword 0x0C (4 bits `1100`) decodes to symbol index 24 = magnitudes `(3, 0)`,
//!     and the next sign bit makes it `(-3, 0)` or `(3, 0)`.
//!     The module is split into four sibling files:
//!     `spectral_fast_table.rs` builds a flat 2048-entry table per codebook,
//!     `spectral_bit_cache.rs` holds the 64-bit look-ahead and the one-tuple step,
//!     `spectral_generic.rs` keeps the generic fallback and oracle for long or slow symbols,
//!     and `spectral_dequant.rs` runs a whole band and optionally dequantises in the same loop.
//!     This file re-exports the entry points the channel decoder uses and holds the tests.
//! Why:
//!     Decoding spectral tuples is one of the two hot loops of AAC-LC and AAC Main;
//!     one table load per tuple replaced the original digit unpacking and per-sign branch,
//!     and the tests prove both routes yield the same integers and bit positions.
//!     Splitting the code keeps every source file inside the repository's 300-code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { fastBook, FastBook, FAST_BITS } from './spectral_fast_table.ts';
//! export { decodeRun, decodeRunDequant, SmallPow43 } from './spectral_dequant.ts';
//! ```

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     The private `spectral_bit_cache` module holds the 64-bit look-ahead cache and the inline tuple step.
/// Why:
///     The hot loop's bit cache and tuple decoding live together in their own source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as spectralBitCache from './spectral_bit_cache.ts';
/// ```
#[path = "spectral_bit_cache.rs"]
mod spectral_bit_cache;
/// What:
///     The private `spectral_dequant` module holds `decode_run`,
///     the fused `decode_run_dequant` and `SmallPow43`.
/// Why:
///     Band decoding and dequantisation share the inline loop and live in their own source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as spectralDequant from './spectral_dequant.ts';
/// ```
#[path = "spectral_dequant.rs"]
mod spectral_dequant;
/// What:
///     The private `spectral_fast_table` module contains the flat 2048-entry table builder and its layout constants;
///     this file re-exports the public pieces of those files.
/// Why:
///     Splitting the table builder into a file of its own keeps each file within the line budget;
///     the module stays private because callers reach it through the re-exports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as spectralFastTable from './spectral_fast_table.ts';
/// ```
#[path = "spectral_fast_table.rs"]
mod spectral_fast_table;
/// What:
///     The private `spectral_generic` module holds `slow_tuple` and `escapes`,
///     the generic fallback path.
/// Why:
///     Keeping the cold generic code separate lets the compiler keep it out of the hot loop and gives the tests an oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as spectralGeneric from './spectral_generic.ts';
/// ```
#[path = "spectral_generic.rs"]
mod spectral_generic;

/// What:
///     The re-exports of `SmallPow43`,
///     `decode_run` and `decode_run_dequant` make the band entry points reachable as `decode::spectral::SmallPow43`,
///     `decode::spectral::decode_run` and `decode::spectral::decode_run_dequant`,
///     the paths `decode/channel.rs` already calls.
///     `SmallPow43` is the small `|q|^(4/3)` table,
///     `decode_run` writes integer tuples to scratch,
///     and `decode_run_dequant` writes dequantised floats straight to the coefficient buffer.
/// Why:
///     Keeping the existing module path means the channel decoder needs no edit;
///     the implementation lives in `spectral_dequant.rs` to keep files within the line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { SmallPow43, decodeRun, decodeRunDequant } from './spectral_dequant.ts';
/// ```
pub use spectral_dequant::{
    SmallPow43,
    decode_run,
    decode_run_dequant,
};
/// What:
///     The re-export of `fast_book` makes the flat table getter reachable as `decode::spectral::fast_book`,
///     the path `decode/channel.rs` calls for each coded band.
///     `fast_book(cbn)` builds or returns the process-wide 2048-entry table for spectral book `cbn`.
/// Why:
///     The channel decoder asks for the table once per band and passes it to `decode_run` or `decode_run_dequant`;
///     keeping the module path unchanged means no caller edit is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { fastBook } from './spectral_fast_table.ts';
/// ```
pub use spectral_fast_table::fast_book;

/// What:
///     The sidecar test module `spectral_tests` (file `spectral_tests.rs`) holds the checks that the fast tables,
///     the fused dequantiser and the generic decoder agree on every codeword and tail pattern.
/// Why:
///     Tests live in sidecar files by repository rule;
///     they need private access to this module's internals,
///     so they remain a child module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // built in: vitest imports the test file directly
/// ```
#[cfg(test)]
#[path = "spectral_tests.rs"]
mod spectral_tests;
