//! What:
//!     One error value every public function in this crate returns on failure,
//!     keeping the operation name and the message Windows itself wrote.
//! Why:
//!     A caller shows failures without guessing,
//!     and the crate never prints anything itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class AccessError extends Error {
//!   constructor(readonly operation: string, message: string, readonly code?: number) { super(message); }
//! }
//! ```

/// What:
///     `std::fmt::{ Display, Formatter }` writes an error value as text into a caller's buffer.
///     Its sibling `Debug` is for developers and prints escaped fields.
/// Why:
///     The caller turns an `AccessError` into a line for a person,
///     so the error type implements `Display`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class extends Error and overrides toString().
/// ```
use std::fmt::{
    Display,
    Formatter,
};

/// What:
///     `AccessError` records one failure:
///     the operation that failed,
///     the message the operating system or this crate wrote,
///     and an optional numeric code such as an HRESULT.
///     Its sibling is a bare `String`,
///     which would lose the operation name and the code.
/// Why:
///     Every failure in this crate is one value with the operation and Windows' own words,
///     so callers can show it or match it without a process exit or printed line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AccessError extends Error {
///   readonly operation: string;
///   readonly code?: number;
///   constructor(operation: string, message: string, code?: number) { ... }
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessError {
    /// The operation that failed,
    /// such as `"INetFwRules::Add"` or `"reading a folder"`.
    operation: String,
    /// The message the failing operating-system call or this crate wrote.
    message: String,
    /// The numeric failure code when the source has one,
    /// such as a Windows HRESULT.
    code: Option<i32>,
}

/// The constructors and read accessors of `AccessError`.
impl AccessError {
    /// What:
    ///     `AccessError::new` builds a failure from an operation name and a message this crate wrote.
    ///     `&str` borrows the caller's text,
    ///     where `String` would own it;
    ///     the body copies both into owned fields.
    /// Why:
    ///     Validation failures in this crate need the same error value as Windows failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(operation: string, message: string): AccessError
    /// ```
    pub fn new(
        operation: &str,
        message: String,
    ) -> Self {
        // `.to_string()` allocates owned text for the operation name so the error outlives the argument.
        let owned_operation: String = operation.to_string();
        return Self {
            operation: owned_operation,
            message,
            code: None,
        };
    }

    /// What:
    ///     `AccessError::with_code` builds a failure that also keeps a numeric code,
    ///     such as an HRESULT or a Win32 error number.
    ///     `i32` is the width Windows HRESULTs and signed error numbers use;
    ///     `u32` could not hold a negative failure code.
    /// Why:
    ///     A caller can show the code beside Windows' message and recognise permission failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withCode(operation: string, code: number, message: string): AccessError
    /// ```
    pub fn with_code(
        operation: &str,
        code: i32,
        message: String,
    ) -> Self {
        // `.to_string()` copies the borrowed operation name into the owned field.
        let owned_operation: String = operation.to_string();
        return Self {
            operation: owned_operation,
            message,
            code: Some(code),
        };
    }

    /// What:
    ///     `AccessError::io` builds a failure from a standard I/O error,
    ///     copying the message the operating system gave Rust.
    ///     `&std::io::Error` lends the error without taking ownership.
    /// Why:
    ///     Folder walking and file opens fail with `std::io::Error`,
    ///     whose text is the system's own message on Windows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static io(operation: string, error: Error): AccessError
    /// ```
    pub fn io(
        operation: &str,
        error: &std::io::Error,
    ) -> Self {
        // `.to_string()` copies the system message into the owned error value.
        return Self::new(operation, error.to_string());
    }

    /// What:
    ///     `operation` lends the name of the failed operation as text.
    ///     `&str` borrows from the error,
    ///     where `String` would allocate a copy.
    /// Why:
    ///     Tests and callers check which step failed without parsing the display text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// operation(): string
    /// ```
    pub fn operation(&self) -> &str {
        // `&self.operation` lends the owned name read-only.
        return &self.operation;
    }

    /// What:
    ///     `message` lends the failure message,
    ///     which is Windows' own text for an operating-system failure.
    /// Why:
    ///     A caller can show only the message when it already names the operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message(): string
    /// ```
    pub fn message(&self) -> &str {
        // `&self.message` lends the owned message read-only.
        return &self.message;
    }

    /// What:
    ///     `code` returns the numeric code when the failure has one,
    ///     or `None` for a failure this crate described itself.
    ///     `Option<i32>` is either a signed 32-bit code or nothing;
    ///     its sibling `i32` would need a sentinel value.
    /// Why:
    ///     Callers and tests can inspect an HRESULT without parsing the display text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// code(): number | undefined
    /// ```
    pub fn code(&self) -> Option<i32> {
        return self.code;
    }
}

/// What:
///     `impl Display for AccessError` writes `operation: message` and,
///     when present,
///     the code.
/// Why:
///     A person sees which step failed and Windows' own message in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string { return `${this.operation}: ${this.message}${this.code ? ` (code ${this.code})` : ''}`; }
/// ```
impl Display for AccessError {
    /// What:
    ///     `fmt` writes the error into the caller's formatter.
    ///     `&self` borrows the error read-only.
    /// Why:
    ///     Writing into the formatter avoids allocating a temporary string for each display.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fmt(f: Formatter): Result
    /// ```
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        // `match` reads the optional code; `Some` means the failure has a numeric code.
        match self.code {
            Some(code) => {
                return write!(
                    f,
                    "{}: {} (code 0x{code:08X})",
                    self.operation, self.message
                );
            }
            None => return write!(f, "{}: {}", self.operation, self.message),
        }
    }
}

/// What:
///     `impl std::error::Error for AccessError` marks the type as a standard error,
///     so it can be boxed or used with `?` in any caller.
/// Why:
///     Callers hand the error to existing error-handling code expecting `std::error::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class AccessError extends Error already satisfies the standard error shape.
/// ```
impl std::error::Error for AccessError {}

/// What:
///     `mod tests` declares `src/error_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls build the three error kinds this file offers and check the operation,
///     message and code each keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `error_tests.rs` beside `error.rs`, able to call private items.
/// ```
#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
