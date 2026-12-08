//! What:
//!  The questions a scan of text asks of one byte,
//!  each answered once for the whole crate:
//!  whether the byte is the NUL that ends a record of a `-z` listing,
//!  whether it is the line feed that ends a line,
//!  whether it is the space that separates two words,
//!  whether it is the slash that separates two parts of a path,
//!  which four bytes Git's own word splitting calls whitespace,
//!  and the slash question about a character rather than a byte.
//! Why:
//!  Debt ledger item 12 counted 104 copies of four one-line byte tests in 81 files,
//!  each named in its own file because a scan hands a named function to `split` or `position`
//!  where a closure would stand (`rust/avoidable-closure`),
//!  and 104 copies of one answer are 104 places a change of that answer has to find.
//!  A file that asks one of these questions calls this file's answer and keeps the reason it asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isNulByte = (byte: number): boolean => byte === 0x00;
//! const isLineFeedByte = (byte: number): boolean => byte === 0x0a;
//! const isSpaceByte = (byte: number): boolean => byte === 0x20;
//! const isSlash = (byte: number): boolean => byte === 0x2f;
//! ```

/// The questions' own controls:
///  the count that holds a copy from creeping back,
///  and one control for each answer below.
#[cfg(test)]
#[path = "the_bytes_that_separate_lines_paths_and_words_tests.rs"]
mod tests;
