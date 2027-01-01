//! Controls for the service's after-commit work consumer,
//! with handlers that record what they are asked.

use super::*;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::TheHostOfABatch;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal::{
    RENEWALS_PER_LEASE,
    renewal_interval,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal_running::{
    DrivenRenewal,
    Renewal,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::is_acceptable;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::service_work_common_directory::is_bare_common_directory;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Drained;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Replanning;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_items_side_by_side::{
    A_HOST_THAT_BOUNDS_NO_BATCH,
    A_HOST_THAT_RUNS_ONE_ITEM_AT_A_TIME,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::PUSH_KINDS;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::SERVICE_KINDS;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::Wake;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_planned_retry::PlannedRetry;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_planned_retry::planned_retry;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_run_round::run_round;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::find_claim;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::take_listings;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    PENDING,
    id_of_entry,
    state_directory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::push_failures;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::{
    PushOutcome,
    push_failure_text,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retrying_a_stopped_push::PushRetries;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::FIRST_PAUSE;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::Due;
use crate::waits_logs_names_and_checksums_used_everywhere::the_review_credential_that_hides_its_value::service_review_key::ReviewKey;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock_tests::{
    PushLine,
    read_adding_up,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drains_awaiting_the_due_push_retries::run_due_push_retries_awaiting;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_failure::{
    PROTECTED_BRANCH_REFUSAL,
    PROTECTED_BRANCH_TRIES,
};
use std::ffi::OsString;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{
    Duration,
    Instant,
};

const OID: &str = "0123456789abcdef0123456789abcdef01234567";

/// What:
///  The words of every record,
/// shown to a buffer and removed as a command shows and removes them.
/// Why:
///   A record goes only once its words are out,
/// so these controls read one through the step the person's terminal receives it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shownNotices(pushFailures(gitDir))
/// ```
fn take_push_failures(git_dir: &Path) -> Vec<String> {
    return crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(push_failures(git_dir));
}
const OTHER_OID: &str = "89abcdef0123456789abcdef0123456789abcdef";
const BRANCH: &str = "refs/heads/main";
const THIRD_OID: &str = "456789abcdef0123456789abcdef0123456789ab";

/// Handlers that record the calls and answer from a fixed verdict.
struct Recorder {
    verdict: Verdict,
    pushes: Mutex<Vec<Vec<String>>>,
    upkeeps: Mutex<Vec<PathBuf>>,
    reviews: Mutex<Vec<String>>,
    trashes: Mutex<Vec<String>>,
    deletions: Mutex<Vec<String>>,
}

impl Recorder {
    fn answering(verdict: Verdict) -> Recorder {
        return Recorder {
            verdict,
            pushes: Mutex::new(Vec::new()),
            upkeeps: Mutex::new(Vec::new()),
            reviews: Mutex::new(Vec::new()),
            trashes: Mutex::new(Vec::new()),
            deletions: Mutex::new(Vec::new()),
        };
    }
}

impl WorkHandlers for Recorder {
    fn push(
        &self,
        items: &[WorkItem],
    ) -> Verdict {
        self.pushes.lock().expect("the control's own list").push(
            items
                .iter()
                .map(|item| {
                    return item.oid.clone();
                })
                .collect(),
        );
        return self.verdict.clone();
    }

    fn maintenance(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        self.upkeeps
            .lock()
            .expect("the control's own list")
            .push(item.repository.clone());
        return self.verdict.clone();
    }

    fn review(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        self.reviews
            .lock()
            .expect("the control's own list")
            .push(item.oid.clone());
        return self.verdict.clone();
    }

    fn trash(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        self.trashes
            .lock()
            .expect("the control's own list")
            .push(item.oid.clone());
        return self.verdict.clone();
    }

    /// A removal hands the path it renamed out of the person's way,
    /// so the record is that path rather than a commit id.
    fn subvolume_delete(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        self.deletions
            .lock()
            .expect("the control's own list")
            .push(item.parent.clone());
        return self.verdict.clone();
    }
}

/// A repository directory standing in for a common Git directory,
/// with a worktree directory beside it.
struct Repo {
    root: PathBuf,
    common: PathBuf,
    worktree: PathBuf,
}

fn repo(name: &str) -> Repo {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(&common).expect("common directory");
    std::fs::create_dir_all(&worktree).expect("worktree directory");
    return Repo {
        root,
        common,
        worktree,
    };
}

fn item(
    repo: &Repo,
    kind: WorkKind,
    oid: &str,
    branch: &str,
) -> WorkItem {
    return WorkItem {
        kind,
        repository: repo.worktree.to_path_buf(),
        git_dir: repo.common.to_path_buf(),
        branch_ref: branch.to_string(),
        oid: oid.to_string(),
        parent: String::new(),
        created: String::from("2026-01-01T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
}

fn enqueue_all(
    repo: &Repo,
    items: &[WorkItem],
) {
    for entry in items {
        enqueue(work_directory(repo.common.as_path()).as_path(), entry).expect("enqueue");
    }
}

fn names(
    repo: &Repo,
    state: &str,
) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(state_directory(
        work_directory(repo.common.as_path()).as_path(),
        state,
    ))
    .map(|listing| {
        return listing
            .flatten()
            .map(|entry| {
                return entry.file_name().to_string_lossy().into_owned();
            })
            .collect();
    })
    .unwrap_or_default();
    found.sort();
    return found;
}

/// The ids of the claimed items;
/// a claim's file name has the id,
/// a generation and a clock reading.
fn claimed_ids(repo: &Repo) -> Vec<String> {
    return names(repo, CLAIMED)
        .iter()
        .map(|name| {
            return id_of_entry(name.as_str()).to_owned();
        })
        .collect();
}

/// Several pending pushes of one branch are one push of the newest commit,
/// and every item is settled as done.
#[test]
fn pending_pushes_of_one_branch_become_one_push() {
    let repo: Repo = repo("work-coalesce");
    let items: Vec<WorkItem> = vec![
        item(&repo, WorkKind::Push, OID, BRANCH),
        item(&repo, WorkKind::Push, OTHER_OID, BRANCH),
    ];
    enqueue_all(&repo, &items);
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain(repo.common.as_path(), &recorder, &ClaimTime::read());
    let pushes = recorder.pushes.lock().expect("the control's own list");
    assert_eq!(pushes.len(), 1, "one push for the branch");
    assert_eq!(
        pushes[0].len(),
        items.len(),
        "the push covers every pending item"
    );
    assert_eq!(names(&repo, DONE).len(), items.len());
    assert!(names(&repo, PENDING).is_empty() && names(&repo, CLAIMED).is_empty());
    remove(repo.root.as_path());
}

/// Pushes of different branches stay separate,
/// and upkeep runs once per repository however many items it has.
#[test]
fn different_branches_push_separately_and_upkeep_runs_once() {
    let repo: Repo = repo("work-branches");
    let other_branch: &str = "refs/heads/other";
    let items: Vec<WorkItem> = vec![
        item(&repo, WorkKind::Push, OID, BRANCH),
        item(&repo, WorkKind::Push, OTHER_OID, other_branch),
        item(&repo, WorkKind::Maintenance, OID, BRANCH),
        item(&repo, WorkKind::Maintenance, OTHER_OID, other_branch),
    ];
    enqueue_all(&repo, &items);
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain(repo.common.as_path(), &recorder, &ClaimTime::read());
    assert_eq!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .len(),
        2
    );
    assert_eq!(
        recorder
            .upkeeps
            .lock()
            .expect("the control's own list")
            .len(),
        1
    );
    assert_eq!(names(&repo, DONE).len(), items.len());
    remove(repo.root.as_path());
}

/// What:
///  More maintenance items than one wave holds,
///  all for one repository,
///  run its upkeep once
///  and settle every item as done.
/// Why:
///  Issue 7315's wave claiming split maintenance items of one repository across waves,
///  so each wave ran the repository's upkeep again.
///  The one run covers every pending item of that repository,
///  so each one is settled done after that run and none is left claimed or pending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// enqueueFiveMaintenancesOfOneRepo(); drain(repo); expect(upkeeps.length).toBe(1); expect(done.length).toBe(5)
/// ```
#[test]
fn upkeep_runs_once_for_more_items_than_one_wave_holds() {
    let repo: Repo = repo("work-upkeep-more-than-one-wave");
    let items: Vec<WorkItem> = (0..5)
        .map(|at| {
            return item(
                &repo,
                WorkKind::Maintenance,
                format!("{at:040x}").as_str(),
                BRANCH,
            );
        })
        .collect();
    enqueue_all(&repo, items.as_slice());
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain(repo.common.as_path(), &recorder, &ClaimTime::read());
    assert_eq!(
        recorder
            .upkeeps
            .lock()
            .expect("the control's own list")
            .len(),
        1,
        "one repository's upkeep runs once however many items one wave holds"
    );
    assert_eq!(
        names(&repo, DONE).len(),
        items.len(),
        "every maintenance item is settled done after the one upkeep ran"
    );
    assert!(
        names(&repo, PENDING).is_empty() && names(&repo, CLAIMED).is_empty(),
        "no maintenance item is left behind"
    );
    remove(repo.root.as_path());
}

/// A failed push is settled as failed and leaves one record that names the branch,
/// the commit and what Git said,
/// shown once.
#[test]
fn a_failed_push_leaves_a_notice_that_is_shown_once() {
    let repo: Repo = repo("work-notice");
    let said: &str = "remote: permission denied";
    enqueue_all(&repo, &[item(&repo, WorkKind::Push, OID, BRANCH)]);
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Failed(said.to_string())),
        &ClaimTime::read(),
    );
    assert_eq!(names(&repo, FAILED).len(), 1);
    let shown: Vec<String> = take_push_failures(repo.common.as_path());
    assert_eq!(
        shown,
        vec![push_failure_text(BRANCH, OID, PushOutcome::Refused, said)]
    );
    assert!(
        take_push_failures(repo.common.as_path()).is_empty(),
        "a notice is shown once"
    );
    remove(repo.root.as_path());
}

/// A later push of the branch that goes through removes the branch's records that nobody has seen yet;
/// another branch's record stays.
#[test]
fn a_later_successful_push_of_the_branch_clears_its_unshown_failure() {
    let repo: Repo = repo("work-notice-cleared");
    let other_branch: &str = "refs/heads/other";
    enqueue_all(
        &repo,
        &[
            item(&repo, WorkKind::Push, OID, BRANCH),
            item(&repo, WorkKind::Push, OTHER_OID, other_branch),
        ],
    );
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Failed(String::from("remote: rejected"))),
        &ClaimTime::read(),
    );
    let third: &str = "fedcba9876543210fedcba9876543210fedcba98";
    enqueue_all(&repo, &[item(&repo, WorkKind::Push, third, BRANCH)]);
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Done),
        &ClaimTime::read(),
    );
    let shown: Vec<String> = take_push_failures(repo.common.as_path());
    assert_eq!(
        shown,
        vec![push_failure_text(
            other_branch,
            OTHER_OID,
            PushOutcome::Refused,
            "remote: rejected"
        )],
        "only the branch that went through is cleared"
    );
    remove(repo.root.as_path());
}

/// A skipped push settles as done,
/// because nothing is left to retry,
/// and leaves a notice that says so;
/// an earlier failure of the branch is still true and stays beside it,
/// where a successful push would have removed it.
#[test]
fn a_skipped_push_leaves_a_notice_and_keeps_an_earlier_failure() {
    let repo: Repo = repo("work-notice-skipped");
    let said: &str = "remote: rejected";
    enqueue_all(&repo, &[item(&repo, WorkKind::Push, OID, BRANCH)]);
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Failed(said.to_string())),
        &ClaimTime::read(),
    );
    let reason: &str = "monochromatic-git-policy-cli: the branch refs/heads/main tracks no remote branch that can be named; skipping auto-push.";
    let skipped: WorkItem = item(&repo, WorkKind::Push, OTHER_OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&skipped));
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Skipped(reason.to_string())),
        &ClaimTime::read(),
    );
    assert_eq!(
        names(&repo, DONE),
        vec![skipped.id()],
        "nothing is left to retry"
    );
    assert!(names(&repo, PENDING).is_empty() && names(&repo, CLAIMED).is_empty());
    let shown: Vec<String> = take_push_failures(repo.common.as_path());
    assert_eq!(shown.len(), 2, "the failure and the skip: {shown:?}");
    assert!(
        shown.contains(&push_failure_text(BRANCH, OID, PushOutcome::Refused, said)),
        "{shown:?}"
    );
    assert!(
        shown.iter().any(|text| {
            return text.contains(reason)
                && text.contains(OTHER_OID)
                && text.contains("was not made");
        }),
        "{shown:?}"
    );
    remove(repo.root.as_path());
}

/// Each review item is its own review (never coalesced),
/// settled as done,
/// and it runs after the pushes of the same round.
#[test]
fn every_review_item_is_reviewed_once_after_the_pushes() {
    let repo: Repo = repo("work-review");
    let items: Vec<WorkItem> = vec![
        item(&repo, WorkKind::Review, OID, BRANCH),
        item(&repo, WorkKind::Review, OTHER_OID, BRANCH),
        item(&repo, WorkKind::Push, OID, BRANCH),
    ];
    enqueue_all(&repo, &items);
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain(repo.common.as_path(), &recorder, &ClaimTime::read());
    let mut reviewed: Vec<String> = recorder
        .reviews
        .lock()
        .expect("the control's own list")
        .clone();
    reviewed.sort();
    let mut expected: Vec<String> = vec![OID.to_string(), OTHER_OID.to_string()];
    expected.sort();
    assert_eq!(reviewed, expected);
    assert_eq!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .len(),
        1
    );
    assert_eq!(names(&repo, DONE).len(), items.len());
    assert!(names(&repo, PENDING).is_empty() && names(&repo, CLAIMED).is_empty());
    remove(repo.root.as_path());
}

/// A review that fails is settled as failed (a plain record),
/// leaves no notice for the person,
/// and is not run again.
#[test]
fn a_failed_review_is_a_plain_record_not_a_stuck_item() {
    let repo: Repo = repo("work-review-failed");
    let review: WorkItem = item(&repo, WorkKind::Review, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&review));
    let recorder: Recorder =
        Recorder::answering(Verdict::Failed("the log could not be written".to_string()));
    drain(repo.common.as_path(), &recorder, &ClaimTime::read());
    assert_eq!(names(&repo, FAILED), vec![review.id()]);
    assert!(names(&repo, PENDING).is_empty() && names(&repo, CLAIMED).is_empty());
    assert!(
        take_push_failures(repo.common.as_path()).is_empty(),
        "a shadow review never nags the person"
    );
    drain(repo.common.as_path(), &recorder, &ClaimTime::read());
    assert_eq!(
        recorder
            .reviews
            .lock()
            .expect("the control's own list")
            .len(),
        1,
        "a failed review is not retried"
    );
    remove(repo.root.as_path());
}

/// An item whose fields do not fit this repository is failed without running anything.
#[test]
fn an_item_for_another_repository_or_with_a_bad_reference_is_refused() {
    let repo: Repo = repo("work-refused");
    let elsewhere: WorkItem = WorkItem {
        git_dir: repo.root.join("elsewhere"),
        transport: false,
        ..item(&repo, WorkKind::Push, OID, BRANCH)
    };
    let bad_reference: WorkItem = item(&repo, WorkKind::Push, OTHER_OID, "refs/heads/a b");
    for refused in [&elsewhere, &bad_reference] {
        assert!(
            !is_acceptable(refused, repo.common.as_path()),
            "{refused:?}"
        );
    }
    assert!(is_acceptable(
        &item(&repo, WorkKind::Push, OID, BRANCH),
        repo.common.as_path()
    ));
    enqueue_all(&repo, &[elsewhere, bad_reference]);
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain(repo.common.as_path(), &recorder, &ClaimTime::read());
    assert!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .is_empty()
    );
    assert_eq!(names(&repo, FAILED).len(), 2);
    remove(repo.root.as_path());
}

/// A claim a service left when it died is run again by the next service's drain once its lease is over,
/// not before:
/// the holder may be alive beside the new instance.
/// The drain says how long to wait,
/// so the service looks again then.
#[test]
fn a_claim_left_by_an_earlier_service_is_run_again_when_its_lease_is_over() {
    let repo: Repo = repo("work-lease");
    let stuck: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&stuck));
    let work_dir: PathBuf = work_directory(repo.common.as_path());
    let started: ClaimTime = ClaimTime::read();
    // The earlier service claims it and dies.
    assert!(
        claim_next_of(work_dir.as_path(), &started, SERVICE_KINDS)
            .expect("claim")
            .is_some()
    );
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    let asked: Option<Duration> = drain(repo.common.as_path(), &recorder, &started);
    assert!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .is_empty(),
        "the holder may be alive, so its claim is left to it"
    );
    assert_eq!(names(&repo, CLAIMED).len(), 1);
    let wait: Duration = asked.expect("the drain says when to look again");
    assert!(wait > Duration::ZERO && wait <= CLAIM_LEASE, "{wait:?}");
    let after: Option<Duration> = drain(
        repo.common.as_path(),
        &recorder,
        &started.advanced(CLAIM_LEASE + Duration::from_secs(1)),
    );
    assert_eq!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .len(),
        1,
        "a claim whose lease is over runs again"
    );
    assert_eq!(names(&repo, DONE), vec![stuck.id()]);
    assert!(names(&repo, CLAIMED).is_empty());
    assert_eq!(after, None, "nothing is left to wait for");
    remove(repo.root.as_path());
}

/// The bound on a push the controls below hold open:
/// a failing run's way out of the wait,
/// and never how long a passing one waits.
const GATE_CEILING: Duration = Duration::from_secs(30);

/// What:
///  Lets the held push go however the control ends.
/// Why:
///   A control that fails before it lets the push go otherwise leaves the scope joining a holder that waits out
/// `GATE_CEILING`,
/// so the failure would take thirty seconds to report.
struct LetGo<'gate>(&'gate std::sync::mpsc::Sender<()>);

impl Drop for LetGo<'_> {
    /// Let the push go.
    fn drop(&mut self) {
        let _sent = self.0.send(());
    }
}

/// A handler that holds its push open until the test lets it go,
/// and says when the push began;
/// the other handler of a pair drains the same directory meanwhile.
struct Gate {
    began: std::sync::mpsc::Sender<()>,
    release: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    pushes: std::sync::atomic::AtomicUsize,
}

impl WorkHandlers for Gate {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        self.pushes
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.began.send(()).expect("the test is listening");
        // The bound only ends a failing run.
        let _released = self
            .release
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .recv_timeout(GATE_CEILING);
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }
}

/// A restarted service that drains while the instance it replaces is still in a slow push leaves that push's claim alone for
/// as long as the holder renews it,
/// however many leases the push outlasts;
/// the push runs once and the holder settles it.
/// The renewal is driven by the control and the clocks are readings it makes,
/// so the host's scheduling decides nothing:
/// the holder renews at every third of the lease while twelve thirds pass,
/// and the second instance reads a clock four leases on.
#[test]
fn a_drain_beside_a_slow_push_leaves_its_claim_alone() {
    let repo: Repo = repo("work-overlap");
    let slow: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&slow));
    let lease: Duration = CLAIM_LEASE;
    let (began, began_receiver) = std::sync::mpsc::channel();
    let (release, release_receiver) = std::sync::mpsc::channel();
    let dying: Gate = Gate {
        began,
        release: std::sync::Mutex::new(release_receiver),
        pushes: std::sync::atomic::AtomicUsize::new(0),
    };
    let restarted: Recorder = Recorder::answering(Verdict::Done);
    let driver: DrivenRenewal = DrivenRenewal::default();
    let wait: Option<Duration> = std::thread::scope(|scope| {
        let holder = scope.spawn(|| {
            drain_with_renewal(
                repo.common.as_path(),
                &dying,
                &ClaimTime::read(),
                lease,
                Renewal::Driven(&driver),
            );
        });
        let letting_go: LetGo<'_> = LetGo(&release);
        began_receiver
            .recv_timeout(Duration::from_secs(60))
            .expect("the push began");
        // Four leases pass while the push runs; only a renewing holder keeps its claim through them.
        for third in 1..=(4 * RENEWALS_PER_LEASE) {
            assert!(
                driver.renew(&ClaimTime::read().advanced(lease / RENEWALS_PER_LEASE * third)),
                "the drain registered its claims"
            );
        }
        let later: ClaimTime = ClaimTime::read().advanced(lease * 4);
        let wait: Option<Duration> =
            drain_with_lease(repo.common.as_path(), &restarted, &later, lease);
        release.send(()).expect("the push is waiting");
        drop(letting_go);
        holder.join().expect("the first instance finished");
        return wait;
    });
    assert!(
        restarted
            .pushes
            .lock()
            .expect("the control's own list")
            .is_empty(),
        "the second instance did not run the item the first is running"
    );
    assert!(
        wait.is_some(),
        "it was told to look again when the claim's lease would be over"
    );
    assert_eq!(dying.pushes.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(
        names(&repo, DONE),
        vec![slow.id()],
        "the holder settled its own claim"
    );
    assert!(names(&repo, CLAIMED).is_empty() && names(&repo, PENDING).is_empty());
    remove(repo.root.as_path());
}

/// Without a renewal,
/// the same four leases are enough for the second instance to take the item and run it:
/// this is what the control above keeps from happening,
/// and the reason it renews.
#[test]
fn a_holder_that_does_not_renew_loses_its_claim_to_the_next_instance() {
    let repo: Repo = repo("work-no-renewal");
    let slow: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&slow));
    let lease: Duration = CLAIM_LEASE;
    let (began, began_receiver) = std::sync::mpsc::channel();
    let (release, release_receiver) = std::sync::mpsc::channel();
    let dying: Gate = Gate {
        began,
        release: std::sync::Mutex::new(release_receiver),
        pushes: std::sync::atomic::AtomicUsize::new(0),
    };
    let restarted: Recorder = Recorder::answering(Verdict::Done);
    let driver: DrivenRenewal = DrivenRenewal::default();
    std::thread::scope(|scope| {
        let holder = scope.spawn(|| {
            drain_with_renewal(
                repo.common.as_path(),
                &dying,
                &ClaimTime::read(),
                lease,
                Renewal::Driven(&driver),
            );
        });
        began_receiver
            .recv_timeout(Duration::from_secs(60))
            .expect("the push began");
        let later: ClaimTime = ClaimTime::read().advanced(lease * 4);
        drain_with_lease(repo.common.as_path(), &restarted, &later, lease);
        release.send(()).expect("the push is waiting");
        holder.join().expect("the first instance finished");
    });
    assert_eq!(
        restarted
            .pushes
            .lock()
            .expect("the control's own list")
            .len(),
        1,
        "the lease ran out, so the second instance ran the item"
    );
    remove(repo.root.as_path());
}

