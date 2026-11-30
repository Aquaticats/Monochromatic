//! What:
//!  The controls of the door two forces reach the forced arm by:
//!  the count that asks it,
//!  the count that does not,
//!  the arm this build answers with,
//!  and the two refusals that answer before it is asked anything.
//! Why:
//!  The record keeps two forces as the count that ends every endable holder,
//!  and the round that threads the seam down proves only that the count arrives:
//!  no control on this machine may signal a holder,
//!  stop a unit or take a mount down,
//!  so a control answers the arm with a spy that keeps what it was handed
//!  and the removal's own answer is read from its stop and its plan.
//!  The two refusal controls carry a holder the scan saw as well,
//!  so a run that reached the arm would ask it:
//!  the spy's own count is what proves the refusal came first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const arm = ScriptedForcedArm.endingNothing();
//! const stop = completeWithTheArm(theCompletion({...}), moment, staging, unmount, RemovalForce.ofCount(2), arm);
//! expect(arm.timesAsked()).toBe(1);
//! ```

use crate::clone_holder_scan::held_mounts::HeldMount;
use crate::clone_holder_scan::holder_scan::HolderScan;
use crate::clone_holder_scan::namespace_holder::NamespaceHolder;
use crate::foundation::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
use crate::testing::test_support::spawn_owned;
use crate::worktree_clone_binding_record::binding_inventory::EntryKind;
use crate::worktree_clone_forced_removal::TheForcedArmThisBuildHas;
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
    a_scan_with_a_holder,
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
};
use crate::worktree_clone_removal_proof_and_plan::removal_force::RemovalForce;
use crate::worktree_clone_removal_proof_and_plan::removal_inventory::LiveObject;
use crate::worktree_clone_removal_proof_and_plan::removal_report::TheRemovalDone;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;
use std::cell::Cell;
use std::path::PathBuf;
use std::process::Child;
use std::rc::Rc;

use crate::worktree_clone_removal_proof_and_plan::plan_reading::read_the_plan;
use crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan;
use crate::worktree_clone_removal_proof_and_plan::plan_words::SnapshotOutcome;
use crate::worktree_clone_removal_proof_and_plan::removal_fixtures::guid;

/// The slot a fixture's own binding names,
/// which every sentence a control reads spells.
const SLOT: &str = "fix-flaky-test";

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
        // What: the device first, because it holds the pool's own lists.
        // Why:  a device over a copy would leave the pool listing what a request destroyed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const device = ClearingDevice.over(pool);
        // ```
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
        let probe: EpochProbe = EpochProbe {
            pool: the_checks_pool(),
            hidden: Rc::clone(&self.hidden),
        };
        let settle: ScriptedSettle = ScriptedSettle::succeeding();
        let unmount: ADoneUnmount = ADoneUnmount {
            clone_guid: self.fixture.recorded().clone_guid,
        };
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
            &unmount,
            force,
            arm,
        );
    }

    /// The plan this run wrote,
    /// which every refusal past the plan's first write leaves standing.
    fn the_plan(&self) -> DestructionPlan {
        return read_the_plan(self.fixture.common(), self.fixture.recorded().clone_guid)
            .expect("the plan this run wrote stands");
    }
}

