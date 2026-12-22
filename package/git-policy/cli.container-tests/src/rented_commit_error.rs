//! What:
//!  The one refusal type the rented commit steps throw for an answer a person can act on.
//! Why:
//!  A refusal names the worktree,
//!  the commit or the remote and what a person does next.
//!  The type carries the name `RentedMachineError` so a log reader can tell a rented refusal
//!  apart from an unrelated failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class RentedMachineError extends Error {
//!   override name = 'RentedMachineError';
//! }
//! ```

/// Import formatting for the display trait.
/// What:
///     `std::fmt` holds `Display` and `Formatter`.
///     Its sibling `Debug` is derived and a raw string has no formatting trait.
/// Why:
///     callers print the refusal sentence through the standard error trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RentedMachineError extends Error {}
/// ```
use std::fmt;

/// What:
///  `RentedMachineError` is the refusal a rented commit step returns instead of throwing.
///  Its siblings would be a plain `String` (loses the stable name) or an error enum (no other variants yet).
/// Why:
///  The stable name and the exact message are both part of what the TypeScript error carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RentedMachineError extends Error {
///   override name = 'RentedMachineError';
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RentedMachineError {
    /// What:
    ///     `message` is the owned UTF-8 refusal sentence.
    ///     Its sibling `&str` would borrow text that the caller may drop.
    /// Why:
    ///     the message is built from a worktree path and commit and outlives this call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly message: string;
    /// ```
    message: String,
}

/// Helpers on one rented-machine refusal.
impl RentedMachineError {
    /// What:
    ///     `new` builds one refusal from text,
    ///     accepting `String` or `&str`.
    /// Why:
    ///     every refusal site formats a sentence and does not repeat the struct shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RentedMachineError(message: string)
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        // What: `Into<String>` converts the borrowed or owned text into one owned String; no clone is spelled.
        // Why:  callers pass either a literal or a formatted String.
        let owned_message: String = message.into();
        return Self {
            message: owned_message,
        };
    }

    /// What:
    ///     `name` returns the stable error class name the TypeScript class sets.
    /// Why:
    ///     a refusal log and a fixture compare this name beside the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name // 'RentedMachineError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "RentedMachineError";
    }

    /// What:
    ///     `message` borrows the refusal sentence.
    /// Why:
    ///     callers read the text without taking ownership of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// Render one refusal as its sentence alone.
impl fmt::Display for RentedMachineError {
    /// Write the stored sentence without the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.toString();
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: `write_str` copies the message into the formatter's output.
        // Why:  the TypeScript error's message is the sentence callers see.
        return formatter.write_str(self.message.as_str());
    }
}

/// Mark the refusal as a standard error value.
impl std::error::Error for RentedMachineError {}
