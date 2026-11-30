//! What:
//!  The controls of the door two forces reach the forced act by:
//!  the count that asks it,
//!  the count that does not,
//!  the act this build has,
//!  and the two refusals that answer before it is asked anything.
//! Why:
//!  The record keeps two forces as the count that ends every endable holder,
//!  and the act's own caller is asked once by the removal's order,
//!  after the entry wrote the plan and before the first destroy.
//!  No control on this machine may signal a holder it did not start,
//!  so every holder here is the control's own child,
//!  and a holder the act ends in place leads a session of its own,
//!  because a child of the test process is in the test's own session.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const whole = AWholeRemovalForTheArm.over(aFixture(name), ScriptedHolders::always(aScanOfOneHolder(task)));
//! const done = whole.completedWith(RemovalForce::ofCount(2), &TheForcedArmThisBuildHas);
//! expect(holderEnded()).toBe(true);
//! ```

use crate::clone_holder_scan::held_mounts::HeldMount;
use crate::clone_holder_scan::holder_scan::HolderScan;
use crate::clone_holder_scan::namespace_holder::NamespaceHolder;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderTheScanNamed,
    TheHoldersAForceEnds,
};
use crate::testing::test_support::spawn_owned;
use crate::worktree_clone_binding_record::binding_inventory::EntryKind;
use crate::worktree_clone_forced_removal::TheForcedArmThisBuildHas;
use crate::worktree_clone_forced_removal::blocker_end::{
    Blocker,
    TheRequestThatEndsHolders,
    end_the_holders_the_request_names,
};
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::forced_removal_words::RefusalWord;
use crate::worktree_clone_forced_removal::holder_endings::HolderKind;
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::process_session_record::ReadOutcome;
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::the_holders_a_read_can_end;
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    the_refusal_text,
};
use crate::worktree_clone_forced_removal::the_requesters_unit::NoUnitNamesThisCommand;
use crate::worktree_clone_mount_protocol::clone_mount_intent::MountIntent;
use crate::worktree_clone_mount_protocol::clone_mount_receipt::ReceiptOutcome;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_fixtures::TheHoldersAForceAsksAboutOwned;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_fixtures::{
    ADoneUnmount,
    AStagingFolderAControlAnswers,
    ClearingDevice,
    EpochProbe,
    LivePool,
    NOW,
    ORIGIN_OWN_NAME,
    ScriptedForcedArm,
    ScriptedHead,
    ScriptedHolders,
    ScriptedSettle,
    TheCompletion,
    a_clear_scan,
    a_fixture,
    a_scan,
    complete_with_the_arm,
    the_budget,
    the_checks_pool,
};
use crate::worktree_clone_removal_proof_and_plan::removal_fixtures::{
    CLONE,
    CLONE_GUID,
    ORIGIN_CREATETXG,
    ORIGIN_SNAPSHOT_GUID,
    RemovalFixture,
    SLOT,
};
use crate::worktree_clone_removal_proof_and_plan::removal_force::RemovalForce;
use crate::worktree_clone_removal_proof_and_plan::removal_inventory::LiveObject;
use crate::worktree_clone_removal_proof_and_plan::removal_report::TheRemovalDone;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;
use crate::worktree_clone_removal_proof_and_plan::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use std::cell::Cell;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;
use std::rc::Rc;

use crate::worktree_clone_removal_proof_and_plan::removal_fixtures::guid;

/// What:
///  One whole removal a control drives with the arm it answers,
///  and the seams whose own records it reads afterwards.
/// Why:
///  Every one of these controls differs in its count and its arm alone,
///  so the arrangement is made once here and each control states only what it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whole = AWholeRemovalForTheArm.over(aFixture(name), LivePool.healthy(ORIGIN_OWN_NAME));
/// ```
struct AWholeRemovalForTheArm {
    /// The throwaway repository and its records.
    fixture: RemovalFixture,
    /// The pool the proofs read,
    /// whose lists this removal's requests empty.
    pool: LivePool,
    /// The fresh all-namespace scans,
    /// which answer one control's own holder.
    holders: ScriptedHolders,
    /// The device the snapshot requests go to.
    device: ClearingDevice,
    /// The device the head destroy goes to.
    head: ScriptedHead,
    /// Whether the clone has been destroyed,
    /// which the absence proof reads.
    hidden: Rc<Cell<bool>>,
}

