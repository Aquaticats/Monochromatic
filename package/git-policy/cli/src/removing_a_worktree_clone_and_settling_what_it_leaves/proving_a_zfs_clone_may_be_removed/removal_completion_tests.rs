//! What:
//!  The whole-removal controls:
//!  the healthy removal,
//!  the origin record's moment,
//!  the holder refusals,
//!  a refused settle,
//!  a resumed removal that adopts its kept plan,
//!  and the head-gone path.
//! Why:
//!  The step's guarantee is the order of its writes and refusals,
//!  so each control asserts the state a person and the next attempt read:
//!  the plan's own file,
//!  the origin record's file,
//!  the requests the seams received,
//!  and whether the removal's records are still there
//!  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The removal's one order of writes and removals").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const done = complete(theCompletion({ fixture, pool, check, probe, device, head, holders, settle }));
//! expect(device.sent).toHaveLength(1);
//! ```

//region The one fixture every control starts from

use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::MAXIMUM_REFUSED_LINKS_LISTED;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    claim_prefix,
    home_folder,
    origin_inventory_name,
    plans_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_fixtures::an_owed_record;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::{
    an_existing_cleanup_record,
    origin_cleanups_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_names_and_states::the_names_not_destroyed;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::{
    DestructionPlan,
    PlanAttempt,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion::complete_the_removal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ADoneUnmount,
    AStagingFolderAControlAnswers,
    ClearingDevice,
    EpochProbe,
    LivePool,
    MarkedAfterTheBatch,
    NOW,
    ORIGIN_OWN_NAME,
    ScriptedClock,
    ScriptedHead,
    ScriptedHolders,
    ScriptedSettle,
    TheCompletion,
    a_clear_scan,
    a_fixture,
    a_marked_checks_pool,
    a_record_stands,
    a_scan_with_a_holder,
    a_scan_with_an_incomplete_read,
    a_scan_with_more_refused_links_than_a_result_names,
    an_intent_property,
    complete,
    complete_with_the_compare_clone_cleanup,
    the_budget,
    the_checks_pool,
    the_checks_pool_of,
    the_origin_full_name,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::CompareCloneCleanup;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    ORIGIN_SNAPSHOT_GUID,
    OWN_CREATETXG,
    OWN_GUID,
    OWN_SNAPSHOT,
    RemovalFixture,
    SANOID_CREATETXG,
    SANOID_GUID,
    SANOID_SNAPSHOT,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::TheLiveSettle;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::{
    Answer,
    Pool,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::origin_mark::MARK_OFF;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::cell::{
    Cell,
    RefCell,
};
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

//endregion

/// One comparison-clone cleanup that refuses with the reason it carries.
struct ACompareCleanupThatRefuses {
    /// The reason the cleanup answers.
    reason: &'static str,
}

impl CompareCloneCleanup for ACompareCleanupThatRefuses {
    fn clean_up(
        &self,
        _common_dir: &Path,
        _slot: &str,
    ) -> Result<(), String> {
        return Err(String::from(self.reason));
    }
}

/// The bytes a person's `git worktree lock --reason 'ZFS test underlay'` leaves,
/// which is the reason measurement item 6's guest gave and the newline Git's `write_file`
/// completes it with (`doc/planning/cli-git-zfs-add-time-git-lock-design.md`,
/// "Where the lock lives,
/// and what Git reads it for").
const PERSON_LOCK_WORDS: &[u8] = b"ZFS test underlay\n";

#[test]
fn a_healthy_removal_destroys_the_snapshots_the_head_and_the_origin_and_frees_the_slot() {
    let fixture: RemovalFixture = a_fixture("completion-healthy");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let done = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("a healthy removal finishes");
    assert_eq!(
        device.sent.borrow().len(),
        2,
        "one request for the clone's snapshots and one for the origin snapshot"
    );
    assert_eq!(
        head.sent.borrow().clone(),
        vec![String::from(CLONE)],
        "the head is destroyed once, by name"
    );
    assert_eq!(
        head.words.borrow().clone(),
        vec![String::from("head=requested")],
        "the plan said `requested` before the request"
    );
    assert_eq!(done.head, HeadWord::Gone);
    // What: test the same completion predicate a mount receipt uses.
    // Why: Git can report a destroyed head while a registration, lock or removal plan still survives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(canRetire({ ...done, removedUnderlay: false })).toBe(false)
    // ```
    use super::retired_clone_mount::fully_settled;
    assert!(fully_settled(&done), "{done:?}");
    let mut incomplete = done.clone();
    incomplete.records.plan_removed = false;
    assert!(!fully_settled(&incomplete));
    incomplete = done.clone();
    incomplete.settle.removed_the_registration = false;
    assert!(!fully_settled(&incomplete));
    incomplete = done.clone();
    incomplete.settle.removed_the_underlay = false;
    assert!(!fully_settled(&incomplete));
    incomplete = done.clone();
    incomplete.settle.released_the_lock = false;
    assert!(!fully_settled(&incomplete));
    incomplete = done.clone();
    incomplete.head = HeadWord::Requested;
    assert!(!fully_settled(&incomplete));
    assert_eq!(
        done.destroyed.len(),
        2,
        "both of the clone's own snapshots are proved gone"
    );
    assert!(done.remaining.is_empty());
    match &done.origin {
        OriginCleanupDone::Finished {
            snapshot,
            ..
        } => assert_eq!(
            snapshot.as_deref(),
            Some(the_origin_full_name().as_str()),
            "the origin snapshot is the one the record named"
        ),
        other => panic!("the origin cleanup finishes, not {other:?}"),
    }
    assert!(
        done.settle.removed_the_registration && done.records.plan_removed,
        "the settle and the records finished"
    );
    assert!(
        !a_record_stands(&fixture, binding_name("fix-flaky-test").as_str()),
        "the binding and its inventories are gone"
    );
    assert!(!a_record_stands(
        &fixture,
        origin_inventory_name("fix-flaky-test").as_str()
    ));
    assert!(
        std::fs::symlink_metadata(plans_folder(fixture.common()).as_path()).is_err(),
        "the plan and its folder are gone"
    );
    assert!(
        an_existing_cleanup_record(fixture.common(), ORIGIN_OWN_NAME)
            .expect("the folder answers")
            .is_none(),
        "the cleanup record is gone"
    );
    let text: String = done.text();
    assert!(text.contains("is destroyed"), "{text}");
    assert!(
        text.contains("The worktree name can be used again for a ZFS clone")
            && text.contains("use ordinary Git")
            && text.contains("a new name for a ZFS clone"),
        "{text}"
    );
}

#[test]
fn the_origin_record_is_published_before_the_first_snapshot_request() {
    let fixture: RemovalFixture = a_fixture("completion-origin-first");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let seen: Rc<RefCell<Vec<bool>>> = Rc::new(RefCell::new(Vec::new()));
    let watcher: WatchingDevice<'_> = WatchingDevice {
        inner: &device,
        folder: origin_cleanups_folder(fixture.common()),
        seen: Rc::clone(&seen),
    };
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let _ = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &watcher,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("the removal finishes");
    let answers: Vec<bool> = seen.borrow().clone();
    assert!(!answers.is_empty(), "the watch saw the requests");
    assert!(
        answers[0],
        "the origin cleanup record stood before the first request"
    );
}

/// Even a successful unmount receipt cannot clear the clone without the service's matching scan.
/// The caller sees no holder here,
/// as in the guest with another account's private mount.
#[test]
fn a_missing_root_scan_stops_the_first_delete_despite_a_clear_caller_scan() {
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
    use std::os::unix::fs::MetadataExt;

    let fixture: RemovalFixture = a_fixture("missing-root-scan");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let reports = fixture.common().join("service-results");
    std::fs::create_dir(&reports).expect("a directory with no service result");
    let owner = std::fs::metadata(&reports)
        .expect("the fixture account")
        .uid();
    let mut holders = ScriptedHolders::always(a_clear_scan());
    holders.unmount_report = Some(ScanFile::at(reports, owner));
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("no service report authorises the first delete");
    assert!(device.sent.borrow().is_empty(), "no snapshot delete");
    assert!(head.sent.borrow().is_empty(), "no head delete");
    let words = stop.message();
    // What: the stop says the root scan file is absent, not that no holder exists.
    // Why:  a missing file is a missing answer, and a person must look at the file rather than trust a clear answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(words).toContain('is absent');
    // ```
    assert!(words.contains("is absent"), "{words}");
    assert!(!words.contains("no holder"), "{words}");
    assert!(
        words.contains(fixture.recorded().clone_dataset.as_str()),
        "{words}"
    );
    let plan =
        read_the_plan(fixture.common(), fixture.recorded().clone_guid).expect("the plan remains");
    assert!(
        plan.named_snapshots().iter().all(|snapshot| return plan
            .current_state(snapshot.name.as_str())
            .is_some_and(|held| return held.outcome == SnapshotOutcome::Intact)),
        "the retained plan records no change to the snapshots"
    );
}

#[test]
fn a_mount_only_holder_owes_the_destruction_and_sends_no_request() {
    let fixture: RemovalFixture = a_fixture("completion-mount-only-holder");
    let clone_guid = fixture.recorded().clone_guid;
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead =
        ScriptedHead::succeeding(fixture.plan_folder(), clone_guid, Rc::clone(&hidden));
    let mut holders: ScriptedHolders = ScriptedHolders::always(a_scan_with_a_holder());
    holders.mount_only = true;
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let done = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("a mount-only holder leaves an owed destruction");
    assert_eq!(done.head, HeadWord::Owed, "the plan's head says owed");
    assert!(
        device.sent.borrow().is_empty(),
        "no snapshot of the clone is destroyed before the clone can go"
    );
    assert!(
        head.sent.borrow().is_empty(),
        "no head destroy is sent while the clone is owed"
    );
    let plan: DestructionPlan =
        read_the_plan(fixture.common(), clone_guid).expect("the plan stands");
    assert_eq!(plan.head, HeadWord::Owed, "the durable plan says owed");
    assert!(
        !locate(&fixture, binding_name("fix-flaky-test").as_str()),
        "the binding record leaves at once"
    );
    let text: String = done.text();
    let waiting: &str = text
        .lines()
        .find(|line| return line.contains("space") && line.contains("freed later"))
        .expect("one line says the space is freed later");
    assert!(waiting.contains("waits for"), "{waiting}");
    assert!(waiting.contains("mnt:[4026532001]"), "{waiting}");
}

#[test]
fn a_mount_only_holder_stops_before_the_folder_and_git_entry_go_when_the_owed_property_refuses() {
    let fixture: RemovalFixture = a_fixture("completion-mount-only-owed-property");
    let clone_guid = fixture.recorded().clone_guid;
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let mut head: ScriptedHead =
        ScriptedHead::succeeding(fixture.plan_folder(), clone_guid, Rc::clone(&hidden));
    head.refuses_the_owed_mark = true;
    let mut holders: ScriptedHolders = ScriptedHolders::always(a_scan_with_a_holder());
    holders.mount_only = true;
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("an unwritten owed property stops before the folder and Git entry go");
    let text: String = stop.message();
    assert!(text.contains("owed"), "{text}");
    assert_eq!(settle.calls.get(), 0, "the settle is not asked");
    assert!(
        locate(&fixture, binding_name("fix-flaky-test").as_str()),
        "the binding record still stands"
    );
}

#[test]
fn a_holder_seen_before_the_first_request_stops_the_removal_and_sends_nothing() {
    let fixture: RemovalFixture = a_fixture("completion-holder-first");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_scan_with_a_holder());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("a holder blocks destruction");
    match &stop {
        RemovalStop::HoldersSeeTheClone {
            holders: named,
            ..
        } => assert_eq!(named.len(), 1, "the scan named the one holder"),
        other => panic!("the holder refusal is the one that stops, not {other:?}"),
    }
    assert!(
        device.sent.borrow().is_empty(),
        "no snapshot request follows a holder"
    );
    assert!(
        head.sent.borrow().is_empty(),
        "no head request follows a holder"
    );
    let plan: DestructionPlan =
        read_the_plan(fixture.common(), fixture.recorded().clone_guid).expect("the plan stands");
    assert!(
        plan.named_snapshots().iter().all(|snapshot| return plan
            .current_state(snapshot.name.as_str())
            .map(|held| return held.outcome == SnapshotOutcome::Intact)
            .unwrap_or(false)),
        "every name is settled as `intact` by the run's own fresh read, and no line claims a request"
    );
    assert!(
        locate(&fixture, binding_name("fix-flaky-test").as_str()),
        "the binding stands"
    );
}

/// What:
///  A mark set on the origin between the batch's request and the head destroy refuses the
///  head and sends no request of its own.
/// Why:
///  `SPEC.md` promises the deferred-origin check again before the head,
///  after a fresh enumeration of the clone,
///  and the mark is the one field only that second check reads:
///  the batch's check met an unmarked origin and went ahead,
///  so a removal that kept that answer and destroyed the head would reap a snapshot a mark had just been set on.
///  The control that marks the origin before the head in `removal_destruction_tests` drives the destruction step,
///  not this one,
///  so this is the only control that holds the second check's place in the whole removal.
#[test]
fn a_mark_set_after_the_batch_refuses_before_the_head() {
    let fixture: RemovalFixture = a_fixture("completion-mark-before-the-head");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let unmarked: Pool = the_checks_pool();
    let marked: Pool = a_marked_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: the_checks_pool(),
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    // The batch's chunk is checked unmarked, and the head's check meets the mark.
    let check: MarkedAfterTheBatch<'_> = MarkedAfterTheBatch {
        before: &unmarked,
        after: &marked,
        device: &device,
    };
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &check,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("a mark set after the batch stops the head destroy");
    match &stop {
        RemovalStop::OriginCheckRefused {
            refusal,
            ..
        } => {
            assert_eq!(
                refusal.cause_name(),
                "origin-marked-for-deferred-destroy",
                "the refusal is the marked origin's own cause"
            );
        }
        other => panic!("a marked origin refuses as the check's cause, not {other:?}"),
    }
    assert_eq!(
        device.sent.borrow().len(),
        1,
        "the batch's one request was sent and no other"
    );
    assert!(
        head.sent.borrow().is_empty(),
        "the head request is not sent"
    );
    let plan: DestructionPlan =
        read_the_plan(fixture.common(), fixture.recorded().clone_guid).expect("the plan stands");
    assert_eq!(plan.head, HeadWord::Present, "no head request was recorded");
    assert!(
        the_names_not_destroyed(&plan).is_empty(),
        "the batch's names are destroyed"
    );
    assert!(
        locate(&fixture, binding_name("fix-flaky-test").as_str()),
        "the binding stands"
    );
}

