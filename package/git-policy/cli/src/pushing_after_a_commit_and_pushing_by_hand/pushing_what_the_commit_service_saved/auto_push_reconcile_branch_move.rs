//! What:
//!  The step that moves the branch to the published merge:
//!  the worktree's files first,
//!  then a compare-and-swap of the branch,
//!  and the window a `git switch` of another command opens between them.
//! Why:
//!  `git merge --ff-only` moves the branch `HEAD` names at the instant it runs,
//!  so a switch that finishes in the window between the check and the merge moves a branch this command never checked.
//!  Naming the branch removes that window,
//!  and the step is a value so a control can play the switch inside it
//!  (`advance_local_branch_moving`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface BranchMove { moveBranch(git, branchRef, local, mergeOid): Promise<Result<void, string>> }
//! const SHIPPED_MOVE: BranchMove;
//! ```

/// Import the diagnostic log of the wrapper.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::wait_line_before_a_service_write;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
/// Import the module's tag and the runner's argument builder.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::{
    TAG,
    argv,
};
/// Import the probe's Git runner and its awaited queries.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;
/// Import the record of what a Git step said,
/// so the fast-forward's own words reach the service's log.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::inner_git_words::record_streams;
/// Import the future a step's caller awaits,
/// which keeps a task's work out of the synchronous face,
/// and the box a borrowed future is handed back in.
use std::future::Future;
use std::pin::Pin;

/// What:
///  The step that brings the checkout and then a named branch to the merge,
/// given as a value.
/// Why:
///   A control must be able to play a `git switch` in the instant between the checks above and the move
/// (`advance_local_branch_moving`),
/// which is the window the move has to survive;
/// the shipped step is `move_the_named_branch`.
///  The step starts Git,
/// so it hands back a future its caller awaits rather than a value:
/// a start of a task's work is refused from inside the runtime
/// (`combining_two_versions_of_the_same_file/rerunning_a_merge_word_by_word/merge_second_pass_git_runner.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface BranchMove { moveBranch(git, branchRef, local, mergeOid): Promise<Result<void, string>> }
/// ```
pub(crate) trait BranchMove: Send + Sync {
    /// Bring the checkout and the named branch to the merge,
    /// and answer why not when Git refused it.
    fn move_branch<'a>(
        &'a self,
        git: &'a PushGit,
        branch_ref: &'a str,
        local: &'a str,
        merge_oid: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<Result<(), String>, SingleFlightError>> + Send + 'a>>;
}

/// The step the shipped reconcile moves with.
pub(crate) struct MoveTheNamedBranch;

impl BranchMove for MoveTheNamedBranch {
    fn move_branch<'a>(
        &'a self,
        git: &'a PushGit,
        branch_ref: &'a str,
        local: &'a str,
        merge_oid: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<Result<(), String>, SingleFlightError>> + Send + 'a>>
    {
        return move_the_named_branch(git, branch_ref, local, merge_oid);
    }
}

/// What:
///  Whether this worktree still has `branch_ref` checked out at `local`.
/// Why:
///   The index and the files of a worktree belong to no branch:
/// any command of that worktree can check another one out,
/// and
///  that is what the write below must not mistake for its own.
/// The question is asked either side of the write,
/// so the window between them is the only one a switch can still land in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const head = await git.symbolicRefQuiet('HEAD'); const tip = await git.revParse('HEAD^{commit}'); return head === branchRef && tip === local;
/// ```
async fn still_on_the_branch(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
) -> Result<bool, SingleFlightError> {
    let checked_out = run_query_awaiting(git, &argv(&["symbolic-ref", "--quiet", "HEAD"])).await?;
    if checked_out.code != Some(0)
        || String::from_utf8_lossy(&checked_out.stdout).trim() != branch_ref
    {
        return Ok(false);
    }
    let head = run_query_awaiting(git, &argv(&["rev-parse", "--verify", "HEAD^{commit}"])).await?;
    if head.code != Some(0) {
        return Ok(false);
    }
    return Ok(String::from_utf8_lossy(&head.stdout).trim() == local);
}