impl AWholeRemovalForTheArm {
    /// A removal over one fixture and one scan.
    fn over(
        fixture_name: &str,
        holders: ScriptedHolders,
    ) -> AWholeRemovalForTheArm {
        let fixture: RemovalFixture = a_fixture(fixture_name);
        let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
        let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let head: ScriptedHead = ScriptedHead::succeeding(
            fixture.plan_folder(),
            fixture.recorded().clone_guid,
            Rc::clone(&hidden),
        );
        let device: ClearingDevice = ClearingDevice::over(&pool);
        return AWholeRemovalForTheArm {
            fixture,
            pool,
            holders,
            device,
            head,
            hidden,
        };
    }

    /// The whole removal of this fixture at `force`,
    /// answered by `arm`.
    fn completed_with(
        &self,
        force: RemovalForce,
        arm: &dyn TheHoldersAForceEnds,
    ) -> Result<TheRemovalDone, RemovalStop> {
        let unmount: ADoneUnmount = ADoneUnmount {
            clone_guid: self.fixture.recorded().clone_guid,
        };
        return self.completed_with_unmount(force, arm, &unmount);
    }

    /// The whole removal of this fixture at `force`,
    /// answered by `arm`,
    /// over the unmount answer a control states.
    fn completed_with_unmount(
        &self,
        force: RemovalForce,
        arm: &dyn TheHoldersAForceEnds,
        unmount: &dyn RemovalUnmount,
    ) -> Result<TheRemovalDone, RemovalStop> {
        let probe: EpochProbe = EpochProbe {
            pool: the_checks_pool(),
            hidden: Rc::clone(&self.hidden),
        };
        let settle: ScriptedSettle = ScriptedSettle::succeeding();
        let staging: AStagingFolderAControlAnswers =
            AStagingFolderAControlAnswers::making_nothing();
        return complete_with_the_arm(
            &TheCompletion {
                fixture: &self.fixture,
                pool: &self.pool,
                check: &probe,
                probe: &probe,
                device: &self.device,
                head: &self.head,
                holders: &self.holders,
                settle: &settle,
                cancelling: None,
                budget: the_budget(),
            },
            NOW,
            &staging,
            unmount,
            force,
            arm,
        );
    }
}

/// What:
///  One holder of this control's own task,
///  whose number the scan names and whose record the act reads.
/// Why:
///  The act reads a holder's record and its account,
///  so a control hands it a task it started and owns,
///  never one of another program's.
///  A holder the act may end in place leads a session of its own,
///  because a child of the test process is in the test's own session.
fn a_holder_of_this_control() -> (Child, PathBuf) {
    use std::os::unix::process::CommandExt as _;
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    // SAFETY: `setsid` is async-signal-safe and touches no memory of this process.
    unsafe {
        command.pre_exec(|| {
            let _made: libc::pid_t = libc::setsid();
            return Ok(());
        });
    }
    let child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let task: PathBuf = PathBuf::from("/proc").join(child.id().to_string());
    return (child, task);
}

/// A holder of this control that stays in the test process's own session.
fn a_holder_of_this_control_in_the_commands_session() -> (Child, PathBuf) {
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    let child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let task: PathBuf = PathBuf::from("/proc").join(child.id().to_string());
    return (child, task);
}

/// What:
///  A scan that saw one holder holding the clone at one mount point.
/// Why:
///  The fresh scan is the removal's own reader of holders,
///  and a control states the holder it is about with the task and the copy's place both.
fn a_scan_of_one_holder(task: PathBuf) -> HolderScan {
    let holder: NamespaceHolder = NamespaceHolder {
        namespace: String::from("mnt:[4026532001]"),
        task,
        mounts: vec![HeldMount {
            mount_id: 41,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from("/srv/holder"),
        }],
    };
    return a_scan(vec![holder], Vec::new());
}

