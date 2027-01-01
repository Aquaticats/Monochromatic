#![cfg(unix)]

//! What:
//! Tests the Git status child call and the porcelain v2 parser against throwaway repositories.
//! Why:
//! Git's own output for each repository shape is the producer's answer:
//! a clean tree,
//! each kind of change,
//! a conflict,
//! a stash,
//! upstream ahead and behind counts,
//! a detached head,
//! a reftable repository,
//! a submodule,
//! hostile branch names,
//! and a child ended mid-run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/reading_git_status.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads and removes fixture files.
/// Why:
/// The mid-run test replaces Git's exclude file with a named pipe,
/// and the reftable test reads `HEAD` to prove the fixture uses reftable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, removeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed path type.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Test helpers accept borrowed repository folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the symbolic-link function.
/// What:
/// `symlink` creates a filesystem link whose target is text,
/// which replaces a tracked regular file with another file type.
/// Why:
/// The type-change fixtures need a working-tree entry Git reports as `T`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the way to start another program.
/// What:
/// `Command` describes a program and its arguments.
/// Why:
/// One test runs this test binary as a child with a disposable environment to test the inherited-environment entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the duration type.
/// What:
/// `Duration` is a span of time in seconds and nanoseconds.
/// Why:
/// The mid-run test gives the child time to start before ending it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout takes a number of milliseconds in TS.
/// ```
use std::time::Duration;

/// Import the parsed branch and timing types.
/// What:
/// `GitAheadAndBehind`,
/// `GitBranchHead`,
/// `GitBranchStatus`,
/// `GitStatus` and `GitUpstream` are the values the status call produces.
/// Why:
/// Every test compares the returned record with these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitAheadAndBehind, GitBranchHead, GitBranchStatus, GitStatus, GitUpstream } from '@monochromatic-dev/async-prompt/reading_git_status/git_status_of_a_folder.ts';
/// ```
use async_prompt::reading_git_status::git_status_of_a_folder::{
    GitAheadAndBehind,
    GitBranchHead,
    GitBranchStatus,
    GitStatus,
    GitUpstream,
};

/// Import the porcelain parser.
/// What:
/// `parse_git_status_porcelain_v2` turns complete output text into a `GitStatus` or a mistake.
/// Why:
/// Edge shapes Git does not print in a fixture repository are checked directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseGitStatusPorcelainV2 } from '@monochromatic-dev/async-prompt/reading_git_status/parsing_porcelain_v2.ts';
/// ```
use async_prompt::reading_git_status::parsing_porcelain_v2::parse_git_status_porcelain_v2;

/// Import the inherited-environment entry point.
/// What:
/// `read_git_status` starts and finishes one status child with this process's environment.
/// Why:
/// One child-process test checks that entry point against a disposable environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGitStatus } from '@monochromatic-dev/async-prompt/reading_git_status/running_the_git_status_child.ts';
/// ```
use async_prompt::reading_git_status::running_the_git_status_child::read_git_status;

/// Import the Git status fixtures.
/// What:
/// `GitStatusScratch` builds a disposable folder,
/// environment and throwaway repositories.
/// Why:
/// No test touches a real home or the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GitStatusScratch } from './git_status_fixtures/mod.ts';
/// ```
mod git_status_fixtures;
use crate::git_status_fixtures::GitStatusScratch;

/// The marker variable that tells the child-process test case it is the child arm.
const CHILD_CASE_MARKER: &str = "ASYNC_PROMPT_GIT_STATUS_CHILD_CASE";

/// The variable that carries the repository folder into the child-process test case.
const CHILD_CASE_FOLDER: &str = "ASYNC_PROMPT_GIT_STATUS_CHILD_FOLDER";

/// How long the mid-run test lets the blocked Git child start before ending it.
const MID_RUN_DELAY: Duration = Duration::from_millis(50);

/// The reftable placeholder captured in a reftable repository's `HEAD` on 2026-12-20 with Git 2.56.1.
const REFTABLE_HEAD_PLACEHOLDER: &str = "ref: refs/heads/.invalid";

