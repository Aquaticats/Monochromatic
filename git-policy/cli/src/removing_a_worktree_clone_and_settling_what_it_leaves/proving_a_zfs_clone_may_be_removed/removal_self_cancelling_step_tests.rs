//! What:
//!  The controls of the one call each stop point makes:
//!  no answer wired,
//!  an answer that cancels the removal,
//!  and an answer that cannot.
//! Why:
//!  A stop point's two shapes are the whole of what this step decides,
//!  and a control reads them without a pool,
//!  a namespace or a repository,
//!  so the release's own reading of a stop is what is asserted rather than a fixture's guess at it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(cancelledAt({ cancelling: undefined, ... })).toBeUndefined();
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use super::{
    at_the_unmount,
    TheStopTheRemovalTakes,
    cancelled_at,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    PlanAttempt,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::SnapshotOutcome;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::{
    TheCancellationFailed,
    TheCancelledRemoval,
    TheRemovalCancelling,
    TheStopPoint,
    TheStoppedRemoval,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    ExpectedUnmount,
    UnmountAnswer,
    verify_the_clone_unmount,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use std::cell::RefCell;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
};
use std::time::{
    Duration,
    Instant,
};

/// The lines an answer that cancels a removal reports.
const THE_ANSWERS_LINES: &[&str] = &[
    "removal of `one` cancelled itself: a holder kept the clone's unmount busy, so this attempt destroyed no snapshots. On a retry, check the previous removal's destruction plan for earlier losses. The clone is mounted at its slot.",
    "The destruction plan at the saved path records the outcomes of the removal attempts.",
];

/// The sentence an answer that cannot cancel reports.
const THE_FAILURE_SENTENCE: &str =
    "the handler answered no receipt before this removal's own deadline.";

/// What:
///  An answer a control scripts,
///  which either cancels the removal or says why it cannot.
/// Why:
///  The removal's step reads only the answer's lines and status,
///  so a control that keeps the request proves what the step asked without a pool or a repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = { refuses: undefined, asked: [] };
/// ```
struct ScriptedAnswer {
    refuses: Option<&'static str>,
    asked: RefCell<Vec<(String, usize, TheStopPoint)>>,
    asked_holders: RefCell<Vec<Vec<String>>>,
}

impl ScriptedAnswer {
    fn cancelling() -> ScriptedAnswer {
        return ScriptedAnswer {
            refuses: None,
            asked: RefCell::new(Vec::new()),
            asked_holders: RefCell::new(Vec::new()),
        };
    }

    fn refusing() -> ScriptedAnswer {
        return ScriptedAnswer {
            refuses: Some(THE_FAILURE_SENTENCE),
            asked: RefCell::new(Vec::new()),
            asked_holders: RefCell::new(Vec::new()),
        };
    }
}

impl TheRemovalCancelling for ScriptedAnswer {
    fn cancel_the_removal(
        &self,
        request: &TheStoppedRemoval<'_>,
    ) -> Result<TheCancelledRemoval, TheCancellationFailed> {
        self.asked.borrow_mut().push((
            String::from(request.slot),
            request.destroyed.len(),
            request.stop,
        ));
        self.asked_holders
            .borrow_mut()
            .push(request.holders.to_vec());
        return match self.refuses {
            None => Ok(TheCancelledRemoval {
                lines: THE_ANSWERS_LINES
                    .iter()
                    .map(|line| return String::from(*line))
                    .collect(),
                code: 1,
            }),
            Some(sentence) => Err(TheCancellationFailed {
                sentence: String::from(sentence),
            }),
        };
    }
}

/// One stop at the scan before a delete over the fixture's own common folder.
fn the_stop<'a>(
    cancelling: Option<&'a dyn TheRemovalCancelling>,
    plan: Option<&'a DestructionPlan>,
    holders: &'a [String],
) -> TheStopTheRemovalTakes<'a> {
    return TheStopTheRemovalTakes {
        cancelling,
        common_dir: Path::new("/tmp/the-removal-step"),
        slot: "one",
        plan,
        holders,
        stop: TheStopPoint::ByAScanBeforeADelete,
    };
}

#[test]
fn a_removal_with_no_answer_wired_keeps_the_stop_it_had() {
    let holders: Vec<String> = vec![String::from("mnt:[4026532001] holds /srv/holder")];
    assert_eq!(
        cancelled_at(&the_stop(None, None, holders.as_slice())),
        None,
        "a control that hands no answer must read the stop the removal made rather than a cancellation"
    );
}

