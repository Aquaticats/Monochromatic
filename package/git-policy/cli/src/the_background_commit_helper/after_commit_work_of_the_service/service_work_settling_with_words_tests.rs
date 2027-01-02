//! Controls of the words a kind that answers with words is settled with:
//! what each verdict leaves behind in the queue.

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::TheHostOfABatch;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal_running::Renewal;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drain_pending_claims::drain_pending_awaiting;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drained_and_replanning::Replanning;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_given_up_notices::tell_about_given_up;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::SERVICE_KINDS;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    id_of_entry,
    state_directory,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::removal_item;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};

/// A handler whose subvolume delete answers one verdict every time it is asked,
/// and counts the times it was asked.
struct OneVerdict {
    /// What the delete says,
    /// by the attempt's number counting from one.
    said: Box<dyn Fn(u32) -> Verdict + Send + Sync>,
    /// How many times the delete was asked.
    asked: AtomicU32,
}

impl WorkHandlers for OneVerdict {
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

    fn subvolume_delete(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        let attempt: u32 = self.asked.fetch_add(1, Ordering::SeqCst) + 1;
        return (self.said)(attempt);
    }
}

/// One queued removal,
/// its record's id,
/// and the handler that answers each attempt with `said`,
/// in a fresh fixture.
struct Queued {
    /// The fixture's root,
    /// which a control removes.
    root: PathBuf,
    /// The common directory the record is queued under.
    common: PathBuf,
    /// The work directory the record's states are in.
    work: PathBuf,
    /// The record's id.
    id: String,
    /// The handler every attempt is asked of.
    handlers: OneVerdict,
}

/// What:
///  A fixture with one removal of a subvolume id in `pending`,
/// and the handler that answers each attempt with `said`.
/// Why:
///   Every control below asks the same question of a different verdict,
/// so the queue is built here once and drained by whichever control needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queued = (name, said) => { fixture(name); enqueue(removalItem(53)); return { common, work, id, handlers }; }
/// ```
fn queued(
    name: &str,
    said: impl Fn(u32) -> Verdict + Send + Sync + 'static,
) -> Queued {
    return queued_with_item(name, said, |common: &Path, parent: &Path| {
        return removal_item(common, parent, 53);
    });
}

/// What:
///  One queued record built by `item_of`,
///  its fixture and its answering handler.
/// Why:
///  A control about a plain folder's words needs a plain folder's record rather than the subvolume id `queued` builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queuedWithItem = (name, said, itemOf) => { const root = fixture(name); ... enqueue(itemOf(common, parent)); ... };
/// ```
fn queued_with_item(
    name: &str,
    said: impl Fn(u32) -> Verdict + Send + Sync + 'static,
    item_of: impl FnOnce(&Path, &Path) -> WorkItem,
) -> Queued {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    let parent_path: PathBuf = root.join("parent");
    std::fs::create_dir(common.as_path()).expect("common");
    std::fs::create_dir(parent_path.as_path()).expect("parent");
    let item: WorkItem = item_of(common.as_path(), parent_path.as_path());
    let work: PathBuf = work_directory(common.as_path());
    enqueue(work.as_path(), &item).expect("the record");
    return Queued {
        root,
        common,
        work,
        id: item.id(),
        handlers: OneVerdict {
            said: Box::new(said),
            asked: AtomicU32::new(0),
        },
    };
}

/// Drain whatever `queued` holds,
/// through the service's own drain.
fn drained(queued: &Queued) {
    let mut replanning = Replanning {
        first: None,
        changes: Vec::new(),
        plans: None,
    };
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(drain_pending_awaiting(
        queued.common.as_path(),
        &queued.handlers,
        &ClaimTime::read(),
        CLAIM_LEASE,
        Renewal::Timed,
        &mut replanning,
        SERVICE_KINDS,
        crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND,
        TheHostOfABatch::TheMachinesOwn,
    ))
    .expect("the pending drain runs");
}

/// Where the record `id` stands now:
/// a state its name is in,
/// or `claimed`,
/// whose file names carry the reading of the claim as well as the id.
fn settled_in(
    work: &Path,
    id: &str,
) -> &'static str {
    for state in [PENDING, DONE, FAILED] {
        if state_directory(work, state).join(id).is_file() {
            return state;
        }
    }
    let claimed: bool = std::fs::read_dir(state_directory(work, CLAIMED)).is_ok_and(|entries| {
        return entries.flatten().any(|entry| {
            return id_of_entry(entry.file_name().to_string_lossy().as_ref()) == id;
        });
    });
    return if claimed { CLAIMED } else { "no state" };
}

/// What:
///  Check the journal at the same boundary the queue uses to give up a record.
/// Why:
///   A failed offline install promised another attempt on its final try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(whenTheClaimExpires(MAX_TRIES - 1).includes('failed'));
/// ```
#[test]
fn the_last_retryable_failure_names_the_end_of_the_record() {
    for tries in 0..MAX_TRIES {
        let words: &str = super::when_the_claim_expires(tries);
        if tries + 1 == MAX_TRIES {
            assert!(words.contains(FAILED), "{words}");
            assert!(!words.contains("returns to the queue"), "{words}");
        } else {
            assert!(words.contains("returns to the queue"), "{words}");
            assert!(!words.contains(FAILED), "{words}");
        }
    }
}

