//! One error type for the whole engine.
//! COM failures,
//! JSON failures,
//! and our own validation failures all funnel into `WfwcError` so functions can use `?`.
//!
//! Deliberately hand-written rather than derived with `thiserror`,
//! matching the convention:
//! the `Display` bodies are where the user-facing wording lives,
//! and that wording is worth writing by hand.

/// What:
///     `use std::fmt;` imports the formatting module that holds the `Display` trait,
///     the "pretty print for humans" behaviour,
///     and `Formatter`.
///     The sibling `Debug` trait is derived on the error type instead.
/// Why:
///     Every error in this crate is eventually printed to a terminal,
///     so `WfwcError` implements `Display` to write that text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import is needed; `toString()` is built in on every object.
/// ```
use std::fmt;

// What:    `#[derive(Debug)]` auto-generates the `{:?}` developer-facing format.
// Why:     `Result`'s `unwrap`/`expect` and most logging macros require `Debug`.
//
// In TS you'd write (pseudocode):
// ```ts
// // No annotation is needed; JS objects already print themselves.
// ```
#[derive(Debug)]
/// What:
///     `pub enum WfwcError` is a sum type:
///     a value is exactly one variant,
///     never several and never none.
///     Its variants carry the different failure kinds the engine can report.
/// Why:
///     One error type lets every function use `?` and lets a caller match on
///     the failure kind when it wants to explain what went wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WfwcError =
///   | { kind: "com"; operation: string; hresult: number; message: string }
///   | { kind: "notFound"; what: string }
///   | ...
/// ```
pub enum WfwcError {
    /// A COM call failed.
    /// Carries the operation name so the message can say *what* failed,
    /// not just that something did — an `E_ACCESSDENIED` from `Rules.Add` means "not elevated",
    /// the same code from `CoCreateInstance` means something much stranger.
    Com {
        /// What:
        ///     The COM operation name,
        ///     a heap-allocated growable text `String` rather than a borrowed `&str` view.
        /// Why:
        ///     The error outlives the call that produced the name,
        ///     so it must own its bytes.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// operation: string;
        /// ```
        operation: String,
        /// What:
        ///     The Windows error code as a signed 32-bit `i32`,
        ///     the width Win32 HRESULTs use rather than `u32` or `i64`.
        /// Why:
        ///     It carries the COM failure across the FFI boundary
        ///     and is formatted as hexadecimal in the message.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// hresult: number;
        /// ```
        hresult: i32,
        /// What:
        ///     The COM error text as an owned `String`,
        ///     not a borrowed `&str`.
        /// Why:
        ///     The caller may keep the error after the COM error object is gone,
        ///     so the text must be copied into an owned buffer.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// message: string;
        /// ```
        message: String,
    },
    /// The Windows Firewall service is not reachable.
    /// Split out from `Com`
    /// because it has a specific,
    /// actionable remedy (start the `MpsSvc` service) that a generic COM error message would bury.
    FirewallUnavailable(/** service detail text */ String),
    /// The caller is not elevated but asked for an operation that writes.
    /// Detected up front where possible so the user gets one clear line instead
    /// of an `E_ACCESSDENIED` from somewhere deep in the apply loop.
    NotElevated(/** operation name */ &'static str),
    /// Group Policy or MDM has taken over local firewall policy,
    /// so locally added rules would be silently ignored.
    /// This is the failure mode that looks like success,
    /// which is why it gets its own variant.
    LocalPolicyBlocked(/** policy detail text */ String),
    /// Something we read back from the firewall did not match the shape wfwc writes — a hand-edited description,
    /// a truncated name,
    /// a rule in our group
    /// that we did not create.
    Malformed {
        /** malformed property */
        what: String,
        /** bad value */
        detail: String,
    },
    /// Filesystem or configuration I/O.
    Io(/** filesystem error */ std::io::Error),
    /// `serde_json` could not parse or produce a document.
    Json(/** JSON parse error */ serde_json::Error),
    /// A caller-supplied value was rejected before anything was mutated — a forbidden watch root,
    /// a rule name containing `|`,
    /// a bad glob.
    Invalid(/** validation message */ String),
}

/// What:
///     `impl fmt::Display for WfwcError` supplies the human-readable text written by `{}` formatting;
///     `Debug` from the derive above is `{:?}`.
/// Why:
///     These strings are the actual command-line user experience,
///     so their wording is written by hand rather than derived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WfwcError extends Error {
///   toString(): string { ... }
/// }
/// ```
impl fmt::Display for WfwcError {
    /// What:
    ///     `fn fmt` writes this error into the caller's formatting sink.
    ///     `&self` borrows the error read-only,
    ///     `f` is the output sink,
    ///     and `fmt::Result` says whether writing succeeded.
    /// Why:
    ///     Writing into the caller's buffer avoids allocating a temporary `String` for every formatted error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string;
    /// ```
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What:    `match` on `self` with `Self::X { .. }` patterns. Rust checks
        //          that every variant is covered; adding a variant above without
        //          adding an arm here is a compile error.
        // Why:     Exhaustiveness means a new error case can never silently
        //          print as an empty string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (self.kind) {
        //   // TS will not force every case to be handled unless you add a `never` check.
        // }
        // ```
        match self {
            Self::Com {
                operation,
                hresult,
                message,
            } => {
                return write!(
                    f,
                    "firewall COM call `{operation}` failed: {message} (HRESULT 0x{hresult:08X})"
                );
            }
            Self::FirewallUnavailable(d) => {
                return write!(
                    f,
                    "cannot reach the Windows Firewall service: {d}\n\
                 hint: check that the `MpsSvc` service is running (`sc query MpsSvc`)"
                );
            }
            // Deliberately does not say *why* — the caller supplies the operation
            // and the reasons differ. An earlier version hardcoded "modifies
            // firewall rules", which was simply untrue of `service install`.
            Self::NotElevated(operation) => {
                return write!(
                    f,
                    "{operation} requires Administrator\n\
                 hint: re-run this command from an elevated terminal"
                );
            }
            Self::LocalPolicyBlocked(d) => {
                return write!(
                    f,
                    "Group Policy controls this machine's firewall: {d}\n\
                 hint: rules added locally would be accepted but never applied"
                );
            }
            Self::Malformed {
                what,
                detail,
            } => return write!(f, "unrecognised {what}: {detail}"),
            Self::Io(e) => return write!(f, "i/o error: {e}"),
            Self::Json(e) => return write!(f, "json error: {e}"),
            Self::Invalid(d) => return write!(f, "{d}"),
        }
    }
}

