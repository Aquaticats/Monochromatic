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

use std::fmt;

use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;

use crate::gate_arguments_clippy_toolchain::GateClippyToolchainError;
use crate::gate_checks_error::NativeVerificationError;
use crate::gate_checks_test_base_layers::TestBaseError;
use crate::gate_live_build_error::GateLiveBuildError;
use crate::gate_manifest::GateManifestError;
use crate::gate_profile_error::GateProfileError;
use crate::sidecar_locks_types::SidecarLockError;
use crate::source_snapshot_error::SourceSnapshotError;

/// One refusal from the assembled gate entry point.
#[derive(Debug)]
pub enum GateLiveWrapperError {
    /// A gate option value refused by the shared container limit parser.
    Tooling(CargoMutantsToolingError),
    /// A verification refusal raised by a gate step or the check pair.
    Verification(NativeVerificationError),
    /// A sidecar lock discovery or diagnostic failure.
    Sidecar(SidecarLockError),
    /// A test base command or context failure.
    TestBase(TestBaseError),
    /// A Clippy toolchain lookup failure.
    Clippy(GateClippyToolchainError),
    /// A syscall profile or podman security report failure.
    Profile(GateProfileError),
    /// A test image build,
    /// inspection or cleanup failure.
    Build(GateLiveBuildError),
    /// A source snapshot,
    /// dependency stand-in or vendor failure.
    Snapshot(SourceSnapshotError),
    /// A manifest write failure.
    Manifest(GateManifestError),
    /// A local filesystem refusal that carries no ported class.
    Io {
        /// The operating system's message text.
        message: String,
    },
}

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

impl fmt::Display for GateLiveWrapperError {
    /// Write the refusal's sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

impl std::error::Error for GateLiveWrapperError {}

impl From<CargoMutantsToolingError> for GateLiveWrapperError {
    /// Keep the shared tooling refusal with its class name.
    fn from(error: CargoMutantsToolingError) -> Self {
        return Self::Tooling(error);
    }
}

impl From<NativeVerificationError> for GateLiveWrapperError {
    /// Keep the verification refusal with its sentence.
    fn from(error: NativeVerificationError) -> Self {
        return Self::Verification(error);
    }
}

impl From<SidecarLockError> for GateLiveWrapperError {
    /// Keep the sidecar refusal with its class name.
    fn from(error: SidecarLockError) -> Self {
        return Self::Sidecar(error);
    }
}

impl From<TestBaseError> for GateLiveWrapperError {
    /// Keep the test base refusal with its class name.
    fn from(error: TestBaseError) -> Self {
        return Self::TestBase(error);
    }
}

impl From<GateClippyToolchainError> for GateLiveWrapperError {
    /// Keep the Clippy lookup refusal with its class name.
    fn from(error: GateClippyToolchainError) -> Self {
        return Self::Clippy(error);
    }
}

impl From<GateProfileError> for GateLiveWrapperError {
    /// Keep the profile refusal with its class name.
    fn from(error: GateProfileError) -> Self {
        return Self::Profile(error);
    }
}

impl From<GateLiveBuildError> for GateLiveWrapperError {
    /// Keep the live build refusal with its class name.
    fn from(error: GateLiveBuildError) -> Self {
        return Self::Build(error);
    }
}

impl From<SourceSnapshotError> for GateLiveWrapperError {
    /// Keep the snapshot refusal with its class name.
    fn from(error: SourceSnapshotError) -> Self {
        return Self::Snapshot(error);
    }
}

impl From<GateManifestError> for GateLiveWrapperError {
    /// Keep the manifest write refusal with its class name.
    fn from(error: GateManifestError) -> Self {
        return Self::Manifest(error);
    }
}

impl From<std::io::Error> for GateLiveWrapperError {
    /// Wrap a local filesystem failure as an `Error` sentence.
    fn from(error: std::io::Error) -> Self {
        return Self::io(error.to_string());
    }
}
