//! What:
//!  The typed operational failure of container option parsing.
//! Why:
//!  The TypeScript tooling throws CargoMutantsToolingError with exact sentences,
//!  so a branch record keeps each failing case and renders the same diagnostic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { CargoMutantsToolingError } from './error.ts';
//! ```

/// Import formatting so the error renders the recorded sentence.
use std::fmt;

/// What:
///  `CargoMutantsToolingError` stands for the TypeScript tooling error class.
/// Why:
///  Callers branch on the rejected option while tests compare the exact message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CargoMutantsToolingError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CargoMutantsToolingError {
    /// What:
    ///  The memory size text is not digits with an optional memory unit.
    /// Why:
    ///  `memoryBytes` refuses malformed text before any container starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'NotMemorySize'; size: string }
    /// ```
    NotMemorySize {
        /// What:
        ///  `size: String` is the rejected text.
        ///  Its sibling `&str` could dangle after the parser returns.
        /// Why:
        ///  The diagnostic quotes the text the caller passed.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// size: string;
        /// ```
        size: String,
    },
    /// What:
    ///  The value after `--memory` is missing or outside the accepted forms.
    /// Why:
    ///  The parser reports the exact form and the value it received.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'MemoryOption'; got: string }
    /// ```
    MemoryOption {
        /// What:
        ///  `got: String` is the quoted value or the words no value.
        ///  Its sibling `&str` would borrow a temporary empty text.
        /// Why:
        ///  The message keeps the value after the task returns.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// got: string;
        /// ```
        got: String,
    },
    /// What:
    ///  The value after `--cpus` is missing or outside the accepted count forms.
    /// Why:
    ///  The parser rejects fractions below the minimum and malformed decimals.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'CpusOption'; got: string }
    /// ```
    CpusOption {
        /// What:
        ///  `got: String` is the quoted value or the words no value.
        ///  Its sibling `&str` would borrow the parsed argument slice.
        /// Why:
        ///  The message keeps the value after the parser returns.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// got: string;
        /// ```
        got: String,
    },
    /// What:
    ///  The value after `--pids-limit` is missing or not a positive whole number.
    /// Why:
    ///  The parser rejects zero,
    ///  leading zero and fractional process counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'PidsLimitOption'; got: string }
    /// ```
    PidsLimitOption {
        /// What:
        ///  `got: String` is the quoted value or the words no value.
        ///  Its sibling `&str` would borrow a short-lived argument slice.
        /// Why:
        ///  The message keeps the value after the parser returns.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// got: string;
        /// ```
        got: String,
    },
    /// What:
    ///  `--pids-limit` was given to a task whose container has no process cap.
    /// Why:
    ///  A task without a process cap must not silently ignore the option.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'PidsLimitNotAccepted' }
    /// ```
    PidsLimitNotAccepted,
}

/// What:
///  `CargoMutantsToolingError::name` returns the TypeScript error class name.
/// Why:
///  Captured rejection records compare this name beside the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name === 'CargoMutantsToolingError';
/// ```
impl CargoMutantsToolingError {
    /// What:
    ///  Returns the fixed class name of the tooling error.
    /// Why:
    ///  The fixture records the name from the thrown TypeScript error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 'CargoMutantsToolingError';
    /// ```
    pub fn name(&self) -> &'static str {
        return "CargoMutantsToolingError";
    }

    /// What:
    ///  `message()` returns the diagnostic sentence without the error class name.
    ///  Its sibling `&str` cannot borrow a formatted variant's text,
    ///  so it returns one owned `String`.
    /// Why:
    ///  Callers of the gate proof and of the mutation launcher read `error.message` as TypeScript does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        // What: `to_string()` formats this error through its `Display` implementation.
        // Why:  The variants already render one exact sentence there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(error);
        // ```
        return self.to_string();
    }
}

/// What:
///  `Display` renders the exact sentence of the TypeScript error class.
/// Why:
///  Rejection fixtures compare the whole message rather than a fragment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for CargoMutantsToolingError {
    /// What:
    ///  Writes the diagnostic sentence for this error variant.
    /// Why:
    ///  Tests and callers read one exact text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function messageOf(error: CargoMutantsToolingError): string;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            CargoMutantsToolingError::NotMemorySize {
                size,
            } => {
                return write!(
                    formatter,
                    "{size} is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
                );
            }
            CargoMutantsToolingError::MemoryOption {
                got,
            } => {
                return write!(
                    formatter,
                    "--memory must be a whole number of bytes with an optional unit b, k, m or g (for example 512m or 2g), got {got}."
                );
            }
            CargoMutantsToolingError::CpusOption {
                got,
            } => {
                return write!(
                    formatter,
                    "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got {got}."
                );
            }
            CargoMutantsToolingError::PidsLimitOption {
                got,
            } => {
                return write!(
                    formatter,
                    "--pids-limit must be a whole number of processes from 1 (for example 128), got {got}."
                );
            }
            CargoMutantsToolingError::PidsLimitNotAccepted => {
                return formatter.write_str(
                    "--pids-limit is not accepted by this task: its container has no process cap.",
                );
            }
        }
    }
}

/// What:
///  `Error` lets callers propagate the tooling failure like any Rust error.
/// Why:
///  The parser uses the question mark operator in its callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof Error;
/// ```
impl std::error::Error for CargoMutantsToolingError {}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_errors_tests.rs"]
mod tests;
