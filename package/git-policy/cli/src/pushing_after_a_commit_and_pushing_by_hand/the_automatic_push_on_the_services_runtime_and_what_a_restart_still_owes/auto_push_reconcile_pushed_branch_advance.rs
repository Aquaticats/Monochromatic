//! What:
//!  Moving the branch a typed or automatic push sent to the published merge,
//!  in whichever worktree has it checked out or by its ref alone when none does.
//! Why:
//!   The branch follows the merge wherever it is checked out and no other branch or checkout moves;
//!  this file holds the resolution of the worktree,
//!  the refusal for a branch being rebased or bisected,
//!  and the ref-only move apart from the checks of this worktree's move.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const advanced = await advancePushedBranchAwaiting(git, branchRef, local, mergeOid, settle);
//! ```

/// The settle a failed fast-forward hands to the merge folder.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask;
/// The Git context of the push and its captured queries.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
/// The error a query of Git answers.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;
/// The argument builder and the diagnostic tag of the reconcile.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::argv;
/// The log lines of the Git steps the move runs.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::inner_git_words::record_streams;
/// The shipped move and the bounded moving step of the branch advance.
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_branch_advance::{
    advance_local_branch_moving_waiting_at_most,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_branch_move::{
    SHIPPED_MOVE,
    branch_not_at_pushed_commit_awaiting,
    update_ref_refusal_of,
};
/// The repository's common Git directory,
/// where worktree registrations live even when their folders are gone.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::the_merge_commit_of_a_reconcile::common_dir_of_awaiting;
/// The Git directory of a missing worktree,
/// read from its registration.
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::git_directory_of_missing_worktree;
/// The borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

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
    let common_dir: PathBuf = common_dir_of_awaiting(git).await?;
    for place in places {
        let directory: PathBuf = if place.is_dir() {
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
            PathBuf::from(
                crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(printed),
            )
        } else {
            let Some(directory) =
                git_directory_of_missing_worktree(common_dir.as_path(), place.as_path())
            else {
                continue;
            };
            directory
        };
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
    if let Some(reason) = branch_not_at_pushed_commit_awaiting(git, branch_ref, local).await? {
        return Ok(Err(reason));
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
        return Ok(Err(update_ref_refusal_of(&moved.stderr)));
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
        // A branch that still names the pushed tip follows by its ref, also under a detached `HEAD`, which stays.
        let refused: String =
            match move_the_ref_only_awaiting(git, branch_ref, local, merge_oid).await? {
                Ok(()) => return Ok(Advanced::Nowhere),
                Err(reason) => reason,
            };
        return Ok(Advanced::Not {
            reason: refused,
        });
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
