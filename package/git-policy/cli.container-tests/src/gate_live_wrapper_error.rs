//! What:
//!  The typed refusals of the assembled live gate entry point.
//! Why:
//!  Each step of `test-native-container.ts` throws its own error class,
//!  and the wrapper records that class name beside the exact sentence it printed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GateRunError = NativeVerificationError | CargoMutantsToolingError | Error;
//! ```

/// Import the formatting module:
/// the `Display` impl below writes the refusal's sentence through a `Formatter`.
use std::fmt;

/// Import the shared tooling refusal class a gate option value gets when the container limit parser rejects it.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;

/// Import the Clippy toolchain lookup refusal class so a missing toolchain keeps its own class name.
use crate::gate_arguments_clippy_toolchain::GateClippyToolchainError;
/// Import the verification refusal class raised by a gate step or the check pair.
use crate::gate_checks_error::NativeVerificationError;
/// Import the test base refusal class carried by a base command or build context failure.
use crate::gate_checks_test_base_layers::TestBaseError;
/// Import the live build refusal class for failures of the test image build,
/// its inspection or its cleanup.
use crate::gate_live_build_error::GateLiveBuildError;
/// Import the manifest refusal class so a manifest write failure keeps its sentence.
use crate::gate_manifest::GateManifestError;
/// Import the syscall profile and podman security report refusal class.
use crate::gate_profile_error::GateProfileError;
/// Import the sidecar lock discovery and diagnostic refusal class.
use crate::sidecar_locks_types::SidecarLockError;
/// Import the source snapshot,
/// dependency stand-in and vendor refusal class.
use crate::source_snapshot_error::SourceSnapshotError;

/// One refusal from the assembled gate entry point.
#[derive(Debug)]
pub enum GateLiveWrapperError {
    /// A gate option value refused by the shared container limit parser.
    Tooling(
        /// The shared tooling refusal that names the refused option value or limit.
        CargoMutantsToolingError,
    ),
    /// A verification refusal raised by a gate step or the check pair.
    Verification(
        /// The verification refusal carrying the step's own sentence and class name.
        NativeVerificationError,
    ),
    /// A sidecar lock discovery or diagnostic failure.
    Sidecar(
        /// The sidecar lock refusal a lock discovery or diagnostic step returned.
        SidecarLockError,
    ),
    /// A test base command or context failure.
    TestBase(
        /// The test base refusal a base command or build context creation returned.
        TestBaseError,
    ),
    /// A Clippy toolchain lookup failure.
    Clippy(
        /// The Clippy lookup refusal that names the toolchain it could not find.
        GateClippyToolchainError,
    ),
    /// A syscall profile or podman security report failure.
    Profile(
        /// The profile refusal a syscall profile or security report step returned.
        GateProfileError,
    ),
    /// A test image build,
    /// inspection or cleanup failure.
    Build(
        /// The live build refusal from the image build,
        /// its inspection or its cleanup.
        GateLiveBuildError,
    ),
    /// A source snapshot,
    /// dependency stand-in or vendor failure.
    Snapshot(
        /// The snapshot refusal from copying sources,
        /// writing dependency stand-ins or vendoring dependencies.
        SourceSnapshotError,
    ),
    /// A manifest write failure.
    Manifest(
        /// The manifest refusal from writing the gate's manifest file.
        GateManifestError,
    ),
    /// A local filesystem refusal that carries no ported class.
    Io {
        /// The operating system's message text.
        message: String,
    },
}

/// Construction of an untyped local refusal and the accessors that read a refusal's class name and sentence.
impl GateLiveWrapperError {
    /// Build a local filesystem refusal from its message.
    pub fn io(message: impl Into<String>) -> Self {
        return Self::Io {
            message: message.into(),
        };
    }

    /// Answer the TypeScript-style error class name.
    pub fn name(&self) -> &str {
        return match self {
            Self::Tooling(error) => error.name(),
            Self::Verification(error) => error.name(),
            Self::Sidecar(error) => error.name(),
            Self::TestBase(error) => error.name(),
            Self::Clippy(error) => error.name(),
            Self::Profile(error) => error.name(),
            Self::Build(error) => error.name(),
            Self::Snapshot(error) => error.name(),
            Self::Manifest(error) => error.name(),
            Self::Io {
                ..
            } => "Error",
        };
    }

