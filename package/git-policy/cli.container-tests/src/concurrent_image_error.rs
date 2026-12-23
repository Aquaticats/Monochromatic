//! What:
//!  The typed refusal returned by the concurrent end-to-end image runner.
//! Why:
//!  The TypeScript runner throws `NativeVerificationError`,
//!  `CargoMutantsToolingError` and ordinary `Error` values,
//!  and captured rejection cases compare both the class name and the sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { NativeVerificationError } from './native-verification-process.ts';
//! // import { CargoMutantsToolingError } from './container-limits.ts';
//! ```

/// Import formatting so each refusal renders its sentence.
///
/// What:
///     `fmt` provides `Display` and `Formatter`,
///     the standard way a Rust error prints one sentence;
///     its sibling `Debug` is derived separately for test failures.
/// Why:
///     the command prints one diagnostic line and tests compare the message alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // error.message
/// ```
use std::fmt;

/// Import the shared container limit tooling error.
///
/// What:
///     `CargoMutantsToolingError` keeps the exact option refusal sentences and class name;
///     its sibling a local enum would duplicate the shared parser's diagnostics.
/// Why:
///     invalid `--memory`,
///     `--cpus` and `--pids-limit` cases are shared with other runners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { CargoMutantsToolingError } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;

/// Import the test base error that carries verification and filesystem refusals.
///
/// What:
///     `TestBaseError` keeps a `NativeVerificationError` apart from an operating system error;
///     its sibling a single string would lose the recorded class name.
/// Why:
///     the derived base image handle returns this error for pull,
///     build and read failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError | NodeJS.ErrnoException
/// ```
use crate::gate_checks_error::NativeVerificationError;
/// Import the test base error that carries both verification and filesystem refusals.
///
/// What:
///     `TestBaseError` keeps a `NativeVerificationError` refusal apart from an operating-system error;
///     its sibling a single string would lose the recorded class name.
/// Why:
///     the derived base image handle answers this error for its pull,
///     build and read failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError | NodeJS.ErrnoException
/// ```
use crate::gate_checks_test_base_layers::TestBaseError;

/// Import the snapshot module's refusal type.
///
/// What:
///     `SourceSnapshotError` carries snapshot copy and cargo vendor refusals;
///     its sibling `std::io::Error` only covers the filesystem branches.
/// Why:
///     the runner copies the snapshot and vendors dependencies through that module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::source_snapshot_error::SourceSnapshotError;

/// What:
///  `ConcurrentImageError` is one refusal of the concurrent image command.
/// Why:
///  callers compare the stable TypeScript class name and the exact sentence,
///  while the runner maps each shared module's own error without string rewriting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConcurrentImageError =
///   | NativeVerificationError
///   | CargoMutantsToolingError
///   | Error;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConcurrentImageError {
    /// A refusal raised by the runner itself.
    Native {
        /// Exact sentence after the class name.
        message: String,
    },
    /// A container option refusal from the shared engine.
    Tooling {
        /// Shared option failure with its sentence and class name.
        error: CargoMutantsToolingError,
    },
    /// A derived base image lookup or build failure.
    TestBase {
        /// Failure returned by the base image handle.
        error: TestBaseError,
    },
    /// A snapshot copy or cargo vendor failure.
    Snapshot {
        /// Failure returned by the snapshot or vendor module.
        error: SourceSnapshotError,
    },
    /// An operating system error from a direct file call.
    Io {
        /// Operating system message.
        message: String,
    },
}

/// Methods that construct and read one concurrent image refusal.
impl ConcurrentImageError {
    /// Build a runner verification refusal with one sentence.
    ///
    /// What:
    ///  `message` accepts any text convertible to an owned `String`
    ///  (its sibling `&str` would borrow a temporary the error outlives).
    /// Why:
    ///  usage and resolver refusals are plain `NativeVerificationError` sentences.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeVerificationError(message);
    /// ```
    pub fn native(message: impl Into<String>) -> Self {
        return Self::Native {
            message: message.into(),
        };
    }

    /// Build an ordinary operating system error refusal.
    ///
    /// What:
    ///  wraps the error text with the TypeScript `Error` class name;
    ///  its sibling `std::io::Error` would lose the captured class name.
    /// Why:
    ///  writing the generated Containerfile fails as a plain `Error`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Error(message);
    /// ```
    pub fn io(message: impl Into<String>) -> Self {
        return Self::Io {
            message: message.into(),
        };
    }

    /// Answer the stable TypeScript error class name.
    ///
    /// What:
    ///  returns the class name the captured rejection records carry;
    ///  its sibling `std::any::type_name` names the Rust type instead.
    /// Why:
    ///  fixture comparisons check both the name and the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &str {
        return match self {
            Self::Native {
                ..
            } => "NativeVerificationError",
            Self::Io {
                ..
            } => "Error",
            Self::Tooling {
                error,
            } => error.name(),
            Self::TestBase {
                error,
            } => error.name(),
            Self::Snapshot {
                error,
            } => error.name(),
        };
    }

    /// Answer the exact sentence after the error class name.
    ///
    /// What:
    ///  delegates to each wrapped error's own message,
    ///  keeping multiline child stderr exactly as the TypeScript template produced it.
    /// Why:
    ///  rejection fixtures compare the whole message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::Native {
                message,
            }
            | Self::Io {
                message,
            } => message.clone(),
            Self::Tooling {
                error,
            } => error.to_string(),
            Self::TestBase {
                error,
            } => error.message(),
            Self::Snapshot {
                error,
            } => error.to_string(),
        };
    }

    /// Produce the one stderr line the CLI prints for this refusal.
    ///
    /// What:
    ///  joins the class name and sentence with a colon and space.
    /// Why:
    ///  Node's uncaught error prints `Name: message`,
    ///  which is the user-visible rejection line after stack removal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${error.name}: ${error.message}`;
    /// ```
    pub fn report(&self) -> String {
        return format!("{}: {}", self.name(), self.message());
    }
}

/// Render the refusal as its sentence.
impl fmt::Display for ConcurrentImageError {
    /// Write the stored sentence without the class prefix.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Mark the refusal as a standard error value.
impl std::error::Error for ConcurrentImageError {}

/// Convert a shared tooling option refusal into the runner refusal.
impl From<CargoMutantsToolingError> for ConcurrentImageError {
    /// Keep the shared error unchanged.
    fn from(error: CargoMutantsToolingError) -> Self {
        return Self::Tooling {
            error,
        };
    }
}

/// Convert a derived base image failure into the runner refusal.
impl From<TestBaseError> for ConcurrentImageError {
    /// Keep the base error and its recorded class name.
    fn from(error: TestBaseError) -> Self {
        return Self::TestBase {
            error,
        };
    }
}

/// Convert a verification refusal into the runner refusal.
impl From<NativeVerificationError> for ConcurrentImageError {
    /// Keep the refusal sentence under the verification class name.
    fn from(error: NativeVerificationError) -> Self {
        return Self::Native {
            message: error.message().to_owned(),
        };
    }
}

/// Convert a snapshot or vendor failure into the runner refusal.
impl From<SourceSnapshotError> for ConcurrentImageError {
    /// Keep the snapshot error and its recorded class name.
    fn from(error: SourceSnapshotError) -> Self {
        return Self::Snapshot {
            error,
        };
    }
}
