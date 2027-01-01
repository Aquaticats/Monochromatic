//! The error codes Kotlin answers with and the I/O error they become.
//!
//! What:
//! the result codes shared with Kotlin's `MUSIC_FOLDER_ERROR_*`,
//! the carried exception type,
//! the failure value kept inside an I/O error,
//! and the conversion from one code to an I/O error kind and message.
//! Why:
//! the folder implementations and the event code read the same codes and failure shape while each file stays within the code-line budget.

/// Import the "value of any type" trait the carried exception hides behind.
use std::any::Any;
/// Import the single-read/write result type.
use std::io;
/// Import the shared short-lived value type the exceptions travel in.
use std::sync::Arc;

/// Error code from Kotlin for a missing opened or cache folder.
pub(crate) const ERROR_MISSING_FOLDER: i32 = 1;
/// Error code from Kotlin for a missing cache file.
pub(crate) const ERROR_MISSING_FILE: i32 = 2;
/// Error code from Kotlin for a provider that offers no file creation.
pub(crate) const ERROR_CREATE_UNSUPPORTED: i32 = 3;
/// Error code from Kotlin for a write the provider refused.
pub(crate) const ERROR_REFUSED_WRITE: i32 = 4;
/// Error code from Kotlin for a full card or exceeded quota.
pub(crate) const ERROR_FULL_CARD: i32 = 5;
/// Error code from Kotlin for a provider that renamed a file.
pub(crate) const ERROR_RENAMED_FILE: i32 = 6;
/// Error code from Kotlin for a rename target that already exists.
pub(crate) const ERROR_ALREADY_EXISTS: i32 = 7;
/// Error code from Kotlin for an unsafe note key.
pub(crate) const ERROR_INVALID_KEY: i32 = 8;

/// The exception object Kotlin caught.
/// `dyn Any` hides its type,
/// so the host tests need no Java to carry one;
/// on Android it is a global reference to a `Throwable`.
pub(crate) type CaughtException = Arc<dyn Any + Send + Sync>;

/// What travels inside an I/O error that came from a Kotlin call,
/// through the shared library and out to the answer.
pub(crate) struct ProviderFailure {
    /// The result code Kotlin returned.
    pub(crate) code: i32,
    /// The exception Kotlin caught,
    /// when the call failed by one.
    pub(crate) exception: Option<CaughtException>,
    /// What happened,
    /// in words.
    message: &'static str,
}

/// An error must be printable;
/// this writes the code and words,
/// never the exception's text,
/// which may hold folder names.
impl std::fmt::Debug for ProviderFailure {
    /// Print for logs.
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(out, "{} (code {})", self.message, self.code);
    }
}

/// The message form of the same.
impl std::fmt::Display for ProviderFailure {
    /// Print for messages.
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return out.write_str(self.message);
    }
}

/// Mark the type as an error so an I/O error can hold it.
impl std::error::Error for ProviderFailure {}

/// Turn one Kotlin error code into an I/O error with a distinct kind a later notice can inspect.
#[cfg(test)]
pub(crate) fn error_from_code(code: i32) -> io::Error {
    return error_with_exception(code, None);
}

/// The same,
/// keeping the exception Kotlin caught.
pub(crate) fn error_with_exception(
    code: i32,
    exception: Option<CaughtException>,
) -> io::Error {
    let (kind, message): (io::ErrorKind, &'static str) = match code {
        ERROR_MISSING_FOLDER | ERROR_MISSING_FILE => (
            io::ErrorKind::NotFound,
            "the music folder or cache file is gone",
        ),
        ERROR_CREATE_UNSUPPORTED => (
            io::ErrorKind::Unsupported,
            "the folder provider offers no file creation",
        ),
        ERROR_REFUSED_WRITE => (
            io::ErrorKind::PermissionDenied,
            "the folder refused the write",
        ),
        ERROR_FULL_CARD => (io::ErrorKind::StorageFull, "the storage card is full"),
        ERROR_RENAMED_FILE => (
            io::ErrorKind::Other,
            "the provider gave the file another name than asked",
        ),
        ERROR_ALREADY_EXISTS => (
            io::ErrorKind::AlreadyExists,
            "the file name is already used",
        ),
        ERROR_INVALID_KEY => (io::ErrorKind::InvalidInput, "the note key is not valid"),
        _ => (io::ErrorKind::Other, "the music folder operation failed"),
    };
    return io::Error::new(
        kind,
        ProviderFailure {
            code,
            exception,
            message,
        },
    );
}
