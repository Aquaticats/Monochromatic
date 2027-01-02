//! What:
//!  What a drained push's verdict does to its records,
//! to the retry plan,
//! and to the person.
//! Why:
//! A drain of work claims items,
//! runs each kind with its awaited handler,
//! and settles what answered:
//! a push carries records of its own (`settle_after_the_push`),
//! and every other kind answers in words (`service_work_settling_with_words.rs`).
//! The push's settlement is the drain's own step and holds no state of its own,
//! so it has a file beside the drain and the loop stays readable;
//! the drain hands it the claim set,
//! which travels into the storage job and back (`service_work_storage_awaited.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await settleAfterThePush({ held, workDir, gitDir, members, verdict, pushingSince, replanning });
//! ```

use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::HeldClaims;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Replanning;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_planned_retry::PlannedRetry;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_planned_retry::outcome_of;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_planned_retry::planned_retry;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_awaited::{
    clear_push_failures_before_awaiting,
    record_no_remote_at_the_address_awaiting,
    record_push_failure_awaiting,
    record_push_report_awaiting,
    record_push_skip_awaiting,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_claims_awaited::{
    settle_all_awaiting,
    settle_all_awaiting_with_last_failure,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome;
use std::path::Path;

/// What:
///  Gives up the programs and transport settings each record of this push held,
///  because none of those records can run that push again.
/// Why:
///   The values live only in this service's memory (`push_record_waiting_for_its_programs`),
/// and one of them can hold a password:
/// a push that was made,
/// that failed for good,
/// or that had nothing to push keeps none of them.
/// A record the service will try again keeps them,
/// and so does one a plan carries,
/// because that plan queues the same record again,
/// which is why only the verdicts that end a push call this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const forgetTheProgramsOf = (members) => members.forEach((member) => forget(member.item.gitDir, member.item.id()));
/// ```
fn forget_the_programs_of(members: &[Claimed]) {
    for member in members {
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget(
            member.item.git_dir.as_path(),
            member.item.id().as_str(),
        );
    }
}

/// What:
///  Clears the saved copy of a push that arrived from the removal snapshot of its worktree.
/// Why:
///  A push that arrived after its worktree was removed is no unfinished push to report,
///  and the service that ran it clears its copy before it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const member of members) forgetSnapshotOfAFinishedPush(member.item.gitDir, member.item.id());
/// ```
fn forget_snapshots_of_a_successful_push(members: &[Claimed]) {
    for member in members {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue_forgetting_a_finished_push::forget_snapshot_of_a_finished_push(
            member.item.git_dir.as_path(),
            member.item.id().as_str(),
        );
    }
}

/// What:
///  What one push's verdict does to its records and to the retry plan.
/// Why:
///   The verdicts differ only in what they leave for the person and in what the plan keeps,
/// so they are one function
///  and the drain's loop stays readable.
/// A record goes before its items settle:
/// a service that dies between the two pushes again,
/// and nothing is lost.
///  A record the storage refused never leaves its items settled as if it existed:
/// a push that landed keeps the words nowhere else,
/// so its item is failed and the words are said in the journal,
/// while a refusal or a skip the person was not told about leaves the claims to their lease,
/// and the next try asks the server again and records it then.
///  A push a plan carries may settle either way:
/// that plan says the same words on its next try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await settleAfterThePush(held, workDir, gitDir, members, verdict, pushingSince, replanning)
/// ```
pub(super) async fn settle_after_the_push(
    held: HeldClaims,
    work_dir: &Path,
    git_dir: &Path,
    members: &[Claimed],
    verdict: Verdict,
    pushing_since: std::time::SystemTime,
    replanning: &mut Replanning,
) -> Option<HeldClaims> {
    let newest: Option<&Claimed> = members.last();
    let settling: Vec<Claimed> = members.to_vec();
    match verdict {
        Verdict::Done | Verdict::DoneWithNote(_) => {
            forget_snapshots_of_a_successful_push(members);
            // A push of the branch went through, so an earlier failure to push it is no longer true.
            if let Some(latest) = newest {
                clear_push_failures_before_awaiting(
                    git_dir,
                    latest.item.branch_ref.as_str(),
                    pushing_since,
                )
                .await;
                replanning
                    .forget(git_dir, latest.item.branch_ref.as_str())
                    .await;
            }
            // The values go only once the records are settled: a settling step that could not run leaves the claims to their lease and
            //  the push runs again, and then it needs exactly these values.
            let back: Option<HeldClaims> =
                settle_all_awaiting(held, work_dir, settling, DONE).await;
            if back.is_some() {
                forget_the_programs_of(members);
            }
            return back;
        }
        Verdict::Delivered {
            commit,
            said,
        } => {
            forget_snapshots_of_a_successful_push(members);
            // The push landed, so an earlier failure of its branch is no longer true and no retry plan is left for it. What it
            //  said is a record the next command shows, and that record goes before the items settle: an item in `done` always has
            //  its record, so a storage that refused the words leaves the item failed rather than done, and the words are said in
            //  the journal where the step that was refused them says them. Nothing makes an accepted push say them again.
            let recorded: bool = match newest {
                Some(latest) if !said.is_empty() => record_push_report_awaiting(
                    git_dir,
                    latest.item.branch_ref.as_str(),
                    commit.as_str(),
                    said.as_str(),
                )
                .await
                .is_ok(),
                _ => true,
            };
            if let Some(latest) = newest {
                clear_push_failures_before_awaiting(
                    git_dir,
                    latest.item.branch_ref.as_str(),
                    pushing_since,
                )
                .await;
                replanning
                    .forget(git_dir, latest.item.branch_ref.as_str())
                    .await;
            }
            // The values go only once the records are settled, for the reason the landed push above gives.
            let refusal: &str =
                "the push landed, and what it said could not be recorded for the person";
            let back: Option<HeldClaims> = settle_all_awaiting_with_last_failure(
                held,
                work_dir,
                settling,
                if recorded { DONE } else { FAILED },
                (!recorded).then_some(refusal),
            )
            .await;
            if back.is_some() {
                forget_the_programs_of(members);
            }
            return back;
        }
        Verdict::Retry(text) => {
            // Without handlers that retry, a retryable push is a failed one. A push that can pass is not known to
            //  have reached the remote, so its record says that instead of naming what was refused, and it says
            //  whether a plan will try it again; a push the server refused says the remote took nothing of it.
            let planned: Option<PlannedRetry> = match (newest, replanning.first) {
                (Some(latest), Some(first)) => Some(
                    planned_retry(git_dir, replanning, first, &latest.item, 1, text.as_str()).await,
                ),
                _ => None,
            };
            let planned_again: bool = match planned.as_ref() {
                Some(kept) => kept.kept,
                None => false,
            };
            let outcome: PushOutcome = outcome_of(text.as_str(), planned_again);
            let said: String = match planned {
                Some(kept) => kept.words,
                None => text,
            };
            let recorded: bool = match newest {
                Some(latest) => record_push_failure_awaiting(
                    git_dir,
                    latest.item.branch_ref.as_str(),
                    latest.item.oid.as_str(),
                    outcome,
                    said.as_str(),
                )
                .await
                .is_ok(),
                None => true,
            };
            // A plan that carries the push says these words again on its next try, so the items may settle. Without one the claims
            //  are left to their lease: the push is tried again by itself, and its words are recorded then.
            if !recorded && !planned_again {
                return Some(held);
            }
            // What: The values are given up for every record of this push except the one a kept plan carries.
            // Why:  A plan queues this same record id again, so its next try needs exactly these values, and one that dropped them
            //  would search the manager's list instead: `git-lfs` it cannot find, and a transport nobody chose. A plan carries only
            //  the newest record of the branch, and a push no plan carries is over, so every other record keeps nothing
            //  (`push_record_waiting_for_its_programs`).
            let over: &[Claimed] = if planned_again {
                &members[..members.len().saturating_sub(1)]
            } else {
                members
            };
            forget_the_programs_of(over);
            return settle_all_awaiting_with_last_failure(
                held,
                work_dir,
                settling,
                FAILED,
                Some(said.as_str()),
            )
            .await;
        }
        Verdict::NoRemoteAtTheAddress {
            address,
            said,
        } => {
            // What: The record of a push whose address holds no repository names that address, and says no retry is coming.
            // Why:  The kind is what the person is told, so a failure no retry can mend is not worded as one a retry would
            //  mend; the record goes before the items settle for the reason every record here does, and a storage that
            //  refused it leaves the claims to their lease, so the service asks again and records it then.
            let recorded: bool = match newest {
                Some(latest) => record_no_remote_at_the_address_awaiting(
                    git_dir,
                    latest.item.branch_ref.as_str(),
                    latest.item.oid.as_str(),
                    address.as_str(),
                    said.as_str(),
                )
                .await
                .is_ok(),
                None => true,
            };
            if !recorded {
                return Some(held);
            }
            // The line the journal keeps names the address and the proof, and it is said only once the record that explains it
            //  to the person is written.
            if let Some(latest) = newest {
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_address_that_cannot_be_a_remote::end_the_plan_in_the_journal(
                    latest.item.branch_ref.as_str(),
                    latest.item.oid.as_str(),
                    latest.item.repository.as_path(),
                    address.as_str(),
                    said.as_str(),
                );
            }
            // The push is given up on, so its records can no longer run and none of them keeps a value that can hold a password.
            forget_the_programs_of(members);
            // The plan of the branch ends, and its file goes only once the record is written: a service killed between the two
            //  then leaves the plan, so a later one tries the push again instead of the person waiting for a try nothing
            //  schedules.
            if let Some(latest) = newest {
                replanning
                    .forget(git_dir, latest.item.branch_ref.as_str())
                    .await;
            }
            let reason: String =
                format!("the push went to `{address}`, which holds no repository: {said}");
            return settle_all_awaiting_with_last_failure(
                held,
                work_dir,
                settling,
                FAILED,
                Some(reason.as_str()),
            )
            .await;
        }
        Verdict::Failed(text) => {
            // The record goes before the items settle, so an item in `failed` always has its record. A record the storage refused
            //  leaves the claims to their lease, so the push is tried again by itself and the server's refusal is recorded then:
            //  settling as failed would be the end of it, with nothing said and nothing that could say it.
            let recorded: bool = match newest {
                Some(latest) => record_push_failure_awaiting(
                    git_dir,
                    latest.item.branch_ref.as_str(),
                    latest.item.oid.as_str(),
                    PushOutcome::Refused,
                    text.as_str(),
                )
                .await
                .is_ok(),
                None => true,
            };
            if !recorded {
                return Some(held);
            }
            // The push is given up on, so its records can no longer run and none of them keeps a value that can hold a password.
            forget_the_programs_of(members);
            // A failure the service gives up on is no longer waiting for a new try, and its plan's file goes only once
            //  the refusal is recorded: a service killed between the two then leaves the plan, so a later one tries the
            //  push again instead of the person waiting for a try nothing schedules.
            if let Some(latest) = newest {
                replanning
                    .forget(git_dir, latest.item.branch_ref.as_str())
                    .await;
            }
            return settle_all_awaiting_with_last_failure(
                held,
                work_dir,
                settling,
                FAILED,
                Some(text.as_str()),
            )
            .await;
        }
        Verdict::Skipped(text) => {
            // Nothing was pushed, so an earlier failure of the branch is still true and stays. A skip with words leaves
            //  its own record before the items settle; one that could not be recorded leaves the claims to their lease, so the
            //  skip is worked out again and recorded then, because settling it either way would leave the person no reason for a
            //  backup that does not exist.
            let recorded: bool = match newest {
                Some(latest) if !text.is_empty() => record_push_skip_awaiting(
                    git_dir,
                    latest.item.branch_ref.as_str(),
                    latest.item.oid.as_str(),
                    text.as_str(),
                )
                .await
                .is_ok(),
                _ => true,
            };
            if !recorded {
                return Some(held);
            }
            // The values go after the record is written, as they do for a failure the service gives up on: a skip that could not be
            //  recorded leaves the claims to their lease, and the push those records run again needs these values.
            forget_the_programs_of(members);
            return settle_all_awaiting(held, work_dir, settling, DONE).await;
        }
    }
}
