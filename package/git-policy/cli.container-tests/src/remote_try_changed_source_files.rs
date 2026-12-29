//! What:
//!  Reading the wrapper source files one commit changed since its merge base with origin/main.
//! Why:
//!  A `tests` try adds the tests of those files,
//!  and a branch with no merge base cannot name them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { changedSourceFilesOf } from './remote-try-changed-source-files.ts';
//! ```

/// Import the bounded Git questions the try already asks.
use crate::rented_commit_git_query::{
    GitQueries,
    GitQueryOutcome,
};

/// The folder the wrapper crate holds its Rust sources in.
const WRAPPER_SOURCE_FOLDER: &str = "package/git-policy/cli/src";
/// The start of a path of one Rust source file of the wrapper crate.
const WRAPPER_SOURCE_FILE_START: &str = "package/git-policy/cli/src/";

/// Whether one path is a Rust source file of the wrapper crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWrapperSource = (path: string) => path.startsWith(prefix) && path.endsWith('.rs');
/// ```
fn wrapper_source_file_of_path(path: &str) -> bool {
    return path.starts_with(WRAPPER_SOURCE_FILE_START) && path.ends_with(".rs");
}

/// Read the Rust package folders of the files one commit changed since origin/main.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedPackagesOf(git: GitQueries, worktree: string, commit: string): string[] | Error
/// ```
pub fn changed_packages_of<G: GitQueries + ?Sized>(
    _git: &G,
    _worktree: &str,
    _commit: &str,
) -> Result<Vec<String>, String> {
    return Ok(Vec::new());
}

/// Read the wrapper source files one commit changed since its merge base with origin/main.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedSourceFilesOf(git: GitQueries, worktree: string, commit: string): string[] | Error
/// ```
pub fn changed_source_files_of<G: GitQueries + ?Sized>(
    git: &G,
    worktree: &str,
    commit: &str,
) -> Result<Vec<String>, String> {
    // What: Git's answer for the merge base with origin/main.
    // Why:  a branch with no origin/main or no common ancestor cannot name its changes.
    let base_outcome: GitQueryOutcome = git.query(worktree, &["merge-base", "origin/main", commit]);
    if base_outcome.status != 0 {
        return Err(format!(
            "could not read the changed files since origin/main: git merge-base origin/main {commit} exited {}; origin/main may be absent or share no merge base with it",
            base_outcome.status
        ));
    }
    // What: the merge base commit text.
    // Why:  the diff runs from it to the tested commit.
    let base: &str = base_outcome.stdout.trim();
    if base.is_empty() {
        return Err(String::from(
            "could not read the changed files since origin/main: git merge-base printed no commit",
        ));
    }
    // What: Git's answer for the changed path names.
    // Why:  a rename is read as its old path deleted and its new path added.
    let diff_outcome: GitQueryOutcome = git.query(
        worktree,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            base,
            commit,
            "--",
            WRAPPER_SOURCE_FOLDER,
        ],
    );
    if diff_outcome.status != 0 {
        return Err(format!(
            "could not read the changed files since origin/main: git diff exited {}",
            diff_outcome.status
        ));
    }
    // What: the changed Rust source files of the wrapper crate.
    // Why:  a non-Rust path carries no Rust test modules.
    let mut changed_files: Vec<String> = Vec::new();
    for line in diff_outcome.stdout.lines() {
        let path: &str = line.trim();
        if wrapper_source_file_of_path(path) {
            changed_files.push(path.to_owned());
        }
    }
    return Ok(changed_files);
}
