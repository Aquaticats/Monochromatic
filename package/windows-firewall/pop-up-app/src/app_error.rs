//! What:
//!     The error type returned when the Windows window cannot start or show.
//! Why:
//!     A failed window must print no answer and name its cause on standard error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class AppError extends Error {}
//! ```

/// Import `Display` so the error prints its stored sentence.
/// What:
///     `std::fmt::Display` is the standard trait for a human-readable error form.
/// Why:
///     `eprintln!` formats the error through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // interface { toString(): string }
/// ```
use std::fmt;

/// Import `Error` so the type is a standard Rust error.
/// What:
///     `std::error::Error` marks the failure type for `?` propagation and
///     error-boxing callers.
/// Why:
///     Slint and Windows calls return foreign errors that are converted into this
///     one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class AppError extends Error
/// ```
use std::error::Error;

/// What:
///     `struct AppError` carries one sentence naming what prevented the window.
/// Why:
///     The service log shows the sentence, and the exit code stays distinct from
///     a bad question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppError = { message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppError {
    /// What:
    ///     `message: String` is the owned one-line reason the window failed.
    /// Why:
    ///     The error outlives the foreign error that produced it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // message: string
    /// ```
    message: String,
}

/// What:
///     `impl AppError` gives the error its one constructor.
/// Why:
///     Every failure site wraps a short reason the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace AppError { function new(reason: string): AppError; }
/// ```
impl AppError {
    /// What:
    ///     `fn new(reason: &str) -> AppError` copies a short reason into the error.
    /// Why:
    ///     Callers may pass a temporary formatted string without managing its life.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function new(reason: string): AppError
    /// ```
    pub fn new(reason: &str) -> AppError {
        // What: Copy the borrowed reason into an owned string.
        // Why: The error leaves the failing call and must keep its text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const message = reason;
        // ```
        let message = reason.to_string();
        // What: Wrap the message in the error record.
        // Why: All failures share the same printable type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { message };
        // ```
        return AppError {
            message,
        };
    }
}

/// What:
///     `impl fmt::Display for AppError` prints the stored message.
/// Why:
///     Standard error printing needs the plain reason sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// AppError.prototype.toString = function () { return this.message; };
/// ```
impl fmt::Display for AppError {
    /// What:
    ///     `fn fmt` writes the stored message into the formatter.
    /// Why:
    ///     The process prints this text to standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fmt(f) { return f.write_str(this.message); }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Write the message as the whole display text.
        // Why: The error holds one ready-made sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return formatter.write_str(this.message);
        // ```
        return formatter.write_str(&self.message);
    }
}

/// What:
///     `impl Error for AppError` marks it as a standard Rust error.
/// Why:
///     Callers can propagate window failures with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // AppError implements Error
/// ```
impl Error for AppError {}
