//! What:
//! The mistake the parser answers with when a line is not one `git status --porcelain=v2` prints.
//! Why:
//! Every check of the parser gives the same kind of answer,
//! with the line's number and what was wrong.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_git_status/a_line_git_status_does_not_print.ts
//! class GitStatusPorcelainMistake extends Error {}
//! ```

/// Import the formatting trait that `Display` requires.
/// What:
/// `std::fmt` is Rust's formatting module;
/// `Display` is the trait whose `fmt` method turns a value into user-facing text.
/// Why:
/// The parser returns a custom mistake type that callers can print or wrap in an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error` has a message string.
/// ```
use std::fmt;

/// What:
/// The parser met a line that is not a complete porcelain v2 record.
/// Why:
/// A caller must get no status when the output is not the complete answer it expected,
/// and the line number says which record was wrong without printing prompt text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GitStatusPorcelainMistake extends Error {}
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitStatusPorcelainMistake {
    /// What:
    /// Which one-based line number was not a record the parser understands.
    /// `usize` is the whole number type line indexes use on this platform;
    /// its siblings `u32`,
    /// `u64` and `i32` would need conversions.
    /// Why:
    /// The mistake names the place in Git's output a reader must inspect.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lineNumber: number = 1;
    /// ```
    pub line_number: usize,

    /// What:
    /// A short description of what the parser expected on that line.
    /// `String` owns the text because the mistake outlives the parse call;
    /// its sibling `&str` would borrow from a temporary message.
    /// Why:
    /// The message tells a caller whether a header or an entry line was malformed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const reason: string = 'line has an unexpected shape';
    /// ```
    pub reason: String,
}

/// What:
/// Prints the parser mistake as text with its line number.
/// Why:
/// Rust's error reporting expects a displayable message for a custom failure type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message = `git status porcelain v2 line ${lineNumber}: ${reason}`;
/// ```
impl fmt::Display for GitStatusPorcelainMistake {
    /// What:
    /// Writes the line number and reason into the formatter.
    /// Why:
    /// Any caller that reports the error shows both facts in one sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // toString(): string { return `git status porcelain v2 line ${lineNumber}: ${reason}`; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // `write!` sends formatted text into the formatter and returns its result.
        return write!(
            formatter,
            "git status porcelain v2 line {}: {}",
            self.line_number, self.reason
        );
    }
}

/// What:
/// Makes the parser mistake work with Rust's standard error trait.
/// Why:
/// Callers can use `?` and error reporting that expects `std::error::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TypeScript's `Error` is already the base class.
/// ```
impl std::error::Error for GitStatusPorcelainMistake {}

/// What:
/// Builds one parser mistake for a line number and reason.
/// Why:
/// Every malformed-line branch needs the same error value without repeating its construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mistake(lineNumber: number, reason: string): GitStatusPorcelainMistake {
///   return Object.assign(new GitStatusPorcelainMistake(), { lineNumber, reason });
/// }
/// ```
pub(super) fn mistake(
    line_number: usize,
    reason: &str,
) -> GitStatusPorcelainMistake {
    // What:
    // `String::from(reason)` copies the borrowed reason into owned text;
    // its sibling borrowing would leave a dangling reference after this function returns.
    // Why:
    // The mistake is returned to the caller and must own its message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownedReason: string = reason;
    // ```
    let owned_reason: String = String::from(reason);
    // What:
    // A struct literal constructs the mistake value and returns it as the tail expression.
    // Why:
    // The caller gets both the line number and the owned reason together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { lineNumber, reason: ownedReason };
    // ```
    return GitStatusPorcelainMistake {
        line_number,
        reason: owned_reason,
    };
}