/// What:
/// Checks the seven entry counts of one status together.
/// Why:
/// Every fixture test asserts its own kind of entry and that the others stayed zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertEntryCounts(status: GitStatus, staged: number, modified: number, renamed: number, deleted: number, conflicted: number, untracked: number, typeChanged: number): void
/// ```
fn assert_entry_counts(
    status: &GitStatus,
    staged: usize,
    modified: usize,
    renamed: usize,
    deleted: usize,
    conflicted: usize,
    untracked: usize,
    type_changed: usize,
) {
    // Each assertion names the field it checks so a failure says which count disagreed.
    assert_eq!(status.staged, staged, "staged count");
    assert_eq!(status.modified, modified, "modified count");
    assert_eq!(status.renamed, renamed, "renamed count");
    assert_eq!(status.deleted, deleted, "deleted count");
    assert_eq!(status.conflicted, conflicted, "conflicted count");
    assert_eq!(status.untracked, untracked, "untracked count");
    assert_eq!(status.type_changed, type_changed, "type_changed count");
}

/// What:
/// Makes a status of the branch with the given head and all other fields at their clean values.
/// Why:
/// Tests that only need a branch name can compare the whole status in one assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleanStatusWithHead(head: GitBranchHead): GitStatus
/// ```
fn clean_status_with_head(head: GitBranchHead) -> GitStatus {
    return GitStatus {
        branch: GitBranchStatus {
            head,
            commit_id: None,
            upstream: None,
        },
        stash_count: 0,
        staged: 0,
        modified: 0,
        renamed: 0,
        deleted: 0,
        conflicted: 0,
        untracked: 0,
        type_changed: 0,
    };
}

/// A clean repository reports its branch and zero counts.
#[test]
fn clean_tree_reports_branch_and_zero_counts() {
    let scratch = GitStatusScratch::new("clean-tree");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    let mut expected: GitStatus =
        clean_status_with_head(GitBranchHead::OnBranch(String::from("main")));
    expected.branch.commit_id = Some(scratch.git_stdout(&repository, &["rev-parse", "HEAD"]));
    assert_eq!(status, expected);
}

/// A staged modification counts as staged and not as an unstaged change.
#[test]
fn staged_change_counts_as_staged() {
    let scratch = GitStatusScratch::new("staged-change");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("file.txt"), "staged\n");
    scratch.git(&repository, &["add", "file.txt"]);
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_eq!(
        status.branch.head,
        GitBranchHead::OnBranch(String::from("main"))
    );
    assert_eq!(status.stash_count, 0);
    assert_entry_counts(&status, 1, 0, 0, 0, 0, 0, 0);
}

/// A working-tree modification counts as modified and not as staged.
#[test]
fn worktree_modification_counts_as_modified() {
    let scratch = GitStatusScratch::new("worktree-change");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("file.txt"), "changed\n");
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_eq!(
        status.branch.head,
        GitBranchHead::OnBranch(String::from("main"))
    );
    assert_eq!(status.stash_count, 0);
    assert_entry_counts(&status, 0, 1, 0, 0, 0, 0, 0);
}

/// One entry staged and then changed again counts in both counts.
#[test]
fn staged_and_worktree_modifications_count_in_both() {
    let scratch = GitStatusScratch::new("staged-and-changed");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("file.txt"), "staged\n");
    scratch.git(&repository, &["add", "file.txt"]);
    scratch.write_file(&repository.join("file.txt"), "changed again\n");
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_entry_counts(&status, 1, 1, 0, 0, 0, 0, 0);
}

/// A staged new file counts as staged.
#[test]
fn staged_addition_counts_as_staged() {
    let scratch = GitStatusScratch::new("staged-add");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("new.txt"), "new\n");
    scratch.git(&repository, &["add", "new.txt"]);
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_entry_counts(&status, 1, 0, 0, 0, 0, 0, 0);
}

/// A staged deletion counts as deleted without also counting as staged.
#[test]
fn staged_deletion_counts_as_deleted() {
    let scratch = GitStatusScratch::new("staged-delete");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.git(&repository, &["rm", "--quiet", "file.txt"]);
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_entry_counts(&status, 0, 0, 0, 1, 0, 0, 0);
}

