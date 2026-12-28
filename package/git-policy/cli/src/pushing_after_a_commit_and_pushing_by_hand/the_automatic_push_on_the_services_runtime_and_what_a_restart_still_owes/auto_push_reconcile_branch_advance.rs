//! What:
//!  The move of the local branch after the merge was pushed:
//! the fast-forward,
//! the record that guards it,
//! the check that uncommitted work is not in the way,
//! and the words of a refusal.
//! Why:
//!  The branch follows the published merge only where nothing can be lost;
//! this file holds those checks apart from the retry loop in `auto_push_reconcile.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const advanced = await advanceLocalBranch(git, branchRef, local, mergeOid); // false | true | refusal text
//! ```
/// Import the diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    warn,
};
/// The awaited settle the command that starts this push hands in.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::paths_a_dirty_worktree_holds::{
    diff_paths,
    listed,
    overlapping_paths,
    status_paths,
};
/// Import the module's tag and the runner's argument builder.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::{
    TAG,
    argv,
};
/// The recorded fast-forward and the directory its record is written in.
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_fast_forward_recorded::{
    absolute_git_dir_of,
    fast_forward_recorded,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_branch_move::BranchMove;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_branch_move::SHIPPED_MOVE;
/// The log lines of the Git steps the move runs.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::inner_git_words::record_streams;
/// Import the probe's Git runner and its awaited queries.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;
/// The worktree's install mark and the bounded wait for it before a fast-forward moves the branch.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard::InstallGuard;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::waiting_for_the_install_mark_before_a_fast_forward::take_the_mark_awaiting_wait;
use std::time::Duration;
/// Import the borrowed and owned path types the record is written in.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether the status read after a fast-forward differs from the one read before it.
///  `&[u8]` borrows Git's output.
/// Why:
///   The uncommitted work must read exactly as it did;
/// a difference is the only sign that the move touched it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statusDiffers(before: Uint8Array, after: Uint8Array): boolean;
/// ```
pub(crate) fn status_differs(
    before: &[u8],
    after: &[u8],
) -> bool {
    return before != after;
}

/// What:
///  Fast-forward the pushed branch and this worktree to the published merge,
/// or the reason that was not done.
///  The success value says whether uncommitted work was left in place.
/// Why:
///   A branch left behind the remote makes the next commit rejected again,
/// and the person at the keyboard would have to merge by hand;
/// the merge contains the branch tip,
/// so the move is a pure fast-forward.
///   It is attempted only where nothing can be lost or surprised:
/// the worktree has the branch checked out at the tip
///  that was pushed,
/// and no uncommitted change (tracked file,
/// staged entry,
/// or either name of a staged rename) lies in a file the move writes.
///   Another session's work in progress therefore never holds the branch behind the remote,
/// while a move that would write over such a file is left for the person.
///   The status read takes no optional lock,
/// and `git merge --ff-only` refuses,
/// without changing anything,
/// a move that would overwrite an untracked file or a change made after the status read.
///   Every refusal is a reason for the report,
/// never a failure:
/// the merge is already published.
///
/// Why a control still calls it:
///   The loop fast-forwards through the awaited face (`advance_local_branch_awaiting`),
/// and the control that compares the two faces asks both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function advanceLocalBranch({ git, branchRef, local, mergeOid }): Promise<{ reason?: string; keptChanges?: boolean }>;
/// ```
#[cfg(test)]
pub(crate) fn advance_local_branch(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    merge_oid: &str,
    settle_failed_merge_on_a_task: SettleAFailedMergeOnATask,
) -> Result<Result<bool, String>, SingleFlightError> {
    return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(advance_local_branch_awaiting(
        git, branch_ref, local, merge_oid, settle_failed_merge_on_a_task,
    )) {
        Ok(moved) => moved,
        Err(refusal) => Err(SingleFlightError::Start(std::io::Error::other(
            refusal.to_string(),
        ))),
    };
}

/// What:
///  The same fast-forward,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   Every question the checks ask and every write the move makes is a start of Git,
/// and the synchronous face enters the runtime for each of them and is refused from there.
/// The checks,
/// the window and the record are the synchronous face's,
/// so the two cannot decide differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moved = await advanceLocalBranchOnTheRuntime({ git, branchRef, local, mergeOid });
/// ```
#[cfg(test)]
pub(crate) async fn advance_local_branch_awaiting(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    merge_oid: &str,
    settle_failed_merge_on_a_task: SettleAFailedMergeOnATask,
) -> Result<Result<bool, String>, SingleFlightError> {
    return advance_local_branch_moving(
        git,
        branch_ref,
        local,
        merge_oid,
        &SHIPPED_MOVE,
        settle_failed_merge_on_a_task,
    )
    .await;
}

/// `advance_local_branch` with the step that does the move given,
/// so a control can play a `git switch` in the window between the checks and it.
#[cfg(test)]
pub(crate) async fn advance_local_branch_moving(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    merge_oid: &str,
    move_branch: &dyn BranchMove,
    settle_failed_merge_on_a_task: SettleAFailedMergeOnATask,
) -> Result<Result<bool, String>, SingleFlightError> {
    return advance_local_branch_moving_waiting_at_most(
        git,
        branch_ref,
        local,
        merge_oid,
        move_branch,
        None,
        settle_failed_merge_on_a_task,
    )
    .await;
}

///  with an optional shorter wait ceiling for a control of the bound.
pub(crate) async fn advance_local_branch_moving_waiting_at_most(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    merge_oid: &str,
    move_branch: &dyn BranchMove,
    ceiling: Option<Duration>,
    settle_failed_merge_on_a_task: SettleAFailedMergeOnATask,
) -> Result<Result<bool, String>, SingleFlightError> {
    let git_dir: PathBuf = match absolute_git_dir_of(git).await? {
        Some(dir) => dir,
        None => {
            return Ok(Err(String::from(
                "this worktree's Git directory could not be found",
            )));
        }
    };
    let _guard: InstallGuard = match take_the_mark_awaiting_wait(git_dir.as_path(), ceiling).await?
    {
        Ok(guard) => guard,
        Err(reason) => return Ok(Err(reason)),
    };
    let checked_out = run_query_awaiting(git, &argv(&["symbolic-ref", "--quiet", "HEAD"])).await?;
    if checked_out.code != Some(0) {
        return Ok(Err(String::from("HEAD is detached")));
    }
    if String::from_utf8_lossy(&checked_out.stdout).trim() != branch_ref {
        return Ok(Err(String::from(
            "this worktree has another branch checked out",
        )));
    }
    let head = run_query_awaiting(git, &argv(&["rev-parse", "--verify", "HEAD^{commit}"])).await?;
    if String::from_utf8_lossy(&head.stdout).trim() != local {
        return Ok(Err(String::from(
            "the branch moved after the commit landed",
        )));
    }
    let status_arguments = argv(&[
        "--no-optional-locks",
        "status",
        "--porcelain=v1",
        "-z",
        "--untracked-files=no",
    ]);
    let status = run_query_awaiting(git, &status_arguments).await?;
    if status.code != Some(0) {
        return Ok(Err(String::from("the worktree status could not be read")));
    }
    let dirty = status_paths(&status.stdout);
    let kept: bool = !dirty.is_empty();
    if kept {
        let incoming = run_query_awaiting(
            git,
            &argv(&[
                "diff",
                "--name-only",
                "-z",
                "--no-renames",
                local,
                merge_oid,
            ]),
        )
        .await?;
        if incoming.code != Some(0) {
            return Ok(Err(String::from(
                "the files the merge changes could not be read",
            )));
        }
        let overlap = overlapping_paths(&dirty, &diff_paths(&incoming.stdout));
        if !overlap.is_empty() {
            return Ok(Err(format!(
                "the worktree has uncommitted changes to files the merge changes: {}",
                listed(&overlap)
            )));
        }
    }
    let outcome: Result<(), String> = fast_forward_recorded(
        git,
        branch_ref,
        local,
        merge_oid,
        move_branch,
        settle_failed_merge_on_a_task,
    )
    .await?;
    drop(_guard);
    if let Err(reason) = outcome {
        return Ok(Err(reason));
    }
    if kept {
        // The uncommitted work must read exactly as it did; the move is already done, so a difference is reported.
        let after = run_query_awaiting(git, &status_arguments).await?;
        if status_differs(&status.stdout, &after.stdout) {
            warn(
                TAG,
                "the worktree status differs after the fast-forward; compare it with the status before the commit",
            );
        }
    }
    return Ok(Ok(kept));
}

/// What:
///  Where the published merge left the branch a push sent,
///  and whether its worktree followed it.
/// Why:
///   The branch follows the published merge wherever it is checked out:
///  here,
///  in another linked worktree under that worktree's own uncommitted-work rules,
///  or as a ref no worktree holds;
///  every other branch and every checkout stay where they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Advanced = { kind: 'here'; kept: boolean } | { kind: 'elsewhere'; worktree: string; kept: boolean } | { kind: 'nowhere' } | { kind: 'not'; reason: string };
/// ```
pub(crate) enum Advanced {
    /// The branch and this worktree,
    /// which has it checked out,
    /// moved to the merge;
    /// `kept` says uncommitted work was left as it was.
    Here {
        /// Whether uncommitted work was left in place.
        kept: bool,
    },
    /// The branch and the linked worktree at `worktree`,
    /// which has it checked out,
    /// moved to the merge.
    Elsewhere {
        /// The worktree that had the branch checked out.
        worktree: PathBuf,
        /// Whether that worktree's uncommitted work was left in place.
        kept: bool,
    },
    /// No worktree had the branch checked out,
    /// so only its ref moved and no file was written.
    Nowhere,
    /// The branch was not moved,
    /// and this is why.
    Not {
        /// Why the branch is not at the merge.
        reason: String,
    },
}

/// What:
///  The worktree a `worktree list --porcelain -z` listing says has `branch_ref` checked out.
/// Why:
///   Only the worktree that holds the branch has files to follow it;
///  a branch no worktree holds needs no file written,
///  and another worktree's checkout must never be moved without its files following.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeHolding(listing, branchRef) { let path; for (const field of listing.split('\0')) { if (field.startsWith('worktree ')) path = field.slice(9); else if (field === `branch ${branchRef}`) return path; } return undefined; }
/// ```
fn worktree_holding(
    listing: &[u8],
    branch_ref: &str,
) -> Option<PathBuf> {
    let mut current: Option<PathBuf> = None;
    for field in listing.split(|byte| {
        return *byte == 0;
    }) {
        if field.is_empty() {
            continue;
        }
        if let Some(path) = field.strip_prefix(b"worktree ".as_slice()) {
            current = Some(PathBuf::from(
                crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(path),
            ));
            continue;
        }
        let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(field);
        if let Some(named) = text.strip_prefix("branch ")
            && named == branch_ref
        {
            return current;
        }
    }
    return None;
}

/// What:
///  The worktree that has `branch_ref` checked out,
///  or `Err` when the listing could not be read.
/// Why:
///   An unreadable listing must refuse the move rather than treat the branch as held nowhere
///  and leave a worktree's files behind its branch.
async fn worktree_holding_awaiting(
    git: &PushGit,
    branch_ref: &str,
) -> Result<Result<Option<PathBuf>, String>, SingleFlightError> {
    let listed = run_query_awaiting(git, &argv(&["worktree", "list", "--porcelain", "-z"])).await?;
    if listed.code != Some(0) {
        return Ok(Err(String::from("the worktrees could not be listed")));
    }
    return Ok(Ok(worktree_holding(&listed.stdout, branch_ref)));
}

/// What:
///  The top-level directory of this command's worktree,
///  as bytes Git printed.
/// Why:
///   The worktree listing names every worktree by its absolute path,
///  and this names the one the command runs in so the two can be compared without reading the disk.
async fn current_worktree_top(git: &PushGit) -> Result<Option<PathBuf>, SingleFlightError> {
    let top = run_query_awaiting(git, &argv(&["rev-parse", "--show-toplevel"])).await?;
    if top.code != Some(0) {
        return Ok(None);
    }
    let printed: &[u8] = top
        .stdout
        .strip_suffix(b"\n".as_slice())
        .unwrap_or(top.stdout.as_slice());
    return Ok(Some(PathBuf::from(
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(printed),
    )));
}

/// Whether this environment variable names a repository location another worktree's Git must not read.
fn names_the_repository(name: &str) -> bool {
    return matches!(
        name,
        "GIT_DIR" | "GIT_WORK_TREE" | "GIT_INDEX_FILE" | "GIT_COMMON_DIR"
    );
}

/// The same Git context run in another worktree,
/// with the caller's repository-location variables removed.
fn git_at(
    git: &PushGit,
    directory: &Path,
) -> PushGit {
    let environment = git
        .environment
        .iter()
        .filter(|(name, _)| return !name.to_str().is_some_and(names_the_repository))
        .cloned()
        .collect();
    return PushGit {
        real_git: git.real_git.clone(),
        cwd: directory.to_path_buf(),
        environment,
        lfs: git.lfs,
    };
}

/// What:
///  The operation a worktree's own Git files say is running on `branch_ref`,
///  or nothing when no worktree's files name it.
/// Why:
///   A worktree that is rebasing or bisecting a branch lists that branch as detached;
///  Git's own branch move refuses such a branch because the operation would find a tip it does not expect at its end.
fn operation_on_the_branch(
    git_dir: &Path,
    branch_ref: &str,
) -> Option<&'static str> {
    let short: &str = branch_ref.strip_prefix("refs/heads/").unwrap_or(branch_ref);
    for (relative, operation) in [
        ("rebase-merge/head-name", "rebasing"),
        ("rebase-apply/head-name", "rebasing"),
        ("BISECT_START", "bisecting"),
    ] {
        let Some(text) = crate::reading_what_git_saved_on_disk::finding_the_git_folders::disk_and_directory_facts::small_file(git_dir.join(relative).as_path()) else {
            continue;
        };
        let named: &str = text.trim();
        if named == branch_ref || named == short || named.strip_prefix("refs/heads/") == Some(short)
        {
            return Some(operation);
        }
    }
    return None;
}