// The step a control plays in the instant between the look at the checkout and the write of its files, as another
// command's `git switch` finishing there; nothing outside a control.
#[cfg(test)]
thread_local! {
    /// The step of the control running on this thread.
    static BETWEEN_LOOK_AND_WRITE: std::cell::RefCell<Option<Box<dyn Fn()>>> = const { std::cell::RefCell::new(None) };
}

/// Plays `step` in the instant between the look at the checkout and the write,
/// until the guard drops.
#[cfg(test)]
pub(crate) fn between_look_and_write_in_a_control(step: impl Fn() + 'static) -> BetweenGuard {
    BETWEEN_LOOK_AND_WRITE.with(|slot| {
        *slot.borrow_mut() = Some(Box::new(step));
    });
    return BetweenGuard;
}

/// Ends the control's step when dropped.
#[cfg(test)]
pub(crate) struct BetweenGuard;

#[cfg(test)]
impl Drop for BetweenGuard {
    fn drop(&mut self) {
        BETWEEN_LOOK_AND_WRITE.with(|slot| {
            *slot.borrow_mut() = None;
        });
    }
}

/// Plays the control's step,
/// if one is set.
#[cfg(test)]
fn play_between_look_and_write() {
    // The step borrows nothing of the caller, so it runs here rather than through a reference that would hold the borrow.
    let played: Option<Box<dyn Fn()>> = BETWEEN_LOOK_AND_WRITE.with(|slot| {
        return slot.borrow_mut().take();
    });
    if let Some(step) = played {
        step();
        BETWEEN_LOOK_AND_WRITE.with(|slot| {
            *slot.borrow_mut() = Some(step);
        });
    }
}

/// What:
///  The tree `revision` names,
/// or nothing when it names none.
/// Why:
///   Putting the merge's files back must name the tree of the commit the checkout shows,
/// not a branch tip that may hold the merge already,
/// and a revision that names no commit is said rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = await git.revParseQuiet(`${revision}^{tree}`); return tree === undefined ? undefined : tree.trim();
/// ```
async fn tree_of(
    git: &PushGit,
    revision: &str,
) -> Result<Option<String>, SingleFlightError> {
    let asked = run_query_awaiting(
        git,
        &argv(&[
            "rev-parse",
            "--verify",
            format!("{revision}^{{tree}}").as_str(),
        ]),
    )
    .await?;
    if asked.code != Some(0) {
        return Ok(None);
    }
    return Ok(Some(
        String::from_utf8_lossy(&asked.stdout).trim().to_owned(),
    ));
}

/// What:
///  Why `branch_ref` is not at the pushed commit `local`,
///  or `None` when it is.
/// Why:
///   A branch that does not exist and one that never stood at the pushed commit
///  are different from one that stood there and moved;
///  only the last moved after the commit landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function branchNotAtPushedCommitAwaiting(git, branchRef, local): Promise<string | undefined>;
/// ```
///
/// # Errors
/// A query of Git failed in a way the caller reports.
pub(crate) async fn branch_not_at_pushed_commit_awaiting(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
) -> Result<Option<String>, SingleFlightError> {
    let asked: String = format!("{branch_ref}^{{commit}}");
    let tip = run_query_awaiting(
        git,
        &argv(&["rev-parse", "--verify", "--quiet", asked.as_str()]),
    )
    .await?;
    if tip.code != Some(0) {
        let named = run_query_awaiting(
            git,
            &argv(&["rev-parse", "--verify", "--quiet", branch_ref]),
        )
        .await?;
        if named.code != Some(0) {
            return Ok(Some(String::from("the branch does not exist")));
        }
        return Ok(Some(String::from("the branch does not name a commit")));
    }
    let tip_text: String = String::from_utf8_lossy(&tip.stdout).trim().to_owned();
    if tip_text == local {
        return Ok(None);
    }
    let ancestor = run_query_awaiting(
        git,
        &argv(&["merge-base", "--is-ancestor", local, tip_text.as_str()]),
    )
    .await?;
    if ancestor.code == Some(0) {
        return Ok(Some(String::from(
            "the branch moved after the commit landed",
        )));
    }
    let reflog =
        run_query_awaiting(git, &argv(&["reflog", "show", "--format=%H", branch_ref])).await?;
    if reflog.code == Some(0)
        && String::from_utf8_lossy(&reflog.stdout)
            .lines()
            .any(|line| return line.trim() == local)
    {
        return Ok(Some(String::from(
            "the branch moved after the commit landed",
        )));
    }
    return Ok(Some(String::from(
        "the branch never stood at the pushed commit",
    )));
}

