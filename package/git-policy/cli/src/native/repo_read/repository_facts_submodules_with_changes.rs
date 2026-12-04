//! What:
//!  The submodules this repository records whose own worktree holds tracked changes,
//!  and whether the configuration turns the recursion into them on.
//! Why:
//!  A recursive form moves each submodule to the commit the target tree records,
//!  writing that submodule's own worktree,
//!  and the outer status is no answer:
//!  a repository that sets `submodule.<name>.ignore` hides what stands inside a submodule from it,
//!  so the guard measured a clean worktree and the form ran
//!  (a run of the unmerged branch of issue 6383 recorded `submodule.sub.ignore=all` hiding an edit that
//!  `git checkout -f --recurse-submodules other` then replaced).
//!  Measured with Git 2.56.1 in throwaway repositories:
//!  `checkout -f --recurse-submodules`, `switch --discard-changes --recurse-submodules`,
//!  `reset --hard --recurse-submodules`, `read-tree --reset -u --recurse-submodules` and
//!  `restore --recurse-submodules -- <submodule>` replace a submodule's tracked edits
//!  and leave its untracked and ignored files where they are,
//!  so only tracked changes are asked about here.
//!  Each question is asked in the submodule's own repository,
//!  and one that cannot be answered is a failure and never a clean answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // submodulesHoldingChanges(facts) => [{ path: 'sub', changes: ['s.txt'] }]
//! ```

/// The top of the worktree,
///  which is where each submodule's path is read from.
use crate::repository_facts_abort_discard_worktree_entries::worktree_top;
/// The provider whose Git,
///  global options and environment answer the queries.
use crate::repository_facts_git_provider::GitFacts;
/// The two byte helpers the marks reading beside this one shares:
///  one path as the operating system takes it,
///  and one path as a text prints it.
use crate::repository_facts_the_marks_the_index_hides::{
    failed,
    native_path,
    text,
};
/// The exact bytes of a path in a text and the split of a `-z` answer.
use crate::rule_worktree_dirty::nul_separated_paths;
/// The shapes one answer takes.
use crate::the_facts_a_repository_reads::SubmoduleWork;
/// `OsString` is owned operating-system text of raw bytes (sibling `OsStr` is the borrowed one).
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path of raw bytes.
use std::path::{
    Path,
    PathBuf,
};

/// The mode `git ls-files --stage` prints for a submodule.
const GITLINK_MODE: &[u8] = b"160000";

/// The configuration key whose true value makes every command that supports the option recurse.
const RECURSE_KEY: &str = "submodule.recurse";

/// What:
///  The paths this repository records as submodules,
///  each from the top of the worktree.
///  `&[OsString]` borrows the command's global options.
/// Why:
///   Only the index says which paths a recursive form moves,
///  `-z` keeps every path's bytes exactly as they are,
///  and `--full-name` answers paths from the top of the worktree whatever the caller's directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitlinks = git(['ls-files', '--cached', '--stage', '-z', '--full-name']) |> filter((one) => one.mode === '160000');
/// ```
fn recorded_submodules(facts: &mut GitFacts) -> Result<Vec<Vec<u8>>, String> {
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    for token in [
        "--no-optional-locks",
        "ls-files",
        "--cached",
        "--stage",
        "-z",
        "--full-name",
    ] {
        arguments.push(OsString::from(token));
    }
    let answer: crate::git_metadata::MetadataOutput =
        facts.query(arguments, "the submodules of the index")?;
    if !answer.success {
        return Err(failed(&answer, "the submodules of the index"));
    }
    let mut paths: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for record in nul_separated_paths(answer.stdout.as_slice()) {
        let Some(tab) = record.iter().position(|byte| *byte == b'\t') else {
            return Err(String::from(
                "monochromatic-git-policy-cli could not read the listing of the index entries: an entry holds no path",
            ));
        };
        let header: &[u8] = &record[..tab];
        let mut fields = header.split(|byte| *byte == b' ');
        let (Some(mode), Some(_object), Some(stage), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(String::from(
                "monochromatic-git-policy-cli could not read the listing of the index entries: an entry holds no mode and object",
            ));
        };
        // An unmerged path is a conflict's own state, which another question reads before any of this.
        if mode == GITLINK_MODE && stage == b"0" {
            paths.push(record[tab + 1..].to_vec());
        }
    }
    return Ok(paths);
}

