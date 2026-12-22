//! What:
//!  The refusal type the installation helpers return for a person-actionable gate failure.
//! Why:
//!  The captured TypeScript throws `NativeGateError` for a malformed release,
//!  a missing environment folder,
//!  unreadable lock JSON and an unreadable file,
//!  and its name lets a caller tell those refusals from unrelated failures.
//!  Captured from `package/git-policy/cli/bin/native-gate-error.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { NativeGateError } from './native-gate-error.ts';
//! ```

/// Import `Error` so this refusal is a standard typed failure with a source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeGateError extends Error {}
/// ```
use std::error::Error;
/// Import `fmt` to write the exact refusal sentence through `Display`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// override toString(): string { return this.message; }
/// ```
use std::fmt;

/// What:
///  `InstallationGateError` holds one refusal sentence and owns it as a `String`
///  (sibling `&str` would borrow a temporary message that must outlive the call).
/// Why:
///  Every refusal in this group is printed or compared as one sentence,
///  and the type also exposes the stable class name `NativeGateError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeGateError extends Error {
///   override name = 'NativeGateError';
///   constructor(message: string) { super(message); }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallationGateError {
    /// What:
    ///  `message` is the owned refusal sentence shown to a person.
    /// Why:
    ///  The captured TypeScript messages are exact strings that callers compare.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly message: string;
    /// ```
    message: String,
}

/// What:
///  `impl InstallationGateError` builds and reads a refusal.
/// Why:
///  Callers raise one refusal with its sentence and expose the TypeScript error name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new NativeGateError(message);
/// error.name; // 'NativeGateError'
/// ```
impl InstallationGateError {
    /// What:
    ///  `new` stores the refusal sentence in a new `InstallationGateError`.
    /// Why:
    ///  Production code and tests construct refusals through one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeGateError(message);
    /// ```
    pub fn new(message: String) -> InstallationGateError {
        // What: `InstallationGateError { message }` wraps the owned sentence in the struct.
        // Why:  The refusal owns its message after the caller's input is dropped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new NativeGateError(message);
        // ```
        return InstallationGateError {
            message,
        };
    }

    /// What:
    ///  `message` borrows the refusal sentence stored in this error.
    /// Why:
    ///  Tests and callers compare or print the sentence without cloning it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        // What: `.as_str()` borrows the owned `String`'s text as `&str`.
        // Why:  The caller only reads the text; no allocation is needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        return self.message.as_str();
    }

    /// What:
    ///  `name` returns the stable class name `NativeGateError`.
    /// Why:
    ///  Captured rejection cases record that name beside the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'NativeGateError'
    /// ```
    pub fn name(&self) -> &'static str {
        // What: `&'static str` is a string literal living for the whole program.
        // Why:  The class name is one constant and never depends on the message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'NativeGateError';
        // ```
        return "NativeGateError";
    }
}

/// What:
///  `impl fmt::Display for InstallationGateError` writes the refusal sentence.
/// Why:
///  `format!("{error}")` and standard error printing read the captured sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// override toString(): string { return this.message; }
/// ```
impl fmt::Display for InstallationGateError {
    /// What:
    ///  `fmt` writes `self.message` into the borrowed formatter.
    /// Why:
    ///  Display is the standard Rust text form of this refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write_str(this.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: `.fmt(formatter)` writes the stored string with Rust's `Display` implementation.
        // Why:  The sentence is the whole display text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return formatter.write_str(this.message);
        // ```
        return self.message.fmt(formatter);
    }
}

/// What:
///  `impl Error for InstallationGateError` marks the type as a standard Rust error.
/// Why:
///  Callers can use `?` and return it as `dyn Error` like the other ported modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `NativeGateError extends Error` has no separate Rust declaration.
/// ```
impl Error for InstallationGateError {}