/// A push that every try of was cut short by a stopped service is given up by recovery with nothing having said why,
/// so the drain leaves the notice for it;
/// an item that still has tries is simply run again.
#[test]
fn a_push_given_up_by_recovery_leaves_a_notice() {
    let repo: Repo = repo("work-given-up");
    let abandoned: WorkItem = WorkItem {
        tries: MAX_TRIES - 1,
        transport: false,
        ..item(&repo, WorkKind::Push, OID, BRANCH)
    };
    enqueue_all(&repo, std::slice::from_ref(&abandoned));
    let started: ClaimTime = ClaimTime::read();
    assert!(
        claim_next_of(
            work_directory(repo.common.as_path()).as_path(),
            &started,
            SERVICE_KINDS
        )
        .expect("claim")
        .is_some()
    );
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain(
        repo.common.as_path(),
        &recorder,
        &started.advanced(CLAIM_LEASE + Duration::from_secs(1)),
    );
    assert!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .is_empty(),
        "the push is not run again"
    );
    assert_eq!(names(&repo, FAILED), vec![abandoned.id()]);
    let shown: Vec<String> = take_push_failures(repo.common.as_path());
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(
        shown[0].contains(OID) && shown[0].contains("gave up") && shown[0].contains("branch main"),
        "{shown:?}"
    );
    remove(repo.root.as_path());
}

/// A skip with nothing to say settles as done and leaves no notice,
/// but it is not a successful push:
/// an earlier failure of the branch stays.
#[test]
fn a_silent_skip_keeps_an_earlier_failure_and_adds_no_notice() {
    let repo: Repo = repo("work-silent-skip");
    let said: &str = "remote: rejected";
    enqueue_all(&repo, &[item(&repo, WorkKind::Push, OID, BRANCH)]);
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Failed(said.to_string())),
        &ClaimTime::read(),
    );
    let skipped: WorkItem = item(&repo, WorkKind::Push, OTHER_OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&skipped));
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Skipped(String::new())),
        &ClaimTime::read(),
    );
    assert_eq!(names(&repo, DONE), vec![skipped.id()]);
    assert_eq!(
        take_push_failures(repo.common.as_path()),
        vec![push_failure_text(BRANCH, OID, PushOutcome::Refused, said)]
    );
    remove(repo.root.as_path());
}

/// What:
///  A skip whose notice cannot be written is not settled either way:
///  its claim is left to its lease.
/// Why:
///  Nothing scans the `failed` records,
/// so settling as failed would end the work with its reason said to nobody;
/// a settled `done` would say the person was told.
/// The claim is what makes the next look work the skip out again and record it then,
/// and the words the failed write refused are in the journal.
#[test]
fn a_skip_whose_notice_cannot_be_written_leaves_its_item_to_its_lease() {
    let repo: Repo = repo("work-skip-unrecorded");
    let skipped: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&skipped));
    // A file where the notice directory must be makes writing any notice fail.
    std::fs::write(
        repo.common
            .join("monochromatic-git-policy-cli")
            .join("notices"),
        "in the way",
    )
    .expect("blocker");
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Skipped(String::from(
            "monochromatic-git-policy-cli: nothing to push to.",
        ))),
        &ClaimTime::read(),
    );
    assert!(
        names(&repo, DONE).is_empty(),
        "a skip nothing recorded is settled as done"
    );
    assert!(
        names(&repo, FAILED).is_empty(),
        "a skip nothing recorded is settled as failed, and nothing tries it again"
    );
    let claimed: Vec<String> = names(&repo, CLAIMED);
    assert!(
        claimed.iter().any(|name| {
            return name.contains(skipped.id().as_str());
        }),
        "no claim is left, so nothing works the skip out again: {claimed:?}"
    );
    remove(repo.root.as_path());
}

/// A linked worktree's Git directory,
/// whose `commondir` file names the repository's common directory the way Git writes it.
fn linked_git_dir(repo: &Repo) -> PathBuf {
    let linked: PathBuf = repo.common.join("worktrees").join("w");
    std::fs::create_dir_all(&linked).expect("linked git directory");
    std::fs::write(linked.join("commondir"), "../..\n").expect("commondir");
    return linked;
}

/// Marks the common directory as the one of a bare repository,
/// the way `git clone --bare` writes it.
fn make_bare(repo: &Repo) {
    std::fs::write(repo.common.join("config"), "[core]\n\tbare = true\n").expect("config");
}

/// Records the releases before one service per worktree left in the common directory are run by the instance of a linked
///  worktree of a bare repository,
/// which has no main worktree whose instance would run them.
#[test]
fn a_linked_worktrees_wake_drains_the_records_left_in_the_common_directory_of_a_bare_repository() {
    let repo: Repo = repo("work-common-legacy");
    make_bare(&repo);
    let legacy: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&legacy));
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain_common_records(
        linked_git_dir(&repo).as_path(),
        &recorder,
        &ClaimTime::read(),
    );
    assert_eq!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .len(),
        1,
        "the legacy push ran"
    );
    assert_eq!(names(&repo, DONE), vec![legacy.id()]);
    remove(repo.root.as_path());
}

/// A claim in the common directory of a bare repository is only taken back after its lease:
/// another linked worktree's instance may be running it.
#[test]
fn a_claim_in_the_common_directory_is_taken_back_only_after_its_lease() {
    let repo: Repo = repo("work-common-lease");
    make_bare(&repo);
    let held: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&held));
    let work_dir: PathBuf = work_directory(repo.common.as_path());
    let now: ClaimTime = ClaimTime::read();
    assert!(
        claim_next_of(work_dir.as_path(), &now, SERVICE_KINDS)
            .expect("claim")
            .is_some()
    );
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain_common_records(linked_git_dir(&repo).as_path(), &recorder, &now);
    assert!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .is_empty(),
        "a live claim is left to its holder"
    );
    assert_eq!(claimed_ids(&repo), vec![held.id()]);
    drain_common_records(
        linked_git_dir(&repo).as_path(),
        &recorder,
        &now.advanced(CLAIM_LEASE + Duration::from_secs(1)),
    );
    assert_eq!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .len(),
        1,
        "an expired claim runs again"
    );
    assert_eq!(names(&repo, DONE), vec![held.id()]);
    remove(repo.root.as_path());
}

/// The main worktree's instance drains the common directory as its own,
/// so a wake from it adds nothing here.
#[test]
fn the_common_directory_is_not_drained_twice_from_the_main_worktree() {
    let repo: Repo = repo("work-common-main");
    enqueue_all(&repo, &[item(&repo, WorkKind::Push, OID, BRANCH)]);
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain_common_records(repo.common.as_path(), &recorder, &ClaimTime::read());
    assert!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .is_empty()
    );
    assert_eq!(names(&repo, PENDING).len(), 1);
    remove(repo.root.as_path());
}

/// A repository with a main worktree keeps its common directory for the main worktree's instance,
/// which has its own records there:
/// a linked worktree's instance neither runs them nor takes back a claim the main instance holds,
/// however old.
#[test]
fn a_linked_worktrees_wake_leaves_the_common_directory_of_a_repository_with_a_main_worktree_alone()
{
    let repo: Repo = repo("work-common-main-owned");
    let pending: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    let held: WorkItem = item(&repo, WorkKind::Push, OTHER_OID, "refs/heads/other");
    enqueue_all(&repo, std::slice::from_ref(&held));
    let work_dir: PathBuf = work_directory(repo.common.as_path());
    let now: ClaimTime = ClaimTime::read();
    assert!(
        claim_next_of(work_dir.as_path(), &now, SERVICE_KINDS)
            .expect("claim")
            .is_some(),
        "the main instance holds one item"
    );
    enqueue_all(&repo, std::slice::from_ref(&pending));
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    let after_the_lease: ClaimTime = now.advanced(CLAIM_LEASE + Duration::from_secs(1));
    drain_common_records(linked_git_dir(&repo).as_path(), &recorder, &after_the_lease);
    assert!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .is_empty(),
        "the main worktree's records are not run by a linked instance"
    );
    assert_eq!(names(&repo, PENDING), vec![pending.id()]);
    assert_eq!(claimed_ids(&repo), vec![held.id()]);
    remove(repo.root.as_path());
}

/// The common directory of a bare repository is shared by its linked instances,
/// so its own drain does not take back a claim at once either;
/// only the lease does.
#[test]
fn a_bare_repositorys_common_directory_is_not_drained_with_the_claims_of_a_live_instance_taken_back()
 {
    let repo: Repo = repo("work-bare-own");
    make_bare(&repo);
    let held: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&held));
    let work_dir: PathBuf = work_directory(repo.common.as_path());
    let now: ClaimTime = ClaimTime::read();
    assert!(
        claim_next_of(work_dir.as_path(), &now, SERVICE_KINDS)
            .expect("claim")
            .is_some()
    );
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain(repo.common.as_path(), &recorder, &now);
    assert!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .is_empty(),
        "a live claim is left to its holder"
    );
    assert_eq!(claimed_ids(&repo), vec![held.id()]);
    drain(
        repo.common.as_path(),
        &recorder,
        &now.advanced(CLAIM_LEASE + Duration::from_secs(1)),
    );
    assert_eq!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .len(),
        1,
        "an expired claim runs again"
    );
    remove(repo.root.as_path());
}

/// Only `core.bare` of the common file makes a directory bare,
/// in Git's boolean spellings.
#[test]
fn a_common_directory_is_bare_only_when_its_config_says_so() {
    let repo: Repo = repo("work-bare-spellings");
    assert!(
        !is_bare_common_directory(repo.common.as_path()),
        "no config file"
    );
    for (text, expected) in [
        ("[core]\n\tbare = true\n", true),
        ("[Core]\n\tBare = yes\n", true),
        ("[core]\n\tbare\n", true),
        ("[core]\n\tbare = false\n", false),
        ("[core]\n\tbare = true\n\tbare = false\n", false),
        ("[core]\n\tfilemode = true\n", false),
        ("not a config file", false),
    ] {
        std::fs::write(repo.common.join("config"), text).expect("config");
        assert_eq!(
            is_bare_common_directory(repo.common.as_path()),
            expected,
            "{text:?}"
        );
    }
    remove(repo.root.as_path());
}

/// With `extensions.worktreeConfig` on,
/// Git reads `core.bare` from the common directory's `config.worktree` after its `config`
///  (checked by hand with Git 2.56.0:
/// `git rev-parse --is-bare-repository` prints `true` for a bare repository whose `config`
///  has no `core.bare` and whose `config.worktree` has it),
/// so that spelling makes the directory bare too,
/// and the last of the two files decides.
/// Without the extension Git does not read the file,
/// and neither does this reader.
#[test]
fn a_common_directory_is_bare_when_config_worktree_says_so_and_the_extension_is_on() {
    let repo: Repo = repo("work-bare-worktree-config");
    let enabled: &str =
        "[core]\n\trepositoryformatversion = 0\n[extensions]\n\tworktreeConfig = true\n";
    for (config, worktree, expected) in [
        (enabled, "[core]\n\tbare = true\n", true),
        (enabled, "[core]\n\tbare = false\n", false),
        (
            "[core]\n\trepositoryformatversion = 0\n\tbare = true\n[extensions]\n\tworktreeConfig = true\n",
            "[core]\n\tbare = false\n",
            false,
        ),
        (
            "[core]\n\trepositoryformatversion = 0\n\tbare = false\n[extensions]\n\tworktreeConfig = true\n",
            "[core]\n\tbare = true\n",
            true,
        ),
        (
            "[core]\n\trepositoryformatversion = 0\n",
            "[core]\n\tbare = true\n",
            false,
        ),
        (
            "[core]\n\trepositoryformatversion = 0\n[extensions]\n\tworktreeConfig = false\n",
            "[core]\n\tbare = true\n",
            false,
        ),
        (
            "[extensions]\n\tworktreeConfig = true\n",
            "[core]\n\tbare = true\n",
            false,
        ),
        (enabled, "not a config file", false),
    ] {
        std::fs::write(repo.common.join("config"), config).expect("config");
        std::fs::write(repo.common.join("config.worktree"), worktree).expect("config.worktree");
        assert_eq!(
            is_bare_common_directory(repo.common.as_path()),
            expected,
            "{config:?} then {worktree:?}"
        );
    }
    remove(repo.root.as_path());
}

/// The records a bare repository's earlier releases left are run by a linked instance when only `config.worktree` says bare.
#[test]
fn a_linked_worktrees_wake_drains_the_records_of_a_bare_repository_that_says_bare_in_config_worktree()
 {
    let repo: Repo = repo("work-common-legacy-worktree-config");
    std::fs::write(
        repo.common.join("config"),
        "[core]\n\trepositoryformatversion = 0\n[extensions]\n\tworktreeConfig = true\n",
    )
    .expect("config");
    std::fs::write(
        repo.common.join("config.worktree"),
        "[core]\n\tbare = true\n",
    )
    .expect("config.worktree");
    let legacy: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&legacy));
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    drain_common_records(
        linked_git_dir(&repo).as_path(),
        &recorder,
        &ClaimTime::read(),
    );
    assert_eq!(
        recorder
            .pushes
            .lock()
            .expect("the control's own list")
            .len(),
        1,
        "the legacy push ran"
    );
    assert_eq!(names(&repo, DONE), vec![legacy.id()]);
    remove(repo.root.as_path());
}

/// Handlers whose push waits until every claim of the round has been renewed,
/// which only a running renewal does.
struct RenewalProbe {
    work_dir: PathBuf,
    ids: Vec<String>,
    renewed: Mutex<Vec<bool>>,
}

impl RenewalProbe {
    /// The file name each of the round's claims has now;
    /// nothing for a claim that was settled by an earlier push of the round.
    fn names_now(&self) -> Vec<Option<String>> {
        return self
            .ids
            .iter()
            .map(|id| {
                return find_claim(self.work_dir.as_path(), id.as_str()).map(|path| {
                    return path
                        .file_name()
                        .map(|name| {
                            return name.to_string_lossy().into_owned();
                        })
                        .unwrap_or_default();
                });
            })
            .collect();
    }
}

impl WorkHandlers for RenewalProbe {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        let first: Vec<Option<String>> = self.names_now();
        // The bound only ends a failing run: a passing run leaves this loop as soon as the renewal has renamed every claim.
        let bound: std::time::Instant =
            std::time::Instant::now() + std::time::Duration::from_secs(20);
        let all_renewed = || -> bool {
            return self.names_now().iter().zip(&first).all(|(now, before)| {
                return now.is_none() || now != before;
            });
        };
        while !all_renewed() && std::time::Instant::now() < bound {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        self.renewed
            .lock()
            .expect("the control's own list")
            .push(all_renewed());
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }
}

/// A drain renews every claim it holds while it runs the first push,
/// including the claim of an item that waits behind it,
/// so none of them looks abandoned to another instance however long the push takes.
#[test]
fn a_drain_renews_the_claims_it_holds_while_it_works() {
    let repo: Repo = repo("work-renewal");
    make_bare(&repo);
    let items: Vec<WorkItem> = vec![
        item(&repo, WorkKind::Push, OID, BRANCH),
        item(&repo, WorkKind::Push, OTHER_OID, "refs/heads/other"),
    ];
    enqueue_all(&repo, &items);
    let lease: Duration = Duration::from_millis(300);
    let probe: RenewalProbe = RenewalProbe {
        work_dir: work_directory(repo.common.as_path()),
        ids: items.iter().map(WorkItem::id).collect(),
        renewed: Mutex::new(Vec::new()),
    };
    drain_common_records_with_lease(
        linked_git_dir(&repo).as_path(),
        &probe,
        &ClaimTime::read(),
        lease,
    );
    let renewed: Vec<bool> = probe
        .renewed
        .lock()
        .expect("the control's own list")
        .clone();
    assert_eq!(
        renewed,
        vec![true; renewed.len()],
        "every claim was renewed during the first push"
    );
    assert_eq!(renewed.len(), items.len(), "one push per branch ran");
    assert_eq!(names(&repo, DONE).len(), items.len());
    remove(repo.root.as_path());
}

/// A handler whose first push is the moment another instance takes over every claim of the directory,
/// and that waits for this instance's renewal to notice.
struct TakenOver<'a> {
    work_dir: PathBuf,
    lease: Duration,
    pushed: Mutex<Vec<String>>,
    /// The renewal of the drain under test,
    /// driven once the other instance has taken the claims;
    /// none when the control is of a holder whose renewal has not run.
    renewal: Option<&'a DrivenRenewal>,
}

impl WorkHandlers for TakenOver<'_> {
    fn push(
        &self,
        items: &[WorkItem],
    ) -> Verdict {
        let first: bool = self
            .pushed
            .lock()
            .expect("the control's own list")
            .is_empty();
        self.pushed
            .lock()
            .expect("the control's own list")
            .extend(items.iter().map(|item| {
                return item.oid.clone();
            }));
        if first {
            // The other instance reads the clocks a long time on, so every claim of this one is over its lease; this instance
            //  renews every third of the lease, and one renewal is all it takes to find its claims gone.
            let far_on: ClaimTime = ClaimTime::read().advanced(Duration::from_secs(3600));
            assert_eq!(
                requeue_expired(self.work_dir.as_path(), &far_on, self.lease, MAX_TRIES),
                2,
                "both claims were taken over"
            );
            if let Some(driver) = self.renewal {
                assert!(
                    driver.renew(&ClaimTime::read()),
                    "the drain registered its claims"
                );
            }
        }
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }
}

/// A claim that another instance took over while an earlier push of the round ran is not run from this instance's old claim:
/// the item is claimed again and run once from the new claim,
/// and the first push settles nothing of it.
/// The renewal that finds the claims gone is driven by the control,
/// so no wait decides the result.
/// What the drain does not fix is the order two branches are pushed in:
/// the pushes of different branches of one work directory run beside each other
/// (`service_work_items_side_by_side.rs`),
/// so this control counts the pushes each branch got rather than the order they came in.
#[test]
fn a_claim_taken_over_before_its_push_is_not_run_from_the_old_claim() {
    let repo: Repo = repo("work-taken-over");
    let first: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    let second: WorkItem = item(&repo, WorkKind::Push, OTHER_OID, "refs/heads/other");
    enqueue_all(&repo, &[first.clone(), second.clone()]);
    let lease: Duration = Duration::from_millis(300);
    let driver: DrivenRenewal = DrivenRenewal::default();
    let handlers: TakenOver = TakenOver {
        work_dir: work_directory(repo.common.as_path()),
        lease,
        pushed: Mutex::new(Vec::new()),
        renewal: Some(&driver),
    };
    drain_with_renewal(
        repo.common.as_path(),
        &handlers,
        &ClaimTime::read(),
        lease,
        Renewal::Driven(&driver),
    );
    // Run from the old claims, the round pushes both branches, then both again from the claims it took back.
    let mut pushed: Vec<String> = handlers
        .pushed
        .lock()
        .expect("the control's own list")
        .clone();
    pushed.sort();
    let mut once_each: Vec<String> = vec![OID.to_string(), OTHER_OID.to_string()];
    once_each.sort();
    let mut twice_each: Vec<String> = once_each.iter().chain(once_each.iter()).cloned().collect();
    twice_each.sort();
    assert_eq!(
        pushed, twice_each,
        "each branch was pushed from its old claim and again from the claim this instance took back"
    );
    let mut done: Vec<String> = names(&repo, DONE);
    done.sort();
    let mut expected: Vec<String> = vec![first.id(), second.id()];
    expected.sort();
    assert_eq!(done, expected, "both settle once, from their new claims");
    assert!(names(&repo, PENDING).is_empty() && names(&repo, CLAIMED).is_empty());
    remove(repo.root.as_path());
}

/// A holder whose renewal has not run since another instance took its claims still does not run an item from a claim that is
/// no longer its own:
/// it looks at the claim's file just before it acts.
/// Before,
/// only a renewal that had found the claim gone stopped it,
/// and the renewal of a starved holder is the one that is late.
#[test]
fn a_claim_taken_over_when_no_renewal_has_run_is_not_run_from_the_old_claim() {
    let repo: Repo = repo("work-taken-over-late");
    let first: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    let second: WorkItem = item(&repo, WorkKind::Push, OTHER_OID, "refs/heads/other");
    enqueue_all(&repo, &[first.clone(), second.clone()]);
    let lease: Duration = Duration::from_millis(300);
    let driver: DrivenRenewal = DrivenRenewal::default();
    let handlers: TakenOver = TakenOver {
        work_dir: work_directory(repo.common.as_path()),
        lease,
        pushed: Mutex::new(Vec::new()),
        renewal: None,
    };
    drain_with_renewal(
        repo.common.as_path(),
        &handlers,
        &ClaimTime::read(),
        lease,
        Renewal::Driven(&driver),
    );
    // The pushes of different branches run beside each other, so what is asserted is how often each branch was pushed:
    //  once from its old claim and once from the claim this instance took back.
    let mut pushed: Vec<String> = handlers
        .pushed
        .lock()
        .expect("the control's own list")
        .clone();
    pushed.sort();
    let mut once_each: Vec<String> = vec![OID.to_string(), OTHER_OID.to_string()];
    once_each.sort();
    let mut twice_each: Vec<String> = once_each.iter().chain(once_each.iter()).cloned().collect();
    twice_each.sort();
    assert_eq!(
        pushed, twice_each,
        "each branch was pushed from its old claim and again from the claim this instance took back"
    );
    let mut done: Vec<String> = names(&repo, DONE);
    done.sort();
    let mut expected: Vec<String> = vec![first.id(), second.id()];
    expected.sort();
    assert_eq!(done, expected);
    remove(repo.root.as_path());
}

