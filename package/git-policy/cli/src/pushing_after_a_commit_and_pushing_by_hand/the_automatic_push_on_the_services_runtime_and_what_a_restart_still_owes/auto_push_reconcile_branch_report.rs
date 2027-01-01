//! What:
//!  The report a published reconcile merge leaves about the branch the push sent,
//!  and the move that report describes.
//! Why:
//!   The move is resolved wherever the branch is checked out or by its ref alone,
//!  and every ending has its words;
//!  keeping the wording and the call beside each other leaves the run itself to its steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const followed = await branchAfterTheMerge(git, branchRef, local, mergeOid, remote, short, settle);
//! ```

/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The tag the reconcile's diagnostics carry.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::TAG;
/// The branch move a published merge makes.
use crate::pushing_after_a_commit_and_pushing_by_hand::the_automatic_push_on_the_services_runtime_and_what_a_restart_still_owes::auto_push_reconcile_pushed_branch_advance::{
    Advanced,
    advance_pushed_branch_awaiting,
};
/// The Git context of the push,
/// its argument builder and its awaited queries.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
/// The module's argument builder.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::argv;
/// The settle a failed fast-forward hands to the merge folder.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask;
/// The error a query of Git answers.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;

/// What:
///  Move the branch a push sent to the merge just published and answer the words of what happened.
/// Why:
///   Every ending of the move is said in one place:
///  here,
///  elsewhere,
///  nowhere,
///  or a refusal with the command that updates the branch.
pub(crate) async fn branch_after_the_merge(
    git: &PushGit,
    branch_ref: Option<&str>,
    local: &str,
    merge_oid: &str,
    remote: &str,
    short: &str,
    settle_failed_merge_on_a_task: SettleAFailedMergeOnATask,
) -> Result<String, SingleFlightError> {
    let branch: &str = match branch_ref {
        Some(reference) => reference.strip_prefix("refs/heads/").unwrap_or(reference),
        None => "HEAD",
    };
    let advanced: Advanced = match branch_ref {
        Some(named) => {
            advance_pushed_branch_awaiting(
                git,
                named,
                local,
                merge_oid,
                settle_failed_merge_on_a_task,
            )
            .await?
        }
        None => {
            let head = run_query_awaiting(git, &argv(&["symbolic-ref", "--quiet", "HEAD"])).await?;
            Advanced::Not {
                reason: if head.code == Some(0) {
                    String::from("the push did not send a local branch")
                } else {
                    String::from("HEAD is detached")
                },
            }
        }
    };
    return Ok(match advanced {
        Advanced::Here {
            kept: false,
        } => format!("{branch} and the worktree were fast-forwarded to it."),
        Advanced::Here {
            kept: true,
        } => format!(
            "{branch} and the worktree were fast-forwarded to it; your uncommitted changes were left as they are."
        ),
        Advanced::Elsewhere {
            worktree,
            kept: false,
        } => format!(
            "{branch} and the worktree at {} were fast-forwarded to it.",
            worktree.display()
        ),
        Advanced::Elsewhere {
            worktree,
            kept: true,
        } => format!(
            "{branch} and the worktree at {} were fast-forwarded to it; that worktree's uncommitted changes were left as they are.",
            worktree.display()
        ),
        Advanced::Nowhere => format!("{branch} was fast-forwarded to it."),
        Advanced::Not {
            reason,
        } => {
            debug(TAG, &format!("{branch} was not fast-forwarded: {reason}"));
            // What: the way forward names the branch the merged ref must be brought to, and where a command that moves it runs.
            // Why:  `git merge --ff-only` moves the branch `HEAD` names, so a recipe that named only the remote ref
            //       would merge into whichever branch this worktree happens to hold instead of the one that was pushed.
            format!(
                "{branch} itself and the worktree are unchanged ({reason}); update {branch} with `git merge --ff-only -- {quoted_remote}/{quoted_short}` from a checkout of {branch}.",
                quoted_remote =
                    monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote(
                        remote.as_bytes()
                    ),
                quoted_short =
                    monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote(
                        short.as_bytes()
                    )
            )
        }
    });
}