/// What:
///  A holder that appears after the last scan stops the head destroy through the pool's own `EBUSY` answer,
///  and the busy search names it.
/// Why:
///  `ZFS_IOC_DESTROY` itself refuses a busy dataset,
///  so the head needs no full scan before it:
///  the kernel says busy and the one search names the keeper to the person.
///  The removal reads a fresh holder scan after the unmount and again before the first snapshot chunk.
#[test]
fn a_holder_that_appears_after_the_last_scan_is_caught_by_the_destroy_and_named() {
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::who_keeps_a_refused_destroy_busy::{
        AKeeper,
        AWayOfKeeping,
        WhoKeepsItBusy,
    };
    let fixture: RemovalFixture = a_fixture("completion-holder-head");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::refusing(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let mut holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    holders.keeping = WhoKeepsItBusy {
        keepers: vec![AKeeper {
            pid: 4242,
            words: String::from("process 4242 (keeper)"),
            ways: vec![AWayOfKeeping::ALayer {
                option: String::from("lowerdir"),
                folder: PathBuf::from("/w/build"),
                at: PathBuf::from("/var/tmp/merge"),
            }],
            namespace: Some(String::from("mnt:[4026532001]")),
            in_our_mount_namespace: false,
            in_another_user_namespace: true,
            others_in_the_namespace: 0,
        }],
        ..WhoKeepsItBusy::default()
    };
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("a holder before the head stops the head destroy");
    match &stop {
        RemovalStop::TheDestroyStillMetAHolder {
            keepers,
            ..
        } => assert!(
            keepers
                .iter()
                .any(|line| return line.contains("process 4242 (keeper)")),
            "the busy search names the keeper: {keepers:?}"
        ),
        other => panic!("the busy answer is the stop, not {other:?}"),
    }
    assert_eq!(
        holders.calls.get(),
        2,
        "the holder read ran after the unmount and before the snapshot chunk"
    );
    assert_eq!(device.sent.borrow().len(), 1, "the batch was sent");
    assert!(
        !head.sent.borrow().is_empty(),
        "the head request was sent and refused"
    );
}

/// What:
///  A holder that appears after the unmount scan and before the first snapshot chunk stops the removal,
///  and no snapshot is requested.
/// Why:
///  OpenZFS deletes a clone's snapshot while another namespace still mounts the clone,
///  so a reused scan would destroy a snapshot the fresh scan before that chunk kept
///  (`doc/troubleshooting/git-zfs-removal-deletes-snapshots-while-a-private-copy-is-mounted.md`).
#[test]
fn a_holder_that_appears_before_the_first_snapshot_chunk_stops_the_removal() {
    let fixture: RemovalFixture = a_fixture("completion-holder-chunk");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders =
        ScriptedHolders::in_order(vec![a_clear_scan(), a_scan_with_a_holder()]);
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("a holder before the first chunk stops the removal");
    assert!(
        matches!(stop, RemovalStop::HoldersSeeTheClone { .. }),
        "the fresh scan before the chunk names the holder: {stop:?}"
    );
    assert_eq!(holders.calls.get(), 2, "the chunk's own scan ran");
    assert!(
        device.sent.borrow().is_empty(),
        "no snapshot request follows the holder"
    );
    assert!(head.sent.borrow().is_empty(), "the head is not requested");
}

#[test]
fn a_refused_head_keeps_the_clone_and_the_word_refused() {
    let fixture: RemovalFixture = a_fixture("completion-head-refused");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::refusing(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("a clone that still answers blocks the settle");
    // What: the destroy is asked again under the release's own bound, and a pool that never takes it ends the removal
    //  with the word that names a holder.
    // Why:  a deferred release is the reason the act keeps asking, so one refusal is not the last word any more; the
    //  control reads the count and the pool's own answer instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stop.kind).toBe('destroy-still-met-a-holder'); expect(head.sent.length).toBeGreaterThan(1);
    // ```
    assert!(
        matches!(stop, RemovalStop::TheDestroyStillMetAHolder { .. }),
        "a head destroy the pool still answers after the wait is a holder outlasting the act's bound"
    );
    assert!(
        head.sent.borrow().len() > 1,
        "the release asks the destroy again before it stops: {} asks",
        head.sent.borrow().len()
    );
    assert!(
        stop.message().contains("holder-still-holds"),
        "the sentence names the word the design gives it: {}",
        stop.message()
    );
    let plan: DestructionPlan =
        read_the_plan(fixture.common(), fixture.recorded().clone_guid).expect("the plan stands");
    assert_eq!(
        plan.head,
        HeadWord::Refused,
        "the head's word is the refusal"
    );
    assert!(
        a_record_stands(&fixture, binding_name("fix-flaky-test").as_str()),
        "the binding still stands"
    );
}

#[test]
fn a_refused_settle_keeps_the_plan_and_its_binding_and_the_next_run_finishes_without_a_request() {
    let fixture: RemovalFixture = a_fixture("completion-resume");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let refusing: ScriptedSettle =
        ScriptedSettle::refusing(String::from("the registration refused"));
    let first: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &refusing,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("the settle refuses");
    assert!(matches!(first, RemovalStop::TheSettleRefused { .. }));
    let kept: DestructionPlan = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("the plan stands after the refusal");
    assert_eq!(kept.head, HeadWord::Gone, "the head's own proof is kept");
    assert!(
        a_record_stands(&fixture, binding_name("fix-flaky-test").as_str()),
        "the binding stands for the next run"
    );
    let succeeding: ScriptedSettle = ScriptedSettle::succeeding();
    let done = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &succeeding,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("the second run finishes the removal");
    assert_eq!(
        device.sent.borrow().len(),
        2,
        "the first run destroyed the clone's snapshots and the origin snapshot, and the second sent nothing"
    );
    assert_eq!(head.sent.borrow().len(), 1, "the head was destroyed once");
    assert!(done.records.plan_removed, "the second run removed the plan");
}

#[test]
fn an_incomplete_namespace_read_is_carried_into_the_report() {
    let fixture: RemovalFixture = a_fixture("completion-incomplete-read");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_scan_with_an_incomplete_read());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let done = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("an incomplete read does not refuse by itself");
    assert!(
        done.holder_reads_unfinished >= 1,
        "the read the scan could not finish is reported, never read as a clear namespace"
    );
    assert!(
        done.text().contains(
            "The highest number of incomplete namespace reads in a single scan by the Git command"
        ),
        "{}",
        done.text()
    );
}

/// The report's count of the fresh scans' unfinished reads is the count of every refused link,
/// not the count of lines one result may spend on them.
#[test]
fn the_report_counts_every_refused_link_and_not_the_lines_it_names() {
    let fixture: RemovalFixture = a_fixture("completion-refused-links-counted");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    // A shorter second scan distinguishes the peak from both the sum and the last reading.
    let holders: ScriptedHolders = ScriptedHolders::in_order(vec![
        a_scan_with_more_refused_links_than_a_result_names(),
        a_scan_with_an_incomplete_read(),
    ]);
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let done = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("an incomplete read does not refuse by itself");
    let counted: usize = MAXIMUM_REFUSED_LINKS_LISTED + 63;
    assert_eq!(
        done.holder_reads_unfinished, counted,
        "the count a person reads is the count of links"
    );
    assert!(
        done.text().contains(
            format!(
                "The highest number of incomplete namespace reads in a single scan by the Git command was {counted}"
            )
            .as_str()
        ),
        "{}",
        done.text()
    );
}

/// What:
///  A kept plan is resumed:
///  the name it records as destroyed is never requested again,
///  the loss it records is carried into the report,
///  and the removal's own records end the plan.
/// Why:
///  This is the resume the accepted records ask for:
///  the next removal of that clone reads the record,
///  proves it,
///  carries the loss forward and ends it
///  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`,
///  "How long the plan a cancellation keeps stays";
///  `doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
///  "Which resume path a removal takes").
///  The plan's head stands and its clone answers,
///  which is the head-present path,
///  and the clone's own intent is the `unmount` request a person's cancellation left.
#[test]
fn a_kept_plan_is_resumed_without_a_request_for_a_name_it_records_as_destroyed() {
    let fixture: RemovalFixture = a_fixture("completion-resume-kept");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    // The earlier run destroyed the clone's own snapshot, so the pool no longer lists it.
    for listed in pool.lists.borrow_mut().iter_mut() {
        if listed.0 == CLONE {
            listed.1.retain(|object| return object.name != OWN_SNAPSHOT);
        }
    }
    let plan: PathBuf = fixture.plant_a_plan(
        HeadWord::Present,
        vec![
            fixture.a_line_of_the_plan(
                SANOID_SNAPSHOT,
                SANOID_GUID,
                SANOID_CREATETXG,
                0,
                SnapshotOutcome::Planned,
            ),
            fixture.a_line_of_the_plan(
                OWN_SNAPSHOT,
                OWN_GUID,
                OWN_CREATETXG,
                0,
                SnapshotOutcome::Destroyed,
            ),
        ],
    );
    let check: Pool = the_checks_pool_of(MARK_OFF, an_intent_property("unmount"));
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let done = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("the kept plan is resumed and finished");
    assert_eq!(
        device.sent.borrow().clone(),
        vec![
            vec![format!("{CLONE}@{SANOID_SNAPSHOT}")],
            vec![the_origin_full_name()],
        ],
        "the name the plan records as destroyed is never requested again"
    );
    assert!(
        done.destroyed.contains(&format!("{CLONE}@{OWN_SNAPSHOT}")),
        "the loss the plan recorded is carried into the report: {:?}",
        done.destroyed
    );
    assert!(
        done.destroyed
            .contains(&format!("{CLONE}@{SANOID_SNAPSHOT}")),
        "the name this run destroyed is reported beside it: {:?}",
        done.destroyed
    );
    assert!(
        done.records.plan_removed,
        "the removal's own records end the plan"
    );
    assert!(
        std::fs::symlink_metadata(plan.as_path()).is_err(),
        "the plan's file is gone"
    );
}

/// What:
///  A plan that reads and names another origin than the add's record refuses the removal and changes nothing.
/// Why:
///  No record wins when the plan and the binding disagree:
///  the removal refuses before the first delete,
///  names the field,
///  and rewrites neither
///  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
///  "6.
/// The binding record and the removal intent",
///  "When they disagree").
#[test]
fn a_plan_that_names_another_origin_refuses_and_changes_nothing() {
    let fixture: RemovalFixture = a_fixture("completion-plan-of-another-origin");
    let plan: PathBuf = fixture.plant_a_plan(HeadWord::Present, Vec::new());
    let planted: String = std::fs::read_to_string(plan.as_path()).expect("the planted plan reads");
    // The plan still reads as one: only the field's value is another canonical GUID.
    let another: String = String::from("11050373805378911968");
    let rewritten: String = planted.replace(
        format!("originSnapshotGuid={ORIGIN_SNAPSHOT_GUID}").as_str(),
        format!("originSnapshotGuid={another}").as_str(),
    );
    assert_ne!(rewritten, planted, "the plan carries the field");
    std::fs::write(plan.as_path(), rewritten).expect("the plan of another origin");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("a plan of another origin is refused");
    match &stop {
        RemovalStop::IdentityDiffers {
            object,
            field,
            ..
        } => {
            assert_eq!(object, "the standing destruction plan");
            assert_eq!(*field, "originSnapshotGuid");
        }
        other => panic!("the plan's own identity refusal, not {other:?}"),
    }
    assert!(
        device.sent.borrow().is_empty(),
        "no snapshot request was sent: {:?}",
        device.sent.borrow()
    );
    assert!(
        head.sent.borrow().is_empty(),
        "no head destroy was sent: {:?}",
        head.sent.borrow()
    );
    assert!(plan.is_file(), "the refusal rewrote no plan");
    assert!(
        a_record_stands(&fixture, binding_name("fix-flaky-test").as_str()),
        "the refusal changed no binding"
    );
}

/// What:
///  The order a removal meets a lock a person wrote,
///  measured through the scripted seams:
///  it refuses before a single request,
///  and the sentence names the lock,
///  what was not removed,
///  and the one command that clears it.
/// Why:
///  Git refuses its own removal for a lock and steers a person to the double force,
///  which here runs this wrapper's removal and destroys a clone and its snapshots
///  (`doc/planning/cli-git-zfs-add-time-git-lock-design.md`,
///  "What Git 2.56.1 does").
///  Measured at `8bdae8a0d8`:
///  with a person's lock on the fixture's registration,
///  this same removal destroyed the clone's own snapshots,
///  the origin snapshot and the head,
///  and only then did the Git settle refuse the lock's words,
///  because the settle is the order's only step that reads `locked`.
///  So the lock is read before the first write now,
///  and this control holds that:
///  no request of either device,
///  no intent and no plan.
#[test]
fn a_persons_lock_refuses_the_removal_before_any_request() {
    let fixture: RemovalFixture = a_fixture("completion-persons-lock");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let locked: PathBuf = fixture.registration.join("locked");
    std::fs::write(locked.as_path(), PERSON_LOCK_WORDS).expect("the person's lock");
    let settle: TheLiveSettle = TheLiveSettle;
    let stopped = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    });
    let stop: RemovalStop = match stopped {
        Ok(done) => panic!(
            "a person's lock refuses the removal, so nothing finishes: {}",
            done.text()
        ),
        Err(stop) => stop,
    };
    match &stop {
        RemovalStop::TheLocksWordsAreNotThisAdds {
            slot,
            cause,
        } => {
            assert_eq!(slot, "fix-flaky-test");
            assert!(
                cause.contains("ZFS test underlay"),
                "the refusal names the lock's own words: {cause}"
            );
        }
        other => panic!("the lock's own refusal, not {other:?}"),
    }
    assert!(
        device.sent.borrow().is_empty(),
        "no snapshot request was sent: {:?}",
        device.sent.borrow()
    );
    assert!(
        head.sent.borrow().is_empty(),
        "no head destroy was sent: {:?}",
        head.sent.borrow()
    );
    assert!(
        std::fs::symlink_metadata(plans_folder(fixture.common()).as_path()).is_err(),
        "no removal intent was filed and no plan was written"
    );
    let message: String = stop.message();
    for said in [
        "a person's lock may stand there",
        "before it unmounts or destroys anything",
        "claim",
        "Nothing was unmounted, nothing was destroyed",
        "`git worktree unlock -- fix-flaky-test`",
        "`-f -f` among them",
    ] {
        assert!(
            message.contains(said),
            "the sentence says {said}: {message}"
        );
    }
    // The order's first write is the slot's claim, so a sentence that promised the removal wrote nothing before
    //  this point would promise something no run keeps: the claim stands in the record folder, written back as
    //  released by the drop the refusal takes.
    assert!(
        !message.contains("before its first write"),
        "the sentence does not promise a removal that wrote nothing, because the claim was written: {message}"
    );
    let claims: Vec<PathBuf> = claim_files_of(fixture.common(), "fix-flaky-test");
    assert_eq!(
        claims.len(),
        1,
        "the slot's claim file is the only record this run wrote: {claims:?}"
    );
    let claim: String = std::fs::read_to_string(claims[0].as_path()).expect("the claim file reads");
    assert_eq!(
        crate::converting_the_main_checkout::single_owner_claim_record::decode(claim.as_str()),
        Some(crate::converting_the_main_checkout::single_owner_claim_record::ClaimRecord::Released),
        "stopping gave the slot back, so the claim file records a released claim"
    );
    assert!(
        locked.is_file(),
        "the person's lock stands where it was, and the removal never rewrote it"
    );
}