/// The credential a wake brought is held for that repository only,
/// in the copy of the handlers made for its round;
/// the handlers the service keeps never hold one.
#[test]
fn the_review_key_is_held_per_repository_in_the_round_copy_only() {
    let handlers: GitHandlers = GitHandlers::new_for_a_test(crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context());
    let first: PathBuf = PathBuf::from("/srv/one/.git");
    let second: PathBuf = PathBuf::from("/srv/two/.git");
    let key: ReviewKey = ReviewKey::new("test-key-not-a-secret").expect("a key");
    assert_eq!(handlers.review_key_of(first.as_path()), None);
    let round: GitHandlers = handlers.for_round(std::collections::HashMap::from([(
        first.clone(),
        key.clone(),
    )]));
    assert_eq!(round.review_key_of(first.as_path()), Some(key));
    assert_eq!(
        round.review_key_of(second.as_path()),
        None,
        "another repository does not see it"
    );
    assert_eq!(
        handlers.review_key_of(first.as_path()),
        None,
        "the handlers the service keeps hold none"
    );
}

/// A round keeps a wake's credential only for itself:
/// nothing of it is left in the service's handlers afterwards,
/// for the repository that brought it or any other,
/// and a repeated directory is drained once.
#[test]
fn a_round_leaves_no_credential_in_the_handlers() {
    let first: Repo = repo("work-round");
    let second: Repo = repo("work-round-other");
    let handlers: GitHandlers = GitHandlers::new_for_a_test(crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context());
    let key: ReviewKey = ReviewKey::new("test-key-not-a-secret").expect("a key");
    let wakes: Vec<Wake> = vec![
        (first.common.clone(), Some(key.clone())),
        (first.common.clone(), None),
        (second.common.clone(), Some(key)),
    ];
    run_round(
        wakes,
        &handlers,
        &mut PushRetries::with_first_pause(FIRST_PAUSE),
        &ClaimTime::read(),
    );
    assert_eq!(handlers.review_key_of(first.common.as_path()), None);
    assert_eq!(handlers.review_key_of(second.common.as_path()), None);
    remove(first.root.as_path());
    remove(second.root.as_path());
}

/// A review runs end to end through the real handlers with the context the service really has,
/// which names no repository:
/// the work item is claimed,
/// the commit is read with real Git (the patch,
/// and the file texts through a Git command that takes input),
/// the loopback gateway is asked with the key from the wake,
/// and the entry is appended.
/// The lane is what claims a review in the service,
/// beside the round that serves the pushes
/// (`service_work_slow_lane.rs`),
/// so the lane is what this control drives.
#[test]
fn a_review_runs_through_the_real_handlers_in_a_service_context() {
    // What:     `static OWN` is one `Containment`, the one-job-at-a-time runner this control's reviews take a job of,
    //           and only this control's.
    // Why:      `crate::reviewing_landed_commits_against_standards::running_a_review_end_to_end::RUNNER` is the service's one runner for the whole process, and a runner
    //           answers every caller but one `Contained::Busy`; a crate's tests run as threads of one process, so a
    //           review here would refuse another control's review (issue 6500).
    // Gotcha:   a `static` is not per thread and not per call: it is shared by every call of the one function that
    //           declares it, which is why each control declares its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own: Containment = containment();  // one per test, never a module-level singleton
    // ```
    static OWN: crate::reviewing_landed_commits_against_standards::standards_review_run_containment::Containment =
        crate::reviewing_landed_commits_against_standards::standards_review_run_containment::Containment::new();
    use crate::reviewing_landed_commits_against_standards::standards_review_mock::{
        Answer,
        Mock,
        http_reply,
    };
    use crate::reviewing_landed_commits_against_standards::which_commits_get_a_review::{
        TRACKED_LOG_RELATIVE,
        shared_log_path,
    };
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
    const SECRET: &str = "test-key-not-a-secret";
    const ANSWER: &str =
        r#"{"answers":[{"choice":"no","probabilities":[{"value":"no","probability":1}]}]}"#;
    let parent: PathBuf = fixture("work-real-review");
    let root: PathBuf = repository(parent.as_path(), "repo");
    let log: PathBuf = root.join(TRACKED_LOG_RELATIVE);
    std::fs::create_dir_all(log.parent().expect("parent")).expect("directories");
    std::fs::write(log.as_path(), "# Log\n").expect("log");
    std::fs::create_dir_all(root.join("src")).expect("source directory");
    std::fs::write(root.join("src/a.ts"), "export const a = 1\n").expect("code");
    git(
        root.as_path(),
        &["add", "--", TRACKED_LOG_RELATIVE, "src/a.ts"],
    );
    git(
        root.as_path(),
        &["commit", "--quiet", "--message=feat(a): add a"],
    );
    let common: PathBuf = root.join(".git");
    let review: WorkItem = WorkItem {
        kind: WorkKind::Review,
        repository: root.to_path_buf(),
        git_dir: common.to_path_buf(),
        branch_ref: BRANCH.to_string(),
        oid: git_text(root.as_path(), &["rev-parse", "HEAD"]),
        parent: String::new(),
        created: String::from("2026-01-01T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    enqueue(work_directory(common.as_path()).as_path(), &review).expect("enqueue");
    let mock: Mock = Mock::start(Answer::Bytes(http_reply("200 OK", ANSWER)));
    // The service's own context: no repository is named, because one service serves many.
    let service_context: GitContext = GitContext {
        common_dir: None,
        ..git_context()
    };
    let handlers: GitHandlers = GitHandlers::new_for_a_test(service_context)
        .with_review_endpoint(mock.url.as_str())
        .with_review_runner(&OWN);
    let lane_handlers: GitHandlers = handlers.for_round(std::collections::HashMap::from([(
        common.clone(),
        ReviewKey::new(SECRET).expect("the key this control serves with"),
    )]));
    let _left: Option<Duration> = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_slow_lane_waited::drain_the_slow_work_awaiting(
            common.as_path(),
            &lane_handlers,
            crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
            TheHostOfABatch::TheMachinesOwn,
        ),
    );
    let seen: String = mock.finish().seen.to_ascii_lowercase();
    let settled = |state: &str| -> Vec<String> {
        return std::fs::read_dir(state_directory(
            work_directory(common.as_path()).as_path(),
            state,
        ))
        .map(|listing| {
            return listing
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        })
        .unwrap_or_default();
    };
    assert_eq!(
        settled(FAILED),
        Vec::<String>::new(),
        "the review must not fail"
    );
    assert_eq!(settled(DONE), vec![review.id()]);
    assert!(
        seen.contains(&format!("authorization: bearer {SECRET}\r\n")),
        "{seen}"
    );
    assert!(
        seen.contains("src/a.ts"),
        "the request carries the changed file"
    );
    let written: String =
        std::fs::read_to_string(shared_log_path(common.as_path())).expect("the live log");
    assert!(
        written.starts_with("\n- Date:\n") && written.contains("cost_verdict: no"),
        "{written}"
    );
    assert!(!written.contains(SECRET));
    assert_eq!(
        std::fs::read_to_string(log.as_path()).expect("tracked log"),
        "# Log\n",
        "the tracked log is never written"
    );
    remove(parent.as_path());
}

/// The `message` of the first captured entry that starts with `start`.
fn entry_starting<'a>(
    entries: &'a [crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured],
    start: &str,
) -> &'a crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured{
    return entries
        .iter()
        .find(|entry| {
            return entry.message.starts_with(start);
        })
        .unwrap_or_else(|| panic!("no entry starting {start:?} in {entries:?}"));
}

/// Every push the service runs leaves one entry with the branch,
/// the commit,
/// how many items it covered and how it ended,
/// at the priority that fits:
/// `info` for a push that went through,
/// `warning` for one that failed,
/// with Git's words after it.
#[test]
fn every_push_leaves_an_entry_that_names_the_branch_and_how_it_ended() {
    use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
    let repo: Repo = repo("work-push-entry");
    enqueue_all(
        &repo,
        &[
            item(&repo, WorkKind::Push, OID, BRANCH),
            item(&repo, WorkKind::Push, OTHER_OID, BRANCH),
        ],
    );
    let done = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        drain(
            repo.common.as_path(),
            &Recorder::answering(Verdict::Done),
            &ClaimTime::read(),
        );
    });
    let pushed = entry_starting(done.as_slice(), "pushed ");
    assert_eq!(pushed.priority, Priority::Info);
    assert!(
        pushed.message.contains(
            format!("branch={BRANCH:?} oid={OTHER_OID} items=2 outcome=done push_ms=").as_str()
        ),
        "{}",
        pushed.message
    );
    assert!(
        pushed
            .fields
            .contains(&(String::from("CLI_GIT_BRANCH"), String::from(BRANCH)))
            && pushed
                .fields
                .contains(&(String::from("CLI_GIT_OUTCOME"), String::from("done"))),
        "{:?}",
        pushed.fields
    );
    enqueue_all(&repo, &[item(&repo, WorkKind::Push, THIRD_OID, BRANCH)]);
    let failed = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        drain(
            repo.common.as_path(),
            &Recorder::answering(Verdict::Failed(String::from("remote: permission denied"))),
            &ClaimTime::read(),
        );
    });
    let entry = entry_starting(failed.as_slice(), "pushed ");
    assert_eq!(entry.priority, Priority::Warning);
    assert!(
        entry.message.contains("outcome=failed")
            && entry.message.contains(": remote: permission denied"),
        "{}",
        entry.message
    );
    remove(repo.root.as_path());
}

/// Upkeep that ran and a review that finished each leave an entry too,
/// so a quiet repository is told from a service that did nothing.
#[test]
fn upkeep_and_review_that_ran_leave_entries() {
    let repo: Repo = repo("work-upkeep-entry");
    enqueue_all(
        &repo,
        &[
            item(&repo, WorkKind::Maintenance, OID, BRANCH),
            item(&repo, WorkKind::Review, OTHER_OID, BRANCH),
        ],
    );
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        drain(
            repo.common.as_path(),
            &Recorder::answering(Verdict::Done),
            &ClaimTime::read(),
        );
    });
    assert!(
        entry_starting(
            entries.as_slice(),
            "automatic maintenance ran maintenance_ms="
        )
        .message
        .contains(" at_ms=")
    );
    assert!(
        entry_starting(
            entries.as_slice(),
            format!("the review of {OTHER_OID} is done review_ms=").as_str()
        )
        .message
        .contains(" at_ms=")
    );
    remove(repo.root.as_path());
}

/// The production lease is two minutes and the holder renews every third of it,
/// so the margin for a starved service is two intervals,
/// forty seconds each:
/// a renewal has to be more than eighty seconds late for a second instance to take a push
/// that is still running.
/// The figures are stated from the constants,
/// so a change of either shows here.
#[test]
fn the_production_lease_leaves_a_starved_holder_two_intervals_of_margin() {
    assert_eq!(CLAIM_LEASE, Duration::from_secs(120));
    assert_eq!(
        renewal_interval(CLAIM_LEASE),
        CLAIM_LEASE / RENEWALS_PER_LEASE
    );
    let margin: Duration = CLAIM_LEASE - renewal_interval(CLAIM_LEASE);
    assert_eq!(margin, Duration::from_secs(80));
    assert!(
        margin >= renewal_interval(CLAIM_LEASE) * 2,
        "a renewal late by two intervals still beats the lease"
    );
}

/// Whether the last `core.lockfilePid` entry of a numbered `GIT_CONFIG_*` environment reads as true.
fn lock_pid_files_enabled(environment: &[(OsString, OsString)]) -> bool {
    let value_of = |name: &str| -> Option<String> {
        return environment
            .iter()
            .rev()
            .find(|(key, _)| {
                return key.to_str() == Some(name);
            })
            .map(|(_, value)| {
                return value.to_string_lossy().into_owned();
            });
    };
    let count: usize = value_of("GIT_CONFIG_COUNT")
        .and_then(|text| {
            return text.parse::<usize>().ok();
        })
        .unwrap_or(0);
    let mut enabled: bool = false;
    for index in 0..count {
        if value_of(format!("GIT_CONFIG_KEY_{index}").as_str()).is_some_and(|key| {
            return key.eq_ignore_ascii_case("core.lockfilePid");
        }) {
            enabled = value_of(format!("GIT_CONFIG_VALUE_{index}").as_str()).is_some_and(|value| {
                return value == "true";
            });
        }
    }
    return enabled;
}

/// Every Git the service starts for a push writes the `~pid.lock` file beside each lock,
/// so a lock left by a stopped push names its owner;
/// without it such a lock cannot be told from another process's.
#[test]
fn the_service_starts_its_push_git_with_lock_pid_files_on() {
    let repo: Repo = repo("service-push-lock-pid");
    let handlers: GitHandlers = GitHandlers::new_for_a_test(crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context());
    let started: PushGit = handlers.push_git(&item(&repo, WorkKind::Push, OID, BRANCH));
    assert!(
        lock_pid_files_enabled(started.environment.as_slice()),
        "the push's Git environment turns on core.lockfilePid"
    );
    remove(repo.root.as_path());
}

/// What:
///  A push the service runs searches the programs of the command that asked for it,
///  and says so,
///  while a push whose values this service no longer holds says its list is the service's own.
/// Why:
///   The values are the memory of the service that received them and nothing on the disk,
/// so the marker it lays over the push's environment is the only account a refusal has of which list was searched
///  (`push_record_waiting_for_its_programs`).
#[test]
fn the_service_push_searches_the_list_the_command_that_asked_gave() {
    let repo: Repo = repo("service-push-program-search");
    let handlers: GitHandlers = GitHandlers::new_for_a_test(crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context());
    let item: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);

    // Nothing was held for this record: the service's own list is the one searched, and the marker says so.
    let without: PushGit = handlers.push_git(&item);
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(
            without.environment.as_slice(),
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::FROM_THE_SERVICE
        ),
        Some(OsString::from("1")),
        "a push whose values are gone says the list it searched is the service's own"
    );
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(
            without.environment.as_slice(),
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::FROM_THE_REQUEST
        ),
        None,
        "and the manager's `PATH` is the one it kept"
    );

    // The command that asked for this record gave its list: that list is searched, and the marker names it.
    let shell_path: OsString = OsString::from("/opt/git-lfs/bin:/usr/bin");
    let shell: Vec<(OsString, OsString)> = vec![
        (OsString::from("PATH"), shell_path.clone()),
        (
            OsString::from("GIT_SSH_COMMAND"),
            OsString::from("ssh -i /fake/key"),
        ),
    ];
    let programs: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms =
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(shell.as_slice());
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        item.git_dir.as_path(),
        item.id().as_str(),
        programs.clone(),
    );
    let with: PushGit = handlers.push_git(&item);
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(
            with.environment.as_slice(),
            "PATH"
        ),
        Some(shell_path),
        "the push searches the list of the command that asked for it, not the manager's"
    );
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(
            with.environment.as_slice(),
            "GIT_SSH_COMMAND"
        ),
        Some(OsString::from("ssh -i /fake/key")),
        "and reaches the remote the way that command does"
    );
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(
            with.environment.as_slice(),
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::FROM_THE_REQUEST
        ),
        Some(OsString::from("1")),
        "and the marker says the list came with the request"
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget(
        item.git_dir.as_path(),
        item.id().as_str(),
    );
    remove(repo.root.as_path());
}

/// The listings a drain of `count` pushes of one branch costs,
/// with every item settled.
fn listings_of_a_drain(count: usize) -> usize {
    let repo: Repo = repo(format!("work-linear-{count}").as_str());
    let items: Vec<WorkItem> = (0..count)
        .map(|n| {
            return item(&repo, WorkKind::Push, format!("{n:040x}").as_str(), BRANCH);
        })
        .collect();
    enqueue_all(&repo, items.as_slice());
    // The looks the producers themselves made are no part of the drain.
    let _producers_looks: usize = take_listings();
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Done),
        &ClaimTime::read(),
    );
    assert_eq!(
        names(&repo, DONE).len(),
        items.len(),
        "the drain of {count} items settled every one of them"
    );
    let listings: usize = take_listings();
    remove(repo.root.as_path());
    return listings;
}

/// A drain of many claims walks the work queue once per round and not once per claim (`RG2`):
/// the number of directory listings it costs does not grow with the number of claims it holds.
#[test]
fn a_drain_of_many_claims_lists_the_state_directories_once() {
    let measured: Vec<(usize, usize)> = [4, 24, 96]
        .iter()
        .map(|count| {
            return (*count, listings_of_a_drain(*count));
        })
        .collect();
    let first: usize = measured[0].1;
    for (_count, listings) in &measured {
        assert_eq!(
            *listings, first,
            "the listings of a drain do not grow with its claims: {measured:?}"
        );
    }
}

/// A push the service will try again says so only once the plan that keeps the promise is on disk:
/// a notice written before the plan is a promise a service that restarts cannot keep,
/// and a service killed before the loop applies the worker's changes leaves exactly that.
#[test]
fn the_retry_a_notice_promises_is_on_disk_before_the_notice_exists() {
    let repo: Repo = repo("work-retry-plan-first");
    enqueue_all(&repo, &[item(&repo, WorkKind::Push, OID, BRANCH)]);
    let plans: PathBuf = repo
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let recorder: Recorder =
        Recorder::answering(Verdict::Retry(String::from("the network is down")));
    // The worker's changes are never applied, as a kill before the loop applies them leaves them.
    let retrying: Retrying = Retrying {
        first: Some(FIRST_PAUSE),
        due: Vec::new(),
        plans: Some(plans.clone()),
    };
    let drained: Drained = drain_planned(
        repo.common.as_path(),
        &recorder,
        &ClaimTime::read(),
        &retrying,
    );
    assert_eq!(drained.changes.len(), 1, "the worker asked for one plan");
    let shown: Vec<String> = take_push_failures(repo.common.as_path());
    assert_eq!(shown.len(), 1, "the person is told about the push");
    assert!(
        shown[0].contains("tries this push again by itself"),
        "{shown:?}"
    );
    // A service started in its place knows the branch by itself: the promise the notice made is the plan's.
    let restored: PushRetries = PushRetries::restored(FIRST_PAUSE, plans.as_path());
    assert!(
        restored
            .next_wait(repo.common.as_path(), Instant::now())
            .is_some(),
        "the retry the notice promised is on disk before the notice was written"
    );
    remove(repo.root.as_path());
}

/// What:
///  A retryable push no plan will try again keeps none of its programs,
///  and one a plan carries keeps them for that plan's next record.
/// Why:
///   A value can hold a password and lives only in this service's memory (`push_record_waiting_for_its_programs`),
/// so a record that can no longer run must keep none of them;
/// while a plan that carries the push queues the same record id again,
/// so its next try needs exactly these values.
#[test]
fn a_retryable_push_keeps_its_programs_only_while_a_plan_carries_it() {
    let programs =
        |path: &str| -> crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms {
            return crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
                OsString::from("PATH"),
                OsString::from(path),
            )]);
        };
    let retrying: Recorder =
        Recorder::answering(Verdict::Retry(String::from("the network is down")));
    // A drain that keeps no plan reports the retryable push as failed, and nothing runs its records again.
    let unplanned: Repo = repo("work-retry-programs-unplanned");
    let unplanned_item: WorkItem = item(&unplanned, WorkKind::Push, OID, BRANCH);
    enqueue_all(&unplanned, std::slice::from_ref(&unplanned_item));
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        unplanned_item.git_dir.as_path(),
        unplanned_item.id().as_str(),
        programs("/opt/git-lfs/bin:/usr/bin"),
    );
    let _drained: Drained = drain_planned(
        unplanned.common.as_path(),
        &retrying,
        &ClaimTime::read(),
        &Retrying {
            first: None,
            due: Vec::new(),
            plans: None,
        },
    );
    assert_eq!(
        names(&unplanned, FAILED),
        vec![unplanned_item.id()],
        "the record failed for good"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            unplanned_item.git_dir.as_path(),
            unplanned_item.id().as_str()
        ),
        None,
        "a record that can no longer run keeps no value of the command that asked for it"
    );
    // A plan carries the push, so the record it queues next is this record's own id and needs these values.
    let planned: Repo = repo("work-retry-programs-planned");
    let planned_item: WorkItem = item(&planned, WorkKind::Push, OID, BRANCH);
    enqueue_all(&planned, std::slice::from_ref(&planned_item));
    let kept: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms =
        programs("/opt/git-lfs/bin:/usr/bin");
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        planned_item.git_dir.as_path(),
        planned_item.id().as_str(),
        kept.clone(),
    );
    let plans: PathBuf = planned
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let _planned_drain: Drained = drain_planned(
        planned.common.as_path(),
        &retrying,
        &ClaimTime::read(),
        &Retrying {
            first: Some(FIRST_PAUSE),
            due: Vec::new(),
            plans: Some(plans),
        },
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            planned_item.git_dir.as_path(),
            planned_item.id().as_str()
        ),
        Some(kept),
        "the plan queues this push again, so its next try keeps the list the command that asked for it gave"
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget(
        planned_item.git_dir.as_path(),
        planned_item.id().as_str(),
    );
    remove(unplanned.root.as_path());
    remove(planned.root.as_path());
}

/// What:
///  A push of a later commit of the branch,
///  which lands,
///  cancels the plan that carried an earlier commit's push,
///  and the values of that earlier record go with the plan.
/// Why:
///   The plan is the one thing that keeps a retryable push's values (`push_record_waiting_for_its_programs`):
/// a person who keeps committing while the network is down ends the earlier push's plan this way,
/// and the record that plan carried can never run again.
/// The loop drops a branch's plan with `PushRetries::forget`,
/// which is where those values go;
/// `service_push_retry_tests.rs` controls every other way a try ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drain(a); retries.apply(a.changes); await drain(b); retries.apply(b.changes); expect(held(a)).toBeUndefined();
/// ```
#[test]
fn a_later_push_that_lands_gives_up_the_values_of_the_plan_it_cancels() {
    let programs =
        |path: &str| -> crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms {
            return crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
                OsString::from("PATH"),
                OsString::from(path),
            )]);
        };
    let planned: Repo = repo("work-retry-plan-cancelled-values");
    let plans: PathBuf = planned
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let mut retries: PushRetries = PushRetries::restored(FIRST_PAUSE, plans.as_path());
    // The first push cannot finish: a plan carries it, so the values of the command that asked for it wait for that plan's next try.
    let first: WorkItem = item(&planned, WorkKind::Push, OID, BRANCH);
    enqueue_all(&planned, std::slice::from_ref(&first));
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        first.git_dir.as_path(),
        first.id().as_str(),
        programs("/first/bin:/usr/bin"),
    );
    let unable: Recorder = Recorder::answering(Verdict::Retry(String::from("the network is down")));
    retries.apply(
        drain_planned(
            planned.common.as_path(),
            &unable,
            &ClaimTime::read(),
            &Retrying {
                first: Some(FIRST_PAUSE),
                due: Vec::new(),
                plans: Some(plans.clone()),
            },
        )
        .changes,
    );
    assert!(
        retries
            .next_wait(planned.common.as_path(), Instant::now())
            .is_some(),
        "the plan carries the first push"
    );
    assert!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            first.git_dir.as_path(),
            first.id().as_str()
        )
        .is_some(),
        "the positive control: the plan's next try needs the values of the command that asked for it"
    );
    // The person commits again while the network is down, and that push lands: it carries the first commit too, so the plan ends.
    let later: WorkItem = item(&planned, WorkKind::Push, THIRD_OID, BRANCH);
    enqueue_all(&planned, std::slice::from_ref(&later));
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        later.git_dir.as_path(),
        later.id().as_str(),
        programs("/later/bin:/usr/bin"),
    );
    let landed: Recorder = Recorder::answering(Verdict::Done);
    retries.apply(
        drain_planned(
            planned.common.as_path(),
            &landed,
            &ClaimTime::read(),
            &Retrying {
                first: Some(FIRST_PAUSE),
                due: Vec::new(),
                plans: Some(plans.clone()),
            },
        )
        .changes,
    );
    assert_eq!(
        retries.next_wait(planned.common.as_path(), Instant::now()),
        None,
        "the push that landed cancels the plan of its branch"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            first.git_dir.as_path(),
            first.id().as_str()
        ),
        None,
        "the plan that carried the first push is gone, so its record can never run again and keeps no value of the command that asked for it"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            later.git_dir.as_path(),
            later.id().as_str()
        ),
        None,
        "and the push that landed keeps no value either"
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget_every(planned.common.as_path());
    remove(planned.root.as_path());
}

