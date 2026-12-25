//! What:
//! What keeps `install` from starting a compiler on this computer unless it was told to:
//! the option that tells it,
//! and the answer an installer gives when only a build would install its tool.
//! What the sync does with that answer is in `sync/what_stays_when_a_tool_is_not_built.rs`.
//! Why:
//! A locked tool is downloaded,
//! never compiled (`AGENTS.md`,
//! rule CM7),
//! and a daily run that compiles takes the computer away from the person using it.
//! The `cargo-git` and `go-install` routes can only build,
//! and `cargo binstall` and `uv` build when they find nothing prebuilt,
//! so each of the four asks this module's switch first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compiling-on-this-computer.ts
//! export function wouldCompile(why: string[]): ToolchainError;
//! ```

/// Imports the error type an installer answers with,
/// and the kind that marks this answer.
use super::error::{
    ErrorKind,
    ToolchainError,
};

/// The `install` and `add` option that lets a run build from source here,
/// without its two leading dashes.
pub const THE_OPTION_THAT_ALLOWS_COMPILING: &str = "compile-on-this-computer";

/// What:
///     `would_compile` makes the answer of an installer that could only go on by compiling.
///     `why` is a `Vec<String>`,
///     an owned growable list (not `&[String]`,
///     a borrowed view),
///     whose first line says why nothing prebuilt is installed and whose later lines are the downloader's own reasons.
/// Why:
///     The error type keeps the list,
///     so the answer takes it over rather than copying a borrowed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wouldCompile(why: string[]): ToolchainError {
///   return { kind: 'would-compile', lines: why };
/// }
/// ```
pub fn would_compile(why: Vec<String>) -> ToolchainError {
    // A struct literal in tail position is the return value.
    return ToolchainError {
        kind: ErrorKind::WouldCompile,
        lines: why,
    };
}
