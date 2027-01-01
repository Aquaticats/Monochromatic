//! What:
//!  The words and the plan of a push that is tried again:
//!  the sentence the person's record carries (`PlannedRetry`),
//!  the journal line that says why the service is quiet,
//!  and the plan on disk that makes the sentence true.
//! Why:
//!  The promise a record makes is the plan's,
//!  so the plan is written before those words exist,
//!  and a plan that cannot be kept leaves the record with Git's own words alone;
//!  one function is the only place a retry is planned,
//!  so the round and the steps of a repository that is gone or unreachable word it the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said: PlannedRetry = await plannedRetry(gitDir, replanning, first, item, attempt, text);
//! ```

use super::service_work_drained_and_replanning::Replanning;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_cause_line::cause_or_silence;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_failure::{
    PROTECTED_BRANCH_TRIES,
    lfs_integrity_refusal,
    protected_branch_refusal,
};
/// The shorter wait before the next try after a connection refused or reset before data moved.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::wait_after_a_lost_connection;
/// The reading that says Git's words name a connection lost before any data moved.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_connection_git_lost_before_data_moved::connection_lost_before_data_moved;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::{
    Due,
    RetryChange,
};
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log_entry;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The words a record of a planned retry carries,
/// and whether the plan they promise is kept.
/// Why:
///   The promise and the plan are one fact:
/// main's words say the service keeps trying only when the plan could be kept,
///  and the notice's framing needs the same answer as a value rather than as the presence of a sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlannedRetry = { words: string; kept: boolean; pause: number };
/// ```
pub(crate) struct PlannedRetry {
    /// The words for the person's record,
    /// with the promise only when the plan is kept.
    pub(crate) words: String,
    /// Whether the plan the words promise exists.
    pub(crate) kept: bool,
    /// How long the service waits before that try.
    pub(crate) pause: Duration,
}

/// What:
///  Plan the next try of a push that failed for a reason that can pass,
/// say so in the journal,
/// and give the words the person's failure record carries.
/// Why:
///   The journal line names the cause,
/// which is the first of Git's own lines that gives a reason rather than the remote it pushed to (`cause_line`),
/// the number of the try that is planned and the pause before it,
/// so the service's quiet between tries is explained;
/// the person's record says the service keeps trying,
/// so they do not push by hand for nothing,
/// and for a cause the service gives a fixed number of tries it says how many there are.
///  The plan is asked of the service loop (`Replanning`),
/// which owns it,
/// and it is written before those words exist:
/// the promise a record makes is the plan's,
/// so a plan that cannot be kept leaves the record with Git's own words alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = await plannedRetry(gitDir, replanning, first, item, attempt, text);
/// ```
pub(crate) async fn planned_retry(
    git_dir: &Path,
    replanning: &mut Replanning,
    first: Duration,
    item: &WorkItem,
    attempt: u32,
    text: &str,
) -> PlannedRetry {
    let pause: Duration =
        wait_after_a_lost_connection(attempt, first, connection_lost_before_data_moved(text));
    // The notice below says the service keeps trying, so the plan that keeps it is written first,
    // and its answer says whether the words may promise it.
    let kept: bool = replanning.keep_the_plan(git_dir, item, attempt).await;
    replanning.changes.push(RetryChange::Plan {
        git_dir: git_dir.to_path_buf(),
        item: item.clone(),
        attempt,
        due: Instant::now() + pause,
    });
    // A protected-branch refusal is retried a fixed number of times, so a record that promised tries until the push lands would be
    //  untrue for the one cause that stops on its own; its words name the last try instead.
    let plan: String = match protected_branch_refusal(text) {
        Some(_) => format!(
            "monochromatic-git-policy-cli: the commit service tries this push again by itself in {} seconds (try {} of {}). The server's refusal of an update to a protected branch can clear by itself; if the server refuses try {} as well, the service stops trying this branch and tells you what the server said.",
            pause.as_secs(),
            attempt + 1,
            PROTECTED_BRANCH_TRIES,
            PROTECTED_BRANCH_TRIES
        ),
        // A refusal GitHub answered because it could not check the push's Git LFS objects says nothing about the commit, and
        //  every one this repository recorded cleared unchanged, so this one cause is named in words that say why the service
        //  cannot design it out: the check is the server's own (the owner's answer of 2026-11-29).
        None if lfs_integrity_refusal(text).is_some() => format!(
            "monochromatic-git-policy-cli: the commit service tries this push again by itself in {} seconds (try {}), and keeps trying with longer pauses until the push lands or something moves this branch. The server refused this push because it could not check the integrity of the Git LFS objects the push references: that check runs on the server, so nothing the commit service sends can make it pass, and trying the push again is all the service can do.",
            pause.as_secs(),
            attempt + 1
        ),
        None => format!(
            "monochromatic-git-policy-cli: the commit service tries this push again by itself in {} seconds (try {}), and keeps trying with longer pauses until the push lands or a conflict needs you.",
            pause.as_secs(),
            attempt + 1
        ),
    };
    let fields: [(&str, String); 4] = [
        ("CLI_GIT_BRANCH", item.branch_ref.clone()),
        ("CLI_GIT_OID", item.oid.clone()),
        ("CLI_GIT_OUTCOME", String::from("retrying")),
        (
            "CLI_GIT_REPOSITORY",
            item.repository.to_string_lossy().into_owned(),
        ),
    ];
    // The line names the repository: one journal covers every worktree of the machine, and a branch name is the same in all of
    //  them, so a retry line without it cannot say which worktree's push it plans.
    log_entry(
        Priority::Warning,
        format!(
            "push will be tried again branch={:?} oid={} repository={:?} next_try={} in_seconds={} cause: {}",
            item.branch_ref,
            item.oid,
            item.repository,
            attempt + 1,
            pause.as_secs(),
            cause_or_silence(text)
        )
        .as_str(),
        &fields,
    );
    // A plan that could not be kept is not promised: the service of this run still tries the push, and a service started in
    //  its place would not know it, so the person is left with Git's own words and pushing by hand.
    let words: String = if kept {
        format!("{plan}\n{text}")
    } else {
        text.to_string()
    };
    return PlannedRetry {
        words,
        kept,
        pause,
    };
}