/// What:
///  A deletion the handler answers with a retryable failure is settled by nothing:
/// its record keeps its claim,
/// which a later round takes back with one more try.
/// Why:
///  `Verdict::Retry` says the failure may pass,
/// so settling it where a failure the service gave up on goes ends every attempt that would have succeeded:
/// nothing scans `failed`,
/// and an id that reached it can never be queued again,
/// which leaves the directory the record names on the disk for ever.
/// A claim's lease runs out only when nothing renews it,
/// so the record is still there for the recovery to find (`work_item_recovery.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queued = queued('settling-retry-keeps-its-claim', () => Retry('a transient failure')); drained(queued);
/// assert(queued.handlers.asked === 1); assert(state(queued) === CLAIMED);
/// ```
#[test]
fn a_retryable_deletion_keeps_its_claim_and_is_not_settled_as_a_failure() {
    let queued: Queued = queued("settling-retry-keeps-its-claim", |_attempt: u32| {
        return Verdict::Retry(String::from("a transient failure of the destroy"));
    });
    drained(&queued);
    assert_eq!(
        queued.handlers.asked.load(Ordering::SeqCst),
        1,
        "the attempt the verdict answered is the one that ran"
    );
    assert_eq!(
        settled_in(queued.work.as_path(), queued.id.as_str()),
        CLAIMED,
        "a retryable answer is not a failure and is not done, so the claim is kept"
    );
    remove(queued.root.as_path());
}

/// What:
///  A deletion whose retryable attempt ran out its claim's lease is queued again with one more try,
/// and the attempt that follows deletes the subvolume.
/// Why:
///   The claim a retryable answer keeps is what the recovery reads:
/// a claim nothing renews has a lease that runs out,
/// and the recovery returns the record to `pending` with one more try
/// (`work_item_recovery.rs`),
/// which is the retry the answer asked for.
/// The bound is that recovery's own:
/// a record that reaches `MAX_TRIES` is given up on there,
/// so nothing here can keep a round busy for the life of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queued = queued('settling-retry-then-done', (attempt) => attempt === 1 ? Retry('a transient failure') : Done);
/// drained(queued); requeueExpired(now + 2 * LEASE); drained(queued);
/// assert(queued.handlers.asked === 2); assert(state(queued) === DONE);
/// ```
#[test]
fn a_retryable_deletion_whose_claim_ran_out_is_queued_again_and_the_next_attempt_deletes_it() {
    let queued: Queued = queued("settling-retry-then-done", |attempt: u32| {
        return if attempt == 1 {
            Verdict::Retry(String::from("a transient failure of the destroy"))
        } else {
            Verdict::Done
        };
    });
    drained(&queued);
    assert_eq!(
        settled_in(queued.work.as_path(), queued.id.as_str()),
        CLAIMED,
        "the first attempt keeps its claim"
    );
    let after_the_lease: ClaimTime = ClaimTime::read().advanced(CLAIM_LEASE * 2);
    assert_eq!(
        requeue_expired(
            queued.work.as_path(),
            &after_the_lease,
            CLAIM_LEASE,
            MAX_TRIES
        ),
        1,
        "the claim whose lease ran out is taken back, which is the retry the answer asked for"
    );
    assert_eq!(
        settled_in(queued.work.as_path(), queued.id.as_str()),
        PENDING,
        "the record waits for the round that follows"
    );
    drained(&queued);
    assert_eq!(
        queued.handlers.asked.load(Ordering::SeqCst),
        2,
        "the record is tried again after a retryable verdict"
    );
    assert_eq!(
        settled_in(queued.work.as_path(), queued.id.as_str()),
        DONE,
        "the attempt that followed deleted the subvolume and the record is done"
    );
    remove(queued.root.as_path());
}

/// What:
///  The other verdicts keep the places they had:
/// a done one goes to `done`,
/// a failure the handler gave up on goes to `failed`,
/// and a skip is done.
/// Why:
///   Only the retry may change;
/// a settlement that sent every verdict to `pending` would pass the control above and fail the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(stateAfter(Done) === DONE); assert(stateAfter(Failed('x')) === FAILED); assert(stateAfter(Skipped('x')) === DONE);
/// ```
#[test]
fn the_other_verdicts_keep_the_state_they_had() {
    let cases: [(Verdict, &str); 3] = [
        (Verdict::Done, DONE),
        (
            Verdict::Failed(String::from("this mount does not allow the destroy")),
            FAILED,
        ),
        (
            Verdict::Skipped(String::from("the record names no subvolume")),
            DONE,
        ),
    ];
    for (verdict, state) in cases {
        let answered: Verdict = verdict.clone();
        let queued: Queued = queued("settling-other-verdicts", move |_attempt: u32| {
            return answered.clone();
        });
        drained(&queued);
        assert_eq!(
            queued.handlers.asked.load(Ordering::SeqCst),
            1,
            "{verdict:?} is settled by the attempt that answered it"
        );
        assert_eq!(
            settled_in(queued.work.as_path(), queued.id.as_str()),
            state,
            "{verdict:?} is settled in {state}"
        );
        remove(queued.root.as_path());
    }
}

