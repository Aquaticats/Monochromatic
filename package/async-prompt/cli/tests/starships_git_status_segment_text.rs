#![cfg(unix)]

//! What:
//! Checks that the `git-status` segment's result text is what Starship 1.28.0's
//! `git_status` module draws by default for every state the worker reads,
//! and that a clean tree level with its upstream draws nothing.
//! Why:
//! The owner chose the Starship look on 2026-12-21,
//! and in a repository with three stashes and one untracked file the prompt showed
//! `[main origin/main ahead 0 behind 0 stash 3 untracked 1]` where Starship draws `[$?]`.
//! Every expected symbol below is Starship 1.28.0's default value from
//! `src/configs/git_status.rs:43-56` and the order is `ALL_STATUS_FORMAT` in
//! `src/modules/git_status.rs:14-15`, both read at tag `v1.28.0`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/starships-git-status-segment-text.test.ts
//! ```

/// Import the file functions.
/// What:
/// `fs` is the standard library part that writes files and removes a working-tree file.
/// Why:
/// The state fixtures create modified, untracked and deleted files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the symbolic-link function.
/// What:
/// `symlink` creates a filesystem link whose target is text,
/// which is how a tracked regular file becomes another file type.
/// Why:
/// A worktree type change needs one entry whose file mode changed from regular to symbolic link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the borrowed path type.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Fixture helpers borrow the repository folder a test created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the function that builds the Git status result text.
/// What:
/// `git_status_text` turns one parsed `GitStatus` into the text the worker stores for the segment.
/// Why:
/// The tests compare that text with Starship's default symbols for each repository state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitStatusText } from '@monochromatic-dev/async-prompt/running_a_prompt_worker/a_segment_result_after_its_rewrites.ts';
/// ```
use async_prompt::running_a_prompt_worker::a_segment_result_after_its_rewrites::git_status_text;

/// Import the Git status fixtures.
/// What:
/// `GitStatusScratch` builds a disposable folder, environment and throwaway repositories.
/// Why:
/// Every state must be made with real `git` in a repository that touches no home or system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GitStatusScratch } from './git_status_fixtures/mod.ts';
/// ```
mod git_status_fixtures;
use crate::git_status_fixtures::GitStatusScratch;

/// What:
/// Starship 1.28.0's default `git_status.conflicted` symbol,
/// from `src/configs/git_status.rs:50` at tag `v1.28.0`.
/// Why:
/// The conflict fixture asserts the segment draws exactly this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_CONFLICTED_SYMBOL = '=';
/// ```
const STARSHIP_CONFLICTED_SYMBOL: &str = "=";

/// What:
/// The symbol Starship 1.28.0's default `git_status.stashed` value draws,
/// from `src/configs/git_status.rs:45` at tag `v1.28.0` where `"\\$"` escapes the dollar for the formatter.
/// Why:
/// The stash fixtures assert the segment draws this mark with no count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_STASHED_SYMBOL = '$';
/// ```
const STARSHIP_STASHED_SYMBOL: &str = "$";

/// What:
/// Starship 1.28.0's default `git_status.deleted` symbol,
/// from `src/configs/git_status.rs:51` at tag `v1.28.0`.
/// Why:
/// The deletion fixtures assert the segment draws exactly this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_DELETED_SYMBOL = '✘';
/// ```
const STARSHIP_DELETED_SYMBOL: &str = "✘";

/// What:
/// Starship 1.28.0's default `git_status.renamed` symbol,
/// from `src/configs/git_status.rs:52` at tag `v1.28.0`.
/// Why:
/// The rename fixture asserts the segment draws exactly this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_RENAMED_SYMBOL = '»';
/// ```
const STARSHIP_RENAMED_SYMBOL: &str = "»";

/// What:
/// Starship 1.28.0's default `git_status.modified` symbol,
/// from `src/configs/git_status.rs:53` at tag `v1.28.0`.
/// Why:
/// The modification fixtures assert the segment draws exactly this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_MODIFIED_SYMBOL = '!';
/// ```
const STARSHIP_MODIFIED_SYMBOL: &str = "!";

/// What:
/// Starship 1.28.0's default `git_status.staged` symbol,
/// from `src/configs/git_status.rs:54` at tag `v1.28.0`.
/// Why:
/// The staging fixtures assert the segment draws exactly this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_STAGED_SYMBOL = '+';
/// ```
const STARSHIP_STAGED_SYMBOL: &str = "+";

