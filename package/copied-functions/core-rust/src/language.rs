//! What:
//!     The two source languages this crate reads.
//! Why:
//!     A function header and a comment look different in Rust and TypeScript,
//!     so every reader decides from this one value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // language.ts
//! ```

/// What:
///     `enum Language { Rust, TypeScript }` names the two source languages a caller can hand in.
///     An enum is a closed list of named alternatives,
///     like a TS union of string literals.
/// Why:
///     The caller says which language the bytes hold,
///     and the scanner never guesses from a file name because it is given no file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Language = 'rust' | 'typescript';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    /// Rust source text.
    Rust,
    /// TypeScript source text.
    TypeScript,
}
