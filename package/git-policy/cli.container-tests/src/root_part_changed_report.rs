//! What:
//!  The answer to the root-part release question and its printed lines.
//! Why:
//!  A person deciding whether to replace root's copy reads the answer,
//!  and its exit code tells a script whether a reached source file changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const answer = await rootPartAnswerOf({ git, repository, from, to });
//! ```

/// Import the Git query seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { GitQueries } from './rented-commit-git-query.ts';
/// ```
use git_policy_rented_try::rented_commit_git_query::GitQueries;
/// Import the Git reads and the crate source path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { changedPaths, crateTreeAt, CRATE_SOURCE_PATH, resolveCommit } from './root-part-changed-git.ts';
/// ```
use crate::root_part_changed_git::{
    CRATE_SOURCE_PATH,
    changed_paths,
    crate_tree_at,
    file_text_at,
    resolve_commit,
};
/// Import the manifest comparison that leaves out outside library version requirements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { compareManifests } from './root-part-changed-manifest.ts';
/// ```
use crate::root_part_changed_manifest::{
    ManifestComparison,
    compare_manifests,
};
/// Import the reach reader and its repository path helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { reachOf, repositoryPathOf } from './root-part-changed-source-tree.ts';
/// ```
use crate::root_part_changed_source_tree::{
    reach_of,
    repository_path_of,
};
/// Import the ordered set type for the reached paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const reached = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The answer between two commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RootPartAnswer = { from: string; to: string; fromCommit: string; toCommit: string; reachedChanged: string[]; otherPackageChanges: string[]; otherCrates: string[]; leftOutVersionRequirements: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootPartAnswer {
    /// The from argument as the caller wrote it.
    pub from: String,
    /// The to argument as the caller wrote it.
    pub to: String,
    /// The full commit the from argument resolved to.
    pub from_commit: String,
    /// The full commit the to argument resolved to.
    pub to_commit: String,
    /// Every changed source path root's code reaches.
    pub reached_changed: Vec<String>,
    /// Changed source files and manifests of the packages root's code uses.
    /// Which of them it reaches is not checked.
    pub other_package_changes: Vec<String>,
    /// Other project crates root's code names.
    pub other_crates: Vec<String>,
    /// Version requirements of outside libraries left out of manifest comparisons,
    /// each written as `<manifest path>: <library>`.
    pub left_out_version_requirements: Vec<String>,
}

/// Whether a changed path of another package is code or a manifest and no test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isCodePath = (path: string) => path.endsWith('/Cargo.toml') || (path.endsWith('.rs') && !path.endsWith('_tests.rs') && !path.endsWith('_test.rs') && !path.includes('/tests/'));
/// ```
fn is_code_path(path: &str) -> bool {
    if path.ends_with("_tests.rs") || path.ends_with("_test.rs") || path.contains("/tests/") {
        return false;
    }
    return path.ends_with(".rs") || path.ends_with("/Cargo.toml");
}

/// Whether a changed manifest counts as a change and which outside library versions were left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manifestChangeAnswer(git, repository, fromCommit, toCommit, path): { changed: boolean; leftOut: string[] }
/// ```
fn manifest_change_answer(
    git: &dyn GitQueries,
    repository: &str,
    from_commit: &str,
    to_commit: &str,
    path: &str,
) -> (bool, Vec<String>) {
    // What: `from_text` and `to_text` read the manifest at both commits, or nothing when it is absent there.
    // Why:  an added or removed manifest has no pair to compare and must count as changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromText = fileTextAt(fromCommit, path);
    // const toText = fileTextAt(toCommit, path);
    // ```
    let from_text: Option<String> = file_text_at(git, repository, from_commit, path);
    let to_text: Option<String> = file_text_at(git, repository, to_commit, path);
    let (Some(from_manifest), Some(to_manifest)) = (from_text, to_text) else {
        return (true, Vec::new());
    };
    // What: `comparison` parses both manifests and strips outside library version requirements.
    // Why:  a parse failure leaves the file named as changed instead of claiming it is equal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const comparison = compareManifests(fromText, toText);
    // ```
    let comparison: ManifestComparison =
        match compare_manifests(from_manifest.as_str(), to_manifest.as_str()) {
            Ok(comparison) => comparison,
            Err(_error) => return (true, Vec::new()),
        };
    return (
        !comparison.same_except_outside_library_versions,
        comparison.ignored_version_requirements,
    );
}