/// What:
///  The claim files one repository's record folder holds.
/// Why:
///  The claim is the removal's first write,
///  so a control that says what a refusal left reads the folder rather than assuming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claims = claimFilesOf(commonDir); // every `<slot>.claim.<generation>`
/// ```
fn claim_files_of(
    common_dir: &Path,
    slot: &str,
) -> Vec<PathBuf> {
    let home: PathBuf = home_folder(common_dir);
    let prefix: String = format!("{}.", claim_prefix(slot).to_string_lossy());
    let entries = match std::fs::read_dir(home.as_path()) {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };
    let mut claims: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(prefix.as_str())
        {
            claims.push(entry.path());
        }
    }
    return claims;
}

/// What:
///  A removal resumed from a plan whose clone is already gone reads a person's lock
///  before it writes the plan and before it destroys the origin snapshot,
///  for every head word whose path the clone's absence takes.
/// Why:
///  The alpha.53 read's M1:
///  `start_the_removal` answered `TheStart::Gone` for those head words without reading the lock,
///  and the head-gone path then published the plan and sent the origin destroy,
///  so a person's lock was met at the settle and after the two writes.
///  That contradicts what the records promise a person's lock
///  (`SPEC.md`,
///  "Removal of a ZFS worktree clone"),
///  and the release's own sentence about it.
///  The control plants the plan a killed removal leaves,
///  a cleanup record an earlier run left
///  so a removal that ran would destroy the origin snapshot,
///  a clone the pool proves gone,
///  and a person's lock on the registration,
///  then reads what the run left.
#[test]
fn a_persons_lock_refuses_a_resumed_removal_whose_clone_is_gone_before_any_write() {
    for head in [HeadWord::Requested, HeadWord::Unknown, HeadWord::Gone] {
        let fixture: RemovalFixture =
            a_fixture(format!("completion-resumed-lock-{}", head.word()).as_str());
        // The plan a killed removal leaves: the head's request recorded and every name still `planned`. The writer
        //  files the lines in the order of their names and reads the record back, so a control files them that way.
        let mut lines: Vec<PlanAttempt> = vec![
            fixture.a_line_of_the_plan(
                OWN_SNAPSHOT,
                OWN_GUID,
                OWN_CREATETXG,
                0,
                SnapshotOutcome::Planned,
            ),
            fixture.a_line_of_the_plan(
                SANOID_SNAPSHOT,
                SANOID_GUID,
                SANOID_CREATETXG,
                0,
                SnapshotOutcome::Planned,
            ),
        ];
        lines.sort_by(|left, right| return left.snapshot.name.cmp(&right.snapshot.name));
        let plan_path: PathBuf = fixture.plant_a_plan(head, lines);
        let planted: Vec<u8> = std::fs::read(plan_path.as_path()).expect("the planted plan reads");
        let cleanups: CleanupFolder =
            CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
        let record: PathBuf = cleanups
            .publish(&an_owed_record())
            .expect("the origin cleanup record an earlier run left stands");
        let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
        let check: Pool = the_checks_pool();
        // The clone is already gone, which is what makes the resume take the head-gone path.
        let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(true));
        let probe: EpochProbe = EpochProbe {
            pool: check,
            hidden: Rc::clone(&hidden),
        };
        let device: ClearingDevice = ClearingDevice::over(&pool);
        let head_device: ScriptedHead = ScriptedHead::succeeding(
            fixture.plan_folder(),
            fixture.recorded().clone_guid,
            Rc::clone(&hidden),
        );
        let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
        let locked: PathBuf = fixture.registration.join("locked");
        std::fs::write(locked.as_path(), PERSON_LOCK_WORDS).expect("the person's lock");
        let settle: ScriptedSettle = ScriptedSettle::succeeding();
        let stopped = complete(&TheCompletion {
            fixture: &fixture,
            pool: &pool,
            check: &probe,
            probe: &probe,
            device: &device,
            head: &head_device,
            holders: &holders,
            settle: &settle,
            cancelling: None,
            budget: the_budget(),
        });
        let stop: RemovalStop = match stopped {
            Ok(done) => panic!(
                "a person's lock refuses the resumed removal of a {} plan, so nothing finishes: {}",
                head.word(),
                done.text()
            ),
            Err(stop) => stop,
        };
        match &stop {
            RemovalStop::TheLocksWordsAreNotThisAdds {
                slot,
                cause,
            } => {
                assert_eq!(slot, "fix-flaky-test");
                assert!(
                    cause.contains("ZFS test underlay"),
                    "the refusal names the lock's own words: {cause}"
                );
            }
            other => panic!(
                "the lock's own refusal for a {} plan, not {other:?}",
                head.word()
            ),
        }
        assert!(
            device.sent.borrow().is_empty(),
            "no origin snapshot was destroyed for a {} plan: {:?}",
            head.word(),
            device.sent.borrow()
        );
        assert_eq!(
            std::fs::read(plan_path.as_path()).expect("the plan still reads"),
            planted,
            "the plan a {} plan's resume would publish is exactly the one that stood",
            head.word()
        );
        assert!(
            record.is_file(),
            "the origin cleanup record an earlier run left stands, for a {} plan",
            head.word()
        );
        assert!(
            locked.is_file(),
            "the person's lock stands where it was, for a {} plan",
            head.word()
        );
        assert!(
            settle.calls.get() == 0,
            "the settle that reads `locked` never ran, for a {} plan",
            head.word()
        );
        assert!(
            stop.message()
                .contains("`git worktree unlock -- fix-flaky-test`"),
            "the sentence names the way out: {}",
            stop.message()
        );
    }
}

