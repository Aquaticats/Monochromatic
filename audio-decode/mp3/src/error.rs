// Monochromatic: keep only the errors reported by the Layer III decoder.
//! Dependency-free error type for the MP3 codec.
//!
//! What:
//!     This file holds the `Error` enum that every decoder stage returns on failure,
//!     the crate-wide `Result<T>` alias,
//!     and the text forms the error prints.
//! Why:
//!     Callers need one error type that distinguishes malformed input from a feature this
//!     decoder does not implement,
//!     and the same type must work without pulling in any dependency.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
//! type Error = { kind: "InvalidData" | "Unsupported"; message: string };
//! ```

/// What:
///     `std::fmt` is Rust's standard formatting module.
///     `fmt::Display` lets `{error}` format an error as text,
///     and `fmt::Formatter` plus `fmt::Result` are the writer and result types its
///     `fmt` method receives.
/// Why:
///     A caller that prints or logs an `Error` gets the message without a helper,
///     and `fmt` is the standard trait for that instead of a custom method name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: template literals and Error.toString() do this job.
/// ```
use std::fmt;

/// What:
///     `pub type Result<T> = std::result::Result<T, Error>`
///     is a type alias,
///     a second name for Rust's built-in `Result<T, E>`.
///     `T` is the value type on success,
///     and `Error` is this crate's failure type.
///     `pub` exposes the alias to callers outside the crate.
///     Its sibling `std::result::Result<T, E>` is the same type but asks every caller
///     to spell `Error`;
///     the alias keeps signatures short.
/// Why:
///     Every decoding function returns this error type,
///     and spelling it once means a future change to the error value reaches all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
pub type Result<T> = std::result::Result<T, Error>;

/// What:
///     `pub enum Error` is the failure value the crate returns.
///     `#[non_exhaustive]` tells callers outside the crate that more variants may be added,
///     so they must keep a fallback branch in a `match`.
///     `#[derive(Debug, Clone, PartialEq, Eq)]` gives it a debug print,
///     a way to copy the owned message,
///     and equality comparison.
///     The two variants are `InvalidData` for bytes that do not form a valid stream,
///     and `Unsupported` for a valid stream feature this decoder does not handle.
/// Why:
///     Decoders return failures rather than panicking on bad input,
///     and callers can tell malformed files from unsupported ones while the message says what
///     went wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Error =
///   | { kind: "InvalidData"; message: string }
///   | { kind: "Unsupported"; message: string };
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// What:
    ///     `InvalidData(String)` is the variant for input bytes whose structure is wrong.
    ///     The `String` is an owned growable text buffer (its sibling `&str` borrows text
    ///     from the caller's bytes);
    ///     the message is built while parsing and must outlive the input slice.
    /// Why:
    ///     A bad header or side-information block is a property of the file,
    ///     and the caller may need the explanation after the input buffer is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "InvalidData", message: string }
    /// ```
    InvalidData(
        /// What:
        ///     the owned explanation of what failed to parse;
        ///     `String` owns heap text because the message is built at run time.
        /// Why:
        ///     the caller keeps the reason after the input slice is gone.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// message: string
        /// ```
        String,
    ),

    /// What:
    ///     `Unsupported(String)` is the variant for a valid feature this decoder does not
    ///     accept,
    ///     such as a Layer other than III or a free-format bitrate.
    ///     Its `String` owns the explanation for the same reason as `InvalidData`.
    /// Why:
    ///     A stream can be well formed and still be outside what this crate implements,
    ///     and callers may retry with another decoder instead of treating the file as corrupt.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Unsupported", message: string }
    /// ```
    Unsupported(
        /// What:
        ///     the owned name of the feature this decoder does not implement;
        ///     `String` owns the formatted text.
        /// Why:
        ///     the message may include a run-time value such as a bitrate index.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// message: string
        /// ```
        String,
    ),
}

/// What:
///     `impl Error` is an inherent implementation block,
///     a group of methods attached to the `Error` type rather than to a trait.
/// Why:
///     The two constructors below create each variant without exposing the enum's field
///     syntax to every caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Error {
///   static invalid(msg: string): Error { ... }
///   static unsupported(msg: string): Error { ... }
/// }
/// ```
impl Error {
    /// What:
    ///     `invalid` builds an `Error::InvalidData` value from any text that converts into
    ///     an owned `String` (`impl Into<String>` accepts `&str` and `String` alike).
    ///     The sibling constraint `AsRef<str>` would borrow instead of converting and would
    ///     not let us store an owned string without a second copy.
    /// Why:
    ///     Parser call sites pass both literal messages and formatted messages,
    ///     and the conversion happens at this one constructor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static invalid(msg: string): Error {
    ///   return { kind: "InvalidData", message: msg };
    /// }
    /// ```
    pub fn invalid(msg: impl Into<String>) -> Self {
        // What:
        //     `Self::InvalidData(msg.into())` constructs the `InvalidData` variant.
        //     `Self` means the type this `impl` block belongs to (`Error`),
        //     and `msg.into()` is the conversion that turns the `&str` or `String` argument
        //     into the owned `String` the variant stores.
        //     `return` hands the value back and skips the implicit tail return.
        // Why:
        //     This is the single place that attaches the variant tag to the message,
        //     so callers only write `Error::invalid("...")`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: "InvalidData", message: msg };
        // ```
        return Self::InvalidData(msg.into());
    }