/// What:
///  The submodules this repository records whose own worktree holds tracked changes,
///  each with the paths its own status lists.
///  `&mut GitFacts` borrows the provider,
///  which also answers whether the top of the worktree is known.
/// Why:
///  The refusal names each submodule and the work inside it,
///  and both come from that submodule's own repository.
///  A submodule that is recorded but not checked out holds no worktree to write,
///  so nothing is asked of it,
///  and one whose question Git cannot answer stops the form rather than passing for clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function submodulesHoldingChanges(facts: GitFacts): Promise<SubmoduleWork[]>;
/// ```
pub(super) fn submodules_holding_changes(
    facts: &mut GitFacts
) -> Result<Vec<SubmoduleWork>, String> {
    let Some(top) = worktree_top(facts) else {
        // No worktree of this command's own can hold a submodule's worktree, so nothing is written here.
        return Ok(Vec::<SubmoduleWork>::new());
    };
    let mut holding: Vec<SubmoduleWork> = Vec::<SubmoduleWork>::new();
    for path in recorded_submodules(facts)? {
        let inside: PathBuf = top.join(native_path(path.as_slice()));
        // A submodule is checked out when its folder holds a Git directory, which is a folder or a file that names one.
        match std::fs::symlink_metadata(inside.join(".git")) {
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "monochromatic-git-policy-cli could not read the submodule `{}`: {error}",
                    text(path.as_slice())
                ));
            }
        }
        let changes: Vec<String> = tracked_changes_in(facts, inside.as_path(), path.as_slice())?;
        if changes.is_empty() {
            continue;
        }
        holding.push(SubmoduleWork {
            path: text(path.as_slice()),
            changes,
        });
    }
    return Ok(holding);
}

/// What:
///  The paths one submodule's own repository lists as tracked changes,
///  each as its own status printed it.
///  `&[u8]` borrows the submodule's path,
///  which a failure names.
/// Why:
///  `--untracked-files=no` keeps untracked and ignored files out of the answer,
///  because a recursive form leaves those where they are,
///  `--ignore-submodules=none` makes a nested submodule's own modifications a line of this answer,
///  because the form replaces that submodule's worktree too,
///  `--no-renames` keeps one record per path in the `-z` form,
///  and `-C <submodule>` asks the question inside that submodule's own repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changes = git(['-C', 'sub', 'status', '--porcelain=v1', '-z', '--untracked-files=no', '--ignore-submodules=none', '--no-renames']);
/// ```
fn tracked_changes_in(
    facts: &mut GitFacts,
    inside: &Path,
    path: &[u8],
) -> Result<Vec<String>, String> {
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    arguments.push(OsString::from("-C"));
    arguments.push(inside.as_os_str().to_os_string());
    for token in [
        "--no-optional-locks",
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=no",
        "--ignore-submodules=none",
        "--no-renames",
    ] {
        arguments.push(OsString::from(token));
    }
    let answer: crate::git_metadata::MetadataOutput =
        facts.query(arguments, "a submodule's own status")?;
    if !answer.success {
        return Err(format!(
            "monochromatic-git-policy-cli could not read the status of the submodule `{}`: {}",
            text(path),
            failed(&answer, "a submodule's own status")
        ));
    }
    let mut changes: Vec<String> = Vec::<String>::new();
    for record in nul_separated_paths(answer.stdout.as_slice()) {
        // Every record of the `-z` form begins with the two status columns and one space.
        let Some(named) = record.get(3..) else {
            return Err(String::from(
                "monochromatic-git-policy-cli could not read the status of a submodule: a record holds no path",
            ));
        };
        changes.push(text(named));
    }
    return Ok(changes);
}

/// What:
///  Whether this repository's own configuration turns the recursion into submodules on.
/// Why:
///  Git recurses when `submodule.recurse` is true and the region never spelled `--recurse-submodules`
///  (measured with Git 2.56.1: each of the five forms then replaced a submodule's tracked edit),
///  so a region that says nothing is answered by this key and not read as "no".
///  A key that is absent is Git's own exit status 1 and answers false;
///  any other failure is a failure and never a clean answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recurses = git(['config', '--type=bool', '--get', 'submodule.recurse']).status === 0;
/// ```
pub(super) fn submodule_recursion_is_on(facts: &mut GitFacts) -> Result<bool, String> {
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    for token in [
        "--no-optional-locks",
        "config",
        "--type=bool",
        "--get",
        RECURSE_KEY,
    ] {
        arguments.push(OsString::from(token));
    }
    let answer: crate::git_metadata::MetadataOutput =
        facts.query(arguments, "the submodule recursion of the configuration")?;
    if answer.code == Some(1) {
        return Ok(false);
    }
    if !answer.success {
        return Err(failed(
            &answer,
            "the submodule recursion of the configuration",
        ));
    }
    let written: String = String::from_utf8_lossy(answer.stdout.as_slice())
        .trim()
        .to_string();
    return Ok(written == "true");
}

/// Reader controls stay out of the release executable.
#[cfg(test)]
#[path = "repository_facts_submodules_with_changes_tests.rs"]
mod tests;
