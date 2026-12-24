//! What:
//!  The one typed refusal every fuzz command step reports,
//!  keeping the TypeScript error class name and sentence apart.
//! Why:
//!  The captured corpus compares both the class name and the message for every accepted and rejected path,
//!  so the CLI prints the class name before the sentence and tests can inspect the kind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class NativeVerificationError extends Error { override name = 'NativeVerificationError'; }
//! ```

/// Import the Containerfile refusal from the existing base-image naming module.
use crate::container_image_base_image_names::NativeVerificationError as ContainerfileError;
/// Import the option parser refusal so its sentence and name stay the captured ones.
use crate::fuzz_options::FuzzOptionsError;
/// Import the input copy refusal so its copied sentence and name stay the captured ones.
use crate::fuzz_options_inputs::FuzzInputsError;
/// Import the refusal of the shared nextest download.
use crate::source_snapshot_error::SourceSnapshotError;
/// Import formatting for the refusal display.
use std::fmt;

/// What:
///  `FuzzCommandError` is one typed refusal of the fuzz container command.
/// Why:
///  Each branch names the source that decided it while the printed sentence
///  and TypeScript error class name stay byte-compatible with the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzCommandError =
///   | { kind: 'options'; error: FuzzOptionsError }
///   | { kind: 'inputs'; error: FuzzInputsError }
///   | { kind: 'containerfile'; error: NativeVerificationError }
///   | { kind: 'named'; name: string; message: string }
///   | { kind: 'timed-out'; step: string; milliseconds: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FuzzCommandError {
    /// The command-line parser refused the arguments.
    Options(
        /// The parser's own refusal,
        /// keeping its captured class name and sentence.
        FuzzOptionsError,
    ),
    /// Copying fuzz inputs or wrapper snapshot entries refused.
    Inputs(
        /// The input copy's own refusal,
        /// keeping its captured sentence.
        FuzzInputsError,
    ),
    /// A Containerfile named a base the record refuses.
    Containerfile(
        /// The container image naming module's verification refusal.
        ContainerfileError,
    ),
    /// A refusal with a class name the caller supplied.
    Named {
        /// The TypeScript error class name.
        name: String,
        /// The exact sentence printed after the name.
        message: String,
    },
    /// A command deadline ended the command.
    TimedOut {
        /// The step name that was stopped.
        step: String,
        /// The deadline in milliseconds.
        milliseconds: u64,
    },
}

/// What:
///  `impl FuzzCommandError` builds and explains each refusal:
///  `native` and `error` make one from a sentence,
///  `name` gives the class name,
///  `message` the sentence,
///  and `report` joins them the way an uncaught TypeScript error prints.
/// Why:
///  the captured corpus compares both the class name and the message,
///  and the CLI prints `Name: message`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl FuzzCommandError {
    /// What:
    ///  Build a `NativeVerificationError` with one sentence.
    /// Why:
    ///  Most fuzz command refusals are a single captured sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new NativeVerificationError(message);
    /// ```
    pub fn native(message: String) -> Self {
        return Self::Named {
            name: String::from("NativeVerificationError"),
            message,
        };
    }

    /// What:
    ///  Return the TypeScript error class name this refusal stands for.
    /// Why:
    ///  Node prints the class name before the message and the corpus keeps both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &str {
        return match self {
            Self::Options(_) => "NativeVerificationError",
            Self::Inputs(error) => error.name(),
            Self::Containerfile(_) => "NativeVerificationError",
            Self::Named {
                name,
                ..
            } => name.as_str(),
            Self::TimedOut {
                ..
            } => "CommandStoppedAtItsDeadlineError",
        };
    }

    /// What:
    ///  Return the exact sentence printed after the error class name.
    /// Why:
    ///  Captured refusals compare the message without the class prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::Options(error) => error.to_string(),
            Self::Inputs(error) => error.to_string(),
            Self::Containerfile(error) => error.to_string(),
            Self::Named {
                message,
                ..
            } => message.clone(),
            Self::TimedOut {
                step,
                milliseconds,
            } => format!(
                "{step} was still running after {milliseconds} ms, the bound it is given, so it and everything it started were stopped."
            ),
        };
    }

    /// What:
    ///  Produce the one stderr line the CLI prints for this refusal.
    /// Why:
    ///  The captured TypeScript uncaught error prints `Name: message`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`${error.name}: ${error.message}`);
    /// ```
    pub fn report(&self) -> String {
        return format!("{}: {}", self.name(), self.message());
    }
}

/// What:
///  `impl Display for FuzzCommandError` writes the refusal sentence without the class prefix.
/// Why:
///  a caller that already printed the name,
///  or a test that compares messages,
///  reads the sentence alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for FuzzCommandError {
    /// What:
    ///  Write the refusal sentence without the class prefix.
    /// Why:
    ///  Callers that already print a name,
    ///  or tests that compare messages,
    ///  read the sentence alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// What:
///  `impl Error for FuzzCommandError` makes the refusal a standard Rust error so `?` and boxed errors accept it.
/// Why:
///  the fuzz command steps answer `Result<_, FuzzCommandError>` and callers may propagate it as an `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for FuzzCommandError {}

/// What:
///  Convert an option refusal into the shared fuzz command refusal.
/// Why:
///  The CLI propagates the parser's exact sentence and class name with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(...);
/// ```
impl From<FuzzOptionsError> for FuzzCommandError {
    /// What:
    ///  Wrap the option error without changing its message.
    /// Why:
    ///  The captured refusal path depends on the exact wording.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error;
    /// ```
    fn from(error: FuzzOptionsError) -> Self {
        return Self::Options(error);
    }
}

/// What:
///  Convert a fuzz input refusal into the shared fuzz command refusal.
/// Why:
///  Input copying keeps its own class name (`NativeVerificationError` or `Error`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<FuzzInputsError> for FuzzCommandError {
    /// What:
    ///  Wrap the input error without changing its message or class name.
    /// Why:
    ///  Missing executable and copy failures are captured separately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error;
    /// ```
    fn from(error: FuzzInputsError) -> Self {
        return Self::Inputs(error);
    }
}

/// What:
///  Convert a refused nextest download into the shared fuzz command refusal.
/// Why:
///  The download keeps the class name and sentence TypeScript gave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<SourceSnapshotError> for FuzzCommandError {
    /// What:
    ///  Carry the name and sentence over unchanged.
    /// Why:
    ///  A failed request,
    ///  a refused status and a wrong digest each read differently to the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error;
    /// ```
    fn from(error: SourceSnapshotError) -> Self {
        return Self::Named {
            name: String::from(error.name()),
            message: error.to_string(),
        };
    }
}

/// What:
///  Convert a pinned Containerfile refusal into the shared fuzz command refusal.
/// Why:
///  The base-image naming module owns the Containerfile decision sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<ContainerfileError> for FuzzCommandError {
    /// What:
    ///  Wrap the Containerfile refusal without changing its message.
    /// Why:
    ///  The decision reference suffix is part of the captured sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error;
    /// ```
    fn from(error: ContainerfileError) -> Self {
        return Self::Containerfile(error);
    }
}
