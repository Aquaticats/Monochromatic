//! What:
//!  Makes the held push records of a landed held commit runnable,
//!  and wakes the service that makes the push when one became runnable.
//! Why:
//!  The command that made a held commit ended when the commit was held,
//!  so no later wrapper command ran its post-commit gate;
//!  the settlement that moves the branch releases the push it holds,
//!  and one function keeps every route releasing and waking the same way,
//!  with no route waking twice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! releaseHeldPush(held, commit, waker); // true when a held record was made runnable
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::{
    AskTheService,
    WakeTheService,
};
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_the_intent_of_a_batch::{
    finished_of,
    intent_of,
};
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::promote;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    HELD,
    state_directory,
};
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    Verdict,
    holding_in,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How a settlement wakes the commit service after it releases a held push.
/// Why:
///  The service's own look wakes its work channel,
///  while a landing thread or a command wakes the service through its address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushWaker = { kind: 'service', git: GitContext } | { kind: 'channel', woke: string[] };
/// ```
pub(crate) enum PushWaker<'a> {
    /// Wake the service at its address,
    /// as a command does.
    Service(&'a GitContext),
    /// Collect the Git directories for the service's own work-channel wake.
    Channel(&'a mut Vec<PathBuf>),
}

/// What:
///  Promotes the held push records of a landed commit,
///  so the push goes out as after any landing.
/// Why:
///  The command that made the commit ended when the commit was held,
///  so no later wrapper command runs its post-commit gate;
///  the settlement that lands the commit releases the push it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// promotePushOf(held, commit) // true when a held record was made runnable
/// ```
fn promote_push_of(
    held: &Held,
    commit: &str,
) -> bool {
    let Some(reference) = held.reference.text() else {
        return false;
    };
    let work_dir: PathBuf = work_directory(held.git_dir.as_path());
    let finished = finished_of(held);
    let commits: Vec<String> = match &finished {
        Some(found) => found.commits.clone(),
        None => match intent_of(held) {
            Ok(Some(open)) => open.commits.clone(),
            _ => vec![commit.to_string()],
        },
    };
    let transports: Vec<bool> = match &finished {
        Some(found) => found.transports.clone(),
        None => Vec::new(),
    };
    let mut promoted: bool = false;
    for (at, one_commit) in commits.into_iter().enumerate() {
        let item: WorkItem = WorkItem {
            kind: WorkKind::Push,
            repository: held.repository.clone(),
            git_dir: held.git_dir.clone(),
            branch_ref: reference.to_string(),
            oid: one_commit,
            parent: held.old.clone(),
            created: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
            tries: 0,
            transport: transports.get(at).copied().unwrap_or(false),
        };
        for name in [item.id(), item.id_before_the_branch()] {
            if promote(work_dir.as_path(), name.as_str()) {
                promoted = true;
            }
        }
    }
    return promoted;
}

/// What:
///  Promotes the held push records of a landed commit and wakes the service once when it did.
/// Why:
///  A record moved to `pending` runs only when a service looks,
///  and the route that released it may not be the service's own look;
///  one function keeps every route waking the same way and none wakes twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releaseHeldPush(held, commit, waker) // true when a held record was made runnable
/// ```
pub(crate) fn release_held_push(
    held: &Held,
    commit: &str,
    waker: &mut PushWaker<'_>,
) -> bool {
    if !promote_push_of(held, commit) {
        return false;
    }
    match waker {
        PushWaker::Service(git) => {
            let _answered = AskTheService {
                context: git,
            }
            .wake(held.git_dir.as_path());
        }
        PushWaker::Channel(woke) => woke.push(held.git_dir.clone()),
    }
    return true;
}

/// What:
///  Releases held push records whose commit is already on the branch and whose checks passed,
///  as a kill between the record of a held commit going and the push release leaves them.
/// Why:
///  The next look of the service or the next command finds such a record by itself,
///  so the push goes out without waiting for a later push of the branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releasePushesSettledOnBranch(git, gitDir, waker) // promote held pushes already on the branch, wake once
/// ```
pub(crate) fn release_pushes_settled_on_branch(
    git: &GitContext,
    git_dir: &Path,
    waker: &mut PushWaker<'_>,
) {
    let work_dir: PathBuf = work_directory(git_dir);
    let held_dir: PathBuf = state_directory(work_dir.as_path(), HELD);
    let Ok(listing) = std::fs::read_dir(held_dir.as_path()) else {
        return;
    };
    let mut released: bool = false;
    for entry in listing.flatten() {
        let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(&entry.path()) else {
            continue;
        };
        let holding = holding_in(text.as_str());
        if holding.verdict != Verdict::Passed {
            continue;
        }
        let Ok(item) = WorkItem::decode(text.as_str()) else {
            continue;
        };
        if item.kind != WorkKind::Push {
            continue;
        }
        let request = GitRequest::new(
            git_dir,
            &[
                "merge-base",
                "--is-ancestor",
                item.oid.as_str(),
                item.branch_ref.as_str(),
            ],
        );
        if !run_git(git, &request).is_ok_and(|output| return output.succeeded()) {
            continue;
        }
        for name in [item.id(), item.id_before_the_branch()] {
            if promote(work_dir.as_path(), name.as_str()) {
                released = true;
            }
        }
    }
    if !released {
        return;
    }
    match waker {
        PushWaker::Service(context) => {
            let _answered = AskTheService {
                context,
            }
            .wake(git_dir);
        }
        PushWaker::Channel(woke) => woke.push(git_dir.to_path_buf()),
    }
}

/// What:
///  Releases the passed held pushes of a worktree on the service's own look.
/// Why:
///  The service's look wakes its channel by collecting Git directories,
///  and a worktree with no own Git directory is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (ownGitDir) releasePushesSettledOnBranch(git, ownGitDir, { kind: 'channel', woke })
/// ```
pub(crate) fn release_pushes_settled_on_branch_for_look(
    git: &GitContext,
    own_git_dir: Option<&Path>,
    woke: &mut Vec<PathBuf>,
) {
    let Some(directory) = own_git_dir else {
        return;
    };
    let mut waker = PushWaker::Channel(woke);
    release_pushes_settled_on_branch(git, directory, &mut waker);
}

/// What:
///  Releases the held push of a settlement that landed a held commit.
/// Why:
///  Every settlement route has the same three settled outcomes that mean the commit is on the branch,
///  and one place decides which those are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releaseSettledPush(git, held, outcome); // promotes and wakes the service once when landed
/// ```
pub(crate) fn release_settled_push(
    git: &GitContext,
    held: &Held,
    outcome: &Settled,
) {
    if let Settled::Landed {
        commit,
    }
    | Settled::LandedTheIndexWaits {
        commit,
    }
    | Settled::AlreadyThere {
        commit,
    } = outcome
    {
        let _released: bool =
            release_held_push(held, commit.as_str(), &mut PushWaker::Service(git));
    }
}

/// What:
///  Releases the held push of a settlement that landed a held commit through the service's own channel.
/// Why:
///  The service's look settles one record and wakes its work loop by collecting the Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releaseSettledChannel(held, outcome, woke); // collects the Git directory when landed
/// ```
pub(crate) fn release_settled_channel(
    held: &Held,
    outcome: &Settled,
    woke: &mut Vec<PathBuf>,
) {
    if let Settled::Landed {
        commit,
    }
    | Settled::LandedTheIndexWaits {
        commit,
    }
    | Settled::AlreadyThere {
        commit,
    } = outcome
    {
        let _released: bool =
            release_held_push(held, commit.as_str(), &mut PushWaker::Channel(woke));
    }
}