///  Wait for one child the control started,
///  bounded by the control's own deadline.
fn a_child_ended(child: &mut Child) -> bool {
    let deadline: std::time::Instant =
        std::time::Instant::now() + std::time::Duration::from_secs(30);
    while std::time::Instant::now() < deadline {
        if child.try_wait().expect("the child answers").is_some() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    return false;
}

/// What:
///  An unmount the scripted slot refuses,
///  as a slot whose clone is held by a task of this command's own namespace would answer.
/// Why:
///  The order's own unmount is the removal's first act on the slot,
///  and a holder of the command's own mount namespace that keeps the clone busy is named by no scan,
///  so a control that states that refusal is the only way to see what the removal does with it
///  without a live pool (the alpha.58 read's Finding 16).
///  The answer is the handler's own shape:
///  an `Unmount` operation for this clone's GUID,
///  the intent's nonce,
///  and an outcome that is not `done`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AnUnmountTheSlotRefuses { requestTheUnmount(intent, guid) { return { ..., outcome: 'refused', failedStep: 'unmount', errno: '16' }; } }
/// ```
struct AnUnmountTheSlotRefuses {
    /// The GUID the answer is filed for.
    clone_guid: DatasetGuid,
}

impl RemovalUnmount for AnUnmountTheSlotRefuses {
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        _the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        return Ok(UnmountAnswer {
            dataset: self.clone_guid,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            outcome: ReceiptOutcome::Refused,
            mount_id: None,
            failed_step: None,
            errno: Some(libc::EBUSY.to_string()),
        });
    }
}

/// What:
///  The unmount's refusal stops the removal before the act is asked,
///  whatever the count,
///  and the sentence says so.
/// Why:
///  The act is asked once,
///  after the entry's unmount and plan,
///  so a holder that keeps the clone busy in this command's own namespace is never handed to it:
///  the removal stops at the unmount's sentence,
///  which is the one a person who typed two forces and met a shell standing in the slot reads
///  (the alpha.58 read's Finding 16).
#[test]
fn an_unmount_the_slot_refuses_stops_the_removal_before_the_act_is_asked() {
    let (mut holder, task) = a_holder_of_this_control();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-unmount-refused",
        ScriptedHolders::in_order(vec![a_scan_of_one_holder(task), a_clear_scan()]),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let unmount: AnUnmountTheSlotRefuses = AnUnmountTheSlotRefuses {
        clone_guid: whole.fixture.recorded().clone_guid,
    };
    let stop: RemovalStop = whole
        .completed_with_unmount(RemovalForce::of_count(2), &arm, &unmount)
        .expect_err("an unmount the slot refuses stops the removal");
    assert!(
        matches!(stop, RemovalStop::UnmountFailed { .. }),
        "the unmount's own refusal is the stop, not {stop:?}"
    );
    assert_eq!(
        arm.times_asked(),
        0,
        "the act is asked after the unmount, and the unmount refused"
    );
    assert!(
        whole.device.sent.borrow().is_empty() && whole.head.sent.borrow().is_empty(),
        "nothing was destroyed under an unmount that refused"
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "the holder the scan named was not ended by any act"
    );
}

/// What:
///  Two forces end the holder the control started,
///  and the removal goes on to its own destroy.
/// Why:
///  The act runs once,
///  after the entry wrote the plan and before the first destroy,
///  and the scan after it sees no holder because the control's scans answer one once.
#[test]
fn two_forces_end_a_holder_the_control_started_and_the_removal_goes_on() {
    let (mut holder, task) = a_holder_of_this_control();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-ends-a-holder",
        ScriptedHolders::in_order(vec![
            a_scan_of_one_holder(task.clone()),
            a_scan_of_one_holder(task),
            a_clear_scan(),
        ]),
    );
    let done: TheRemovalDone = whole
        .completed_with(RemovalForce::of_count(2), &TheForcedArmThisBuildHas)
        .expect("a holder the act ended leaves the removal to its destroy");
    let forced: &[String] = done.forced.lines.as_slice();
    assert!(
        forced
            .iter()
            .any(|line| return line.contains("holds it at /srv/holder")),
        "the report names the holder the act ended: {forced:?}"
    );
    assert!(
        !whole.device.sent.borrow().is_empty(),
        "the removal went on to its snapshot requests"
    );
    assert!(
        !whole.head.sent.borrow().is_empty(),
        "the removal went on to its head destroy"
    );
    assert!(
        a_child_ended(&mut holder),
        "the holder the control started was ended"
    );
}