/// What:
/// Starship 1.28.0's default `git_status.untracked` symbol,
/// from `src/configs/git_status.rs:55` at tag `v1.28.0`.
/// Why:
/// The untracked-file fixture asserts the segment draws exactly this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_UNTRACKED_SYMBOL = '?';
/// ```
const STARSHIP_UNTRACKED_SYMBOL: &str = "?";

/// What:
/// Starship 1.28.0's default `git_status.ahead` symbol,
/// from `src/configs/git_status.rs:46` at tag `v1.28.0`.
/// Why:
/// The ahead fixture asserts the segment draws exactly this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_AHEAD_SYMBOL = '⇡';
/// ```
const STARSHIP_AHEAD_SYMBOL: &str = "⇡";

/// What:
/// Starship 1.28.0's default `git_status.behind` symbol,
/// from `src/configs/git_status.rs:47` at tag `v1.28.0`.
/// Why:
/// The behind fixture asserts the segment draws exactly this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_BEHIND_SYMBOL = '⇣';
/// ```
const STARSHIP_BEHIND_SYMBOL: &str = "⇣";

/// What:
/// Starship 1.28.0's default `git_status.diverged` symbol,
/// from `src/configs/git_status.rs:49` at tag `v1.28.0`.
/// Why:
/// The diverged-branch fixture asserts the segment draws exactly this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARSHIP_DIVERGED_SYMBOL = '⇕';
/// ```
const STARSHIP_DIVERGED_SYMBOL: &str = "⇕";

/// What:
/// Points branch `main`'s upstream at one commit of the same repository.
/// `commit` is borrowed text naming the commit or ref Git should resolve.
/// Why:
/// Ahead, behind, diverged and level states all need a local upstream at a chosen commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointMainUpstreamAt(scratch: GitStatusScratch, repository: string, commit: string): void
/// ```
fn point_main_upstream_at(
    scratch: &GitStatusScratch,
    repository: &Path,
    commit: &str,
) {
    // `git update-ref` writes `refs/heads/upstream` at the chosen commit without checking anything out.
    scratch.git(
        repository,
        &["update-ref", "refs/heads/upstream", commit],
    );
    // `branch.main.remote=.` makes the local branch its own upstream source.
    scratch.git(repository, &["config", "branch.main.remote", "."]);
    // `branch.main.merge` names the local branch `main` tracks.
    scratch.git(
        repository,
        &["config", "branch.main.merge", "refs/heads/upstream"],
    );
}

/// The owner's repository state draws the stash and untracked marks Starship draws, and nothing else.
#[test]
fn owner_state_draws_stashed_and_untracked_marks() {
    // `scratch` owns this test's disposable home, runtime folder and repository.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-owner-state");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    // `base` is the one commit both branch `main` and its local upstream start at.
    let base: String = scratch.git_stdout(&repository, &["rev-parse", "HEAD"]);
    // `point_main_upstream_at` puts the upstream level with `main`.
    point_main_upstream_at(&scratch, &repository, &base);
    // Three stash entries are what the owner's repository held.
    scratch.write_file(&repository.join("file.txt"), "first stash\n");
    scratch.git(
        &repository,
        &["stash", "push", "--quiet", "--message", "first"],
    );
    scratch.write_file(&repository.join("file.txt"), "second stash\n");
    scratch.git(
        &repository,
        &["stash", "push", "--quiet", "--message", "second"],
    );
    scratch.write_file(&repository.join("file.txt"), "third stash\n");
    scratch.git(
        &repository,
        &["stash", "push", "--quiet", "--message", "third"],
    );
    // One untracked file is what the owner's repository held beside the stashes.
    scratch.write_file(&repository.join("untracked.txt"), "untracked\n");
    // `status` is the parsed Git status the worker feeds to the segment.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    // The expected text is Starship's stashed symbol followed by its untracked symbol, with no counts or branch.
    let expected: String = format!("{STARSHIP_STASHED_SYMBOL}{STARSHIP_UNTRACKED_SYMBOL}");
    assert_eq!(git_status_text(&status), expected);
}

