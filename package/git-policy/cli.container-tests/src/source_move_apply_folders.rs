//! What:
//!  Folder creation planning and path presence checks on a disposable tree.
//! Why:
//!  The move records every folder it creates so a stop can remove it again,
//!  and it checks whether a path already holds something before writing there.
//!  Captured from `native-source-folder-move-applying-a-move-the-folders-a-write-needs.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { foldersToMake, isThere, answersWithOneOf } from './native-source-folder-move-applying-a-move-the-folders-a-write-needs.ts';
//! ```

/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the borrowed path type.
use std::path::Path;

/// What:
///  `is_missing_path_error` tells whether the kernel answered that a path is absent.
/// Why:
///  A missing file or a parent that is not a folder is an ordinary absent answer,
///  while any other lookup failure propagates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// code === 'ENOENT' || code === 'ENOTDIR';
/// ```
pub fn is_missing_path_error(error: &std::io::Error) -> bool {
    return matches!(
        error.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    );
}

/// What:
///  `answers_with_one_of` tells whether a caught lookup error carries one of the answer kinds.
///  Its sibling `is_missing_path_error` names only absent answers.
/// Why:
///  A link read answers `EINVAL` for a regular file and `ENOENT` for a missing path,
///  and both mean "the moved path is no link" rather than a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// codes.includes(caught.code);
/// ```
pub fn answers_with_one_of(
    error: &std::io::Error,
    kinds: &[std::io::ErrorKind],
) -> bool {
    return kinds.contains(&error.kind());
}

/// What:
///  `is_there` tells whether a file,
///  folder or link stands at a path.
///  Its sibling `std::fs::symlink_metadata` does not follow a link.
/// Why:
///  The TypeScript `stat` follows links,
///  so a broken link answers absent and a link to a folder answers present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isThere(path: string): Promise<boolean> {
///   try { await stat(path); return true; } catch (e) { if (missing(e)) return false; throw e; }
/// }
/// ```
pub fn is_there(path: &Path) -> Result<bool, SourceMoveApplyError> {
    // What: The metadata lookup result.
    // Why: Success means an entry stands there, and a missing error means none does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await stat(path); return true; } catch ...
    // ```
    match std::fs::metadata(path) {
        Ok(_) => return Ok(true),
        Err(error) => {
            if is_missing_path_error(&error) {
                return Ok(false);
            }
            return Err(SourceMoveApplyError::from_io(error));
        }
    }
}

/// What:
///  `folders_to_make` lists every folder a write creates,
///  shallowest first.
///  Its sibling returning a boolean would hide which folders a stop must remove.
/// Why:
///  Each created folder is recorded before the write so a stop removes exactly them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function foldersToMake({ crateRoot, path }): Promise<string[]>
/// ```
pub fn folders_to_make(
    crate_root: &Path,
    path: &str,
) -> Result<Vec<String>, SourceMoveApplyError> {
    // What: The folder spellings from the path's parent up to the root, deepest first.
    // Why: Walking parents names every folder the write may create.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const above = []; for (let f = dirname(path); f !== '.' && f !== '/'; f = dirname(f)) above.push(f);
    // ```
    let mut above: Vec<String> = Vec::new();
    let mut folder: Option<&Path> = Path::new(path).parent();
    while let Some(current) = folder {
        let text: String = current.to_string_lossy().into_owned();
        if text.is_empty() || text == "." || text == "/" {
            break;
        }
        above.push(text);
        folder = current.parent();
    }
    // What: The shallowest folder first.
    // Why: Creation and stop removal follow parent before child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // above.reverse();
    // ```
    above.reverse();
    // What: The folders that do not stand yet, in that order.
    // Why: Only a folder the write creates is recorded as made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = []; for (const folder of above) if (!await isThere(join(crateRoot, folder))) made.push(folder);
    // ```
    let mut made: Vec<String> = Vec::new();
    for relative in above {
        let found: bool = is_there(crate_root.join(relative.as_str()).as_path())?;
        if !found {
            made.push(relative);
        }
    }
    return Ok(made);
}
