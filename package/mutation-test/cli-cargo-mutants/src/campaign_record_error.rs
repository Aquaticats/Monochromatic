//! What:
//!  The error type shared by the mutation campaign record readers and writers.
//! Why:
//!  A refusal must keep the TypeScript error class name,
//!  exact tooling sentence and Node operating-system code that fixtures record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class CargoMutantsToolingError extends Error { this.name = 'CargoMutantsToolingError'; }
//! ```

/// What:
///  `std::fmt` supplies `Display`,
///  the trait that renders an error as its printable sentence.
///  Its sibling `Debug` renders a diagnostic for developers.
/// Why:
///  Callers and tests compare the exact printed message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // override toString(): string { return this.message; }
/// ```
use std::fmt;
/// What:
///  `std::error::Error` marks the shared error type as a standard failure with a source.
/// Why:
///  Callers propagate and inspect the failure through Rust's error trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CampaignRecordError extends Error {}
/// ```
use std::error::Error;
/// What:
///  `std::io` supplies `Error` and `ErrorKind`,
///  Rust's operating-system failure value and its coarse classification.
///  Siblings are `serde_json::Error` and a hand-written error enum.
/// Why:
///  File readers propagate missing and stale path failures and map them to Node codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // catch (error) { if (error.code === 'ENOENT') ... }
/// ```
use std::io;

/// What:
///  `CampaignRecordError` is the failure value of the campaign record modules.
///       `Tooling` carries an exact `CargoMutantsToolingError` message,
///  `JsonSyntax` carries a parse failure whose text is normalized in fixtures,
///  and `Io` carries an operating-system failure from a record path.
/// Why:
///  Each variant keeps the JavaScript `name` and,
///  for operating-system failures,
///  the Node `code` that callers and the fixture corpus observe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CampaignRecordError =
///   | { name: 'CargoMutantsToolingError'; message: string }
///   | { name: 'SyntaxError'; message: string }
///   | { name: 'Error'; code: string; message: string };
/// ```
#[derive(Debug)]
pub enum CampaignRecordError {
    /// What:
    ///  `Tooling(String)` is a refusal the mutation tooling explains without a stack trace.
    ///       `String` owns the message because a thrown error outlives the operation that built it,
    ///  unlike a borrowed `&str` view.
    /// Why:
    ///  Identity clashes name the evidence directory and the remediation in one exact sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new CargoMutantsToolingError(message);
    /// ```
    Tooling(/** The exact sentence the tooling explains without a stack trace. */ String),
    /// What:
    ///  `JsonSyntax(String)` is a malformed or torn JSON document.
    ///       `String` owns the parser diagnostic because fixtures normalize its text but keep its class name.
    /// Why:
    ///  A torn identity file must fail as `SyntaxError` instead of looking absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.parse(tornText); // throws SyntaxError
    /// ```
    JsonSyntax(/** The parser diagnostic of the malformed or torn document. */ String),
    /// What:
    ///  `Io(io::Error)` is a failed filesystem operation on a record or report path.
    ///       `io::Error` owns the operating-system detail and can name the failing path through its source.
    /// Why:
    ///  Missing,
    ///  stale file entries and refused directory creation must keep Node error codes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readFile(path, 'utf8'); // rejects with Error having code ENOENT
    /// ```
    Io(/** The operating-system failure with its Node code detail. */ io::Error),
}

/// What:
///  `impl CampaignRecordError` attaches the JavaScript error fields to the Rust enum.
/// Why:
///  Callers classify a failure without parsing its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.code;
/// ```
impl CampaignRecordError {
    /// What:
    ///  `name(&self) -> &'static str` returns the JavaScript error class name.
    ///       `&'static str` borrows text baked into the binary because the names never change and need no allocation.
    /// Why:
    ///  Fixtures compare the class name before comparing messages.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        // What: Match the stored error variant to its recorded class name.
        // Why:  Identity, parse and operating-system failures use three different names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this instanceof CargoMutantsToolingError) return 'CargoMutantsToolingError';
        // ```
        match self {
            CampaignRecordError::Tooling(_message) => return "CargoMutantsToolingError",
            CampaignRecordError::JsonSyntax(_message) => return "SyntaxError",
            CampaignRecordError::Io(_error) => return "Error",
        }
    }

    /// What:
    ///  `code(&self) -> Option<&'static str>` returns the Node operating-system code when one applies.
    ///       `Option<&'static str>` is Rust's nullable value (sibling `Result` carries a failure reason).
    /// Why:
    ///  The fixture corpus records `ENOENT`,
    ///  `EEXIST`,
    ///  `ENOTDIR` and `EISDIR` for filesystem refusals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.code; // undefined for non-IO errors
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        // What: Only an operating-system failure carries a Node code.
        // Why:  Tooling and JSON syntax failures in the corpus have no code field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!(error instanceof Error) || !('code' in error)) return undefined;
        // ```
        match self {
            CampaignRecordError::Tooling(_message) | CampaignRecordError::JsonSyntax(_message) => {
                return None;
            }
            CampaignRecordError::Io(error) => {
                // What: `node_code` translates the Rust error kind into the Node code name.
                // Why:  Fixtures compare codes rather than platform-dependent message text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return error.code;
                // ```
                return Some(node_code(error));
            }
        }
    }

    /// What:
    ///  `is_missing(&self) -> bool` says whether this is an absent-path operating-system failure.
    /// Why:
    ///  Missing attempt records and stale entries are treated differently from unreadable ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return isMissing(error);
    /// ```
    pub fn is_missing(&self) -> bool {
        // What: Match the error variant before inspecting its operating-system kind.
        // Why:  Only an `Io` failure can be a missing path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error.name === 'Error' && error.code === 'ENOENT';
        // ```
        match self {
            CampaignRecordError::Io(error) => {
                return error.kind() == io::ErrorKind::NotFound;
            }
            CampaignRecordError::Tooling(_message) | CampaignRecordError::JsonSyntax(_message) => {
                return false;
            }
        }
    }
}