/// What:
///  A device that records whether the origin cleanup record stood when each request arrived.
/// Why:
///  The design's moment for that write is before the first destroy,
///  and only a seam at the request can show it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchingDevice { destroySnaps(pool, names) { this.seen.push(exists(folder)); ... } }
/// ```
struct WatchingDevice<'a> {
    inner: &'a ClearingDevice,
    folder: std::path::PathBuf,
    seen: Rc<RefCell<Vec<bool>>>,
}

impl crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice
    for WatchingDevice<'_>
{
    fn destroy_snaps(
        &self,
        pool: &str,
        names: &[&str],
    ) -> Result<Option<NvList>, monochromatic_zfs_request_to_openzfs_kernel_device::DeviceError>
    {
        let record: std::path::PathBuf = self.folder.join(ORIGIN_OWN_NAME);
        self.seen
            .borrow_mut()
            .push(std::fs::symlink_metadata(record.as_path()).is_ok());
        return self.inner.destroy_snaps(pool, names);
    }
}

/// Whether one of the wrapper's record files stands.
fn locate(
    fixture: &RemovalFixture,
    name: &str,
) -> bool {
    return a_record_stands(fixture, name);
}

/// What:
///  A stop that comes after two forces deleted a person's lock says the lock is gone,
///  before the sentence of the step that stopped.
/// Why:
///  Two forces delete the lock at the entry's first steps,
///  and the report that names that act is printed only by a removal that finishes,
///  so a refusal afterwards used to leave the person's protection gone and say nothing of it
///  (`doc/planning/cli-git-zfs-add-time-git-lock-design.md`;
///  the alpha.54 read's M1 and the alpha.55 read's L3).
///  The order stops at the Git settle here,
///  which is the last step of a run whose clone was destroyed,
///  and the sentence a person reads names both the deleted lock and that stop.
#[test]
fn a_stop_after_two_forces_deleted_a_persons_lock_says_the_lock_is_gone() {
    let fixture: RemovalFixture = a_fixture("completion-lock-then-stop");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let locked: PathBuf = fixture.registration.join("locked");
    std::fs::write(locked.as_path(), PERSON_LOCK_WORDS).expect("the person's lock");
    let refusing: ScriptedSettle =
        ScriptedSettle::refusing(String::from("the registration's words are another add's"));
    let recorded = fixture.recorded();
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: recorded.slot.as_str(),
    };
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let input: RemovalCompletion<'_> = RemovalCompletion {
        entry: &at,
        reads: &pool,
        unmount: &unmount,
        staging: &staging,
        clock: &ScriptedClock,
        check: &probe,
        probe: &probe,
        snapshots: &device,
        head: &head,
        holders: &holders,
        settle: &refusing,
        cancelling: None,
        budget: the_budget(),
        now: NOW,
        force: RemovalForce::of_count(2),
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    };
    let stopped = complete_the_removal(&input);
    let stop: RemovalStop = match stopped {
        Ok(done) => panic!(
            "a settle that refuses stops the removal, so nothing finishes: {}",
            done.text()
        ),
        Err(stop) => stop,
    };
    assert!(
        !locked.exists(),
        "two forces deleted the lock the person wrote, and the control says so"
    );
    let sentence: String = stop.message();
    assert!(
        sentence.contains("deleted the lock at"),
        "the sentence names the lock two forces deleted: {sentence}"
    );
    assert!(
        sentence.contains(locked.display().to_string().as_str()),
        "and names it by its path: {sentence}"
    );
    assert!(
        sentence.contains("the clone is proved destroyed, and the settle stopped"),
        "and keeps the stop's own sentence after it: {sentence}"
    );
}

