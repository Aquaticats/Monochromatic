//! What:
//!  The absolute paths inside a repository layout that the wrapper names without starting Git.
//! Why:
//!  `git_path` answers a known path for a worktree that owns its Git directory,
//!  leaves a link or a name whose lookup gave no answer within the ceiling to Git,
//!  and keeps that lookup apart from the location read itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const path = gitPath(layout, name);
//! ```

use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::within;
use std::path::PathBuf;

/// What:
///  The absolute path `git rev-parse --path-format=absolute --git-path <name>` prints for the names this reader knows
///  in a repository whose worktree owns its Git directory.
/// Why:
///   A linked worktree splits names between its own directory and the common one by a table in Git;
///  those answers stay with Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitPath = (layout, name) => layout.gitDir === layout.commonDir && KNOWN.has(name) ? join(layout.gitDir, name) : undefined;
/// ```
pub(crate) fn git_path(
    layout: &RepoLayout,
    name: &str,
) -> Option<PathBuf> {
    const KNOWN: &[&str] = &[
        "index",
        "objects",
        "HEAD",
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "cli-git-transactions",
        "packed-refs",
        "config",
    ];
    if layout.git_dir != layout.common_dir || !KNOWN.contains(&name) {
        return None;
    }
    let path: PathBuf = layout.git_dir.join(name);
    // With `--path-format=absolute` Git prints the target of a link, so a linked name is left to Git;
    // a lookup that gave no answer within the ceiling is left to Git too.
    let owned: PathBuf = path.clone();
    let linked: bool = within(move || {
        return std::fs::symlink_metadata(owned.as_path())
            .is_ok_and(|metadata| return metadata.file_type().is_symlink());
    })?;
    if linked {
        return None;
    }
    return Some(path);
}
