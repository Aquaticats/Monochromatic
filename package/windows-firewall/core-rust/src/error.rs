//! One error type for the whole engine.
//! COM failures,
//! JSON failures,
//! and our own
//! validation failures all funnel into `WfwcError` so functions can use `?`.
//!
//! Deliberately hand-written rather than derived with `thiserror`,
//! matching the convention:
//! the `Display` bodies are where the
//! user-facing wording lives,
//! and that wording is worth writing by hand.

// What:    `use std::fmt;` brings in the formatting module so we can implement
//          `Display` (the "pretty print for humans" trait).
// Why:     Every one of these errors is eventually printed to a terminal.
// TS map:  no import needed; `toString()` is built in.
use std::fmt;

// What:    `#[derive(Debug)]` auto-generates the `{:?}` developer-facing format.
// Why:     `Result`'s `unwrap`/`expect` and most logging macros require `Debug`.
// TS map:  no annotation; JS objects already print themselves.
#[derive(Debug)]
// What:    An enum where several variants carry a payload — a sum type. A value
//          is exactly one of these cases, never two, never none.
// Why:     A single error type means `?` can convert any sub-error into this one
//          and propagate it up without per-call-site mapping.
// TS map:  a discriminated union:
//          type WfwcError =
//            | { kind: "com"; hresult: number; operation: string; message: string }
//            | { kind: "notFound"; what: string }
//            | ...
pub enum WfwcError {
    /// A COM call failed.
    /// Carries the operation name so the message can say
    /// *what* failed,
    /// not just that something did — an `E_ACCESSDENIED` from
    /// `Rules.Add` means "not elevated",
    /// the same code from `CoCreateInstance`
    /// means something much stranger.
    Com {
        operation: String,
        hresult: i32,
        message: String,
    },
    /// The Windows Firewall service is not reachable.
    /// Split out from `Com`
    /// because it has a specific,
    /// actionable remedy (start the `MpsSvc`
    /// service) that a generic COM error message would bury.
    FirewallUnavailable(String),
    /// The caller is not elevated but asked for an operation that writes.
    /// Detected up front where possible so the user gets one clear line instead
    /// of an `E_ACCESSDENIED` from somewhere deep in the apply loop.
    NotElevated(&'static str),
    /// Group Policy or MDM has taken over local firewall policy,
    /// so locally added rules would be silently ignored.
    /// This is the failure mode that
    /// looks like success,
    /// which is why it gets its own variant.
    LocalPolicyBlocked(String),
    /// Something we read back from the firewall did not match the shape wfwc
    /// writes — a hand-edited description,
    /// a truncated name,
    /// a rule in our group
    /// that we did not create.
    Malformed { what: String, detail: String },
    /// Filesystem or configuration I/O.
    Io(std::io::Error),
    /// `serde_json` could not parse or produce a document.
    Json(serde_json::Error),
    /// A caller-supplied value was rejected before anything was mutated —
    /// a forbidden watch root,
    /// a rule name containing `|`,
    /// a bad glob.
    Invalid(String),
}

// What:    `impl fmt::Display for WfwcError` supplies the human-readable text.
//          `Display` is the `{}` format; `Debug` (derived above) is `{:?}`.
// Why:     These strings are the actual UX of a CLI. They are the product.
// TS map:  overriding `toString()` on an error class.
impl fmt::Display for WfwcError {
    // What:    `&self` borrows the error; `f` is the output sink; the return type
    //          says "either I wrote successfully, or formatting failed".
    // Why:     Writing into the caller's buffer avoids allocating a String.
    // TS map:  `toString(): string` — but here we write into a stream instead of
    //          returning a new string.
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What:    `match` on `self` with `Self::X { .. }` patterns. Rust checks
        //          that every variant is covered; adding a variant above without
        //          adding an arm here is a compile error.
        // Why:     Exhaustiveness means a new error case can never silently
        //          print as an empty string.
        // TS map:  a `switch` on `.kind`, except TS will not force you to handle
        //          every case unless you add a `never` exhaustiveness check.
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

// What:    Marks `WfwcError` as a real error type. The trait has no required
//          methods here because `Debug` and `Display` (its supertraits) are
//          already implemented above.
// Why:     Lets this type be boxed as `Box<dyn Error>` and used by `main`'s
//          return type, and by anything generic over errors.
// TS map:  `extends Error`.
impl std::error::Error for WfwcError {}

// What:    `From<A> for B` teaches Rust how to convert A into B. The `?`
//          operator applies these conversions automatically at the call site.
// Why:     Without it, every `foo()?` returning `io::Error` would need an
//          explicit `.map_err(WfwcError::Io)`.
// TS map:  no equivalent — TS has no implicit error conversion, so you would
//          hand-wrap in every catch block.
impl From<std::io::Error> for WfwcError {
    fn from(e: std::io::Error) -> Self {
        return Self::Io(e);
    }
}

impl From<serde_json::Error> for WfwcError {
    fn from(e: serde_json::Error) -> Self {
        return Self::Json(e);
    }
}

// What:    A crate-wide type alias. `Result<T>` expands to
//          `std::result::Result<T, WfwcError>`; the `= WfwcError` default means
//          `Result<T, E>` still works if a caller wants a different error.
// Why:     Signatures read as `fn get_rules(&self) -> Result<Vec<Rule>>` instead
//          of repeating the error type on every function in the crate.
// TS map:  `type Result<T> = ...` — but note Rust's Result is a VALUE that must
//          be handled, not an exception that unwinds past you.
pub type Result<T, E = WfwcError> = std::result::Result<T, E>;