//region The two states the round before this one left without a host control

/// What:
///  A removal whose destruction plan cannot be read while the pool no longer has
///  the clone stops and names the plan and the clone that is gone.
/// Why:
///  The plan is the only record of what an earlier run verified,
///  so a plan that cannot be read leaves nothing to prove the clone by,
///  and a clone the pool does not answer leaves nothing to plan against.
///  The state is the guest arm's
///  (`the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_removal_force_guest_plan_tests.rs`),
///  and this machine's scripted pool plants it without a device:
///  the plan file holds text the grammar refuses and the pool answers no identity for the clone.
///  Two forces reach this refusal too,
///  so the sentence is what a person with two forces must be able to read.
#[test]
fn a_plan_that_cannot_be_read_while_the_clone_is_gone_stops_the_removal() {
    let fixture: RemovalFixture = a_fixture("completion-plan-unreadable-clone-gone");
    let plan: PathBuf = fixture.plant_a_plan(HeadWord::Present, Vec::new());
    std::fs::write(plan.as_path(), "a plan this grammar cannot read\n")
        .expect("a plan that cannot be read");
    // What: the pool of a fixture whose clone the pool does not answer.
    // Why:  a clone the pool has no identity for is the clone gone, and `LivePool` says so in
    //  its own words rather than in a device's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pool = LivePool.healthy(ORIGIN_OWN_NAME); pool.identities = pool.identities.filter(([name]) => name !== CLONE);
    // ```
    let mut pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    pool.identities.retain(|(name, _)| return name != CLONE);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let recorded = fixture.recorded();
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: recorded.slot.as_str(),
    };
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let input: RemovalCompletion<'_> = RemovalCompletion {
        entry: &at,
        reads: &pool,
        unmount: &unmount,
        staging: &staging,
        clock: &ScriptedClock,
        check: &probe,
        probe: &probe,
        snapshots: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
        now: NOW,
        force: RemovalForce::of_count(2),
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    };
    let stop: RemovalStop = complete_the_removal(&input)
        .expect_err("a plan that cannot be read while the clone is gone stops the removal");
    match &stop {
        RemovalStop::ThePlanIsUnreadableAndTheCloneIsGone {
            path,
            ..
        } => assert_eq!(path, &plan, "the stop names the plan that cannot be read"),
        other => panic!(
            "a plan that cannot be read and a clone that is gone is its own stop, not {other:?}"
        ),
    }
    let sentence: String = stop.message();
    assert!(
        sentence.contains(plan.display().to_string().as_str()),
        "the sentence names the plan: {sentence}"
    );
    assert!(
        device.sent.borrow().is_empty() && head.sent.borrow().is_empty(),
        "nothing was destroyed"
    );
}

