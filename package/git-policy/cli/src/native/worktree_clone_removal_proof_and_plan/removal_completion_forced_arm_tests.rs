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
use crate::clone_holder_scan::holder_scan::{
    HolderScan,
    MAXIMUM_DETAIL_LINES,
    MAXIMUM_MOUNT_NAMESPACES,
    MAXIMUM_MOUNTS_PER_NAMESPACE,
};
use crate::clone_holder_scan::incomplete_reads::IncompleteRead;
use crate::clone_holder_scan::namespace_holder::NamespaceHolder;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderTheScanNamed,
    TheHoldersAForceEnds,
};
/// What:
///  The status every removal that did not finish answers with,
///  which the detach's line states and this command's answer carries.
/// Why:
///  The control that holds the line to the answer reads this name,
///  so a change of the value reaches both at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REFUSED_EXIT_CODE } from '.../subvolume_command';
/// ```
use crate::subvolume_command::REFUSED_EXIT_CODE;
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
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    the_refusal_text,
};
use crate::worktree_clone_forced_removal::the_refusals_before_the_clone_leaves_its_slot::the_refusal_before_the_unmount;
use crate::worktree_clone_forced_removal::the_requesters_unit::NoUnitNamesThisCommand;
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
};
use crate::worktree_clone_forced_removal::the_tasks_the_act_weighs::{
    AnEmptyNamespace,
    TheHoldersAReadWeighs,
    the_tasks_the_act_weighs,
};
use crate::worktree_clone_mount_protocol::clone_mount_intent::MountIntent;
use crate::worktree_clone_mount_protocol::clone_mount_receipt::ReceiptOutcome;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_removal_proof_and_plan::forced_act_traces::ForcedActTraces;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_fixtures::TheHoldersAForceAsksAboutOwned;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_fixtures::the_origin_full_name;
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
    ORIGIN_DATASET,
    ORIGIN_SNAPSHOT_GUID,
    OWN_SNAPSHOT,
    RemovalFixture,
    SANOID_SNAPSHOT,
    SLOT,
    an_object,
    the_stats,
};
use crate::worktree_clone_removal_proof_and_plan::removal_force::RemovalForce;
use crate::worktree_clone_removal_proof_and_plan::removal_inventory::LiveObject;
use crate::worktree_clone_removal_proof_and_plan::removal_report::{
    OriginCleanupDone,
    TheRemovalDone,
};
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
    /// A removal over one fixture and one scan,
    /// whose pool is the fixture's own healthy one.
    fn over(
        fixture_name: &str,
        holders: ScriptedHolders,
    ) -> AWholeRemovalForTheArm {
        return AWholeRemovalForTheArm::over_a_pool(
            fixture_name,
            holders,
            LivePool::healthy(ORIGIN_OWN_NAME),
        );
    }

    /// What:
    ///  The same removal over a pool a control states,
    ///  which is how a control whose subject is what a removal destroyed hands in a
    ///  clone that holds a bookmark or an origin snapshot another clone pins.
    /// Why:
    ///  Every seam of the removal is the same whatever the pool answers,
    ///  so one call keeps the arrangement here and lets the pool be the control's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const whole = AWholeRemovalForTheArm.overAPool(name, holders, pool);
    /// ```
    fn over_a_pool(
        fixture_name: &str,
        holders: ScriptedHolders,
        pool: LivePool,
    ) -> AWholeRemovalForTheArm {
        let fixture: RemovalFixture = a_fixture(fixture_name);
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

/// The one bookmark the report of a removal a control states names,
/// whose GUID matches no snapshot the clone holds.
/// Why:
///  Two forces pass a bookmark nothing explains,
///  and the report names every bookmark that went with the clone's head,
///  so this is the line a person loses when a finished removal's report is thrown away.
const A_BOOKMARK_NOTHING_EXPLAINS: &str = "from-a-gone-snapshot";
/// The GUID that bookmark carries.
const A_BOOKMARK_GUID: u64 = 42;
/// The transaction group that bookmark carries.
const A_BOOKMARK_CREATETXG: u64 = 19;
/// How many clones the pool says pin the origin snapshot,
/// which is what leaves the origin cleanup blocked:
/// one clone,
/// as the guest arm's third scene makes one.
const ONE_CLONE_PINS_THE_ORIGIN: u64 = 1;

/// What:
///  The pool of a removal whose report has both of the things a person acts on:
///  a bookmark that goes with the clone's head,
///  and an origin cleanup that stays blocked.
/// Why:
///  A healthy removal's report holds neither,
///  so a control that asserts a detached removal keeps its report states a clone that loses
///  something a person cannot restore.
///  Neither field changes another read:
///  two forces pass the bookmark,
///  and the pin is read by the origin cleanup alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = aPoolThatLostABookmarkAndPinnedItsOrigin();
/// ```
fn a_pool_that_lost_a_bookmark_and_pinned_its_origin() -> LivePool {
    // What: the fixture's healthy pool, owned here so this control can state two of its answers.
    // Why:  a `LivePool` is the value the removal reads, so a control that states it edits the value it hands on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pool = LivePool.healthy(ORIGIN_OWN_NAME);
    // ```
    let mut pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    // What: the clone's one bookmark, which no live snapshot and no plan line explains.
    // Why:  the report counts a bookmark only where the clone holds one, and the healthy pool holds none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pool.bookmarks.push(anObject('bookmark', name, guid, createtxg));
    // ```
    pool.bookmarks.borrow_mut().push(an_object(
        EntryKind::Bookmark,
        A_BOOKMARK_NOTHING_EXPLAINS,
        A_BOOKMARK_GUID,
        A_BOOKMARK_CREATETXG,
    ));
    // What: the origin snapshot's identity replies with one clone derived from it.
    // Why:  the origin cleanup blocks while a clone pins the snapshot, which is the state the report names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pool.identities = pool.identities.map((pair) => pair[0] === origin ? [origin, { ...pair[1], stats: { ...pair[1].stats, clones: 1 } }] : pair);
    // ```
    let origin_full_name: String = format!("{ORIGIN_DATASET}@{ORIGIN_OWN_NAME}");
    for (scripted, identity) in &mut pool.identities {
        if scripted.as_str() == origin_full_name.as_str() {
            identity.stats = the_stats(
                ORIGIN_SNAPSHOT_GUID,
                true,
                ORIGIN_CREATETXG,
                ONE_CLONE_PINS_THE_ORIGIN,
                "",
            );
        }
    }
    return pool;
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

/// What:
///  One holder of this control's own task,
///  standing in the clone it is about.
/// Why:
///  The act ends a process only where a read shows it holds the clone,
///  so the holder's working directory is a folder the control states as the
///  clone's mount point,
///  and the namespace the scan names is the one the kernel gives that task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = aHolderHoldingTheClone('name');   // { child, task, namespace, mount }
/// ```
struct AHolderHoldingTheClone {
    /// The child this control started and owns.
    child: Child,
    /// The task folder the scan names.
    task: PathBuf,
    /// The namespace the kernel gave that task.
    namespace: String,
    /// The folder the control states as the clone's mount point.
    mount: PathBuf,
}

/// One holder of this control's own task,
/// with its working directory in the clone the control states.
fn a_holder_holding_the_clone(name: &str) -> AHolderHoldingTheClone {
    use std::os::unix::process::CommandExt as _;
    let mount: PathBuf = crate::test_support::fixture(name).join("the-clone");
    std::fs::create_dir_all(mount.as_path()).expect("the clone's own folder");
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.current_dir(mount.as_path());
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
    let pid: i32 = child.id() as i32;
    let link: PathBuf = PathBuf::from("/proc")
        .join(pid.to_string())
        .join("ns")
        .join("mnt");
    let namespace: String = std::fs::read_link(link.as_path())
        .expect("the kernel names the task's mount namespace")
        .to_string_lossy()
        .into_owned();
    return AHolderHoldingTheClone {
        task: PathBuf::from("/proc")
            .join(pid.to_string())
            .join("task")
            .join(pid.to_string()),
        child,
        namespace,
        mount,
    };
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

/// What:
///  A scan that saw one holder holding the clone the control states.
/// Why:
///  The weighing reads the tasks of the namespace the scan names and asks
///  where each keeps the clone,
///  so a control that reaches the weighing states the namespace the kernel gave
///  its holder and the folder it stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = aScanOfTheHolderThatHoldsTheClone(held);
/// ```
fn a_scan_of_the_holder_that_holds_the_clone(held: &AHolderHoldingTheClone) -> HolderScan {
    let holder: NamespaceHolder = NamespaceHolder {
        namespace: held.namespace.clone(),
        task: held.task.clone(),
        mounts: vec![HeldMount {
            mount_id: 41,
            root: PathBuf::from("/"),
            mount_point: held.mount.clone(),
        }],
    };
    return a_scan(vec![holder], Vec::new());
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
///  Two forces hand a holder that is a task of the removal's own unit to the
///  child of the act's own session,
///  and the removal stops with the line that names that child.
/// Why:
///  The act runs once,
///  after the entry wrote the plan and before the first destroy,
///  and the released command reached neither the set nor that route:
///  this control shows the never-end set arriving on the removal's own path.
///  A control's child is always in the control's own control group,
///  so this is the shape every child of a control has,
///  and the ending itself is held where a real child is ended
///  (`the_holders_a_force_ends_tests.rs`).
#[test]
fn two_forces_hand_a_holder_of_the_removal_s_own_unit_to_the_child() {
    let held: AHolderHoldingTheClone = a_holder_holding_the_clone("forced-act-spares-a-holder");
    let before_the_unmount: HolderScan = a_scan_of_the_holder_that_holds_the_clone(&held);
    let before_the_act: HolderScan = a_scan_of_the_holder_that_holds_the_clone(&held);
    let mut child: Child = held.child;
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-spares-a-holder",
        ScriptedHolders::in_order(vec![before_the_unmount, before_the_act, a_clear_scan()]),
    );
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &TheForcedArmThisBuildHas)
        .expect_err("a holder of the removal's own unit takes the detach");
    let said: String = stop.message();
    // What: the words the sentence ends with,
    //       which name the status this command's answer carries.
    // Why:  a sentence naming another status told a script the worktree was gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const statusSays = `This command ends here with status ${REFUSED_EXIT_CODE}`;
    // ```
    let status_says: String = format!("This command ends here with status {REFUSED_EXIT_CODE}");
    for part in [
        "two forces were given",
        "child of its own session",
        status_says.as_str(),
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
    assert!(
        whole.device.sent.borrow().is_empty(),
        "the removal did not reach its snapshot requests in this command, which is the detach's whole point"
    );
    // What: the child this control's own removal forked, waited for by the number its line names.
    // Why:  the child ends the holder and makes the rest of the removal,
    //  and a control that left it running would end the test with a process of its own still working.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = theChildTheLineNames(said); expect(waitFor(number)).toBe(0);
    // ```
    let number: i32 = the_child_the_line_names(said.as_str());
    let status: i32 = wait_for_own_child(number);
    assert_eq!(status, 0, "the child ended as one that finished");
    assert!(
        child.try_wait().expect("the holder answers").is_some(),
        "the child ended the holder the command's own group spared"
    );
}

/// What:
///  Every kind of read one holder scan can answer as unfinished,
///  one of each,
///  in one value.
/// Why:
///  No kind of these stops a two-force removal that named a holder,
///  because the owner chose "No unfinished read stops it" on 2026-12-01
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "One answer of 2026-12-01: no unfinished read of the holder scan stops a two-force removal"),
///  and a control that plants one kind would leave the other eight untried:
///  the kinds the release refused on were four,
///  and which four depended on no record at all.
///  The tenth kind,
///  a refused-links bound whose line counts its own links,
///  is left out here on purpose:
///  the count a scan gives it is the number of links and not one finding,
///  and `the_report_counts_every_refused_link_and_not_the_lines_it_names`
///  (`removal_completion_tests.rs`) pins what that number is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = [
///   { kind: 'listing', procRoot: '/proc', reason },
///   { kind: 'namespace-link-unreadable', thread, reason },
///   { kind: 'task-ended', namespace, task, reason },
///   { kind: 'table-unreadable', namespace, task, reason },
///   { kind: 'no-live-member', namespace, tasksTried, reason },
///   { kind: 'no-task-at-the-namespace-root', namespace },
///   { kind: 'namespaces-past-the-bound', bound },
///   { kind: 'details-past-the-bound', bound },
///   { kind: 'mounts-past-the-bound', namespace, bound },
/// ];
/// ```
fn every_kind_of_unfinished_read() -> Vec<IncompleteRead> {
    // What: one value per kind, each naming the folder, namespace or task it is about.
    // Why:  the scan's own words are what a report quotes, so a control plants the words a real scan answers with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [
    //   { kind: 'listing', procRoot: '/proc', reason: 'Permission denied (os error 13)' },
    //   ...
    // ];
    // ```
    return vec![
        IncompleteRead::Listing {
            proc_root: PathBuf::from("/proc"),
            reason: String::from("Permission denied (os error 13)"),
        },
        IncompleteRead::NamespaceLinkUnreadable {
            thread: PathBuf::from("/proc/4242/task/4242"),
            reason: String::from("Permission denied (os error 13)"),
        },
        IncompleteRead::TaskEnded {
            namespace: String::from("mnt:[4026532001]"),
            task: PathBuf::from("/proc/4243/task/4243"),
            reason: String::from("No such file or directory (os error 2)"),
        },
        IncompleteRead::TableUnreadable {
            namespace: String::from("mnt:[4026532002]"),
            task: PathBuf::from("/proc/4244/task/4244"),
            reason: String::from("Permission denied (os error 13)"),
        },
        IncompleteRead::NoLiveMember {
            namespace: String::from("mnt:[4026532003]"),
            tasks_tried: 2,
            reason: String::from("No such file or directory (os error 2)"),
        },
        IncompleteRead::NoTaskAtTheNamespaceRoot {
            namespace: String::from("mnt:[4026532004]"),
        },
        IncompleteRead::NamespacesPastTheBound {
            bound: MAXIMUM_MOUNT_NAMESPACES,
        },
        IncompleteRead::DetailsPastTheBound {
            bound: MAXIMUM_DETAIL_LINES,
        },
        IncompleteRead::MountsPastTheBound {
            namespace: String::from("mnt:[4026532005]"),
            bound: MAXIMUM_MOUNTS_PER_NAMESPACE,
        },
    ];
}

/// What:
///  The namespace a control's scan names when it needs a holder namespace no
///  task of the machine is in.
/// Why:
///  Weighing one holder reads every task of that holder's namespace,
///  so a control that named this machine's own namespace would read whatever
///  else happens to run in it and would pass or fail by that;
///  a namespace no task is in is refused by the read itself,
///  before any task of this machine is read,
///  which is deterministic and is the refusal these controls assert.
///  The number is the one `a_scan_with_a_holder` states,
///  and a machine that held a namespace of that number would fail the control
///  at the assertion that names this namespace rather than pass it silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_NAMESPACE_NO_TASK_IS_IN = 'mnt:[4026532001]';
/// ```
const A_NAMESPACE_NO_TASK_IS_IN: &str = "mnt:[4026532001]";

/// What:
///  One scan that names a holder namespace no task of the machine is in,
///  carrying the reads the scan could not finish.
/// Why:
///  The scan is the removal's own reader of holders,
///  so one value states both facts the removal asks about,
///  and the weighing of this holder refuses before it reads any task of this
///  machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = { ...aScanOfAHolderNoTaskIsIn(), incomplete: reads };
/// ```
fn a_scan_of_a_holder_no_task_is_in(reads: Vec<IncompleteRead>) -> HolderScan {
    // What: the holder namespace and its one stated task, which no process table holds.
    // Why:  the row's task is the reader the scan keeps as evidence, and here it only has to be a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = { namespace: A_NAMESPACE_NO_TASK_IS_IN, task: '/proc/4242', mounts: [{ mountId: 41, mountPoint: '/srv/holder' }] };
    // ```
    let holder: NamespaceHolder = NamespaceHolder {
        namespace: String::from(A_NAMESPACE_NO_TASK_IS_IN),
        task: PathBuf::from("/proc/4242"),
        mounts: vec![HeldMount {
            mount_id: 41,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from("/srv/holder"),
        }],
    };
    return a_scan(vec![holder], reads);
}

/// What:
///  A scan that named a holder and could not finish one read of every kind
///  does not stop a two-force removal at the read before the unmount.
/// Why:
///  That is the owner's answer of 2026-12-01 at the first of the two places it
///  covers:
///  the read before the unmount refuses nothing for a read of the scan,
///  so the refusal a person reads there is the holder's own.
///  The holder is one no task of the machine is in,
///  so the removal's own weighing of it is refused before any task of this
///  machine is read,
///  and that refusal is what the removal stops at once the scan's reads stop
///  stopping it.
///  Red before the mend:
///  the stop was the scan's own refusal, whose sentence names the unfinished
///  read and says nothing was ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scans = inOrder([aHolderNoTaskIsIn(everyKindOfUnfinishedRead())]);
/// const stop = over(name, scans).completedWithUnmount(two, TheForcedArmThisBuildHas, unmount).expectErr();
/// expect(stop.message()).not.toContain('could not read every namespace it meant to');
/// expect(stop.message()).toContain(A_NAMESPACE_NO_TASK_IS_IN);
/// expect(unmount.asked.get()).toBe(0);
/// ```
#[test]
fn an_unfinished_read_before_the_unmount_does_not_stop_a_two_force_removal() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-unfinished-read-before-the-unmount",
        ScriptedHolders::in_order(vec![a_scan_of_a_holder_no_task_is_in(
            every_kind_of_unfinished_read(),
        )]),
    );
    // What: an unmount the removal counts, which this refusal must never reach.
    // Why:  the two places the answer covers are told apart by whether the unmount was asked,
    //  so the count is what says this stop is the first of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unmount = { cloneGuid: whole.fixture.recorded().cloneGuid, asked: new Cell(0) };
    // ```
    let unmount: ACountedUnmount = ACountedUnmount {
        clone_guid: whole.fixture.recorded().clone_guid,
        asked: Cell::new(0),
    };
    let stop: RemovalStop = whole
        .completed_with_unmount(
            RemovalForce::of_count(2),
            &TheForcedArmThisBuildHas,
            &unmount,
        )
        .expect_err("the holder's own read refuses the removal");
    let said: String = stop.message();
    assert!(
        !said.contains("could not read every namespace it meant to"),
        "no read of the scan refuses the removal: {said}"
    );
    assert!(
        said.contains(A_NAMESPACE_NO_TASK_IS_IN),
        "the refusal is the holder namespace's own: {said}"
    );
    assert_eq!(
        unmount.asked.get(),
        0,
        "the removal refused before it asked for the unmount"
    );
}

