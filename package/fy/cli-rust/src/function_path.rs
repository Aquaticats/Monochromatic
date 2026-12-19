//! What:
//!     Checks that a function path contains only Rust identifier segments separated by `::`.
//! Why:
//!     The path is written into generated Rust source,
//!     so stray characters could change the program instead of just failing to compile.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function validateFunctionPath(name: string): void
//! ```

/// What:
///     `CliError` carries the message the command prints when the path is refused.
/// Why:
///     Every invalid path gets a plain message naming the bad segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;

/// What:
///     `validate_function_path` accepts identifier segments joined by `::`.
/// Why:
///     A function path like `module::function` becomes Rust source after the library name;
///     refusing anything else keeps the generated source limited to a name lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateFunctionPath(functionPath: string): void {
///   if (!/^[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*$/.test(functionPath)) throw new Error(...);
/// }
/// ```
pub(crate) fn validate_function_path(function: &str) -> Result<(), CliError> {
    // An empty word has no identifier segment to call.
    if function.is_empty() {
        return Err(CliError::new("function path cannot be empty"));
    }
    // `split` walks each `::`-separated segment; constants like `::` and `a::b` split into pieces.
    for segment in function.split("::") {
        // Empty pieces come from leading, trailing or doubled `::`.
        if segment.is_empty() {
            return Err(CliError::new(format!(
                "invalid function path {function:?}: a `::` separator has an empty side"
            )));
        }
        // `chars().next()` yields the segment's first character; the match handles an empty segment.
        let mut characters = segment.chars();
        let first: char = match characters.next() {
            Some(first) => first,
            None => {
                return Err(CliError::new(format!(
                    "invalid function path {function:?}: segment {segment:?} is empty"
                )));
            }
        };
        // Rust identifiers start with a letter or underscore, never a digit.
        if !(first == '_' || first.is_alphabetic()) {
            return Err(CliError::new(format!(
                "invalid function path {function:?}: segment {segment:?} must start with a letter or underscore"
            )));
        }
        // Every remaining character must be alphanumeric or underscore.
        for character in characters {
            if !(character == '_' || character.is_alphanumeric()) {
                return Err(CliError::new(format!(
                    "invalid function path {function:?}: segment {segment:?} contains {character:?}"
                )));
            }
        }
    }
    // All segments passed the identifier checks.
    return Ok(());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "function_path_tests.rs"]
mod tests;
