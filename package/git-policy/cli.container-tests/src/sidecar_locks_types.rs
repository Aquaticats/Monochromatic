//! What:
//!  Shared records and refusal errors of the sidecar lock check.
//! Why:
//!  The lock reader,
//!  traversal and reporting share one typed package record,
//!  one stale-dependency record and one error whose class name matches the TypeScript refusal.
//!  Captured from `package/git-policy/cli/bin/native-sidecar-lock-check-the-lock-reading.ts`
//!  and `package/git-policy/cli/bin/native-sidecar-lock-check.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { LockedPackage, StaleDependency, SidecarLockProblem } from './native-sidecar-lock-check.ts';
//! // import { NativeVerificationError } from './native-verification-process.ts';
//! ```

/// Import the serialization and deserialization traits for typed fixture records.
use serde::{
    Deserialize,
    Serialize,
};
/// Import JSON values for the recorded metadata entry in a refusal message.
use serde_json::Value;
/// Import formatting for the refusal sentences.
use std::fmt;
/// Import filesystem error values carried by the I/O refusal.
use std::io;

/// What:
///  One package a lockfile names at one version.
/// Why:
///  The subject and each sidecar resolution compare these name-and-version pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockedPackage = { readonly name: string; readonly version: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct LockedPackage {
    /// Package name,
    /// which is the crate name Cargo resolved.
    pub name: String,
    /// Version string exactly as Cargo printed it.
    pub version: String,
}

/// What:
///  One package the subject locks that a sidecar does not lock at that version.
/// Why:
///  The report names the expected version and every version the sidecar holds under that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StaleDependency = { readonly name: string; readonly expected: string; readonly found?: readonly string[] };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct StaleDependency {
    /// Package name the subject locks.
    pub name: String,
    /// Version the subject locks and the sidecar must also lock.
    pub expected: String,
    /// Versions the sidecar locks under the name,
    /// absent when it locks none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<Vec<String>>,
}

/// What:
///  What one sidecar's lock disagrees with its subject's lock.
/// Why:
///  A report carries the sidecar directory,
///  Cargo's refusal and the stale package list together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SidecarLockProblem = { readonly sidecar: string; readonly directory: string; readonly refusal: string; readonly stale: readonly StaleDependency[] };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SidecarLockProblem {
    /// Sidecar directory name,
    /// such as `cli.fuzz`.
    pub sidecar: String,
    /// Absolute sidecar directory used to name its repair task.
    pub directory: std::path::PathBuf,
    /// Cargo's refusal sentence,
    /// empty when Cargo read the sidecar lock.
    pub refusal: String,
    /// Packages the subject locks that this sidecar does not lock at that version.
    pub stale: Vec<StaleDependency>,
}

/// What:
///  One directory's Cargo resolution,
///  either packages or Cargo's refusal line.
/// Why:
///  The subject and sidecar readers return a refusal instead of failing so the caller can report it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Resolution = { readonly packages: readonly LockedPackage[]; readonly refusal: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Resolution {
    /// Packages Cargo resolved,
    /// sorted as by `lockedPackages`.
    pub packages: Vec<LockedPackage>,
    /// First Cargo refusal line,
    /// empty when Cargo read the lock.
    pub refusal: String,
}

/// What:
///  Every way the sidecar lock check refuses or reports a failed step.
/// Why:
///  The TypeScript module throws one `NativeVerificationError` class and lets filesystem errors through;
///  this enum keeps each failure branch typed and preserves the class name in `name`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
#[derive(Debug)]
pub enum SidecarLockError {
    /// A filesystem lookup or directory walk failed.
    Io {
        /// The operating system error.
        source: io::Error,
    },
    /// The metadata document was not a JSON object.
    MetadataNotObject,
    /// The metadata document held no package array.
    MetadataNoPackageList,
    /// One package entry was not a JSON object.
    MetadataPackageNotObject,
    /// One package entry lacked string name and version fields.
    MetadataPackageWithoutNameAndVersion {
        /// The rejected JSON entry,
        /// rendered compactly in the message.
        entry: Value,
    },
    /// Cargo tree printed a line that was not a package label.
    InvalidTreeLabel {
        /// The rejected line text.
        line: String,
    },
    /// Cargo metadata output was not JSON.
    InvalidMetadataJson {
        /// The JSON parser's error.
        source: serde_json::Error,
    },
    /// Cargo could not be started or its output could not be read.
    CargoRunFailed {
        /// The step name,
        /// such as `cargo metadata`.
        step: String,
        /// The start or output error.
        source: io::Error,
    },
    /// Cargo refused the subject package's own lock.
    SubjectRefused {
        /// Cargo's first refusal line.
        refusal: String,
    },
}

