//! Whether two spellings of a path name the same file,
//! one of which may be gone.

/// Import the borrowed path type.
/// What:
///     `Path` is a read-only path;
/// its sibling `PathBuf` owns one.
/// Why:
///     The paths are only looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` owns its bytes;
/// its sibling `Path` only borrows them.
/// Why:
///     The resolved path is made here and handed out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::PathBuf;

/// What:
/// `comparable_path` is a path with its folder resolved through symlinks and its file name kept.
/// Why:
/// a trashed file no longer exists,
/// so the file itself cannot be resolved,
/// but its folder can.
/// The trash records the folder as the system resolved it,
/// while the player may have opened the library through a symlinked path (the polish review finding PB3:
/// Undo failed with "is not in the trash" for a library opened through a symlink).
/// In TS you'd write (pseudocode):
/// ```ts
/// const comparablePath = (p: string) => join(realpathSync(dirname(p)), basename(p));
/// ```
pub(crate) fn comparable_path(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?;
    let parent = path.parent()?;
    let resolved = match std::fs::canonicalize(parent) {
        Ok(resolved) => resolved,
        Err(error) => {
            tracing::debug!(parent = %parent.display(), %error, "the folder of a trashed path cannot be resolved");
            return None;
        }
    };
    return Some(resolved.join(name));
}

/// What:
/// `same_original_path` tells whether a trash item came from `wanted`,
/// comparing the paths as written first and
/// then with their folders resolved through symlinks.
/// Why:
/// Undo must find the item however the library path was spelled;
/// see `comparable_path`.
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameOriginalPath = (a: string, b: string) => a === b || comparablePath(a) === comparablePath(b);
/// ```
pub(crate) fn same_original_path(
    original: &Path,
    wanted: &Path,
) -> bool {
    if original == wanted {
        return true;
    }
    let (Some(left), Some(right)) = (comparable_path(original), comparable_path(wanted)) else {
        return false;
    };
    return left == right;
}

/// Tests of the comparison,
/// in `comparable_path_tests.rs`.
#[cfg(test)]
#[path = "comparable_path_tests.rs"]
mod tests;
