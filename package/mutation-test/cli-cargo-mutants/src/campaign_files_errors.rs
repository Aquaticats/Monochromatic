//! What:
//!  The typed failures of the local campaign file,
//!  claim and lock lifecycle modules.
//! Why:
//!  Each ported refusal keeps its exact TypeScript `CargoMutantsToolingError` sentence and wraps the
//!  existing record and claim identity failures so callers keep their JavaScript names and Node codes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { CargoMutantsToolingError } from './error.ts';
//! ```

/// Import the shared campaign record failure so its names and codes stay one source.
use crate::campaign_record_error::CampaignRecordError;
/// Import the shared claim identity failure and Node code classifier.
use crate::claim_identity_errors::{
    ClaimIdentityError,
    SystemError,
    io_error_code,
};
/// Import formatting for the exact diagnostic sentences.
use std::fmt;

/// What:
///  `SLOT_CONFLICT_EXIT_STATUS` is the status the TypeScript tests use for a busy legacy lock probe.
/// Why:
///  The lock corpus records this number as the legacy conflict marker;
///  the Rust lock itself reports a typed busy outcome instead of an exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slotConflictExitCode = 200;
/// ```
pub const SLOT_CONFLICT_EXIT_STATUS: i32 = 200;

/// What:
///  `CampaignFilesToolingError` is one refusal with its exact TypeScript sentence.
/// Why:
///  Callers branch on a variant while fixtures compare the rendered message byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new CargoMutantsToolingError(message);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CampaignFilesToolingError {
    /// A test selection filterset is empty or whitespace.
    EmptyFilterset,
    /// A baseline skip command has no `--baseline run`.
    NoBaselineRun,
    /// A campaign evidence path is not an existing directory.
    NotADirectoryToClaim {
        /// Evidence path that cannot be claimed.
        evidence: String,
    },
    /// Another live run holds the campaign claim.
    CampaignOwnedByLiveRun {
        /// Live owner process id.
        pid: u64,
        /// Claim file naming the owner.
        path: String,
    },
    /// An earlier release holds the kernel lock on the evidence directory.
    EarlierReleaseHoldsLock {
        /// Evidence directory whose legacy lock is held.
        evidence: String,
    },
    /// A claim file could not be read for a reason other than being absent.
    ClaimFileUnreadable {
        /// Claim file path.
        path: String,
        /// Rendered cause as JavaScript `String(error)`.
        cause: String,
    },
    /// A file in the claim series is not a record this package wrote.
    NotAClaimFile {
        /// File path that is not a claim.
        path: String,
    },
    /// Claimants kept taking the item faster than this call could look.
    ClaimRoundsExhausted {
        /// Directory whose claim series kept moving.
        directory: String,
    },
    /// A path could not be synced with GNU coreutils `sync --data`.
    CannotSync {
        /// File or directory passed to `sync`.
        path: String,
        /// Rendered cause of the failed sync.
        cause: String,
    },
    /// Opening the path for a legacy lock probe failed.
    LegacyLockOpenFailed {
        /// Path that could not be opened.
        path: String,
        /// Rendered cause.
        cause: String,
    },
    /// Opening or creating a kept legacy lock file failed.
    LegacyLockHoldOpenFailed {
        /// Path that could not be opened or created.
        path: String,
        /// Rendered cause.
        cause: String,
    },
    /// The legacy lock probe syscall failed.
    LegacyLockProbeFailed {
        /// Probe program name.
        program: String,
        /// Probe status marker.
        status: i32,
        /// Rendered stderr detail.
        stderr: String,
    },
    /// Examining the path after holding it failed.
    LegacyLockExamineFailed {
        /// Path that could not be examined.
        path: String,
        /// Rendered cause.
        cause: String,
    },
    /// The path kept naming another lock file while it was acquired.
    LegacyLockReplacedWhileHeld {
        /// Path that kept changing.
        path: String,
    },
    /// A created legacy lock path is not a plain file.
    LegacyLockNotPlainFile {
        /// Path that is not a plain file.
        path: String,
    },
}

/// What:
///  `impl CampaignFilesToolingError` exposes the JavaScript error class name.
/// Why:
///  Fixtures compare the class name separately from the stored sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name;
/// ```
impl CampaignFilesToolingError {
    /// What:
    ///  `name(&self) -> &'static str` returns the JavaScript error class name.
    /// Why:
    ///  Fixtures compare the class name and the plain sentence separately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return "CargoMutantsToolingError";
    }
}