/// Helpers on the sidecar lock error.
impl SidecarLockError {
    /// What:
    ///  The TypeScript error class name this failure stands for.
    /// Why:
    ///  Captured rejection cases compare the class name as well as the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function nameOf(error: Error): string { return error.name; }
    /// ```
    pub fn name(&self) -> &'static str {
        match self {
            SidecarLockError::Io {
                source: _,
            } => {
                return "Error";
            }
            SidecarLockError::InvalidMetadataJson {
                source: _,
            } => {
                return "SyntaxError";
            }
            SidecarLockError::MetadataNotObject
            | SidecarLockError::MetadataNoPackageList
            | SidecarLockError::MetadataPackageNotObject
            | SidecarLockError::MetadataPackageWithoutNameAndVersion {
                entry: _,
            }
            | SidecarLockError::InvalidTreeLabel {
                line: _,
            }
            | SidecarLockError::CargoRunFailed {
                step: _,
                source: _,
            }
            | SidecarLockError::SubjectRefused {
                refusal: _,
            } => {
                return "NativeVerificationError";
            }
        }
    }
}

/// Render the refusal sentence each branch states.
impl fmt::Display for SidecarLockError {
    /// Render the exact sentence recorded by the TypeScript source and fixtures.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            SidecarLockError::Io {
                source,
            } => {
                return write!(formatter, "{source}");
            }
            SidecarLockError::MetadataNotObject => {
                return write!(formatter, "cargo metadata did not print an object.");
            }
            SidecarLockError::MetadataNoPackageList => {
                return write!(formatter, "cargo metadata printed no package list.");
            }
            SidecarLockError::MetadataPackageNotObject => {
                return write!(
                    formatter,
                    "cargo metadata printed a package that is not an object."
                );
            }
            SidecarLockError::MetadataPackageWithoutNameAndVersion {
                entry,
            } => {
                return write!(
                    formatter,
                    "cargo metadata printed a package without a name and version: {entry}"
                );
            }
            SidecarLockError::InvalidTreeLabel {
                line,
            } => {
                return write!(
                    formatter,
                    "cargo tree printed an invalid package label: {}",
                    Value::from(line.as_str())
                );
            }
            SidecarLockError::InvalidMetadataJson {
                source,
            } => {
                return write!(formatter, "{source}");
            }
            SidecarLockError::CargoRunFailed {
                step,
                source: _,
            } => {
                return write!(
                    formatter,
                    "{step} could not start or its output could not be read."
                );
            }
            SidecarLockError::SubjectRefused {
                refusal,
            } => {
                return write!(
                    formatter,
                    "cargo refused this package's own lock, so no sidecar can be compared with it: {refusal}"
                );
            }
        }
    }
}

/// Expose the underlying parser,
/// Cargo or filesystem error.
impl std::error::Error for SidecarLockError {
    /// Return the wrapped error for the branches that carry one.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SidecarLockError::Io {
                source,
            } => {
                return Some(source);
            }
            SidecarLockError::InvalidMetadataJson {
                source,
            } => {
                return Some(source);
            }
            SidecarLockError::CargoRunFailed {
                step: _,
                source,
            } => {
                return Some(source);
            }
            SidecarLockError::MetadataNotObject
            | SidecarLockError::MetadataNoPackageList
            | SidecarLockError::MetadataPackageNotObject
            | SidecarLockError::MetadataPackageWithoutNameAndVersion {
                entry: _,
            }
            | SidecarLockError::InvalidTreeLabel {
                line: _,
            }
            | SidecarLockError::SubjectRefused {
                refusal: _,
            } => {
                return None;
            }
        }
    }
}

/// Convert a filesystem error into the typed I/O refusal.
impl From<io::Error> for SidecarLockError {
    /// Wrap the error with the class name the TypeScript filesystem error carries.
    fn from(source: io::Error) -> Self {
        return SidecarLockError::Io {
            source,
        };
    }
}