/// What:
///  The same at the second place the answer covers:
///  a scan the removal made after the plan that could not finish one read of
///  every kind does not stop the act.
/// Why:
///  The first scan of this control names no holder,
///  so the read before the unmount refuses nothing whatever it could not read,
///  the removal asks for the unmount and writes the plan,
///  and the act's own read is the one this control is about.
///  Red before the mend:
///  the act refused with its own sentence about the scan's unfinished read,
///  before the weighing,
///  and the stop said nothing else was changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = everyKindOfUnfinishedRead();
/// const scans = inOrder([aScan([]), aHolderNoTaskIsIn(reads)]);
/// const stop = over(name, scans).completedWithUnmount(two, TheForcedArmThisBuildHas, unmount).expectErr();
/// expect(stop.message()).not.toContain('could not read every namespace it meant to');
/// expect(stop.message()).toContain(A_NAMESPACE_NO_TASK_IS_IN);
/// expect(unmount.asked.get()).toBe(1);
/// ```
#[test]
fn an_unfinished_read_after_the_plan_does_not_stop_the_act() {
    let reads: Vec<IncompleteRead> = every_kind_of_unfinished_read();
    // What: the scan before the unmount, which names no holder and still could not finish every read.
    // Why:  a scan that named no holder refused nothing on that tree either, so the act's own read is what this
    //  control isolates, and the same unfinished reads stand in both scans.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beforeTheUnmount = aScan([], reads);
    // ```
    let before_the_unmount: HolderScan = a_scan(Vec::new(), reads.clone());
    let before_the_act: HolderScan = a_scan_of_a_holder_no_task_is_in(reads);
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-unfinished-read-after-the-plan",
        ScriptedHolders::in_order(vec![before_the_unmount, before_the_act]),
    );
    // What: an unmount the removal counts, which this refusal comes after.
    // Why:  the act is asked only once the clone has left its slot and the plan stands, so a count of one says the
    //  stop is the second place and not the first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unmount = { cloneGuid: whole.fixture.recorded().cloneGuid, asked: new Cell(0) };
    // ```
    let unmount: ACountedUnmount = ACountedUnmount {
        clone_guid: whole.fixture.recorded().clone_guid,
        asked: Cell::new(0),
    };
    let stop: RemovalStop = whole
        .completed_with_unmount(
            RemovalForce::of_count(2),
            &TheForcedArmThisBuildHas,
            &unmount,
        )
        .expect_err("the holder's own read refuses the act");
    let said: String = stop.message();
    assert!(
        !said.contains("could not read every namespace it meant to"),
        "no read of the scan refuses the act: {said}"
    );
    assert!(
        said.contains(A_NAMESPACE_NO_TASK_IS_IN),
        "the refusal is the holder namespace's own: {said}"
    );
    assert_eq!(
        unmount.asked.get(),
        1,
        "the act refused after the entry asked for the unmount"
    );
}

