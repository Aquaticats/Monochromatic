//! What:
//!  The head destroy's controls:
//!  the names settled by their GUIDs,
//!  the amended plan a new own snapshot takes,
//!  the `requested` line before the request,
//!  and the three words its proof ends on.
//! Why:
//!  A snapshot ends only when no live object carries its recorded GUID,
//!  and the head's word is decided by the absence proof and never by the request's answer,
//!  so each control plants one of those states and reads the plan's own file back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const head = destroyTheHead({ plan, folder, probe, device });
//! expect(head.head).toBe('gone');
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::AStagingFolderAControlAnswers;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ADoneUnmount,
    EpochProbe,
    ScriptedClock,
    ScriptedHead,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    OWN_CREATETXG,
    OWN_GUID,
    OWN_SNAPSHOT,
    POOL,
    SANOID_CREATETXG,
    SANOID_GUID,
    SANOID_SNAPSHOT,
    ScriptedPool,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_head_destroy::{
    HeadDestroyRequest,
    destroy_the_head,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_snapshot_settlement::{
    amend_the_plan,
    settle_the_recorded_names,
    the_new_own_snapshots,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatBecameOfTheClone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_names_and_states::the_names_not_destroyed;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction::record_the_answer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_answer::outcome_of_answer;
use monochromatic_zfs_request_to_openzfs_kernel_device::requests::ElementError;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    DeviceError,
    Error,
    Operation,
};
use std::cell::{
    Cell,
    RefCell,
};
use std::rc::Rc;

/// The wait this file's controls give the destroy's re-ask:
/// their own number and never the release's,
/// because a control that spent the shipped second per case would slow every threaded run.
const A_CONTROLS_RELEASE_WAIT: std::time::Duration = std::time::Duration::from_millis(30);
/// The pause this file's controls state between two asks,
/// which no control waits out:
/// its body is a `RefCell` that only records.
const A_CONTROLS_ASK_PAUSE: std::time::Duration = std::time::Duration::from_millis(2);

/// The one live snapshot of the fixture,
/// as the absence rule reads it.
fn a_live(
    name: &str,
    guid: u64,
    createtxg: u64,
) -> LiveObject {
    return LiveObject {
        kind: EntryKind::Snapshot,
        name: String::from(name),
        guid: DatasetGuid::parse(guid.to_string().as_str()).expect("a number is a canonical GUID"),
        createtxg,
        owning_dataset: String::from(CLONE),
        owning_dataset_guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str())
            .expect("the fixture's GUID is canonical"),
    };
}

/// What:
///  The plan one removal's entry wrote,
///  with its folder.
/// Why:
///  The head destroy rewrites the plan's own file,
///  so a control starts from the entry's first write rather than from a hand-built value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [folder, plan] = anEntered(fixture, pool);
/// ```
fn an_entered(
    fixture: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture,
    pool: &ScriptedPool,
) -> (PlanFolder, DestructionPlan) {
    let recorded = fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: recorded.slot.as_str(),
    };
    let entered = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::enter_the_removal(
        &at,
        pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect("the entry runs over the healthy pool");
    let folder: PlanFolder =
        PlanFolder::open_or_create(fixture.common()).expect("the plan folder opens");
    return (folder, entered.plan);
}