/// What:
///  Why a worktree's `rebase-merge/head-name`,
/// `rebase-apply/head-name` or `BISECT_START` refuses the move of `branch_ref`,
///  or `None` when none names it.
/// Why:
///   A branch another worktree is rebasing or bisecting looks detached there,
///  so the move must be refused with that reason instead of moving its ref by itself.
async fn worktree_operation_naming_branch_awaiting(
    git: &PushGit,
    branch_ref: &str,
) -> Result<Option<String>, SingleFlightError> {
    let listed = run_query_awaiting(git, &argv(&["worktree", "list", "--porcelain", "-z"])).await?;
    if listed.code != Some(0) {
        return Ok(None);
    }
    let mut places: Vec<PathBuf> = Vec::new();
    for field in listed.stdout.split(|byte| {
        return *byte == 0;
    }) {
        if let Some(path) = field.strip_prefix(b"worktree ".as_slice()) {
            places.push(PathBuf::from(
                crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(path),
            ));
        }
    }
    let short: &str = branch_ref.strip_prefix("refs/heads/").unwrap_or(branch_ref);
    for place in places {
        let there: PushGit = git_at(git, place.as_path());
        let git_dir =
            run_query_awaiting(&there, &argv(&["rev-parse", "--absolute-git-dir"])).await?;
        if git_dir.code != Some(0) {
            continue;
        }
        let printed: &[u8] = git_dir
            .stdout
            .strip_suffix(b"\n".as_slice())
            .unwrap_or(git_dir.stdout.as_slice());
        let directory: PathBuf = PathBuf::from(
            crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(printed),
        );
        if let Some(operation) = operation_on_the_branch(directory.as_path(), branch_ref) {
            return Ok(Some(format!(
                "the worktree at {} is {operation} {short}, and a branch a worktree is {operation} is not moved because the operation would find a tip it does not expect at its end",
                place.display()
            )));
        }
    }
    return Ok(None);
}