/// What:
///  `node_code(error: &io::Error) -> &'static str` maps a Rust error kind to a Node error code.
///       `&io::Error` borrows the failure (sibling `io::Error` would move ownership),
///  and `&'static str` borrows the constant code text.
/// Why:
///  The TypeScript readers expose Node error codes that captured rejection cases compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeCode(error: Error): string { return error.code ?? 'EIO'; }
/// ```
fn node_code(error: &io::Error) -> &'static str {
    // What: Match the coarse Rust error kind produced by filesystem calls.
    // Why:  Each corpus rejection checks one of these names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (error.code) { case 'ENOENT': return 'ENOENT'; ... }
    // ```
    match error.kind() {
        io::ErrorKind::NotFound => return "ENOENT",
        io::ErrorKind::AlreadyExists => return "EEXIST",
        io::ErrorKind::PermissionDenied => return "EACCES",
        io::ErrorKind::IsADirectory => return "EISDIR",
        io::ErrorKind::NotADirectory => return "ENOTDIR",
        // What: Any other operating-system failure gets the generic Node I/O code.
        // Why:  A fixture has no case for an unknown code, so a stable fallback is enough.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return 'EIO';
        // ```
        _other => return "EIO",
    }
}

/// What:
///  `impl fmt::Display for CampaignRecordError` renders the printable error sentence.
/// Why:
///  Tests and callers compare the exact tooling refusal text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// override toString(): string { return this.message; }
/// ```
impl fmt::Display for CampaignRecordError {
    /// What:
    ///  `fmt` writes the stored message or operating-system failure into the formatter.
    ///       `&mut fmt::Formatter` borrows the output sink for this formatting call.
    /// Why:
    ///  Tooling refusals must print their exact sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.message;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match each variant to the sentence it prints.
        // Why:  Tooling and JSON syntax carry text; I/O delegates to its stored error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        match self {
            CampaignRecordError::Tooling(message) | CampaignRecordError::JsonSyntax(message) => {
                // What: `write!` writes the owned message into the formatter.
                // Why:  The caller receives the stored refusal sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return message;
                // ```
                return write!(formatter, "{message}");
            }
            CampaignRecordError::Io(error) => {
                // What: `error.fmt(formatter)` writes the operating-system failure text.
                // Why:  Diagnostics keep the underlying reason when the text is not normalized.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return error.message;
                // ```
                return fmt::Display::fmt(error, formatter);
            }
        }
    }
}

/// What:
///  `impl From<io::Error> for CampaignRecordError` converts operating-system failures into the shared enum.
/// Why:
///  A filesystem call can propagate with the `?` operator without hand-written match arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An Error thrown by fs is caught and rethrown unchanged.
/// ```
impl From<io::Error> for CampaignRecordError {
    /// What:
    ///  `from(error: io::Error)` wraps the operating-system failure in `CampaignRecordError::Io`.
    ///       `io::Error` moves ownership into the wrapper;
    ///  borrowing would not outlive the call.
    /// Why:
    ///  Every file operation can use `?` and still keep the Node error code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: io::Error) -> CampaignRecordError {
        // What: `CampaignRecordError::Io(error)` wraps the failure as the `Io` variant.
        // Why:  This is the only conversion the shared error type needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error;
        // ```
        return CampaignRecordError::Io(error);
    }
}

/// What:
///  `impl Error for CampaignRecordError` marks the enum as a standard failure.
/// Why:
///  Callers can propagate it with `?` and inspect its operating-system source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CampaignRecordError extends Error {}
/// ```
impl Error for CampaignRecordError {
    /// What:
    ///  `source(&self)` borrows the wrapped operating-system failure when one exists.
    ///       `Option<&(dyn Error + 'static)>` borrows the stored source (sibling `Box<dyn Error>` would own it).
    /// Why:
    ///  Callers may inspect the underlying failure without parsing the printed message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.cause;
    /// ```
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // What: Match the variant that wraps another error.
        // Why:  Tooling and JSON syntax failures have no nested source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.cause) return this.cause; return undefined;
        // ```
        match self {
            CampaignRecordError::Io(error) => {
                return Some(error);
            }
            CampaignRecordError::Tooling(_message) | CampaignRecordError::JsonSyntax(_message) => {
                return None;
            }
        }
    }
}