/// The same per-name refusal can describe both an untouched batch and a deletion
/// before the held name.
/// File it,
/// then use the same plan reader and live checks as a retry.
#[test]
fn a_partial_batch_is_unknown_on_disk_until_a_retry_checks_each_identity() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "held-in-the-middle",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (folder, mut plan) = an_entered(&fixture, &pool);
    let held: String = format!("{CLONE}@{OWN_SNAPSHOT}");
    let unreported: String = format!("{CLONE}@{SANOID_SNAPSHOT}");
    let submitted = [unreported.clone(), held.clone()];
    let outcome = outcome_of_answer(
        POOL,
        &submitted,
        Err(DeviceError::Request {
            source: Error::Elements {
                operation: Operation::DestroySnaps,
                target: POOL.to_string(),
                errno: libc::EBUSY,
                elements: vec![ElementError {
                    name: held.clone(),
                    errno: libc::EBUSY,
                }],
            },
        }),
    );
    record_the_answer(
        &mut plan,
        folder.path(),
        &outcome,
        &fixture.recorded().slot,
        WhatBecameOfTheClone::Standing,
    )
    .expect("the kernel named only the held snapshot");
    folder.publish(&plan).expect("the refused request is filed");
    let saved = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("a retry can read the filed states");
    let busy = saved.current_state(&held).expect("the held name");
    assert_eq!(busy.outcome, SnapshotOutcome::Refused);
    assert_eq!(
        busy.errno,
        Some(u32::try_from(libc::EBUSY).expect("positive errno"))
    );
    let other = saved
        .current_state(&unreported)
        .expect("the unreported name");
    assert_eq!(other.outcome, SnapshotOutcome::Unknown);
    assert_eq!(other.errno, None);
    let survivor = a_live(OWN_SNAPSHOT, OWN_GUID, OWN_CREATETXG);
    let mut partial = saved.clone();
    let destroyed = settle_the_recorded_names(
        &mut partial,
        std::slice::from_ref(&survivor),
        WhatBecameOfTheClone::Standing,
    )
    .expect("only the held name survived");
    assert_eq!(destroyed, std::slice::from_ref(&unreported));
    assert_eq!(
        the_names_not_destroyed(&partial),
        std::slice::from_ref(&held)
    );
    let mut whole = saved;
    let live = [
        a_live(SANOID_SNAPSHOT, SANOID_GUID, SANOID_CREATETXG),
        survivor,
    ];
    let gone = settle_the_recorded_names(&mut whole, &live, WhatBecameOfTheClone::Standing)
        .expect("both recorded identities survived");
    assert!(gone.is_empty());
    for name in submitted {
        let line = whole.current_state(&name).expect("an identity was proved");
        assert_eq!(line.outcome, SnapshotOutcome::Intact);
    }
}

#[test]
fn an_absent_guid_is_destroyed_and_a_live_one_is_intact() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-settling",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (_folder, mut plan) = an_entered(&fixture, &pool);
    let live: Vec<LiveObject> = vec![a_live(OWN_SNAPSHOT, OWN_GUID, OWN_CREATETXG)];
    let settled: Vec<String> =
        settle_the_recorded_names(&mut plan, live.as_slice(), WhatBecameOfTheClone::Standing)
            .expect("the live set settles");
    assert_eq!(settled.len(), 1, "one name is proved gone");
    let own: String = format!("{CLONE}@{OWN_SNAPSHOT}");
    let sanoid: String = format!("{CLONE}@{SANOID_SNAPSHOT}");
    assert_eq!(
        plan.current_state(own.as_str())
            .map(|held| return held.outcome),
        Some(SnapshotOutcome::Intact),
        "a live GUID with its recorded group is intact"
    );
    assert_eq!(
        plan.current_state(sanoid.as_str())
            .map(|held| return held.outcome),
        Some(SnapshotOutcome::Destroyed),
        "an absent GUID is destroyed"
    );
    assert_eq!(settled, vec![sanoid]);
}

#[test]
fn a_live_guid_in_another_group_refuses_and_writes_nothing_for_that_name() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-other-group",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (_folder, mut plan) = an_entered(&fixture, &pool);
    let live: Vec<LiveObject> = vec![
        a_live(OWN_SNAPSHOT, OWN_GUID, OWN_CREATETXG + 1),
        a_live(SANOID_SNAPSHOT, SANOID_GUID, SANOID_CREATETXG),
    ];
    let stop: RemovalStop =
        settle_the_recorded_names(&mut plan, live.as_slice(), WhatBecameOfTheClone::Standing)
            .expect_err("another group is another object");
    match &stop {
        RemovalStop::ASnapshotIsNotTheRecordedOne {
            recorded_txg,
            live_txg,
            ..
        } => {
            assert_eq!(*recorded_txg, OWN_CREATETXG);
            assert_eq!(*live_txg, OWN_CREATETXG + 1);
        }
        other => panic!("the group's own refusal, not {other:?}"),
    }
    assert!(
        stop.message().contains("no wrapper command settles this"),
        "the message leaves the decision to a person"
    );
}

#[test]
fn a_live_guid_under_another_name_refuses() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-other-name",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (_folder, mut plan) = an_entered(&fixture, &pool);
    let live: Vec<LiveObject> = vec![a_live("renamed", OWN_GUID, OWN_CREATETXG)];
    let stop: RemovalStop =
        settle_the_recorded_names(&mut plan, live.as_slice(), WhatBecameOfTheClone::Standing)
            .expect_err("a renamed snapshot is not settled by its name");
    assert!(matches!(
        stop,
        RemovalStop::ASnapshotIsNotTheRecordedOne { .. }
    ));
}

