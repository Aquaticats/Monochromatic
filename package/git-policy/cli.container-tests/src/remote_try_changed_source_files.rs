//! What:
//!  Reading the files one commit changed since its merge base with origin/main,
//!  the wrapper source files among them,
//!  and the Rust packages those files belong to.
//! Why:
//!  A `tests` try adds the tests of the wrapper source files,
//!  and a `compile` or `whole` try checks every Rust package a changed file belongs to.
//!  A branch with no merge base cannot name them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { changedSourceFilesOf, changedPackagesOf } from './remote-try-changed-source-files.ts';
//! ```

/// Import the bounded Git questions the try already asks.
use crate::rented_commit_git_query::{
    GitQueries,
    GitQueryOutcome,
};
/// Import the sorted set of package folders,
/// so a package two changed files share is named once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const packages = new Set<string>();
/// ```
use std::collections::BTreeSet;
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one;
///     their sibling `String` would leave the joining and walking to hand-written text.
/// Why:
///     a changed file is found by walking from its folder up to its manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { dirname } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The start of a path of one Rust source file of the wrapper crate.
const WRAPPER_SOURCE_FILE_START: &str = "package/git-policy/cli/src/";
/// The manifest whose folder is one Rust package.
const CARGO_MANIFEST: &str = "Cargo.toml";

/// Whether one path is a Rust source file of the wrapper crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWrapperSource = (path: string) => path.startsWith(prefix) && path.endsWith('.rs');
/// ```
fn wrapper_source_file_of_path(path: &str) -> bool {
    return path.starts_with(WRAPPER_SOURCE_FILE_START) && path.ends_with(".rs");
}

/// Read the merge base commit of one commit and origin/main.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeBaseOf(git: GitQueries, worktree: string, commit: string): string | Error
/// ```
fn merge_base_of<G: GitQueries + ?Sized>(
    git: &G,
    worktree: &str,
    commit: &str,
) -> Result<String, String> {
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
    // What: the checked base commit text.
    // Why:  the caller hands it to the diff question.
    // In TS: `return base;`
    return Ok(base.to_owned());
}

/// Read every path one commit changed since its merge base with origin/main.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedPathsOf(git: GitQueries, worktree: string, commit: string): string[] | Error
/// ```
fn changed_paths_of<G: GitQueries + ?Sized>(
    git: &G,
    worktree: &str,
    commit: &str,
) -> Result<Vec<String>, String> {
    // What: the commit the diff starts from.
    // Why:  every changed path is read from that base to the tested commit.
    let base: String = merge_base_of(git, worktree, commit)?;
    // What: Git's answer for every changed path name.
    // Why:  a rename is read as its old path deleted and its new path added.
    let diff_outcome: GitQueryOutcome = git.query(
        worktree,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            base.as_str(),
            commit,
            "--",
        ],
    );
    if diff_outcome.status != 0 {
        return Err(format!(
            "could not read the changed files since origin/main: git diff exited {}",
            diff_outcome.status
        ));
    }
    // What: the changed paths Git printed.
    // Why:  blank lines name no file.
    let mut changed_paths: Vec<String> = Vec::new();
    for line in diff_outcome.stdout.lines() {
        // What: one path without surrounding whitespace.
        // Why:  Git prints one path per line.
        let path: &str = line.trim();
        if !path.is_empty() {
            changed_paths.push(path.to_owned());
        }
    }
    // What: the changed paths in Git's order.
    // Why:  the caller filters and maps them.
    // In TS: `return changedPaths;`
    return Ok(changed_paths);
}

/// The nearest Rust package folder that holds one changed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageOfChangedPath(worktreeRoot: string, changedPath: string): string | undefined
/// ```
fn package_of_changed_path(
    worktree_root: &Path,
    changed_path: &str,
) -> Option<String> {
    // What: the changed path joined onto the worktree.
    // Why:  its parent folder is where the walk starts.
    let joined: PathBuf = worktree_root.join(changed_path);
    // What: the first folder that may hold the manifest.
    // Why:  a changed path is a file, so its package is its folder or one above.
    let mut current: &Path = joined.parent()?;
    while current.starts_with(worktree_root) && current != worktree_root {
        if current.join(CARGO_MANIFEST).is_file() {
            // What: the package folder relative to the worktree.
            // Why:  the guest script runs commands from the repository root.
            let relative: &Path = current.strip_prefix(worktree_root).ok()?;
            return Some(relative.to_string_lossy().replace('\\', "/"));
        }
        // What: the folder above this one.
        // Why:  the manifests stand above a changed file's own folder.
        current = current.parent()?;
    }
    // What: no manifest stands above this changed path.
    // Why:  a document or configuration file belongs to no Rust package.
    return None;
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
    // What: every path the commit changed since the merge base.
    // Why:  the wrapper source files are the Rust ones below its source folder.
    let changed_paths: Vec<String> = changed_paths_of(git, worktree, commit)?;
    // What: the changed Rust source files of the wrapper crate.
    // Why:  a non-Rust path carries no Rust test modules.
    let mut changed_files: Vec<String> = Vec::new();
    for path in changed_paths {
        if wrapper_source_file_of_path(path.as_str()) {
            changed_files.push(path);
        }
    }
    // What: the wrapper crate's changed Rust source files.
    // Why:  the caller selects their tests.
    // In TS: `return changedFiles;`
    return Ok(changed_files);
}

/// Read the Rust package folders of the files one commit changed since origin/main.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changedPackagesOf(git: GitQueries, worktree: string, commit: string): string[] | Error
/// ```
pub fn changed_packages_of<G: GitQueries + ?Sized>(
    git: &G,
    worktree: &str,
    commit: &str,
) -> Result<Vec<String>, String> {
    // What: every path the commit changed since the merge base.
    // Why:  each changed path names the package whose manifest stands above it.
    let changed_paths: Vec<String> = changed_paths_of(git, worktree, commit)?;
    // What: the worktree root the paths are resolved against.
    // Why:  the manifest walk stops at it.
    let worktree_root: &Path = Path::new(worktree);
    // What: the packages found, each once in sorted order.
    // Why:  two changed files of one package name it once.
    let mut packages: BTreeSet<String> = BTreeSet::new();
    for changed_path in changed_paths {
        if let Some(package) = package_of_changed_path(worktree_root, changed_path.as_str()) {
            packages.insert(package);
        }
    }
    // What: the package folders sorted by path.
    // Why:  a try checks them in one stable order.
    let ordered: Vec<String> = packages.into_iter().collect();
    // In TS: `return ordered;`
    return Ok(ordered);
}
