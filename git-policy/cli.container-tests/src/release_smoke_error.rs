//! What:
//!  The two kinds of refusal the release smoke command reports:
//!  a build the command refuses,
//!  and a call the command was given wrongly.
//! Why:
//!  A release log tells the reader whether to rebuild the wrapper or to fix the command line,
//!  and the TypeScript classes keep those two cases apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class NativeReleaseSmokeError extends Error {}
//! export class NativeReleaseSmokeUsageError extends NativeReleaseSmokeError {}
//! ```

/// What:
///  `use std::fmt;` imports the formatting module so this type can implement `Display`,
///  which is how Rust text spells a caught error for a person.
///  The siblings a reader might expect are `std::io::Error` and `std::error::Error`;
///  neither is the formatter itself.
/// Why:
///  The command prints the message carried by a refusal,
///  and a `Display` implementation gives `format!` and `to_string` that exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `${error.message}` uses the
/// // Error object's string conversion.
/// ```
use std::fmt;

/// What:
///  `ReleaseSmokeErrorKind` names which of the two TypeScript error classes a refusal corresponds to.
///  The variants are `RefusedBuild` for `NativeReleaseSmokeError` and `Misuse`
///  for its `NativeReleaseSmokeUsageError` subclass.
/// Why:
///  The caller chooses exit status 1 for a refused build and 2 for a misuse,
///  and tests assert which class the TypeScript original would have thrown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReleaseSmokeErrorKind = 'refused-build' | 'misuse';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseSmokeErrorKind {
    /// The build or archive was refused.
    RefusedBuild,
    /// The command line was called wrongly.
    Misuse,
}

/// What:
///  `ReleaseSmokeError` carries the refusal kind and the exact user-facing message.
///  Its sibling shape in TypeScript is an `Error` subclass with a `name` and `message`,
///  while `&str` is a borrowed message and `String` is the owned one
///  kept here because the message outlives the call that built it.
/// Why:
///  The message is returned to the release step's log unchanged,
///  and keeping it as one owned string lets the error own the text it prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReleaseSmokeError extends Error {
///   constructor(readonly kind: ReleaseSmokeErrorKind, message: string) {
///     super(message);
///   }
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleaseSmokeError {
    /// Which refusal class this value stands for.
    kind: ReleaseSmokeErrorKind,
    /// The complete sentence a person reads,
    /// without a stack trace.
    message: String,
}

/// Builds the two kinds of smoke refusal and reads back a refusal's kind,
/// sentence and TypeScript class name.
impl ReleaseSmokeError {
    /// What:
    ///  `ReleaseSmokeError::refused_build` makes a refusal about the build or archive,
    ///  which is the TypeScript `NativeReleaseSmokeError` case.
    /// Why:
    ///  Archive and route failures share one constructor so every refused build
    ///  carries the same kind and only its sentence differs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static refusedBuild(message: string): ReleaseSmokeError
    /// ```
    pub fn refused_build(message: impl Into<String>) -> Self {
        // `Self { ... }` constructs this struct without naming it twice.
        return Self {
            kind: ReleaseSmokeErrorKind::RefusedBuild,
            // `.into()` turns the caller's `&str` or `String` into the owned
            // `String` field, so the error keeps its message after return.
            message: message.into(),
        };
    }

    /// What:
    ///  `ReleaseSmokeError::misuse` makes a command-line refusal,
    ///  which is the TypeScript `NativeReleaseSmokeUsageError` case.
    /// Why:
    ///  Option parsing reports every misuse here so no build path mistakes it
    ///  for a failed build.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static misuse(message: string): ReleaseSmokeError
    /// ```
    pub fn misuse(message: impl Into<String>) -> Self {
        // `Self { ... }` builds the misuse variant of the same error type.
        return Self {
            kind: ReleaseSmokeErrorKind::Misuse,
            // `.into()` owns the message text for the error's lifetime.
            message: message.into(),
        };
    }

    /// What:
    ///  `kind` answers which refusal class this error carries.
    /// Why:
    ///  The top-level command chooses exit code 1 or 2 from this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get kind(): ReleaseSmokeErrorKind
    /// ```
    pub fn kind(&self) -> ReleaseSmokeErrorKind {
        // Returning a `Copy` field does not move the error itself.
        return self.kind;
    }

    /// What:
    ///  `message` borrows the complete user-facing sentence.
    /// Why:
    ///  Tests and callers read the sentence without taking ownership of the error that still owns it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get message(): string
    /// ```
    pub fn message(&self) -> &str {
        // `&self.message` is an immutable borrow of the `String` as a `&str`.
        return &self.message;
    }

    /// What:
    ///  `typescript_name` answers the class name the TypeScript original used,
    ///  which the captured rejection cases record.
    /// Why:
    ///  Tests compare the captured `errorName` against the kind this Rust value
    ///  represents without inventing a second classification.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get name(): 'NativeReleaseSmokeError' | 'NativeReleaseSmokeUsageError'
    /// ```
    pub fn typescript_name(&self) -> &'static str {
        // `match` maps the two enum variants to their stable string names.
        return match self.kind {
            ReleaseSmokeErrorKind::RefusedBuild => "NativeReleaseSmokeError",
            ReleaseSmokeErrorKind::Misuse => "NativeReleaseSmokeUsageError",
        };
    }
}

/// What:
///  `impl fmt::Display for ReleaseSmokeError` lets `format!` and `println!`
///  print the refusal sentence exactly as stored.
/// Why:
///  The release step reads this text,
///  and Rust's error reporting asks an error type for `Display` rather than exposing a `message` field directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReleaseSmokeError extends Error { override toString() { return this.message; } }
/// ```
impl fmt::Display for ReleaseSmokeError {
    /// Writes the stored sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // `write_str` copies the stored sentence into the formatter's output.
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///  `impl std::error::Error for ReleaseSmokeError` marks this type as a standard error with no inner cause.
/// Why:
///  Callers can return it through `?` into error chains or print it through the standard error trait,
///  matching the TypeScript Error subclass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error already carries the standard error role.
/// ```
impl std::error::Error for ReleaseSmokeError {}

/// What:
///  Declares the sibling tests for the error kind,
///  message and display text.
/// Why:
///  The tests hold the TypeScript names and the user-facing sentence contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './release-smoke-error.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "release_smoke_error_tests.rs"]
mod release_smoke_error_tests;