#[test]
fn a_new_own_snapshot_is_added_and_history_at_or_below_the_clone_refuses() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-amended",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (_folder, mut plan) = an_entered(&fixture, &pool);
    let new_one: LiveObject = a_live("sanoid-minute", SANOID_GUID + 1, CLONE_CREATETXG + 6);
    let added = the_new_own_snapshots(
        &plan,
        &[
            a_live(OWN_SNAPSHOT, OWN_GUID, OWN_CREATETXG),
            new_one.clone(),
        ],
    )
    .expect("a newer snapshot is the clone's own");
    assert_eq!(added.len(), 1, "only the unnamed snapshot is added");
    amend_the_plan(&mut plan, added.as_slice(), WhatBecameOfTheClone::Standing)
        .expect("the plan takes the new line");
    assert_eq!(
        plan.current_state(new_one.full_name().as_str())
            .map(|held| return held.outcome),
        Some(SnapshotOutcome::Planned),
        "the amendment records it as `planned` at attempt 0"
    );
    assert_eq!(plan.attempts.len(), 3, "every earlier line is kept");
    let transferred: LiveObject = a_live("inherited", SANOID_GUID + 2, CLONE_CREATETXG);
    let stop: RemovalStop = the_new_own_snapshots(&plan, &[transferred])
        .expect_err("history at the clone's own group is transferred");
    assert!(matches!(stop, RemovalStop::TransferredHistory { .. }));
}

#[test]
fn the_head_request_is_written_before_the_request_and_its_proof_settles_every_name() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-gone",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (folder, mut plan) = an_entered(&fixture, &pool);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    // What: a pool that answers the clone by its own GUID until the destroy is taken,
    //       and nothing for it afterwards.
    // Why:  the destroy is now asked only where the name still holds the GUID the plan proved,
    //  so a probe that answered nothing for this clone would make the act ask the pool nothing at
    //  all and the re-ask would never be exercised
    //  (the alpha.58 read's finding 11).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const probe = { pool: theChecksPool(), hidden };
    // ```
    let probe: EpochProbe = EpochProbe {
        pool: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::the_checks_pool(),
        hidden: Rc::clone(&hidden),
    };
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let paused: RefCell<Vec<std::time::Duration>> = RefCell::new(Vec::new());
    let sleep = |period: std::time::Duration| {
        paused.borrow_mut().push(period);
    };
    let done = destroy_the_head(&mut HeadDestroyRequest {
        plan: &mut plan,
        folder: &folder,
        slot: fixture.recorded().slot.as_str(),
        probe: &probe,
        device: &head,
        wait: A_CONTROLS_RELEASE_WAIT,
        pause: A_CONTROLS_ASK_PAUSE,
        sleep: &sleep,
    })
    .expect("the head destroy finishes");
    assert_eq!(
        head.sent.borrow().clone(),
        vec![String::from(CLONE)],
        "the clone's own name is the one request"
    );
    assert_eq!(
        head.words.borrow().first().map(|word| return word.as_str()),
        Some("head=requested"),
        "the plan said `requested` before the request arrived"
    );
    assert_eq!(done.head, HeadWord::Gone);
    assert_eq!(
        done.asks, 1,
        "a destroy the pool takes is asked once and no pause is spent"
    );
    assert!(
        paused.borrow().is_empty(),
        "a pool that answers the first ask is never paused for"
    );
    assert!(
        done.said.is_empty(),
        "a destroy the pool took carries no refusal's words"
    );
    assert_eq!(
        done.settled.len(),
        2,
        "the head's proof covers every snapshot it held"
    );
    let filed: DestructionPlan = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("the plan reads back");
    assert_eq!(filed.head, HeadWord::Gone, "the file says the head is gone");
    assert!(
        filed.named_snapshots().iter().all(|snapshot| return filed
            .current_state(snapshot.name.as_str())
            .map(|held| return held.outcome == SnapshotOutcome::Destroyed)
            .unwrap_or(false)),
        "every name is destroyed by that proof"
    );
}

