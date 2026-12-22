//! What:
//!  The typed refusals of the shared crate-split source readers.
//! Why:
//!  A file read,
//!  a JSON parse and a decided row file that holds no object keep
//!  the TypeScript error class name while carrying the path or I/O kind a
//!  Rust caller can branch on.
//!  The shared group-record refusal conversion lets callers that already name
//!  `GroupRecordReadError` keep one error channel.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // throw new Error(...) or JSON.parse(...)
//! ```

/// Import the existing group-record refusal type for conversion.
use crate::source_groups_group_record::GroupRecordReadError;
/// Import formatting for the error's display text.
use std::fmt;
/// Import the standard I/O error kind so callers can branch on ENOENT,
/// ENOTDIR and EISDIR without parsing a sentence.
use std::io;
/// Import `Path` and `PathBuf` for the failing file's path.
/// `Path` is my sibling for a borrowed path view,
/// and `PathBuf` owns the path
/// kept in the error when the caller drops its temporary.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One failure of reading a file,
///  listing a folder,
///  parsing JSON or reading a
///  decided row file that is not an object or array.
/// Why:
///  The source readers report an operating system error,
///  a parser error or the
///  exact TypeScript sentence for a decided row file that holds no object;
///  a typed enum keeps those cases apart while `name` and `message` reproduce
///  what the TypeScript caller observes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SplitPlacementInputsError =
///   | { kind: 'read'; path: string; error: NodeJS.ErrnoException }
///   | { kind: 'parse'; path: string; message: string }
///   | { kind: 'not-object'; relative: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitPlacementInputsError {
    /// What:
    ///  A read or directory listing failed.
    /// Why:
    ///  The caller needs the failing path and the I/O kind to decide whether a
    ///  missing tree is absence or a real tool failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'read', path, error: { code, message } }
    /// ```
    Read {
        /// The path whose read or listing failed.
        path: PathBuf,
        /// The standard I/O error kind,
        /// the sibling of the other I/O kinds such as PermissionDenied.
        kind: io::ErrorKind,
        /// The operating system's reason text for the message.
        reason: String,
    },
    /// What:
    ///  A JSON document did not parse.
    /// Why:
    ///  The TypeScript decoder throws `SyntaxError`;
    ///  the path and parser message are kept for callers that report detail.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'parse', path, message: SyntaxError.message }
    /// ```
    Parse {
        /// The file whose JSON text failed to parse.
        path: PathBuf,
        /// The parser's reason text.
        reason: String,
    },
    /// What:
    ///  A decided row file parsed to a value that is no object or array.
    /// Why:
    ///  The TypeScript reader throws the exact sentence naming the relative
    ///  file path,
    ///  which the caller prints and fixtures compare byte for byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'not-object', relative: 'package/git-policy/cli/layout-placement/decided/native.json' }
    /// ```
    NotObject {
        /// The relative path of the file that holds no object.
        relative: String,
    },
}

impl SplitPlacementInputsError {
    /// What:
    ///  Build the refusal for a failed file read or directory listing.
    /// Why:
    ///  Captures the path and I/O kind once so every reader maps its raw
    ///  operating system error the same way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readError(path: string, error: NodeJS.ErrnoException) {
    ///   return { name: error.name, message: error.message, code: error.code, path };
    /// }
    /// ```
    pub fn read(
        path: &Path,
        error: &io::Error,
    ) -> Self {
        return Self::Read {
            path: path.to_path_buf(),
            kind: error.kind(),
            reason: error.to_string(),
        };
    }

    /// What:
    ///  Build the refusal for JSON text that failed to parse.
    /// Why:
    ///  The TypeScript reader lets `JSON.parse` throw a `SyntaxError`;
    ///  the path and reason remain available to Rust callers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parseError(path: string, error: SyntaxError) {
    ///   return { name: error.name, message: error.message, path };
    /// }
    /// ```
    pub fn parse(
        path: &Path,
        reason: impl Into<String>,
    ) -> Self {
        return Self::Parse {
            path: path.to_path_buf(),
            reason: reason.into(),
        };
    }

    /// What:
    ///  Build the refusal for a decided row file that holds no object.
    /// Why:
    ///  The TypeScript message is a fixed sentence around the relative path,
    ///  so callers can print the exact text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function notObjectError(relative: string): Error {
    ///   return new Error(`${relative} holds no object`);
    /// }
    /// ```
    pub fn not_object(relative: impl Into<String>) -> Self {
        return Self::NotObject {
            relative: relative.into(),
        };
    }