#[test]
fn an_answer_that_cancels_the_removal_prints_its_own_report() {
    let answer: ScriptedAnswer = ScriptedAnswer::cancelling();
    let holders: Vec<String> = vec![String::from("mnt:[4026532001] holds /srv/holder")];
    let stopped: RemovalStop = cancelled_at(&the_stop(Some(&answer), None, holders.as_slice()))
        .expect("an answer is wired, so the stop is the answer's");
    let RemovalStop::TheRemovalCancelledItself {
        said,
    } = &stopped
    else {
        panic!("the answer cancelled the removal, and the stop is {stopped:?}");
    };
    assert_eq!(
        said.as_str(),
        THE_ANSWERS_LINES.join("\n"),
        "the report a person reads is the answer's own, line for line"
    );
    assert_eq!(
        stopped.message(),
        THE_ANSWERS_LINES.join("\n"),
        "the removal prints the report as it stands rather than wrapping it"
    );
    assert_eq!(
        answer.asked.borrow().as_slice(),
        [(String::from("one"), 0, TheStopPoint::ByAScanBeforeADelete)].as_slice(),
        "the answer is asked under the removal's slot, its destroyed names and its stop point"
    );
}

#[test]
fn an_answer_that_cannot_cancel_names_the_stop_and_its_own_sentence() {
    let answer: ScriptedAnswer = ScriptedAnswer::refusing();
    let stopped: RemovalStop = cancelled_at(&the_stop(Some(&answer), None, &[]))
        .expect("an answer is wired, so the stop is the answer's");
    let RemovalStop::TheRemovalCouldNotCancelItself {
        stop,
        said,
    } = &stopped
    else {
        panic!("the answer could not cancel, and the stop is {stopped:?}");
    };
    assert_eq!(
        stop,
        &TheStopPoint::ByAScanBeforeADelete.clause(),
        "the sentence names where the removal stopped"
    );
    assert_eq!(said, THE_FAILURE_SENTENCE);
    assert!(
        stopped.message().contains(THE_FAILURE_SENTENCE),
        "the sentence a person reads carries the answer's own words"
    );
    assert!(
        stopped.message().contains("cancel-worktree-removal"),
        "a removal that could not put its clone back names the command that can"
    );
}

/// A fresh mount request must replace the refused unmount before an unrelated ZFS event can act on it.
/// Keep the root scan in both cancellation reports.
#[test]
fn a_private_mount_before_the_move_reverses_the_request_and_keeps_the_scan() {
    let entry = RemovalEntry {
        common_dir: Path::new("repository.git"),
        slot: "still-mounted",
    };
    let report = "another namespace holds the clone at its private mount";
    for answer in [ScriptedAnswer::cancelling(), ScriptedAnswer::refusing()] {
        let stop = RemovalStop::UnmountFailed {
            step: String::from(RefusalWord::HolderHeld.word()),
            said: String::from(report),
        };
        let outcome = at_the_unmount(&entry, Some(&answer), RemovalForce::none(), stop);
        assert_eq!(
            answer.asked.borrow().as_slice(),
            [(String::from(entry.slot), 0, TheStopPoint::AtTheRootScan)].as_slice(),
            "a refusal before staging needs a new mount request and destroys nothing"
        );
        let text = outcome.message();
        assert!(
            text.contains(report),
            "the holder's location was lost: {text}"
        );
        let expected = answer.refuses.unwrap_or(THE_ANSWERS_LINES[0]);
        assert!(
            text.contains(expected),
            "the reversal answer was lost: {text}"
        );
    }
}

/// Every refused or unproved unmount request is taken back,
/// whether the removal carried a force or the receipt disagreed with the request.
#[test]
fn a_forced_or_unproved_refusal_reverses_its_unmount_request() {
    let entry = RemovalEntry {
        common_dir: Path::new("repository.git"),
        slot: "not-a-confirmed-refusal",
    };
    for (force, step) in [
        (RemovalForce::of_count(1), RefusalWord::HolderHeld.word()),
        (RemovalForce::none(), "answer-nonce"),
    ] {
        let answer = ScriptedAnswer::cancelling();
        let stop = RemovalStop::UnmountFailed {
            step: String::from(step),
            said: String::from("the handler refused the unmount"),
        };
        let outcome = at_the_unmount(&entry, Some(&answer), force, stop);
        assert_eq!(
            answer.asked.borrow().as_slice(),
            [(String::from(entry.slot), 0, TheStopPoint::AtTheUnmount)].as_slice(),
            "a refused or unproved unmount writes a fresh mount request"
        );
        let text = outcome.message();
        assert!(text.contains(THE_ANSWERS_LINES[0]), "{text}");
        assert!(
            text.contains("the handler refused the unmount"),
            "the stop keeps the handler's own reason: {text}"
        );
    }
}