/// What:
///  The service log calls a plain folder's delete a folder and a subvolume's delete a subvolume.
/// Why:
///  A plain folder is not a subvolume,
///  and the journal line for its skipped or failed delete must say what was left or refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = capture(() => settle(plainFolderItem, Failed('x')))[0].message;
/// expect(line).toContain('the folder'); expect(line).not.toContain('the subvolume');
/// ```
#[test]
fn the_service_log_calls_a_plain_folders_delete_a_folder() {
    let cases: [(Verdict, &str); 2] = [
        (
            Verdict::Failed(String::from("the folder could not be removed")),
            "could not be deleted",
        ),
        (
            Verdict::Skipped(String::from("the folder is already gone")),
            "was left as it is",
        ),
    ];
    for (index, (verdict, expected)) in cases.into_iter().enumerate() {
        let answered: Verdict = verdict.clone();
        let queued: Queued = queued_with_item(
            format!("settling-plain-folder-log-{index}").as_str(),
            move |_attempt: u32| {
                return answered.clone();
            },
            |common: &Path, parent: &Path| {
                return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_plain_folder_hand_over::plain_folder_item(
                    common,
                    parent,
                    &crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId {
                        device: 1,
                        inode: 2,
                        birth: Some((1, 2)),
                    },
                )
                .expect("a plain folder item");
            },
        );
        let entries: Vec<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured> =
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
                drained(&queued);
            });
        let parent_text: String = queued.root.join("parent").display().to_string();
        let line: &str = entries
            .iter()
            .find(|entry| return entry.message.contains(parent_text.as_str()))
            .map(|entry| return entry.message.as_str())
            .expect("the service logs a line about the folder");
        assert!(line.contains("the folder "), "it calls it a folder: {line}");
        assert!(line.contains(expected), "it says {expected}: {line}");
        assert!(
            !line.contains("the subvolume"),
            "it does not call a plain folder a subvolume: {line}"
        );
        remove(queued.root.as_path());
    }
}

/// What:
///  A failure the handler settles at once keeps its reason and time in the record,
///  for a kind other than relink as well.
/// Why:
///   Every kind's record in `failed` is read after its worktree is gone,
///   so every one of them must carry the last words and the moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const q = queued('failed-keeps-words-and-time', () => Failed('the destroy was refused')); drained(q);
/// const parsed = JSON.parse(readFile(join(q.work, 'failed', q.id))); assert(parsed.lastFailure === 'the destroy was refused'); assert(parsed.failedAt);
/// ```
#[test]
fn a_failure_settled_by_a_handler_keeps_the_reason_and_the_time() {
    let reason: &str = "the destroy was refused";
    let queued: Queued = queued(
        "settling-failed-keeps-words-and-time",
        move |_attempt: u32| {
            return Verdict::Failed(String::from(reason));
        },
    );
    drained(&queued);
    assert_eq!(
        settled_in(queued.work.as_path(), queued.id.as_str()),
        FAILED
    );
    let text: String = std::fs::read_to_string(
        state_directory(queued.work.as_path(), FAILED)
            .join(queued.id.as_str())
            .as_path(),
    )
    .expect("the failed record");
    let parsed: serde_json::Value = serde_json::from_str(text.as_str()).expect("JSON");
    assert_eq!(parsed["lastFailure"], reason, "{text}");
    assert!(
        parsed["failedAt"]
            .as_str()
            .and_then(instant_of_iso)
            .is_some(),
        "the failed record carries the moment: {text}"
    );
    remove(queued.root.as_path());
}