/// What:
///  Move a branch no worktree has checked out by its ref alone,
///  by a compare-and-swap against the tip the push sent.
/// Why:
///   A branch checked out nowhere has no index or files to move;
///  its ref still moves only if it still names the pushed tip,
///  so a branch that moved since is refused and never overwritten.
async fn move_the_ref_only_awaiting(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    merge_oid: &str,
) -> Result<Result<(), String>, SingleFlightError> {
    let tip = run_query_awaiting(
        git,
        &argv(&[
            "rev-parse",
            "--verify",
            format!("{branch_ref}^{{commit}}").as_str(),
        ]),
    )
    .await?;
    if tip.code != Some(0) || String::from_utf8_lossy(&tip.stdout).trim() != local {
        return Ok(Err(String::from(
            "the branch moved after the commit landed",
        )));
    }
    let message: String =
        format!("merge: fast-forward {branch_ref} to the published reconcile merge");
    let moved = run_query_awaiting(
        git,
        &argv(&[
            "update-ref",
            "-m",
            message.as_str(),
            branch_ref,
            merge_oid,
            local,
        ]),
    )
    .await?;
    if moved.code != Some(0) {
        return Ok(Err(format!(
            "Git refused the fast-forward: {}",
            String::from_utf8_lossy(&moved.stderr)
                .lines()
                .next()
                .unwrap_or_default()
                .trim()
        )));
    }
    record_streams(
        &["update-ref", branch_ref, merge_oid, local],
        &moved.stdout,
        &moved.stderr,
    );
    return Ok(Ok(()));
}