/// What:
///  An arm whose build left the destroy's re-ask bound unset stops the removal
///  before a destroy is asked,
///  and the sentence names the constant and the build.
/// Why:
///  The bound is the forced act's and a build that unsets it must refuse rather
///  than default,
///  so the removal reads the arm's answer before it sends a request and stops with it,
///  which is a line no other control reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// arm.refusesTheBound = 'the forced removal cannot run: its T_release has no value yet ...';
/// expect(stop.kind).toBe('re-ask-bound-has-no-value'); expect(device.sent).toEqual([]);
/// ```
#[test]
fn an_arm_that_answers_no_re_ask_bound_stops_the_removal_before_its_destroy() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-arm-no-re-ask-bound",
        ScriptedHolders::always(a_clear_scan()),
    );
    let refusal: String =
        crate::worktree_clone_forced_removal::forced_arm_numbers::RefusedClock::ReleaseWait
            .to_string();
    let mut arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    arm.refuses_the_bound = Some(refusal.clone());
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect_err("a build with no bound cannot say how long to ask");
    assert!(
        matches!(stop, RemovalStop::TheReAskBoundHasNoValue { .. }),
        "the arm's own answer is the stop: {stop:?}"
    );
    let sentence: String = stop.message();
    assert!(
        sentence.contains("T_release"),
        "the sentence names the constant the build left unset: {sentence}"
    );
    assert!(
        whole.head.sent.borrow().is_empty(),
        "no destroy is asked when the bound has no value: {:?}",
        whole.head.sent.borrow()
    );
}

/// What:
///  One force and no force end nothing and ask the act nothing.
/// Why:
///  Two forces are the count that ends a holder,
///  and the holder the control started must still run.
#[test]
fn one_force_and_no_force_end_nothing() {
    for (name, force) in [
        ("forced-act-one-force", RemovalForce::of_count(1)),
        ("forced-act-no-force", RemovalForce::none()),
    ] {
        let (mut holder, task) = a_holder_of_this_control();
        let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
            name,
            ScriptedHolders::in_order(vec![a_scan_of_one_holder(task), a_clear_scan()]),
        );
        let stop: RemovalStop = whole
            .completed_with(force, &TheForcedArmThisBuildHas)
            .expect_err("a smaller count stops at the holder");
        assert!(
            matches!(stop, RemovalStop::HoldersSeeTheClone { .. }),
            "the holder's own refusal is the stop, not {stop:?}"
        );
        assert!(
            holder.try_wait().expect("the holder answers").is_none(),
            "nothing signalled the holder"
        );
    }
}

/// What:
///  A holder in the command's own session takes the detach and the removal stops.
/// Why:
///  The command may not end its own session,
///  so the act runs in a child of its own session,
///  and the command stops with the line naming it.
#[test]
fn a_holder_in_the_commands_own_session_takes_the_detach_and_stops_the_removal() {
    let (mut holder, task) = a_holder_of_this_control_in_the_commands_session();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-detaches",
        ScriptedHolders::in_order(vec![
            a_scan_of_one_holder(task.clone()),
            a_scan_of_one_holder(task),
            a_clear_scan(),
        ]),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::detaching();
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect_err("a detach stops the command");
    match stop {
        RemovalStop::TheActWentToAChildOfItsOwnSession {
            said,
        } => assert!(
            said.contains("child of its own session"),
            "the line names the child: {said}"
        ),
        other => panic!("the detach is the stop, not {other:?}"),
    }
    assert_eq!(arm.times_asked(), 1, "the act was asked once");
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "the command itself ended nothing"
    );
}

/// What:
///  An arm that refuses stops the removal with its own sentence,
///  and nothing of the removal was destroyed.
/// Why:
///  The act's refusal is the removal's stop,
///  so a person reads the act's words and not a summary of them.
#[test]
fn an_arm_that_refuses_stops_the_removal_with_its_own_sentence() {
    let (mut holder, task) = a_holder_of_this_control();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-refusal",
        ScriptedHolders::in_order(vec![
            a_scan_of_one_holder(task.clone()),
            a_scan_of_one_holder(task),
            a_clear_scan(),
        ]),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::refusing(String::from(
        "the act's own words about the holder it would not end",
    ));
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect_err("the act's refusal stops the removal");
    assert_eq!(arm.times_asked(), 1, "the act was asked once");
    match &stop {
        RemovalStop::TheForcedArmMadeNoEnding {
            said,
        } => assert_eq!(
            said, "the act's own words about the holder it would not end",
            "the stop carries the act's sentence unchanged"
        ),
        other => panic!("the act's own refusal is the stop, not {other:?}"),
    }
    assert!(
        whole.device.sent.borrow().is_empty() && whole.head.sent.borrow().is_empty(),
        "nothing was destroyed for an act that refused"
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "the command itself ended nothing"
    );
}

