//! What:
//!     The worktree root holding the toolchain lock,
//!     found from the answers the caller probed at each ancestor folder.
//! Why:
//!     A repository with `chromapm.lock.json` gets the pinned toolchain,
//!     and without one there is nothing to prepare.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-work-needs.ts: lockRootOf and lockRootFrom
//! ```

/// What:
///     Bring in the path joiner for the lock file name.
///     Its sibling would be a string join with `/`,
///     which would not be the machine's separator.
/// Why:
///     The probe path of each ancestor must be built the same way the caller builds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use super::what_the_disk_answered::joined_path;

/// What:
///     Bring in the handed-in disk answers.
///     Its sibling would be direct filesystem calls,
///     which this folder must not make.
/// Why:
///     Whether an ancestor holds the lock is answered from what the caller probed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access } from 'node:fs/promises';
/// ```
use super::what_the_disk_answered::WhatTheDiskAnswered;

/// What:
///     The lock file that marks a repository this preparation serves.
///     The sibling would be a lock behind a provider's folder;
///     the lock belongs to the repository.
/// Why:
///     The caller probes each ancestor for this file name,
///     and this folder builds the same names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_LOCK_FILE_NAME = 'chromapm.lock.json';
/// ```
pub const TOOLCHAIN_LOCK_FILE_NAME: &str = "chromapm.lock.json";

/// What:
///     The root folder and every ancestor above it,
///     nearest first.
///     Its sibling would be a recursive walk,
///     which could not be bounded here;
///     a loop over the parent folders ends at the filesystem root.
/// Why:
///     The lock search checks each of these folders and the caller probes each one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // folders from resolve(root) up to '/'
/// ```
pub(crate) fn folders_at_and_above(root: &str) -> Vec<String> {
    let mut folders: Vec<String> = Vec::new();
    let mut current = String::from(root);
    loop {
        folders.push(current.clone());
        // What: the folder above, or nothing at the filesystem root.
        // Why: the walk stops when no parent folder is left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parent = dirname(current); if (parent === current) break;
        // ```
        let parent = match std::path::Path::new(current.as_str()).parent() {
            None => {
                return folders;
            }
            Some(found) => found.to_string_lossy().into_owned(),
        };
        if parent == current {
            return folders;
        }
        current = parent;
    }
}

/// What:
///     The nearest ancestor folder holding the toolchain lock,
///     or nothing when no ancestor does.
///     The caller reads the lock file at each ancestor folder and hands its answers in `answers`,
///     so the search itself touches no file.
/// Why:
///     The needs are read against the lock root and printed only when there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await lockRootOf({ root: '/work/package/a/b' });
/// ```
pub fn lock_root_of(
    root: &str,
    answers: &WhatTheDiskAnswered,
) -> Option<String> {
    for folder in folders_at_and_above(root) {
        let lock_file = joined_path(&[folder.as_str(), TOOLCHAIN_LOCK_FILE_NAME]);
        if answers.exists(lock_file.as_str()) {
            return Some(folder);
        }
    }
    return None;
}