/// A clean tree level with its upstream draws nothing, as Starship's empty default brackets do.
#[test]
fn clean_tree_level_with_upstream_draws_nothing() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-clean-level");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    // `base` is the repository's one commit.
    let base: String = scratch.git_stdout(&repository, &["rev-parse", "HEAD"]);
    // The upstream sits at the same commit, so ahead and behind are both zero.
    point_main_upstream_at(&scratch, &repository, &base);
    // `status` is the parsed clean status with level upstream counts.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), "");
}

/// A conflicted file draws Starship's conflict mark.
#[test]
fn conflicted_file_draws_conflict_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-conflicted");
    // `repository` is the base repository both branches start from.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    // `left` and `right` are linked worktrees on branches that change the same line.
    let left = scratch.worktree_on_new_branch(&repository, "left", "left");
    let right = scratch.worktree_on_new_branch(&repository, "right", "right");
    scratch.write_file(&left.join("file.txt"), "left\n");
    scratch.git(
        &left,
        &["commit", "--quiet", "--message", "left", "--", "file.txt"],
    );
    scratch.write_file(&right.join("file.txt"), "right\n");
    scratch.git(
        &right,
        &["commit", "--quiet", "--message", "right", "--", "file.txt"],
    );
    // `merge` is expected to conflict, leaving one unmerged entry in `left`.
    let merge = scratch.git_raw(&left, &["merge", "--no-edit", "right"]);
    assert!(
        !merge.status.success(),
        "the fixture merge must conflict: {}",
        String::from_utf8_lossy(&merge.stderr)
    );
    // `status` is the parsed conflicted status from the `left` worktree.
    let status = scratch.git_status(&left).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_CONFLICTED_SYMBOL);
}

/// A stash entry draws Starship's stashed mark.
#[test]
fn stashed_entry_draws_stash_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-stashed");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("file.txt"), "stashed change\n");
    scratch.git(
        &repository,
        &["stash", "push", "--quiet", "--message", "stash"],
    );
    // `status` is the clean tree with one stash entry.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_STASHED_SYMBOL);
}

/// A working-tree deletion draws Starship's deleted mark.
#[test]
fn worktree_deletion_draws_deleted_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-deleted-worktree");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    fs::remove_file(repository.join("file.txt")).expect("remove working-tree file");
    // `status` is the parsed status with one deleted working-tree entry.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_DELETED_SYMBOL);
}

/// A staged deletion draws only Starship's deleted mark, not also its staged mark.
#[test]
fn staged_deletion_draws_only_deleted_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-deleted-index");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.git(&repository, &["rm", "--quiet", "file.txt"]);
    // `status` is the parsed status with one index-side deletion.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_DELETED_SYMBOL);
}

/// A staged rename draws only Starship's renamed mark, not also its staged mark.
#[test]
fn staged_rename_draws_only_renamed_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-renamed");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.git(&repository, &["mv", "file.txt", "moved.txt"]);
    // `status` is the parsed status with one renamed entry.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_RENAMED_SYMBOL);
}

/// A working-tree modification draws Starship's modified mark.
#[test]
fn worktree_modification_draws_modified_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-modified");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("file.txt"), "changed\n");
    // `status` is the parsed status with one modified working-tree entry.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_MODIFIED_SYMBOL);
}

/// A working-tree type change draws nothing, because Starship's default typechanged symbol is empty.
#[test]
fn worktree_type_change_draws_nothing() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-typechanged-worktree");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    fs::remove_file(repository.join("file.txt")).expect("remove tracked file");
    // Replace the regular file with a symbolic link, which Git reports as a type change.
    symlink("/dev/null", repository.join("file.txt")).expect("make symbolic link");
    // `status` is the parsed status with one working-tree type change.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), "");
}

/// A staged type change draws Starship's staged mark.
#[test]
fn staged_type_change_draws_staged_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-typechanged-index");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    fs::remove_file(repository.join("file.txt")).expect("remove tracked file");
    // Replace the regular file with a symbolic link and stage the new mode.
    symlink("/dev/null", repository.join("file.txt")).expect("make symbolic link");
    scratch.git(&repository, &["add", "file.txt"]);
    // `status` is the parsed status with one index-side type change.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_STAGED_SYMBOL);
}