/// What:
///  Two forces refuse the snapshot a clone inherited before the act is asked anything.
/// Why:
///  History transferred from the origin is a refusal no force passes,
///  and it is answered in the entry before the act's own scan hands it a holder.
#[test]
fn two_forces_refuse_the_snapshot_a_clone_inherited_before_the_act() {
    let (mut holder, task) = a_holder_of_this_control();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-inherited-history",
        ScriptedHolders::in_order(vec![a_scan_of_one_holder(task), a_clear_scan()]),
    );
    whole.pool.lists.borrow_mut()[0].1.push(LiveObject {
        kind: EntryKind::Snapshot,
        name: format!("{ORIGIN_OWN_NAME}-inherited"),
        guid: guid(ORIGIN_SNAPSHOT_GUID),
        createtxg: ORIGIN_CREATETXG,
        owning_dataset: String::from(CLONE),
        owning_dataset_guid: guid(CLONE_GUID),
    });
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect_err("history the clone inherited refuses at two forces");
    assert!(
        matches!(stop, RemovalStop::TransferredHistory { .. }),
        "the inherited snapshot is the refusal, not {stop:?}"
    );
    assert_eq!(
        arm.times_asked(),
        0,
        "the inherited history is refused before the act is asked"
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  Two forces refuse an object the origin side recorded before the act is asked anything.
/// Why:
///  A bookmark that travelled into the clone with the origin snapshot's tuple is a hit on the origin side,
///  and the comparison runs in the entry.
#[test]
fn two_forces_refuse_an_object_the_origin_side_recorded_before_the_act() {
    let (mut holder, task) = a_holder_of_this_control();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-origin-side",
        ScriptedHolders::in_order(vec![a_scan_of_one_holder(task), a_clear_scan()]),
    );
    whole.pool.bookmarks.borrow_mut().push(LiveObject {
        kind: EntryKind::Bookmark,
        name: format!("{ORIGIN_OWN_NAME}-from-origin"),
        guid: guid(ORIGIN_SNAPSHOT_GUID),
        createtxg: ORIGIN_CREATETXG,
        owning_dataset: String::from(CLONE),
        owning_dataset_guid: guid(CLONE_GUID),
    });
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect_err("an object the origin side recorded refuses at two forces");
    assert!(
        matches!(stop, RemovalStop::OriginSideHit { .. }),
        "the origin-side object is the refusal, not {stop:?}"
    );
    assert_eq!(
        arm.times_asked(),
        0,
        "the origin-side object is refused before the act is asked"
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  A scan that saw no holder asks the act nothing and lets the removal finish.
/// Why:
///  Every removal at two forces without a holder goes on as it always did,
///  so the act's own scan must not turn a clear scan into a stop.
#[test]
fn a_clear_scan_at_two_forces_asks_the_act_nothing_and_goes_on() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-clear-scan",
        ScriptedHolders::always(a_clear_scan()),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect("a clear scan at two forces removes the clone");
    assert_eq!(
        arm.times_asked(),
        0,
        "a scan that saw no holder asks the act nothing"
    );
}

/// What:
///  A scan that sees the holder again after the act ended it stops the destroy.
/// Why:
///  The destroy is guarded by a fresh scan,
///  and a holder the scan names is never destroyed under,
///  even when the act ended the holder the scan before it saw.
#[test]
fn a_scan_that_sees_the_holder_again_stops_the_destroy() {
    let (mut holder, task) = a_holder_of_this_control();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-holder-again",
        ScriptedHolders::always(a_scan_of_one_holder(task)),
    );
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &TheForcedArmThisBuildHas)
        .expect_err("a scan that names a holder stops the destroy");
    assert!(
        stop.message().contains("held again"),
        "the later scan's own refusal is the stop: {}",
        stop.message()
    );
    assert!(
        a_child_ended(&mut holder),
        "the act ended the holder the control started"
    );
}