/// What:
///  A person's lock that cannot be deleted stops a removal carrying two forces,
///  and the sentence names the file and what the unlink said.
/// Why:
///  Two forces delete a lock this add did not write and then run the removal,
///  and a lock that stays where the removal asked to delete it must not be reported as deleted:
///  so the unlink's own failure is the stop.
///  A folder standing where the lock file belongs is the one shape this
///  machine's scripted pool plants without a device,
///  and it is the shape `delete_the_persons_lock`'s own control refuses on.
///  No control held this stop through a whole removal before.
#[test]
fn a_persons_lock_that_cannot_be_deleted_stops_the_removal() {
    let fixture: RemovalFixture = a_fixture("completion-lock-that-cannot-go");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    // What: a folder where the lock file belongs, standing beside the words no ordinary file can hold.
    // Why:  an unlink of a folder is the one failure the lock's removal has, and a folder's own name is
    //  what the person reads in the stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(`${registration}/locked`);
    // ```
    let locked: PathBuf = fixture.registration.join("locked");
    std::fs::create_dir(locked.as_path()).expect("a folder stands where the lock file belongs");
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let recorded = fixture.recorded();
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: recorded.slot.as_str(),
    };
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let input: RemovalCompletion<'_> = RemovalCompletion {
        entry: &at,
        reads: &pool,
        unmount: &unmount,
        staging: &staging,
        clock: &ScriptedClock,
        check: &probe,
        probe: &probe,
        snapshots: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
        now: NOW,
        force: RemovalForce::of_count(2),
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    };
    let stop: RemovalStop =
        complete_the_removal(&input).expect_err("a lock that cannot be deleted stops the removal");
    // What: the unlink's failure arrives as its own stop, and nothing is said about a lock going.
    // Why:  a lock that could not go did not go, so a sentence naming it as deleted would be untrue; the stop that
    //       follows a deletion is the one that carries the line the report would have printed (the alpha.56 read's L2).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stop.kind).toBe('theLockCouldNotGo'); expect(stop.message()).not.toContain('deleted the lock');
    // ```
    match &stop {
        RemovalStop::TheLockCouldNotGo {
            path,
            said,
        } => {
            assert_eq!(path, &locked, "the unlink's stop names the lock's own file");
            assert!(
                !said.is_empty(),
                "the unlink's own words travel into the stop"
            );
        }
        other => panic!("a lock that could not go is its own stop, not {other:?}"),
    }
    let sentence: String = stop.message();
    assert!(
        sentence.contains("could not be deleted"),
        "the sentence says the lock could not be deleted: {sentence}"
    );
    assert!(
        locked.is_dir(),
        "the removal deleted nothing it could not delete"
    );
    assert!(
        device.sent.borrow().is_empty() && head.sent.borrow().is_empty(),
        "nothing was destroyed"
    );
}

/// What:
///  A stop that comes before the lock's own unlink says nothing about the lock.
/// Why:
///  Two forces delete a person's lock at the entry's steps,
///  and the resume reads the binding,
///  the plan and the clone's absence before the entry runs,
///  so a stop at one of those leaves the lock where the person wrote it;
///  a sentence saying the lock was deleted is untrue there and sends them looking for a protection that
///  still stands (the alpha.56 read's L2).
///  Every stop after the unlink still names it,
///  because the acts of force travel out of the entry
///  (`the_stop_naming_what_force_did`) and the report that prints them is written only by a removal that finishes.
#[test]
fn a_stop_before_the_lock_is_deleted_does_not_say_the_lock_went() {
    let fixture: RemovalFixture = a_fixture("completion-stop-before-the-lock");
    fixture.plant_a_plan(HeadWord::Requested, Vec::new());
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    // What: a pool that cannot answer for the clone, which is the resume's own stop.
    // Why:  the absence proof is read before the entry deletes anything, so the lock is still there when the removal
    //  stops, and the sentence must not say otherwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const check = theChecksPool().with(CLONE, Answer.Failed('the pool answered EIO', EIO));
    // ```
    let check: Pool = the_checks_pool().with(
        CLONE,
        Answer::Failed(String::from("the pool answered EIO"), Some(libc::EIO)),
    );
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let locked: PathBuf = fixture.registration.join("locked");
    std::fs::write(locked.as_path(), PERSON_LOCK_WORDS).expect("the person's lock");
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let recorded = fixture.recorded();
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: recorded.slot.as_str(),
    };
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let input: RemovalCompletion<'_> = RemovalCompletion {
        entry: &at,
        reads: &pool,
        unmount: &unmount,
        staging: &staging,
        clock: &ScriptedClock,
        check: &probe,
        probe: &probe,
        snapshots: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
        now: NOW,
        force: RemovalForce::of_count(2),
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    };
    let stop: RemovalStop = complete_the_removal(&input)
        .expect_err("a pool that cannot prove the clone's absence stops the removal");
    assert!(
        locked.exists(),
        "the lock stands where the person wrote it: the removal had not reached it"
    );
    let sentence: String = stop.message();
    assert!(
        !sentence.contains("deleted the lock"),
        "a stop before the unlink does not say the lock went: {sentence}"
    );
    assert!(
        !sentence.contains(locked.display().to_string().as_str()),
        "and does not name the lock a person still holds: {sentence}"
    );
    assert!(
        device.sent.borrow().is_empty() && head.sent.borrow().is_empty(),
        "nothing was destroyed"
    );
}

