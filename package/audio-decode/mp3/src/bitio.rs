// Monochromatic: use the writer only in decoder tests.
//! What:
//!     The bit I/O module of the MP3 crate.
//!     It gathers the reader that hands out bits from an MP3 main-data buffer one field at a time,
//!     the test-only writer that builds such buffers,
//!     and the sidecar tests for both into one public module path.
//!     The reader lives in `bit_reader.rs`;
//!     the writer lives in `bit_writer.rs`;
//!     the tests live in `bitio_tests.rs` beside this file.
//! Why:
//!     MP3 main data is a tight most-significant-bit-first bitstream decoupled from frame
//!     boundaries by the bit reservoir,
//!     so the decoder operates over one reassembled buffer.
//!     Keeping the reader and writer separate files gives each part a readable length while
//!     this module keeps the `crate::bitio::BitReader` and `crate::bitio::BitWriter` paths
//!     callers already import.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { BitReader } from './bit_reader.ts';
//! export { BitWriter } from './bit_writer.ts';
//! ```

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml): every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `mod bit_reader` declares the child module in `bitio/bit_reader.rs`,
///     the one that defines `BitReader`.
///     `mod` without `pub` makes the module private to this parent,
///     and the `pub use` below re-exports its type at the `bitio` path.
/// Why:
///     Splitting the reader into its own file keeps both files under the line budget,
///     while callers still write `crate::bitio::BitReader`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import the reader module from './bit_reader.ts'
/// ```
mod bit_reader;
/// What:
///     `#[cfg(test)] mod bit_writer` declares the child module in `bitio/bit_writer.rs`
///     only when tests are built,
///     because this crate ships the decoder without an encoder.
///     The type is likewise re-exported only under `#[cfg(test)]`.
/// Why:
///     `huffman_tests.rs` and `scalefactors_tests.rs` build bitstreams with the writer,
///     and `bitio_tests.rs::write_matches_bit_loop` checks the writer itself;
///     release binaries contain no encoder code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only: import the writer from './bit_writer.ts'
/// ```
#[cfg(test)]
mod bit_writer;
/// What:
///     `pub use bit_reader::BitReader;` re-exports the reader type at the crate::bitio path,
///     so callers outside this module write the same path they wrote when both types lived here.
///     `pub use` makes the item public through this module even though the child module is private.
/// Why:
///     The decoder and the Layer I/II reader import `crate::bitio::BitReader`,
///     and moving the definition into a sibling file must not change that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { BitReader } from './bit_reader.ts';
/// ```
pub use bit_reader::BitReader;
/// What:
///     `#[cfg(test)] pub use bit_writer::BitWriter;` re-exports the test-only writer
///     at the `crate::bitio::BitWriter` path in test builds.
/// Why:
///     `huffman_tests.rs`,
///     `scalefactors_tests.rs` and `bitio_tests.rs` import `BitWriter`
///     from the same path they used before the split,
///     and a release build does not compile the writer at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only: export { BitWriter } from './bit_writer.ts';
/// ```
#[cfg(test)]
pub use bit_writer::BitWriter;

/// What:
///     `#[cfg(test)] #[path = "bitio_tests.rs"] mod tests;` loads the sidecar test file
///     beside this file as a test-only child module.
///     `#[path = "..."]` names the file relative to this source file's folder because the
///     module's own folder (`bitio/`) holds the two implementation files instead.
/// Why:
///     The repository moves unit tests into sidecar files named `<stem>_tests.rs`,
///     and this module still sees the reader and writer through `super::*` without exposing
///     them to the rest of the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-only: import './bitio_tests.ts';
/// ```
#[cfg(test)]
#[path = "bitio_tests.rs"]
mod tests;