    /// Answer the refusal's sentence.
    pub fn message(&self) -> String {
        return match self {
            Self::Tooling(error) => error.to_string(),
            Self::Verification(error) => String::from(error.message()),
            Self::Sidecar(error) => error.to_string(),
            Self::TestBase(error) => error.message(),
            Self::Clippy(error) => error.message(),
            Self::Profile(error) => error.to_string(),
            Self::Build(error) => error.message(),
            Self::Snapshot(error) => error.to_string(),
            Self::Manifest(error) => error.message(),
            Self::Io {
                message,
            } => message.clone(),
        };
    }
}

/// Prints the refusal's sentence so callers can format it like an ordinary error.
impl fmt::Display for GateLiveWrapperError {
    /// Write the refusal's sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Marks the refusal as a standard error so error bounds and `?` accept it;
/// every method has its default.
impl std::error::Error for GateLiveWrapperError {}

/// Converts a shared tooling refusal into the gate's own refusal without losing its class name.
impl From<CargoMutantsToolingError> for GateLiveWrapperError {
    /// Keep the shared tooling refusal with its class name.
    fn from(error: CargoMutantsToolingError) -> Self {
        return Self::Tooling(error);
    }
}

/// Converts a verification refusal into the gate's own refusal,
/// keeping the step's sentence.
impl From<NativeVerificationError> for GateLiveWrapperError {
    /// Keep the verification refusal with its sentence.
    fn from(error: NativeVerificationError) -> Self {
        return Self::Verification(error);
    }
}

/// Converts a sidecar lock refusal into the gate's own refusal,
/// keeping its class name.
impl From<SidecarLockError> for GateLiveWrapperError {
    /// Keep the sidecar refusal with its class name.
    fn from(error: SidecarLockError) -> Self {
        return Self::Sidecar(error);
    }
}

/// Converts a test base refusal into the gate's own refusal,
/// keeping its sentence.
impl From<TestBaseError> for GateLiveWrapperError {
    /// Keep the test base refusal with its class name.
    fn from(error: TestBaseError) -> Self {
        return Self::TestBase(error);
    }
}

/// Converts a Clippy toolchain refusal into the gate's own refusal,
/// keeping its class name.
impl From<GateClippyToolchainError> for GateLiveWrapperError {
    /// Keep the Clippy lookup refusal with its class name.
    fn from(error: GateClippyToolchainError) -> Self {
        return Self::Clippy(error);
    }
}

/// Converts a profile refusal into the gate's own refusal,
/// keeping its sentence.
impl From<GateProfileError> for GateLiveWrapperError {
    /// Keep the profile refusal with its class name.
    fn from(error: GateProfileError) -> Self {
        return Self::Profile(error);
    }
}

/// Converts a live build refusal into the gate's own refusal,
/// keeping its message.
impl From<GateLiveBuildError> for GateLiveWrapperError {
    /// Keep the live build refusal with its class name.
    fn from(error: GateLiveBuildError) -> Self {
        return Self::Build(error);
    }
}

/// Converts a snapshot refusal into the gate's own refusal,
/// keeping its sentence.
impl From<SourceSnapshotError> for GateLiveWrapperError {
    /// Keep the snapshot refusal with its class name.
    fn from(error: SourceSnapshotError) -> Self {
        return Self::Snapshot(error);
    }
}

/// Converts a manifest refusal into the gate's own refusal,
/// keeping its sentence.
impl From<GateManifestError> for GateLiveWrapperError {
    /// Keep the manifest write refusal with its class name.
    fn from(error: GateManifestError) -> Self {
        return Self::Manifest(error);
    }
}

/// Converts a local filesystem error into the untyped `Io` refusal whose class name is `Error`.
impl From<std::io::Error> for GateLiveWrapperError {
    /// Wrap a local filesystem failure as an `Error` sentence.
    fn from(error: std::io::Error) -> Self {
        return Self::io(error.to_string());
    }
}