/// What:
///  A later commit whose push also fails to pass replaces the plan of its branch,
///  and the values of the record the replaced plan carried go with it.
/// Why:
///   A plan holds one record of a branch,
///   the newest,
/// so planning a newer record drops the plan of the older one;
/// that record was settled and its plan was the only thing that would run it again,
/// so a value that can hold a password may not stay in the service's memory,
/// and this is the ending a person who keeps committing while the network is down meets most.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drain(a); retries.apply(changes); await drain(b); retries.apply(changes); expect(planOf(branch).item).toBe(b); expect(held(a)).toBeUndefined();
/// ```
#[test]
fn a_plan_replaced_by_a_later_pushs_plan_gives_up_the_values_of_the_record_it_carried() {
    let programs =
        |path: &str| -> crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms {
            return crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
                OsString::from("PATH"),
                OsString::from(path),
            )]);
        };
    let planned: Repo = repo("work-retry-plan-replaced-values");
    let plans: PathBuf = planned
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let mut retries: PushRetries = PushRetries::restored(FIRST_PAUSE, plans.as_path());
    let first: WorkItem = item(&planned, WorkKind::Push, OID, BRANCH);
    enqueue_all(&planned, std::slice::from_ref(&first));
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        first.git_dir.as_path(),
        first.id().as_str(),
        programs("/first/bin:/usr/bin"),
    );
    let unable: Recorder = Recorder::answering(Verdict::Retry(String::from("the network is down")));
    retries.apply(
        drain_planned(
            planned.common.as_path(),
            &unable,
            &ClaimTime::read(),
            &Retrying {
                first: Some(FIRST_PAUSE),
                due: Vec::new(),
                plans: Some(plans.clone()),
            },
        )
        .changes,
    );
    assert!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            first.git_dir.as_path(),
            first.id().as_str()
        )
        .is_some(),
        "the positive control: the plan carries the first push, so its next try needs these values"
    );
    // A later commit of the branch cannot pass either, and its own plan replaces the first one's.
    let later: WorkItem = item(&planned, WorkKind::Push, THIRD_OID, BRANCH);
    enqueue_all(&planned, std::slice::from_ref(&later));
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        later.git_dir.as_path(),
        later.id().as_str(),
        programs("/later/bin:/usr/bin"),
    );
    let unable_again: Recorder =
        Recorder::answering(Verdict::Retry(String::from("the network is down")));
    retries.apply(
        drain_planned(
            planned.common.as_path(),
            &unable_again,
            &ClaimTime::read(),
            &Retrying {
                first: Some(FIRST_PAUSE),
                due: Vec::new(),
                plans: Some(plans.clone()),
            },
        )
        .changes,
    );
    let planned_now: Vec<Due> =
        retries.take_due(planned.common.as_path(), Instant::now() + FIRST_PAUSE);
    assert_eq!(
        planned_now.len(),
        1,
        "one plan is left for the branch: {planned_now:?}"
    );
    assert_eq!(
        planned_now[0].item.id(),
        later.id(),
        "and it is the later push's"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            first.git_dir.as_path(),
            first.id().as_str()
        ),
        None,
        "the replaced plan was the only thing that would run the first record again, so it keeps no value of the command that asked for it"
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget_every(planned.common.as_path());
    remove(planned.root.as_path());
}

/// What:
///  A plan a round kept is still the file that is on disk after the round's changes are applied,
/// even though an earlier change of the same round forgets that branch.
/// Why:
///   A worker keeps its branch's plan on disk at once,
/// and the loop applies the round's changes afterwards,
/// so the forget of an earlier push of that branch would remove the very file the new plan was published as;
/// a service killed between the two changes would then find no retry where the notice promised one.
/// The file is named here by the inode it was published as:
/// a forget that removed it would leave the plan change to publish another one.
#[test]
fn a_plan_kept_after_an_older_forget_survives_its_replay() {
    use std::os::unix::fs::MetadataExt as _;
    let repo: Repo = repo("work-retry-plan-replayed-forget");
    let plans: PathBuf = repo
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let newest: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    // The round asks, in this order, for the branch to be forgotten (the earlier push landed) and for the next try to be planned;
    //  the plan reaches the disk at once, as the worker's keeps do.
    let mut replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: Some(plans.clone()),
    };
    await_it(replanning.forget(repo.common.as_path(), BRANCH));
    let _said: PlannedRetry = await_it(planned_retry(
        repo.common.as_path(),
        &mut replanning,
        FIRST_PAUSE,
        &newest,
        1,
        "the network is down",
    ));
    let published: PathBuf = plans.join(crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::name_of(
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: repo.common.clone(),
            item: newest.clone(),
            attempt: 1,
        },
    ));
    let kept_inode: u64 = std::fs::metadata(published.as_path())
        .expect("the plan the notice promises is on disk before the loop applies anything")
        .ino();
    let mut retries: PushRetries = PushRetries::restored(FIRST_PAUSE, plans.as_path());
    retries.apply(replanning.changes);
    let still: u64 = std::fs::metadata(published.as_path())
        .expect("the plan is still there after the replay")
        .ino();
    assert_eq!(
        still, kept_inode,
        "the file the worker published was never taken away"
    );
    // A service started in the place of one that stopped right after the forget finds it.
    let restored: PushRetries = PushRetries::restored(FIRST_PAUSE, plans.as_path());
    assert!(
        restored
            .next_wait(repo.common.as_path(), Instant::now())
            .is_some(),
        "the plan the worker kept is still there after the replay"
    );
    remove(repo.root.as_path());
}

/// What:
///  A round that plans a retry,
/// forgets the branch and plans it again leaves the last plan after a kill at any of its changes.
/// Why:
///   The workers publish their plans at once,
/// so replaying the first plan removes the file the second one wrote,
/// and the forget replayed after that finds nothing to keep;
/// a restarted service would then find no retry where the newer push's notice promised one.
#[test]
fn a_plan_forgotten_and_planned_again_survives_a_kill_after_any_of_its_changes() {
    let repo: Repo = repo("work-retry-plan-forget-plan");
    let plans: PathBuf = repo
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let older: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    let newer: WorkItem = item(&repo, WorkKind::Push, OTHER_OID, BRANCH);
    let mut replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: Some(plans.clone()),
    };
    let _first: PlannedRetry = await_it(planned_retry(
        repo.common.as_path(),
        &mut replanning,
        FIRST_PAUSE,
        &older,
        1,
        "the network is down",
    ));
    await_it(replanning.forget(repo.common.as_path(), BRANCH));
    let _second: PlannedRetry = await_it(planned_retry(
        repo.common.as_path(),
        &mut replanning,
        FIRST_PAUSE,
        &newer,
        1,
        "the network is down",
    ));
    assert_eq!(replanning.changes.len(), 3, "a plan, a forget and a plan");
    let newest_name: String = crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::name_of(
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: repo.common.clone(),
            item: newer.clone(),
            attempt: 1,
        },
    );
    for stopped_after in 0..replanning.changes.len() {
        // The state the workers left: the plan they published,
        // and the earlier one their own saves took away.
        for entry in std::fs::read_dir(plans.as_path())
            .into_iter()
            .flatten()
            .flatten()
        {
            std::fs::remove_file(entry.path()).expect("the plans of the round before");
        }
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
            plans.as_path(),
            &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
                git_dir: repo.common.clone(),
                item: newer.clone(),
                attempt: 1,
            },
        )
        .expect("the plan the newer push's worker published");
        let mut retries: PushRetries = PushRetries::restored(FIRST_PAUSE, plans.as_path());
        {
            // The service is killed after that many of the round's changes, as a kill at any instruction leaves it.
            let _stopped =
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::stop_after_in_a_control(stopped_after);
            retries.apply(replanning.changes.clone());
        }
        let on_disk: Vec<crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan> =
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path());
        assert_eq!(
            on_disk.len(),
            1,
            "a kill after {stopped_after} of the round's changes leaves one plan: {on_disk:?}"
        );
        assert_eq!(
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::name_of(&on_disk[0]),
            newest_name,
            "and it is the newer push's, as its notice said"
        );
    }
    remove(repo.root.as_path());
}

/// What:
///  A push whose retry plan cannot be kept is not told that the service keeps trying.
/// Why:
///   The plan is what keeps that promise across a restart;
/// with none on disk the words would outlive the service that could have kept them,
/// and the person would wait for a retry nothing knows about.
/// The words are then Git's own alone,
/// and the service that is running still tries,
/// whose journal says so.
#[test]
fn a_retry_the_plan_cannot_keep_is_not_promised() {
    let repo: Repo = repo("work-retry-plan-unwritable");
    enqueue_all(&repo, &[item(&repo, WorkKind::Push, OID, BRANCH)]);
    let plans: PathBuf = repo
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    // A file where the plan directory must be makes saving any plan fail.
    std::fs::write(plans.as_path(), "in the way").expect("blocker");
    let recorder: Recorder =
        Recorder::answering(Verdict::Retry(String::from("the network is down")));
    let retrying: Retrying = Retrying {
        first: Some(FIRST_PAUSE),
        due: Vec::new(),
        plans: Some(plans.clone()),
    };
    let drained: Drained = drain_planned(
        repo.common.as_path(),
        &recorder,
        &ClaimTime::read(),
        &retrying,
    );
    let shown: Vec<String> = take_push_failures(repo.common.as_path());
    assert_eq!(shown.len(), 1, "the person is told about the push");
    assert!(
        !shown[0].contains("tries this push again by itself"),
        "no promise the plan cannot keep: {shown:?}"
    );
    assert!(
        shown[0].contains("the network is down"),
        "Git's own words are kept: {shown:?}"
    );
    assert_eq!(
        drained.changes.len(),
        1,
        "the service that is running goes on trying the push"
    );
    remove(repo.root.as_path());
}

/// How long the control below lets the record of a refusal appear before it lets the plan's own file answer:
/// long enough for one job of the blocking pool to start and write a file on a contended host,
/// and short enough to keep the control quick.
const BEFORE_THE_PLANS_FILE_ANSWERS: Duration = Duration::from_secs(5);

/// What:
///  Open the pipe at `path` for writing and close it again,
/// which ends a read of it that waited for a writer.
/// Why:
///  A read the control's own code makes waits for a writer that never comes,
/// so the control releases it here rather than holding the suite for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// close(openSync(path, 'w')); // the read that waited for a writer ends
/// ```
fn release_the_plan_pipe(path: &Path) {
    let began: Instant = Instant::now();
    while began.elapsed() < BEFORE_THE_PLANS_FILE_ANSWERS {
        match std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path)
        {
            Ok(writer) => {
                drop(writer);
                return;
            }
            // No reader is in the pipe yet, so this is the moment before the read starts.
            Err(_no_reader) => std::thread::sleep(Duration::from_millis(10)),
        }
    }
}

/// How many records of failed pushes a Git directory holds for the person.
fn notices_of(git_dir: &Path) -> usize {
    return std::fs::read_dir(notice_directory(git_dir)).map_or(0, |entries| {
        return entries.flatten().count();
    });
}

/// What:
///  The record of a push the person must act on is written before the branch's plan file is taken away.
/// Why:
///  The notice an earlier round wrote says another try is coming,
/// and the plan's file is what makes that true.
/// A service killed between the removal of that file and the record of the refusal leaves the item in `failed`,
/// which nothing scans,
/// so the person keeps a promise nothing schedules instead of the refusal that needs them.
/// The control makes the removal wait:
/// the branch's own plan file is a pipe nobody writes to,
/// and the process has one place of its blocking bound,
/// so a record that is written while the removal waits was written first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await save(plans, plan); mkfifo(planPath); const drained = drain(); expect(notices(gitDir)).toHaveLength(1);
/// ```
#[test]
fn the_record_of_a_terminal_failure_is_written_before_the_plans_file_goes() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_record_of_a_terminal_failure_is_written_before_the_plans_file_goes",
        || {
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::room_for(
                "the record of a terminal failure goes before the plan's file",
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::ONE_PLACE,
            );
            let repo: Repo = repo("work-terminal-record-before-the-plan-goes");
            let plans: PathBuf = repo
                .root
                .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
            let due: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
            let waiting: crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan =
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
                    git_dir: repo.common.clone(),
                    item: due.clone(),
                    attempt: 1,
                };
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(plans.as_path(), &waiting)
                .expect("the plan of the try that failed");
            // The plan's own file becomes a pipe with no writer, which is a record the removal cannot read.
            let reading: PathBuf = plans.join(crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::name_of(&waiting));
            std::fs::remove_file(reading.as_path())
                .expect("the plan's file makes way for the pipe");
            let text: std::ffi::CString =
                std::ffi::CString::new(reading.as_os_str().as_encoded_bytes())
                    .expect("a path without NUL");
            let made: libc::c_int = unsafe { libc::mkfifo(text.as_ptr(), 0o600) };
            assert_eq!(
                made,
                0,
                "the pipe stands where the plan's file was: {}",
                std::io::Error::last_os_error()
            );
            let recorder: Recorder = Recorder::answering(Verdict::Failed(String::from(
                "the server declined the push",
            )));
            let retrying: Retrying = Retrying {
                first: Some(FIRST_PAUSE),
                due: vec![Due {
                    git_dir: repo.common.clone(),
                    item: due.clone(),
                    attempt: 1,
                }],
                plans: Some(plans.clone()),
            };
            let recorded_first: bool = std::thread::scope(|scope| {
                let pipe: &Path = reading.as_path();
                let watcher = scope.spawn(|| {
                    let seen: bool =
                        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until_for(
                            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::WaitingFor {
                                window: BEFORE_THE_PLANS_FILE_ANSWERS,
                                done: &|| {
                                    return notices_of(repo.common.as_path()) > 0;
                                },
                            },
                        );
                    release_the_plan_pipe(pipe);
                    return seen;
                });
                let drained: Drained = drain_planned(
                    repo.common.as_path(),
                    &recorder,
                    &ClaimTime::read(),
                    &retrying,
                );
                assert_eq!(
                    drained.changes.len(),
                    1,
                    "the worker still asks the plan to drop the branch"
                );
                return watcher.join().expect("the watcher ends");
            });
            assert!(
                recorded_first,
                "the refusal was recorded while the plan's file still waited for a writer, so the record goes first and a kill between the two leaves the plan"
            );
            assert!(
                reading.exists(),
                "the plan's file the removal could not read stays, so a later service tries the push the notice promised"
            );
            remove(repo.root.as_path());
        },
    );
}

/// What:
///  The plan a worker keeps is written by a job of the process's blocking pool,
///  never on the task that decided it.
/// Why:
///  Keeping a plan lists the journal,
///  reads the files of the branch and writes one,
///  and the worker that keeps it is a task of the runtime.
///  A write that waited on a disk,
///  a lock or a mount that stopped answering would hold the worker,
///  where no timer can end its wait,
///  which is the promise every storage step of a drain keeps
/// (`service_work_storage_awaited.rs`,
/// `blocking_jobs_within_the_budget.rs`).
///  The control holds the process's only place of that bound and gives it back when a job asks for one,
///  so the ask is the proof that the write took a place;
///  work that ran on the worker itself never asks.
///  The bound is made once for the whole process and is never resized,
///  so this body runs in a child of its own
///  (`foundation/blocking_jobs_within_the_budget.rs`,
///  issue 6477).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [givenBack, finished] = holdTheOnlyPlace(); const kept = await keepThePlan(dir, item, 1); expect(await finished).toBe(true);
/// ```
#[test]
fn keeping_a_plan_writes_it_as_a_job_of_the_blocking_pool() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "keeping_a_plan_writes_it_as_a_job_of_the_blocking_pool",
        || {
            let (given_back, finished): (
                std::sync::Arc<std::sync::atomic::AtomicBool>,
                std::sync::mpsc::Receiver<bool>,
            ) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::hold_the_only_place();
            let repo: Repo = repo("work-plan-kept-in-a-job");
            let plans: PathBuf = repo
                .root
                .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
            let due: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
            let replanning: Replanning = Replanning {
                first: Some(FIRST_PAUSE),
                changes: Vec::new(),
                plans: Some(plans.clone()),
            };
            let kept: bool = await_it(replanning.keep_the_plan(repo.common.as_path(), &due, 1));
            let asked: bool = finished
                .recv_timeout(monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE)
                .expect("the job that holds the process's only place never returned");
            assert!(
                asked,
                "no job of the write asked for a place of the process's bound, so the plan was written on the worker the runtime needs"
            );
            assert!(
                given_back.load(std::sync::atomic::Ordering::SeqCst),
                "the place went back on the ask the write made"
            );
            assert!(
                kept,
                "the plan the write kept is promised, so the write answered that it is on disk"
            );
            assert_eq!(
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).len(),
                1,
                "the control's own plan is on disk after the write"
            );
            remove(repo.root.as_path());
        },
    );
}

/// What:
///  The file of a branch that needs no new try is removed by a job of the process's blocking pool,
///  never on the task that decided it.
/// Why:
///  The removal lists the journal,
///  reads each file of the branch and unlinks it,
///  and the worker that forgot the branch is a task of the runtime,
///  so a read that waited on a disk,
///  a lock or a mount that stopped answering would hold the worker
/// (`blocking_jobs_within_the_budget.rs`).
///  The control holds the process's only place and gives it back when a job asks for one,
///  so the ask is the proof that the removal took a place.
///  The bound is made once for the whole process and is never resized,
///  so this body runs in a child of its own
///  (`foundation/blocking_jobs_within_the_budget.rs`,
///  issue 6477).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [givenBack, finished] = holdTheOnlyPlace(); await forget(dir, branch); expect(await finished).toBe(true);
/// ```
#[test]
fn forgetting_a_branch_takes_its_plan_file_as_a_job_of_the_blocking_pool() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "forgetting_a_branch_takes_its_plan_file_as_a_job_of_the_blocking_pool",
        || {
            let (given_back, finished): (
                std::sync::Arc<std::sync::atomic::AtomicBool>,
                std::sync::mpsc::Receiver<bool>,
            ) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::hold_the_only_place();
            let repo: Repo = repo("work-plan-removed-in-a-job");
            let plans: PathBuf = repo
                .root
                .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
            let due: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
                plans.as_path(),
                &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
                    git_dir: repo.common.clone(),
                    item: due.clone(),
                    attempt: 1,
                },
            )
            .expect("the plan the branch is done with");
            let mut replanning: Replanning = Replanning {
                first: Some(FIRST_PAUSE),
                changes: Vec::new(),
                plans: Some(plans.clone()),
            };
            await_it(replanning.forget(repo.common.as_path(), BRANCH));
            let asked: bool = finished
                .recv_timeout(monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE)
                .expect("the job that holds the process's only place never returned");
            assert!(
                asked,
                "no job of the removal asked for a place of the process's bound, so the file was removed on the worker the runtime needs"
            );
            assert!(
                given_back.load(std::sync::atomic::Ordering::SeqCst),
                "the place went back on the ask the removal made"
            );
            assert!(
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).is_empty(),
                "the plan of a branch the service is done with is gone"
            );
            assert_eq!(
                replanning.changes.len(),
                1,
                "the loop still drops the branch from the list it owns"
            );
            remove(repo.root.as_path());
        },
    );
}

/// The names in one state directory of the work queue below `common`.
fn state_names(
    common: &Path,
    state: &str,
) -> Vec<String> {
    let mut found: Vec<String> =
        std::fs::read_dir(state_directory(work_directory(common).as_path(), state))
            .expect("listing")
            .flatten()
            .map(|entry| {
                return entry.file_name().to_string_lossy().into_owned();
            })
            .collect();
    found.sort();
    return found;
}