    /// What:
    ///     `unsupported` builds an `Error::Unsupported` value from text that converts into
    ///     an owned `String`;
    ///     the sibling constraint `AsRef<str>` would not give the enum an owned buffer.
    /// Why:
    ///     Valid streams that use a feature outside this decoder need the same one-line
    ///     construction as malformed input.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static unsupported(msg: string): Error {
    ///   return { kind: "Unsupported", message: msg };
    /// }
    /// ```
    pub fn unsupported(msg: impl Into<String>) -> Self {
        // What:
        //     `Self::Unsupported(msg.into())` is the second variant constructor,
        //     using the same `.into()` conversion as `invalid`.
        // Why:
        //     Callers name the unsupported case without spelling the enum variant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: "Unsupported", message: msg };
        // ```
        return Self::Unsupported(msg.into());
    }
}

/// What:
///     `impl fmt::Display for Error` is a trait implementation block.
///     It teaches Rust's `{}` formatting syntax how to print an `Error` as human text.
/// Why:
///     Diagnostics and logs print the error with `{}` or `to_string()`,
///     and `Display` is the standard trait for that text instead of a custom method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error.prototype.toString() returns "invalid data: ..." or "unsupported: ...".
/// ```
impl fmt::Display for Error {
    /// What:
    ///     `fmt` receives `&self` (the error being printed) and
    ///     `f: &mut fmt::Formatter<'_>` (the output writer with formatting options),
    ///     and returns `fmt::Result`,
    ///     which is `Ok(())` or a write failure.
    ///     The `'_` lifetime means the formatter borrow lives only for the call.
    /// Why:
    ///     The trait requires this exact signature,
    ///     and matching on the variant picks the prefix that tells malformed input from an
    ///     unsupported feature.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fmt(f: Formatter): void {
    ///   if (this.kind === "InvalidData") f.write(`invalid data: ${this.message}`);
    ///   else f.write(`unsupported: ${this.message}`);
    /// }
    /// ```
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What:
        //     `match self { ... }` selects the arm whose pattern matches the error variant.
        //     Each arm binds `msg` to the borrowed message inside the variant,
        //     and `write!(f, "invalid data: {msg}")` formats the prefix and message into `f`.
        //     `write!` is a macro (code expanded at compile time) that uses `Display` and
        //     returns the formatter's result;
        //     `{msg}` is inline capture of the local variable.
        //     `return` sends that result out of `fmt`.
        // Why:
        //     One arm per variant keeps the printed prefix tied to the variant name,
        //     and returning the write result lets an output error reach the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (self.kind) {
        //   case "InvalidData": return f.write(`invalid data: ${self.message}`);
        //   case "Unsupported": return f.write(`unsupported: ${self.message}`);
        // }
        // ```
        match self {
            // What: `Self::InvalidData(msg)` matches the malformed-input variant and binds
            // its `String` as `msg`;
            // `return write!(...)` prints the "invalid data" prefix.
            // Why: A corrupt file needs to be distinguishable from an unsupported feature.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return f.write(`invalid data: ${self.message}`);
            // ```
            Self::InvalidData(msg) => return write!(f, "invalid data: {msg}"),
            // What: This arm matches the unsupported-feature variant and uses the same
            // binding and macro with the "unsupported" prefix.
            // Why: A valid stream outside this decoder must say so rather than look corrupt.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return f.write(`unsupported: ${self.message}`);
            // ```
            Self::Unsupported(msg) => return write!(f, "unsupported: {msg}"),
        }
    }
}

/// What:
///     `impl std::error::Error for Error {}` is an empty trait implementation.
///     `std::error::Error` is Rust's marker trait for types that can be used as errors;
///     `{}` means every method it provides already has a working default.
/// Why:
///     Standard error handling and crates like `Box<dyn Error>` require this trait,
///     and an empty block is enough because this error has no source error to chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every thrown Error carries the standard error shape.
/// ```
impl std::error::Error for Error {}