/// What:
///  The act is handed the plan's own unmount nonce and the account's own folder for its answer.
/// Why:
///  The next command matches the act's answer against the plan's nonce and reads it where the account
///  writes,
///  so an act that made its own nonce answered no plan and printed nothing,
///  and one told to file under the handler's `/run` folder could not file at all
///  (the alpha.58 read's finding 5).
#[test]
fn the_act_is_handed_the_plans_own_nonce_and_the_accounts_own_folder() {
    let (mut holder, task) = a_holder_of_this_control_in_the_commands_session();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-trace-handover",
        ScriptedHolders::in_order(vec![
            a_scan_of_one_holder(task.clone()),
            a_scan_of_one_holder(task),
            a_clear_scan(),
        ]),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::detaching();
    let _stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect_err("a detach stops the command");
    let asked: TheHoldersAForceAsksAboutOwned = arm
        .requests
        .borrow()
        .first()
        .map(|request| return request.clone())
        .expect("the act was asked once");
    // What: the plan the order wrote for this removal, which is what the act's request must answer.
    // Why:  the plan is the record a later command reads, and its nonce is the one the answer is matched by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = readThePlanAt(planPath);
    // ```
    let plan: crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan =
        crate::worktree_clone_removal_proof_and_plan::plan_reading::read_an_existing_plan(
            whole.fixture.common(),
            whole.fixture.recorded().clone_guid,
        )
        .expect("the plan the order wrote reads")
        .expect("a plan stands");
    assert_eq!(
        asked.nonce,
        plan.facts.unmount_nonce.as_str(),
        "the act answers the plan's own unmount request"
    );
    assert_eq!(
        asked.receipt,
        crate::worktree_clone_removal_proof_and_plan::forced_act_traces::ForcedActTraces::home(
            whole.fixture.common(),
        )
        .receipt_path(plan.facts.clone_guid),
        "the answer is filed in the account's own record home and not under /run"
    );
    assert!(
        !asked.receipt.starts_with("/run"),
        "no path the account cannot write is named: {}",
        asked.receipt.display()
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "the command itself ended nothing"
    );
}

/// What:
///  An unmount a control counts,
///  so a control can say whether the removal asked for it at all.
/// Why:
///  The order is what these controls are about:
///  a refusal the account's own reads make must come before the request that takes the clone
///  out of its slot, and the count is the whole evidence for that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ACountedUnmount { asked = 0; requestTheUnmount() { this.asked += 1; return done(); } }
/// ```
struct ACountedUnmount {
    /// The GUID the answer is filed for.
    clone_guid: DatasetGuid,
    /// How many times the removal asked.
    asked: Cell<usize>,
}

impl RemovalUnmount for ACountedUnmount {
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        _the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        self.asked.set(self.asked.get() + 1);
        return Ok(UnmountAnswer {
            dataset: self.clone_guid,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            outcome: ReceiptOutcome::Done,
            mount_id: None,
            failed_step: None,
            errno: None,
        });
    }
}

/// What:
///  One removal of this fixture at two forces,
///  whose scan sees one holder and then a clear view,
///  answered by the arm a control states and the unmount a control counts.
/// Why:
///  The three refusals a read can make share every seam but the sentence the arm answers with,
///  so one arrangement serves all three and each control names only its own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [whole, unmount, holder] = aRemovalWhoseFirstScanSeesOneHolder(name, arm);
/// const stop = whole.completedWithUnmount(two, arm, unmount).expectErr();
/// ```
fn a_removal_whose_first_scan_sees_one_holder(
    name: &str,
    arm: &dyn TheHoldersAForceEnds,
) -> (
    AWholeRemovalForTheArm,
    ACountedUnmount,
    Child,
    Result<TheRemovalDone, RemovalStop>,
) {
    let (holder, task) = a_holder_of_this_control();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        name,
        ScriptedHolders::in_order(vec![a_scan_of_one_holder(task), a_clear_scan()]),
    );
    let unmount: ACountedUnmount = ACountedUnmount {
        clone_guid: whole.fixture.recorded().clone_guid,
        asked: Cell::new(0),
    };
    let answered: Result<TheRemovalDone, RemovalStop> =
        whole.completed_with_unmount(RemovalForce::of_count(2), arm, &unmount);
    return (whole, unmount, holder, answered);
}