#[test]
fn a_refused_head_leaves_the_word_refused_and_no_name_settled() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-refused",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (folder, mut plan) = an_entered(&fixture, &pool);
    let probe: StubbornProbe = StubbornProbe {
        clone_guid: fixture.recorded().clone_guid,
    };
    let head: RefusingHead = RefusingHead {
        refuses: RefCell::new(0),
    };
    let paused: RefCell<Vec<std::time::Duration>> = RefCell::new(Vec::new());
    let sleep = |period: std::time::Duration| {
        paused.borrow_mut().push(period);
    };
    let done = destroy_the_head(&mut HeadDestroyRequest {
        plan: &mut plan,
        folder: &folder,
        slot: fixture.recorded().slot.as_str(),
        probe: &probe,
        device: &head,
        wait: A_CONTROLS_RELEASE_WAIT,
        pause: A_CONTROLS_ASK_PAUSE,
        sleep: &sleep,
    })
    .expect("a refusal is an outcome, not a stop");
    assert_eq!(
        done.head,
        HeadWord::Refused,
        "a clone that still answers is a refused head"
    );
    assert_eq!(
        done.errno,
        u32::try_from(libc::EBUSY).ok(),
        "the kernel's errno travels with the word"
    );
    assert!(
        done.settled.is_empty(),
        "no name is settled by a refused head"
    );
    let filed: DestructionPlan = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("the plan reads back");
    assert_eq!(filed.head, HeadWord::Refused);
}

#[test]
fn a_destroy_a_deferred_release_held_back_is_asked_until_the_pool_takes_it() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-released-late",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (folder, mut plan) = an_entered(&fixture, &pool);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    // What: a pool that answers the clone by its own GUID until the destroy is taken,
    //       and nothing for it afterwards.
    // Why:  the destroy is now asked only where the name still holds the GUID the plan proved,
    //  so a probe that answered nothing for this clone would make the act ask the pool nothing at
    //  all and the re-ask would never be exercised
    //  (the alpha.58 read's finding 11).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const probe = { pool: theChecksPool(), hidden };
    // ```
    let probe: EpochProbe = EpochProbe {
        pool: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::the_checks_pool(),
        hidden: Rc::clone(&hidden),
    };
    // What: the pool answers a holder to the first three asks and takes the destroy at the fourth, which is the shape
    //  a mount's last release leaves when the kernel parks it on a delayed work item.
    // Why:  the act's re-ask is the subject here, and a device that answered every ask the same way would prove the
    //  bound and never the ask that finally answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = ScriptedHead.succeeding(...).afterRefusing(3);
    // ```
    let held_back: usize = 3;
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    )
    .after_refusing(held_back);
    let paused: RefCell<Vec<std::time::Duration>> = RefCell::new(Vec::new());
    let sleep = |period: std::time::Duration| {
        paused.borrow_mut().push(period);
    };
    let done = destroy_the_head(&mut HeadDestroyRequest {
        plan: &mut plan,
        folder: &folder,
        slot: fixture.recorded().slot.as_str(),
        probe: &probe,
        device: &head,
        wait: A_CONTROLS_RELEASE_WAIT,
        pause: A_CONTROLS_ASK_PAUSE,
        sleep: &sleep,
    })
    .expect("a release that came is a destroy the pool took");
    assert_eq!(
        head.sent.borrow().len(),
        held_back + 1,
        "the destroy is asked once more than the pool refused it"
    );
    assert_eq!(
        done.asks,
        u32::try_from(held_back + 1).expect("a small count"),
        "the answer says how many asks the pool saw"
    );
    assert_eq!(
        paused.borrow().len(),
        held_back,
        "one pause stands between each pair of asks and none after the last"
    );
    assert!(
        paused
            .borrow()
            .iter()
            .all(|period| return *period > std::time::Duration::ZERO),
        "no pause is zero, which would spend the bound asking without letting the kernel's work run"
    );
    assert_eq!(
        done.head,
        HeadWord::Gone,
        "the ask that answered is the one the plan's word follows"
    );
    assert!(
        done.said.is_empty(),
        "a destroy the pool took carries no refusal's words"
    );
}