/// What:
///  One holder of this control's own task,
///  whose number the scan names and whose record the arm reads.
/// Why:
///  The arm names a holder's kind by reading its task's record and its account,
///  so a control hands it a task it started and owns,
///  never one of another program's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = spawnOwned('sleep', ['120']);
/// ```
fn a_holder_of_this_control() -> (Child, PathBuf) {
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = aScan([{ namespace, task, mounts: [{ mountPoint: '/srv/holder' }] }], []);
/// ```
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

/// What:
///  Two forces hand the holders a fresh scan saw to the forced arm,
///  and the arm is asked about the clone the removal is about.
/// Why:
///  This is the count's own path:
///  the scan sees a holder,
///  two forces hand it over,
///  and the arm's answer is what the removal goes on with.
///  A spy proves every fact the arm is handed without an ending being made,
///  which no control on this machine may make.
#[test]
fn two_forces_hand_a_holder_the_table_ends_to_the_forced_arm() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-arm-hand-over",
        ScriptedHolders::always(a_scan_with_a_holder()),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let done: TheRemovalDone = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect("an arm that ends nothing lets the removal go on");
    // What: one request per scan that saw a holder, and every one about this clone and this holder.
    // Why:  the removal scans again before each destroy it sends, so an arm that ended nothing is asked again by the
    //  next scan; what must not vary is the clone and the holder each request names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(arm.timesAsked()).toBeGreaterThan(0);
    // for (const asked of arm.requests) expect(asked.holders[0].task).toBe('/proc/1234');
    // ```
    let asked_count: usize = arm.times_asked();
    assert!(
        asked_count > 0,
        "the removal asked the forced arm about the holder it saw"
    );
    for asked in arm.requests.borrow().iter() {
        assert_eq!(asked.slot, SLOT, "the arm is asked about this slot");
        assert_eq!(asked.dataset, CLONE, "the arm is asked about this clone");
        assert_eq!(asked.holders.len(), 1, "one holder was handed over");
        assert!(
            asked.holders[0]
                .at
                .contains("namespace mnt:[4026532001] holds it at /srv/holder"),
            "the holder's line names its namespace and where it holds the copy: {}",
            asked.holders[0].at
        );
        assert_eq!(
            asked.holders[0].task,
            PathBuf::from("/proc/1234"),
            "the task the scan read the namespace through travels unchanged"
        );
    }
    assert!(
        done.slot == SLOT,
        "the removal went on to its own report: {done:?}"
    );
    assert!(
        !whole.device.sent.borrow().is_empty(),
        "an arm that ended nothing leaves the removal to its own requests"
    );
}

/// What:
///  An arm whose build left the destroy's re-ask bound unset stops the removal
///  before a destroy is asked,
///  and the sentence names the constant and the build.
/// Why:
///  The bound is the forced act's and a build that unsets it must refuse rather
///  than default,
///  so the removal reads the arm's answer before it sends a request and stops with
///  it,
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
///  This build's arm answers two forces with its sentence,
///  the removal stops on it,
///  and nothing was ended and nothing was destroyed.
/// Why:
///  The arm this crate builds names every holder's kind and what that kind owes,
///  and it makes no ending:
///  so the removal must stop with that sentence before its first request,
///  and the holder it names must still be running afterwards.
#[test]
fn this_build_s_arm_makes_no_ending_and_says_what_the_kind_owes() {
    let (mut holder, task) = a_holder_of_this_control();
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-arm-no-ending",
        ScriptedHolders::always(a_scan_of_one_holder(task)),
    );
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &TheForcedArmThisBuildHas)
        .expect_err("this build's arm makes no ending, so the removal stops");
    let said: String = stop.message();
    for part in [
        "carried two forces",
        "asked the forced arm to end the holders a fresh all-namespace scan saw",
        "namespace mnt:[4026532001] holds it at /srv/holder",
        "a holder of kind session-task",
        "whose ending this build's table gives as end-the-blockers-and-then-unmount",
        "Nothing was ended and nothing was destroyed",
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
    assert!(
        whole.device.sent.borrow().is_empty(),
        "no snapshot request follows the arm's refusal"
    );
    assert!(
        whole.head.sent.borrow().is_empty(),
        "no head request follows the arm's refusal"
    );
    let plan: DestructionPlan = whole.the_plan();
    assert!(
        plan.named_snapshots().iter().all(|snapshot| return plan
            .current_state(snapshot.name.as_str())
            .map(|held| return held.outcome == SnapshotOutcome::Intact)
            .unwrap_or(false)),
        "every name the plan holds is still intact, so nothing was destroyed"
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  An arm that refuses stops the removal with its own sentence.
/// Why:
///  The arm's refusal is the removal's stop,
///  so a person reads the arm's words and not a removal's summary of them,
///  and nothing of this removal was destroyed.
#[test]
fn an_arm_that_refuses_stops_the_removal_with_its_own_sentence() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-arm-refusal",
        ScriptedHolders::always(a_scan_with_a_holder()),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::refusing(String::from(
        "the arm's own words about the holder it would not end",
    ));
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect_err("the arm's refusal stops the removal");
    assert_eq!(arm.times_asked(), 1, "the arm was asked once");
    match &stop {
        RemovalStop::TheForcedArmMadeNoEnding {
            said,
        } => assert_eq!(
            said, "the arm's own words about the holder it would not end",
            "the stop carries the arm's sentence unchanged"
        ),
        other => panic!("the arm's own refusal is the stop, not {other:?}"),
    }
    assert!(
        stop.message().contains("the arm's own words"),
        "the person reads the arm's sentence: {}",
        stop.message()
    );
    assert!(
        whole.device.sent.borrow().is_empty(),
        "no snapshot request follows the arm's refusal"
    );
}

/// What:
///  One force and no force stop at the holders and ask the arm nothing.
/// Why:
///  Two forces are the count that ends a holder,
///  so a smaller count may not reach the arm at all:
///  the spy's own count is what proves it,
///  and the stop names the holders as it always did.
#[test]
fn one_force_stops_at_the_holders_and_asks_no_arm() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-arm-the-smaller-count",
        ScriptedHolders::always(a_scan_with_a_holder()),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(1), &arm)
        .expect_err("a holder stops a removal that carried one force");
    assert_eq!(arm.times_asked(), 0, "one force never reaches the arm");
    match &stop {
        RemovalStop::HoldersSeeTheClone {
            holders,
            ..
        } => assert_eq!(holders.len(), 1, "the stop names the holder"),
        other => panic!("a holder's own refusal is the stop, not {other:?}"),
    }
    assert!(
        stop.message().contains("fewer than two forces"),
        "the sentence says the count is why: {}",
        stop.message()
    );
}

