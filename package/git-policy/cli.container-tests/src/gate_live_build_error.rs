//! Typed refusals of the gate live test image build path.
//!
//! What:
//!  Unifies the snapshot, Cargo, Podman command, image listing and local file refusals
//!  into one error with the captured TypeScript class name and sentence.
//! Why:
//!  The recorded corpus compares error names and messages across every failure branch,
//!  and the assembled path must report which step refused without losing the branch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw new NativeVerificationError(message);
//! ```

use std::fmt;

use crate::base_image_command_error::BaseImageCommandError;
use crate::image_retention_refusal::ImageRetentionRefusal;
use crate::source_snapshot_error::SourceSnapshotError;

/// Local filesystem step that refused in the gate live build path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateLiveBuildIoStep {
    /// Creating the disposable build context.
    CreateBuildContext,
    /// Looking up the repository settings file name.
    RepositorySettingsFile,
    /// Writing the generated Containerfile into the build context.
    WriteContainerfile,
}

impl GateLiveBuildIoStep {
    /// Name the local step in its typed refusal record.
    pub fn as_str(&self) -> &'static str {
        return match self {
            Self::CreateBuildContext => "create the build context",
            Self::RepositorySettingsFile => "read the repository settings file",
            Self::WriteContainerfile => "write the Containerfile",
        };
    }
}

/// One refusal from the gate live build path.
#[derive(Debug)]
pub enum GateLiveBuildError {
    /// A source snapshot, dependency stand-in or vendoring failure.
    SourceSnapshot(SourceSnapshotError),
    /// A bounded Podman build, inspect or removal command failure.
    PodmanCommand(BaseImageCommandError),
    /// A failed local image store listing or its deadline stop.
    ImageListing(ImageRetentionRefusal),
    /// A local filesystem step refused with its operating-system message.
    Io {
        /// Which local step refused.
        step: GateLiveBuildIoStep,
        /// Operating-system message text.
        message: String,
    },
}

impl GateLiveBuildError {
    /// Build a local filesystem refusal for one typed step.
    pub fn io(
        step: GateLiveBuildIoStep,
        message: impl Into<String>,
    ) -> Self {
        return Self::Io {
            step,
            message: message.into(),
        };
    }

    /// Answer the captured TypeScript-style error class name.
    pub fn name(&self) -> &str {
        return match self {
            Self::SourceSnapshot(error) => error.name(),
            Self::PodmanCommand(error) => error.name(),
            Self::ImageListing(error) => error.name(),
            Self::Io {
                step: _,
                message: _,
            } => "Error",
        };
    }

    /// Borrow the refusal sentence compared by the recorded corpus.
    pub fn message(&self) -> String {
        return match self {
            Self::SourceSnapshot(error) => error.to_string(),
            Self::PodmanCommand(error) => error.message().to_owned(),
            Self::ImageListing(error) => error.to_string(),
            Self::Io {
                step: _,
                message,
            } => message.clone(),
        };
    }

    /// Name the refusing local step when the refusal is an operating-system failure.
    pub fn io_step(&self) -> Option<GateLiveBuildIoStep> {
        return match self {
            Self::Io {
                step,
                message: _,
            } => Some(*step),
            _ => None,
        };
    }
}

impl fmt::Display for GateLiveBuildError {
    /// Write the refusal sentence without a type prefix.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

impl std::error::Error for GateLiveBuildError {}

impl From<SourceSnapshotError> for GateLiveBuildError {
    /// Wrap a source snapshot refusal unchanged.
    fn from(error: SourceSnapshotError) -> Self {
        return Self::SourceSnapshot(error);
    }
}

impl From<BaseImageCommandError> for GateLiveBuildError {
    /// Wrap a bounded Podman command refusal unchanged.
    fn from(error: BaseImageCommandError) -> Self {
        return Self::PodmanCommand(error);
    }
}

impl From<ImageRetentionRefusal> for GateLiveBuildError {
    /// Wrap an image listing refusal unchanged.
    fn from(error: ImageRetentionRefusal) -> Self {
        return Self::ImageListing(error);
    }
}