/// What:
///  The after-commit work of a repository whose path is not UTF-8 runs.
/// Why:
///   The wrapper writes a work item's directories into the record as text and the drain reads them back
/// to compare the Git directory with the one it drains,
/// so text that cannot hold the path's bytes makes every item of such a repository unacceptable,
/// and the push and the upkeep never run.
#[test]
fn the_after_commit_work_of_a_repository_whose_path_is_not_utf8_runs() {
    if !in_a_fixture_root_taking_any_name(
        "the_background_commit_helper::after_commit_work_of_the_service::service_work::tests::the_after_commit_work_of_a_repository_whose_path_is_not_utf8_runs",
    ) {
        return;
    }
    use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_handoff::{
        HANDED_OVER,
        ServiceHandoff,
        hand_over,
    };
    use std::os::unix::ffi::OsStrExt;
    let root: PathBuf = fixture("work-non-utf8-path");
    // No encoding of "wörktree" and "cömmon" spells these two names: their bytes after 0x77 and 0x63 are not text.
    let repository: PathBuf = root.join(<std::ffi::OsStr as OsStrExt>::from_bytes(b"w\xffrktree"));
    let common: PathBuf = root.join(<std::ffi::OsStr as OsStrExt>::from_bytes(b"c\xffmmon"));
    std::fs::create_dir_all(repository.as_path()).expect("worktree");
    std::fs::create_dir_all(common.as_path()).expect("Git directory");
    let handoff: ServiceHandoff = ServiceHandoff {
        config: crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig {
            address: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(root.join("no-service.sock")),
            activation: crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::Activation::Unsupported(
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::Platform::LinuxWithoutUserServices,
            ),
            start_wait: Duration::from_millis(100),
            heartbeat_silence: Duration::from_secs(1),
            start_watch: None,
            keep_fresh: None,
            answer_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::ANSWER_CEILING,
            withdraw_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WITHDRAW_CEILING,
            extra_wait: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SHORT_EXTRA_WAIT,
            start_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::START_CEILING,
            waiting_notice_after: Duration::from_secs(60),
        },
        repository: repository.clone(),
        git_dir: common.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(BRANCH),
        parent: String::new(),
    };
    let mut notices: Vec<u8> = Vec::new();
    // No service can be started here, so the wake fails; the records are written before it and are the subject.
    let _not_woken = hand_over(&handoff, OID, &mut notices);
    assert_eq!(
        state_names(common.as_path(), PENDING).len(),
        HANDED_OVER.len(),
        "the handoff left one record per kind"
    );
    drain(
        common.as_path(),
        &Recorder::answering(Verdict::Done),
        &ClaimTime::read(),
    );
    assert!(
        state_names(common.as_path(), FAILED).is_empty(),
        "no work of this repository is refused: {:?}",
        state_names(common.as_path(), FAILED)
    );
    assert_eq!(
        state_names(common.as_path(), DONE).len(),
        HANDED_OVER.len(),
        "the push and the upkeep ran"
    );
    remove(root.as_path());
}

/// A repository with the tracked shadow log in place and one commit for a review to read,
/// with the `review` work item of that commit.
fn a_repository_to_review(
    parent: &Path,
    name: &str,
) -> (PathBuf, PathBuf, WorkItem) {
    use crate::reviewing_landed_commits_against_standards::which_commits_get_a_review::TRACKED_LOG_RELATIVE;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
    let root: PathBuf = repository(parent, name);
    let log: PathBuf = root.join(TRACKED_LOG_RELATIVE);
    std::fs::create_dir_all(log.parent().expect("parent")).expect("directories");
    std::fs::write(log.as_path(), "# Log\n").expect("log");
    std::fs::create_dir_all(root.join("src")).expect("source directory");
    std::fs::write(
        root.join("src/a.ts"),
        format!("export const a = '{name}'\n").as_str(),
    )
    .expect("code");
    git(
        root.as_path(),
        &["add", "--", TRACKED_LOG_RELATIVE, "src/a.ts"],
    );
    git(
        root.as_path(),
        &["commit", "--quiet", "--message=feat(a): add a"],
    );
    let git_dir: PathBuf = root.join(".git");
    let item: WorkItem = WorkItem {
        kind: WorkKind::Review,
        repository: root.clone(),
        git_dir: git_dir.clone(),
        branch_ref: BRANCH.to_string(),
        oid: git_text(root.as_path(), &["rev-parse", "HEAD"]),
        parent: String::new(),
        created: String::from("2026-01-01T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    return (root, git_dir, item);
}

/// The handlers' review answers the same verdict whether a task or a plain thread asks it,
/// and each writes its own repository's entry.
/// The awaited face is the one a round of tasks may ask:
/// the synchronous one waits for its contained job on the caller's thread.
#[test]
fn the_awaited_review_of_the_handlers_answers_what_the_synchronous_one_answers() {
    // This control's own runner, so no other control's review can find it busy.
    static OWN: crate::reviewing_landed_commits_against_standards::standards_review_run_containment::Containment =
        crate::reviewing_landed_commits_against_standards::standards_review_run_containment::Containment::new();
    use crate::reviewing_landed_commits_against_standards::standards_review_mock::{
        Answer,
        Mock,
        http_reply,
    };
    use crate::reviewing_landed_commits_against_standards::which_commits_get_a_review::shared_log_path;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository as repository_at;
    use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
    const ANSWER: &str =
        r#"{"answers":[{"choice":"no","probabilities":[{"value":"no","probability":1}]}]}"#;
    let root: PathBuf = fixture("handlers-awaiting-review");
    std::fs::create_dir_all(root.as_path()).expect("the fixture's folder");
    let (thread_root, _thread_common, thread_item) =
        a_repository_to_review(root.as_path(), "thread");
    let (task_root, _task_common, task_item) = a_repository_to_review(root.as_path(), "task");
    let thread_mock: Mock = Mock::start(Answer::Bytes(http_reply("200 OK", ANSWER)));
    let task_mock: Mock = Mock::start(Answer::Bytes(http_reply("200 OK", ANSWER)));
    // The credential a wake brings is held for the round, as the service holds it: without one the review records that it
    //  had no key and asks nothing.
    let key = |item: &WorkItem| -> std::collections::HashMap<PathBuf, ReviewKey> {
        return std::collections::HashMap::from([(
            item.git_dir.clone(),
            ReviewKey::new("test-key-not-a-secret").expect("a key"),
        )]);
    };
    let thread_handlers: GitHandlers = GitHandlers::new_for_a_test(git_context())
        .with_review_endpoint(thread_mock.url.as_str())
        .with_review_runner(&OWN)
        .for_round(key(&thread_item));
    let task_handlers: GitHandlers = GitHandlers::new_for_a_test(git_context())
        .with_review_endpoint(task_mock.url.as_str())
        .with_review_runner(&OWN)
        .for_round(key(&task_item));
    let from_a_thread: Verdict = thread_handlers.review(&thread_item);
    let from_a_task: Verdict =
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(task_handlers.review_awaiting(&task_item));
    thread_mock.finish();
    task_mock.finish();
    assert_eq!(
        from_a_thread,
        Verdict::Done,
        "the review of a plain thread answers"
    );
    assert_eq!(
        from_a_task, from_a_thread,
        "the two faces answer one review the same way"
    );
    for (name, root_of) in [("thread", &thread_root), ("task", &task_root)] {
        let written: String =
            std::fs::read_to_string(shared_log_path(root_of.join(".git").as_path()))
                .expect("the live log");
        assert!(
            written.contains("cost_verdict: no"),
            "the review of {name} wrote its entry: {written}"
        );
    }
    // The positive control of the two faces: the review of a repository with no shadow log answers Done and reads nothing,
    //  whichever face asks it.
    let plain: PathBuf = repository_at(root.as_path(), "plain");
    let plain_item: WorkItem = WorkItem {
        kind: WorkKind::Review,
        repository: plain.clone(),
        git_dir: plain.join(".git"),
        transport: false,
        ..task_item.clone()
    };
    let plain_handlers: GitHandlers = GitHandlers::new_for_a_test(git_context())
        .with_review_endpoint("http://127.0.0.1:9")
        .with_review_runner(&OWN);
    assert_eq!(
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
            plain_handlers.review_awaiting(&plain_item)
        ),
        Verdict::Done,
        "no shadow log means no review"
    );
    assert_eq!(
        plain_handlers.review(&plain_item),
        Verdict::Done,
        "the synchronous face answers the same"
    );
    remove(root.as_path());
}

/// What:
///  Every kind of work item a round of the service runs reaches its handler and is settled,
/// asked by a task of the runtime.
/// Why:
///   The drain of a round is a task,
/// and a kind it forgets is a person's backup,
/// a worktree's left-out files or a shadow record
///  that nothing ever runs.
/// A face that is synchronous where the drain is a task settles its items as failed at best:
/// the trash did,
///  because the synchronous disposal enters the runtime and is refused from inside it.
/// This control asks all four kinds at once,
///  requires each handler to be asked once,
/// and every item to be in `done`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drainPlannedWithAwaiting(dir, handlers, now, lease, TIMED, retrying); expect(asked).toEqual(['push','maintenance','review','trash']); expect(settled).toEqual('done')
/// ```
#[test]
fn the_awaited_drain_runs_every_kind_of_item() {
    let repo: Repo = repo("work-awaited-every-kind");
    let kinds: [WorkKind; 4] = [
        WorkKind::Push,
        WorkKind::Maintenance,
        WorkKind::Review,
        WorkKind::Trash,
    ];
    let items: Vec<WorkItem> = kinds
        .iter()
        .enumerate()
        .map(|(index, kind)| {
            return item(&repo, *kind, format!("{index:040x}").as_str(), BRANCH);
        })
        .collect();
    enqueue_all(&repo, items.as_slice());
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    // The drain of a round, awaited inside the runtime, which is where the lanes of a round run.
    let drained: Drained =
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_planned_with_awaiting(
            repo.common.as_path(),
            &recorder,
            &ClaimTime::read(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
            Renewal::Timed,
            &Retrying::none(),
            SERVICE_KINDS,
            TheHostOfABatch::TheMachinesOwn,
        ));
    let mut asked: Vec<&str> = Vec::new();
    if !recorder
        .pushes
        .lock()
        .expect("the control's own list")
        .is_empty()
    {
        asked.push("push");
    }
    if !recorder
        .upkeeps
        .lock()
        .expect("the control's own list")
        .is_empty()
    {
        asked.push("maintenance");
    }
    if !recorder
        .reviews
        .lock()
        .expect("the control's own list")
        .is_empty()
    {
        asked.push("review");
    }
    if !recorder
        .trashes
        .lock()
        .expect("the control's own list")
        .is_empty()
    {
        asked.push("trash");
    }
    assert_eq!(
        asked,
        vec!["push", "maintenance", "review", "trash"],
        "every kind reached its handler"
    );
    let settled: Vec<String> = names(&repo, DONE);
    let mut expected: Vec<String> = items
        .iter()
        .map(|entry| {
            return entry.id();
        })
        .collect();
    expected.sort();
    assert_eq!(
        settled, expected,
        "every item is settled as done, so none was dropped"
    );
    assert_eq!(
        names(&repo, FAILED),
        Vec::<String>::new(),
        "no item was failed"
    );
    assert_eq!(
        claimed_ids(&repo),
        Vec::<String>::new(),
        "no item is left claimed"
    );
    // A push that went through forgets an earlier plan; nothing of this drain keeps a try for later.
    assert!(
        !drained.changes.iter().any(|change| {
            return matches!(
                change,
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::RetryChange::Plan { .. }
            );
        }),
        "a drain that runs every kind plans no retry: {:?}",
        drained.changes
    );
    remove(repo.root.as_path());
}

/// The messages the code under test wrote on this thread while `body` ran,
/// in the order it wrote them.
fn journal_of(body: impl FnOnce()) -> Vec<String> {
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(body)
        .into_iter()
        .map(|entry| {
            return entry.message;
        })
        .collect();
}

/// What:
///  A round that has spent its share of housekeeping leaves the rest of it pending for a later round,
/// names them in one journal line,
/// and asks to be woken again,
/// while the first housekeeping item it found is started all the same.
/// Why:
///   A trash of one removed worktree is hundreds of thousands of removals,
/// and a service that logged 15 of them spent 1 h 37 min in one round without making the person's
///  push (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
/// A bound makes a round say "not this round" instead of starting another trash,
/// and the records it did not start go back to `pending` so nothing is lost.
/// The first item starts because a look that could spend its whole slice on the claim and the refusal that come before the
///  housekeeping would otherwise leave every item for a later look that would spend its slice the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wait = await drainPending(dir, handlers, lease, renewal, plan, kinds, ZERO); expect(wait).toBe(LOOK_AGAIN); expect(names(DONE)).toHaveLength(1)
/// ```
#[test]
fn a_round_that_has_spent_its_housekeeping_leaves_the_rest_for_a_later_round() {
    let repo: Repo = repo("work-housekeeping-left");
    let items: Vec<WorkItem> = vec![
        item(&repo, WorkKind::Trash, OID, BRANCH),
        item(&repo, WorkKind::Trash, OTHER_OID, BRANCH),
    ];
    enqueue_all(&repo, &items);
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    let mut replanning: Replanning = Replanning {
        first: None,
        changes: Vec::new(),
        plans: None,
    };
    // A round whose housekeeping share is already over starts none of it beyond the first item, which is the state a long round
    //  reaches.
    let mut looked_again: Option<Duration> = None;
    let said: Vec<String> = journal_of(|| {
        looked_again = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_pending_claims::drain_pending_awaiting(
                repo.common.as_path(),
                &recorder,
                &ClaimTime::read(),
                CLAIM_LEASE,
                Renewal::Timed,
                &mut replanning,
                SERVICE_KINDS,
                Duration::ZERO,
                TheHostOfABatch::TheMachinesOwn,
            ),
        )
        .expect("the process runtime runs the drain");
    });
    assert_eq!(
        looked_again,
        Some(crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::LOOK_AGAIN_AFTER_DEFERRING),
        "a round that left housekeeping for later asks to be woken again"
    );
    assert_eq!(
        names(&repo, DONE).len(),
        1,
        "the first housekeeping item of the round is started, whatever its slice had spent"
    );
    assert!(
        names(&repo, FAILED).is_empty(),
        "the housekeeping the round did not start is not settled"
    );
    assert_eq!(
        names(&repo, PENDING).len(),
        items.len() - 1,
        "the housekeeping the round did not start is pending again"
    );
    assert!(
        names(&repo, CLAIMED).is_empty(),
        "nothing the round did not start stays claimed"
    );
    let waiting: String = names(&repo, PENDING)[0].clone();
    let named: Vec<&String> = said
        .iter()
        .filter(|line| {
            return line.contains("housekeeping items") && line.contains(waiting.as_str());
        })
        .collect();
    assert_eq!(
        named.len(),
        1,
        "one line names the housekeeping that waits for a later round: {said:?}"
    );
    remove(repo.root.as_path());
}

/// What:
///  The positive control of the bound:
/// a round with its housekeeping share unspent runs the housekeeping it finds and leaves nothing behind.
/// Why:
///   The bound above must be what leaves work for later,
/// not the drain answering nothing at all:
/// with the shipped bound the same records run and settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wait = await drainPending(dir, handlers, lease, renewal, plan, HOUSEKEEPING_OF_ONE_ROUND); expect(names(DONE)).toHaveLength(1);
/// ```
#[test]
fn a_round_with_its_housekeeping_share_unspent_runs_what_it_finds() {
    let repo: Repo = repo("work-housekeeping-run");
    let items: Vec<WorkItem> = vec![item(&repo, WorkKind::Trash, OID, BRANCH)];
    enqueue_all(&repo, &items);
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    let mut replanning: Replanning = Replanning {
        first: None,
        changes: Vec::new(),
        plans: None,
    };
    let looked_again: Option<Duration> = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_pending_claims::drain_pending_awaiting(
            repo.common.as_path(),
            &recorder,
            &ClaimTime::read(),
            CLAIM_LEASE,
            Renewal::Timed,
            &mut replanning,
            SERVICE_KINDS,
            crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND,
            TheHostOfABatch::TheMachinesOwn,
        ),
    )
    .expect("the process runtime runs the drain");
    assert_eq!(
        looked_again, None,
        "a round that left nothing behind asks for no extra look"
    );
    assert_eq!(
        names(&repo, DONE).len(),
        items.len(),
        "the housekeeping the round had room for ran"
    );
    assert!(names(&repo, PENDING).is_empty() && names(&repo, CLAIMED).is_empty());
    remove(repo.root.as_path());
}

/// A removal records the path it renamed out of the person's way and returns,
/// so the drain is what deletes the subvolume;
/// the step runs it through the handler of its kind and settles it as done.
#[test]
fn the_awaited_drain_deletes_a_removed_worktrees_subvolume() {
    let repo: Repo = repo("work-awaited-deletes-subvolume");
    let deletion: String = String::from("/worktrees/cli-git-deleting-0123456789abcdef");
    let mut entry: WorkItem = item(&repo, WorkKind::SubvolumeDelete, OID, BRANCH);
    entry.parent = deletion.clone();
    enqueue_all(&repo, &[entry.clone()]);
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    let drained: Drained =
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_planned_with_awaiting(
            repo.common.as_path(),
            &recorder,
            &ClaimTime::read(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
            Renewal::Timed,
            &Retrying::none(),
            SERVICE_KINDS,
            TheHostOfABatch::TheMachinesOwn,
        ));
    assert_eq!(
        recorder
            .deletions
            .lock()
            .expect("the control's own list")
            .as_slice(),
        [deletion.as_str()],
        "the step asks its handler for the path the record names"
    );
    assert_eq!(
        names(&repo, DONE),
        vec![entry.id()],
        "the deletion is settled as done"
    );
    assert_eq!(
        names(&repo, FAILED),
        Vec::<String>::new(),
        "no deletion is failed"
    );
    assert_eq!(
        claimed_ids(&repo),
        Vec::<String>::new(),
        "no deletion is left claimed"
    );
    assert!(
        !drained.changes.iter().any(|change| {
            return matches!(
                change,
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::RetryChange::Plan { .. }
            );
        }),
        "a drain that deletes a subvolume plans no retry: {:?}",
        drained.changes
    );
    remove(repo.root.as_path());
}

/// What:
///  An old `snapshot-ahead` record left by an earlier release ends as upkeep,
///  and is neither failed nor left claimed.
/// Why:
///   The code that made and handed out snapshots ahead of an add is gone,
///   and a queue on somebody's disk may still hold a record of that kind.
///   The drain already treats a kind it has no step for as upkeep,
///   so the old record runs the upkeep step and is settled done without an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drainPlannedWithAwaiting(dir, handlers, now, lease, TIMED, retrying, SERVICE_KINDS); expect(upkeeps).toEqual([worktree]); expect(names(DONE)).toEqual([id])
/// ```
#[test]
fn an_old_snapshot_ahead_record_ends_as_upkeep() {
    let repo: Repo = repo("work-old-snapshot-ahead");
    let old: WorkItem = item(&repo, WorkKind::SnapshotAhead, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&old));
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    let drained: Drained =
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_planned_with_awaiting(
            repo.common.as_path(),
            &recorder,
            &ClaimTime::read(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
            Renewal::Timed,
            &Retrying::none(),
            SERVICE_KINDS,
            TheHostOfABatch::TheMachinesOwn,
        ));
    assert_eq!(
        recorder
            .upkeeps
            .lock()
            .expect("the control's own list")
            .as_slice(),
        std::slice::from_ref(&repo.worktree),
        "the old record runs the upkeep step the drain has for a kind with no step of its own"
    );
    assert_eq!(
        names(&repo, DONE),
        vec![old.id()],
        "the old snapshot-ahead record is settled as done"
    );
    assert_eq!(
        names(&repo, FAILED),
        Vec::<String>::new(),
        "no old snapshot-ahead record is failed"
    );
    assert_eq!(
        claimed_ids(&repo),
        Vec::<String>::new(),
        "no old snapshot-ahead record is left claimed"
    );
    assert!(
        !drained.changes.iter().any(|change| {
            return matches!(
                change,
                crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::RetryChange::Plan { .. }
            );
        }),
        "an old snapshot-ahead record plans no retry: {:?}",
        drained.changes
    );
    remove(repo.root.as_path());
}

/// What:
///  A `prewarm` record an earlier release queued ends as done without starting any work and without a failure line.
/// Why:
///   The new program copies no Cargo build folder for a new worktree,
///   and a queue on somebody's disk may still hold a `prewarm` record of the old program.
///   Such a record is settled done without starting a handler and without a journal line about a build directory.
///   The record is built the way installed wrapper `0.6.1-alpha.154` wrote a Cargo look record
///   (`package_repair_prewarm.rs` `item_of_payload` and `package_repair_cargo_look_request.rs` `encode` at that release):
///   kind `prewarm`,
///  ref `refs/monochromatic/cargo-prewarm`,
///  and the look payload in `parent`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drainPlannedWithAwaiting(dir, handlers, now, lease, TIMED, retrying, SERVICE_KINDS); expect(recorder.upkeeps).toEqual([]); expect(names(DONE)).toEqual([id])
/// ```
#[test]
fn an_old_prewarm_record_ends_done_without_calling_the_filling() {
    let repo: Repo = repo("work-old-prewarm");
    let old: WorkItem = WorkItem {
        kind: WorkKind::Prewarm,
        repository: repo.worktree.clone(),
        git_dir: repo.common.clone(),
        branch_ref: String::from("refs/monochromatic/cargo-prewarm"),
        oid: String::from(OID),
        parent: String::from(
            "{\"kind\":\"cargo-look\",\"source\":\"/r/repo\",\"manifestDirectories\":[\"/r/worktree\"]}",
        ),
        created: String::from("2026-12-31T23:59:00.000Z"),
        tries: 0,
        transport: false,
    };
    enqueue_all(&repo, std::slice::from_ref(&old));
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    let lines: Vec<String> = journal_of(|| {
        let _drained: Drained =
            crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_planned_with_awaiting(
                repo.common.as_path(),
                &recorder,
                &ClaimTime::read(),
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
                Renewal::Timed,
                &Retrying::none(),
                SERVICE_KINDS,
                TheHostOfABatch::TheMachinesOwn,
            ));
    });
    assert!(
        recorder
            .upkeeps
            .lock()
            .expect("the control's own list")
            .is_empty(),
        "an old prewarm record runs no upkeep"
    );
    assert_eq!(
        names(&repo, DONE),
        vec![old.id()],
        "the old prewarm record is settled as done"
    );
    assert_eq!(
        names(&repo, FAILED),
        Vec::<String>::new(),
        "no old prewarm record is failed"
    );
    assert_eq!(
        claimed_ids(&repo),
        Vec::<String>::new(),
        "no old prewarm record is left claimed"
    );
    assert!(
        !lines
            .iter()
            .any(|line| return line.contains("Cargo build directory")),
        "an old prewarm record writes no failure line about a build directory: {lines:?}"
    );
    remove(repo.root.as_path());
}