/// A refused unmount whose own request cannot be taken back names the command that does it.
#[test]
fn a_refused_unmount_that_cannot_be_taken_back_names_the_command_that_does() {
    let entry = RemovalEntry {
        common_dir: Path::new("repository.git"),
        slot: "refused-unmount",
    };
    let answer = ScriptedAnswer::refusing();
    let stop = RemovalStop::UnmountFailed {
        step: String::from("unmount"),
        said: String::from("the handler refused the unmount"),
    };
    let outcome = at_the_unmount(&entry, Some(&answer), RemovalForce::none(), stop);
    let text = outcome.message();
    assert!(
        text.contains("could not take its own `unmount` request back"),
        "{text}"
    );
    assert!(text.contains(THE_FAILURE_SENTENCE), "{text}");
    assert!(text.contains("cancel-worktree-removal"), "{text}");
}

#[test]
fn a_plan_tells_its_answer_how_many_names_it_destroyed() {
    // A plan whose first write stands records no destroyed snapshot, so its answer is told none.
    let fresh: ScriptedAnswer = ScriptedAnswer::cancelling();
    let plan: DestructionPlan =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fixtures::sample_plan();
    let _ = cancelled_at(&the_stop(Some(&fresh), Some(&plan), &[]));
    let asked = fresh.asked.borrow();
    let (_, destroyed, _) = asked.first().expect("the answer was asked");
    assert_eq!(
        *destroyed, 0,
        "a plan whose first write stands records no destroyed snapshot, so its answer is told none"
    );
    drop(asked);

    // A plan whose history ends on one destroyed name tells its answer that name, so a cancellation reports
    // what it cannot restore.
    let mut destroyed_plan: DestructionPlan = plan;
    let snapshot = destroyed_plan.attempts[0].snapshot.clone();
    destroyed_plan.attempts.push(PlanAttempt {
        snapshot,
        attempt: 1,
        outcome: SnapshotOutcome::Destroyed,
        errno: None,
    });
    let answered: ScriptedAnswer = ScriptedAnswer::cancelling();
    let _ = cancelled_at(&the_stop(Some(&answered), Some(&destroyed_plan), &[]));
    let asked_again = answered.asked.borrow();
    let (_, destroyed_again, _) = asked_again.first().expect("the answer was asked");
    assert_eq!(
        *destroyed_again, 1,
        "the one name the plan's history destroyed is the one its answer is told"
    );
}

/// What:
///  The answer that cancels the removal echoes the holders it was told.
/// Why:
///  A control reads the refusal a person gets when the rollback report is the holder material,
///  so the scripted answer must print the holder lines the removal handed it.
struct EchoingAnswer;

impl TheRemovalCancelling for EchoingAnswer {
    fn cancel_the_removal(
        &self,
        request: &TheStoppedRemoval<'_>,
    ) -> Result<TheCancelledRemoval, TheCancellationFailed> {
        let mut lines: Vec<String> = vec![String::from(
            "removal of `one` cancelled itself: the clone's unmount was blocked by a holder in another session, so this attempt destroyed no snapshots. The clone is mounted at its slot.",
        )];
        if !request.holders.is_empty() {
            lines.push(format!(
                "The holder(s) it named:\n{}",
                request.holders.join("\n")
            ));
        }
        return Ok(TheCancelledRemoval {
            lines,
            code: 1,
        });
    }
}