/// What:
///  A relink the service gives up on leaves a notice in the worktree's own Git directory,
///  and the notice names the command that finishes the job.
/// Why:
///   A record that reached `failed` is scanned by nothing,
///   so without the notice the person keeps a worktree whose package links still name the checkout the copy came from,
///   and learns of it only when a tool fails in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(tellAboutGivenUp(gitDir, [relinkItem])); assert(takeNotices(gitDir)[0].includes('pnpm --dir '));
/// ```
#[test]
fn a_given_up_relink_leaves_a_notice_naming_the_command() {
    let root: PathBuf = fixture("settling-given-up-relink");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("git directory");
    let worktree: PathBuf = root.join("the worktree");
    let entry: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry {
            root: worktree.clone(),
            search_path: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::SearchPathOfTheAdd::Unset,
            tools: vec![monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool::Pnpm],
            proof: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkProof::LinkedWorktree,
            same_allowance_as: None,
        };
    let item: WorkItem = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::item_of(
        git_dir.as_path(),
        worktree.as_path(),
        &entry,
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the record");
    assert!(
        tell_about_given_up(git_dir.as_path(), std::slice::from_ref(&item)),
        "the person was not told"
    );
    let lines: Vec<String> =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(git_dir.as_path());
    assert_eq!(
        lines.len(),
        1,
        "one notice per record given up on: {lines:?}"
    );
    assert!(
        lines[0].contains("pnpm --dir "),
        "the notice names no command: {lines:?}"
    );
    remove(root.as_path());
}

/// A handler whose relink answers one failure every time it is asked.
struct RelinkRetries {
    /// What the relink says failed.
    said: String,
    /// Whether the handler answers `Retry` for the tool's answer instead of `Failed` at once.
    retry: bool,
    /// The note to keep in a done record,
    /// when the handler answers done with a note.
    done_note: Option<String>,
}

impl WorkHandlers for RelinkRetries {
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

    fn relink(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        // What: a retryable failure, one the service gives up on without another try, or a done record with a note.
        // Why:  every ending must keep its answer or note in the record.
        // In TS: `return this.doneNote ? { doneWithNote: this.doneNote } : this.retry ? { retry: this.said } : { failed: this.said };`
        if let Some(note) = self.done_note.as_ref() {
            return Verdict::DoneWithNote(note.clone());
        }
        if self.retry {
            return Verdict::Retry(self.said.clone());
        }
        return Verdict::Failed(self.said.clone());
    }
}

/// Drain whatever the common directory holds once.
fn drained_once(
    common: &Path,
    handlers: &RelinkRetries,
) {
    let mut replanning = Replanning {
        first: None,
        changes: Vec::new(),
        plans: None,
    };
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(drain_pending_awaiting(
        common,
        handlers,
        &ClaimTime::read(),
        CLAIM_LEASE,
        Renewal::Timed,
        &mut replanning,
        SERVICE_KINDS,
        crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND,
        TheHostOfABatch::TheMachinesOwn,
    ))
    .expect("the pending drain runs");
}

/// What:
///  A retryable failure's words stay in the record through two waiting states,
///  and the third failed try's words are what the failed record names.
/// Why:
///  A record that waits for another try is rewritten by the recovery,
///  and losing its words there would leave the failed record saying only that the service gave up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const q = queued('settling-retry-keeps-words', (a) => Retry(`try ${a} failed`));
/// for (let attempt = 1; attempt <= 3; attempt += 1) { drained(q); requeueExpired(...); }
/// assert(lastFailureIn(pending, q.id) === 'try 1 failed');
/// assert(lastFailureIn(failed, q.id) === 'try 3 failed');
/// ```
#[test]
fn words_survive_waiting_states_and_the_last_are_in_the_failed_record() {
    let queued: Queued = queued("settling-retry-keeps-words", |attempt: u32| {
        return Verdict::Retry(format!("try {attempt} failed"));
    });
    let after_the_lease: ClaimTime = ClaimTime::read().advanced(CLAIM_LEASE * 2);
    let last_failure_in = |state: &str| -> String {
        let path: PathBuf = state_directory(queued.work.as_path(), state).join(queued.id.as_str());
        let text: String = std::fs::read_to_string(path.as_path()).expect("the record");
        let value: serde_json::Value = serde_json::from_str(text.as_str()).expect("JSON");
        return value["lastFailure"].as_str().unwrap_or("").to_owned();
    };
    for attempt in 1..=MAX_TRIES {
        drained(&queued);
        let _recovered = requeue_expired(
            queued.work.as_path(),
            &after_the_lease,
            CLAIM_LEASE,
            MAX_TRIES,
        );
        if attempt < MAX_TRIES {
            assert_eq!(
                settled_in(queued.work.as_path(), queued.id.as_str()),
                PENDING,
                "attempt {attempt} waits for another try"
            );
            assert_eq!(
                last_failure_in(PENDING),
                format!("try {attempt} failed"),
                "the pending record keeps the words of attempt {attempt}"
            );
        }
    }
    assert_eq!(
        settled_in(queued.work.as_path(), queued.id.as_str()),
        FAILED,
        "the third failed try gives up on the record"
    );
    assert_eq!(last_failure_in(FAILED), format!("try {MAX_TRIES} failed"));
    let failed_text: String = std::fs::read_to_string(
        state_directory(queued.work.as_path(), FAILED)
            .join(queued.id.as_str())
            .as_path(),
    )
    .expect("the failed record");
    let failed_value: serde_json::Value = serde_json::from_str(failed_text.as_str()).expect("JSON");
    assert!(
        failed_value["failedAt"]
            .as_str()
            .and_then(instant_of_iso)
            .is_some(),
        "the failed record carries the moment: {failed_text}"
    );
    remove(queued.root.as_path());
}

/// What:
///  A relink whose tries run out quotes the reason the last try gave,
///  and that notice waits in the relinked worktree's own Git directory.
/// Why:
///   The step that gives a record up is the recovery,
///   which holds the record and never the answer the tool gave,
///   so without the reason kept beside the record the person reads a count of tries where the reason is owed.
///   The notice is written where a command run in that worktree reads it:
///   a notice left in the Git directory of the worktree whose command added it is shown by a command about something
///   else,
///  which is what the person complained about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let attempt = 0; attempt < MAX_TRIES; attempt += 1) { drainOnce(common); requeueExpired(work, after, LEASE, MAX_TRIES, skipNotice(common)); }
/// assert(takeNotices(admin)[0].includes('The last try failed with: pnpm: exit status 1: ERR_PNPM_OUTDATED_LOCKFILE.'));
/// ```
#[test]
fn a_given_up_relink_quotes_the_reason_the_last_try_gave_and_lands_in_its_own_worktree() {
    let root: PathBuf = fixture("settling-given-up-relink-reason");
    let common: PathBuf = root.join("common");
    let worktree: PathBuf = root.join("the worktree");
    let admin: PathBuf = common.join("worktrees/the-worktree");
    std::fs::create_dir_all(common.as_path()).expect("common");
    std::fs::create_dir_all(worktree.as_path()).expect("worktree");
    std::fs::create_dir_all(admin.as_path()).expect("registration");
    // A registration of this repository: the pointer to its own Git directory, and that directory's back-links to the
    //  worktree and to the repository, which is what a command in the worktree and the notice's target both read.
    std::fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", admin.display()),
    )
    .expect("pointer");
    std::fs::write(
        admin.join("gitdir"),
        format!("{}\n", worktree.join(".git").display()),
    )
    .expect("the back-link");
    std::fs::write(admin.join("commondir"), "../..\n").expect("the common directory");
    let entry: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry {
            root: worktree.clone(),
            search_path: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::SearchPathOfTheAdd::Unset,
            tools: vec![monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool::Pnpm],
            proof: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkProof::LinkedWorktree,
            same_allowance_as: None,
        };
    let item: WorkItem = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::item_of(
        common.as_path(),
        worktree.as_path(),
        &entry,
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the record");
    let work: PathBuf = work_directory(common.as_path());
    enqueue(work.as_path(), &item).expect("the record is queued");
    let handlers: RelinkRetries = RelinkRetries {
        said: String::from("pnpm: exit status 1: ERR_PNPM_OUTDATED_LOCKFILE"),
        retry: true,
        done_note: None,
    };
    // Every attempt is tried and the claim it keeps is taken back until the record's tries run out, which is where the
    //  service gives it up and tells the person.
    let mut given_up: Vec<WorkItem> = Vec::new();
    for _attempt in 1..=MAX_TRIES {
        drained_once(common.as_path(), &handlers);
        let after_the_lease: ClaimTime = ClaimTime::read().advanced(CLAIM_LEASE * 2);
        let recovered = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired_reporting_telling(
            work.as_path(),
            &after_the_lease,
            CLAIM_LEASE,
            MAX_TRIES,
            &crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_given_up_notices::SkipNotice(common.as_path()),
        );
        given_up.extend(recovered.given_up);
    }
    assert_eq!(
        given_up.len(),
        1,
        "the record whose tries ran out is given up on once"
    );
    let notices: Vec<String> =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(admin.as_path());
    assert_eq!(
        notices.len(),
        1,
        "one notice waits in the relinked worktree's own Git directory: {notices:?}"
    );
    assert!(
        notices[0]
            .contains("The last try failed with: pnpm: exit status 1: ERR_PNPM_OUTDATED_LOCKFILE."),
        "the notice does not quote the reason: {notices:?}"
    );
    assert!(
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(common.as_path()).is_empty(),
        "the notice was left in the Git directory of the worktree whose command added it"
    );
    // The reason the notice quoted is not kept once the record it belongs to has settled.
    assert!(
        !work_directory(common.as_path())
            .parent()
            .expect("the wrapper's folder")
            .join("relink-failures")
            .join(item.id())
            .is_file(),
        "the reason of a settled record is left behind"
    );
    // What: the answer the record itself names after the reason file is gone.
    // Why:  the worktree's notice goes with the worktree, and the failed record is what remains for a reader.
    // In TS: `const text = readFile(join(work, 'failed', item.id())); assert(JSON.parse(text).lastFailure === 'pnpm: ...');`
    let failed_text: String = std::fs::read_to_string(
        state_directory(work.as_path(), FAILED)
            .join(item.id())
            .as_path(),
    )
    .expect("the failed record is there");
    let failed_value: serde_json::Value =
        serde_json::from_str(failed_text.as_str()).expect("the failed record is JSON");
    assert_eq!(
        failed_value["lastFailure"], "pnpm: exit status 1: ERR_PNPM_OUTDATED_LOCKFILE",
        "the failed record does not name the last try's answer: {failed_text}"
    );
    assert!(
        failed_value["failedAt"]
            .as_str()
            .and_then(instant_of_iso)
            .is_some(),
        "the failed record does not carry the moment it failed: {failed_text}"
    );
    remove(root.as_path());
}

/// What:
///  A push the recovery gives up on keeps none of the programs and transport settings the command that asked for it
///  gave,
///  because nothing will run that record again.
/// Why:
///   This is the one ending no handler performs:
///   the recovery moves a record to `failed` once its tries run out,
///   and the values live only in the service's memory (`push_record_waiting_for_its_programs`),
///   so a value that can hold a password would outlive every push the service ever ran.
///   The positive control reads the values before the ending,
///   so the instrument is shown able to see one that is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const last = { ...push('p'), tries: MAX_TRIES - 1 }; enqueue(work, last); claimNext(work); remember(last.gitDir, last.id, programs);
/// expect(recover(work, after, LEASE, MAX_TRIES, skipNotice(common)).givenUp).toEqual([last.id]); expect(held(last)).toBeUndefined();
/// ```
#[test]
fn a_push_the_recovery_gives_up_on_gives_up_the_programs_it_held() {
    let root: PathBuf = fixture("settling-given-up-push-programs");
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(common.as_path()).expect("common");
    std::fs::create_dir_all(root.join("worktree").as_path()).expect("worktree");
    let work: PathBuf = work_directory(common.as_path());
    let last_try: WorkItem = WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push,
        repository: root.join("worktree"),
        git_dir: common.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent: String::new(),
        created: String::from("2026-11-03T05:40:00.000Z"),
        tries: MAX_TRIES - 1,
        transport: true,
    };
    enqueue(work.as_path(), &last_try).expect("the record is queued");
    let _claimed =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next(work.as_path(), &ClaimTime::read())
            .expect("a claim")
            .expect("the record");
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::remember(
        last_try.git_dir.as_path(),
        last_try.id().as_str(),
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of(&[(
            std::ffi::OsString::from("PATH"),
            std::ffi::OsString::from("/opt/git-lfs/bin:/usr/bin"),
        )]),
    );
    assert!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            last_try.git_dir.as_path(),
            last_try.id().as_str()
        )
        .is_some(),
        "the positive control: the record was given the values of the command that asked for its push"
    );
    let after_the_lease: ClaimTime = ClaimTime::read().advanced(CLAIM_LEASE * 2);
    let recovered = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired_reporting_telling(
        work.as_path(),
        &after_the_lease,
        CLAIM_LEASE,
        MAX_TRIES,
        &crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_given_up_notices::SkipNotice(common.as_path()),
    );
    assert_eq!(
        recovered
            .given_up
            .iter()
            .map(WorkItem::id)
            .collect::<Vec<String>>(),
        vec![last_try.id()],
        "the recovery gave the record up"
    );
    assert_eq!(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::held(
            last_try.git_dir.as_path(),
            last_try.id().as_str()
        ),
        None,
        "a record nothing will run again keeps no value of the command that asked for its push"
    );
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::push_record_waiting_for_its_programs::forget_every(common.as_path());
    remove(root.as_path());
}