/// A working-tree deletion counts as deleted and not as staged.
#[test]
fn worktree_deletion_counts_as_deleted() {
    let scratch = GitStatusScratch::new("worktree-delete");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    fs::remove_file(repository.join("file.txt")).expect("remove working-tree file");
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_entry_counts(&status, 0, 0, 0, 1, 0, 0, 0);
}

/// A staged rename counts as renamed without also counting as staged.
#[test]
fn staged_rename_counts_as_renamed() {
    let scratch = GitStatusScratch::new("staged-rename");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.git(&repository, &["mv", "file.txt", "moved.txt"]);
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_entry_counts(&status, 0, 0, 1, 0, 0, 0, 0);
}

/// A working-tree type change counts as type changed and not as modified.
#[test]
fn worktree_type_change_counts_as_type_changed() {
    let scratch = GitStatusScratch::new("typechanged-worktree");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    fs::remove_file(repository.join("file.txt")).expect("remove tracked file");
    symlink("/dev/null", repository.join("file.txt")).expect("make symbolic link");
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_entry_counts(&status, 0, 0, 0, 0, 0, 0, 1);
}

/// A staged type change counts as staged,
/// as Starship counts an index-side type change.
#[test]
fn staged_type_change_counts_as_staged() {
    let scratch = GitStatusScratch::new("typechanged-index");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    fs::remove_file(repository.join("file.txt")).expect("remove tracked file");
    symlink("/dev/null", repository.join("file.txt")).expect("make symbolic link");
    scratch.git(&repository, &["add", "file.txt"]);
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_entry_counts(&status, 1, 0, 0, 0, 0, 0, 0);
}

/// Two untracked entries count as untracked.
#[test]
fn untracked_entries_count_as_untracked() {
    let scratch = GitStatusScratch::new("untracked");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("untracked.txt"), "new\n");
    scratch.write_file(&repository.join("dir/nested.txt"), "nested\n");
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_entry_counts(&status, 0, 0, 0, 0, 0, 2, 0);
}

/// An unmerged conflict in a linked worktree counts as conflicted.
#[test]
fn conflict_counts_as_conflicted() {
    let scratch = GitStatusScratch::new("conflict");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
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
    let merged = scratch.git_raw(&left, &["merge", "--no-edit", "right"]);
    assert!(
        !merged.status.success(),
        "the fixture merge must conflict: {}",
        String::from_utf8_lossy(&merged.stderr)
    );
    let status = scratch
        .git_status(&left)
        .expect("git status gives a result");
    assert_eq!(
        status.branch.head,
        GitBranchHead::OnBranch(String::from("left"))
    );
    assert_entry_counts(&status, 0, 0, 0, 0, 1, 0, 0);
}

/// Stashes count in the stash header and leave a clean tree.
#[test]
fn stash_entries_count_in_stash_count() {
    let scratch = GitStatusScratch::new("stash");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.write_file(&repository.join("file.txt"), "first stash\n");
    scratch.stash_file(&repository, "first");
    let first = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_eq!(first.stash_count, 1);
    assert_entry_counts(&first, 0, 0, 0, 0, 0, 0, 0);
    scratch.write_file(&repository.join("file.txt"), "second stash\n");
    scratch.stash_file(&repository, "second");
    let second = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_eq!(second.stash_count, 2);
    assert_entry_counts(&second, 0, 0, 0, 0, 0, 0, 0);
}