/// What:
///  A removal that goes on past every kind of unfinished read
///  prints how many reads of its fresh scans could not be completed,
///  and that number is the count of the reads the scan counted,
///  not the count of the lines a result lists.
/// Why:
///  The owner's answer keeps the report's line and gives it the whole of what
///  the refusal used to stop,
///  so a person who reads that the clone is gone also reads what the scans could
///  not prove;
///  the scan named a holder in this control,
///  which is the case the answer covers and the case the old refusal was reached on.
///  This control was green before the mend too:
///  the count was printed then,
///  and the answer keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reads = everyKindOfUnfinishedRead();
/// const scans = inOrder([withReads(held, reads), withReads(held, reads), clearWithReads(reads)]);
/// const done = over(name, scans).completedWith(two, ScriptedForcedArm.endingNothing());
/// expect(done.holderReadsUnfinished).toBe(reads.length);
/// expect(done.text()).toContain(`${reads.length} namespace read(s) of the fresh scans could not be completed`);
/// ```
#[test]
fn a_removal_that_goes_on_prints_how_many_reads_of_its_scans_were_unfinished() {
    let (_holder, task): (Child, PathBuf) = a_holder_of_this_control();
    let reads: Vec<IncompleteRead> = every_kind_of_unfinished_read();
    let before_the_unmount: HolderScan = a_scan_of_one_holder(task.clone());
    let before_the_act: HolderScan = a_scan_of_one_holder(task);
    let before_the_destroy: HolderScan = a_scan(Vec::new(), reads.clone());
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-unfinished-reads-in-the-report",
        ScriptedHolders::in_order(vec![before_the_unmount, before_the_act, before_the_destroy]),
    );
    // What: an arm that answers every holder with no ending,
    //       so the removal reaches its destroys and the report a finished removal prints.
    // Why:  this control is about the report's line,
    //  and a production arm would fork the act and leave this process with a child's ending instead of a report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arm = ScriptedForcedArm.endingNothing();
    // ```
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let done: TheRemovalDone = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect("no kind of unfinished read stops a two-force removal");
    assert_eq!(
        done.holder_reads_unfinished,
        reads.len(),
        "the report counts every read the scan counted once"
    );
    assert!(
        done.text().contains(
            format!(
                "{} namespace read(s) of the fresh scans could not be completed",
                reads.len()
            )
            .as_str()
        ),
        "the report's line names the count of unfinished reads: {}",
        done.text()
    );
}