    /// What:
    ///  The TypeScript error class name this refusal stands for.
    /// Why:
    ///  Captured outcomes compare the class name,
    ///  and a JSON parse failure is
    ///  the one variant named `SyntaxError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name === 'SyntaxError' ? 'SyntaxError' : 'Error'
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            Self::Parse {
                ..
            } => "SyntaxError",
            Self::Read {
                ..
            }
            | Self::NotObject {
                ..
            } => "Error",
        };
    }

    /// What:
    ///  The sentence a TypeScript reader would show for this refusal.
    /// Why:
    ///  The decided row sentence is exact,
    ///  while an I/O or parse reason is
    ///  kept from the Rust call for diagnostics.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> String {
        return match self {
            Self::Read {
                path,
                reason,
                ..
            } => format!("{}: {reason}", path.display()),
            Self::Parse {
                reason,
                ..
            } => reason.clone(),
            Self::NotObject {
                relative,
            } => format!("{relative} holds no object"),
        };
    }

    /// What:
    ///  The Node error code for a failed file operation,
    ///  when it has one.
    /// Why:
    ///  The corpus records the stable Node code beside the normalized
    ///  operating system sentence,
    ///  and Rust tests compare the same kind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code // 'ENOENT' | 'ENOTDIR' | 'EISDIR' | 'EACCES'
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        let kind: io::ErrorKind = match self {
            Self::Read {
                kind,
                ..
            } => *kind,
            Self::Parse {
                ..
            }
            | Self::NotObject {
                ..
            } => return None,
        };
        return match kind {
            io::ErrorKind::NotFound => Some("ENOENT"),
            io::ErrorKind::NotADirectory => Some("ENOTDIR"),
            io::ErrorKind::IsADirectory => Some("EISDIR"),
            io::ErrorKind::PermissionDenied => Some("EACCES"),
            _ => None,
        };
    }

    /// What:
    ///  The path of a failed read or parse,
    ///  and None for a decided row shape
    ///  refusal whose message already carries the relative path.
    /// Why:
    ///  Callers report or compare the failing file without parsing a sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.path
    /// ```
    pub fn path(&self) -> Option<&Path> {
        return match self {
            Self::Read {
                path,
                ..
            }
            | Self::Parse {
                path,
                ..
            } => Some(path.as_path()),
            Self::NotObject {
                ..
            } => None,
        };
    }

    /// What:
    ///  The I/O kind when a file read or directory listing failed.
    /// Why:
    ///  A caller can treat missing paths separately from permission or
    ///  directory errors without inspecting `Display` text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code === 'ENOENT' || error.code === 'ENOTDIR' || ...
    /// ```
    pub fn io_kind(&self) -> Option<io::ErrorKind> {
        return match self {
            Self::Read {
                kind,
                ..
            } => Some(*kind),
            Self::Parse {
                ..
            }
            | Self::NotObject {
                ..
            } => None,
        };
    }

    /// What:
    ///  Convert this refusal into the existing group-record read refusal.
    /// Why:
    ///  The group-record readers already return `GroupRecordReadError`,
    ///  so a caller can route a source read failure through that shared channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// catch (error) { throw error; }
    /// ```
    pub fn to_group_record_read_error(&self) -> GroupRecordReadError {
        return GroupRecordReadError::failed(self.name(), self.message());
    }
}

/// What:
///  Render the refusal as its message sentence.
/// Why:
///  `Display` gives callers the same text as `message` without allocating a
///  second helper name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${this.message()}`
/// ```
impl fmt::Display for SplitPlacementInputsError {
    /// What:
    ///  Write the refusal sentence.
    /// Why:
    ///  Makes the typed error print through `{}` in logs and test messages.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write_str(this.message())
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let message: String = self.message();
        return formatter.write_str(message.as_str());
    }
}

/// What:
///  Mark the refusal as a standard error.
/// Why:
///  Callers can propagate it with `?` into existing boxed error paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SplitPlacementInputsError extends Error {}
/// ```
impl std::error::Error for SplitPlacementInputsError {}

/// What:
///  Conversion into the shared group-record refusal.
/// Why:
///  `?` in a group-record caller accepts this error through one `From` rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
impl From<SplitPlacementInputsError> for GroupRecordReadError {
    /// What:
    ///  Build the equivalent group-record failure.
    /// Why:
    ///  Keeps the error's class name and message while fitting the callers
    ///  already typed with `GroupRecordReadError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: SplitPlacementInputsError) -> Self {
        return error.to_group_record_read_error();
    }
}