/// What:
///  Renders the stored refusal sentence for display.
/// Why:
///  Every captured rejection compares the exact TypeScript sentence as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for CampaignFilesToolingError {
    /// What:
    ///  Writes the exact TypeScript sentence for one refusal.
    /// Why:
    ///  People read these diagnostics and fixtures compare them verbatim.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new CargoMutantsToolingError(message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            CampaignFilesToolingError::EmptyFilterset => formatter.write_str(
                "A test selection needs a nextest filterset expression, but it is empty.",
            ),
            CampaignFilesToolingError::NoBaselineRun => formatter.write_str(
                "A baseline skip replaces a baseline run, but this campaign command has no --baseline run.",
            ),
            CampaignFilesToolingError::NotADirectoryToClaim {
                evidence,
            } => write!(
                formatter,
                "{evidence} is not a directory, so there is nothing to claim."
            ),
            CampaignFilesToolingError::CampaignOwnedByLiveRun {
                pid,
                path,
            } => write!(
                formatter,
                "Another run of this campaign is alive (process {pid}, claim file {path}); wait for it or stop it, then run this again."
            ),
            CampaignFilesToolingError::EarlierReleaseHoldsLock {
                evidence,
            } => write!(
                formatter,
                "A run of this campaign started by the earlier release of this package is alive (it holds the kernel lock on {evidence}); wait for it or stop it, then run this again."
            ),
            CampaignFilesToolingError::ClaimFileUnreadable {
                path,
                cause,
            } => write!(
                formatter,
                "The claim file {path} cannot be read ({cause}), so it cannot tell whether another command is working here; nothing was changed."
            ),
            CampaignFilesToolingError::NotAClaimFile {
                path,
            } => write!(
                formatter,
                "{path} is not a claim file this command wrote, so it cannot tell whether another command is working here; nothing was changed. Look at the file: if no command of this package is running on this item, remove it and run the command again."
            ),
            CampaignFilesToolingError::ClaimRoundsExhausted {
                directory,
            } => write!(
                formatter,
                "Other commands kept taking the claim in {directory} while this one looked; nothing was changed, run the command again."
            ),
            CampaignFilesToolingError::CannotSync {
                path,
                cause,
            } => write!(
                formatter,
                "Cannot sync {path} with GNU coreutils sync --data: {cause}"
            ),
            CampaignFilesToolingError::LegacyLockOpenFailed {
                path,
                cause,
            } => write!(
                formatter,
                "Cannot open {path} to probe the lock of the earlier release ({cause}); nothing was changed."
            ),
            CampaignFilesToolingError::LegacyLockHoldOpenFailed {
                path,
                cause,
            } => write!(
                formatter,
                "Cannot open or create {path} to keep the lock of the earlier release ({cause}); nothing was changed."
            ),
            CampaignFilesToolingError::LegacyLockProbeFailed {
                program,
                status,
                stderr,
            } => write!(
                formatter,
                "Could not probe the lock of the earlier release with {program} (status {status}): {stderr}"
            ),
            CampaignFilesToolingError::LegacyLockExamineFailed {
                path,
                cause,
            } => write!(
                formatter,
                "Cannot examine {path}, the lock file the earlier release left ({cause})."
            ),
            CampaignFilesToolingError::LegacyLockReplacedWhileHeld {
                path,
            } => write!(
                formatter,
                "{path} keeps being replaced by another lock file while its lock is taken; nothing was changed. Run the command again."
            ),
            CampaignFilesToolingError::LegacyLockNotPlainFile {
                path,
            } => write!(
                formatter,
                "{path} is not a plain file, and no run of the earlier release makes anything else at a slot file, so it cannot hold the slot and nothing was changed. Move it away or remove it, then run the command again."
            ),
        };
    }
}

/// What:
///  `CampaignFilesError` combines the new tooling refusals with the existing record and claim errors.
/// Why:
///  One result type lets every ported operation keep its TypeScript error name,
///  Node code and sentence without converting through strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// CargoMutantsToolingError | Error;
/// ```
#[derive(Debug)]
pub enum CampaignFilesError {
    /// A local campaign lifecycle refusal with an exact sentence.
    Tooling(/** The lifecycle refusal with its exact sentence. */ CampaignFilesToolingError),
    /// A failure from the existing campaign record modules.
    Record(/** The failure from the campaign record modules. */ CampaignRecordError),
    /// A failure from the existing claim identity modules.
    Claim(/** The failure from the claim identity modules. */ ClaimIdentityError),
}