/// What:
///  The worker that decided a push needs no new try takes its plan file out of the journal at once,
/// so no round has to replay that forget onto the disk.
/// Why:
///  Finding 3 of the review of `bc3d54f9cd`:
/// the push of a due plan landed and the worker asked the loop to forget the branch,
/// the job that applied the round's changes was given no thread,
/// and the caller then applied the changes without writing:
/// the list forgot the branch,
/// the file stayed,
/// and the next service tried a push that had already landed,
/// with its failure records and a reconcile of a remote that may have moved since.
/// The file goes on the thread that decided it,
/// as the plan a worker promises is already written on that thread (`keep_the_plan`),
/// so the forget reaches the journal before the notice that says the push landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await save(dir, plan); replanning.forget(gitDir, branch); expect(await load(dir)).toEqual([]);
/// ```
#[test]
fn the_worker_that_forgets_a_branch_removes_its_plan_file() {
    let repo: Repo = repo("work-retry-forget-takes-the-file");
    let plans: PathBuf = repo
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let landed: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: repo.common.clone(),
            item: landed.clone(),
            attempt: 3,
        },
    )
    .expect("the due plan the round took");
    let mut replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: Some(plans.clone()),
    };
    await_it(replanning.forget(repo.common.as_path(), BRANCH));
    assert_eq!(
        replanning.changes.len(),
        1,
        "the loop still drops the branch from the list it owns"
    );
    assert!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).is_empty(),
        "the plan of the push that landed is out of the journal, so no later service tries it again"
    );
    remove(repo.root.as_path());
}

/// What:
///  The forget that rests on the proof of a gone repository takes the branch's plan file.
/// Why:
///  The file goes on the thread that decided it,
/// and the proof was a reading of the filesystem a moment before,
/// so this is the last place the directory can be asked before the file is gone:
/// a repository that is still missing keeps its promise as no try,
/// and its file goes with the decision.
/// A file left behind is a push a later start tries again for a repository that cannot answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await save(dir, plan); replanning.forgetWhenUnreachable(goneDir, due); expect(await load(dir)).toEqual([]);
/// ```
#[test]
fn a_gone_repository_takes_the_file_of_its_plan() {
    let gone_repository: Repo = repo("work-retry-forget-when-unreachable");
    let plans: PathBuf = gone_repository
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    // A Git directory the fixture never made, which is what the proof of a deleted repository leaves.
    let gone: PathBuf = gone_repository.root.join("gone").join(".git");
    let due: WorkItem = item(&gone_repository, WorkKind::Push, OID, BRANCH);
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: gone.clone(),
            item: due.clone(),
            attempt: 3,
        },
    )
    .expect("the plan the proof was asked about");
    let mut replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: Some(plans.clone()),
    };
    await_it(replanning.forget_when_unreachable(
        gone.as_path(),
        &Due {
            git_dir: gone.clone(),
            item: due.clone(),
            attempt: 3,
        },
    ));
    assert!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).is_empty(),
        "a repository the filesystem still proves gone ends its plan's file, so no later service tries it again"
    );
    assert!(
        matches!(
            &replanning.changes[0],
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::RetryChange::Forget {
                only_while_unreachable: true,
                ..
            }
        ),
        "the change names the proof it rests on, so the loop asks the filesystem once more: {:?}",
        replanning.changes
    );
    remove(gone_repository.root.as_path());
}

/// What:
///  The forget that rests on the proof of a gone repository keeps the file of a branch whose directory is back.
/// Why:
///  The proof is a reading of the filesystem,
/// and this is the last place the file can be asked about before it goes:
/// a repository renamed back by then is reachable,
///  and its plan is the only scheduled backup of its commits.
/// The change still carries the proof it rests on,
/// so the loop asks the filesystem once more before it drops the branch from the list it owns,
/// and it carries the plan that reading ended,
/// so the list keeps the branch when the directory is there again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await save(dir, plan); replanning.forgetWhenUnreachable(thereDir, due); expect(load(dir)).toHaveLength(1);
/// ```
#[test]
fn a_repository_that_is_back_keeps_the_file_of_its_plan() {
    let back_repository: Repo = repo("work-retry-forget-when-reachable");
    let plans: PathBuf = back_repository
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let back: WorkItem = item(&back_repository, WorkKind::Push, OID, BRANCH);
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: back_repository.common.clone(),
            item: back.clone(),
            attempt: 3,
        },
    )
    .expect("the plan the proof was asked about");
    let mut replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: Some(plans.clone()),
    };
    // The repository is there, so the stale proof ends nothing.
    await_it(replanning.forget_when_unreachable(
        back_repository.common.as_path(),
        &Due {
            git_dir: back_repository.common.clone(),
            item: back.clone(),
            attempt: 3,
        },
    ));
    assert_eq!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).len(),
        1,
        "the file of a repository that is back stays, so the next start tries the push the service still holds"
    );
    assert!(
        matches!(
            &replanning.changes[0],
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::RetryChange::Forget {
                only_while_unreachable: true,
                ..
            }
        ),
        "the change names the proof it rests on, so the loop asks the filesystem once more: {:?}",
        replanning.changes
    );
    remove(back_repository.root.as_path());
}

/// What:
///  A repository that comes back before a round's forget lands keeps the retry of its push,
///  and the drain of that try keeps the plan's file again.
/// Why:
///  The proof that a repository is gone is a reading of the filesystem,
///  and the plan's file goes while that reading holds;
///  the loop asks the filesystem once more before it drops the branch from the list it owns,
///  so a repository renamed back by then keeps the plan the round took out of the list,
///  and the running service tries the push instead of waiting for a restart.
/// The file the worker took is written again by the drain that plans a new try,
///  which is what a service restarted before that try reads.
#[test]
fn a_repository_that_returns_before_the_forget_lands_keeps_its_retry() {
    let returning: Repo = repo("work-retry-forget-returns");
    let plans: PathBuf = returning
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let gone: PathBuf = returning.root.join("gone").join(".git");
    let due: WorkItem = item(&returning, WorkKind::Push, OID, BRANCH);
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        plans.as_path(),
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: gone.clone(),
            item: due.clone(),
            attempt: 3,
        },
    )
    .expect("the plan the proof was asked about");
    let mut replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: Some(plans.clone()),
    };
    await_it(replanning.forget_when_unreachable(
        gone.as_path(),
        &Due {
            git_dir: gone.clone(),
            item: due.clone(),
            attempt: 3,
        },
    ));
    assert!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).is_empty(),
        "the proof of a gone repository ends the file of its plan where it is made"
    );
    // The repository is renamed back while the round still holds the change.
    std::fs::create_dir_all(gone.as_path()).expect("the repository is back");
    let mut retries: PushRetries = PushRetries::restored(FIRST_PAUSE, plans.as_path());
    retries.apply(replanning.changes);

    let due_again: Vec<Due> = retries.take_due(gone.as_path(), Instant::now());
    assert_eq!(
        due_again.len(),
        1,
        "BUG: the service kept no try for a repository that came back before the forget landed"
    );
    assert_eq!(
        due_again[0].item.branch_ref, BRANCH,
        "the try is for the branch the reading ended"
    );
    // The drain of that try keeps the plan's file again, as every drain that plans a try does.
    let next: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: Some(plans.clone()),
    };
    assert!(
        await_it(next.keep_the_plan(gone.as_path(), &due_again[0].item, due_again[0].attempt)),
        "the try's plan is kept"
    );
    assert_eq!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(plans.as_path()).len(),
        1,
        "a service restarted before the try reads the plan of a repository that is there"
    );
    remove(returning.root.as_path());
}

/// What:
///  A retryable answer leaves the record where it is:
/// the round settles nothing for it,
/// so it keeps its lease,
///  and the lease running out is what queues it again with one more try.
/// Why:
///  A copy of the source that cannot be deleted answers `Retry` for a condition that can pass:
/// a busy volume,
/// a full disk,
/// an I/O error.
/// Failing the record drops that work for good,
/// and a record in `failed` is never queued again under its id,
/// so a copy that proved stale then stays on the disk for ever,
///  pinning the source's blocks.
///  The recovery is asked twice,
/// because the rule has two sides and only the pair states it:
/// a claim whose lease has not run out is nobody's to take back,
/// and the same claim one lease later is.
/// Both readings are explicit,
/// never "now" with a lease of nothing:
/// a claim's age is measured in whole milliseconds,
/// so a reading taken a moment after the claim and a lease of nothing are one instant,
/// and that pair says nothing about either side of the rule.
#[test]
fn a_retryable_answer_keeps_the_record_for_a_later_round() {
    let kind: WorkKind = WorkKind::SubvolumeDelete;
    let repo: Repo = repo(format!("work-retryable-{}", kind.name()).as_str());
    let wanted: WorkItem = item(&repo, kind, OID, BRANCH);
    enqueue_all(&repo, std::slice::from_ref(&wanted));
    let retrying: Recorder =
        Recorder::answering(Verdict::Retry(String::from("the volume is busy")));
    // The renewal is driven by this control and driven not at all, so no thread of the round is renaming the claim
    //  the pass below takes: the take of a name a renewal moved is the one race the recovery leaves to the next pass.
    let driver: DrivenRenewal = DrivenRenewal::default();
    let wait: Option<Duration> = drain_with_renewal(
        repo.common.as_path(),
        &retrying,
        &ClaimTime::read(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        Renewal::Driven(&driver),
    );
    assert_eq!(
        claimed_ids(&repo),
        vec![wanted.id()],
        "{}: the record keeps its claim",
        kind.name()
    );
    assert_eq!(
        names(&repo, FAILED),
        Vec::<String>::new(),
        "{}: a retryable answer is no failure",
        kind.name()
    );
    assert!(
        wait.is_some(),
        "{}: the round asks to be woken when that claim runs out",
        kind.name()
    );
    // A reading taken now is a lease short of the claim, so the claim is still the round's and nothing takes it back.
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired(
        work_directory(repo.common.as_path()).as_path(),
        &ClaimTime::read(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES,
    );
    assert_eq!(
        claimed_ids(&repo),
        vec![wanted.id()],
        "{}: a claim whose lease has not run out is left alone",
        kind.name()
    );
    // The lease has run out, which is what the wait above asked for: the record is queued again with one more try.
    // The reading is two leases after the claim, not one, because a claim at exactly its lease still holds its record
    //  (`work_item_tests.rs`, "a lease at its limit still holds"), and a claim's age is measured in whole milliseconds:
    //  one lease after the claim is the same instant when nothing measurable has passed, which is how a reading and a
    //  lease of nothing made this control pass or fail with the host's speed (release gate on `fc9f7f5f4b`, 2026-11-11).
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired(
        work_directory(repo.common.as_path()).as_path(),
        &ClaimTime::read().advanced(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE.saturating_mul(2)),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES,
    );
    assert_eq!(
        names(&repo, PENDING),
        vec![wanted.id()],
        "{}: the record waits for the next round",
        kind.name()
    );
    drain(
        repo.common.as_path(),
        &Recorder::answering(Verdict::Done),
        &ClaimTime::read(),
    );
    assert_eq!(
        names(&repo, DONE),
        vec![wanted.id()],
        "{}: the round after it finishes the work",
        kind.name()
    );
    remove(repo.root.as_path());
}

/// What:
///  The line a planned push retry writes names the repository the push is of.
/// Why:
///  One journal covers every worktree of the machine,
///  and a branch name is the same in all of them:
///  `fix/main`,
///  `main`,
///  so a retry line that names only the branch and the commit cannot say which worktree's push it plans,
///  and the person who reads it after a jam cannot find the commit it speaks of
///  (a Kimi K3.1 Pro review of this branch,
///  its finding that scheduled push-retry lines still omit the repository).
#[test]
fn the_line_a_planned_retry_writes_names_its_repository() {
    let repo: Repo = repo("work-retry-names-its-repository");
    let newest: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    let mut replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: None,
    };
    let entries: Vec<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
            let _said: PlannedRetry = await_it(planned_retry(
                repo.common.as_path(),
                &mut replanning,
                FIRST_PAUSE,
                &newest,
                1,
                "the network is down",
            ));
        });
    let said: Vec<String> = entries
        .iter()
        .map(|entry| {
            return entry.message.clone();
        })
        .collect();
    let line: &String = said
        .iter()
        .find(|line| {
            return line.contains("push will be tried again");
        })
        .unwrap_or_else(|| panic!("the retry is said: {said:?}"));
    assert!(
        line.contains(&format!("repository={:?}", repo.worktree)),
        "the line names the worktree whose push it plans, quoted so a path with a space stays one field: {line}"
    );
    assert!(
        entries.iter().any(|entry| {
            return entry.fields.iter().any(|(name, value)| {
                return name == "CLI_GIT_REPOSITORY"
                    && *value == repo.worktree.display().to_string();
            });
        }),
        "the journal field names it too: {entries:?}"
    );
    remove(repo.root.as_path());
}

/// What:
///  A planned retry of a push whose connection was refused before data moved is due in seconds,
///  and its words say those seconds,
///  not the 80 the usual doubling schedule reached.
/// Why:
///  On 2026-12-18 the commit service's pushes met refused or reset connections for minutes,
///  and the next retry waited 80 seconds once the schedule had doubled past the outage's start.
///  A failure that is not a lost connection keeps its old pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = plannedRetry(..., 4, connectionRefused);
/// expect(said.words).toContain('in 8 seconds');
/// expect(plan.due - now).toBeLessThan(10 seconds);
/// ```
#[test]
fn a_planned_retry_after_a_lost_connection_comes_after_seconds_not_eighty() {
    let repo: Repo = repo("work-retry-lost-connection");
    let newest: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    let mut replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: None,
    };
    let before: Instant = Instant::now();
    let said: PlannedRetry = await_it(planned_retry(
        repo.common.as_path(),
        &mut replanning,
        FIRST_PAUSE,
        &newest,
        4,
        "fatal: unable to access 'https://github.com/Aquaticats/Monochromatic.git/': Failed to connect to github.com:443 after 30000 ms: Could not connect to server\n",
    ));
    assert!(
        said.words.contains("in 8 seconds (try 5)"),
        "the record names the shorter wait: {}",
        said.words
    );
    let due: Option<Instant> = replanning.changes.iter().find_map(|change| {
        return match change {
            crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::RetryChange::Plan {
                due,
                ..
            } => Some(*due),
            _ => None,
        };
    });
    let due_at: Instant = due.expect("the plan was kept");
    assert!(
        due_at.duration_since(before) <= Duration::from_secs(10),
        "the plan is due within seconds: {:?}",
        due_at.duration_since(before)
    );
    remove(repo.root.as_path());
}

/// The names of the records of the work directory `work` in `state`,
/// sorted,
/// so a handler can say what the person's other records looked like while its own work ran.
fn names_in(
    work: &Path,
    state: &str,
) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(state_directory(work, state))
        .map(|listing| {
            return listing
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        })
        .unwrap_or_default();
    found.sort();
    return found;
}

/// The length of a slice one round of these controls may start housekeeping for,
/// short enough that one item of theirs spends it.
const A_SLICE_ONE_ITEM_SPENDS: Duration = Duration::from_millis(20);

/// How long one item of these controls is inside its work,
/// several times the slice above,
/// so the work a batch starts is what spends it.
const ONE_ITEM_TAKES: Duration = Duration::from_millis(150);

/// How many items of a kind one of these controls queues at once.
const A_BATCH: usize = 4;

/// What:
///  A handler of the drain's batches that a control makes slow,
///  refusing,
///  or stopping unexpectedly,
///  naming each item by the branch its record carries,
///  and saying what the work directory held when that item's own work ended.
/// Why:
///   The guarantees these controls are about are about what happens while one item of a wave still runs:
/// whether the round started a batch it had no room for,
/// whether a finished item is settled before its slow sibling ends,
/// and whether one item's failure takes its siblings with it.
/// A pause stands for the slow work a kind really does,
/// and the reading of the work directory is taken inside the work,
/// so no clock is compared against the host's load.
struct Controlled {
    /// How long each named item is inside its work;
    /// one not named answers at once.
    takes: Vec<(String, Duration)>,
    /// The names whose work is refused,
    /// with the reason the server gives.
    refuses: Vec<(String, String)>,
    /// The names whose work stops unexpectedly.
    panics: Vec<String>,
    /// What the work directory held in `failed` when each item's own work ended,
    /// by name.
    seen: Mutex<Vec<(String, Vec<String>)>>,
    /// The work directory the records live in.
    work: PathBuf,
}

impl Controlled {
    /// A handler of `work` that answers every item at once with done.
    fn answering_at_once(work: &Path) -> Controlled {
        return Controlled {
            takes: Vec::new(),
            refuses: Vec::new(),
            panics: Vec::new(),
            seen: Mutex::new(Vec::new()),
            work: work.to_path_buf(),
        };
    }

    /// The name a record is known by here:
    /// the branch it carries,
    /// which two records of one kind may not share in one work directory.
    fn name_of(item: &WorkItem) -> String {
        return item.branch_ref.clone();
    }

    /// Be inside one item's work and say what the work directory held at its end.
    async fn work_an_item(
        &self,
        item: &WorkItem,
    ) {
        let name: String = Controlled::name_of(item);
        let takes: Duration = self
            .takes
            .iter()
            .find(|(named, _)| {
                return *named == name;
            })
            .map_or(Duration::ZERO, |(_, takes)| {
                return *takes;
            });
        if !takes.is_zero() {
            tokio::time::sleep(takes).await;
        }
        let failed: Vec<String> = names_in(self.work.as_path(), FAILED);
        self.seen
            .lock()
            .expect("the control's own list")
            .push((name, failed));
    }
}

impl WorkHandlers for Controlled {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        return Verdict::Done;
    }

    fn push_awaiting<'a>(
        &'a self,
        items: &'a [WorkItem],
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return Box::pin(async move {
            let Some(newest) = items.last() else {
                return Verdict::Done;
            };
            self.work_an_item(newest).await;
            let name: String = Controlled::name_of(newest);
            if self.panics.contains(&name) {
                panic!("a push handler stopped unexpectedly");
            }
            return match self.refuses.iter().find(|(named, _)| {
                return *named == name;
            }) {
                Some((_, reason)) => Verdict::Failed(reason.clone()),
                None => Verdict::Done,
            };
        });
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn trash(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn trash_awaiting<'a>(
        &'a self,
        item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return Box::pin(async move {
            self.work_an_item(item).await;
            let name: String = Controlled::name_of(item);
            if self.panics.contains(&name) {
                panic!("a trash handler stopped unexpectedly");
            }
            return match self.refuses.iter().find(|(named, _)| {
                return *named == name;
            }) {
                Some((_, reason)) => Verdict::Failed(reason.clone()),
                None => Verdict::Done,
            };
        });
    }
}

/// What one drain of these controls answered and what it left.
struct DrainOfAControl {
    /// How soon the drain asked to be looked at again.
    look_again: Option<Duration>,
    /// What the handler saw when each item's own work ended.
    seen: Vec<(String, Vec<String>)>,
}

/// Run one drain of `kinds` over `repo` with `handler`,
/// awaited inside the process's runtime,
/// as a round of the service reaches it.
fn drain_with(
    repo: &Repo,
    handler: &Controlled,
    kinds: &'static [WorkKind],
    slice: Duration,
    host: TheHostOfABatch,
) -> DrainOfAControl {
    let mut replanning: Replanning = Replanning {
        first: None,
        changes: Vec::new(),
        plans: None,
    };
    let common: PathBuf = repo.common.clone();
    let look_again: Option<Duration> =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async move {
            return crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_pending_claims::drain_pending_awaiting(
                common.as_path(),
                handler,
                &ClaimTime::read(),
                CLAIM_LEASE,
                Renewal::Timed,
                &mut replanning,
                kinds,
                slice,
                host,
            )
            .await;
        })
        .expect("the process runtime runs the drain");
    let seen: Vec<(String, Vec<String>)> =
        std::mem::take(&mut *handler.seen.lock().expect("the control's own list"));
    return DrainOfAControl {
        look_again,
        seen,
    };
}

/// What:
///  A round starts no housekeeping item of a batch after its slice is spent,
///  so a batch of any size does not begin in full.
/// Why:
///   A trash of one removed worktree is hundreds of thousands of removals,
/// and a round that started every trash it found spent hours in them while a relink,
/// a review or a snapshot that arrived in the meantime was claimed only when the whole batch was over
/// (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
/// The slice is asked as each item starts,
/// so the first item starts whatever its slice has spent and the rest keep their turn for a later round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const drained = await drain(world, A_SLICE_ONE_ITEM_SPENDS, A_BATCH); expect(names(DONE)).toHaveLength(1); expect(drained.lookAgain).toBe(LOOK_AGAIN)
/// ```
#[test]
fn a_round_starts_no_housekeeping_item_of_a_batch_after_its_slice_is_spent() {
    let repo: Repo = repo("work-housekeeping-batch-slice");
    // One record an item: a trash's id is its kind and its object name, so each one names an object of its own.
    let items: Vec<WorkItem> = (0..A_BATCH)
        .map(|at| {
            return item(
                &repo,
                WorkKind::Trash,
                format!("{at:040x}").as_str(),
                format!("refs/cli-git/trash-{at}").as_str(),
            );
        })
        .collect();
    enqueue_all(&repo, items.as_slice());
    let work: PathBuf = work_directory(repo.common.as_path());
    let mut handler: Controlled = Controlled::answering_at_once(work.as_path());
    for entry in &items {
        handler
            .takes
            .push((Controlled::name_of(entry), ONE_ITEM_TAKES));
    }
    // One item at a time, so each item's own pause is what the slice is read against: the width of a batch is the
    //  host's answer, so this states a host of one CPU rather than changing every other test's width (issue 6567).
    let drained: DrainOfAControl = drain_with(
        &repo,
        &handler,
        SERVICE_KINDS,
        A_SLICE_ONE_ITEM_SPENDS,
        TheHostOfABatch::Stated(A_HOST_THAT_RUNS_ONE_ITEM_AT_A_TIME),
    );
    assert_eq!(
        names(&repo, DONE).len(),
        1,
        "a 20 ms slice starts one 150 ms trash and no more"
    );
    assert_eq!(
        names(&repo, PENDING).len(),
        items.len() - 1,
        "the housekeeping the round did not start waits for a later round"
    );
    assert!(names(&repo, FAILED).is_empty(), "no item was failed");
    assert!(
        names(&repo, CLAIMED).is_empty(),
        "nothing the round did not start stays claimed"
    );
    assert_eq!(
        drained.look_again,
        Some(crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::LOOK_AGAIN_AFTER_DEFERRING),
        "the round asks to be looked at again for the housekeeping it left"
    );
    remove(repo.root.as_path());
}