/// What:
///  A relink record queued in a worktree of its own,
///  and the work directory its states are in.
/// Why:
///  The two controls below drive the real drain and the real recovery over one record,
///  and they differ in what happens to the pass that gives it up;
///  the scene they share lives here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = givenUpRelinkScene('name'); // { root, common, worktree, admin, item, work }
/// ```
struct RelinkScene {
    /// The fixture's root,
    /// which a control removes.
    root: PathBuf,
    /// The common directory the record is queued under.
    common: PathBuf,
    /// That worktree's own Git directory.
    admin: PathBuf,
    /// The record.
    item: WorkItem,
    /// The work directory its states are in.
    work: PathBuf,
    /// How many passes of this scene have run,
    /// so each looks further ahead than the one before:
    /// a claim a pass took carries that pass's reading,
    /// and the next pass only takes it once a lease has gone by after it.
    passes: std::cell::Cell<u32>,
}

/// The reason every control below gives the record's failing try.
const THE_REASON: &str = "pnpm: exit status 1: ERR_PNPM_OUTDATED_LOCKFILE";

/// What:
///  One relink record of one worktree,
///  queued and ready for the first drain.
/// Why:
///   Every step of the give-up path is the production one:
///   the drain claims it,
///   the handler answers with a retryable failure,
///   and the recovery takes the claim back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = (name) => { const s = fixture(name); writePointer(s.worktree, s.admin); enqueue(s.work, relinkItem(s)); return s; }
/// ```
fn given_up_relink_scene(name: &str) -> RelinkScene {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    let worktree: PathBuf = root.join("the worktree");
    let admin: PathBuf = common.join("worktrees/the-worktree");
    std::fs::create_dir_all(common.as_path()).expect("common");
    std::fs::create_dir_all(worktree.as_path()).expect("worktree");
    std::fs::create_dir_all(admin.as_path()).expect("registration");
    // A registration of this repository: the pointer to its own Git directory, and that directory's back-links to the
    //  worktree and to the repository, which is what a command in the worktree and the notice's target both read.
    std::fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", admin.display()),
    )
    .expect("pointer");
    std::fs::write(
        admin.join("gitdir"),
        format!("{}\n", worktree.join(".git").display()),
    )
    .expect("the back-link");
    std::fs::write(admin.join("commondir"), "../..\n").expect("the common directory");
    let entry: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry {
            root: worktree.clone(),
            search_path: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::SearchPathOfTheAdd::Unset,
            tools: vec![monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool::Pnpm],
            proof: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkProof::LinkedWorktree,
            same_allowance_as: None,
        };
    let item: WorkItem = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::item_of(
        common.as_path(),
        worktree.as_path(),
        &entry,
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the record");
    let work: PathBuf = work_directory(common.as_path());
    enqueue(work.as_path(), &item).expect("the record is queued");
    return RelinkScene {
        root,
        common,
        admin,
        item,
        work,
        passes: std::cell::Cell::new(0),
    };
}