/// What:
///  A removal that carried no force also stops at the holders and asks the arm nothing.
/// Why:
///  The smaller count is the same either way,
///  and a control of one force alone could hide a test that the count is read at all.
#[test]
fn no_force_stops_at_the_holders_and_asks_no_arm() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-arm-no-force",
        ScriptedHolders::always(a_scan_with_a_holder()),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::none(), &arm)
        .expect_err("a holder stops a removal that carried no force");
    assert_eq!(arm.times_asked(), 0, "no force never reaches the arm");
    assert!(
        matches!(stop, RemovalStop::HoldersSeeTheClone { .. }),
        "a holder's own refusal is the stop, not {stop:?}"
    );
}

/// What:
///  Two forces refuse the snapshot a clone inherited before the arm is asked anything.
/// Why:
///  History transferred from the origin is a refusal no force passes,
///  and it is answered before the scan that hands holders over:
///  the scan in this control saw a holder,
///  so a run that reached the arm would ask its spy.
#[test]
fn two_forces_refuse_the_snapshot_a_clone_inherited_before_the_arm() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-arm-inherited-history",
        ScriptedHolders::always(a_scan_with_a_holder()),
    );
    // What: one snapshot of the clone at or below the clone's own group, which is the origin's history.
    // Why:  a promoted clone lists the origin's snapshot as its own with that snapshot's tuple unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pool.lists[CLONE].push({ kind: 'snapshot', name: `${ORIGIN_OWN_NAME}-inherited`,
    //   guid: ORIGIN_SNAPSHOT_GUID, createtxg: ORIGIN_CREATETXG });
    // ```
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
        "the inherited history is refused before the arm is asked"
    );
    assert!(
        whole.device.sent.borrow().is_empty() && whole.head.sent.borrow().is_empty(),
        "nothing was destroyed for a clone that inherited history"
    );
}

/// What:
///  Two forces refuse an object the origin side recorded before the arm is asked anything.
/// Why:
///  A bookmark that travelled into the clone with the origin snapshot's tuple is a hit on the origin side,
///  and the comparison runs in the entry,
///  before the scan that hands holders over.
#[test]
fn two_forces_refuse_an_object_the_origin_side_recorded_before_the_arm() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-arm-origin-side",
        ScriptedHolders::always(a_scan_with_a_holder()),
    );
    // What: a bookmark of the clone carrying the origin snapshot's GUID and group.
    // Why:  item 13 measured a bookmark travelling into a clone with its tuple unchanged, which a
    //  comparison that read only snapshots would miss.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pool.bookmarks.push({ kind: 'bookmark', name: `${ORIGIN_OWN_NAME}-from-origin`,
    //   guid: ORIGIN_SNAPSHOT_GUID, createtxg: ORIGIN_CREATETXG });
    // ```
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
        "the origin-side object is refused before the arm is asked"
    );
}

/// What:
///  A scan that saw no holder hands nothing over and asks the arm nothing.
/// Why:
///  Every removal at two forces without a holder goes on as it always did,
///  so the seam must not turn a clear scan into a stop.
#[test]
fn a_clear_scan_at_two_forces_asks_the_arm_nothing_and_goes_on() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-arm-clear-scan",
        ScriptedHolders::always(a_clear_scan()),
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect("a clear scan at two forces removes the clone");
    assert_eq!(
        arm.times_asked(),
        0,
        "a scan that saw no holder asks the arm nothing"
    );
}
