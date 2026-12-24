//! The trash of Linux (freedesktop.org) and of Windows (the Recycle Bin),
//! through the `trash` crate.

/// Import the borrowed path type.
/// What:
///     `Path` is a read-only path;
/// its sibling `PathBuf` owns one.
/// Why:
///     The functions only look at the paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::Path;

/// Import why a move failed.
/// What:
/// declared in `lib.rs`.
/// Why:
/// `move_to_trash` answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MoveFailure } from './lib';
/// ```
use crate::MoveFailure;
/// Import why putting back failed.
/// What:
/// declared in `lib.rs`.
/// Why:
/// `put_back` answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PutBackFailure } from './lib';
/// ```
use crate::PutBackFailure;
/// Import this crate's record of a trashed file.
/// What:
/// `crate::` is this package;
/// `Trashed` is declared in `lib.rs`.
/// Why:
/// both functions speak of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Trashed } from './lib';
/// ```
use crate::Trashed;
/// Import the path comparison.
/// What:
/// `comparable_path.rs`,
/// this package's own file.
/// Why:
/// the trash records a folder as the system resolved it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sameOriginalPath } from './comparable_path';
/// ```
use crate::comparable_path::same_original_path;
/// Import the way back from the trash inside a Flatpak.
/// What:
/// `flatpak_put_back.rs`,
/// this package's own file.
/// Why:
/// `put_back` uses it for a file that went through the portal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as flatpakPutBack from './flatpak_put_back';
/// ```
#[cfg(target_os = "linux")]
use crate::flatpak_put_back;
/// Import the move through the desktop's trash portal.
/// What:
/// `flatpak_trash.rs`,
/// this package's own file.
/// Why:
/// inside a Flatpak it does the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as flatpakTrash from './flatpak_trash';
/// ```
#[cfg(target_os = "linux")]
use crate::flatpak_trash;

/// What:
///     `fn is_in_a_trash_folder(path: &Path) -> bool` says whether a name in the path starts like a trash folder.
/// Why:
///     A refusal there means the drive has no trash that can be used,
///     not that the file's folder is forbidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isInATrashFolder = (path: string): boolean => path.split(sep).some((name) => name.startsWith('.Trash'));
/// ```
#[cfg(all(unix, not(target_os = "ios"), not(target_os = "android")))]
fn is_in_a_trash_folder(path: &Path) -> bool {
    // `components()` hands out the names one by one.
    for name in path.components() {
        if name.as_os_str().to_string_lossy().starts_with(".Trash") {
            return true;
        }
    }
    return false;
}

/// What:
///     `fn move_failure(path, error) -> MoveFailure` names why the crate refused.
///     `&trash::Error` borrows its error.
/// Why:
///     The caller words each case itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveFailure(path: string, error: TrashError): MoveFailure
/// ```
pub(crate) fn move_failure(
    path: &Path,
    error: &trash::Error,
) -> MoveFailure {
    // `symlink_metadata` looks at the path itself; `Err(..) if ..` takes the failure only when it is "not found".
    match std::fs::symlink_metadata(path) {
        Err(problem) if problem.kind() == std::io::ErrorKind::NotFound => return MoveFailure::Gone,
        _ => {}
    }
    // What:     `match` on the error's cases; `FileSystem { path, source }` takes its two fields out. Only the
    //           freedesktop build of the crate has that case, hence the `cfg`.
    // Why:      A permission refusal is told apart by the folder it happened in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.code === 'EACCES' || error.code === 'EROFS') return isInATrashFolder(error.path) ? 'no-trash' : 'not-allowed';
    // ```
    #[cfg(all(unix, not(target_os = "ios"), not(target_os = "android")))]
    if let trash::Error::FileSystem {
        path: at,
        source: problem,
    } = error
    {
        let refused = matches!(
            problem.kind(),
            std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::ReadOnlyFilesystem
        );
        if refused && is_in_a_trash_folder(at) {
            return MoveFailure::NoTrash;
        }
        if refused {
            return MoveFailure::NotAllowed;
        }
    }
    // `to_string` turns the error into owned text for the log.
    return MoveFailure::Other(error.to_string());
}