/// A staged new file draws Starship's staged mark.
#[test]
fn staged_addition_draws_staged_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-staged");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("new.txt"), "new\n");
    scratch.git(&repository, &["add", "new.txt"]);
    // `status` is the parsed status with one staged addition.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_STAGED_SYMBOL);
}

/// A staged and then modified file draws Starship's modified mark before its staged mark.
#[test]
fn staged_and_modified_file_draws_modified_before_staged() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-staged-and-modified");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("file.txt"), "staged\n");
    scratch.git(&repository, &["add", "file.txt"]);
    scratch.write_file(&repository.join("file.txt"), "changed again\n");
    // `status` is the parsed status with one index and one working-tree modification.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    // Starship's `ALL_STATUS_FORMAT` puts modified before staged.
    let expected: String = format!("{STARSHIP_MODIFIED_SYMBOL}{STARSHIP_STAGED_SYMBOL}");
    assert_eq!(git_status_text(&status), expected);
}

/// An untracked file draws Starship's untracked mark.
#[test]
fn untracked_file_draws_untracked_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-untracked");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("untracked.txt"), "new\n");
    // `status` is the parsed status with one untracked entry.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_UNTRACKED_SYMBOL);
}

/// A branch ahead of its upstream draws Starship's ahead mark.
#[test]
fn branch_ahead_of_upstream_draws_ahead_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-ahead");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    // `base` is the commit the upstream stays at.
    let base: String = scratch.git_stdout(&repository, &["rev-parse", "HEAD"]);
    point_main_upstream_at(&scratch, &repository, &base);
    scratch.write_file(&repository.join("ahead.txt"), "ahead\n");
    scratch.git(&repository, &["add", "ahead.txt"]);
    scratch.git(
        &repository,
        &["commit", "--quiet", "--message", "ahead", "--", "ahead.txt"],
    );
    // `status` is the parsed status one commit ahead of its upstream.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_AHEAD_SYMBOL);
}

/// A branch behind its upstream draws Starship's behind mark.
#[test]
fn branch_behind_upstream_draws_behind_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-behind");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    // `base` is the commit branch `main` stays at.
    let base: String = scratch.git_stdout(&repository, &["rev-parse", "HEAD"]);
    // `tree` is the base commit's tree, reused for the upstream's extra commit.
    let tree: String = scratch.git_stdout(&repository, &["rev-parse", &format!("{base}^{{tree}}")]);
    // `upstream_commit` is one commit past `base` in the local upstream branch.
    let upstream_commit: String = scratch.git_stdout(
        &repository,
        &[
            "commit-tree",
            &tree,
            "-p",
            &base,
            "-m",
            "upstream commit",
        ],
    );
    point_main_upstream_at(&scratch, &repository, &upstream_commit);
    // `status` is the parsed status one commit behind its upstream.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_BEHIND_SYMBOL);
}

/// A branch that diverged from its upstream draws Starship's diverged mark.
#[test]
fn branch_diverged_from_upstream_draws_diverged_symbol() {
    // `scratch` owns this test's disposable folders and environment.
    let scratch: GitStatusScratch = GitStatusScratch::new("starship-diverged");
    // `repository` is a throwaway repository on branch `main`.
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    // `base` is the common ancestor of branch `main` and its local upstream.
    let base: String = scratch.git_stdout(&repository, &["rev-parse", "HEAD"]);
    // `tree` is the base commit's tree, reused for the upstream's own commit.
    let tree: String = scratch.git_stdout(&repository, &["rev-parse", &format!("{base}^{{tree}}")]);
    // `upstream_commit` is one commit on the upstream's side of the fork.
    let upstream_commit: String = scratch.git_stdout(
        &repository,
        &[
            "commit-tree",
            &tree,
            "-p",
            &base,
            "-m",
            "upstream commit",
        ],
    );
    scratch.write_file(&repository.join("local.txt"), "local\n");
    scratch.git(&repository, &["add", "local.txt"]);
    scratch.git(
        &repository,
        &["commit", "--quiet", "--message", "local", "--", "local.txt"],
    );
    point_main_upstream_at(&scratch, &repository, &upstream_commit);
    // `status` is the parsed status one commit ahead and one commit behind.
    let status = scratch.git_status(&repository).expect("git status gives a result");
    assert_eq!(git_status_text(&status), STARSHIP_DIVERGED_SYMBOL);
}
