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
use std::cell::RefCell;
use std::path::Path;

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
}

impl ScriptedAnswer {
    fn cancelling() -> ScriptedAnswer {
        return ScriptedAnswer {
            refuses: None,
            asked: RefCell::new(Vec::new()),
        };
    }

    fn refusing() -> ScriptedAnswer {
        return ScriptedAnswer {
            refuses: Some(THE_FAILURE_SENTENCE),
            asked: RefCell::new(Vec::new()),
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
