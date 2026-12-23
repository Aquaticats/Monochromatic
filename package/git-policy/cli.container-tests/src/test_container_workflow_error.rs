//! What:
//!  The one refusal type of the gate test-container workflow,
//!  preserving the TypeScript error class name and sentence of every stage it combines.
//! Why:
//!  The workflow calls the already ported argument,
//!  sidecar,
//!  profile,
//!  base,
//!  build,
//!  manifest,
//!  toolchain and check modules,
//!  and each of those has its own error type with a TypeScript class name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // catch (error) { console.error(`${error.name}: ${error.message}`); process.exitCode = 1; }
//! ```

/// Import the shared tooling refusal of the container option parser.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;

/// Import the verification refusal of the gate arguments.
use crate::gate_arguments_error::NativeVerificationError as GateArgumentsError;
/// Import the base image command refusal.
use crate::base_image_command_error::BaseImageCommandError;
/// Import the Clippy toolchain refusal.
use crate::gate_arguments_clippy_toolchain::GateClippyToolchainError;
/// Import the gate checks pair refusal.
use crate::gate_checks_error::NativeVerificationError as GateChecksError;
/// Import the test base refusal.
use crate::gate_checks_test_base_layers::TestBaseError;
/// Import the gate live build refusal.
use crate::gate_live_build_error::GateLiveBuildError;
/// Import the manifest write refusal.
use crate::gate_manifest::GateManifestError;
/// Import the seccomp profile refusal.
use crate::gate_profile_error::GateProfileError;
/// Import the sidecar lock refusal.
use crate::sidecar_locks_types::SidecarLockError;
/// Import the source snapshot refusal.
use crate::source_snapshot_error::SourceSnapshotError;
/// Import formatting so the workflow refusal renders as its sentence.
use std::fmt;

/// What:
///  One refusal of the test-container workflow,
///  keeping the stage's own class name and sentence.
/// Why:
///  The binary and callers report one error shape while each stage stays distinct for controls that match its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError | CargoMutantsToolingError | Error
/// ```
#[derive(Debug)]
pub enum TestContainerWorkflowError {
    /// A malformed container limit option value.
    Tooling(
        /// The refusal naming the malformed limit option value.
        CargoMutantsToolingError,
    ),
    /// An option or filter refusal of the gate task.
    Arguments(
        /// The refusal naming the option or test filter the gate task refused.
        GateArgumentsError,
    ),
    /// A sidecar lock check failure.
    Sidecar(
        /// The refusal naming the sidecar lock the check could not take.
        SidecarLockError,
    ),
    /// A seccomp profile read,
    /// parse or write failure.
    Profile(
        /// The refusal naming the seccomp profile the stage could not read or write.
        GateProfileError,
    ),
    /// A base image lookup or build failure.
    Base(
        /// The refusal naming the base image lookup or build that failed.
        TestBaseError,
    ),
    /// A gate live build image listing or cleanup failure.
    Build(
        /// The refusal naming the build image listing or cleanup that failed.
        GateLiveBuildError,
    ),
    /// A source snapshot,
    /// stand-in or vendor failure.
    Snapshot(
        /// The refusal naming the snapshot entry,
        /// stand-in or vendor step that failed.
        SourceSnapshotError,
    ),
    /// A direct Podman build or inspect command failure.
    Command(
        /// The refusal naming the Podman build or inspect command that failed.
        BaseImageCommandError,
    ),
    /// A Clippy toolchain lookup failure.
    Toolchain(
        /// The refusal naming the Clippy toolchain lookup that failed.
        GateClippyToolchainError,
    ),
    /// A gate checks pair failure.
    Checks(
        /// The refusal naming which gate check pair failed.
        GateChecksError,
    ),
    /// A manifest write failure.
    Manifest(
        /// The refusal naming the manifest the workflow could not write.
        GateManifestError,
    ),
    /// A filesystem step the workflow owns.
    Io {
        /// The operating-system message text.
        message: String,
    },
}