/// What:
///  Read whether Git's `update-ref` words name a moved reference (`Some(true)`),
///  a locked reference (`Some(false)`),
///  or another refusal (`None`).
/// Why:
///   Git reports both a held lock and a compare-and-swap mismatch as `cannot lock ref`;
///  only a mismatch means the branch moved,
///  and only a lock means the reference is locked,
///  and the push's reconcile and the typed fetch read the same words here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function updateRefRefusalKindOf(stderr): boolean | undefined; // true = moved, false = locked
/// ```
pub(crate) fn update_ref_refusal_kind_of(stderr: &[u8]) -> Option<bool> {
    let detail = String::from_utf8_lossy(stderr);
    let moved: bool = detail.contains("is at ") && detail.contains(" but expected ");
    let locked: bool = detail.contains("cannot lock ref")
        || detail.contains("Unable to create")
        || detail.contains(".lock");
    if moved {
        return Some(true);
    }
    return locked.then_some(false);
}

/// What:
///  The reason line for an `update-ref` Git refused,
///  naming a locked reference or a branch that moved meanwhile as what they are.
/// Why:
///   Git reports both a held lock and a compare-and-swap mismatch as `cannot lock ref`;
///  only a mismatch means the branch moved,
///  and only a lock means the reference is locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function updateRefRefusalOf(stderr): string;
/// ```
pub(crate) fn update_ref_refusal_of(stderr: &[u8]) -> String {
    let detail = String::from_utf8_lossy(stderr);
    let first: &str = detail.lines().next().unwrap_or_default().trim();
    return match update_ref_refusal_kind_of(stderr) {
        Some(true) => String::from("the branch moved after the commit landed"),
        Some(false) => format!("the reference is locked, so Git refused the fast-forward: {first}"),
        None => format!("Git refused the fast-forward: {first}"),
    };
}