/// What:
///  A push that is refused is settled,
///  and its notice written,
///  while its slow sibling of the same wave still runs.
/// Why:
///   A commit handed to the service must land or be reported,
/// and the report came no later than the slowest push of the wave beside it:
/// with a silent server that is the push deadline (30 s) or the connected push's quiet window (150 s),
/// and a service killed in that window left the finished push claimed,
/// to be pushed again after the lease.
/// Each item of a wave is settled when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drain(twoBranches); expect(handler.sawWhileTheSlowOneRan()).toContain('push-…-fast')
/// ```
#[test]
fn a_push_that_is_refused_is_settled_while_its_slow_sibling_still_runs() {
    let repo: Repo = repo("work-push-settled-as-it-ends");
    let fast: String = String::from("refs/heads/fast");
    let slow: String = String::from("refs/heads/slow");
    enqueue_all(
        &repo,
        &[
            item(&repo, WorkKind::Push, OID, fast.as_str()),
            item(&repo, WorkKind::Push, OTHER_OID, slow.as_str()),
        ],
    );
    let work: PathBuf = work_directory(repo.common.as_path());
    let mut handler: Controlled = Controlled::answering_at_once(work.as_path());
    handler.takes.push((slow.clone(), ONE_ITEM_TAKES));
    handler
        .refuses
        .push((fast.clone(), String::from("the server refused the branch")));
    let drained: DrainOfAControl = drain_with(
        &repo,
        &handler,
        PUSH_KINDS,
        crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND,
        TheHostOfABatch::Stated(A_HOST_THAT_BOUNDS_NO_BATCH),
    );
    let at_the_slow_branch: &Vec<String> = &drained
        .seen
        .iter()
        .find(|(name, _)| {
            return *name == slow;
        })
        .unwrap_or_else(|| panic!("the slow branch is pushed: {:?}", drained.seen))
        .1;
    assert!(
        at_the_slow_branch.iter().any(|name| {
            return name.starts_with("push-") && name.contains(&OID[..8]);
        }),
        "the refusal of the fast branch is on record while the slow branch is still pushing: {at_the_slow_branch:?}"
    );
    assert_eq!(
        names(&repo, FAILED).len(),
        1,
        "the refused push is failed and the slow one is done"
    );
    assert_eq!(names(&repo, DONE).len(), 1, "the slow push is done");
    assert!(
        names(&repo, CLAIMED).is_empty(),
        "no record of the wave stays claimed"
    );
    remove(repo.root.as_path());
}

/// What:
///  One push handler that stops unexpectedly ends that push alone:
///  its record is settled as failed with what happened,
///  its sibling is settled as done,
///  and the round goes on.
/// Why:
///   A wave polls every item of it on one task,
/// so a panic in one item used to unwind the whole drain and leave both records claimed,
/// including the one whose work had finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drain(twoBranches); // the drain returns; expect(names(FAILED)).toHaveLength(1); expect(names(DONE)).toHaveLength(1)
/// ```
#[test]
fn a_push_handler_that_stops_unexpectedly_ends_its_own_record_and_not_the_round() {
    let repo: Repo = repo("work-push-that-stops");
    let fine: String = String::from("refs/heads/fine");
    let boom: String = String::from("refs/heads/boom");
    enqueue_all(
        &repo,
        &[
            item(&repo, WorkKind::Push, OID, fine.as_str()),
            item(&repo, WorkKind::Push, OTHER_OID, boom.as_str()),
        ],
    );
    let work: PathBuf = work_directory(repo.common.as_path());
    let mut handler: Controlled = Controlled::answering_at_once(work.as_path());
    handler.panics.push(boom.clone());
    let _drained: DrainOfAControl = drain_with(
        &repo,
        &handler,
        PUSH_KINDS,
        crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND,
        TheHostOfABatch::Stated(A_HOST_THAT_BOUNDS_NO_BATCH),
    );
    assert_eq!(
        names(&repo, DONE).len(),
        1,
        "the sibling whose push finished is settled as done"
    );
    assert_eq!(
        names(&repo, FAILED).len(),
        1,
        "the push that stopped is settled as failed"
    );
    assert!(
        names(&repo, CLAIMED).is_empty(),
        "no record of the wave stays claimed"
    );
    let shown: Vec<String> = take_push_failures(repo.common.as_path());
    assert!(
        shown.iter().any(|line| {
            return line.contains("stopped unexpectedly");
        }),
        "the person is told what happened, so the commit is reported and not lost: {shown:?}"
    );
    remove(repo.root.as_path());
}

/// What:
///  A round whose first claim step got no place asks to be looked at again,
///  so the pending push it could not claim is not left waiting for a wake nobody sends.
/// Why:
///   The claim step of a round is a job of the process's blocking bound with a ceiling,
/// and a round that answered "no place" claimed nothing:
/// the push record stays `pending` and the person's commit is not backed up.
/// Nothing else wakes this work directory for it,
/// so the round names the pause it wants and the one loop that will come back looks again
/// (`housekeeping_of_one_round.rs`).
#[test]
fn a_round_whose_claim_step_got_no_place_asks_to_be_looked_at_again() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_round_whose_claim_step_got_no_place_asks_to_be_looked_at_again",
        || {
            use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::ONE_PLACE;
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::hold_the_blocking_jobs_to(
                ONE_PLACE,
            );
            assert_eq!(
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::budgeted_blocking_jobs(),
                ONE_PLACE,
                "this control is the only holder of the process's one place"
            );
            // The claim step is given a ceiling a control reaches in a moment instead of the shipped sixty seconds.
            crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_storage_step_awaited::hold_the_claim_steps_to(
                A_SLICE_ONE_ITEM_SPENDS,
            );
            let repo: Repo = repo("work-claim-step-with-no-place");
            enqueue_all(&repo, &[item(&repo, WorkKind::Push, OID, BRANCH)]);
            // A job of the process's bound holds the only place while the round asks for it.
            let (holding, held) = std::sync::mpsc::channel::<()>();
            let place = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
                let _held =
                    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget(
                        move || {
                            let _told = holding.send(());
                            std::thread::sleep(ONE_ITEM_TAKES.mul_f32(4.0));
                        },
                    )
                    .await;
            });
            assert!(
                place.is_some(),
                "the runtime starts the job that holds the only place"
            );
            assert!(
                held.recv_timeout(ONE_ITEM_TAKES.mul_f32(4.0)).is_ok(),
                "the job that holds the only place started"
            );
            let drained: DrainOfAControl = drain_with(
                &repo,
                &Controlled::answering_at_once(work_directory(repo.common.as_path()).as_path()),
                PUSH_KINDS,
                crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND,
                TheHostOfABatch::Stated(A_HOST_THAT_BOUNDS_NO_BATCH),
            );
            assert_eq!(
                drained.look_again,
                Some(crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::LOOK_AGAIN_AFTER_DEFERRING),
                "a round that could not claim this directory's records asks to be looked at again"
            );
            assert_eq!(
                names(&repo, PENDING).len(),
                1,
                "nothing was claimed, so the push still waits"
            );
            remove(repo.root.as_path());
        },
    );
}

/// What:
///  A retry plan carries the newest record of a branch and nothing else,
///  so the older records claimed with it keep no value when they settle.
/// Why:
///   The plan queues one record id,
/// and the values of a record nobody will run again are a credential kept for nothing
///  (`push_record_waiting_for_its_programs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const older = await drainTwoPushes(); expect(held(older)).toBeUndefined(); expect(held(newest)).toBeDefined();
/// ```
#[test]
fn a_plan_that_carries_the_newest_push_gives_up_the_older_records_values() {
    let programs =
        |path: &str| -> crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms {
            return crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
                OsString::from("PATH"),
                OsString::from(path),
            )]);
        };
    let retrying: Recorder =
        Recorder::answering(Verdict::Retry(String::from("the network is down")));
    let planned: Repo = repo("work-retry-programs-two-members");
    let older: WorkItem = item(&planned, WorkKind::Push, OID, BRANCH);
    let newest: WorkItem = item(&planned, WorkKind::Push, THIRD_OID, BRANCH);
    enqueue_all(&planned, &[older.clone(), newest.clone()]);
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        older.git_dir.as_path(),
        older.id().as_str(),
        programs("/older/bin:/usr/bin"),
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        newest.git_dir.as_path(),
        newest.id().as_str(),
        programs("/newest/bin:/usr/bin"),
    );
    let plans: PathBuf = planned
        .root
        .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let _drained: Drained = drain_planned(
        planned.common.as_path(),
        &retrying,
        &ClaimTime::read(),
        &Retrying {
            first: Some(FIRST_PAUSE),
            due: Vec::new(),
            plans: Some(plans),
        },
    );
    assert_eq!(
        names(&planned, FAILED).len(),
        2,
        "both records settled failed together"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            older.git_dir.as_path(),
            older.id().as_str()
        ),
        None,
        "the older record is settled failed and no plan carries it, so it keeps no value"
    );
    assert!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            newest.git_dir.as_path(),
            newest.id().as_str()
        )
        .is_some(),
        "the plan queues the newest record again, so its next try keeps the values the command that asked for it gave"
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget_every(planned.common.as_path());
    remove(planned.root.as_path());
}

/// What:
///  A repository the filesystem proves gone gives up the programs and transport settings of its push records,
///  with the plans that tried them.
/// Why:
///   A service that finds its repository deleted has nothing left to deliver,
/// and a value of a record nothing
///  will run keeps a command line that can hold a password (`push_record_waiting_for_its_programs`).
/// The worktree beside it keeps its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await endThePlansOfGoneRepository(dir, proof); expect(held(dir)).toBeUndefined(); expect(held(kept)).toBeDefined();
/// ```
#[test]
fn a_repository_proved_gone_gives_up_the_values_of_its_push_records() {
    let gone: Repo = repo("work-programs-of-a-gone-repository");
    let kept: Repo = repo("work-programs-of-a-repository-that-is-there");
    let gone_item: WorkItem = item(&gone, WorkKind::Push, OID, BRANCH);
    let kept_item: WorkItem = item(&kept, WorkKind::Push, OID, BRANCH);
    let programs =
        |path: &str| -> crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms {
            return crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
                OsString::from("PATH"),
                OsString::from(path),
            )]);
        };
    let kept_programs: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms =
        programs("/kept/bin:/usr/bin");
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        gone_item.git_dir.as_path(),
        gone_item.id().as_str(),
        programs("/gone/bin:/usr/bin"),
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        kept_item.git_dir.as_path(),
        kept_item.id().as_str(),
        kept_programs.clone(),
    );
    let unreachable: crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::GitDirUnreachable =
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::GitDirUnreachable {
            path: gone.common.clone(),
            reason: String::from("No such file or directory (os error 2)"),
        };
    let proof: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::Gone =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::Gone {
            nearest: gone.root.clone(),
            because:
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::GoneBecause::OrdinaryDirectory,
        };
    let retrying: Retrying = Retrying {
        first: None,
        due: Vec::new(),
        plans: None,
    };
    let _drained: Drained = await_it(crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_unreachable_repository_plans::end_the_plans_of_a_gone_repository_awaiting(
        gone.common.as_path(),
        &retrying,
        &unreachable,
        &proof,
    ));
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            gone_item.git_dir.as_path(),
            gone_item.id().as_str()
        ),
        None,
        "a repository proved gone has no push that can run, so it keeps no value"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            kept_item.git_dir.as_path(),
            kept_item.id().as_str()
        ),
        Some(kept_programs),
        "the repository beside it keeps its own values"
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget_every(kept.common.as_path());
    remove(gone.root.as_path());
    remove(kept.root.as_path());
}

/// What:
///  The five names the service's own environment holds are removed from a push that carries a list of its own,
///  and the command's values stand in their place,
///  so a value the manager fixed never speaks for the command that asked.
/// Why:
///   Replacing only the names that travelled would let the manager's `GIT_SSH_COMMAND`,
/// `GIT_SSH`,
/// `GIT_PROXY_COMMAND` or `GIT_EXEC_PATH` decide how a push whose command set none of them reaches its remote,
/// and its `PATH` decide which `git-lfs` the push runs,
/// which is the defect the carried list exists for
///  (`push_record_waiting_for_its_programs`).
/// The names are the ones the service held,
/// and the push is the one the command asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [inherited, overlay] = pushEnvironmentOf(serviceHeld, someShellList); expect(everyCarriedName(inherited, overlay)).toBeUndefined();
/// ```
#[test]
fn the_five_names_the_service_held_are_removed_from_a_push_that_carries_a_list() {
    let service_held: Vec<(OsString, OsString)> = vec![
        (
            OsString::from("GIT_SSH_COMMAND"),
            OsString::from("ssh -i /nowhere/service-fake"),
        ),
        (
            OsString::from("GIT_SSH"),
            OsString::from("/nowhere/service-fake-ssh"),
        ),
        (
            OsString::from("GIT_PROXY_COMMAND"),
            OsString::from("nc /nowhere/service-fake"),
        ),
        (
            OsString::from("GIT_EXEC_PATH"),
            OsString::from("/nowhere/service-fake-exec"),
        ),
    ];
    let shell: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms =
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
            OsString::from("PATH"),
            OsString::from("/shell/bin:/usr/bin"),
        )]);
    let (inherited, overlay): (Vec<(OsString, OsString)>, Vec<(OsString, OsString)>) =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_push_environment::push_environment_of(
            service_held.as_slice(),
            Some(&shell),
        );
    let environment: Vec<(OsString, OsString)> =
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay(
            inherited.as_slice(),
            overlay.as_slice(),
        );
    for name in [
        "GIT_SSH_COMMAND",
        "GIT_SSH",
        "GIT_PROXY_COMMAND",
        "GIT_EXEC_PATH",
    ] {
        assert_eq!(
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(environment.as_slice(), name),
            None,
            "{name} the service held is not the shell's, so the push has none"
        );
    }
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(environment.as_slice(), "PATH"),
        Some(OsString::from("/shell/bin:/usr/bin")),
        "the push searches the folders the command that asked for it searched"
    );
}

/// What:
///  A `PATH` the request could not carry keeps the service's own list,
///  and the words that say whose list was searched say the service's.
/// Why:
///   The value is not text,
/// and a protocol line cannot hold it without inventing bytes;
/// removing the manager's value as well left the push's Git with no `PATH` at all,
/// so the upload searched no folder and reported `none (the list is empty)` (L1 of the alpha.45 release pass).
///  The service's list is at least a list a person can act on,
/// and the refusal names it rather than a shell that never ran the search.
/// The name the command left unset keeps none of the manager's,
/// which is the state the removal exists for.
#[test]
fn a_path_that_could_not_travel_keeps_the_services_own_list_and_says_so() {
    use std::os::unix::ffi::OsStringExt;
    // What: A program list the request cannot carry, beside a name the request left unset.
    // Why:  `PATH` is never absent from this process's own environment, so the list the push really searches is read from the
    //  marker and the `GIT_EXEC_PATH` the service held, and the silence of the second name is the state the removal keeps.
    let service_held: Vec<(OsString, OsString)> = vec![
        (
            OsString::from("PATH"),
            OsString::from("/usr/local/bin:/usr/bin:/bin"),
        ),
        (
            OsString::from("GIT_EXEC_PATH"),
            OsString::from("/usr/lib/git-core"),
        ),
        (
            OsString::from("GIT_SSH_COMMAND"),
            OsString::from("ssh -i /nowhere/service-fake"),
        ),
    ];
    let shell: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms =
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[
            (
                OsString::from("PATH"),
                OsString::from_vec(b"/shell/\xff/bin:/usr/bin".to_vec()),
            ),
            (
                OsString::from("GIT_EXEC_PATH"),
                OsString::from_vec(b"/shell/\xff/git-core".to_vec()),
            ),
        ]);
    assert_eq!(
        shell.not_text,
        vec![String::from("PATH"), String::from("GIT_EXEC_PATH")],
        "the values the control set cannot travel"
    );
    let (inherited, overlay): (Vec<(OsString, OsString)>, Vec<(OsString, OsString)>) =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_push_environment::push_environment_of(
            service_held.as_slice(),
            Some(&shell),
        );
    let environment: Vec<(OsString, OsString)> =
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay(
            inherited.as_slice(),
            overlay.as_slice(),
        );
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(
            environment.as_slice(),
            "GIT_EXEC_PATH"
        ),
        Some(OsString::from("/usr/lib/git-core")),
        "a program list the request could not carry keeps the service's own value"
    );
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(
            environment.as_slice(),
            "GIT_SSH_COMMAND"
        ),
        None,
        "a name the command left unset keeps none of the manager's"
    );
    // What: The refusal names the list the push searched, and a push that searched nothing is what the fix removes.
    // Why:  A `PATH` whose value could not travel leaves the service's own list in the environment, so the words must not
    //  claim the request's.
    let search: crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_program_search::ProgramSearch =
        crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_program_search::ProgramSearch::of(environment.as_slice());
    assert_eq!(
        search.source,
        crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_program_search::ProgramSearchSource::ServiceEnvironment,
        "the refusal names the list the push really searched"
    );
    assert_eq!(
        search.path,
        std::env::var_os("PATH").unwrap_or_default(),
        "the push searches a list rather than none at all"
    );
}

/// What:
///  A transport value the request could not carry keeps none of the manager's transport settings.
/// Why:
///   A way out of the network the person chose may carry credentials the manager's way does not,
/// so the manager's command line must not speak for it;
/// keeping the manager's value would send the commit through a transport nobody asked for,
/// which is the incident the carried list exists for,
/// and the push stops instead (`service_work`).
#[test]
fn a_transport_value_that_could_not_travel_keeps_none_of_the_managers() {
    use std::os::unix::ffi::OsStringExt;
    let service_held: Vec<(OsString, OsString)> = vec![
        (
            OsString::from("PATH"),
            OsString::from("/usr/local/bin:/usr/bin:/bin"),
        ),
        (
            OsString::from("GIT_SSH_COMMAND"),
            OsString::from("ssh -i /nowhere/service-fake"),
        ),
    ];
    let shell: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms =
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[
            (
                OsString::from("PATH"),
                OsString::from("/shell/bin:/usr/bin"),
            ),
            (
                OsString::from("GIT_SSH_COMMAND"),
                OsString::from_vec(b"ssh -i /nowhere/\xff".to_vec()),
            ),
        ]);
    assert!(
        shell.transport,
        "the command chose a transport, whichever way it spelled the value"
    );
    let (inherited, overlay): (Vec<(OsString, OsString)>, Vec<(OsString, OsString)>) =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_push_environment::push_environment_of(
            service_held.as_slice(),
            Some(&shell),
        );
    let environment: Vec<(OsString, OsString)> =
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay(
            inherited.as_slice(),
            overlay.as_slice(),
        );
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(
            environment.as_slice(),
            "GIT_SSH_COMMAND"
        ),
        None,
        "the manager's transport is not the command's, so the push has none and stops"
    );
    assert_eq!(
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(environment.as_slice(), "PATH"),
        Some(OsString::from("/shell/bin:/usr/bin")),
        "a value that could travel does, and it replaces the manager's"
    );
}

/// What:
///  The line a planned push retry writes never ends with an empty cause:
///  a push whose own output holds no reason is named as one that said nothing.
/// Why:
///   The cause is the only field of that line that says what went wrong,
/// and a push that printed nothing left it empty:
/// the journal of a gate on `2026-11-21` said `cause:` and no more for the push of `refs/heads/other` of
/// `lfs_hang::two_worktrees_committing_at_once_with_a_slow_upload_both_finish_without_waiting_for_each_other`,
/// so a killed push could not be told from a refused one.
///   The push's own words are still the cause whenever it has any,
/// which is the second arm below and the control of the first.
#[test]
fn the_line_a_planned_retry_writes_never_leaves_its_cause_empty() {
    let repo: Repo = repo("work-retry-cause-never-empty");
    let newest: WorkItem = item(&repo, WorkKind::Push, OID, BRANCH);
    let mut replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: None,
    };
    let entries: Vec<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
            // A handler that answered with no words at all leaves the text every line here is built from empty.
            let _said: PlannedRetry = await_it(planned_retry(
                repo.common.as_path(),
                &mut replanning,
                FIRST_PAUSE,
                &newest,
                1,
                "",
            ));
        });
    let said: Vec<String> = entries
        .iter()
        .map(|entry| {
            return entry.message.clone();
        })
        .collect();
    let line: &String = said
        .iter()
        .find(|line| {
            return line.contains("push will be tried again");
        })
        .unwrap_or_else(|| panic!("the retry is said: {said:?}"));
    assert!(
        line.contains("cause: the push said nothing about why it failed"),
        "a push that said nothing is named as one: {line}"
    );
    assert!(
        !line.trim_end().ends_with("cause:"),
        "the cause is never left empty: {line}"
    );
    // The control: a push whose output names its failure keeps those words as the cause.
    let mut second_replanning: Replanning = Replanning {
        first: Some(FIRST_PAUSE),
        changes: Vec::new(),
        plans: None,
    };
    let second_entries: Vec<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
            let _said: PlannedRetry = await_it(planned_retry(
                repo.common.as_path(),
                &mut second_replanning,
                FIRST_PAUSE,
                &newest,
                2,
                "the network is down",
            ));
        });
    let second_said: Vec<String> = second_entries
        .iter()
        .map(|entry| {
            return entry.message.clone();
        })
        .collect();
    let second_line: &String = second_said
        .iter()
        .find(|candidate| {
            return candidate.contains("push will be tried again");
        })
        .unwrap_or_else(|| panic!("the retry is said: {second_said:?}"));
    assert!(
        second_line.contains("cause: the network is down"),
        "the program's own line is the cause: {second_line}"
    );
    remove(repo.root.as_path());
}

/// The lines of the journal that record a push,
/// among the captured entries of one drain.
fn pushed_lines(
    entries: &[crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured]
) -> Vec<String> {
    return entries
        .iter()
        .filter(|entry| {
            return entry.message.starts_with("pushed ");
        })
        .map(|entry| {
            return entry.message.clone();
        })
        .collect();
}

