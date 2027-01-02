//! What:
//!     The record one found function is reported in.
//! Why:
//!     Later pieces compare records from different files by body checksum,
//!     and print a name and a line beside each mismatch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function-found.ts
//! ```

/// What:
///     `struct Function` is one function found in a source file.
///     `String` is an owned growable text buffer (its sibling `&str` only borrows text),
///     `usize` is the pointer-sized unsigned whole number for counts and line numbers
///     (its siblings `u32` and `u64` have fixed widths),
///     and `u64` is a fixed 64-bit unsigned whole number for the checksum
///     (its sibling `u32` is too narrow for the hash).
/// Why:
///     The checksum is computed while scanning,
///     so the name must be owned after the input bytes are no longer borrowed,
///     and a caller compares the checksum number directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FunctionRecord = {
///   readonly name: string;
///   readonly firstLine: number;
///   readonly codeLines: number;
///   readonly bodyChecksum: bigint;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Function {
    /// What:
    ///     `name: String` is the function's own name as written in the source,
    ///     including a Rust raw identifier's `r#` prefix.
    /// Why:
    ///     A later message names the function so a reader can find it.
    pub name: String,
    /// What:
    ///     `first_line: usize` is the one-based number of the source line
    ///     where the function declaration starts,
    ///     not the line where its body opens.
    /// Why:
    ///     A message points a reader at the declaration line.
    pub first_line: usize,
    /// What:
    ///     `code_lines: usize` counts the non-blank,
    ///     non-comment lines inside the body,
    ///     without the declaration or its braces.
    /// Why:
    ///     The caller's smallest-line threshold is applied to this count.
    pub code_lines: usize,
    /// What:
    ///     `body_checksum: u64` is the stable hash of the body's trimmed code lines.
    /// Why:
    ///     Another build of the program compares this number after reading it back from disk.
    pub body_checksum: u64,
}