/// What:
///  A child planted with its working folder inside the clone is named by the rollback refusal,
///  with its program and the moment it started.
/// Why:
///  This is the failure issue 7006 reports:
///  a confined program standing in the clone kept the unmount busy,
///  and the removal cancelled itself naming nobody;
///  the rollback report the handler filed and the cancellation's own words must name it.
#[test]
fn a_holder_with_its_working_folder_in_the_clone_is_named_by_the_rollback_refusal() {
    let root: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(
            "rollback-names-a-working-directory-holder",
        );
    let slot: PathBuf = root.join("clone");
    std::fs::create_dir_all(slot.as_path()).expect("the clone folder is made");
    let mut command: Command = Command::new("sleep");
    command.arg("600").current_dir(slot.as_path());
    let mut holder: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
            .expect("the holder starts in the clone");
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    let wanted: PathBuf = std::fs::canonicalize(slot.as_path()).expect("the slot resolves");
    loop {
        let link: PathBuf = PathBuf::from(format!("/proc/{}/cwd", holder.id()));
        if std::fs::read_link(link).ok() == Some(wanted.clone()) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the holder's working folder never reached the clone"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let namespace: String = std::fs::read_link("/proc/self/ns/mnt")
        .expect("this process's mount namespace link reads")
        .to_string_lossy()
        .into_owned();
    let dataset: DatasetGuid = DatasetGuid::parse("7828944690444299989").expect("a GUID");
    let nonce: RequestNonce =
        RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a nonce");
    let source: String = String::from("tank/wt/fix-flaky-test");
    let scan: HolderScan = HolderScan {
        dataset,
        source: source.clone(),
        nonce: nonce.clone(),
        own_namespace: Some(namespace.clone()),
        namespaces_scanned: 2,
        own_mounts: Vec::new(),
        holders: vec![NamespaceHolder {
            namespace,
            task: PathBuf::from(format!("/proc/{}/task/{}", holder.id(), holder.id())),
            mounts: vec![HeldMount {
                mount_id: 41,
                root: PathBuf::from("/"),
                mount_point: slot.clone(),
            }],
        }],
        incomplete: Vec::new(),
        time: String::from("2026-12-18T00:39:35.000Z"),
    };
    let results: PathBuf = root.join("results");
    std::fs::create_dir_all(results.as_path()).expect("the results folder is made");
    let owner: u32 = std::fs::metadata(results.as_path())
        .expect("the results folder's metadata reads")
        .uid();
    let files: ScanFile = ScanFile::at(results, owner);
    files
        .publish_the_scan_file(&scan)
        .expect("the rollback scan file is published");
    let answer: UnmountAnswer = UnmountAnswer {
        dataset,
        operation: MountOperation::Unmount,
        nonce: nonce.clone(),
        outcome: ReceiptOutcome::Cancelled,
        mount_id: None,
        failed_step: Some(String::from("bind-gone")),
        errno: None,
        said: None,
    };
    let report: String = verify_the_clone_unmount(
        &answer,
        &ExpectedUnmount {
            clone_guid: dataset,
            nonce,
        },
        source.as_str(),
        &files,
    )
    .expect_err("a rollback names the holder rather than proving the unmount")
    .message();
    let entry = RemovalEntry {
        common_dir: Path::new("repository.git"),
        slot: "one",
    };
    let stop = RemovalStop::UnmountFailed {
        step: String::from("bind-gone"),
        said: report,
    };
    let outcome = at_the_unmount(&entry, Some(&EchoingAnswer), RemovalForce::none(), stop);
    let text: String = outcome.message();
    assert!(
        text.contains(format!("process {} (sleep)", holder.id()).as_str()),
        "the refusal names the holder's process and program: {text}"
    );
    assert!(
        text.contains("has run since"),
        "the refusal names when the holder started: {text}"
    );
    assert!(
        text.contains(slot.display().to_string().as_str()),
        "the refusal names the folder the holder stands in: {text}"
    );
    let _killed: std::io::Result<()> = holder.kill();
    let _waited: std::io::Result<std::process::ExitStatus> =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            holder,
            Duration::from_secs(10),
        );
}

/// A busy unmount's rollback report reaches the answer that cancels the removal,
/// so its holder lines are printed under the holders the cancellation named.
#[test]
fn a_busy_unmount_passes_the_holders_its_report_names() {
    let entry = RemovalEntry {
        common_dir: Path::new("repository.git"),
        slot: "one",
    };
    let answer: ScriptedAnswer = ScriptedAnswer::cancelling();
    let report: String = String::from(
        "At 2026-12-18T00:39:35.000Z the root scan of `pool/clone` reported the following mounts. 0 namespace read(s) were incomplete.\nnamespace mnt:[4026531832] holds it at /srv/slot (mount 41, read through task /proc/42/task/42): process 42 (ffmpeg), which has run since 2026-12-17T19:37:38.000Z\nEach holder names the process its task path names.",
    );
    let stop = RemovalStop::UnmountFailed {
        step: String::from("bind-gone"),
        said: report.clone(),
    };
    let outcome = at_the_unmount(&entry, Some(&answer), RemovalForce::none(), stop);
    assert!(matches!(
        outcome,
        RemovalStop::TheRemovalCancelledItself { .. }
    ));
    let asked = answer.asked_holders.borrow();
    assert_eq!(asked.len(), 1, "the answer was asked once");
    assert_eq!(
        asked[0],
        report.lines().map(String::from).collect::<Vec<String>>(),
        "every holder line the report named reached the cancellation answer"
    );
}