/// What:
///  What every one of the three refusals must leave behind:
///  a clone still at its slot,
///  no destruction plan in the plan folder,
///  nothing destroyed,
///  and the arm never asked for its act.
/// Why:
///  This is the state the project's answer chose for these refusals,
///  and the sentence an arm answers with is the only difference between the three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(unmount.asked).toBe(0); expect(whole.fixture.thePlanFolderHolds()).toBe(0);
/// ```
fn the_refusal_left_the_clone_at_its_slot(
    name: &str,
    whole: &AWholeRemovalForTheArm,
    unmount: &ACountedUnmount,
    arm: &ScriptedForcedArm,
    holder: &mut Child,
    answered: &Result<TheRemovalDone, RemovalStop>,
    said: &str,
    the_sentence_carries_the_state: bool,
) {
    let stop: &RemovalStop = answered
        .as_ref()
        .expect_err("the holder the removal cannot finish with stops it");
    assert_eq!(
        unmount.asked.get(),
        0,
        "{name}: the removal refused before it asked for the unmount"
    );
    assert_eq!(
        whole.fixture.the_plan_folder_holds(),
        0,
        "{name}: no destruction plan stands in the plan folder"
    );
    assert!(
        whole.device.sent.borrow().is_empty() && whole.head.sent.borrow().is_empty(),
        "{name}: nothing was destroyed"
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "{name}: the holder the scan named was not ended"
    );
    assert_eq!(
        arm.times_asked(),
        0,
        "{name}: the act after the plan was never reached"
    );
    assert_eq!(
        stop.message(),
        said,
        "{name}: the stop carries the arm's own sentence"
    );
    if the_sentence_carries_the_state {
        for part in [
            "the worktree stands mounted at",
            "no destruction plan was written",
        ] {
            assert!(
                stop.message().contains(part),
                "{name}: the sentence says {part:?}: {}",
                stop.message()
            );
        }
        assert!(
            !stop.message().contains("had already unmounted"),
            "{name}: the sentence does not say the clone left its slot, which it did not: {}",
            stop.message()
        );
    }
}