/// What:
///  `impl CampaignFilesError` exposes the JavaScript name,
///  Node code and cause of a failure.
/// Why:
///  Callers classify a failure without parsing its rendered sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.code; error.cause;
/// ```
impl CampaignFilesError {
    /// What:
    ///  `name(&self) -> &'static str` returns the JavaScript error class name.
    /// Why:
    ///  Captured rejection paths compare the name before the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            CampaignFilesError::Tooling(failure) => failure.name(),
            CampaignFilesError::Record(failure) => failure.name(),
            CampaignFilesError::Claim(failure) => failure.name(),
        };
    }

    /// What:
    ///  `code(&self) -> Option<&str>` returns the Node operating-system code when present.
    /// Why:
    ///  Missing directories and files are compared by `ENOENT` while tooling refusals have none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.code;
    /// ```
    pub fn code(&self) -> Option<&str> {
        return match self {
            CampaignFilesError::Tooling(_failure) => None,
            CampaignFilesError::Record(failure) => failure.code(),
            CampaignFilesError::Claim(failure) => {
                let code: &str = failure.code();
                if code.is_empty() { None } else { Some(code) }
            }
        };
    }

    /// What:
    ///  `is_missing(&self) -> bool` reports an absent-path `ENOENT` failure.
    /// Why:
    ///  Claim reads and listing tolerate a vanished entry and reject other failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isMissing(error);
    /// ```
    pub fn is_missing(&self) -> bool {
        return match self {
            CampaignFilesError::Tooling(_failure) => false,
            CampaignFilesError::Record(failure) => failure.is_missing(),
            CampaignFilesError::Claim(failure) => failure.is_missing(),
        };
    }

    /// What:
    ///  `from_io(error: io::Error)` converts a filesystem failure with its Node code.
    /// Why:
    ///  Operations can propagate a filesystem failure with `?` without losing `ENOENT` or `EEXIST`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    pub fn from_io(error: std::io::Error) -> Self {
        return CampaignFilesError::Record(CampaignRecordError::Io(error));
    }

    /// What:
    ///  `node_code(error: &io::Error) -> String` names a Rust failure the way Node does.
    /// Why:
    ///  Spawn failures are rendered in tooling messages with Node's `ENOENT` and `EACCES` codes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code ?? 'EIO';
    /// ```
    pub fn node_code(error: &std::io::Error) -> String {
        let code: &str = io_error_code(error);
        if code.is_empty() {
            return String::from("EIO");
        }
        return code.to_owned();
    }
}

/// What:
///  Renders the nested refusal or operating-system message.
/// Why:
///  Callers print one sentence whatever kind of failure the operation returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return error.message;
/// ```
impl fmt::Display for CampaignFilesError {
    /// What:
    ///  Writes the stored refusal or operating-system message.
    /// Why:
    ///  Callers print one sentence whether the failure is new tooling or an existing record error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.message;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            CampaignFilesError::Tooling(failure) => failure.fmt(formatter),
            CampaignFilesError::Record(failure) => failure.fmt(formatter),
            CampaignFilesError::Claim(failure) => failure.fmt(formatter),
        };
    }
}

/// What:
///  Exposes the nested record or claim failure as the error source.
/// Why:
///  Callers inspect the cause without parsing the printed message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return this.cause;
/// ```
impl std::error::Error for CampaignFilesError {
    /// What:
    ///  Exposes the nested failure as the error source.
    /// Why:
    ///  Callers may inspect the cause without parsing the printed message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.cause;
    /// ```
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        return match self {
            CampaignFilesError::Tooling(_failure) => None,
            CampaignFilesError::Record(failure) => Some(failure),
            CampaignFilesError::Claim(failure) => Some(failure),
        };
    }
}

/// What:
///  Wraps a new tooling refusal in the shared campaign file error.
/// Why:
///  Operations return `Err(CampaignFilesToolingError::..)` through `?` or `.into()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new CargoMutantsToolingError(message);
/// ```
impl From<CampaignFilesToolingError> for CampaignFilesError {
    /// What:
    ///  Wraps a new tooling refusal.
    /// Why:
    ///  Operations return `Err(CampaignFilesToolingError::..)` through `?` or `.into()`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new CargoMutantsToolingError(message);
    /// ```
    fn from(failure: CampaignFilesToolingError) -> Self {
        return CampaignFilesError::Tooling(failure);
    }
}

/// What:
///  Wraps an existing campaign record failure in the shared campaign file error.
/// Why:
///  Identity and attempt record failures keep their exact class name and code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<CampaignRecordError> for CampaignFilesError {
    /// What:
    ///  Wraps an existing campaign record failure.
    /// Why:
    ///  Identity and attempt records keep their exact class name and code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(failure: CampaignRecordError) -> Self {
        return CampaignFilesError::Record(failure);
    }
}

/// What:
///  Wraps an existing claim identity failure in the shared campaign file error.
/// Why:
///  Claim record reads and process liveness keep their exact branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<ClaimIdentityError> for CampaignFilesError {
    /// What:
    ///  Wraps an existing claim identity failure.
    /// Why:
    ///  Claim record reads and process liveness keep their exact branches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(failure: ClaimIdentityError) -> Self {
        return CampaignFilesError::Claim(failure);
    }
}

/// What:
///  Wraps one system failure from the claim identity readers.
/// Why:
///  Directory listings return `SystemError` directly and must keep `ENOENT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<SystemError> for CampaignFilesError {
    /// What:
    ///  Wraps one system failure from the claim identity readers.
    /// Why:
    ///  Directory listings return `SystemError` directly and must keep `ENOENT`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(failure: SystemError) -> Self {
        return CampaignFilesError::Claim(ClaimIdentityError::system(failure));
    }
}

/// What:
///  Wraps a standard filesystem failure in the shared record error.
/// Why:
///  The record error already renders Node class names and codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<std::io::Error> for CampaignFilesError {
    /// What:
    ///  Wraps a standard filesystem failure in the shared record error.
    /// Why:
    ///  The record error already renders Node class names and codes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw error;
    /// ```
    fn from(error: std::io::Error) -> Self {
        return CampaignFilesError::from_io(error);
    }
}