#[test]
fn a_pool_that_never_takes_the_destroy_is_asked_until_the_control_s_bound_passes() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-never-released",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (folder, mut plan) = an_entered(&fixture, &pool);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let probe: StubbornProbe = StubbornProbe {
        clone_guid: fixture.recorded().clone_guid,
    };
    let head: ScriptedHead = ScriptedHead::refusing(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let paused: RefCell<Vec<std::time::Duration>> = RefCell::new(Vec::new());
    let sleep = |period: std::time::Duration| {
        paused.borrow_mut().push(period);
    };
    let done = destroy_the_head(&mut HeadDestroyRequest {
        plan: &mut plan,
        folder: &folder,
        slot: fixture.recorded().slot.as_str(),
        probe: &probe,
        device: &head,
        wait: A_CONTROLS_RELEASE_WAIT,
        pause: A_CONTROLS_ASK_PAUSE,
        sleep: &sleep,
    })
    .expect("a bound that passes is an outcome, not a stop");
    assert!(
        done.asks > 1,
        "a pool that answers a holder is asked again before the bound passes: {} ask",
        done.asks
    );
    assert_eq!(
        head.sent.borrow().len(),
        usize::try_from(done.asks).expect("a small count"),
        "every ask the answer counts is a request the pool received"
    );
    assert_eq!(
        paused.borrow().len(),
        usize::try_from(done.asks.saturating_sub(1)).expect("a small count"),
        "no pause follows the last ask, because the wait had passed"
    );
    assert!(
        done.waited >= A_CONTROLS_RELEASE_WAIT,
        "the answering took at least the wait it was given: {:?}",
        done.waited
    );
    assert_eq!(
        done.head,
        HeadWord::Refused,
        "a clone every ask left standing is a refused head"
    );
    assert!(
        done.said.contains("busy") || done.said.contains("EBUSY") || !done.said.is_empty(),
        "the pool's own words travel with the answer: {}",
        done.said
    );
}

#[test]
fn an_unprovable_absence_leaves_the_word_unknown() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-unknown",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (folder, mut plan) = an_entered(&fixture, &pool);
    let probe: UnreadableProbe = UnreadableProbe;
    let head: SucceedingHead = SucceedingHead;
    let sleep = |_period: std::time::Duration| {};
    let stop: RemovalStop = destroy_the_head(&mut HeadDestroyRequest {
        plan: &mut plan,
        folder: &folder,
        slot: fixture.recorded().slot.as_str(),
        probe: &probe,
        device: &head,
        wait: A_CONTROLS_RELEASE_WAIT,
        pause: A_CONTROLS_ASK_PAUSE,
        sleep: &sleep,
    })
    .expect_err("an unreadable pool proves nothing");
    assert!(
        matches!(stop, RemovalStop::DoesNotAnswer { .. }),
        "the read that failed is the stop"
    );
    let filed: DestructionPlan = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("the plan reads back");
    assert_eq!(
        filed.head,
        HeadWord::Unknown,
        "the word says the outcome cannot be attributed"
    );
}

#[test]
fn a_clone_is_absent_only_by_its_guid_and_no_child_of_its_parent() {
    let probe: ChildCarrier = ChildCarrier;
    let absent = the_clone_absence(
        &probe,
        CLONE,
        DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("a GUID"),
    )
    .expect("the read answers");
    assert_eq!(
        absent,
        CloneAbsence::There {
            name: String::from("tank/wt/moved-name"),
            guid: DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("a GUID")
        },
        "a child carrying the GUID is the clone"
    );
    let clean: EmptyParent = EmptyParent;
    let gone = the_clone_absence(
        &clean,
        CLONE,
        DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("a GUID"),
    )
    .expect("the read answers");
    assert_eq!(gone, CloneAbsence::Gone);
}

/// A clone proved gone or renamed by the identity the listing itself carried,
/// though a fresh read of that sibling's name is refused.
/// Why:
///  The listing step already returns the child's statistics,
///  so asking the pool for the same child's identity again adds a refusal
///  the proof never needed,
///  and one sibling that answers it badly would otherwise leave every
///  absence proof over the same parent unproved.
#[test]
fn a_sibling_the_listing_already_identified_is_not_read_again() {
    let clone_guid: DatasetGuid =
        DatasetGuid::parse(CLONE_GUID.to_string().as_str()).expect("a GUID");
    let other: SiblingCarried = SiblingCarried {
        carried_guid: 99,
    };
    assert_eq!(
        the_clone_absence(&other, CLONE, clone_guid).expect("the read answers"),
        CloneAbsence::Gone,
        "a sibling carrying another GUID by its listed identity proves the clone gone"
    );
    let renamed: SiblingCarried = SiblingCarried {
        carried_guid: CLONE_GUID,
    };
    assert_eq!(
        the_clone_absence(&renamed, CLONE, clone_guid).expect("the read answers"),
        CloneAbsence::There {
            name: String::from("tank/wt/sibling"),
            guid: clone_guid,
        },
        "a sibling carrying the recorded GUID by its listed identity is the renamed clone"
    );
}