/// What:
///     `impl std::error::Error for WfwcError` marks the type as a standard error.
///     The trait has no methods to implement because `Debug` and
///     `Display` are its supertraits and are already implemented above.
/// Why:
///     It lets the type be boxed as `Box<dyn Error>` for `main`'s return type
///     and for anything generic over errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WfwcError extends Error {}
/// ```
impl std::error::Error for WfwcError {}

/// What:
///     `impl From<std::io::Error> for WfwcError` teaches Rust how to convert
///     an I/O error into this crate's error type.
///     The `?` operator applies this conversion automatically at a call site.
/// Why:
///     Without it,
///     every `foo()?` returning `std::io::Error` would need an explicit `.map_err(WfwcError::Io)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: TS has no implicit error conversion, so each catch block
/// // would hand-wrap the error.
/// ```
impl From<std::io::Error> for WfwcError {
    /// What:
    ///     `fn from` wraps one `std::io::Error` in the `Io` variant of `WfwcError`;
    ///     it is the conversion `?` calls.
    /// Why:
    ///     It supplies the body that makes `From` work for I/O failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function from(e: Error): WfwcError {
    ///   return { kind: "io", error: e };
    /// }
    /// ```
    fn from(e: std::io::Error) -> Self {
        return Self::Io(e);
    }
}

/// What:
///     `impl From<serde_json::Error> for WfwcError` converts JSON parse and
///     serialization errors into this crate's error type through `?`.
/// Why:
///     Configuration loading and IPC decoding both use `serde_json` and propagate its errors with `?`,
///     so the conversion belongs here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a `catch` block would wrap the JSON error by hand.
/// ```
impl From<serde_json::Error> for WfwcError {
    /// What:
    ///     `fn from` wraps one `serde_json::Error` in the `Json` variant of `WfwcError`;
    ///     it is the conversion `?` calls.
    /// Why:
    ///     It supplies the body that makes `From` work for JSON failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function from(e: SyntaxError): WfwcError {
    ///   return { kind: "json", error: e };
    /// }
    /// ```
    fn from(e: serde_json::Error) -> Self {
        return Self::Json(e);
    }
}

/// What:
///     `pub type Result<T, E = WfwcError>` is a crate-wide shorthand for `std::result::Result<T, WfwcError>`;
///     the `E` default still lets a caller name a different error type when it needs one.
/// Why:
///     Signatures read as `fn get_rules(&self) -> Result<Vec<Rule>>` instead
///     of repeating the error type on every function in the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = { ok: true; value: T } | { ok: false; error: WfwcError };
/// // Rust's Result is a value that must be handled, not an exception that
/// // unwinds past the caller.
/// ```
pub type Result<T, E = WfwcError> = std::result::Result<T, E>;