/// Whatever a push came to,
/// its line says each step,
/// a step that did not run is 0,
/// and the steps add up to the whole:
/// these handlers start nothing,
/// so all their time is planning.
#[test]
fn the_line_of_a_push_names_every_step_whatever_the_push_came_to() {
    let answers: [(&str, Verdict); 4] = [
        ("done", Verdict::Done),
        (
            "failed",
            Verdict::Failed(String::from("remote: permission denied")),
        ),
        (
            "retrying",
            Verdict::Retry(String::from("the connection was lost")),
        ),
        (
            "skipped",
            Verdict::Skipped(String::from("the branch is gone")),
        ),
    ];
    for (outcome, verdict) in answers {
        let repo: Repo = repo(format!("work-push-steps-{outcome}").as_str());
        enqueue_all(&repo, &[item(&repo, WorkKind::Push, OID, BRANCH)]);
        let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
            drain(
                repo.common.as_path(),
                &Recorder::answering(verdict),
                &ClaimTime::read(),
            );
        });
        let lines: Vec<String> = pushed_lines(entries.as_slice());
        assert_eq!(lines.len(), 1, "{entries:?}");
        assert!(
            lines[0].contains(format!("outcome={outcome} push_ms=").as_str()),
            "{}",
            lines[0]
        );
        let read: PushLine = read_adding_up(lines[0].as_str());
        assert_eq!(read.git_lfs, "not_started", "{}", lines[0]);
        for field in [
            "verified_ms",
            "lfs_query_ms",
            "pointer_scan_ms",
            "lfs_upload_ms",
            "git_push_ms",
            "after_push_ms",
        ] {
            assert_eq!(read.step(field), 0, "{field}: {}", lines[0]);
        }
        remove(repo.root.as_path());
    }
}

/// A push whose handler stopped unexpectedly still says how long it had run,
/// and its steps add up to that.
#[test]
fn the_line_of_a_push_whose_handler_stopped_says_the_time_it_ran() {
    const RAN: Duration = Duration::from_millis(300);
    let repo: Repo = repo("work-push-steps-stopped");
    let work: PathBuf = work_directory(repo.common.as_path());
    let mut handler: Controlled = Controlled::answering_at_once(work.as_path());
    handler.takes = vec![(String::from(BRANCH), RAN)];
    handler.panics = vec![String::from(BRANCH)];
    enqueue_all(&repo, &[item(&repo, WorkKind::Push, OID, BRANCH)]);
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        drain(repo.common.as_path(), &handler, &ClaimTime::read());
    });
    let lines: Vec<String> = pushed_lines(entries.as_slice());
    assert_eq!(lines.len(), 1, "{entries:?}");
    let read: PushLine = read_adding_up(lines[0].as_str());
    assert!(read.push_ms >= RAN.as_millis(), "{}", lines[0]);
    assert!(read.step("plan_ms") >= RAN.as_millis(), "{}", lines[0]);
    remove(repo.root.as_path());
}

/// A try the retry plan makes that does not land leaves one line with the same step fields as a landed one,
/// saying which try it was and what comes next.
#[test]
fn the_line_of_a_try_that_did_not_land_says_each_step_which_try_it_was_and_what_comes_next() {
    let lost: Verdict = Verdict::Retry(String::from("the connection was lost"));
    let protected: Verdict = Verdict::Retry(String::from(PROTECTED_BRANCH_REFUSAL));
    let no_remote: Verdict = Verdict::NoRemoteAtTheAddress {
        address: String::from("DISABLED"),
        said: String::from("fatal: 'DISABLED' does not appear to be a git repository"),
    };
    // Each case: its name, the handlers' answer, the number of the try before this one, whether the plan has a pause,
    //  and the words the line must hold.
    let second: u32 = 1;
    let last: u32 = PROTECTED_BRANCH_TRIES - 1;
    let cases: [(&str, Verdict, u32, Option<Duration>, String); 7] = [
        (
            "planned",
            lost.clone(),
            second,
            Some(FIRST_PAUSE),
            String::from("failed on try 2, try 3 follows in "),
        ),
        (
            "unplanned",
            lost,
            second,
            None,
            String::from("failed on try 2 and is not tried again"),
        ),
        (
            "out-of-tries",
            protected,
            last,
            Some(FIRST_PAUSE),
            format!(
                "failed on try {PROTECTED_BRANCH_TRIES} of {PROTECTED_BRANCH_TRIES} and needs you"
            ),
        ),
        (
            "failed",
            Verdict::Failed(String::from("remote: permission denied")),
            second,
            Some(FIRST_PAUSE),
            String::from("failed on try 2 and needs you"),
        ),
        (
            "skipped",
            Verdict::Skipped(String::from("the branch is gone")),
            second,
            Some(FIRST_PAUSE),
            String::from("sent nothing on try 2 and is not tried again"),
        ),
        (
            "skipped-silently",
            Verdict::Skipped(String::new()),
            second,
            Some(FIRST_PAUSE),
            String::from("sent nothing on try 2 and is not tried again"),
        ),
        (
            "no-remote",
            no_remote,
            second,
            Some(FIRST_PAUSE),
            String::from("failed on try 2 and is not tried again"),
        ),
    ];
    for (name, verdict, attempt, first, words) in cases {
        let repo: Repo = repo(format!("work-try-steps-{name}").as_str());
        let due: [Due; 1] = [Due {
            git_dir: repo.common.clone(),
            item: item(&repo, WorkKind::Push, OID, BRANCH),
            attempt,
        }];
        let mut replanning: Replanning = Replanning {
            first,
            changes: Vec::new(),
            plans: None,
        };
        let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
            await_it(run_due_push_retries_awaiting(
                repo.common.as_path(),
                &Recorder::answering(verdict),
                &due,
                &mut replanning,
            ));
        });
        let lines: Vec<String> = entries
            .iter()
            .map(|entry| {
                return entry.message.clone();
            })
            .filter(|message| {
                return message.contains(" push_ms=");
            })
            .collect();
        assert_eq!(lines.len(), 1, "{name}: {entries:?}");
        assert!(
            lines[0].starts_with("the push of \"refs/heads/main\" in the repository at "),
            "{}",
            lines[0]
        );
        assert!(lines[0].contains(words.as_str()), "{name}: {}", lines[0]);
        let read: PushLine = read_adding_up(lines[0].as_str());
        assert_eq!(read.git_lfs, "not_started", "{}", lines[0]);
        remove(repo.root.as_path());
    }
}

/// What:
///  A handler that records the order in which a relink and a maintenance item begin.
/// Why:
///  A relink is work a person or a program waits for,
///  and the upkeep is housekeeping;
///  the order of the two beginnings is the property the drain must have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Order { order: string[] = []; }
/// ```
struct WaitedAndHousekeepingOrder {
    /// The names of the handlers as they began,
    /// in order.
    order: Mutex<Vec<&'static str>>,
}

impl WorkHandlers for WaitedAndHousekeepingOrder {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return Box::pin(async move {
            tokio::time::sleep(ONE_ITEM_TAKES).await;
            self.order
                .lock()
                .expect("the control's own order")
                .push("maintenance");
            return Verdict::Done;
        });
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn relink_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return Box::pin(async move {
            self.order
                .lock()
                .expect("the control's own order")
                .push("relink");
            return Verdict::Done;
        });
    }
}

/// What:
///  A relink pending beside a slow upkeep runs first.
/// Why:
///  Issue 7315:
///  the service ran housekeeping before a relink that a person or a program waited for.
///  The control queues both at once and records which handler began first;
///  the slow upkeep sleeps so a mistake in the order is visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await drain(twoItems); expect(order[0]).toBe('relink')
/// ```
#[test]
fn a_relink_is_taken_before_housekeeping() {
    let repo: Repo = repo("work-relink-before-housekeeping");
    enqueue_all(
        &repo,
        &[
            item(&repo, WorkKind::Maintenance, OID, BRANCH),
            item(&repo, WorkKind::Relink, OTHER_OID, BRANCH),
        ],
    );
    let order: WaitedAndHousekeepingOrder = WaitedAndHousekeepingOrder {
        order: Mutex::new(Vec::new()),
    };
    drain(repo.common.as_path(), &order, &ClaimTime::read());
    let seen: Vec<&'static str> = order.order.lock().expect("the control's own order").clone();
    assert_eq!(
        seen.first().copied(),
        Some("relink"),
        "a relink is taken before the upkeep: {seen:?}"
    );
    assert_eq!(seen.len(), 2, "both items ran: {seen:?}");
    remove(repo.root.as_path());
}

/// How long one of a hundred housekeeping items of the controls below takes.
const A_HUNDREDS_ITEM_TAKES: Duration = Duration::from_millis(100);

/// What:
///  A handler of a hundred slow trashes that also records when a relink begins,
///  how many housekeeping items were inside their work at once,
///  and the most that ever were.
/// Why:
///  The three facts are read while the drain runs:
///  whether the relink begins within the bound one item's length gives,
///  whether housekeeping left a worker free,
///  and whether the batch claimed more than it began.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SlowHousekeeping { firstTrash = channel(); relinkBegan = channel(); inside = 0; most = 0; }
/// ```
struct SlowHousekeeping {
    /// The sender that says the first trash began.
    first_trash: Mutex<Option<std::sync::mpsc::Sender<()>>>,
    /// The sender that carries the moment the relink began.
    relink_began: Mutex<Option<std::sync::mpsc::Sender<Instant>>>,
    /// How many trashes are inside their work now.
    inside: std::sync::atomic::AtomicUsize,
    /// The most trashes that were inside their work at one moment.
    most: std::sync::atomic::AtomicUsize,
}

impl WorkHandlers for SlowHousekeeping {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn trash_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return Box::pin(async move {
            use std::sync::atomic::Ordering;
            let now: usize = self.inside.fetch_add(1, Ordering::SeqCst) + 1;
            self.most.fetch_max(now, Ordering::SeqCst);
            if now == 1
                && let Some(tell) = self
                    .first_trash
                    .lock()
                    .expect("the control's own sender")
                    .take()
            {
                let _ = tell.send(());
            }
            tokio::time::sleep(A_HUNDREDS_ITEM_TAKES).await;
            self.inside.fetch_sub(1, Ordering::SeqCst);
            return Verdict::Done;
        });
    }

    fn relink_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return Box::pin(async move {
            if let Some(tell) = self
                .relink_began
                .lock()
                .expect("the control's own sender")
                .take()
            {
                let _ = tell.send(Instant::now());
            }
            return Verdict::Done;
        });
    }
}

/// What:
///  A relink that arrives while a hundred slow housekeeping items are waiting and running begins
///  within a bound derived from one item's length,
///  and the look claims only what its workers begin,
///  and housekeeping leaves one worker free.
/// Why:
///  Issue 7315:
///  the service held 249 claimed housekeeping items while relinks stayed pending for minutes.
///  One item takes `A_HUNDREDS_ITEM_TAKES`,
///  so the bound is ten of those,
///  far below the hundred items' time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// drainHundredSlowTrashes(); await firstTrash(); enqueue(relink); expect(relinkBeganWithin(10 * item)).toBe(true); expect(claimed).toBeLessThanOrEqual(3)
/// ```
#[test]
fn a_relink_during_a_hundred_slow_housekeeping_items_begins_within_one_items_bound() {
    let repo: Repo = repo("work-hundred-housekeeping-relink");
    let mut items: Vec<WorkItem> = Vec::new();
    for at in 0..100 {
        let worktree: PathBuf = repo.root.join(format!("housekeeping-{at}"));
        std::fs::create_dir_all(worktree.as_path()).expect("the worktree directory");
        let mut entry: WorkItem = item(
            &repo,
            WorkKind::Trash,
            format!("{at:040x}").as_str(),
            format!("refs/cli-git/trash-{at}").as_str(),
        );
        entry.repository = worktree;
        items.push(entry);
    }
    enqueue_all(&repo, items.as_slice());
    let (trash_started, trash_started_rx) = std::sync::mpsc::channel::<()>();
    let (relink_began, relink_began_rx) = std::sync::mpsc::channel::<Instant>();
    let handler: std::sync::Arc<SlowHousekeeping> = std::sync::Arc::new(SlowHousekeeping {
        first_trash: Mutex::new(Some(trash_started)),
        relink_began: Mutex::new(Some(relink_began)),
        inside: std::sync::atomic::AtomicUsize::new(0),
        most: std::sync::atomic::AtomicUsize::new(0),
    });
    let common: PathBuf = repo.common.clone();
    let drain_handler: std::sync::Arc<SlowHousekeeping> = std::sync::Arc::clone(&handler);
    let drain_thread = std::thread::spawn(move || {
        let _answer: Option<Duration> = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            async move {
                let mut replanning: Replanning = Replanning {
                    first: None,
                    changes: Vec::new(),
                    plans: None,
                };
                return crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_pending_claims::drain_pending_awaiting(
                    common.as_path(),
                    drain_handler.as_ref(),
                    &ClaimTime::read(),
                    CLAIM_LEASE,
                    Renewal::Timed,
                    &mut replanning,
                    SERVICE_KINDS,
                    crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND,
                    TheHostOfABatch::Stated(A_HOST_THAT_BOUNDS_NO_BATCH),
                )
                .await;
            },
        )
        .expect("the process runtime runs the drain");
    });
    assert!(
        trash_started_rx
            .recv_timeout(Duration::from_secs(5))
            .is_ok(),
        "the first slow trash began"
    );
    let claimed_while_running: usize = claimed_ids(&repo).len();
    let work: PathBuf = work_directory(repo.common.as_path());
    let relink: WorkItem = item(&repo, WorkKind::Relink, OTHER_OID, BRANCH);
    enqueue(work.as_path(), &relink).expect("the relink is queued");
    let bound: Duration = A_HUNDREDS_ITEM_TAKES * 10;
    let began = relink_began_rx.recv_timeout(bound);
    drain_thread.join().expect("the drain thread ends");
    let most: usize = handler.most.load(std::sync::atomic::Ordering::SeqCst);
    assert!(
        claimed_while_running <= crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_items_side_by_side::HOUSEKEEPING_ITEMS_CEILING,
        "the look claims only what its workers begin: {claimed_while_running} claimed while the first wave ran"
    );
    assert!(
        most <= crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_items_side_by_side::HOUSEKEEPING_ITEMS_CEILING,
        "housekeeping leaves one worker free: {most} ran at once"
    );
    assert!(
        began.is_ok(),
        "the relink began within {bound:?} of arriving among a hundred housekeeping items"
    );
    remove(repo.root.as_path());
}

/// What:
///  One drain of the service's work with its housekeeping slice already spent,
///  repeated until no record waits in `pending`,
///  as the look after a spent round does.
/// Why:
///  Counting the calls shows whether one repository's waiting upkeep takes a few rounds or one per record.
fn rounds_until_no_pending<H: WorkHandlers + Sync + ?Sized>(
    repo: &Repo,
    handler: &H,
) -> usize {
    let mut rounds: usize = 0;
    while !names(repo, PENDING).is_empty() {
        assert!(rounds < 200, "the queue did not drain in 200 rounds");
        rounds += 1;
        let mut replanning: Replanning = Replanning {
            first: None,
            changes: Vec::new(),
            plans: None,
        };
        let common: PathBuf = repo.common.clone();
        let _wait: Option<Duration> = await_it(async move {
            return crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_pending_claims::drain_pending_awaiting(
                common.as_path(),
                handler,
                &ClaimTime::read(),
                CLAIM_LEASE,
                Renewal::Timed,
                &mut replanning,
                SERVICE_KINDS,
                Duration::ZERO,
                TheHostOfABatch::Stated(A_HOST_THAT_BOUNDS_NO_BATCH),
            )
            .await;
        });
    }
    return rounds;
}

/// What:
///  A hundred waiting upkeep records of one repository settle in a few rounds.
/// Why:
///  One maintenance record of a repository runs its upkeep and settles every waiting
///  maintenance record of that repository with it;
///  taking one per round left a hundred records for a hundred rounds.
#[test]
fn a_hundred_maintenance_records_of_one_repository_settle_in_a_few_rounds() {
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE;
    let repo: Repo = repo("work-one-round-maintenance");
    let items: Vec<WorkItem> = (0..100)
        .map(|at| {
            let branch: &str = if at % 2 == 0 {
                UNFINISHED_ADD_REFERENCE
            } else {
                BRANCH
            };
            let mut entry: WorkItem = item(
                &repo,
                WorkKind::Maintenance,
                format!("{at:040x}").as_str(),
                branch,
            );
            if at % 2 == 0 {
                entry.parent = format!("slot-{at}");
            }
            return entry;
        })
        .collect();
    enqueue_all(&repo, items.as_slice());
    let recorder: Recorder = Recorder::answering(Verdict::Done);
    let rounds: usize = rounds_until_no_pending(&repo, &recorder);
    assert!(
        rounds <= 3,
        "a hundred maintenance records of one repository settle in a few rounds, not {rounds}"
    );
    assert_eq!(names(&repo, DONE).len(), items.len());
    assert_eq!(
        recorder
            .upkeeps
            .lock()
            .expect("the control's own list")
            .len(),
        1,
        "one upkeep run covers every waiting maintenance record of the repository"
    );
    remove(repo.root.as_path());
}

/// What:
///  A hundred landed sweeps of one repository settle in a few rounds,
///  one after another.
/// Why:
///  A sweep of one repository never runs beside another of that repository,
///  and taking one per round left ninety-seven sweeps for ninety-seven rounds.
#[test]
fn a_hundred_sweeps_of_one_repository_settle_in_a_few_rounds_one_after_another() {
    let repo: Repo = repo("work-one-round-sweeps");
    let items: Vec<WorkItem> = (0..100)
        .map(|at| {
            return item(
                &repo,
                WorkKind::LandedSweep,
                format!("{at:040x}").as_str(),
                BRANCH,
            );
        })
        .collect();
    enqueue_all(&repo, items.as_slice());
    let handler: SweepRecorder = SweepRecorder::answering(true);
    let rounds: usize = rounds_until_no_pending(&repo, &handler);
    assert!(
        rounds <= 3,
        "a hundred sweeps of one repository settle in a few rounds, not {rounds}"
    );
    assert_eq!(names(&repo, DONE).len(), items.len());
    assert_eq!(
        handler.sweeps.lock().expect("the control's own list").len(),
        items.len()
    );
    assert_eq!(
        handler.most.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "never two sweeps of one repository at once"
    );
    remove(repo.root.as_path());
}

/// What:
///  One sweep that cannot finish leaves its own record claimed for its retry,
///  and the other sweeps of its round still settle.
/// Why:
///  A failing record does not hold its siblings,
///  and a retryable answer keeps its claim as every retry does.
#[test]
fn one_failing_sweep_does_not_keep_the_others_of_its_round_from_settling() {
    let repo: Repo = repo("work-one-round-sweep-fails");
    let items: Vec<WorkItem> = (0..10)
        .map(|at| {
            return item(
                &repo,
                WorkKind::LandedSweep,
                format!("{at:040x}").as_str(),
                BRANCH,
            );
        })
        .collect();
    enqueue_all(&repo, items.as_slice());
    let handler: SweepRecorder = SweepRecorder::answering(false);
    let rounds: usize = rounds_until_no_pending(&repo, &handler);
    assert!(rounds <= 3, "the sweeps take a few rounds, not {rounds}");
    assert_eq!(names(&repo, DONE).len(), items.len() - 1);
    assert_eq!(names(&repo, CLAIMED).len(), 1);
    assert!(names(&repo, FAILED).is_empty());
    assert_eq!(
        handler.sweeps.lock().expect("the control's own list").len(),
        items.len(),
        "every sweep ran once"
    );
    assert_eq!(
        handler.most.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "never two sweeps of one repository at once"
    );
    remove(repo.root.as_path());
}

/// Handlers of landed sweeps that record how many ran beside each other,
/// and may refuse the first one as retryable.
struct SweepRecorder {
    sweeps: Mutex<Vec<String>>,
    inside: std::sync::atomic::AtomicUsize,
    most: std::sync::atomic::AtomicUsize,
    succeed_first: std::sync::atomic::AtomicBool,
}

impl SweepRecorder {
    fn answering(succeed_first: bool) -> SweepRecorder {
        return SweepRecorder {
            sweeps: Mutex::new(Vec::new()),
            inside: std::sync::atomic::AtomicUsize::new(0),
            most: std::sync::atomic::AtomicUsize::new(0),
            succeed_first: std::sync::atomic::AtomicBool::new(succeed_first),
        };
    }
}

impl WorkHandlers for SweepRecorder {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn landed_sweep_awaiting<'a>(
        &'a self,
        item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return Box::pin(async move {
            use std::sync::atomic::Ordering;
            let now: usize = self.inside.fetch_add(1, Ordering::SeqCst) + 1;
            self.most.fetch_max(now, Ordering::SeqCst);
            self.sweeps
                .lock()
                .expect("the control's own list")
                .push(item.oid.clone());
            tokio::task::yield_now().await;
            self.inside.fetch_sub(1, Ordering::SeqCst);
            if !self.succeed_first.swap(true, Ordering::SeqCst) {
                return Verdict::Retry(String::from("the worktree is busy"));
            }
            return Verdict::Done;
        });
    }
}

/// What:
///  A landed sweep whose record names a folder that no longer exists finishes.
/// Why:
///  The folder is the worktree the merge was typed in,
///  and a removed worktree would otherwise make every Git command fail for ever.
#[test]
fn a_landed_sweep_whose_record_names_a_missing_folder_finishes() {
    use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::registered_before;
    use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweepControl;
    use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::{
        LandedCandidate,
        LandedSweepRecord,
        record_sweep,
    };
    use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
    use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers;
    use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep_with_control;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
    let root: PathBuf = fixture("sweep-missing-source-folder");
    let main: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = main.join(".git");
    let worktree: PathBuf = root.join("feature");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.display().to_string().as_str(),
        ],
    );
    let before = registered_before(common.as_path()).expect("registrations");
    record(common.as_path(), worktree.as_path()).expect("wrapper record");
    let old_head: String = git_text(main.as_path(), &["rev-parse", "HEAD"]);
    git(
        main.as_path(),
        &["merge", "--quiet", "--no-ff", "--message=land", "feature"],
    );
    let new_head: String = git_text(main.as_path(), &["rev-parse", "HEAD"]);
    let tip: String = git_text(worktree.as_path(), &["rev-parse", "HEAD"]);
    let sweep: WorkItem = record_sweep(
        common.as_path(),
        &LandedSweepRecord {
            landed_branch: String::from("main"),
            before: old_head,
            after: new_head,
            source_root: Some(root.join("missing-source")),
            candidates: vec![LandedCandidate {
                reference: String::from("refs/heads/feature"),
                tip,
                kept_reason: None,
            }],
            registered_before: before.admins(),
        },
    )
    .expect("sweep queued");
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let verdict = handle_landed_sweep_with_control(
        Some(&handlers.context),
        &sweep,
        Path::new("/proc"),
        &LandedSweepControl::none(),
    );
    assert_eq!(verdict, Verdict::Done);
    remove(root.as_path());
}