/// A pool whose only child the listing identifies,
/// and whose name a fresh identity read refuses.
struct SiblingCarried {
    /// The GUID the listing step carried for the sibling.
    carried_guid: u64,
}

impl DatasetReader for SiblingCarried {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset == CLONE {
            return Err(ReadFailure {
                said: String::from("no such dataset"),
                errno: Some(libc::ENOENT),
            });
        }
        return Err(ReadFailure {
            said: String::from("the pool refused the re-read"),
            errno: Some(libc::EIO),
        });
    }

    fn next_child(
        &self,
        _parent: &str,
        cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return match cursor {
            0 => Ok(Some(ListedChild {
                name: String::from("tank/wt/sibling"),
                cursor: 1,
                identity: Some(DatasetIdentity {
                    stats: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::the_stats(
                        self.carried_guid, false, 1, 0, "",
                    ),
                    properties: monochromatic_zfs_request_to_openzfs_kernel_device::NvList::new(),
                }),
            })),
            _ => Ok(None),
        };
    }
}

/// A probe whose clone name answers another GUID and whose parent holds one child carrying the recorded one.
struct ChildCarrier;

impl DatasetReader for ChildCarrier {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset == CLONE {
            return Ok(DatasetIdentity {
                stats: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::the_stats(
                    CLONE_GUID + 1,
                    false,
                    CLONE_CREATETXG,
                    0,
                    "",
                ),
                properties: monochromatic_zfs_request_to_openzfs_kernel_device::NvList::new(),
            });
        }
        if dataset == "tank/wt/moved-name" {
            return Ok(DatasetIdentity {
                stats: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::the_stats(
                    CLONE_GUID,
                    false,
                    CLONE_CREATETXG,
                    0,
                    "",
                ),
                properties: monochromatic_zfs_request_to_openzfs_kernel_device::NvList::new(),
            });
        }
        return Ok(DatasetIdentity {
            stats: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::the_stats(
                99, false, 1, 0, "",
            ),
            properties: monochromatic_zfs_request_to_openzfs_kernel_device::NvList::new(),
        });
    }

    fn next_child(
        &self,
        parent: &str,
        cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        if parent != "tank/wt" {
            return Ok(None);
        }
        return match cursor {
            0 => Ok(Some(ListedChild {
                identity: None,
                name: String::from("tank/wt/fix-flaky-test"),
                cursor: 1,
            })),
            1 => Ok(Some(ListedChild {
                identity: None,
                name: String::from("tank/wt/moved-name"),
                cursor: 2,
            })),
            _ => Ok(None),
        };
    }
}

/// A probe whose clone name and parent's children hold no recorded GUID.
struct EmptyParent;

impl DatasetReader for EmptyParent {
    fn identity(
        &self,
        _dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return Err(ReadFailure {
            said: String::from("no such dataset"),
            errno: Some(libc::ENOENT),
        });
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Ok(None);
    }
}

/// A probe that still answers the clone it was built over.
struct StubbornProbe {
    clone_guid: DatasetGuid,
}

impl DatasetReader for StubbornProbe {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset != CLONE {
            return Err(ReadFailure {
                said: String::from("no such dataset"),
                errno: Some(libc::ENOENT),
            });
        }
        let value: u64 = self.clone_guid.file_name().parse().unwrap_or(0);
        return Ok(DatasetIdentity {
            stats: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::the_stats(
                value,
                false,
                CLONE_CREATETXG,
                0,
                "",
            ),
            properties: monochromatic_zfs_request_to_openzfs_kernel_device::NvList::new(),
        });
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Ok(None);
    }
}

/// A probe that refuses every read.
struct UnreadableProbe;

impl DatasetReader for UnreadableProbe {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        return Err(ReadFailure {
            said: format!("`{dataset}` cannot be read"),
            errno: Some(libc::EACCES),
        });
    }

    fn next_child(
        &self,
        parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Err(format!("`{parent}` cannot be listed"));
    }
}

/// A head device that answers success.
struct SucceedingHead;

impl crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_head_destroy::DatasetDestroyDevice
    for SucceedingHead
{
    fn destroy_the_dataset(
        &self,
        _name: &str,
    ) -> Result<
        Option<monochromatic_zfs_request_to_openzfs_kernel_device::NvList>,
        monochromatic_zfs_request_to_openzfs_kernel_device::DeviceError,
    > {
        return Ok(None);
    }
}

/// A head device that refuses its one request with `EBUSY`.
struct RefusingHead {
    refuses: RefCell<usize>,
}

