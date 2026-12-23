//! What:
//!  The typed refusal of the split printed manifest names reading.
//! Why:
//!  A placement data file that cannot be read stops round eight before it can answer,
//!  and callers keep one typed error with the sentence the reading would print.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw new Error(message);
//! ```

/// Import formatting for the printed refusal.
use std::fmt;

/// What:
///  A reading of the split printed manifest names that could not answer.
/// Why:
///  Round eight returns its reading or this refusal,
///  so a caller tells a missing data file from a tree that read not done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SplitPrintedManifestNamesReadError = Error & { message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitPrintedManifestNamesReadError {
    /// The sentence naming what could not be read.
    message: String,
}

/// The constructor that builds the refusal from a placement reader's sentence.
impl SplitPrintedManifestNamesReadError {
    /// What:
    ///  Build the refusal from the sentence a placement reader gave.
    /// Why:
    ///  Every refusal of the boundary stands in one typed value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message);
    /// ```
    pub fn new(message: String) -> SplitPrintedManifestNamesReadError {
        return SplitPrintedManifestNamesReadError {
            message,
        };
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Tests compare the sentence and callers print it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// Prints the same refusal sentence the reading answered.
impl fmt::Display for SplitPrintedManifestNamesReadError {
    /// What:
    ///  Write the refusal sentence for a printed error.
    /// Why:
    ///  Logs show the same sentence the reading answered.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// Marks the refusal as a standard error,
/// so callers can propagate it with `?`.
impl std::error::Error for SplitPrintedManifestNamesReadError {}
