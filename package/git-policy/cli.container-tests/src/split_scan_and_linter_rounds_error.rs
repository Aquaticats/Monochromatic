//! What:
//!  The typed refusal of the split scan and linter round readings.
//! Why:
//!  Round two reads lifted folders and runs the repository linter;
//!  a refused folder read and a refused command both surface as an error
//!  carrying the name and sentence the TypeScript caller observed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw new Error(message);
//! // throw new NativeVerificationError(message);
//! ```

/// Import the shared command refusal.
use crate::base_image_command_error::BaseImageCommandError;
/// Import the shared folder and file read refusal.
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import formatting for the printable refusal.
use std::fmt;
/// Import the standard I/O error kind for callers that branch on it.
use std::io;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One refusal of the split scan and linter round readings.
/// Why:
///  The TypeScript throws plain `Error` or `NativeVerificationError` values;
///  keeping the two arms apart lets callers read a path or I/O kind while the
///  name and message reproduce the captured refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Error = { name: string; message: string; code?: string; path?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitScanAndLinterRoundsError {
    /// What:
    ///  A file read or folder walk refused the folder reading.
    /// Why:
    ///  The unreadable lifted manifest and the source walk both use the shared
    ///  read refusal with its path and I/O kind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { name: 'Error', code: 'EACCES', path: string, message: string }
    /// ```
    Read(
        /// The refusal naming the path and I/O kind of the failed read.
        SplitPlacementInputsError,
    ),
    /// What:
    ///  The linter command could not start,
    ///  ended at its deadline or ran out of capture room.
    /// Why:
    ///  The shared process supervisor reports those as its typed command error,
    ///  which round two propagates rather than turning into a reading.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new NativeVerificationError(message);
    /// ```
    Command(
        /// The refusal naming the linter command that could not start or finish.
        BaseImageCommandError,
    ),
}

/// The inherent methods that name,
/// print and describe the refusal.
impl SplitScanAndLinterRoundsError {
    /// What:
    ///  The stable TypeScript error class name of this refusal.
    /// Why:
    ///  Captured rejection envelopes compare the class name,
    ///  and the two arms keep their own names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &str {
        match self {
            Self::Read(inner) => return inner.name(),
            Self::Command(inner) => return inner.name(),
        }
    }

    /// What:
    ///  The diagnostic sentence of this refusal.
    /// Why:
    ///  Tests and printed lines compare the sentence without matching private fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> String {
        match self {
            Self::Read(inner) => return inner.message(),
            Self::Command(inner) => return inner.message().to_owned(),
        }
    }

    /// What:
    ///  The Node error code of a failed read,
    ///  when this refusal has one.
    /// Why:
    ///  The corpus records the stable code beside the normalized operating system sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code // 'EACCES' | 'ENOENT' | ...
    /// ```
    pub fn code(&self) -> Option<&str> {
        match self {
            Self::Read(inner) => return inner.code(),
            Self::Command(_inner) => return None,
        }
    }

    /// What:
    ///  The path of a failed read,
    ///  when this refusal names one.
    /// Why:
    ///  Callers report or compare the failing file without parsing a sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.path
    /// ```
    pub fn path(&self) -> Option<&Path> {
        match self {
            Self::Read(inner) => return inner.path(),
            Self::Command(_inner) => return None,
        }
    }

    /// What:
    ///  The owning path of a failed read,
    ///  when this refusal names one.
    /// Why:
    ///  A caller that stores the refusal keeps a path it owns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const path: string = error.path;
    /// ```
    pub fn owned_path(&self) -> Option<PathBuf> {
        // What: `?` returns None when this refusal names no path.
        // Why:  The borrowed path is then copied into an owned one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = this.path; if (found === undefined) return undefined;
        // ```
        let found: &Path = self.path()?;
        return Some(found.to_path_buf());
    }

    /// What:
    ///  The I/O kind of a failed read,
    ///  when this refusal has one.
    /// Why:
    ///  Callers can treat a missing file apart from a permission failure without reading `Display` text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code === 'ENOENT'
    /// ```
    pub fn io_kind(&self) -> Option<io::ErrorKind> {
        match self {
            Self::Read(inner) => return inner.io_kind(),
            Self::Command(_inner) => return None,
        }
    }

    /// What:
    ///  Whether a caller's deadline ended the refused command.
    /// Why:
    ///  The shared command error keeps that flag and round two forwards it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error instanceof CommandStoppedAtItsDeadlineError
    /// ```
    pub fn was_stopped_at_deadline(&self) -> bool {
        match self {
            Self::Read(_inner) => return false,
            Self::Command(inner) => return inner.was_stopped_at_deadline(),
        }
    }
}

/// What:
///  Render the refusal as its message sentence.
/// Why:
///  `Display` gives callers the same text as `message` without a second name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.message}`
/// ```
impl fmt::Display for SplitScanAndLinterRoundsError {
    /// What:
    ///  Write the stored refusal sentence.
    /// Why:
    ///  Makes the typed error print through `{}` in logs and test messages.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write_str(error.message)
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let sentence: String = self.message();
        return formatter.write_str(sentence.as_str());
    }
}

/// What:
///  Mark the refusal as a standard error.
/// Why:
///  Callers can propagate it with `?` into existing error paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Error extends Error {}
/// ```
impl std::error::Error for SplitScanAndLinterRoundsError {}

/// What:
///  Wrap a shared folder read refusal as this round's error.
/// Why:
///  `?` in the folder reader accepts the shared read refusal through one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<SplitPlacementInputsError> for SplitScanAndLinterRoundsError {
    /// What:
    ///  Build the read arm from the shared refusal.
    /// Why:
    ///  Keeps the name,
    ///  message,
    ///  path and code unchanged for callers and fixtures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: SplitPlacementInputsError) -> Self {
        return Self::Read(error);
    }
}

/// What:
///  Wrap a shared command refusal as this round's error.
/// Why:
///  `?` accepts the shared process supervisor error through one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<BaseImageCommandError> for SplitScanAndLinterRoundsError {
    /// What:
    ///  Build the command arm from the shared refusal.
    /// Why:
    ///  Keeps the class name and sentence the TypeScript command runner throws.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: BaseImageCommandError) -> Self {
        return Self::Command(error);
    }
}
