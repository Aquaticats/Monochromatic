//! What:
//!  Whether one path is missing,
//!  a folder or something else,
//!  and the name of the marker that roots a checkout.
//! Why:
//!  The commit line and the check expectations both walk folders upward without asking Git,
//!  and both treat a missing path and a path component that is not a folder as absence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PathKind = 'missing' | 'folder' | 'other';
//! pathKindOf({ path });
//! ```

/// Import the shared refusal type the path readers return.
///
/// What:
///     `NativeGateError` is the sentence a person reads when a path cannot be looked at.
/// Why:
///     the TypeScript path helper throws its gate error for anything that is neither missing nor present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the operating-system answers treated as a missing path.
///
/// What:
///     `is_missing` recognizes `ENOENT` and `is_not_a_directory` recognizes `ENOTDIR`.
/// Why:
///     Node's path helper treats both codes as a path that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMissingPathError = (error) => error.code === 'ENOENT' || error.code === 'ENOTDIR';
/// ```
use crate::scope_accounting_file_error_codes::{
    is_missing,
    is_not_a_directory,
};
/// Import path types for checking one filesystem path.
///
/// What:
///     `Path` is Rust's borrowed filesystem path.
///     Its sibling `PathBuf` owns a path and is the return type of path resolution.
/// Why:
///     the path check only reads one borrowed path's metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stat } from 'node:fs/promises';
/// ```
use std::path::Path;

/// The file or folder a checkout root holds as its marker.
///
/// What:
///     `CHECKOUT_MARKER_NAME` is the borrowed text `.git`.
///     Its sibling `String` would allocate every time a path joins it.
/// Why:
///     the marker search and its refusal sentence name one spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkoutMarkerName = '.git';
/// ```
pub const CHECKOUT_MARKER_NAME: &str = ".git";

/// What one path is,
/// as the marker search and expectation search need it.
///
/// What:
///     `PathKind` has `Missing`,
///     `Folder` and `Other` variants.
///     Its sibling `Result<bool>` would lose the difference between absent and present non-folder.
/// Why:
///     the TypeScript `PathKind` is a three-way answer and a missing marker means absence around a checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathKind = 'missing' | 'folder' | 'other';
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PathKind {
    /// The path is not there,
    /// or a parent component is not a folder.
    Missing,
    /// The path is a folder.
    Folder,
    /// The path is there and is not a folder.
    Other,
}

/// Tell what one path is without failing when it is not there.
///
/// What:
///     reads the path's metadata,
///     answers `Missing` for `ENOENT` and `ENOTDIR`,
///     `Folder` when the target is a directory and `Other` otherwise.
/// Why:
///     the caller separates a missing checkout marker from a present one and reports a path it may not look at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pathKindOf({ path }): Promise<PathKind> {
///   try { return (await stat(path)).isDirectory() ? 'folder' : 'other'; }
///   catch (error) {
///     if (isMissingPathError({ error })) return 'missing';
///     throw new NativeGateError(`the path ${path} could not be looked at, so what it is stays unknown: ${String(error)}`);
///   }
/// }
/// ```
pub fn path_kind_of(path: &Path) -> Result<PathKind, NativeGateError> {
    // What: `std::fs::metadata` follows links like Node's `stat` and answers the target's metadata.
    // Why:  the marker may be a folder or a file and a link is followed by the TypeScript check.
    let found = std::fs::metadata(path);
    let kind: Result<PathKind, NativeGateError> = match found {
        Ok(metadata) => {
            if metadata.is_dir() {
                // What: `PathKind::Folder` names a directory at this path.
                // Why:  the searches treat this as a present marker or task path.
                Ok(PathKind::Folder)
            } else {
                // What: `PathKind::Other` names a present path that is not a directory.
                // Why:  a worktree writes its marker as a file and a task path that is a file is not a folder.
                Ok(PathKind::Other)
            }
        }
        Err(error) => {
            if is_missing(&error) || is_not_a_directory(&error) {
                // What: `PathKind::Missing` names a path Node's `stat` fails to find.
                // Why:  both `ENOENT` and `ENOTDIR` mean the marker or task path is not there.
                Ok(PathKind::Missing)
            } else {
                // What: `Err(NativeGateError::new(...))` returns the refusal sentence the TypeScript throws.
                // Why:  a permission or other host refusal is not absence and stops the search with its path named.
                Err(NativeGateError::new(format!(
                    "the path {} could not be looked at, so what it is stays unknown: {}",
                    path.display(),
                    error
                )))
            }
        }
    };
    return kind;
}