/// What:
///  A removal that went on in a child of its own session files the report of what it destroyed,
///  which the report of a removal that finishes in the command prints and a detached one had no
///  terminal left to print in.
/// Why:
///  The report is the only trace of a destruction that outlives the removal beyond its records
///  (`removal_report.rs`),
///  and a removed slot showed the child's ending lines and nothing of the bookmark that went with
///  the clone's head or the origin cleanup the removal left blocked
///  (finding M1 of the second-pass read of 0.6.1-alpha.59).
///  Both of those are lines only the report holds,
///  so the two facts a person cannot restore are what this control asserts the child keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whole = overAPool(name, scans, aPoolThatLostABookmarkAndPinnedItsOrigin());
/// const stop = whole.completedWith(twoForces, TheForcedArmThisBuildHas);
/// const status = waitFor(theChildTheLineNames(stop.said));
/// const filed = readTheLinesFile(whole.fixture, cloneGuid);
/// expect(filed).toContain(aBookmark); expect(filed).toContain('the origin cleanup of the snapshot');
/// ```
#[test]
fn a_detached_removal_files_the_report_of_what_it_destroyed_beside_its_endings() {
    let held: AHolderHoldingTheClone =
        a_holder_holding_the_clone("forced-act-report-of-a-detached-removal");
    let before_the_unmount: HolderScan = a_scan_of_the_holder_that_holds_the_clone(&held);
    let before_the_act: HolderScan = a_scan_of_the_holder_that_holds_the_clone(&held);
    let mut child: Child = held.child;
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over_a_pool(
        "forced-act-report-of-a-detached-removal",
        ScriptedHolders::in_order(vec![before_the_unmount, before_the_act, a_clear_scan()]),
        a_pool_that_lost_a_bookmark_and_pinned_its_origin(),
    );
    // What: the clone's GUID, read before the removal runs, because the child removes the binding it is read from.
    // Why:  the child's removals take the binding and both inventories with them, so a read afterwards finds nothing,
    //  and the GUID is what names the lines file the child files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cloneGuid = whole.fixture.recorded().cloneGuid;
    // ```
    let clone_guid: DatasetGuid = whole.fixture.recorded().clone_guid;
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &TheForcedArmThisBuildHas)
        .expect_err("a holder of the removal's own unit takes the detach");
    // What: the line the command printed, which is the stop's own sentence.
    // Why:  this control is about what the child filed, and a stop of another kind would leave it asserting
    //  on a removal that never detached, so the stop is named before the number is read out of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = match (stop) { case 'the-act-went-to-a-child-of-its-own-session': return stop.said; default: throw new Error(stop.kind); };
    // ```
    let said: String = match &stop {
        RemovalStop::TheActWentToAChildOfItsOwnSession {
            said,
        } => said.clone(),
        other => {
            panic!("the act goes to a child for a holder of the removal's own unit, not {other:?}")
        }
    };
    // What: the child's own number, read from the line that names it.
    // Why:  the removal went on in that child, so what it destroyed is filed by that child and not by this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = theChildTheLineNames(said);
    // ```
    let number: i32 = the_child_the_line_names(said.as_str());
    let status: i32 = wait_for_own_child(number);
    assert_eq!(status, 0, "the child ended as one that finished");
    assert!(
        child.try_wait().expect("the holder answers").is_some(),
        "the child ended the holder the command's own group spared"
    );
    // What: the lines the child filed under this clone's GUID.
    // Why:  it is the one place a person reads what a detached removal ended and destroyed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filed = readFileSync(ForcedActTraces.home(fixture.common()).linesPath(guid), 'utf8');
    // ```
    let filed_where: PathBuf = ForcedActTraces::home(whole.fixture.common()).lines_path(clone_guid);
    let filed: String =
        std::fs::read_to_string(filed_where.as_path()).expect("the child filed its lines");
    // What: the four facts only the report holds: the slot's clone is destroyed, which snapshots went,
    //       the bookmark that went with the clone's head, and the origin cleanup left blocked.
    // Why:  a file of the act's own ending lines held none of them, which is the loss this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const needle of reportNeedles()) expect(filed).toContain(needle);
    // ```
    let bookmark: String = format!("{CLONE}#{A_BOOKMARK_NOTHING_EXPLAINS}");
    let reported: Vec<String> = vec![
        String::from("is destroyed, with"),
        String::from(OWN_SNAPSHOT),
        String::from(SANOID_SNAPSHOT),
        bookmark.clone(),
        String::from("the origin cleanup of the snapshot"),
        the_origin_full_name(),
    ];
    for expected in &reported {
        assert!(
            filed.contains(expected.as_str()),
            "the child's lines file holds {expected:?}, which only the removal's report says: {filed}"
        );
    }
    // What: the act's own ending sentence, which the same file held before the report's lines joined it.
    // Why:  a mend that filed the report over the endings would lose the record of the process the child ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filed).toContain('ended process');
    // ```
    assert!(
        filed.contains("ended process"),
        "the lines file still holds the act's own ending line, which the report's lines join: {filed}"
    );
}