/// What:
///  Keep a due push's plan when the person's record of its end could not be written,
///  planned again after a pause so a later look says the same words and writes them.
/// Why:
///  The plan is the only durable record that the branch waits for a person,
///  so it stays until the record is written;
///  planning it again makes the look that writes it come after a pause rather than in a busy loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (replanning.first) await plannedRetry(gitDir, replanning, replanning.first, due.item, due.attempt + 1, text);
/// ```
pub(crate) async fn keep_the_plan_for_a_record_the_storage_refused(
    git_dir: &Path,
    replanning: &mut Replanning,
    due: &Due,
    text: &str,
) {
    let Some(first) = replanning.first else {
        return;
    };
    let _planned: PlannedRetry =
        planned_retry(git_dir, replanning, first, &due.item, due.attempt + 1, text).await;
}

/// What:
///  What a push that failed with these words came to,
///  `planned_again` saying whether a plan tries it again.
/// Why:
///   Whether the push was refused decides what its record may say about the remote:
/// a refusal proves nothing of the commit reached it,
/// while a stall,
/// an offline failure or a held lock proves neither that it did nor that it did not.
///  It is read from the server's own code and words (`lfs_integrity_refusal`),
/// and never from the push's status,
/// because a status says only that the push failed.
///  A refusal the service goes on trying is worded as one,
/// so its record never says the remote may have the commit;
/// every other cause keeps the words it had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcomeOf(text, plannedAgain) // PushOutcome
/// ```
pub(crate) fn outcome_of(
    output: &str,
    planned_again: bool,
) -> PushOutcome {
    let refused: bool = lfs_integrity_refusal(output).is_some();
    return match (refused, planned_again) {
        (true, true) => PushOutcome::RefusedWithRetry,
        (true, false) => PushOutcome::Refused,
        (false, true) => PushOutcome::Unfinished,
        (false, false) => PushOutcome::UnfinishedWithNoRetry,
    };
}