/// What:
///  Move the branch a push sent to the published merge,
///  in whichever worktree has it checked out,
///  and never another branch.
/// Why:
///   The merge is wanted also for a typed push and for a branch that is not checked out;
///  a branch held nowhere moves by its ref alone,
///  a branch held here or in a linked worktree moves with that worktree's files under its own
///  uncommitted-work rules,
///  and every other branch and checkout stay where they are.
pub(crate) async fn advance_pushed_branch_awaiting(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    merge_oid: &str,
    settle_failed_merge_on_a_task: SettleAFailedMergeOnATask,
) -> Result<Advanced, SingleFlightError> {
    if let Some(reason) = worktree_operation_naming_branch_awaiting(git, branch_ref).await? {
        return Ok(Advanced::Not {
            reason,
        });
    }
    let holder: Option<PathBuf> = match worktree_holding_awaiting(git, branch_ref).await? {
        Ok(found) => found,
        Err(reason) => {
            return Ok(Advanced::Not {
                reason,
            });
        }
    };
    let Some(place) = holder else {
        return match move_the_ref_only_awaiting(git, branch_ref, local, merge_oid).await? {
            Ok(()) => Ok(Advanced::Nowhere),
            Err(reason) => Ok(Advanced::Not {
                reason,
            }),
        };
    };
    let here: bool = match current_worktree_top(git).await? {
        Some(top) => top == place,
        None => {
            return Ok(Advanced::Not {
                reason: String::from("the current worktree could not be named"),
            });
        }
    };
    if here {
        return match advance_local_branch_moving_waiting_at_most(
            git,
            branch_ref,
            local,
            merge_oid,
            &SHIPPED_MOVE,
            None,
            settle_failed_merge_on_a_task,
        )
        .await?
        {
            Ok(kept) => Ok(Advanced::Here {
                kept,
            }),
            Err(reason) => Ok(Advanced::Not {
                reason,
            }),
        };
    }
    let there: PushGit = git_at(git, place.as_path());
    return match advance_local_branch_moving_waiting_at_most(
        &there,
        branch_ref,
        local,
        merge_oid,
        &SHIPPED_MOVE,
        None,
        settle_failed_merge_on_a_task,
    )
    .await?
    {
        Ok(kept) => Ok(Advanced::Elsewhere {
            worktree: place,
            kept,
        }),
        Err(reason) => Ok(Advanced::Not {
            reason: format!("the worktree at {}: {reason}", place.display()),
        }),
    };
}