/// What each refusal announces as its TypeScript class name.
impl TestContainerWorkflowError {
    /// Answer the TypeScript-style error class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::Tooling(error) => error.name(),
            Self::Arguments(error) => error.name(),
            Self::Sidecar(error) => error.name(),
            Self::Profile(error) => error.name(),
            Self::Base(error) => error.name(),
            Self::Build(error) => match error.name() {
                "NativeVerificationError" => "NativeVerificationError",
                "CommandStoppedAtItsDeadlineError" => "CommandStoppedAtItsDeadlineError",
                "NoAlpineVariantError" => "NoAlpineVariantError",
                "LoaderUnavailableError" => "LoaderUnavailableError",
                _ => "Error",
            },
            Self::Snapshot(error) => error.name(),
            Self::Command(error) => match error.name() {
                "NativeVerificationError" => "NativeVerificationError",
                "CommandStoppedAtItsDeadlineError" => "CommandStoppedAtItsDeadlineError",
                "NoAlpineVariantError" => "NoAlpineVariantError",
                "LoaderUnavailableError" => "LoaderUnavailableError",
                _ => "Error",
            },
            Self::Toolchain(error) => error.name(),
            Self::Checks(error) => error.name(),
            Self::Manifest(_) => "Error",
            Self::Io {
                ..
            } => "Error",
        };
    }

    /// Answer the sentence the refusal reports.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::Tooling(error) => error.to_string(),
            Self::Arguments(error) => error.message().to_owned(),
            Self::Sidecar(error) => error.to_string(),
            Self::Profile(error) => error.to_string(),
            Self::Base(error) => error.message(),
            Self::Build(error) => error.message(),
            Self::Snapshot(error) => error.to_string(),
            Self::Command(error) => error.message().to_owned(),
            Self::Toolchain(error) => error.message(),
            Self::Checks(error) => error.message().to_owned(),
            Self::Manifest(error) => error.message(),
            Self::Io {
                message,
            } => message.clone(),
        };
    }
}

/// Render one workflow refusal as its sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error)
/// ```
impl fmt::Display for TestContainerWorkflowError {
    /// Write the stored sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Mark the workflow refusal as a standard error value.
impl std::error::Error for TestContainerWorkflowError {}

/// Wrap one option parser refusal.
impl From<CargoMutantsToolingError> for TestContainerWorkflowError {
    /// Keep the tooling refusal's own name and sentence.
    fn from(error: CargoMutantsToolingError) -> Self {
        return Self::Tooling(error);
    }
}

/// Wrap one gate argument refusal.
impl From<GateArgumentsError> for TestContainerWorkflowError {
    /// Keep the gate argument refusal's name and sentence.
    fn from(error: GateArgumentsError) -> Self {
        return Self::Arguments(error);
    }
}

/// Wrap one sidecar lock refusal.
impl From<SidecarLockError> for TestContainerWorkflowError {
    /// Keep the sidecar refusal's name and sentence.
    fn from(error: SidecarLockError) -> Self {
        return Self::Sidecar(error);
    }
}

/// Wrap one seccomp profile refusal.
impl From<GateProfileError> for TestContainerWorkflowError {
    /// Keep the profile refusal's name and sentence.
    fn from(error: GateProfileError) -> Self {
        return Self::Profile(error);
    }
}

/// Wrap one test base refusal.
impl From<TestBaseError> for TestContainerWorkflowError {
    /// Keep the base refusal's name and sentence.
    fn from(error: TestBaseError) -> Self {
        return Self::Base(error);
    }
}

/// Wrap one gate live build refusal.
impl From<GateLiveBuildError> for TestContainerWorkflowError {
    /// Keep the build refusal's name and sentence.
    fn from(error: GateLiveBuildError) -> Self {
        return Self::Build(error);
    }
}

/// Wrap one source snapshot refusal.
impl From<SourceSnapshotError> for TestContainerWorkflowError {
    /// Keep the snapshot refusal's name and sentence.
    fn from(error: SourceSnapshotError) -> Self {
        return Self::Snapshot(error);
    }
}

/// Wrap one base image command refusal.
impl From<BaseImageCommandError> for TestContainerWorkflowError {
    /// Keep the command refusal's name and sentence.
    fn from(error: BaseImageCommandError) -> Self {
        return Self::Command(error);
    }
}

/// Wrap one Clippy toolchain refusal.
impl From<GateClippyToolchainError> for TestContainerWorkflowError {
    /// Keep the toolchain refusal's name and sentence.
    fn from(error: GateClippyToolchainError) -> Self {
        return Self::Toolchain(error);
    }
}

/// Wrap one gate checks refusal.
impl From<GateChecksError> for TestContainerWorkflowError {
    /// Keep the check refusal's name and sentence.
    fn from(error: GateChecksError) -> Self {
        return Self::Checks(error);
    }
}

/// Wrap one manifest write refusal.
impl From<GateManifestError> for TestContainerWorkflowError {
    /// Keep the manifest refusal's sentence.
    fn from(error: GateManifestError) -> Self {
        return Self::Manifest(error);
    }
}