impl RelinkScene {
    /// One attempt of the relink and the claim it keeps taken back,
    /// read at a clock further ahead than every pass before it.
    fn attempt(
        &self,
        handlers: &RelinkRetries,
    ) -> crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::Recovered{
        drained_once(self.common.as_path(), handlers);
        let passes: u32 = self.passes.get() + 1;
        self.passes.set(passes);
        let after_the_lease: ClaimTime = ClaimTime::read().advanced(CLAIM_LEASE * 2 * passes);
        return crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired_reporting_telling(
            self.work.as_path(),
            &after_the_lease,
            CLAIM_LEASE,
            MAX_TRIES,
            &crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_given_up_notices::SkipNotice(self.common.as_path()),
        );
    }

    /// The record's own attempts,
    /// up to the claim the give-up pass takes.
    fn drive_to_the_last_claim(
        &self,
        handlers: &RelinkRetries,
    ) {
        for _attempt in 1..MAX_TRIES {
            let recovered: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::Recovered = self.attempt(handlers);
            assert!(
                recovered.given_up.is_empty(),
                "the record is not given up on before its last try"
            );
        }
    }

    /// Where the record stands,
    /// as the directory it is in.
    fn state(&self) -> &'static str {
        for state in [PENDING, DONE, FAILED] {
            if state_directory(self.work.as_path(), state)
                .join(self.item.id())
                .is_file()
            {
                return state;
            }
        }
        for state in ["claimed", "recovering"] {
            let Ok(entries) = std::fs::read_dir(state_directory(self.work.as_path(), state)) else {
                continue;
            };
            for entry in entries.flatten() {
                if id_of_entry(entry.file_name().to_string_lossy().as_ref()) == self.item.id() {
                    return state;
                }
            }
        }
        return "no state";
    }

    /// What:
    ///  The last try's answer the failed record names in `lastFailure`,
    ///  or nothing when the record is not there or carries no such field.
    /// Why:
    ///   The record in `failed` is what remains after the worktree and the reason beside the queue are gone,
    ///  so these controls read the field where a person or a tool finds the record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lastFailure = (scene) => JSON.parse(readFile(join(scene.work, 'failed', scene.item.id()))).lastFailure;
    /// ```
    fn last_failure_in_the_failed_record(&self) -> Option<String> {
        let path: PathBuf = state_directory(self.work.as_path(), FAILED).join(self.item.id());
        let text: String = std::fs::read_to_string(path.as_path()).ok()?;
        let parsed: serde_json::Value = serde_json::from_str(text.as_str()).ok()?;
        return parsed
            .get("lastFailure")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned);
    }

    /// The reason kept beside the record,
    /// as a command asks for it.
    fn kept_reason(&self) -> Option<String> {
        return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_failure::recall(
            self.item.git_dir.as_path(),
            self.item.id().as_str(),
        );
    }

    /// The notices a command in the worktree would read now,
    /// taken as it takes them.
    fn notices(&self) -> Vec<String> {
        return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(self.admin.as_path());
    }
}