/// Moves `path` to the trash.
pub(crate) fn move_to_trash(path: &Path) -> Result<Trashed, MoveFailure> {
    // What:     `#[cfg(..)]` compiles the block on Linux only.
    // Why:      Inside a Flatpak the crate would fill a trash no file manager shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === 'linux' && inAFlatpak()) return moveThroughThePortal(path);
    // ```
    #[cfg(target_os = "linux")]
    if flatpak_trash::in_a_flatpak() {
        // `as_deref` lends the folder inside "some or none". `None`: the session bus.
        return flatpak_trash::move_to_trash(path, None, flatpak_trash::persons_trash().as_deref());
    }
    // `if let Err(error) = ..` takes only the failed case.
    if let Err(error) = trash::delete(path) {
        return Err(move_failure(path, &error));
    }
    // `Ok(..)` is the worked case; `to_path_buf` copies the borrowed path into an owned one.
    return Ok(Trashed {
        original: path.to_path_buf(),
        // There is a way back, through the trash's own list.
        #[cfg(target_os = "linux")]
        place: Some(None),
        // `Some(())`: the same where a place has no content at all.
        #[cfg(not(target_os = "linux"))]
        place: Some(()),
    });
}

/// What:
///     `fn put_back_failure(error) -> PutBackFailure` names why the restore failed.
/// Why:
///     "Another file has the name" is the case a person can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putBackFailure(error: TrashError): PutBackFailure
/// ```
pub(crate) fn put_back_failure(error: &trash::Error) -> PutBackFailure {
    // `RestoreCollision { .. }` matches the case whatever its fields hold. The crate answers it instead of replacing.
    return match error {
        trash::Error::RestoreCollision {
            ..
        } => PutBackFailure::NameTaken,
        _ => PutBackFailure::Other(error.to_string()),
    };
}

/// Logs why the crate could not restore and names the failure.
fn restore_failure(error: trash::Error) -> PutBackFailure {
    tracing::warn!(%error, "the trash could not restore the file");
    return put_back_failure(&error);
}

/// Puts back the newest item of the trash that came from the old path.
pub(crate) fn put_back(trashed: &Trashed) -> Result<(), PutBackFailure> {
    // `Some(Some(..))`: the file went through the portal, and this is its entry. `&` only lends it.
    #[cfg(target_os = "linux")]
    if let Some(Some(entry)) = &trashed.place {
        return flatpak_put_back::put_back(entry, &trashed.original);
    }
    // `match` takes the list out of the worked case, or logs and answers the failure.
    let items = match trash::os_limited::list() {
        Ok(items) => items,
        Err(error) => {
            tracing::warn!(%error, "the trash could not be listed");
            return Err(PutBackFailure::TrashUnreadable);
        }
    };
    // What:     `Option<trash::TrashItem>` is "one item or none"; `mut` lets the loop replace it.
    // Why:      A path can be in the trash several times; the last one in is the one meant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let newest: TrashItem | undefined;
    // ```
    let mut newest: Option<trash::TrashItem> = None;
    for item in items {
        // `&` lends the item's old path to the comparison.
        if !same_original_path(&item.original_path(), &trashed.original) {
            continue;
        }
        // `matches!` asks whether the slot already holds a later one.
        let keeps_newest = matches!(&newest, Some(best) if best.time_deleted > item.time_deleted);
        if !keeps_newest {
            newest = Some(item);
        }
    }
    let Some(chosen) = newest else {
        return Err(PutBackFailure::NotInTrash);
    };
    // `[chosen]` is a list of one; `map_err` hands a failure to `restore_failure` and keeps a success.
    return trash::os_limited::restore_all([chosen]).map_err(restore_failure);
}

/// Tests of the failure kinds,
/// in `other_systems_tests.rs`;
/// none of them touches a trash.
#[cfg(test)]
#[path = "other_systems_tests.rs"]
mod tests;
