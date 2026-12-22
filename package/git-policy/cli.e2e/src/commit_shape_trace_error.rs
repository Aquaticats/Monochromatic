//! What:
//!  The error type for inconsistent trace documents and blob-size data.
//! Why:
//!  The blob-size helper and the trace reader share one error name and message shape
//!  that the captured rejection fixtures pin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class CommitShapeTraceError extends Error {}
//! ```

/// What:
///  `fmt` supplies the `Display` trait implementation for the trace error.
/// Why:
///  Errors can be printed without a separate conversion helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import needed: toString is built in.
/// ```
use std::fmt;

/// What:
///  Trace document or blob-size data is inconsistent.
/// Why:
///  Every malformed trace and missing blob size is reported with this name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommitShapeTraceError extends Error { name = 'CommitShapeTraceError'; }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitShapeTraceError {
    /// The reason and offending token or field.
    message: String,
}

/// What:
///  Build and describe a trace rejection.
/// Why:
///  The fixtures pin the error name and message,
///  so construction and access stay in one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new CommitShapeTraceError(message);
/// ```
impl CommitShapeTraceError {
    /// What:
    ///  Create a rejection carrying its message.
    /// Why:
    ///  The blob-size helper and trace reader report every failure through this error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function error(message: string): CommitShapeTraceError { return new CommitShapeTraceError(message); }
    /// ```
    pub fn new(message: String) -> CommitShapeTraceError {
        return CommitShapeTraceError {
            message,
        };
    }

    /// What:
    ///  The error name captured by the TypeScript fixtures.
    /// Why:
    ///  Comparison tests and the CLI print the same name as Node raised.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return "CommitShapeTraceError";
    }

    /// What:
    ///  The error message captured by the TypeScript fixtures.
    /// Why:
    ///  The reader tests compare it byte for byte with each rejection fixture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.message;
    /// ```
    pub fn message(&self) -> &str {
        return &self.message;
    }
}

/// What:
///  Print only the rejection message.
/// Why:
///  The fixture split keeps the error name beside the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
impl fmt::Display for CommitShapeTraceError {
    /// What:
    ///  Write the stored reason.
    /// Why:
    ///  `Error` displays use the message field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(this.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(&self.message);
    }
}