/// What:
///  Bring this worktree's index and files to the merge,
/// then move the branch this command checked,
/// and only that branch.
/// Why:
///   `git merge --ff-only <merge>` moves the branch `HEAD` names at the instant it runs,
/// so an ordinary `git switch` that finishes in the window between the check of the branch and the merge
///  moves a branch this command never checked.
/// Naming the branch is what removes that window:
/// the two-way update of the index and the worktree,
/// which is what Git's own fast-forward of a checkout does,
/// leaves the worktree holding the merge's files while the branch still holds the old tip,
/// and a `git switch` over that refuses;
/// the branch then moves by compare-and-swap against the tip this command checked,
/// so a branch that moved meanwhile is refused instead of overwritten.
///   The checkout is written only while this worktree still shows the branch that was checked:
/// a `git switch` that finished first leaves another branch's files alone and the branch below moves without it,
/// and one that finished inside the write gets its files put back,
/// because the commit a worktree shows is not this command's to rewrite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await git.readTreeUpdateIndex(['-u','-m',local,mergeOid]); await git.updateRef(['-m',message,branchRef,mergeOid,local]);
/// ```
pub(crate) fn move_the_named_branch<'a>(
    git: &'a PushGit,
    branch_ref: &'a str,
    local: &'a str,
    merge_oid: &'a str,
) -> Pin<Box<dyn Future<Output = Result<Result<(), String>, SingleFlightError>> + Send + 'a>> {
    return Box::pin(async move {
        // The branch tip must be the merge's ancestor: `read-tree` moves between any two trees, and `update-ref` moves a branch
        //  to any commit, so this is the check `--ff-only` made for the move.
        let ancestry = run_query_awaiting(
            git,
            &argv(&["merge-base", "--is-ancestor", local, merge_oid]),
        )
        .await?;
        match ancestry.code {
            Some(0) => {}
            // Git's own words for the refusal a `merge --ff-only` prints.
            Some(1) => {
                return Ok(Err(String::from(
                    "Git refused the fast-forward: fatal: Not possible to fast-forward, aborting.",
                )));
            }
            other => {
                let how: String = match other {
                    Some(code) => code.to_string(),
                    None => String::from("on a signal"),
                };
                return Ok(Err(format!(
                    "Git refused the fast-forward: merge-base --is-ancestor exited {how}"
                )));
            }
        }
        if !still_on_the_branch(git, branch_ref, local).await? {
            debug(
                TAG,
                "another branch is checked out here, so the fast-forward moves the branch and leaves that checkout as it is",
            );
        } else {
            if let Some(line) = wait_line_before_a_service_write(git.cwd.as_path()) {
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log(line.as_str());
                return Ok(Err(line));
            }
            #[cfg(test)]
            play_between_look_and_write();
            let checked_out =
                run_query_awaiting(git, &argv(&["read-tree", "-u", "-m", local, merge_oid]))
                    .await?;
            if checked_out.code != Some(0) {
                return Ok(Err(refusal_of(&checked_out.stderr)));
            }
            // The fast-forward carries no `--quiet`, so what Git said is kept in the journal (the service's log, or the wrapper's entry).
            record_streams(
                &["read-tree", "-u", "-m", local, merge_oid],
                &checked_out.stdout,
                &checked_out.stderr,
            );
            // The question again, after the write: a `git switch` that landed inside it was given the merge's files, and they go
            //  back before the branch moves below. They go back to the tree this fast-forward started from, never to the checkout's
            //  whole tree: `read-tree -u -m` changes only the paths where the merge and that tree differ, which are exactly the paths
            //  this command wrote, so a staged edit of the person's on any other path is left alone.
            if !still_on_the_branch(git, branch_ref, local).await? {
                let merged: Option<String> = tree_of(git, merge_oid).await?;
                let shown_here: Option<String> = tree_of(git, "HEAD").await?;
                if merged.is_some() && merged == shown_here {
                    // The checkout already shows the merge's tree: nothing of this fast-forward is in it.
                    debug(
                        TAG,
                        "the branch checked out here already holds the merge's tree, so the fast-forward has nothing to put back",
                    );
                } else {
                    let put_back = run_query_awaiting(
                        git,
                        &argv(&["read-tree", "-u", "-m", merge_oid, local]),
                    )
                    .await?;
                    if put_back.code != Some(0) {
                        return Ok(Err(format!(
                            "another command checked out another branch while this fast-forward wrote its files, and putting them back failed: {}",
                            refusal_of(&put_back.stderr)
                        )));
                    }
                    record_streams(
                        &["read-tree", "-u", "-m", merge_oid, local],
                        &put_back.stdout,
                        &put_back.stderr,
                    );
                    warn(
                        TAG,
                        "another command checked out another branch while the fast-forward wrote its files; the merge's own paths were put back to the tree it started from and only the branch moved",
                    );
                }
            }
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
    });
}

/// The step the shipped reconcile moves with,
/// named once so a control can play the window with exactly what ships.
pub(crate) const SHIPPED_MOVE: MoveTheNamedBranch = MoveTheNamedBranch;

/// The reason line for a fast-forward Git refused:
/// its first line of words.
pub(crate) fn refusal_of(stderr: &[u8]) -> String {
    let detail = String::from_utf8_lossy(stderr);
    return format!(
        "Git refused the fast-forward: {}",
        detail.lines().next().unwrap_or_default().trim()
    );
}