/// An upstream is reported with its name and ahead and behind counts.
#[test]
fn upstream_reports_name_and_ahead_and_behind_counts() {
    let scratch = GitStatusScratch::new("upstream");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    let base = scratch.git_stdout(&repository, &["rev-parse", "HEAD"]);
    scratch.write_file(&repository.join("b.txt"), "b\n");
    scratch.git(&repository, &["add", "b.txt"]);
    scratch.git(
        &repository,
        &["commit", "--quiet", "--message", "b", "--", "b.txt"],
    );
    scratch.write_file(&repository.join("c.txt"), "c\n");
    scratch.git(&repository, &["add", "c.txt"]);
    scratch.git(
        &repository,
        &["commit", "--quiet", "--message", "c", "--", "c.txt"],
    );
    scratch.git(&repository, &["update-ref", "refs/heads/upstream", &base]);
    scratch.git(&repository, &["config", "branch.main.remote", "."]);
    scratch.git(
        &repository,
        &["config", "branch.main.merge", "refs/heads/upstream"],
    );
    let ahead_status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_eq!(
        ahead_status.branch.upstream,
        Some(GitUpstream {
            name: String::from("upstream"),
            ahead_behind: Some(GitAheadAndBehind {
                ahead: 2,
                behind: 0,
            }),
        })
    );
    let base_tree = scratch.git_stdout(&repository, &["rev-parse", &format!("{base}^{{tree}}")]);
    let upstream_commit = scratch.git_stdout(
        &repository,
        &[
            "commit-tree",
            &base_tree,
            "-p",
            &base,
            "-m",
            "upstream commit",
        ],
    );
    scratch.git(
        &repository,
        &["update-ref", "refs/heads/upstream", &upstream_commit],
    );
    let both_status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_eq!(
        both_status.branch.upstream,
        Some(GitUpstream {
            name: String::from("upstream"),
            ahead_behind: Some(GitAheadAndBehind {
                ahead: 2,
                behind: 1,
            }),
        })
    );
}

/// A detached head is reported as detached with no upstream.
#[test]
fn detached_head_is_reported_as_detached() {
    let scratch = GitStatusScratch::new("detached");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    scratch.git(&repository, &["switch", "--quiet", "--detach", "HEAD"]);
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_eq!(
        status.branch,
        GitBranchStatus {
            head: GitBranchHead::Detached,
            commit_id: Some(scratch.git_stdout(&repository, &["rev-parse", "HEAD"])),
            upstream: None,
        }
    );
    assert_entry_counts(&status, 0, 0, 0, 0, 0, 0, 0);
}

/// A reftable repository gets its branch from the status line when `HEAD` holds the placeholder.
#[test]
fn reftable_repository_reports_branch_from_status() {
    let scratch = GitStatusScratch::new("reftable");
    let repository =
        scratch.repository("repo", &["--initial-branch=main", "--ref-format=reftable"]);
    assert_eq!(
        scratch.git_stdout(&repository, &["rev-parse", "--show-ref-format"]),
        "reftable"
    );
    let head_text = fs::read_to_string(repository.join(".git/HEAD")).expect("read reftable HEAD");
    assert_eq!(head_text.trim(), REFTABLE_HEAD_PLACEHOLDER);
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_eq!(
        status.branch.head,
        GitBranchHead::OnBranch(String::from("main"))
    );
    assert_entry_counts(&status, 0, 0, 0, 0, 0, 0, 0);
}

/// An empty repository still names its branch in the status headers.
#[test]
fn empty_repository_reports_its_branch() {
    let scratch = GitStatusScratch::new("empty");
    let repository = scratch.empty_repository("repo", &["--initial-branch=main"]);
    let status = scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert_eq!(
        status.branch.head,
        GitBranchHead::OnBranch(String::from("main"))
    );
    assert_entry_counts(&status, 0, 0, 0, 0, 0, 0, 0);
}

/// A dirty submodule is counted as a modified entry.
#[test]
fn submodule_change_is_counted() {
    let scratch = GitStatusScratch::new("submodule");
    let child = scratch.repository("child", &["--initial-branch=main"]);
    let superproject = scratch.repository("superproject", &["--initial-branch=main"]);
    let child_text: &str = child.to_str().expect("child path is UTF-8");
    scratch.git(
        &superproject,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            child_text,
            "child",
        ],
    );
    scratch.git(
        &superproject,
        &[
            "commit",
            "--quiet",
            "--message",
            "add submodule",
            "--",
            ".gitmodules",
            "child",
        ],
    );
    let clean = scratch
        .git_status(&superproject)
        .expect("git status gives a result");
    assert_entry_counts(&clean, 0, 0, 0, 0, 0, 0, 0);
    scratch.write_file(&superproject.join("child/file.txt"), "changed inside\n");
    let dirty = scratch
        .git_status(&superproject)
        .expect("git status gives a result");
    assert_entry_counts(&dirty, 0, 1, 0, 0, 0, 0, 0);
}

