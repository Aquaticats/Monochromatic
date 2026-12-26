//! What the player makes of a drive's answer.
//! The questions themselves,
//! and what their failures say,
//! are asked through `monochromatic-drive-answer`
//! (`package/drive-answer/core-rust`);
//! here are the parts in the player's own terms:
//! the refusal to open a track,
//! and what a walk of a library could not read.

/// Imports the set type of the standard library.
/// What:
///     `HashSet` holds each value once and says at once whether it holds one.
///     Its sibling `BTreeSet` keeps an order too,
///     which nothing here needs.
/// Why:
///     The denied paths are asked once for every silent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::HashSet;

/// Imports the kinds of a failed question to the file system.
/// What:
///     `ErrorKind` is the list of what a failure can be about.
/// Why:
///     A refusal is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a failed `fs` call throws an error whose `code` is 'EACCES' and so on.
/// ```
use std::io::ErrorKind;

/// Imports the standard library's borrowed and owned file path types.
/// What:
///     `Path` is a borrowed view of a file path;
///     its sibling `PathBuf` is the owned one.
/// Why:
///     The walk's paths are only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Puts back into a walk's result every listed track that the walk could not ask about,
/// and keeps the result in the order the player's walk gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keepWhatGaveNoAnswer = (root, listed, found, unanswered) =>
///   drive.keepWhatGaveNoAnswer(root, listed, found, unanswered, sortInWalkOrder);
/// ```
pub(crate) fn keep_what_gave_no_answer(
    root: &Path,
    listed: &[PathBuf],
    found: &mut Vec<PathBuf>,
    unanswered: &[PathBuf],
) {
    // The last argument is a function passed by name, not called here.
    monochromatic_drive_answer::keep_what_gave_no_answer(
        root,
        listed,
        found,
        unanswered,
        crate::walk_order::sort_in_walk_order,
    );
}

/// Whether opening a track failed because the system refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDenial = (error: PlayerError) => ['EACCES', 'EPERM'].includes(error.cause?.code);
/// ```
pub(crate) fn is_denial(error: &crate::error::PlayerError) -> bool {
    // What:     `matches!` with the pattern `PlayerError::Io(cause) if ...` is true for a file-system failure of that kind.
    // Why:      A file that cannot be decoded is another matter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error instanceof IoError && error.kind === 'PermissionDenied';
    // ```
    return matches!(error, crate::error::PlayerError::Io(cause) if cause.kind() == ErrorKind::PermissionDenied);
}

/// What a walk could not read,
/// put in the controller's terms on the thread that walked,
/// so the controller walks no list of paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Gaps = { endedWithoutError: boolean; unread: Uint8Array[]; openedFolderDenied: boolean };
/// ```
#[derive(Debug, Default)]
pub(crate) struct Gaps {
    /// Whether everything that could not be read was denied,
    /// none silent,
    /// so that the rest of the walk is whole.
    pub(crate) ended_without_error: bool,
    /// The denied paths as the facts of a library name them:
    /// relative to the opened folder,
    /// which is the empty name itself.
    pub(crate) unread: Vec<Vec<u8>>,
    /// Whether the opened folder itself is denied.
    pub(crate) opened_folder_denied: bool,
}

/// How the gaps are made.
impl Gaps {
    /// Sorts out what one walk of `opened` could not read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const gapsOf = (opened: string, unanswered: string[], denied: string[]): Gaps => ...
    /// ```
    pub(crate) fn of(
        opened: &Path,
        unanswered: &[PathBuf],
        denied: &[PathBuf],
    ) -> Gaps {
        // `.iter().map(PathBuf::as_path).collect()` gathers borrowed views of the denied paths into a set.
        let refused: HashSet<&Path> = denied.iter().map(PathBuf::as_path).collect();
        let mut ended_without_error: bool = true;
        for path in unanswered {
            // One path that is silent and not denied is enough to say no.
            if !refused.contains(path.as_path()) {
                ended_without_error = false;
                break;
            }
        }
        let mut unread: Vec<Vec<u8>> = Vec::with_capacity(denied.len());
        for path in denied {
            // `if let Some(...)` runs only when the path does lie below the opened folder.
            if let Some(relative) =
                crate::music_folder_library_service::path_below_root(opened, path)
            {
                unread.push(relative);
            }
        }
        return Gaps {
            ended_without_error,
            unread,
            opened_folder_denied: refused.contains(opened),
        };
    }
}

/// The same from the controller's side.
#[cfg(test)]
#[path = "drive_answer_controller_tests.rs"]
mod controller_tests;
/// The tests of what the player's own walk and planner make of an answer,
/// against real folders and the in-memory drive.
#[cfg(test)]
#[path = "drive_answer_tests.rs"]
pub(crate) mod tests;
