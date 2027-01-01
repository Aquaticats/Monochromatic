//! What:
//!  Controls for what a removal restores when it cancels itself:
//!  each stop point's first line,
//!  the holder it names,
//!  the destroyed set it reports,
//!  and the status the removal exits with.
//! Why:
//!  The project's answer makes a seen holder cancel before any delete and decides that a
//!  cancellation after part of the history is gone attaches the clone again and reports each destroyed snapshot
//!  (`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
//!  "A cancellation after part of the history is gone").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(done.lines()[0]).toContain('this attempt destroyed no snapshots');
//! ```

use super::{
    CANCELLED_BY_ITSELF,
    TheSelfCancellation,
    TheSelfCancellationDone,
    WhereItStopped,
    the_removal_cancels_itself,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_stand_ins::{
    RecordingMountRequest,
    ScriptedStaged,
    a_nonce,
    a_recorded_binding,
    an_order,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::{
    MountAnswer,
    MountIdentity,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_staged_state::StagedSettlement;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fixtures::guid;
use std::path::{
    Path,
    PathBuf,
};

/// The slot path the reversal's record names.
const SLOT_PATH: &str = "/fixture/repo/.claude/worktrees/fix-flaky-test";

/// The answer a handler gives for the clone put back at its slot.
fn an_answer() -> MountAnswer {
    return MountAnswer {
        dataset: guid(7_828_944_690_444_299_989),
        operation: MountOperation::Mount,
        nonce: a_nonce(),
        outcome: ReceiptOutcome::Done,
        mount: Some(MountIdentity {
            mount_id: 3,
            source: String::from("tank/wt/fix-flaky-test"),
            canonical_path: String::from(SLOT_PATH),
        }),
        failed_step: None,
        errno: None,
    };
}

/// One cancellation at one stop point.
fn a_cancellation(
    name: &str,
    stop: WhereItStopped,
    destroyed: &[&str],
    holders: &[&str],
) -> TheSelfCancellationDone {
    let common: PathBuf = fixture(&format!("cancel-itself-{name}"));
    let order = an_order();
    let request: RecordingMountRequest = RecordingMountRequest {
        order: order.clone(),
        answer: Ok(an_answer()),
    };
    let staged: ScriptedStaged = ScriptedStaged {
        order: order.clone(),
        settlement: StagedSettlement::Removed {
            record: true,
            claim: true,
        },
    };
    let lost: Vec<String> = destroyed
        .iter()
        .map(|lost| return String::from(*lost))
        .collect();
    let holder_lines: Vec<String> = holders
        .iter()
        .map(|holder| return String::from(*holder))
        .collect();
    let record = a_recorded_binding();
    return the_removal_cancels_itself(&TheSelfCancellation {
        common_dir: common.as_path(),
        recorded: &record,
        slot_path: Path::new(SLOT_PATH),
        plan: None,
        destroyed: lost.as_slice(),
        stop,
        holders: holder_lines.as_slice(),
        mount_request: &request,
        staged: &staged,
    })
    .expect("the cancellation reverses the request");
}

#[test]
fn a_refused_destroy_prints_what_the_search_found_and_says_to_remove_again() {
    let done: TheSelfCancellationDone = a_cancellation(
        "refused-destroy",
        WhereItStopped::AtTheHeadDestroy,
        &[],
        &[
            "Found keeping it busy:",
            "- process 7 (keeper): it holds it.",
        ],
    );
    let text: String = done.lines().join("\n");
    assert!(
        text.contains("Found keeping it busy:\n- process 7"),
        "{text}"
    );
    assert!(!text.contains("The holder(s) it named"), "{text}");
    assert!(text.contains("then remove the worktree again"), "{text}");
    assert!(!text.contains("check what still holds the clone"), "{text}");
}

#[test]
fn an_empty_destroyed_list_does_not_promise_that_history_from_prior_attempts_survived() {
    for stop in [
        WhereItStopped::BeforeTheMove,
        WhereItStopped::InStaging,
        WhereItStopped::ByAScanAfterTheUnmount,
        WhereItStopped::ByAScanBeforeADelete,
        WhereItStopped::AtTheRootScan,
        WhereItStopped::AtTheHeadDestroy,
        WhereItStopped::TheForcedArmsFailure,
    ] {
        let done: TheSelfCancellationDone = a_cancellation(
            &format!("nothing-{stop:?}"),
            stop,
            &[],
            &["mnt:[4026532396] holds the clone"],
        );
        let text: String = done.lines().join("\n");
        assert!(
            text.contains("this attempt destroyed no snapshots"),
            "{stop:?}: {text}"
        );
        assert!(
            !text.contains("every snapshot survives"),
            "{stop:?}: {text}"
        );
        if stop == WhereItStopped::InStaging {
            assert!(text.contains("previous removal"), "{text}");
            assert!(text.contains("open files"), "{text}");
            assert!(text.contains("service stop"), "{text}");
        }
        assert!(text.contains("mounted at its slot"), "{stop:?}: {text}");
        assert!(
            text.contains("mnt:[4026532396] holds the clone"),
            "{stop:?}: {text}"
        );
        assert!(!text.contains("cannot be restored"), "{stop:?}: {text}");
        assert_eq!(done.exit_code(), CANCELLED_BY_ITSELF);
    }
}

#[test]
fn an_arm_that_destroyed_a_chunk_reports_each_name_and_that_it_cannot_be_restored() {
    let done: TheSelfCancellationDone = a_cancellation(
        "chunk",
        WhereItStopped::ByAScanBeforeADelete,
        &[
            "tank/clone@sanoid-hourly-2026-11-22_03",
            "tank/clone@sanoid-hourly-2026-11-22_04",
        ],
        &[],
    );
    let text: String = done.lines().join("\n");
    assert!(
        text.contains("snapshots were destroyed and cannot be restored"),
        "{text}"
    );
    assert!(
        text.contains("tank/clone@sanoid-hourly-2026-11-22_03"),
        "{text}"
    );
    assert!(
        text.contains("tank/clone@sanoid-hourly-2026-11-22_04"),
        "{text}"
    );
    assert!(
        text.contains("This removal destroyed 2 snapshot(s)"),
        "{text}"
    );
    assert!(
        text.contains(done.nonce.as_str()),
        "the report names the request's own nonce: {text}"
    );
    assert!(text.contains("mount 3"), "{text}");
    assert!(
        text.contains("staging folder, its record and its claim are gone"),
        "{text}"
    );
    assert!(
        text.contains("cancel-worktree-removal"),
        "the way forward names the command: {text}"
    );
    assert_eq!(done.exit_code(), CANCELLED_BY_ITSELF);
}

/// A retry can reach a holder before deleting anything else and still owe the earlier losses.
#[test]
fn a_holder_on_a_resumed_removal_does_not_hide_the_snapshots_already_destroyed() {
    let prior = "tank/clone@lost-on-the-last-attempt";
    let done = a_cancellation("resumed", WhereItStopped::InStaging, &[prior], &[]);
    let text: String = done.lines().join("\n");
    assert!(text.contains(prior), "{text}");
    assert!(text.contains("cannot be restored"), "{text}");
    assert!(!text.contains("nothing was destroyed"), "{text}");
    assert!(!text.contains("every snapshot survives"), "{text}");
}

#[test]
fn the_head_destroy_arm_says_the_snapshot_list_was_empty_and_that_a_holder_outlasted_it() {
    let done: TheSelfCancellationDone = a_cancellation(
        "head",
        WhereItStopped::AtTheHeadDestroy,
        &["tank/clone@one"],
        &[],
    );
    let text: String = done.lines().join("\n");
    assert!(text.contains("dataset is busy"), "{text}");
    assert!(
        text.contains("with the clone's own snapshot list empty"),
        "{text}"
    );
    assert!(text.contains("tank/clone@one"), "{text}");
}

#[test]
fn the_forced_arms_failure_says_what_it_was_asked_for_and_that_the_clone_stands_at_its_slot() {
    let done: TheSelfCancellationDone = a_cancellation(
        "forced",
        WhereItStopped::TheForcedArmsFailure,
        &[],
        &["the copy is locked by a user namespace of its own"],
    );
    let text: String = done.lines().join("\n");
    assert!(
        text.contains("asked to end the holders other than your protected set and could not"),
        "{text}"
    );
    assert!(
        text.contains("the copy is locked by a user namespace of its own"),
        "{text}"
    );
    assert!(text.contains("mounted at its slot"), "{text}");
}

#[test]
fn every_stop_point_says_which_one_it_is_and_where_it_stopped() {
    for stop in [
        WhereItStopped::BeforeTheMove,
        WhereItStopped::InStaging,
        WhereItStopped::ByAScanAfterTheUnmount,
        WhereItStopped::ByAScanBeforeADelete,
        WhereItStopped::AtTheRootScan,
        WhereItStopped::AtTheHeadDestroy,
        WhereItStopped::TheForcedArmsFailure,
    ] {
        assert!(!stop.clause().is_empty(), "{stop:?} carries no clause");
        let done: TheSelfCancellationDone =
            a_cancellation(&format!("every-{stop:?}"), stop, &[], &[]);
        assert_eq!(done.stop, stop);
        let text: String = done.lines().join("\n");
        if stop != WhereItStopped::InStaging {
            assert!(
                !text.contains("The request that was blocked is the removal's `unmount`"),
                "a later stop cannot blame the unmount: {text}"
            );
        }
        assert!(text.contains(stop.clause()), "{stop:?}: {text}");
        assert!(
            text.contains("tank/wt/fix-flaky-test"),
            "the dataset is named: {text}"
        );
        assert!(
            text.contains(&guid(7_828_944_690_444_299_989).file_name()),
            "the GUID is named: {text}"
        );
        assert!(
            text.contains("Ways forward"),
            "a way forward is named: {text}"
        );
    }
}