/// Branch names with quotes and shell punctuation stay one literal name from Git's status line.
#[test]
fn hostile_branch_names_stay_literal() {
    let scratch = GitStatusScratch::new("hostile-branch-names");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    let branch_names: [&str; 3] = ["quote\"name", "dollar$(x)", "back`tick"];
    for (index, branch_name) in branch_names.iter().enumerate() {
        let relative_path: String = format!("worktree-{index}");
        let worktree = scratch.worktree_on_new_branch(&repository, branch_name, &relative_path);
        let status = scratch
            .git_status(&worktree)
            .expect("git status gives a result");
        assert_eq!(
            status.branch.head,
            GitBranchHead::OnBranch(String::from(*branch_name)),
            "branch {branch_name:?}"
        );
    }
}

/// A branch name holding a space is read as one name from a status line written the way Git writes it.
#[test]
fn branch_name_with_space_is_read_from_status_line() {
    // Stand-in for a branch name Git cannot create: Git 2.56.1 refuses a space in a ref name
    // (`git check-ref-format refs/heads/with space` exits 1), so no capture exists.
    // The line follows wt_porcelain_v2_print_tracking at tag v2.56.1, wt-status.c:2343-2364,
    // which prints `# branch.head %s` with the branch name raw after its space.
    let porcelain = "# branch.oid (initial)\n# branch.head with space\n";
    let status = parse_git_status_porcelain_v2(porcelain).expect("status line parses");
    assert_eq!(
        status.branch.head,
        GitBranchHead::OnBranch(String::from("with space"))
    );
}

/// An unknown head word and Git's unknown ahead/behind marker are read as their documented forms.
#[test]
fn unknown_head_and_unknown_counts_are_read() {
    // Both shapes are built the way wt_porcelain_v2_print_tracking writes them at tag v2.56.1,
    // wt-status.c:2343-2388: `# branch.head (unknown)` and `# branch.ab +? -?`.
    let unknown_head = "# branch.oid (initial)\n# branch.head (unknown)\n";
    let unknown_status = parse_git_status_porcelain_v2(unknown_head).expect("unknown head parses");
    assert_eq!(unknown_status.branch.head, GitBranchHead::Unknown);
    let unknown_counts = "# branch.oid (initial)\n# branch.head main\n# branch.upstream origin/main\n# branch.ab +? -?\n";
    let counts_status =
        parse_git_status_porcelain_v2(unknown_counts).expect("unknown counts parse");
    assert_eq!(
        counts_status.branch.upstream,
        Some(GitUpstream {
            name: String::from("origin/main"),
            ahead_behind: None,
        })
    );
}

/// Ignored entries are not one of the segment's counts.
#[test]
fn ignored_entries_are_not_counted() {
    // The line follows wt_porcelain_v2_print_other at tag v2.56.1, wt-status.c:2626-2650,
    // which prints `! <path>` for an ignored entry; the command here passes no --ignored option,
    // so this line is a boundary input rather than a capture.
    let porcelain = "# branch.oid (initial)\n# branch.head main\n! ignored.txt\n";
    let status = parse_git_status_porcelain_v2(porcelain).expect("ignored line parses");
    assert_entry_counts(&status, 0, 0, 0, 0, 0, 0, 0);
}

/// An unknown entry line or a missing branch head is a parser mistake.
#[test]
fn malformed_output_is_a_mistake() {
    // `x` is a made-up boundary character: no Git output line starts with it.
    let unknown_line = "# branch.oid (initial)\n# branch.head main\nx not a record\n";
    assert!(parse_git_status_porcelain_v2(unknown_line).is_err());
    // `wt_porcelain_v2_print_tracking` always prints branch.head with --branch,
    // so an output with only branch.oid is a cut-off or non-branch output.
    let missing_head = "# branch.oid (initial)\n";
    assert!(parse_git_status_porcelain_v2(missing_head).is_err());
    // `many` is a made-up boundary value where Git prints a decimal stash count.
    let bad_stash = "# branch.oid (initial)\n# branch.head main\n# stash many\n";
    assert!(parse_git_status_porcelain_v2(bad_stash).is_err());
    // `+a -b` is a made-up boundary value where Git prints decimal ahead and behind counts.
    let bad_counts = "# branch.oid (initial)\n# branch.head main\n# branch.upstream origin/main\n# branch.ab +a -b\n";
    assert!(parse_git_status_porcelain_v2(bad_counts).is_err());
}