//endregion

/// What:
///  Check the service's permission after claiming this slot and before the first removal step.
/// Why:
///  Checking before the claim leaves time for a second command to replace the clone.
///  A refusal returns through the same claim cleanup as any other stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using claim = takeClaim(slot)
/// check()
/// return orderedRemoval(input, claim)
/// ```
fn complete_after_check(
    input: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion<'_>,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop>{
    let removed: Option<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::TheRemovedWorktree> =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::TheRemovedWorktree::of_binding(input.entry.common_dir, input.entry.slot);
    return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion::complete_after_check_for_the_order(
        input,
        check,
        crate::converting_the_main_checkout::single_owner_claim_record::ClaimPurpose::ServiceRemoval,
        None,
        removed,
    );
}

/// What:
///  Withdraw permission for a queued removal while the service holds the slot.
/// Why:
///  The worktree can change after a merge.
///  A refusal has to precede unmounting and destroying it,
///  and the next command must be able to claim the same slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(completeWithCheck(input, () => refuse('new edit'))).toHaveSentNothing()
/// ```
#[test]
fn the_last_check_owns_the_slot_and_a_refusal_sends_no_removal_request() {
    let fixture: RemovalFixture = a_fixture("completion-hold-before-unmount");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    // What: a folder where the lock file belongs, standing beside the words no ordinary file can hold.
    // Why:  an unlink of a folder is the one failure the lock's removal has, and a folder's own name is
    //  what the person reads in the stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(`${registration}/locked`);
    // ```
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let recorded = fixture.recorded();
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: recorded.slot.as_str(),
    };
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let input: RemovalCompletion<'_> = RemovalCompletion {
        entry: &at,
        reads: &pool,
        unmount: &unmount,
        staging: &staging,
        clock: &ScriptedClock,
        check: &probe,
        probe: &probe,
        snapshots: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
        now: NOW,
        force: RemovalForce::of_count(0),
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    };

    let checked = Cell::new(false);
    let refuse = || {
        checked.set(true);
        assert!(matches!(
            crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::take_the_removals_claim(at.common_dir, at.slot),
            Err(RemovalStop::TheSlotIsClaimed { .. })
        ));
        return Err(String::from("an ignored file appeared"));
    };
    let stop = complete_after_check(&input, &refuse).expect_err("the edit keeps the clone");
    assert!(checked.get());
    assert_eq!(stop.message(), "an ignored file appeared");
    let _next = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::take_the_removals_claim(at.common_dir, at.slot)
        .expect("the next command can own the slot after a refusal");
    assert!(fixture.registration.is_dir());
    assert!(device.sent.borrow().is_empty() && head.sent.borrow().is_empty());
}

/// A scan file that names a following copy does not keep the worktree recorded as held when
/// the fresh scan after the unmount sees no holder.
#[test]
fn a_following_copy_in_the_stale_scan_writes_no_held_worktree_record() {
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
    use std::os::unix::fs::MetadataExt;

    let fixture: RemovalFixture = a_fixture("following-copy-not-held");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let reports = fixture.common().join("service-results");
    std::fs::create_dir(&reports).expect("the service results directory");
    let owner = std::fs::metadata(&reports)
        .expect("the fixture account")
        .uid();
    let files = ScanFile::at(reports, owner);
    files
        .publish_the_scan_file(&a_scan_with_a_holder())
        .expect("the stale scan file is published");
    let mut holders = ScriptedHolders::always(a_clear_scan());
    holders.unmount_report = Some(files);
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let stop: RemovalStop = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect_err("the unmatched scan file stops the delete");
    assert!(
        stop.message().contains("older than the request at hand"),
        "the stop refuses the stale scan file: {}",
        stop.message()
    );
    assert_eq!(
        holders.calls.get(),
        1,
        "the removal asks a fresh scan rather than recording the stale scan's holder"
    );
    assert_eq!(
        holders.asked.borrow().as_slice(),
        [String::from(CLONE)],
        "the fresh scan asks about the clone dataset"
    );
    let held = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::held_directory(fixture.common()).join("fix-flaky-test.held");
    assert!(
        !held.exists(),
        "a following copy named by the stale scan is not written as a held worktree: {}",
        held.display()
    );
}

/// A comparison clone the removal cannot clear stops the removal before it destroys anything
/// and leaves every record that finds the comparison clone still standing.
#[test]
fn a_comparison_clone_that_cannot_be_cleared_stops_the_removal_with_its_records_standing() {
    let fixture: RemovalFixture = a_fixture("compare-clone-refuses");
    let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let check: Pool = the_checks_pool();
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: EpochProbe = EpochProbe {
        pool: check,
        hidden: Rc::clone(&hidden),
    };
    let device: ClearingDevice = ClearingDevice::over(&pool);
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let refusing: ACompareCleanupThatRefuses = ACompareCleanupThatRefuses {
        reason: "the root handler did not answer the unmount",
    };
    let stop: RemovalStop = complete_with_the_compare_clone_cleanup(
        &TheCompletion {
            fixture: &fixture,
            pool: &pool,
            check: &probe,
            probe: &probe,
            device: &device,
            head: &head,
            holders: &holders,
            settle: &settle,
            cancelling: None,
            budget: the_budget(),
        },
        &refusing,
    )
    .expect_err("a comparison clone that cannot be cleared stops the removal");
    assert!(
        matches!(stop, RemovalStop::CompareCloneNotCleared { .. }),
        "the stop names the comparison clone, not {stop:?}"
    );
    let words: String = stop.message();
    assert!(words.contains("fix-flaky-test"), "{words}");
    assert!(words.contains(refusing.reason), "{words}");
    assert!(
        words.contains("git worktree remove -- fix-flaky-test"),
        "{words}"
    );
    assert!(
        device.sent.borrow().is_empty(),
        "the removal sent no snapshot destroy"
    );
    assert!(
        head.sent.borrow().is_empty(),
        "the removal sent no head destroy"
    );
    assert!(
        a_record_stands(&fixture, binding_name("fix-flaky-test").as_str()),
        "the binding record the comparison clone is checked against still stands"
    );
}