impl crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_head_destroy::DatasetDestroyDevice
    for RefusingHead
{
    fn destroy_the_dataset(
        &self,
        name: &str,
    ) -> Result<
        Option<monochromatic_zfs_request_to_openzfs_kernel_device::NvList>,
        monochromatic_zfs_request_to_openzfs_kernel_device::DeviceError,
    > {
        *self.refuses.borrow_mut() += 1;
        return Err(
            monochromatic_zfs_request_to_openzfs_kernel_device::DeviceError::Request {
                source: monochromatic_zfs_request_to_openzfs_kernel_device::Error::Call {
                    operation:
                        monochromatic_zfs_request_to_openzfs_kernel_device::Operation::Destroy,
                    target: String::from(name),
                    errno: libc::EBUSY,
                },
            },
        );
    }
}

/// What:
///  A probe that answers one clone's name with another object's GUID,
///  which is a clone destroyed and made again under the same name.
/// Why:
///  A name cannot be reused while the dataset holding it stands,
///  so this state is a name made again after the plan's proof,
///  and the destroy names the clone and not the GUID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const probe = { identity: (name) => name === CLONE ? otherGuid : ENOENT };
/// ```
struct ASwappedName {
    /// The GUID the name answers now.
    holds: DatasetGuid,
}

impl DatasetReader for ASwappedName {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if dataset != CLONE {
            return Err(ReadFailure {
                said: String::from("no such dataset"),
                errno: Some(libc::ENOENT),
            });
        }
        let value: u64 = self.holds.file_name().parse().unwrap_or(0);
        return Ok(DatasetIdentity {
            stats: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::the_stats(
                value,
                false,
                CLONE_CREATETXG,
                0,
                "",
            ),
            properties: monochromatic_zfs_request_to_openzfs_kernel_device::NvList::new(),
        });
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return Ok(None);
    }
}

/// What:
///  A name that answers another GUID before an ask is never destroyed,
///  and the stop names both GUIDs.
/// Why:
///  The destroy names the clone and not the GUID,
///  and the act's own waits stand between the plan's proof and the ask,
///  so a dataset made under that name in between would be destroyed by a plan that never named it
///  (the alpha.58 read's finding 11).
#[test]
fn a_name_that_answers_another_guid_before_an_ask_is_not_destroyed() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-name-swapped",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (folder, mut plan) = an_entered(&fixture, &pool);
    // What: the GUID the name answers now, which is another object's.
    // Why:  a value the plan's own GUID is compared against must differ from it for the state to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const other = DatasetGuid.parse('4815162342109876543');
    // ```
    let other: DatasetGuid = DatasetGuid::parse("4815162342109876543")
        .expect("a canonical GUID that is not this clone's");
    assert_ne!(
        other,
        fixture.recorded().clone_guid,
        "the control's other GUID is not the clone's"
    );
    let probe: ASwappedName = ASwappedName {
        holds: other,
    };
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::new(Cell::new(false)),
    );
    let sleep = |_period: std::time::Duration| {};
    let stop = destroy_the_head(&mut HeadDestroyRequest {
        plan: &mut plan,
        folder: &folder,
        slot: fixture.recorded().slot.as_str(),
        probe: &probe,
        device: &head,
        wait: A_CONTROLS_RELEASE_WAIT,
        pause: A_CONTROLS_ASK_PAUSE,
        sleep: &sleep,
    })
    .expect_err("a name that holds another object stops the removal");
    assert_eq!(
        head.sent.borrow().len(),
        0,
        "no destroy was sent to a name that holds another object"
    );
    match stop {
        RemovalStop::TheCloneNameWasReused {
            recorded_guid,
            live_guid,
            ..
        } => {
            assert_eq!(recorded_guid, fixture.recorded().clone_guid.file_name());
            assert_eq!(live_guid, other.file_name());
        }
        other_stop => panic!("the reused name is the stop, not {other_stop:?}"),
    }
}

/// What:
///  A full disk the second plan write of one head destroy meets,
///  and the count of the writes it saw before it.
/// Why:
///  The write this control is about stands after the absence proof,
///  and no fixture folder gives a write the filesystem refuses,
///  so this arms the seam a publish already offers a control
///  (`private_storage`'s `AFTER_THE_STAGING_FILE_IS_WRITTEN`),
///  which is the point a full disk ends a rewrite at.
///  The first write is the `requested` line the step must land before it asks for the destroy,
///  so that one is let through and the next is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterTheStagingFileIsWritten = () => { writes++; return writes === 1 ? undefined : new IOException('ENOSPC'); };
/// ```
fn the_second_plan_write_meets_a_full_disk(writes: Rc<Cell<usize>>) {
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(move || {
            let seen: usize = writes.get();
            writes.set(seen + 1);
            if seen == 0 {
                return Ok(());
            }
            return Err(std::io::Error::from_raw_os_error(libc::ENOSPC));
        }));
    });
}

