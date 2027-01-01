//! The two calls that reach the system's trash,
//! as a trait,
//! so a test can play them.

/// Import the borrowed path type.
/// What:
///     `Path` is a read-only view of a file path;
///     its sibling `PathBuf` owns one.
/// Why:
///     Both calls only read the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` owns its bytes;
///     its sibling `Path` only borrows them.
/// Why:
///     The way back reports where the restored file lies,
///     and the caller keeps that path after the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// Imports the file actions and their error type.
use crate::ui_files::{
    FileActionError,
    move_to_trash,
    restore_from_trash,
};

/// What:
///     `trait Trash` names the two calls that reach the system's trash;
///     `Send + Sync` says a value of it may be used from another thread.
/// Why:
///     A test plays a trash that answers late or never,
///     and no test touches the person's trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Trash { moveToTrash(path: string): boolean; putBack(path: string): void }
/// ```
pub(crate) trait Trash: Send + Sync {
    /// Move the file;
    /// `true` says Undo can be offered.
    fn move_to_trash(
        &self,
        path: &Path,
    ) -> Result<bool, FileActionError>;

    /// Put the file this player last moved from `path` back,
    /// and answer the path where it lies now.
    fn put_back(
        &self,
        path: &Path,
    ) -> Result<PathBuf, FileActionError>;
}

/// What:
///     `struct SystemTrash` holds nothing;
///     it is the production `Trash`.
/// Why:
///     It forwards to the two functions of `ui_files`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const systemTrash: Trash = { moveToTrash, putBack: restoreFromTrash };
/// ```
pub(super) struct SystemTrash;

/// The system's trash.
impl Trash for SystemTrash {
    /// Move the file to the system's trash.
    fn move_to_trash(
        &self,
        path: &Path,
    ) -> Result<bool, FileActionError> {
        return move_to_trash(path);
    }

    /// Put the file back from the system's trash.
    fn put_back(
        &self,
        path: &Path,
    ) -> Result<PathBuf, FileActionError> {
        return restore_from_trash(path);
    }
}
