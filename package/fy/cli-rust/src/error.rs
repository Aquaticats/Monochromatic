//! What:
//!     One failure type carrying the message the command prints on standard error.
//! Why:
//!     Every failing step reports what went wrong in plain words,
//!     and the entry point prints one line with the program name before it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class CliError extends Error {}
//! ```

/// What:
///     `Display` is the trait behind `{}`,
///     which formats the message.
///     Its sibling `Debug` is what `{:?}` uses for diagnostics.
/// Why:
///     `main` prints the message with `{}`,
///     so the type needs a human-readable form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error.message` is already a string.
/// ```
use std::fmt::{
    Display,
    Formatter,
};

/// What:
///     A command failure with the text a person reads on standard error.
/// Why:
///     The steps return failures through `?` without panicking,
///     and the entry point turns each one into a failing exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CliError extends Error {
///   constructor(message: string) { super(message); }
/// }
/// ```
#[derive(Debug)]
pub(crate) struct CliError {
    /// The one-line message naming what failed.
    message: String,
}

/// What:
///     `impl CliError` gives one constructor for every failing step.
/// Why:
///     Messaging stays consistent and the message field stays private.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The constructor lives with the class.
/// ```
impl CliError {
    /// What:
    ///     Builds a failure from any text that converts into an owned `String`.
    /// Why:
    ///     Callers write `CliError::new(format!(...))` or pass a plain message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CliError(message);
    /// ```
    pub(crate) fn new(message: impl Into<String>) -> CliError {
        // `into` turns the borrowed or owned text into the `String` this struct keeps.
        return CliError {
            message: message.into(),
        };
    }
}

/// What:
///     `impl Display for CliError` prints the stored message unchanged.
/// Why:
///     The entry point already adds the program name once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error.prototype.toString already returns the message.
/// ```
impl Display for CliError {
    /// What:
    ///     Writes the message into the formatter.
    /// Why:
    ///     `{}` formatting and `to_string` call this method.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        // `write_str` returns the formatter's result without adding a newline.
        return formatter.write_str(&self.message);
    }
}

/// What:
///     `impl std::error::Error` marks the failure as a standard error.
/// Why:
///     Callers can carry it through `Box<dyn Error>` and other error tooling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error already is the standard error class.
/// ```
impl std::error::Error for CliError {}