/// Build the answer between two versions or commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function rootPartAnswerOf({ git, repository, from, to }): Promise<RootPartAnswer>
/// ```
pub fn root_part_answer_of(
    git: &dyn GitQueries,
    repository: &str,
    from: &str,
    to: &str,
) -> Result<RootPartAnswer, String> {
    let from_commit: String = resolve_commit(git, repository, from)?;
    let to_commit: String = resolve_commit(git, repository, to)?;
    let from_tree = crate_tree_at(repository, from_commit.as_str())?;
    let to_tree = crate_tree_at(repository, to_commit.as_str())?;
    let from_reach = reach_of(&from_tree)?;
    let to_reach = reach_of(&to_tree)?;
    // What: `reached_paths` joins the two commits' reached source files as repository paths.
    // Why:  a file deleted or renamed away by the later commit was still root's code before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reachedPaths = new Set<string>();
    // ```
    let mut reached_paths: BTreeSet<String> = BTreeSet::new();
    for file in from_reach.files.iter().chain(to_reach.files.iter()) {
        let _ = reached_paths.insert(repository_path_of(file.as_str()));
    }
    let source_changes: Vec<String> = changed_paths(
        git,
        repository,
        from_commit.as_str(),
        to_commit.as_str(),
        CRATE_SOURCE_PATH,
    )?;
    // What: `reached_changed` keeps only source changes among reached paths.
    // Why:  root's copy does not need replacing for a file root's code cannot reach.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reachedChanged = sourceChanges.filter((path) => reachedPaths.has(path)).sort();
    // ```
    let mut reached_changed: Vec<String> = Vec::new();
    for path in source_changes {
        if reached_paths.contains(path.as_str()) {
            reached_changed.push(path);
        }
    }
    reached_changed.sort();
    let package_changes: Vec<String> = changed_paths(
        git,
        repository,
        from_commit.as_str(),
        to_commit.as_str(),
        "package/",
    )?;
    // What: `other_package_changes` holds the changed code of the packages root's code uses.
    // Why:  a change there can change what root runs,
    //       and a change in any other package cannot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const otherPackageChanges = packageChanges.filter((path) => isCodePath(path) && usedPackages.some((folder) => path.startsWith(folder))).sort();
    // ```
    let mut other_package_changes: Vec<String> = Vec::new();
    // What: `left_out_version_requirements` names each manifest and library whose version was left out.
    // Why:  the answer must say what it did not compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftOutVersionRequirements = new Set<string>();
    // ```
    let mut left_out_version_requirements: BTreeSet<String> = BTreeSet::new();
    for path in package_changes {
        let used: bool = from_reach
            .other_packages
            .iter()
            .chain(to_reach.other_packages.iter())
            .any(|folder| return path.starts_with(folder.as_str()));
        if !used || !is_code_path(path.as_str()) {
            continue;
        }
        if path.ends_with("/Cargo.toml") {
            let (changed, ignored): (bool, Vec<String>) = manifest_change_answer(
                git,
                repository,
                from_commit.as_str(),
                to_commit.as_str(),
                path.as_str(),
            );
            for library in ignored {
                let _ = left_out_version_requirements.insert(format!("{path}: {library}"));
            }
            if !changed {
                continue;
            }
        }
        other_package_changes.push(path);
    }
    other_package_changes.sort();
    // What: `other_crates` joins both commits' named crate sets.
    // Why:  a crate named on either side is outside this command's reach check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const otherCrates = [...new Set([...fromReach.otherCrates, ...toReach.otherCrates])].sort();
    // ```
    let mut other_crates: BTreeSet<String> = BTreeSet::new();
    for name in from_reach
        .other_crates
        .iter()
        .chain(to_reach.other_crates.iter())
    {
        let _ = other_crates.insert(name.clone());
    }
    return Ok(RootPartAnswer {
        from: from.to_owned(),
        to: to.to_owned(),
        from_commit,
        to_commit,
        reached_changed,
        other_package_changes,
        other_crates: other_crates.into_iter().collect(),
        left_out_version_requirements: left_out_version_requirements.into_iter().collect(),
    });
}

/// The process exit status of one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exitStatusOf = (answer: RootPartAnswer) => answer.reachedChanged.length === 0 && answer.otherPackageChanges.length === 0 ? 0 : 1;
/// ```
pub fn exit_status_of(answer: &RootPartAnswer) -> i32 {
    if answer.reached_changed.is_empty() && answer.other_package_changes.is_empty() {
        return 0;
    }
    return 1;
}

/// The joined nonempty names of a list,
/// or `none` when the list is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesOrNone = (names: string[]) => names.length === 0 ? 'none' : names.join(', ');
/// ```
fn names_or_none(names: &[String]) -> String {
    if names.is_empty() {
        return String::from("none");
    }
    return names.join(", ");
}

/// The printed lines of one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesOf(answer: RootPartAnswer): string[]
/// ```
pub fn lines_of(answer: &RootPartAnswer) -> Vec<String> {
    // What: `lines` collects the answer's printed lines in reading order.
    // Why:  the binary prints each line once and tests can read them apart from stdout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    let span: String = format!(
        "between {} ({}) and {} ({})",
        answer.from, answer.from_commit, answer.to, answer.to_commit
    );
    if exit_status_of(answer) == 0 {
        // What: `format!` builds the no-change sentence naming both versions.
        // Why:  the person reads whether root's copy needs replacing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`no file root's code can reach changed ${span}`);
        // ```
        lines.push(format!("no file root's code can reach changed {span}"));
    }
    if !answer.reached_changed.is_empty() {
        lines.push(format!("files root's code reaches that changed {span}:"));
        for path in &answer.reached_changed {
            lines.push(format!("  {path}"));
        }
    }
    if !answer.other_package_changes.is_empty() {
        lines.push(format!(
            "files that changed {span} in packages root's code uses (not checked whether root's code reaches them):"
        ));
        for path in &answer.other_package_changes {
            lines.push(format!("  {path}"));
        }
    }
    lines.push(format!(
        "crates of this repository root's code uses: {}",
        names_or_none(answer.other_crates.as_slice())
    ));
    lines.push(format!(
        "not checked: version requirements of outside libraries in packages root's code uses (left out: {})",
        names_or_none(answer.left_out_version_requirements.as_slice())
    ));
    lines.push(String::from(
        "not checked: Cargo.lock changes (a changed lockfile may change what root's code runs)",
    ));
    lines.push(String::from(
        "not checked: compiler or toolchain version changes (a different compiler may change what root's code runs)",
    ));
    return lines;
}

/// What:
///  The tests of the reach reader and report lines.
/// Why:
///  The release question needs a reached change found,
///  an unreached change ignored and a re-export through an index followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './root-part-changed.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "root_part_changed_tests.rs"]
mod root_part_changed_tests;
