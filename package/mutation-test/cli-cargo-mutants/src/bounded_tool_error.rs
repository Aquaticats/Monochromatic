//! What:
//!  Typed failures of the supervised program runner:
//!  a refused start,
//!  a failed wait,
//!  a capture failure,
//!  a deadline with its bounded partial output and a tooling refusal.
//! Why:
//!  The TypeScript runner rejects an uninstalled program with a Node `Error`,
//!  rejects a deadline with `CargoMutantsToolingError`,
//!  and the port keeps both names and exact messages while retaining the cause chain.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { CargoMutantsToolingError } from './error.ts';
//! ```

/// Import the bounded output carried by a deadline failure.
use crate::bounded_tool_output::BoundedToolOutput;
/// Import the Linux error code names used in start failures.
use crate::claim_identity_errors::io_error_code;
/// Import the shared tooling error carrier.
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// Import formatting so each failure renders its JavaScript-compatible message.
use std::fmt;
/// Import durations for the deadline message and the stored bound.
use std::time::Duration;

/// What:
///  A failure of one supervised program call.
///  `Deadline` is a record variant with the bounded output captured before the stop,
///  while `Tooling` wraps the shared exact-message error type (siblings `Start`,
///  `Wait`,
///  `Io`).
/// Why:
///  Callers classify a refused start,
///  a wait failure and a deadline without parsing text,
///  while tests compare the TypeScript error name and exact message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BoundedToolError =
///   | { kind: 'start'; program: string; cause: Error }
///   | { kind: 'wait'; program: string; cause: Error }
///   | { kind: 'io'; cause: Error }
///   | { kind: 'deadline'; program: string; deadlineMs: number; output: BoundedToolOutput }
///   | { kind: 'tooling'; error: CargoMutantsToolingError };
/// ```
#[derive(Debug)]
pub enum BoundedToolError {
    /// The operating system refused to start the program,
    /// as Node's `spawn` failure.
    Start {
        /// Program name or path as the caller spelled it.
        program: String,
        /// The start system error.
        source: std::io::Error,
    },
    /// The wait for an already-started program failed.
    Wait {
        /// Program name or path as the caller spelled it.
        program: String,
        /// The wait system error.
        source: std::io::Error,
    },
    /// Making the stdin file or the output capture failed before a start.
    Io {
        /// The filesystem or descriptor failure.
        source: std::io::Error,
    },
    /// The deadline passed while the program still ran;
    /// the child and its descendants were ended and the bounded output is kept beside the message.
    Deadline {
        /// Program name or path as the caller spelled it.
        program: String,
        /// The bound the wait crossed.
        deadline: Duration,
        /// The bounded output captured before the stop,
        /// boxed so the error enum stays small.
        output: Box<BoundedToolOutput>,
    },
    /// An application-level refusal carrying an exact diagnostic sentence.
    Tooling(/** The shared refusal with its exact sentence. */ CargoMutantsToolingError),
}

/// What:
///  Construction and JavaScript-compatible naming helpers for bound failures.
/// Why:
///  Fixture rows compare both the error class name and its exact message,
///  while callers inspect the source error through `std::error::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message; error.cause;
/// ```
impl BoundedToolError {
    /// What:
    ///  Wraps an application refusal with an exact sentence.
    /// Why:
    ///  The fixture ceiling and process-limit branches throw `CargoMutantsToolingError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CargoMutantsToolingError(message);
    /// ```
    pub fn tooling(message: impl Into<String>) -> Self {
        return Self::Tooling(CargoMutantsToolingError::new(message));
    }

    /// What:
    ///  Returns the TypeScript error class name for this failure.
    /// Why:
    ///  The Node start failure has name `Error`,
    ///  while the deadline and tooling refusals have name `CargoMutantsToolingError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::Start {
                ..
            }
            | Self::Wait {
                ..
            }
            | Self::Io {
                ..
            } => "Error",
            Self::Deadline {
                ..
            } => "CargoMutantsToolingError",
            Self::Tooling(_) => "CargoMutantsToolingError",
        };
    }

    /// What:
    ///  Renders the exact message a caller or fixture compares.
    /// Why:
    ///  A missing program keeps Node's `spawn <program> ENOENT` text,
    ///  and a deadline keeps the wording of `run-program.ts`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::Start {
                program,
                source,
            } => start_message(program.as_str(), source),
            Self::Wait {
                program,
                source,
            } => {
                format!("waiting for {program} failed: {source}")
            }
            Self::Io {
                source,
            } => source.to_string(),
            Self::Deadline {
                program,
                deadline,
                output: _,
            } => format!(
                "{program} was still running after {} ms; stopped waiting and requested SIGKILL.",
                deadline.as_millis()
            ),
            Self::Tooling(error) => String::from(error.message()),
        };
    }

    /// What:
    ///  Returns the bounded output captured before a deadline,
    ///  when the failure is a deadline.
    /// Why:
    ///  A caller that needs what the hung program printed before it was stopped
    ///  reads it without matching every error variant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.output;
    /// ```
    pub fn partial_output(&self) -> Option<&BoundedToolOutput> {
        return match self {
            Self::Deadline {
                output,
                ..
            } => Some(output.as_ref()),
            _ => None,
        };
    }
}

/// What:
///  Builds the start failure sentence Node uses for `spawn`.
/// Why:
///  Missing executables answer `spawn <program> ENOENT`,
///  while other start refusals keep their code or operating system sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `spawn ${program} ${error.code ?? error.message}`;
/// ```
fn start_message(
    program: &str,
    source: &std::io::Error,
) -> String {
    let code: &str = io_error_code(source);
    if !code.is_empty() {
        return format!("spawn {program} {code}");
    }
    return format!("spawn {program}: {source}");
}

/// What:
///  Renders a bound failure through Rust's display interface.
/// Why:
///  Printing an error prints the same message fixture rows compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for BoundedToolError {
    /// Write the failure message into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// What:
///  The standard error trait with source chaining.
/// Why:
///  Callers use `?` and can inspect the underlying operating system error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.cause;
/// ```
impl std::error::Error for BoundedToolError {
    /// Return the system error behind a start,
    /// wait or I/O failure.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        return match self {
            Self::Start {
                source,
                ..
            }
            | Self::Wait {
                source,
                ..
            }
            | Self::Io {
                source,
            } => Some(source),
            Self::Deadline {
                ..
            }
            | Self::Tooling(_) => None,
        };
    }
}

/// What:
///  Converts an operating system error into a capture or stdin failure.
/// Why:
///  `?` propagates descriptor setup failures through the supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<std::io::Error> for BoundedToolError {
    /// Wrap an I/O error as `Io`.
    fn from(source: std::io::Error) -> Self {
        return Self::Io {
            source,
        };
    }
}
