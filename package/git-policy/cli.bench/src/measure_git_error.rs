//! What:
//!  The failure type shared by the latency program's Git,
//!  shape,
//!  service,
//!  evidence and scratch modules.
//! Why:
//!  Callers keep one typed error while the message,
//!  native command failure and sample-set classification remain distinguishable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw new Error(message); throw new NativeVerificationError(message); throw new SampleSetError(message);
//! ```

/// What:
///  `SampleSetError` is the statistics error a scenario report can return.
/// Why:
///  Report construction overlaps a sample set that cannot answer a statistic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SampleSetError } from './native-perf-statistics.ts';
/// ```
use crate::latency_statistics::SampleSetError;
/// What:
///  `Error` is Rust's standard error trait so callers propagate one error type with `?`.
///  A trait is close to a TypeScript interface.
/// Why:
///  The program and tests print and inspect one failure value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class MeasureGitError extends Error {}
/// ```
use std::error::Error;
/// What:
///  `fmt` supplies the printable message of the shared error.
/// Why:
///  Tests and the program compare the exact sentence each failure carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // error.message
/// ```
use std::fmt;

/// What:
///  `MeasureGitError` is the outcome failure of a measurement step:
///  a custom `Message`,
///  a `CommandFailure` matching the reference runner's error name,
///  an operating-system `Io` failure,
///  a `SampleSet` rejection or a `Json` read failure.
///       It owns its text in `String` (sibling `&str`) so it can outlive the call that created it.
/// Why:
///  The fixture corpus records the name and message separately for custom and command failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MeasureGitError = Error | NativeVerificationError | SampleSetError;
/// ```
#[derive(Debug)]
pub enum MeasureGitError {
    /// What:
    ///  A message the benchmark itself constructs.
    /// Why:
    ///  The reference errors keep their exact `Error` name and message.
    Message(
        /// The sentence the benchmark itself built,
        /// kept as one owned string.
        String,
    ),
    /// What:
    ///  A command that could not start or exited nonzero when its caller did not allow failure.
    /// Why:
    ///  The reference runner classifies these as `NativeVerificationError`.
    CommandFailure(
        /// The message of a command that could not start or exited nonzero when its caller did not allow failure.
        String,
    ),
    /// What:
    ///  An operating-system error with its own message.
    /// Why:
    ///  File and directory failures propagate without losing their original kind.
    Io(
        /// The operating-system failure with its own message and error kind kept whole.
        std::io::Error,
    ),
    /// What:
    ///  An unanswerable sample set from the statistics module.
    /// Why:
    ///  A report with an empty side rejects through the shared statistics failure.
    SampleSet(
        /// The statistics refusal a report got when a sample set could not answer a statistic.
        SampleSetError,
    ),
    /// What:
    ///  A JSON parse or write failure.
    /// Why:
    ///  Evidence and output documents report malformed input as a typed failure.
    Json(
        /// The JSON parser or writer failure,
        /// keeping serde's own message and location.
        serde_json::Error,
    ),
}

/// What:
///  `impl MeasureGitError` constructs custom failures and names each branch.
/// Why:
///  Callers construct a message without a conversion and tests compare the reference error name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Error(message); new NativeVerificationError(message);
/// ```
impl MeasureGitError {
    /// What:
    ///  Build a custom `Message` failure from text.
    /// Why:
    ///  Validation errors keep the exact sentence the TypeScript throws.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error(message);
    /// ```
    pub fn message(text: impl Into<String>) -> MeasureGitError {
        // What: `text.into()` converts any accepted text into an owned `String`.
        // Why:  the error outlives the borrowed message source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Error(text);
        // ```
        return MeasureGitError::Message(text.into());
    }

    /// What:
    ///  Build a command failure from text.
    /// Why:
    ///  The reference's command runner throws `NativeVerificationError` with this exact message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new NativeVerificationError(message);
    /// ```
    pub fn command_failure(text: impl Into<String>) -> MeasureGitError {
        // `into()` builds the owned message of the command failure.
        return MeasureGitError::CommandFailure(text.into());
    }

    /// What:
    ///  Return the reference error class name for this failure.
    /// Why:
    ///  Fixture comparisons check the TS error name without parsing the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        // What: Match each variant to its reference error class name.
        // Why:  a custom validation error and a failed command have different names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error.name;
        // ```
        return match self {
            MeasureGitError::Message(_) => "Error",
            MeasureGitError::CommandFailure(_) => "NativeVerificationError",
            MeasureGitError::Io(_) => "Error",
            MeasureGitError::SampleSet(_) => "SampleSetError",
            MeasureGitError::Json(_) => "SyntaxError",
        };
    }
}

/// What:
///  `impl fmt::Display for MeasureGitError` prints the exact failure message.
/// Why:
///  The program's error line and fixture messages compare this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return error.message;
/// ```
impl fmt::Display for MeasureGitError {
    /// What:
    ///  Write the inner message for every variant.
    /// Why:
    ///  `formatter` is borrowed only for this write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.message;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match the variant to its displayable inner error.
        // Why:  each variant keeps its own sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error.message;
        // ```
        return match self {
            MeasureGitError::Message(text) => formatter.write_str(text.as_str()),
            MeasureGitError::CommandFailure(text) => formatter.write_str(text.as_str()),
            MeasureGitError::Io(error) => fmt::Display::fmt(error, formatter),
            MeasureGitError::SampleSet(error) => fmt::Display::fmt(error, formatter),
            MeasureGitError::Json(error) => fmt::Display::fmt(error, formatter),
        };
    }
}

/// What:
///  `impl Error for MeasureGitError` exposes the shared failure as a standard error.
/// Why:
///  Callers can propagate and inspect it through ordinary error handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MeasureGitError extends Error {}
/// ```
impl Error for MeasureGitError {}

/// What:
///  `impl From<std::io::Error>` wraps an operating-system failure.
/// Why:
///  `?` on file,
///  directory and socket operations propagates without a manual match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
impl From<std::io::Error> for MeasureGitError {
    /// What:
    ///  Wrap the I/O error in the shared variant.
    /// Why:
    ///  callers use `?` on every file-system operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: std::io::Error) -> MeasureGitError {
        // What: `Io(error)` moves the I/O error into the shared enum.
        // Why:  the lossless error is preserved for Display.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error;
        // ```
        return MeasureGitError::Io(error);
    }
}

/// What:
///  `impl From<SampleSetError>` wraps a statistics rejection.
/// Why:
///  Scenario report construction propagates its error with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
impl From<SampleSetError> for MeasureGitError {
    /// What:
    ///  Wrap the sample-set failure in the shared variant.
    /// Why:
    ///  report construction returns the same shared error type as other modules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: SampleSetError) -> MeasureGitError {
        // `SampleSet(error)` keeps the statistics classification.
        return MeasureGitError::SampleSet(error);
    }
}

/// What:
///  `impl From<serde_json::Error>` wraps a JSON failure.
/// Why:
///  Evidence parsing and report writing propagate with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
impl From<serde_json::Error> for MeasureGitError {
    /// What:
    ///  Wrap the JSON error in the shared variant.
    /// Why:
    ///  callers share one result type across modules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: serde_json::Error) -> MeasureGitError {
        // `Json(error)` keeps the parser's message.
        return MeasureGitError::Json(error);
    }
}
