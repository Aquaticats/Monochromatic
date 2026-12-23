//! Typed refusals of the gate live test image build path.
//!
//! What:
//!  Unifies the snapshot,
//!  Cargo,
//!  Podman command,
//!  image listing and local file refusals into one error with the captured TypeScript class name and sentence.
//! Why:
//!  The recorded corpus compares error names and messages across every failure branch,
//!  and the assembled path must report which step refused without losing the branch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw new NativeVerificationError(message);
//! ```

/// Import the formatting module for the refusal's display text.
///
/// What:
///     `fmt` provides the `Display` trait's write helpers and the `Formatter` a `fmt` method writes into;
///     its sibling `ToString` comes from `Display` for free.
/// Why:
///     the refusal prints through `Display` so `write!` and tests can format it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
use std::fmt;

/// Import the base image command refusal type.
///
/// What:
///     `BaseImageCommandError` keeps a start failure,
///     a nonzero status and a deadline stop apart
///     for every bounded Podman command;
///     its sibling `SourceSnapshotError` below covers the snapshot steps.
/// Why:
///     a failed Podman step of the live build is this refusal,
///     wrapped and kept whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BaseImageCommandError } from './base-image-command-error.ts';
/// ```
use crate::base_image_command_error::BaseImageCommandError;
/// Import the source snapshot refusal type.
///
/// What:
///     `SourceSnapshotError` carries snapshot copy,
///     dependency stand-in and vendoring refusals;
///     its sibling `BaseImageCommandError` above covers the Podman commands.
/// Why:
///     a failed snapshot,
///     stand-in or vendor step of the live build is this refusal,
///     wrapped and kept whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SourceSnapshotError } from './source-snapshot-error.ts';
/// ```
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

/// What:
///  `impl GateLiveBuildIoStep` writes the step's sentence:
///  `create the build context`,
///  `read the repository settings file` or `write the Containerfile`.
/// Why:
///  the typed refusal record and the diagnostic name the failing local step in that wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// step; // 'create the build context' | ...
/// ```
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
    /// A source snapshot,
    /// dependency stand-in or vendoring failure.
    SourceSnapshot(
        /// The wrapped snapshot refusal,
        /// keeping its own class name and sentence.
        SourceSnapshotError,
    ),
    /// A bounded Podman build,
    /// inspect,
    /// listing or removal command failure.
    PodmanCommand(
        /// The wrapped Podman command refusal,
        /// keeping its own class name and sentence.
        BaseImageCommandError,
    ),
    /// A local filesystem step refused with its operating-system message.
    Io {
        /// Which local step refused.
        step: GateLiveBuildIoStep,
        /// Operating-system message text.
        message: String,
    },
}

/// What:
///  `impl GateLiveBuildError` names,
///  prints and builds the live build refusals:
///  `io` makes one for a local step,
///  `name` and `message` give the class name and sentence,
///  and `io_step` names the failed local step when the refusal is an operating-system failure.
/// Why:
///  the recorded corpus compares the error name and sentence for every failure branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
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

/// What:
///  `impl Display for GateLiveBuildError` writes the refusal sentence without a type prefix.
/// Why:
///  `message` and the recorded corpus read the same sentence through `to_string`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for GateLiveBuildError {
    /// Write the refusal sentence without a type prefix.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// What:
///  `impl Error for GateLiveBuildError` makes the refusal a standard Rust error so `?` accepts it.
/// Why:
///  the live build functions answer `Result<_, GateLiveBuildError>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for GateLiveBuildError {}

/// What:
///  `impl From<SourceSnapshotError>` wraps a snapshot refusal unchanged as the `SourceSnapshot` branch.
/// Why:
///  the live build's snapshot steps use `?`,
///  so their error lifts into this one without rewriting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
impl From<SourceSnapshotError> for GateLiveBuildError {
    /// Wrap a source snapshot refusal unchanged.
    fn from(error: SourceSnapshotError) -> Self {
        return Self::SourceSnapshot(error);
    }
}

/// What:
///  `impl From<BaseImageCommandError>` wraps a bounded Podman command refusal unchanged as the `PodmanCommand` branch.
/// Why:
///  every Podman command of the live build uses `?`,
///  so its refusal lifts into this one without rewriting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
impl From<BaseImageCommandError> for GateLiveBuildError {
    /// Wrap a bounded Podman command refusal unchanged.
    fn from(error: BaseImageCommandError) -> Self {
        return Self::PodmanCommand(error);
    }
}