/// What:
///  The post-unmount holder reads each task once per scan,
///  and read one mount table per namespace (not per task).
/// Why:
///  Each scan reads every task's namespace link and root,
///  and one table per namespace.
///  The removal scans after the unmount and before each snapshot chunk,
///  and no more before the head.
///  This counts the reads on a fixture under `strace`:
///  `openat`,
///  `readlink`/`readlinkat`,
///  `newfstatat` and the `execve` starts.
#[test]
fn a_removal_reads_each_mount_namespace_once_per_scan_after_the_unmount() {
    use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
    use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::FreshHolderScan;
    use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::{
        HolderScan,
        HolderScanRequest,
        scan_holders,
    };
    use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::mount_namespace_tasks::RootIdentity;
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
        ChildTest,
        ProgramRunningTheTest,
        passed,
    };
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::{
        strace_available_or_acknowledged,
        strace_program,
    };
    const WORKSPACE: &str = "CLI_GIT_REMOVAL_HOLDER_READ_COUNT_WORKSPACE";
    const CONTROL: &str = "removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion::tests::a_removal_reads_each_mount_namespace_once_per_scan_after_the_unmount";
    /// One fixture task with the mount namespace its link names.
    const FIXTURE_TASKS: [(&str, &str); 3] = [
        ("11", "mnt:[7]"),
        ("12", "mnt:[7]"),
        ("21", "mnt:[9]"),
    ];
    /// Every distinct mount namespace the fixture's tasks are in.
    const FIXTURE_NAMESPACES: [&str; 2] = ["mnt:[7]", "mnt:[9]"];
    /// How many holder scans the removal runs after the unmount:
    /// one that decides whether destruction is owed,
    /// and one before the snapshot chunk.
    const POST_UNMOUNT_SCANS: usize = 2;
    struct FixtureHolderScan {
        proc_root: PathBuf,
        readers_root: RootIdentity,
        calls: Cell<usize>,
    }
    impl FreshHolderScan for FixtureHolderScan {
        fn who_keeps_it_busy(
            &self,
            _dataset: &str,
            _worktree: &Path,
        ) -> crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::who_keeps_a_refused_destroy_busy::WhoKeepsItBusy{
            return Default::default();
        }
        fn check_the_unmount_scan(
            &self,
            _dataset: DatasetGuid,
            _nonce: &RequestNonce,
            _source: &str,
        ) -> Result<(), String> {
            return Ok(());
        }
        fn unmount_scan_holders(
            &self,
            _dataset: DatasetGuid,
            _nonce: &RequestNonce,
            _source: &str,
        ) -> Result<Vec<String>, String> {
            return Ok(Vec::new());
        }
        fn holders_that_use_the_clone(
            &self,
            _scan: &HolderScan,
        ) -> Result<Vec<String>, RemovalStop> {
            return Ok(Vec::new());
        }
        fn holders_of(
            &self,
            dataset: &str,
            dataset_guid: DatasetGuid,
        ) -> Result<HolderScan, RemovalStop> {
            self.calls.set(self.calls.get() + 1);
            let nonce: RequestNonce =
                RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a nonce");
            return Ok(scan_holders(&HolderScanRequest {
                proc_root: self.proc_root.as_path(),
                source: dataset,
                own_namespace: Some("mnt:[7]"),
                readers_root: Some(self.readers_root),
                dataset: dataset_guid,
                nonce: &nonce,
                time: String::from(NOW),
            }));
        }
    }
    if let Some(workspace) = std::env::var_os(WORKSPACE) {
        let root: PathBuf = PathBuf::from(workspace);
        let proc_root: PathBuf = root.join("proc");
        let readers: PathBuf = proc_root.join("readers");
        std::fs::create_dir_all(readers.as_path()).expect("the fixture readers root");
        let table: &str = "30 20 0:20 / / ro - btrfs tank/root ro\n";
        for (pid, namespace) in FIXTURE_TASKS {
            let task: PathBuf = proc_root.join(pid).join("task").join(pid);
            std::fs::create_dir_all(task.join("ns").as_path()).expect("the fixture thread");
            std::os::unix::fs::symlink(namespace, task.join("ns/mnt")).expect("namespace link");
            std::os::unix::fs::symlink(readers.as_path(), task.join("root")).expect("root link");
            std::fs::write(task.join("mountinfo"), table).expect("mount table");
        }
        let fixture: RemovalFixture = a_fixture("completion-holder-read-count");
        let pool: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
        let check: Pool = the_checks_pool();
        let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let probe: EpochProbe = EpochProbe {
            pool: check,
            hidden: Rc::clone(&hidden),
        };
        let device: ClearingDevice = ClearingDevice::over(&pool);
        let head: ScriptedHead = ScriptedHead::succeeding(
            fixture.plan_folder(),
            fixture.recorded().clone_guid,
            Rc::clone(&hidden),
        );
        let holders: FixtureHolderScan = FixtureHolderScan {
            proc_root,
            readers_root: RootIdentity::of(readers.as_path()).expect("the readers root id"),
            calls: Cell::new(0),
        };
        let settle: ScriptedSettle = ScriptedSettle::succeeding();
        complete(&TheCompletion {
            fixture: &fixture,
            pool: &pool,
            check: &probe,
            probe: &probe,
            device: &device,
            head: &head,
            holders: &holders,
            settle: &settle,
            cancelling: None,
            budget: the_budget(),
        })
        .expect("the fixture removal finishes");
        assert_eq!(
            holders.calls.get(),
            2,
            "the fixture holder scan ran after the unmount and before the chunk"
        );
        return;
    }
    let workspace: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("completion-holder-read-count-trace");
    let canonical: PathBuf =
        std::fs::canonicalize(workspace.as_path()).expect("the workspace path");
    if !strace_available_or_acknowledged(CONTROL) {
        return;
    }
    let tracer: PathBuf = strace_program().expect("the tracer the rule above found");
    let trace: PathBuf = canonical.join("trace.log");
    let trace_text: String = trace.display().to_string();
    let words: Vec<&str> = vec![
        "-f",
        "-y",
        "-e",
        "trace=execve,openat,readlink,readlinkat,newfstatat,statx",
        "-o",
        trace_text.as_str(),
    ];
    let _output = passed(ChildTest {
        exact_test: CONTROL,
        environment: &[(WORKSPACE, canonical.as_os_str())],
        running_program: Some(ProgramRunningTheTest {
            program: tracer.to_str().expect("a tracer path that is text"),
            arguments_before_the_test_binary: words.as_slice(),
        }),
        ..Default::default()
    });
    let logged: String = std::fs::read_to_string(trace.as_path()).expect("the trace file");
    let marker: String = canonical.join("proc").display().to_string();
    let mut openat: usize = 0;
    let mut readlink: usize = 0;
    let mut newfstatat: usize = 0;
    let mut execve: usize = 0;
    for line in logged.lines() {
        let call: &str = match line.split_once(' ') {
            Some((_pid, rest)) => rest.trim_start(),
            None => line.trim_start(),
        };
        if call.starts_with("execve(") {
            execve += 1;
        }
        if !line.contains(marker.as_str()) {
            continue;
        }
        if call.starts_with("openat(") {
            openat += 1;
        }
        if call.starts_with("readlink(") || call.starts_with("readlinkat(") {
            readlink += 1;
        }
        if (call.starts_with("newfstatat(") || call.starts_with("statx("))
            && line.contains("/task/")
        {
            newfstatat += 1;
        }
    }
    let tasks: usize = FIXTURE_TASKS.len();
    let namespaces: usize = FIXTURE_NAMESPACES.len();
    assert_eq!(execve, 1, "the fixture started no program beside the test");
    assert_eq!(
        readlink,
        tasks * POST_UNMOUNT_SCANS,
        "one namespace-link read per task in each post-unmount scan: readlink {readlink}"
    );
    assert_eq!(
        newfstatat,
        (tasks + namespaces) * POST_UNMOUNT_SCANS,
        "one root read per task and one mount-table handle check per namespace in each post-unmount scan: newfstatat {newfstatat}"
    );
    assert_eq!(
        openat, 13,
        "the fixture's own mount-table writes and the post-unmount scans over it: openat {openat}"
    );
}