/// What:
///  A relink the handler settles as failed at once names the reason in its failed record.
/// Why:
///   A relink whose record cannot be decoded or whose worktree is refused never reaches the retry path,
///  and a person who finds its record in `failed` must still read what stopped it there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const s = givenUpRelinkScene('failed-at-once'); const h = { said: THE_REASON, retry: false };
/// s.attempt(h); assert(s.state() === 'failed'); assert(s.lastFailureInTheFailedRecord() === THE_REASON);
/// ```
#[test]
fn a_relink_settled_as_failed_at_once_names_the_reason_in_its_record() {
    let scene: RelinkScene = given_up_relink_scene("relink-failed-at-once");
    let handlers: RelinkRetries = RelinkRetries {
        said: String::from(THE_REASON),
        retry: false,
        done_note: None,
    };
    let recovered: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::Recovered = scene.attempt(&handlers);
    assert!(
        recovered.given_up.is_empty(),
        "a failure settled by the handler is not given up on by the recovery"
    );
    assert_eq!(
        scene.state(),
        FAILED,
        "the record the handler failed reached `failed`"
    );
    assert_eq!(
        scene.last_failure_in_the_failed_record().as_deref(),
        Some(THE_REASON),
        "the failed record does not name why the handler gave up"
    );
    remove(scene.root.as_path());
}

/// What:
///  A pass killed between the words and the move to `failed` leaves the reason where the next pass finds it,
///  and that pass settles the record with the words the first wrote.
/// Why:
///   The recovery promises that a kill after the notice is recovered once more,
///  which replaces the notice instead of losing it.
///   A reason taken back at the first telling makes that promise false:
///   the second pass words a notice that no tool ever answered,
///   it cannot replace the first words while they stand,
///   so the record is told again every lease period and never settles,
///   and once a command has taken the first notice the false one lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const s = givenUpRelinkScene('kill'); s.driveToTheLastClaim(handlers); killedAfterTheWords.value = true; s.attempt(handlers);
/// assert(s.state() === 'recovering'); assert(s.keptReason() === THE_REASON); killedAfterTheWords.value = false;
/// assert(s.attempt(handlers).moved === 1); assert(s.state() === 'failed');
/// assert(s.notices() === [wordsQuoting(THE_REASON)]); assert(s.keptReason() === undefined);
/// ```
#[test]
fn a_give_up_killed_between_the_words_and_the_move_settles_on_the_next_pass_with_the_same_words() {
    let scene: RelinkScene = given_up_relink_scene("relink-give-up-killed");
    let handlers: RelinkRetries = RelinkRetries {
        said: String::from(THE_REASON),
        retry: true,
        done_note: None,
    };
    scene.drive_to_the_last_claim(&handlers);
    // The kill this control makes: the pass writes the words and stops before the move, which is the state a process
    //  killed at that instruction leaves.
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::KILLED_AFTER_THE_WORDS
        .with(|flag: &std::cell::Cell<bool>| flag.set(true));
    let interrupted: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::Recovered = scene.attempt(&handlers);
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::KILLED_AFTER_THE_WORDS
        .with(|flag: &std::cell::Cell<bool>| flag.set(false));
    assert_eq!(interrupted.moved, 0, "the killed pass moved nothing");
    assert!(
        interrupted.given_up.is_empty(),
        "the killed pass reported nothing given up"
    );
    assert_eq!(
        scene.state(),
        "recovering",
        "a killed pass leaves the record where it took it"
    );
    assert_eq!(
        scene.kept_reason().as_deref(),
        Some(THE_REASON),
        "the reason died with the killed pass, and the next pass has nothing to quote"
    );
    let first: Vec<String> = scene.notices();
    assert_eq!(
        first.len(),
        1,
        "the killed pass wrote one notice: {first:?}"
    );
    assert!(
        first[0].contains(THE_REASON),
        "the first notice quotes the reason: {first:?}"
    );
    // The next pass, which is the one the recovery promises.
    let settled: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::Recovered = scene.attempt(&handlers);
    assert_eq!(
        settled.moved, 1,
        "the pass after the kill settles the record"
    );
    assert_eq!(scene.state(), FAILED, "the record reached `failed`");
    assert_eq!(
        scene.kept_reason(),
        None,
        "the reason is taken back once the record is where nothing reads it again"
    );
    let shown: Vec<String> = scene.notices();
    assert_eq!(shown.len(), 1, "the person reads one notice: {shown:?}");
    assert!(
        shown[0].contains(THE_REASON),
        "the words the person reads are the ones the first pass wrote: {shown:?}"
    );
    assert!(
        !shown[0].contains("no tool's answer was kept"),
        "the person is told a tool answered: {shown:?}"
    );
    remove(scene.root.as_path());
}