/// What:
///  A removal that finished in the command prints the same report of the same destruction,
///  with the bookmark and the blocked origin cleanup the detached one filed.
/// Why:
///  The report is one value whatever process makes the removal's last steps,
///  so the two arms are only told apart by where the lines go:
///  the terminal here,
///  the child's lines file there.
///  A change that moved the report's lines out of the value a command prints would leave the detached
///  removal's report filed and the command's own gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = whole.completedWith(twoForces, TheForcedArmThisBuildHas);
/// expect(done.bookmarks).toEqual([bookmark]); expect(done.origin.kind).toBe('blocked');
/// expect(done.text()).toContain(bookmark);
/// ```
#[test]
fn a_removal_that_finished_in_the_command_prints_the_same_report() {
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over_a_pool(
        "forced-act-report-in-the-command",
        ScriptedHolders::always(a_clear_scan()),
        a_pool_that_lost_a_bookmark_and_pinned_its_origin(),
    );
    let done: TheRemovalDone = whole
        .completed_with(RemovalForce::of_count(2), &TheForcedArmThisBuildHas)
        .expect("nothing holds the clone, so the removal finishes in this command");
    // What: the bookmark the head took, named the way the report names it.
    // Why:  the report counts it and the removal's own value holds it, so the two cannot disagree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bookmark = `${CLONE}#${A_BOOKMARK_NOTHING_EXPLAINS}`;
    // ```
    let bookmark: String = format!("{CLONE}#{A_BOOKMARK_NOTHING_EXPLAINS}");
    assert_eq!(
        done.bookmarks,
        vec![bookmark.clone()],
        "the finished removal's value names the bookmark that went with the clone's head"
    );
    assert!(
        matches!(&done.origin, OriginCleanupDone::Blocked { .. }),
        "the origin cleanup the clone's pin left is the state the report names: {:?}",
        done.origin
    );
    // What: the report a command prints for this removal, which is the value's own text.
    // Why:  a person at the terminal reads this and not the value, so the words are what is asserted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = done.text();
    // ```
    let printed: String = done.text();
    // What: the two facts a person acts on: the bookmark that cannot be restored, and the cleanup left blocked.
    // Why:  the same two the detached removal's lines file holds, so one report serves both arms.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const needle of [bookmark, 'the origin cleanup of the snapshot', theOriginFullName()]) expect(printed).toContain(needle);
    // ```
    let reported: Vec<String> = vec![
        bookmark.clone(),
        String::from("the origin cleanup of the snapshot"),
        the_origin_full_name(),
    ];
    for expected in &reported {
        assert!(
            printed.contains(expected.as_str()),
            "the report a command prints holds {expected:?}: {printed}"
        );
    }
    assert!(
        !whole.device.sent.borrow().is_empty(),
        "the removal really destroyed the clone in this command, which is what its report is about"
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
    let held: AHolderHoldingTheClone = a_holder_holding_the_clone("forced-act-holder-again");
    let whole: AWholeRemovalForTheArm = AWholeRemovalForTheArm::over(
        "forced-act-holder-again",
        ScriptedHolders::always(a_scan_of_one_holder(held.task.clone())),
    );
    // What: an arm that answers every holder with no ending, so the act does not stop the removal itself.
    // Why:  this control's subject is the fresh scan before the destroy, and a production arm refuses here for the
    //  reason the control above holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arm = ScriptedForcedArm.endingNothing();
    // ```
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let stop: RemovalStop = whole
        .completed_with(RemovalForce::of_count(2), &arm)
        .expect_err("a scan that names a holder stops the destroy");
    assert!(
        stop.message().contains("held again"),
        "the later scan's own refusal is the stop: {}",
        stop.message()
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
///  out of its slot,
///  and the count is the whole evidence for that.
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
///  The sentence is the read's own,
///  built from a planted blind record because no process of this account gives
///  the kernel cause to refuse one:
///  the stand-in is the reader,
///  and its answer is the shape
///  `read_process_record` builds for `EACCES`.
///  The namespace is stated rather than read,
///  because this control is about one task of one namespace and no mount of a
///  fixture can be made a holder's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theTasksTheActWeighs({ recordsRoot: '/proc', holders: [row] }, blindRead, oneTask, 'is-no-refusal-yet').throws().said;
/// ```
#[test]
fn an_unreadable_holders_record_refuses_before_the_unmount() {
    let task: PathBuf = PathBuf::from("/proc/4242");
    let holders: Vec<AHolderTheScanNamed> = vec![AHolderTheScanNamed {
        at: String::from("namespace mnt:[4026532001] holds it at /srv/holder"),
        namespace: String::from("mnt:[4026532001]"),
        mounts: Vec::new(),
        task: task.clone(),
    }];
    let blind = |_pid: i32| {
        return ReadOutcome::Blind {
            errno: libc::EACCES,
            word: RefusalWord::HolderBlind,
        };
    };
    let said: String = the_refusal_before_the_unmount(
        SLOT,
        the_tasks_the_act_weighs(
            &TheHoldersAReadWeighs {
                records_root: Path::new("/proc"),
                holders: holders.as_slice(),
            },
            &blind,
            &AStatedHolderNamespace {
                task,
            },
            AnEmptyNamespace::IsNoRefusalYet,
        )
        .expect_err("a record the kernel refuses refuses the removal"),
    )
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
///  what it proves is the order,
///  and the sentence it hands over is the stage's,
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

/// What:
///  One holder namespace of one task,
///  stated by a control rather than read from `/proc`.
/// Why:
///  The read this control plants refuses the task's own record,
///  so the task's namespace,
///  holdings and control group are never asked,
///  and a value that answers them would describe a worktree this control does not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneTask = { theProcessesOf: () => ['/proc/4242'], isLocked: () => false };
/// ```
struct AStatedHolderNamespace {
    /// The one task the namespace holds.
    task: PathBuf,
}

impl AHolderNamespacesTasks for AStatedHolderNamespace {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Ok(vec![self.task.clone()]);
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[PathBuf],
    ) -> TaskHolds {
        return TaskHolds::Holds(HowItHolds::WorkingDirectory);
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Ok(String::from("mnt:[4026532001]"));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Ok(String::from(
            "0::/user.slice/user-1000.slice/session-1.scope",
        ));
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

/// What:
///  Wait for one child of this process to end,
///  by its number,
///  bounded by the
///  control's own deadline,
///  and answer the status it exited with.
/// Why:
///  A control asserts on what its own child did before it ends it,
///  so the wait comes first,
///  and nothing else may be signalled:
///  the number is this process's own fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitFor = (number) => { const deadline = Date.now() + 30_000; while (Date.now() < deadline) { const status = waitpid(number, WNOHANG); if (status) return status; sleep(5); } throw new Error('outlasted'); };
/// ```
/// What:
///  The number of the child a detach's line names,
///  read from the line a person reads rather than from a second record of the fork.
/// Why:
///  A control that waits for the child must name the number the command printed,
///  and a number taken from anywhere else could name another process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const number = Number(said.split('child of its own session (process ')[1].split(',')[0]);
/// ```
fn the_child_the_line_names(said: &str) -> i32 {
    // What: the digits between the line's own words and its first comma, as a number.
    // Why:  that is where the line puts the child's number, so nothing here decides it twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = Number(said.split('(process ')[1].split(',')[0].trim());
    // ```
    let number: i32 = said
        .split("child of its own session (process ")
        .nth(1)
        .and_then(|rest| return rest.split(',').next())
        .and_then(|digits| return digits.trim().parse::<i32>().ok())
        .expect("the line names the child by its number");
    return number;
}

fn wait_for_own_child(number: i32) -> i32 {
    let deadline: std::time::Instant =
        std::time::Instant::now() + std::time::Duration::from_secs(30);
    while std::time::Instant::now() < deadline {
        let mut status: libc::c_int = 0;
        // SAFETY: `waitpid` is given this process's own child's number and a pointer to one integer.
        let waited: libc::pid_t = unsafe { libc::waitpid(number, &mut status, libc::WNOHANG) };
        if waited == number {
            return libc::WEXITSTATUS(status);
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("the control's own child {number} outlasted the control's deadline");
}