/// What:
///  The seam above taken away again,
///  so no write after this control meets it.
/// Why:
///  The seam is this thread's own,
///  and leaving it armed would fail the next write this test made rather than the state it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterTheStagingFileIsWritten = undefined;
/// ```
fn no_plan_write_is_refused() {
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = None;
    });
}

/// What:
///  A plan write the filesystem refuses after the pool proved the clone gone says the clone is destroyed and
///  unmounted,
///  names the slot and the way back,
///  and never says the clone stands.
/// Why:
///  The write that records the head's `gone` word is the last step of the clone's destruction,
///  and the sentence it printed named "the clone stands",
///  which sends a person to look for work in a dataset that no longer exists
///  (finding L1 of the second-pass read of `0.6.1-alpha.67`,
///  of 2026-12-07,
///  at its sites 5 with `Gone` and 6).
///  The refusal is also read as a write and not as a read:
///  the operating system's own error is what the person mends,
///  and a later release's grammar decides nothing about it
///  (finding L2 of the same read).
#[test]
fn a_plan_write_that_refuses_after_the_pool_proved_the_clone_gone_says_the_clone_is_gone() {
    let fixture =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture::healthy(
            "head-gone-plan-refused",
        );
    let pool: ScriptedPool = fixture.healthy_pool();
    let (folder, mut plan) = an_entered(&fixture, &pool);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    // What: a pool that answers the clone by its own GUID until the destroy is taken, and nothing afterwards.
    // Why:  the absence proof is what makes the head's word `gone`, and only the device can hide the clone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const probe = { pool: theChecksPool(), hidden };
    // ```
    let probe: EpochProbe = EpochProbe {
        pool: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::the_checks_pool(),
        hidden: Rc::clone(&hidden),
    };
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        fixture.recorded().clone_guid,
        Rc::clone(&hidden),
    );
    let writes: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    the_second_plan_write_meets_a_full_disk(Rc::clone(&writes));
    let sleep = |_period: std::time::Duration| {};
    let stop: RemovalStop = destroy_the_head(&mut HeadDestroyRequest {
        plan: &mut plan,
        folder: &folder,
        slot: fixture.recorded().slot.as_str(),
        probe: &probe,
        device: &head,
        wait: A_CONTROLS_RELEASE_WAIT,
        pause: A_CONTROLS_ASK_PAUSE,
        sleep: &sleep,
    })
    .expect_err("the write that records the head's word refuses");
    no_plan_write_is_refused();
    assert_eq!(
        writes.get(),
        2,
        "the `requested` line landed and the write after the proof is the one that refused"
    );
    // What: the binding the entry wrote, held so the slot it names outlives the sentence this control reads.
    // Why:  `fixture.recorded()` answers a value, and a borrow of its field would not outlive the statement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = fixture.recorded(); const slot = recorded.slot;
    // ```
    let recorded: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::RecordedBinding =
        fixture.recorded();
    let slot: &str = recorded.slot.as_str();
    let said: String = stop.message();
    let expected: Vec<String> = vec![
        String::from("unmounted the clone from its slot"),
        format!("`{slot}`"),
        String::from("The pool has proved the clone destroyed"),
        String::from("Ways forward:"),
        String::from("could not be written"),
    ];
    for part in expected {
        assert!(
            said.contains(part.as_str()),
            "the sentence says {part:?}: {said}"
        );
    }
    assert!(
        !said.contains("the clone stands"),
        "a clone the pool proved gone never stands in the sentence: {said}"
    );
    assert!(
        !said.contains("could not be read"),
        "a write the filesystem refused is not worded as a failed read: {said}"
    );
    assert!(
        !said.contains("a later release that knows a newer grammar"),
        "the newer grammar a later release has is said of a read alone: {said}"
    );
    let filed: DestructionPlan = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("the plan the `requested` line wrote still reads");
    assert_eq!(
        filed.head,
        HeadWord::Requested,
        "the file holds the word the landed write made, which the next removal proves again"
    );
}