/// What:
///  A give-up whose move to `failed` fails keeps the reason,
///  and the next pass settles the record with the same words.
/// Why:
///   A rename into `failed` can fail (a full disk,
///  a directory that is not there),
///   and the recovery's words promise the pass after it says the same thing again.
///   Nothing scans `failed`,
///  so a reason taken back before the record got there is an answer nothing can repeat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const s = givenUpRelinkScene('move-fails'); s.driveToTheLastClaim(handlers); rmSync(join(s.work, 'failed'));
/// assert(s.attempt(handlers).moved === 0); assert(s.state() === 'recovering'); assert(s.keptReason() === THE_REASON);
/// mkdirSync(join(s.work, 'failed')); assert(s.attempt(handlers).moved === 1); assert(s.notices() === [wordsQuoting(THE_REASON)]);
/// ```
#[test]
fn a_give_up_whose_move_to_failed_fails_settles_on_the_next_pass_with_the_same_words() {
    let scene: RelinkScene = given_up_relink_scene("relink-give-up-move-fails");
    let handlers: RelinkRetries = RelinkRetries {
        said: String::from(THE_REASON),
        retry: true,
        done_note: None,
    };
    scene.drive_to_the_last_claim(&handlers);
    // The move this control makes fail: the directory it moves into is not there, which is what a failed rename leaves
    //  behind and what a full disk does to the record that would have moved.
    std::fs::remove_dir(state_directory(scene.work.as_path(), FAILED))
        .expect("the failed directory is taken away");
    let failed_move: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::Recovered = scene.attempt(&handlers);
    assert_eq!(failed_move.moved, 0, "a move that fails settles nothing");
    assert_eq!(
        scene.state(),
        "recovering",
        "the record stays where the taker left it"
    );
    assert_eq!(
        scene.kept_reason().as_deref(),
        Some(THE_REASON),
        "the reason was taken back before the record got to where nothing reads it again"
    );
    // What a later pass has once the disk can take the record again.
    std::fs::create_dir_all(state_directory(scene.work.as_path(), FAILED))
        .expect("the failed directory is back");
    let settled: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::Recovered = scene.attempt(&handlers);
    assert_eq!(
        settled.moved, 1,
        "the pass after the failed move settles the record"
    );
    assert_eq!(scene.state(), FAILED, "the record reached `failed`");
    let shown: Vec<String> = scene.notices();
    assert_eq!(shown.len(), 1, "the person reads one notice: {shown:?}");
    assert!(
        shown[0].contains(THE_REASON),
        "the notice the person reads quotes the reason: {shown:?}"
    );
    assert!(
        !shown[0].contains("no tool's answer was kept"),
        "the notice claims no answer was kept: {shown:?}"
    );
    assert_eq!(
        scene.kept_reason(),
        None,
        "the reason is taken back once the record settled"
    );
    remove(scene.root.as_path());
}

/// What:
///  A relink settled done with a note keeps that note in its `done` record.
/// Why:
///  A worktree relinked after one online fetch must say so and name the package after its report is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const s = givenUpRelinkScene('done-note'); const note = 'pnpm relinked node_modules after fetching missing metadata for @scope/pkg with the network';
/// s.attempt({ ...handlers, doneNote: note }); assert(JSON.parse(readFile(done)).note === note);
/// ```
#[test]
fn a_relink_done_with_note_keeps_the_note_in_its_done_record() {
    let scene: RelinkScene = given_up_relink_scene("relink-done-note");
    let note: String = String::from(
        "pnpm relinked node_modules after fetching missing metadata for @napi-rs/tar-freebsd-x64 with the network",
    );
    let handlers: RelinkRetries = RelinkRetries {
        said: String::new(),
        retry: false,
        done_note: Some(note.clone()),
    };
    let recovered: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::Recovered = scene.attempt(&handlers);
    assert!(
        recovered.given_up.is_empty(),
        "a done record is not given up on"
    );
    assert_eq!(
        scene.state(),
        DONE,
        "the record the handler finished is done"
    );
    let text: String =
        std::fs::read_to_string(state_directory(scene.work.as_path(), DONE).join(scene.item.id()))
            .expect("the done record is there");
    let value: serde_json::Value =
        serde_json::from_str(text.as_str()).expect("the done record is JSON");
    assert_eq!(
        value["note"].as_str(),
        Some(note.as_str()),
        "the done record does not keep the note: {text}"
    );
    remove(scene.root.as_path());
}

/// What:
///  A relink settled failed with both install failures keeps both in `lastFailure`.
/// Why:
///  The failed record is what remains after the notice and the worktree,
///  and it must say why the package is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const s = givenUpRelinkScene('both-failures'); const both = `the offline install failed: ... NO_OFFLINE_META ...; the install with the network failed: ...`;
/// s.attempt({ said: both, retry: false }); assert(s.lastFailureInTheFailedRecord() === both);
/// ```
#[test]
fn a_relink_settled_failed_with_both_install_failures_names_both_in_its_record() {
    let scene: RelinkScene = given_up_relink_scene("relink-both-failures");
    let both: String = String::from(
        "the offline install failed: pnpm: exit status 1: ERR_PNPM_NO_OFFLINE_META: Failed to resolve @napi-rs/tar-freebsd-x64 in package mirror /cache/pnpm/v12/metadata/https%3A+registry.npmjs.org/@napi-rs/tar-freebsd-x64.jsonl; the install with the network failed: pnpm: exit status 1: ERR_PNPM_RESOLVING_NPM_RESOLVER_NETWORK_ERROR: getaddrinfo ENOTFOUND registry.npmjs.org",
    );
    let handlers: RelinkRetries = RelinkRetries {
        said: both.clone(),
        retry: false,
        done_note: None,
    };
    let recovered: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::Recovered = scene.attempt(&handlers);
    assert!(
        recovered.given_up.is_empty(),
        "the handler settled it failed"
    );
    assert_eq!(scene.state(), FAILED, "the record is failed");
    assert_eq!(
        scene.last_failure_in_the_failed_record().as_deref(),
        Some(both.as_str()),
        "the failed record does not name both failures"
    );
    remove(scene.root.as_path());
}
