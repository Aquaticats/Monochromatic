//! What:
//!  The one operating-system error wrapper the gate manifest and evidence readers return.
//! Why:
//!  Node errors from file-system calls carry a portable `code` such as `ENOENT`,
//!  `ENOTDIR` or `EISDIR`,
//!  and the captured fixtures record only that name and code.
//!  One wrapper keeps the same conversion for writes and reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // NodeJS.ErrnoException has name and code, and String(error) is its message.
//! ```

/// What:
///  `std::fmt` is Rust's formatting module,
///  with `Formatter` as the destination a
///  `Display` implementation writes into.
/// Why:
///  The manifest and evidence errors print the underlying operating-system message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
use std::fmt;
/// What:
///  `std::io::Error` is the standard library's file-system error carrying the
///  raw operating-system code;
///  its siblings `ErrorKind` and `Option<i32>` are the
///  portable classification and raw code reads.
/// Why:
///  Every read and write this group refuses comes from `std::fs` or a file handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NodeJS.ErrnoException
/// ```
use std::io;

/// What:
///  Linux `ELOOP` is the errno for too many symbolic links.
/// Why:
///  The standard `ErrorKind::FilesystemLoop` variant is still unstable here,
///  so the raw code names the same classification the fixtures record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ELOOP = 40;
/// ```
const ELOOP_ERRNO: i32 = 40;

/// What:
///  `error_code_name` maps an operating-system error to the Node error code the
///  fixtures record,
///  or `None` when the existing error-code helper does not name it.
/// Why:
///  The existing `scope_accounting_file_error_codes` module already owns the exact
///  `ENOENT`,
///  `ENOTDIR` and `EISDIR` constants and names;
///  ELOOP is added here from the standard `ErrorKind::FilesystemLoop` variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeErrorCode(error: NodeJS.ErrnoException): string | undefined
/// ```
fn error_code_name(error: &io::Error) -> Option<&'static str> {
    // What: `existing` is the code name from the shared error-code helper.
    // Why:  Reusing it keeps one spelling of ENOENT, ENOTDIR and EISDIR.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existing = errorCodeName(error);
    // ```
    let existing: Option<&'static str> =
        crate::scope_accounting_file_error_codes::error_code_name(error);
    if existing.is_some() {
        return existing;
    }
    // What: `loop_code` checks the raw errno for a symbolic-link loop.
    // Why:  ELOOP has no stable ErrorKind variant on this toolchain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.errno === ELOOP) return 'ELOOP';
    // ```
    if error.raw_os_error() == Some(ELOOP_ERRNO) {
        return Some("ELOOP");
    }
    // What: `match error.kind()` classifies the portable kinds not in the shared helper.
    // Why:  Permission refusal and existing entry still need the Node code names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.kind === 'PermissionDenied') return 'EACCES';
    // if (error.kind === 'AlreadyExists') return 'EEXIST';
    // return undefined;
    // ```
    return match error.kind() {
        io::ErrorKind::PermissionDenied => Some("EACCES"),
        io::ErrorKind::AlreadyExists => Some("EEXIST"),
        _ => None,
    };
}

/// What:
///  `GateManifestIoError` wraps one operating-system error as the Node-shaped
///  refusal the fixtures observe.
/// Why:
///  The manifest writer and the evidence readers report the same error name,
///  code and message without exposing raw `std::io::Error` handling to callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GateManifestIoError extends Error {
///   readonly code?: string;
/// }
/// ```
#[derive(Debug)]
pub struct GateManifestIoError {
    /// What:
    ///  `error: io::Error` is the owned operating-system error;
    ///  its sibling `&io::Error` would borrow the failure past the call.
    /// Why:
    ///  Callers keep the error in a `Result` until they report or test it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly cause: NodeJS.ErrnoException;
    /// ```
    error: io::Error,
}

/// What:
///  Construction and field readers of `GateManifestIoError`.
/// Why:
///  Callers wrap a failed call,
///  read its Node code and match the fixture name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code; error.name; error.message;
/// ```
impl GateManifestIoError {
    /// What:
    ///  `new(error)` wraps one operating-system error.
    /// Why:
    ///  Every file-system step returns `io::Error`,
    ///  and `?` converts it into this
    ///  wrapper at the module boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new GateManifestIoError(error);
    /// ```
    pub fn new(error: io::Error) -> Self {
        // What: `Self { error }` constructs the wrapper with the owned error.
        // Why:  The wrapper keeps the operating-system error until the caller reads it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new GateManifestIoError(error);
        // ```
        return Self {
            error,
        };
    }

    /// What:
    ///  `name()` returns the Node error name `"Error"` for an operating-system failure.
    /// Why:
    ///  The captured fixtures record `name: "Error"` for refused writes and reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // "Error"
    /// ```
    pub fn name(&self) -> &'static str {
        return "Error";
    }

    /// What:
    ///  `code()` returns the Node error code when the operating system supplies one.
    /// Why:
    ///  The fixtures compare only the error name and code for refused file operations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code;
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        return error_code_name(&self.error);
    }

    /// What:
    ///  `message()` returns the operating-system error message text.
    /// Why:
    ///  A refusal sentence and a test with an injected error both read the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return self.error.to_string();
    }

    /// What:
    ///  `io_error()` lends the wrapped error for classification.
    /// Why:
    ///  Callers ask whether the error is a missing path without moving it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.cause;
    /// ```
    pub fn io_error(&self) -> &io::Error {
        return &self.error;
    }
}

/// What:
///  `Display for GateManifestIoError` writes the operating-system message.
/// Why:
///  A refused path sentence appends `{error}` exactly where TypeScript appends
///  `String(error)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// formatter.write(this.error.message);
/// ```
impl fmt::Display for GateManifestIoError {
    /// What:
    ///  Writes the contained operating-system error.
    /// Why:
    ///  The `NativeGateError` sentence keeps its prefix and appends this text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(String(this.error));
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.error);
    }
}

/// What:
///  Marks `GateManifestIoError` as a standard error value.
/// Why:
///  Callers and `?` propagation treat it like every other `std::error::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error subclass already carries the prototype.
/// ```
impl std::error::Error for GateManifestIoError {
    /// What:
    ///  Lends the wrapped operating-system error as the source.
    /// Why:
    ///  Error reporting can reach the original failure message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.cause
    /// ```
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // What: `Some` wraps the existing error reference as the standard source.
        // Why:  The trait requires an optional reference to the underlying error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.error;
        // ```
        return Some(&self.error);
    }
}