/// A child ended while it is blocked gives no result.
#[test]
fn ended_child_gives_no_result() {
    let scratch = GitStatusScratch::new("ended-child");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    let exclude: std::path::PathBuf = repository.join(".git/info/exclude");
    fs::remove_file(&exclude).expect("remove default exclude file");
    scratch.make_fifo(&exclude);
    let mut running = scratch.start_git_status(&repository);
    std::thread::sleep(MID_RUN_DELAY);
    running.end().expect("end git status child");
    assert!(
        running.finish().is_none(),
        "ended child must give no result"
    );
}

/// A folder whose Git status exits with a failure gives no result.
#[test]
fn failing_status_gives_no_result() {
    let scratch = GitStatusScratch::new("failing-status");
    let folder = scratch.dir("not-a-repository");
    assert!(scratch.git_status(&folder).is_none());
}

/// The inherited-environment entry point reads a disposable process environment.
#[test]
fn inherited_environment_entry_point_reads_a_disposable_repository() {
    if std::env::var(CHILD_CASE_MARKER).as_deref() == Ok("1") {
        let folder_text = std::env::var(CHILD_CASE_FOLDER).expect("child folder variable");
        let status = read_git_status(Path::new(&folder_text)).expect("child status result");
        assert_eq!(
            status.branch.head,
            GitBranchHead::OnBranch(String::from("main"))
        );
        return;
    }
    let scratch = GitStatusScratch::new("inherited-environment");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    let test_binary = std::env::current_exe().expect("find test binary");
    let mut command: Command = Command::new(test_binary);
    command
        .arg("--exact")
        .arg("inherited_environment_entry_point_reads_a_disposable_repository")
        .arg("--nocapture")
        .env_clear()
        .envs(scratch.environment())
        .env(CHILD_CASE_MARKER, "1")
        .env(
            CHILD_CASE_FOLDER,
            repository.to_str().expect("utf8 repository path"),
        );
    let output = command.output().expect("run child test case");
    assert!(
        output.status.success(),
        "child test failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A repository's own file monitor is never started by the status call.
#[test]
fn a_repository_file_monitor_is_not_run() {
    let scratch = GitStatusScratch::new("repository-monitor");
    let repository = scratch.repository("repo", &["--initial-branch=main"]);
    let marker = scratch.path().join("monitor-ran");
    let setting = format!("echo ran >> '{}'; false", marker.display());
    scratch.git(&repository, &["config", "core.fsmonitor", &setting]);
    scratch
        .git_status(&repository)
        .expect("git status gives a result");
    assert!(!marker.exists(), "the repository's program ran");
}

/// A bare repository carried as ordinary files inside a folder is not used,
/// so the programs its settings name do not run.
#[test]
fn an_embedded_bare_repository_runs_nothing() {
    let scratch = GitStatusScratch::new("embedded-bare");
    let outer = scratch.repository("repo", &["--initial-branch=main"]);
    let inner = outer.join("sub");
    for folder in ["objects", "refs", "tree"] {
        std::fs::create_dir_all(inner.join(folder)).expect("make inner folder");
    }
    scratch.write_file(&inner.join("HEAD"), "ref: refs/heads/main\n");
    let marker = scratch.path().join("embedded-ran");
    let settings = format!(
        "[core]\n\trepositoryformatversion = 0\n\tbare = false\n\tworktree = tree\n\tfsmonitor = \"echo ran >> '{}'; false\"\n",
        marker.display()
    );
    scratch.write_file(&inner.join("config"), &settings);
    let status = scratch.git_status(&inner);
    assert!(status.is_none(), "the embedded repository was read");
    assert!(!marker.exists(), "the embedded repository's program ran");
}