/// What:
///  A command the service manager started,
///  whose control-group line names no unit,
///  refuses before the removal asks for the unmount.
/// Why:
///  That is one of the three guards the owner kept under two forces,
///  and it is a read of this command's own control group,
///  so it costs the removal nothing to make it before the clone moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theRefusalText(slot, noComponent, 'nothing-yet');
/// const [whole, unmount, holder, answered] = aRemovalWhoseFirstScanSeesOneHolder('unit-guard', refusingBeforeTheUnmount(said));
/// theRefusalLeftTheCloneAtItsSlot(...);
/// ```
#[test]
fn a_command_whose_line_names_no_unit_refuses_before_the_unmount() {
    let said: String = the_refusal_text(
        SLOT,
        &NoUnitNamesThisCommand::NoComponent {
            line: String::from("0::"),
        },
        WhatTheRemovalHasChanged::NothingYet,
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::refusing_before_the_unmount(said.clone());
    let (whole, unmount, mut holder, answered) =
        a_removal_whose_first_scan_sees_one_holder("before-unmount-unit-guard", &arm);
    the_refusal_left_the_clone_at_its_slot(
        "unit guard",
        &whole,
        &unmount,
        &arm,
        &mut holder,
        &answered,
        &said,
        true,
    );
    assert_eq!(
        arm.times_asked_before_the_unmount(),
        1,
        "the order asked the arm once before the unmount"
    );
    let asked: std::cell::Ref<'_, Vec<
        crate::worktree_clone_removal_proof_and_plan::removal_completion_fixtures::TheHoldersAskedBeforeTheUnmount,
    >> = arm.early_asks.borrow();
    let first: &crate::worktree_clone_removal_proof_and_plan::removal_completion_fixtures::TheHoldersAskedBeforeTheUnmount =
        asked.first().expect("the arm was asked before the unmount");
    assert_eq!(
        first.slot,
        whole.fixture.recorded().slot,
        "the ask names the slot the removal is about"
    );
    assert_eq!(
        first.dataset,
        whole.fixture.recorded().clone_dataset,
        "the ask names the clone the add recorded"
    );
    assert_eq!(
        first.holders.len(),
        1,
        "the ask carried the holder the scan named"
    );
    assert!(
        first.holders[0].at.contains("/srv/holder"),
        "the ask carries the scan's own line about the holder: {:?}",
        first.holders[0].at
    );
}

/// What:
///  A holder's process record the kernel will not answer refuses before the unmount.
/// Why:
///  The sentence is the weighing's own,
///  built from a planted blind read because no process of this account gives the kernel cause
///  to refuse one:
///  the stand-in is the reader, and its answer is the shape `read_process_record` builds for `EACCES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theHoldersAReadCanEnd(slot, [row], '/proc', blindRead, 'nothing-yet').throws().said;
/// ```
#[test]
fn an_unreadable_holders_record_refuses_before_the_unmount() {
    let holders: Vec<AHolderTheScanNamed> = vec![AHolderTheScanNamed {
        at: String::from("namespace mnt:[4026532001] holds it at /srv/holder"),
        task: PathBuf::from("/proc/4242"),
    }];
    let blind = |_pid: i32| {
        return ReadOutcome::Blind {
            errno: libc::EACCES,
            word: RefusalWord::HolderBlind,
        };
    };
    let said: String = the_holders_a_read_can_end(
        SLOT,
        holders.as_slice(),
        Path::new("/proc"),
        &blind,
        WhatTheRemovalHasChanged::NothingYet,
    )
    .expect_err("a record the kernel refuses refuses the removal")
    .said;
    assert!(
        said.contains("could not be read"),
        "the sentence names the read that failed: {said}"
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::refusing_before_the_unmount(said.clone());
    let (whole, unmount, mut holder, answered) =
        a_removal_whose_first_scan_sees_one_holder("before-unmount-unreadable-record", &arm);
    the_refusal_left_the_clone_at_its_slot(
        "unreadable record",
        &whole,
        &unmount,
        &arm,
        &mut holder,
        &answered,
        &said,
        true,
    );
}

/// What:
///  A holder of a kind this build does not end by ending its blockers refuses before the unmount.
/// Why:
///  The sentence is the signal stage's own,
///  built over a stated holder of a kind the table gives another ending,
///  because the weighing names only the two kinds an account comparison can tell
///  and both of those the table ends by ending their blockers.
///  So no read this build makes reaches this refusal today,
///  and this control stands in for an arm whose build refuses one:
///  what it proves is the order, and the sentence it hands over is the stage's,
///  which the state clause reaches only where the act appends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = endTheHoldersTheRequestNames({ requester, holders: [{ kind: 'taskless-namespace' }] }, window, sleep).throws().said;
/// ```
#[test]
fn a_holder_of_a_kind_this_build_cannot_end_refuses_before_the_unmount() {
    // What: a requester the stage never pins, because the kind refuses before any pin is taken.
    // Why:  the refusal this control is about is the table's, and a pin needs a process this control started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requester = { pid: 1, started: 0 };
    // ```
    let requester: Blocker = Blocker {
        pid: 1,
        started: 0,
    };
    let said: String = end_the_holders_the_request_names(
        &TheRequestThatEndsHolders {
            requester,
            holders: &[AHolderProvedEndable {
                kind: HolderKind::TasklessNamespace,
                pid: 4242,
                started: 1,
            }],
        },
        TimeoutWindow::of_the_constants().expect("the build sets its waits"),
        |_pause: std::time::Duration| {},
    )
    .expect_err("a kind the table does not end by ending its blockers refuses the whole request")
    .said;
    assert!(
        said.contains("taskless-namespace"),
        "the sentence names the kind the table cannot end: {said}"
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::refusing_before_the_unmount(said.clone());
    let (whole, unmount, mut holder, answered) =
        a_removal_whose_first_scan_sees_one_holder("before-unmount-unendable-kind", &arm);
    the_refusal_left_the_clone_at_its_slot(
        "unendable kind",
        &whole,
        &unmount,
        &arm,
        &mut holder,
        &answered,
        &said,
        false,
    );
}
