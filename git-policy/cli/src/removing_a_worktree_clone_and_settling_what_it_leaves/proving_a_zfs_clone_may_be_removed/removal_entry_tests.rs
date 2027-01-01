//! What:
//!  The controls of the entry's one order:
//!  a healthy removal that writes its plan and prints its loss,
//!  each refusal that stops it before the unmount is asked,
//!  an answer that does not prove the unmount,
//!  a plan that already stands,
//!  and the stop of an unmount the slot refuses after the act ended a holder,
//!  which prints the lock two forces deleted and the process the act ended.
//! Why:
//!  The design's order is the whole guarantee:
//!  the proof refuses before anything is written,
//!  the intent and the unmount come before the plan,
//!  and the plan is the last thing the entry writes
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//! section 3).
//!  A control that asserts only the refusal would not show which step it refused at,
//!  so each one also asserts that the unmount was never asked and that no plan exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entered = enterTheRemoval(entry, pool, unmount, clock);
//! expect(entered.plan.head).toBe('present');
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::{
    CALLER_PROPERTY,
    FORCE_PROPERTY,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::TheForcedArmThisBuildHas;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::{
    check_the_folder,
    read_an_existing_plan,
    read_the_plan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::RemovalClock;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    AStagingFolderAControlAnswers,
    ScriptedForcedArm,
    ScriptedHolders,
    a_scan_with_a_holder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::{
    EnteredRemoval,
    EnteringTheRemoval,
    RemovalEntry,
    enter_the_removal,
    enter_the_removal_with_force,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    ORIGIN_CREATETXG,
    ORIGIN_SNAPSHOT,
    ORIGIN_SNAPSHOT_GUID,
    OWN_CREATETXG,
    OWN_GUID,
    OWN_SNAPSHOT,
    RemovalFixture,
    SANOID_SNAPSHOT,
    SLOT,
    ScriptedPool,
    an_object,
    guid,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::RecordedBinding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatThePlanCouldNotDo,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    NvList,
};
use std::cell::RefCell;
use std::path::PathBuf;

/// The run nonce every control's plan carries.
const RUN_NONCE: &str = "00112233445566778899aabbccddeeff";

/// The own name the checkout's origin snapshot travels into a clone under,
/// which is the inherited history item 13 measured.
const INHERITED_SNAPSHOT_OWN_NAME: &str = "origin";

/// The own name the origin-side bookmark of these controls carries.
const ORIGIN_SIDE_BOOKMARK_OWN_NAME: &str = "from-origin";

/// What:
///  `A_PLAN_FOLDER_MODE_THE_CHECK_REFUSES` is a folder mode the removal's own check refuses,
///  which is the `0755` a person's own `mkdir` under the usual umask leaves there.
///  It is written as the four octal permission bits a folder carries `u32`;
///  the sibling would be `u8`,
///  which every `set_mode` call widens anyway,
///  or `u64`,
///  which no mode API takes.
/// Why:
///  The check wants `0700` and a folder this account owns,
///  so a control that hands the removal `0755`,
///  which a person's own `mkdir` under the usual umask leaves,
///  reaches the folder's refusal after the unmount instead of before it.
///  The mode is named rather than typed into the assertion,
///  so a change of the wanted mode moves one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PLAN_FOLDER_MODE_THE_CHECK_REFUSES = 0o755;
/// ```
const A_PLAN_FOLDER_MODE_THE_CHECK_REFUSES: u32 = 0o755;

/// What:
///  The clock a control answers,
///  so the plan's three process facts are the control's and not the test runner's.
/// Why:
///  The owner and the moment are facts about the writing process,
///  and a control that read its own would make the assertion about the runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clock = { run: () => nonce, owner: () => '48213:linux:9481733', started: () => '2026-11-22T18:40:12-05:00' };
/// ```
struct ScriptedClock;

impl RemovalClock for ScriptedClock {
    fn run(&self) -> Result<RequestNonce, RemovalStop> {
        return Ok(RequestNonce::parse(RUN_NONCE).expect("the control's nonce is canonical"));
    }

    fn owner(&self) -> Result<String, RemovalStop> {
        return Ok(String::from("48213:linux:9481733"));
    }

    fn started(&self) -> String {
        return String::from("2026-11-22T18:40:12-05:00");
    }
}

/// What:
///  What one scripted unmount does to the repository while it answers.
/// Why:
///  The design verifies the clone GUID,
/// the underlay identity and the Git registration again after the unmount,
/// so a registration swapped during the request has to stop the plan rather than the destroy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Act = 'answer' | 'swap-the-registration';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
enum Act {
    Answer,
    SwapTheRegistration,
}

/// What:
///  The unmount a control answers,
///  with the count of times it was asked and the operation it was asked for.
/// Why:
///  Every refusal must stop before the unmount is requested,
///  and that is a fact about this seam rather than about the plan folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScriptedUnmount { asked = 0; answer = (intent) => done(intent); }
/// ```
struct ScriptedUnmount {
    asked: RefCell<Vec<MountOperation>>,
    carried: RefCell<Vec<NvList>>,
    refuse: Option<String>,
    act: Act,
    registration: Option<std::path::PathBuf>,
}

impl ScriptedUnmount {
    fn answering() -> ScriptedUnmount {
        return ScriptedUnmount {
            asked: RefCell::new(Vec::new()),
            carried: RefCell::new(Vec::new()),
            refuse: None,
            act: Act::Answer,
            registration: None,
        };
    }

    fn refusing(step: &str) -> ScriptedUnmount {
        return ScriptedUnmount {
            asked: RefCell::new(Vec::new()),
            carried: RefCell::new(Vec::new()),
            refuse: Some(String::from(step)),
            act: Act::Answer,
            registration: None,
        };
    }

    fn swapping_the_registration(registration: &std::path::Path) -> ScriptedUnmount {
        return ScriptedUnmount {
            asked: RefCell::new(Vec::new()),
            carried: RefCell::new(Vec::new()),
            refuse: None,
            act: Act::SwapTheRegistration,
            registration: Some(registration.to_path_buf()),
        };
    }

    fn times_asked(&self) -> usize {
        return self.asked.borrow().len();
    }
}

impl RemovalUnmount for ScriptedUnmount {
    fn request_the_unmount(
        &self,
        intent: &crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountIntent,
        values: &NvList,
        the_pools_answer: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        self.asked.borrow_mut().push(intent.operation);
        self.carried.borrow_mut().push(values.clone());
        if let Some(step) = &self.refuse {
            return Err(RemovalStop::UnmountFailed {
                step: step.clone(),
                said: String::from("the control refused this step"),
            });
        }
        if self.act == Act::SwapTheRegistration {
            let Some(registration) = &self.registration else {
                panic!("the control that swaps a registration names one");
            };
            std::fs::remove_dir_all(registration.as_path()).expect("the registration goes");
            std::fs::create_dir_all(registration.as_path())
                .expect("another registration takes its name");
        }
        return Ok(UnmountAnswer {
            dataset: the_pools_answer,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            outcome: ReceiptOutcome::Done,
            mount_id: None,
            failed_step: None,
            errno: None,
            said: None,
        });
    }
}

/// The entry one fixture makes.
fn entry(fixture: &RemovalFixture) -> RemovalEntry<'_> {
    return RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
}

#[test]
fn a_healthy_removal_writes_the_plan_after_the_unmount_and_prints_its_loss() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-healthy");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal(
        &entry(&fixture),
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect("the healthy removal enters");
    assert_eq!(
        unmount.times_asked(),
        1,
        "the protection asked for the unmount exactly once"
    );
    assert_eq!(unmount.asked.borrow()[0], MountOperation::Unmount);
    assert_eq!(entered.plan.head, HeadWord::Present);
    assert_eq!(entered.plan.attempts.len(), 2);
    for line in &entered.plan.attempts {
        assert_eq!(line.attempt, 0);
        assert_eq!(line.outcome, SnapshotOutcome::Planned);
    }
    assert_eq!(entered.plan.facts.clone_dataset, CLONE);
    assert_eq!(
        entered.plan.facts.unmount_nonce.as_str(),
        unmount_nonce_of(&entered.plan.facts.unmount_nonce)
    );
    assert_eq!(entered.plan.facts.owner, "48213:linux:9481733");
    let read_back =
        read_the_plan(fixture.common(), guid(CLONE_GUID)).expect("the written plan reads back");
    assert_eq!(
        read_back, entered.plan,
        "the file holds the plan the entry returns"
    );
    let lost: String = entered.lost.text();
    assert!(
        lost.contains(&format!("{CLONE}@worktree-own")),
        "the loss names the own snapshot: {lost}"
    );
    assert!(
        lost.contains(&format!("{CLONE}@sanoid-hourly")),
        "the loss names the sanoid snapshot: {lost}"
    );
}

/// The nonce one plan carries,
/// which is the one the control's unmount answered.
fn unmount_nonce_of(nonce: &RequestNonce) -> String {
    return String::from(nonce.as_str());
}

#[test]
fn a_refused_lineage_stops_before_the_unmount_is_asked_and_writes_no_plan() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-transferred");
    let mut pool: ScriptedPool = fixture.healthy_pool();
    pool.snapshots.push(an_object(
        EntryKind::Snapshot,
        "earliest",
        ORIGIN_SNAPSHOT_GUID,
        ORIGIN_CREATETXG,
    ));
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    match enter_the_removal(
        &entry(&fixture),
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect_err("a transferred snapshot refuses the removal")
    {
        RemovalStop::TransferredHistory {
            ..
        } => {}
        other => panic!("a transferred snapshot refuses as inherited history, not {other:?}"),
    }
    assert_eq!(
        unmount.times_asked(),
        0,
        "no unmount was requested before the proof passed"
    );
    assert_eq!(fixture.the_plan_folder_holds(), 0, "no plan was written");
}

#[test]
fn a_refused_bookmark_stops_before_the_unmount_and_names_every_refused_one() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-bookmark");
    let mut pool: ScriptedPool = fixture.healthy_pool();
    pool.bookmarks.push(an_object(
        EntryKind::Bookmark,
        "from-a-gone-snapshot",
        42,
        19,
    ));
    pool.bookmarks.push(an_object(
        EntryKind::Bookmark,
        "from-another-gone-snapshot",
        43,
        21,
    ));
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    match enter_the_removal(
        &entry(&fixture),
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect_err("a refused bookmark refuses the removal")
    {
        RemovalStop::BookmarksRefused {
            refused,
            ..
        } => assert_eq!(refused.len(), 2, "every refused bookmark is named"),
        other => panic!("a refused bookmark refuses as one, not {other:?}"),
    }
    assert_eq!(unmount.times_asked(), 0);
    assert_eq!(fixture.the_plan_folder_holds(), 0);
}

/// The name of the one bookmark the count controls' pool holds that nothing explains.
const AN_UNEXPLAINED_BOOKMARK: &str = "from-a-gone-snapshot";
/// The GUID of the snapshot that bookmark was made from,
/// which the control's pool lists in no live snapshot of the clone.
/// The kernel keeps a bookmark whose snapshot it destroyed,
/// which the guest arm meets on a real pool;
/// these two numbers are made up for this script and stand for no program's output,
/// and all the rule needs is a tuple no live snapshot and no plan line carries.
const A_DESTROYED_SNAPSHOTS_GUID: u64 = 42;
/// That snapshot's creation transaction group,
/// made up as its GUID is,
/// because the rule compares the pair and the GUID alone already matches nothing.
const A_DESTROYED_SNAPSHOTS_GROUP: u64 = 19;

/// What:
///  The pool the count controls answer:
///  the fixture's healthy one with one bookmark added,
///  which no live snapshot and no plan line explains.
/// Why:
///  The same pool has to answer the refusal and the pass,
///  so the only thing that differs between those controls is the force count.
fn a_pool_holding_an_unexplained_bookmark(fixture: &RemovalFixture) -> ScriptedPool {
    let mut pool: ScriptedPool = fixture.healthy_pool();
    pool.bookmarks.push(an_object(
        EntryKind::Bookmark,
        AN_UNEXPLAINED_BOOKMARK,
        A_DESTROYED_SNAPSHOTS_GUID,
        A_DESTROYED_SNAPSHOTS_GROUP,
    ));
    return pool;
}

/// What:
///  No force and one force refuse at a bookmark nothing explains,
///  and the sentence names the bookmark and the two forces that pass it.
/// Why:
///  The record of 2026-11-28 grades force by whose state a refusal is about:
///  one force passes what the command itself can answer for,
///  and two pass what another person put there,
///  where a bookmark nothing explains is what a person put there by hand
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "One force refuses at a bookmark nothing explains").
///  Before this control one force waived the rule and destroyed the bookmark with the clone,
///  without a word.
#[test]
fn a_bookmark_nothing_explains_refuses_no_force_and_one_and_names_the_two_that_pass_it() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-bookmark-count");
    let pool: ScriptedPool = a_pool_holding_an_unexplained_bookmark(&fixture);
    for count in [0, 1] {
        let unmount: ScriptedUnmount = ScriptedUnmount::answering();
        let stop: RemovalStop = enter_the_removal_with_force(&EnteringTheRemoval {
            entry: &entry(&fixture),
            reads: &pool,
            unmount: &unmount,
            staging: &AStagingFolderAControlAnswers::making_nothing(),
            clock: &ScriptedClock,
            force: RemovalForce::of_count(count),
            forced_before: ForcedActs::nothing(),
            holders: None,
            forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        })
        .expect_err("a bookmark nothing explains refuses the removal below two forces");
        match &stop {
            RemovalStop::BookmarksRefused {
                clone,
                refused,
            } => {
                assert_eq!(clone, CLONE);
                assert_eq!(
                    refused.len(),
                    1,
                    "the one bookmark nothing explains is the one refused"
                );
                assert_eq!(
                    refused[0].name,
                    format!("{CLONE}#{AN_UNEXPLAINED_BOOKMARK}")
                );
            }
            other => panic!("a bookmark nothing explains refuses as that, not {other:?}"),
        }
        let sentence: String = stop.message();
        assert!(
            sentence.contains(&format!("`{CLONE}#{AN_UNEXPLAINED_BOOKMARK}`")),
            "the refusal names the bookmark that nothing explains: {sentence}"
        );
        assert!(
            sentence.contains("--force --force"),
            "the refusal names the two forces that pass it: {sentence}"
        );
        assert!(
            sentence.contains("zfs destroy"),
            "the refusal still names a person's own destroy of a bookmark: {sentence}"
        );
        assert_eq!(
            unmount.times_asked(),
            0,
            "nothing was unmounted under {count} force(s)"
        );
        assert_eq!(
            fixture.the_plan_folder_holds(),
            0,
            "no plan was written under {count} force(s)"
        );
    }
}

/// What:
///  Two forces pass a bookmark nothing explains,
///  the removal goes on to write its plan,
///  and the loss it prints names the bookmark and says it goes with the clone's head.
/// Why:
///  The record keeps two forces as the count that passes what another person put there,
///  and asks that such a removal say which bookmarks went with the clone
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "One force refuses at a bookmark nothing explains").
#[test]
fn two_forces_pass_a_bookmark_nothing_explains_and_the_loss_names_it() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-bookmark-two-forces");
    let pool: ScriptedPool = a_pool_holding_an_unexplained_bookmark(&fixture);
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect("two forces pass a bookmark nothing explains");
    assert_eq!(
        unmount.times_asked(),
        1,
        "the removal went on and asked for its unmount"
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        1,
        "the removal went on and wrote its plan"
    );
    let loss: String = entered.lost.text();
    assert!(
        loss.contains(&format!(
            "bookmark {CLONE}#{AN_UNEXPLAINED_BOOKMARK}, which goes with the clone's head and cannot be restored"
        )),
        "the loss names the bookmark that goes with the head: {loss}"
    );
}

/// What:
///  A destruction plan standing beside a bookmark nothing explains:
///  the entry refuses at the plan under one force and under two,
///  and the same pool with that plan taken away reaches the bookmark rule,
///  where one force refuses at the bookmark and two pass it.
/// Why:
///  The removal lineage guest arm's first scene leaves its plan standing for the scene after it,
///  and that scene met `APlanStands` before it read a bookmark (issue 6722).
///  The order reads the plan before it enters and adopts one that stands
///  (`removal_resume::start_the_removal_with_force`),
///  so a fresh entry meets a plan that stands only where its caller skipped that read,
///  and the rule a fresh entry reaches is the rule with no plan standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantAPlan(); expect(enter(1)).toBe('a-plan-stands'); expect(enter(2)).toBe('a-plan-stands');
/// takeThePlanAway(); expect(enter(1)).toBe('bookmarks-refused'); expect(enter(2).lost).toContain(bookmark);
/// ```
#[test]
fn a_standing_plan_beside_a_bookmark_nothing_explains_refuses_before_the_rule_and_the_rule_is_reached_without_it()
 {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-bookmark-under-a-plan");
    let pool: ScriptedPool = a_pool_holding_an_unexplained_bookmark(&fixture);
    let recorded: RecordedBinding = fixture.recorded();
    let plan: PathBuf = fixture.plant_a_plan(
        HeadWord::Present,
        vec![fixture.a_line_of_the_plan(
            OWN_SNAPSHOT,
            OWN_GUID,
            OWN_CREATETXG,
            0,
            SnapshotOutcome::Planned,
        )],
    );
    for count in [1_usize, 2] {
        let unmount: ScriptedUnmount = ScriptedUnmount::answering();
        match enter_the_removal_with_force(&EnteringTheRemoval {
            entry: &entry(&fixture),
            reads: &pool,
            unmount: &unmount,
            staging: &AStagingFolderAControlAnswers::making_nothing(),
            clock: &ScriptedClock,
            force: RemovalForce::of_count(count),
            forced_before: ForcedActs::nothing(),
            holders: None,
            forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        })
        .expect_err("a plan that stands stops the entry before the bookmark rule, at every count")
        {
            RemovalStop::APlanStands {
                slot,
                path,
            } => {
                assert_eq!(slot, SLOT);
                assert_eq!(path, plan, "the refusal names the plan that stands");
            }
            other => panic!("a plan that stands is named, not {other:?}"),
        }
        assert_eq!(
            unmount.times_asked(),
            0,
            "nothing was unmounted under {count} force(s) beside a plan that stands"
        );
    }
    // What: the plan taken away, which is the state a fresh entry's caller leaves when no removal wrote one.
    // Why:  the rule this control is about is the one the entry reads after the plan's own read, so the second half
    //       asks the same pool with no plan standing.
    std::fs::remove_file(plan.as_path()).expect("the planted plan goes");
    assert!(
        read_an_existing_plan(fixture.common(), recorded.clone_guid)
            .expect("the plans folder reads")
            .is_none(),
        "no plan stands for the fresh entries below"
    );
    let one: ScriptedUnmount = ScriptedUnmount::answering();
    let stop: RemovalStop = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &one,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(1),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect_err("one force refuses at a bookmark nothing explains");
    match &stop {
        RemovalStop::BookmarksRefused {
            clone,
            refused,
        } => {
            assert_eq!(clone, CLONE);
            assert_eq!(
                refused.len(),
                1,
                "the one bookmark nothing explains is refused"
            );
            assert_eq!(
                refused[0].name,
                format!("{CLONE}#{AN_UNEXPLAINED_BOOKMARK}")
            );
        }
        other => panic!("one force refuses at the bookmark rule, not {other:?}"),
    }
    assert!(
        stop.message().contains("--force --force"),
        "the refusal names the two forces that pass it: {}",
        stop.message()
    );
    assert_eq!(one.times_asked(), 0, "the refusal came before the unmount");
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "the refusal wrote no plan"
    );
    let two: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &two,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect("two forces pass a bookmark nothing explains with no plan standing");
    assert_eq!(
        two.times_asked(),
        1,
        "the removal went on and asked for its unmount"
    );
    let loss: String = entered.lost.text();
    assert!(
        loss.contains(&format!("bookmark {CLONE}#{AN_UNEXPLAINED_BOOKMARK}")),
        "the loss names the bookmark that goes with the clone's head: {loss}"
    );
}

#[test]
fn an_unmount_that_is_not_proved_stops_before_the_plan_is_written() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-unmount");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount = ScriptedUnmount::refusing("unmount");
    match enter_the_removal(
        &entry(&fixture),
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect_err("a refused unmount stops the removal")
    {
        RemovalStop::UnmountFailed {
            step,
            ..
        } => assert_eq!(step, "unmount"),
        other => panic!("a refused unmount stops as an unmount failure, not {other:?}"),
    }
    assert_eq!(unmount.times_asked(), 1);
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "the plan is written only after the unmount is proved"
    );
}

#[test]
fn a_registration_swapped_during_the_unmount_stops_the_plan() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-registration-swapped");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount =
        ScriptedUnmount::swapping_the_registration(fixture.registration.as_path());
    match enter_the_removal(
        &entry(&fixture),
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect_err("a registration swapped during the unmount stops the removal")
    {
        // What: the identity refusal, carried inside the clause that says this removal had already unmounted the clone
        //       from its slot.
        // Why:  the registration is proved a second time after the unmount was answered, so the stop a person reads
        //  says what refused and where the clone is, and the clause is the one finding L3 of the second-pass read of
        //  `0.6.1-alpha.67` (of 2026-12-07) asks for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(stop).toEqual({ kind: 'the-clone-is-unmounted-before-this-stop', slot: SLOT, then: { kind: 'identity-differs', field: 'registrationIdentity' } });
        // ```
        RemovalStop::TheCloneIsUnmountedBeforeThisStop {
            slot,
            then,
        } => {
            assert_eq!(slot, SLOT, "the clause names the slot the clone left");
            match *then {
                RemovalStop::IdentityDiffers {
                    field,
                    ..
                } => assert_eq!(field, "registrationIdentity"),
                other => panic!("a swapped registration stops on its identity, not {other:?}"),
            }
        }
        other => panic!("a swapped registration stops on its identity, not {other:?}"),
    }
    assert_eq!(
        unmount.times_asked(),
        1,
        "the swap happened inside the one unmount request"
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no plan was written for a registration that is not the recorded one"
    );
}

#[test]
fn a_plan_already_standing_is_named_and_left() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-standing-plan");
    let pool: ScriptedPool = fixture.healthy_pool();
    let first: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal(
        &entry(&fixture),
        &pool,
        &first,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect("the first run writes its plan");
    let second: ScriptedUnmount = ScriptedUnmount::answering();
    match enter_the_removal(
        &entry(&fixture),
        &pool,
        &second,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect_err("a standing plan stops this entry")
    {
        RemovalStop::APlanStands {
            slot,
            path,
        } => {
            assert_eq!(slot, SLOT);
            assert_eq!(path, entered.plan_path);
        }
        other => panic!("a standing plan is named, not {other:?}"),
    }
    assert_eq!(
        second.times_asked(),
        0,
        "the resumed removal's path is later steps', and no second unmount was asked"
    );
}

#[test]
fn a_binding_that_is_not_there_stops_before_anything_is_read_from_the_pool() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-no-binding");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    match enter_the_removal(
        &RemovalEntry {
            common_dir: fixture.common(),
            slot: "no-such-slot",
        },
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect_err("an absent binding stops the removal")
    {
        RemovalStop::NoBinding {
            slot,
            ..
        } => assert_eq!(slot, "no-such-slot"),
        other => panic!("an absent binding stops as absent, not {other:?}"),
    }
    assert_eq!(unmount.times_asked(), 0);
    assert_eq!(fixture.the_plan_folder_holds(), 0);
}

#[test]
fn a_registration_of_another_identity_stops_the_removal_before_the_pool() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-registration");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    std::fs::remove_dir_all(fixture.registration.as_path()).expect("the registration goes");
    std::fs::create_dir_all(fixture.registration.as_path())
        .expect("another registration takes its name");
    match enter_the_removal(
        &entry(&fixture),
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect_err("another worktree's registration stops the removal")
    {
        RemovalStop::IdentityDiffers {
            field,
            ..
        } => assert_eq!(field, "registrationIdentity"),
        other => panic!("another registration stops as an identity difference, not {other:?}"),
    }
    assert_eq!(unmount.times_asked(), 0);
    assert_eq!(fixture.the_plan_folder_holds(), 0, "no plan was written");
}

/// What:
///  A lock whose words are not this add's refuses the removal with no force and with one,
///  naming two forces and `git worktree unlock <slot>`,
///  and two forces delete the lock file and then enter the removal.
/// Why:
///  The owner answered on 2026-11-28 that two forces pass a person's lock by
///  deleting the lock file and then running the removal,
///  and that one force refuses there naming two forces
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "Two forces at a person's lock" and "One force").
#[test]
fn a_persons_lock_refuses_one_force_and_two_delete_it() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-persons-lock");
    let pool: ScriptedPool = fixture.healthy_pool();
    let lock: PathBuf = fixture.registration.join("locked");
    std::fs::write(lock.as_path(), b"a person's words\n").expect("the person's lock writes");
    for count in [0, 1] {
        let unmount: ScriptedUnmount = ScriptedUnmount::answering();
        let stop: RemovalStop = enter_the_removal_with_force(&EnteringTheRemoval {
            entry: &entry(&fixture),
            reads: &pool,
            unmount: &unmount,
            staging: &AStagingFolderAControlAnswers::making_nothing(),
            clock: &ScriptedClock,
            force: RemovalForce::of_count(count),
            forced_before: ForcedActs::nothing(),
            holders: None,
            forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        })
        .expect_err("a person's lock refuses the removal until two forces are given");
        match &stop {
            RemovalStop::TheLocksWordsAreNotThisAdds {
                cause,
                ..
            } => assert!(cause.contains("a person's words"), "{cause}"),
            other => panic!("a person's lock is the lock refusal, not {other:?}"),
        }
        assert_eq!(
            unmount.times_asked(),
            0,
            "nothing was unmounted before the lock was answered"
        );
        let sentence: String = stop.message();
        assert!(
            sentence.contains("--force --force"),
            "the refusal names two forces: {sentence}"
        );
        assert!(
            sentence.contains("git worktree unlock"),
            "the refusal names Git's own unlock: {sentence}"
        );
        assert_eq!(
            fixture.the_plan_folder_holds(),
            0,
            "no plan was written under {count} force(s)"
        );
    }
    assert!(lock.exists(), "no force deleted the person's lock");
    let forced_unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &forced_unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect("two forces delete the person's lock and enter the removal");
    assert!(!lock.exists(), "two forces deleted the person's lock");
    assert!(
        entered
            .forced
            .lines
            .iter()
            .any(|line| return line.contains("deleted the lock")),
        "{:?}",
        entered.forced
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        1,
        "the removal went on and wrote its plan"
    );
}

/// What:
///  A clone the pool answers with another GUID refuses one force,
///  naming two forces and both GUIDs,
///  and two forces destroy the dataset the record names from the pool's own list,
///  reporting both GUIDs.
/// Why:
///  The owner answered on 2026-11-28 that two forces destroy
///  "the dataset the slot's record names even when the pool's answer does not match the record",
///  and that the report is what a person can read afterwards
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "How far force reaches").
#[test]
fn a_clone_the_pool_answers_with_another_guid_refuses_one_force_and_two_destroy_it() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-unprovable-clone");
    let answered: u64 = CLONE_GUID + 1;
    let pool: ScriptedPool = fixture.healthy_pool().with(
        CLONE,
        DatasetIdentity {
            stats: the_stats(answered, false, 4, 0, ORIGIN_SNAPSHOT),
            properties: NvList::new(),
        },
    );
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let stop: RemovalStop = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(1),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect_err("one force does not pass a clone the wrapper cannot prove");
    match &stop {
        RemovalStop::TheCloneCannotBeProved {
            recorded_guid,
            answered_guid,
            ..
        } => {
            assert_eq!(recorded_guid, &CLONE_GUID.to_string());
            assert_eq!(
                answered_guid.as_deref(),
                Some(answered.to_string().as_str())
            );
        }
        other => panic!("an unprovable clone refuses as that, not {other:?}"),
    }
    assert!(
        stop.message().contains("--force --force"),
        "the refusal names two forces: {}",
        stop.message()
    );
    assert_eq!(unmount.times_asked(), 0, "nothing was unmounted");
    assert_eq!(fixture.the_plan_folder_holds(), 0, "no plan was written");
    let forced_unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &forced_unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect("two forces destroy the dataset the record names");
    assert_eq!(
        entered.plan.facts.clone_guid.file_name(),
        answered.to_string(),
        "the plan records the identity the pool answered"
    );
    assert_eq!(
        entered.plan.attempts.len(),
        2,
        "the plan holds every snapshot of the pool's own list"
    );
    assert_eq!(
        entered.forced.recorded_guid.as_deref(),
        Some(CLONE_GUID.to_string().as_str())
    );
    assert_eq!(
        entered.forced.answered_guid.as_deref(),
        Some(answered.to_string().as_str())
    );
    assert!(
        entered
            .forced
            .lines
            .iter()
            .any(|line| return line.contains("Nothing proves which clone that dataset was")),
        "{:?}",
        entered.forced
    );
}

/// What:
///  A snapshot the clone inherited from the checkout refuses a removal at two forces,
///  and the refusal names that snapshot and its transaction group,
///  so the removal is never planned around it.
/// Why:
///  The record keeps "the four proof checks the forced removal still runs" under two forces,
///  and the first of them is history transferred to another clone
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "Three guards stay under two forces").
///  A forced removal replaces a lineage proof that failed with the pool's own answer,
///  and that answer is still judged:
///  a snapshot made at or before the clone itself is the checkout's history,
///  and destroying it deletes a snapshot the checkout still depends on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = enterTheRemovalWithForce({ reads: poolWithInheritedSnapshot(), force: 2 });
/// expect(stop.kind).toBe('transferred-history');
/// expect(stop.snapshot).toBe('tank/wt/fix-flaky-test@origin');
/// ```
#[test]
fn two_forces_refuse_the_snapshot_a_clone_inherited_and_name_it() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-forced-inherited");
    let answered: u64 = CLONE_GUID + 1;
    let mut pool: ScriptedPool = fixture.healthy_pool().with(
        CLONE,
        DatasetIdentity {
            stats: the_stats(answered, false, CLONE_CREATETXG, 0, ORIGIN_SNAPSHOT),
            properties: NvList::new(),
        },
    );
    // A promoted clone lists the checkout's own origin snapshot as its own, with that snapshot's tuple unchanged.
    pool.snapshots.push(an_object(
        EntryKind::Snapshot,
        INHERITED_SNAPSHOT_OWN_NAME,
        ORIGIN_SNAPSHOT_GUID,
        ORIGIN_CREATETXG,
    ));
    let inherited: String = format!("{CLONE}@{INHERITED_SNAPSHOT_OWN_NAME}");
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let stop: RemovalStop = match enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    }) {
        Ok(entered) => panic!(
            "two forces planned `{inherited}` for destruction rather than refusing the history the clone inherited: {:?}",
            entered.plan.named_snapshots()
        ),
        Err(stop) => stop,
    };
    match &stop {
        RemovalStop::TransferredHistory {
            snapshot,
            createtxg,
            clone_createtxg,
            ..
        } => {
            assert_eq!(
                snapshot, &inherited,
                "the refusal names the snapshot the clone inherited"
            );
            assert_eq!(*createtxg, ORIGIN_CREATETXG);
            assert_eq!(*clone_createtxg, CLONE_CREATETXG);
        }
        other => panic!("an inherited snapshot refuses as inherited history, not {other:?}"),
    }
    let sentence: String = stop.message();
    assert!(
        sentence.contains("inherited"),
        "the sentence says the snapshot is inherited history: {sentence}"
    );
    assert_eq!(unmount.times_asked(), 0, "nothing was unmounted");
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no plan was written for a clone that inherited history"
    );
}

/// What:
///  An object the origin-side inventory recorded refuses a removal at two forces,
///  and the refusal names that object and its GUID,
///  so the removal is never planned around it.
/// Why:
///  The second of the four proof checks the record keeps under two forces is a hit on the origin side,
///  and item 13 measured a bookmark travelling into a clone with its tuple unchanged,
///  so a bookmark is the object a comparison that read only snapshots would miss.
///  The transaction group alone does not refuse a bookmark:
///  the group rule is about snapshots,
///  and the origin-side GUID is what tells this bookmark from the clone's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = enterTheRemovalWithForce({ reads: poolWithAnOriginSideBookmark(), force: 2 });
/// expect(stop.kind).toBe('origin-side-hit');
/// expect(stop.name).toBe('tank/wt/fix-flaky-test#from-origin');
/// ```
#[test]
fn two_forces_refuse_an_object_the_origin_side_recorded_and_name_it() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-forced-origin-side");
    let answered: u64 = CLONE_GUID + 1;
    let mut pool: ScriptedPool = fixture.healthy_pool().with(
        CLONE,
        DatasetIdentity {
            stats: the_stats(answered, false, CLONE_CREATETXG, 0, ORIGIN_SNAPSHOT),
            properties: NvList::new(),
        },
    );
    // Item 13's transferred bookmark: the clone carries the origin snapshot's GUID and its group.
    pool.bookmarks.push(an_object(
        EntryKind::Bookmark,
        ORIGIN_SIDE_BOOKMARK_OWN_NAME,
        ORIGIN_SNAPSHOT_GUID,
        ORIGIN_CREATETXG,
    ));
    let hit: String = format!("{CLONE}#{ORIGIN_SIDE_BOOKMARK_OWN_NAME}");
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let stop: RemovalStop = match enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    }) {
        Ok(entered) => panic!(
            "two forces planned the removal around `{hit}`, which the origin-side inventory records: {:?}",
            entered.plan.named_snapshots()
        ),
        Err(stop) => stop,
    };
    match &stop {
        RemovalStop::OriginSideHit {
            kind,
            name,
            guid: carried_guid,
        } => {
            assert_eq!(*kind, EntryKind::Bookmark);
            assert_eq!(name, &hit, "the refusal names the object that travelled");
            assert_eq!(carried_guid, &guid(ORIGIN_SNAPSHOT_GUID));
        }
        other => panic!("an origin-side object refuses as one, not {other:?}"),
    }
    let sentence: String = stop.message();
    assert!(
        sentence.contains("origin-side inventory"),
        "the sentence names the record the object was found in: {sentence}"
    );
    assert_eq!(unmount.times_asked(), 0, "nothing was unmounted");
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no plan was written for a clone that carries the origin side's object"
    );
}

/// What:
///  A clone the wrapper cannot prove still goes at two forces when the pool's
///  own list holds nothing the clone inherited,
///  and the removal says what it destroyed.
/// Why:
///  The same record keeps what two forces pass:
///  "two forces pass ... an unprovable clone ... and still refuse at these three"
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "Three guards stay under two forces").
///  So the two readings this round adds are ones the pool's own answer can pass:
///  they judge the list,
///  and a list holding only the snapshots the clone made itself is destroyed as the owner answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entered = enterTheRemovalWithForce({ reads: poolOfTheClonesOwnSnapshots(), force: 2 });
/// expect(entered.plan.attempts.length).toBe(pool.snapshots.length);
/// expect(entered.lost.text()).toContain('tank/wt/fix-flaky-test@worktree-own');
/// ```
#[test]
fn two_forces_still_destroy_a_clone_they_cannot_prove_that_inherited_nothing() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-forced-own-only");
    let answered: u64 = CLONE_GUID + 1;
    let pool: ScriptedPool = fixture.healthy_pool().with(
        CLONE,
        DatasetIdentity {
            stats: the_stats(answered, false, CLONE_CREATETXG, 0, ORIGIN_SNAPSHOT),
            properties: NvList::new(),
        },
    );
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect("two forces destroy a clone that inherited nothing");
    assert_eq!(
        entered.plan.facts.clone_guid.file_name(),
        answered.to_string(),
        "the plan records the identity the pool answered"
    );
    assert_eq!(
        entered.plan.attempts.len(),
        pool.snapshots.len(),
        "the plan holds every snapshot of the pool's own list"
    );
    assert_eq!(
        entered.forced.recorded_guid.as_deref(),
        Some(CLONE_GUID.to_string().as_str())
    );
    assert_eq!(
        entered.forced.answered_guid.as_deref(),
        Some(answered.to_string().as_str())
    );
    let lost: String = entered.lost.text();
    for own in [OWN_SNAPSHOT, SANOID_SNAPSHOT] {
        assert!(
            lost.contains(&format!("{CLONE}@{own}")),
            "the loss names the snapshot the clone made: {lost}"
        );
    }
    assert_eq!(
        fixture.the_plan_folder_holds(),
        1,
        "the removal went on and wrote its plan"
    );
}

/// What:
///  A removal whose act ended a holder and whose slot then refused the unmount
///  prints the lock two forces deleted and the process the act ended,
///  above the sentence of the step that refused.
/// Why:
///  The line of the lock's deletion is the only record that it went,
///  and the closing sentence of an unfinished removal tells the person to find what holds the clone,
///  which may be a process this same command ended
///  (`removal_completion.rs`:
///  "every act of force travels out of the step that made it").
///  The unmount step stands after the endings at both entries,
///  so a stop there must carry `prepared.forced.lines`,
///  the lock's line included
///  (the second-pass read of `0.6.1-alpha.62`,
///  its finding L1).
#[test]
fn an_unmount_the_slot_refuses_after_a_persons_lock_went_prints_the_lock_and_the_ending() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-unmount-after-a-deleted-lock");
    let pool: ScriptedPool = fixture.healthy_pool();
    let lock: PathBuf = fixture.registration.join("locked");
    std::fs::write(lock.as_path(), b"a person's words\n").expect("the person's lock writes");
    // What: the scan the act reads, with one holder in another namespace, and the line its ending answered.
    // Why:  the endings' lines are the part no later command restores, and a control that stated none could not show
    //       that a stop at the unmount keeps them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holders = ScriptedHolders.always(aScanWithAHolder());
    // const ending = 'two forces were given, so this removal ended process 4242 (sleep) …';
    // ```
    let holders: ScriptedHolders = ScriptedHolders::always(a_scan_with_a_holder());
    let ending: String = String::from(
        "two forces were given, so this removal ended process 4242 (sleep) in mount namespace mnt:[4026532001] through an open file (exited-after-the-ask), so the clone it held may unmount",
    );
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_with(vec![ending.clone()]);
    let unmount: ScriptedUnmount = ScriptedUnmount::refusing("the-slot");
    let stop: RemovalStop = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: Some(&holders),
        forced_arm: Some(&arm),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect_err("an unmount the slot refuses stops the removal");
    assert!(
        !lock.exists(),
        "two forces deleted the person's lock before the unmount was asked"
    );
    assert_eq!(
        unmount.times_asked(),
        1,
        "the unmount was asked once, after the endings and before the plan"
    );
    let said: String = stop.message();
    assert!(
        said.contains("deleted the lock at") && said.contains(lock.display().to_string().as_str()),
        "the stop names the lock this removal deleted, by its path: {said}"
    );
    assert!(
        said.contains(ending.as_str()),
        "the stop keeps the line of the process the act ended: {said}"
    );
    assert!(
        said.contains("then this removal stopped:"),
        "the acts come before the step's own sentence: {said}"
    );
    assert!(
        said.contains("did not prove the clone absent"),
        "the step's own sentence is the one a person reads: {said}"
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no plan was written by a removal that stopped at its unmount"
    );
}

/// What:
///  A plan folder the removal's own check refuses,
///  met after a fresh entry unmounted the clone,
///  stops that removal,
///  and the sentence a person reads names the clone unmounted at its slot,
///  says the removal unmounted it,
///  and gives the way on that a slot with no plan allows.
/// Why:
///  The folder and the publish come after the unmount request and its verified answer,
///  so this stop is reached with the clone out of its slot,
///  and the sentence used to say "this removal unmounted nothing and destroyed nothing",
///  which told a person the clone stood where it does not,
///  sent them to work in an underlay the next mount covers,
///  and asked for a run that a removal of an unmounted clone refuses in other words
///  (the second-pass read of 0.6.1-alpha.63;
///  its L1 and Case 1).
#[test]
fn a_stop_of_a_plan_the_removal_could_not_write_names_the_clone_it_unmounted_and_the_way_on() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-plan-write-stop");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let plans: PathBuf = fixture.plan_folder();
    std::fs::create_dir_all(plans.as_path()).expect("the plan folder is made");
    let mut permissions: std::fs::Permissions = std::fs::metadata(plans.as_path())
        .expect("the plan folder's metadata reads")
        .permissions();
    // What: the folder takes the mode the check refuses, and nothing else about the fixture changes.
    // Why:  the control is about the step that refuses, not about a broken repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmod(plans, A_PLAN_FOLDER_MODE_THE_CHECK_REFUSES);
    // ```
    std::os::unix::fs::PermissionsExt::set_mode(
        &mut permissions,
        A_PLAN_FOLDER_MODE_THE_CHECK_REFUSES,
    );
    std::fs::set_permissions(plans.as_path(), permissions).expect("the folder takes that mode");
    let common: std::fs::Metadata =
        std::fs::metadata(fixture.common()).expect("the common directory's metadata reads");
    let owner: u32 = std::os::unix::fs::MetadataExt::uid(&common);
    assert!(
        check_the_folder(plans.as_path(), owner).is_err(),
        "the fixture's plan folder is one the removal's own check refuses"
    );
    let stop: RemovalStop = enter_the_removal(
        &entry(&fixture),
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect_err("a plan folder this removal may not write stops the removal");
    assert_eq!(
        unmount.times_asked(),
        1,
        "the clone was unmounted, and its answer verified, before the plan was written"
    );
    assert!(
        matches!(
            &stop,
            RemovalStop::PlanUnreadable {
                what_the_plan_could_not_do: WhatThePlanCouldNotDo::HaveItsFolderMade,
                ..
            }
        ),
        "the stop is the plan's own folder, not another step: {stop:?}"
    );
    let said: String = stop.message();
    assert!(
        !said.contains("unmounted nothing"),
        "a stop after a verified unmount never says this removal unmounted nothing: {said}"
    );
    assert!(
        said.contains("unmounted the clone from its slot"),
        "the sentence says this removal unmounted the clone: {said}"
    );
    assert!(
        said.contains("no destruction plan stands"),
        "the sentence names the state this entry leaves, a clone out of its slot with no plan: {said}"
    );
    assert!(
        said.contains("mount the clone at its slot again"),
        "no plan stands, so the way back this sentence names is mounting the clone again: {said}"
    );
    assert!(
        !said.contains("cancel-worktree-removal"),
        "no plan stands, so the cancellation command is no way back here: {said}"
    );
}

//region the values a forced removal writes on the clone before its intent

/// What:
///  The two clone-local values a forced removal's intent is written with,
///  read from what the removal handed the unmount it asks.
/// Why:
///  A removal with no force writes neither,
///  one force writes the caller's value alone,
///  and two forces write the force word as well,
///  so the count a person spelled decides what the handler can prove about who asked.
///  The design's order is the caller's value,
///  the force word and then the intent,
///  all under one nonce
///  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
///  A3 and the design's own step list).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { caller, force } = theValuesTheRemovalHanded(unmount);
/// ```
fn the_values_the_removal_handed(unmount: &ScriptedUnmount) -> ValuesHanded {
    let carried = unmount.carried.borrow();
    assert_eq!(
        carried.len(),
        1,
        "the removal asked for its unmount exactly once, so it handed one list of values"
    );
    let list: &NvList = &carried[0];
    let caller: Option<String> = list.get_str(CALLER_PROPERTY).map(String::from);
    let force: Option<String> = list.get_str(FORCE_PROPERTY).map(String::from);
    return ValuesHanded {
        names: list.iter().map(|pair| return pair.name.clone()).collect(),
        caller,
        force,
    };
}

/// What:
///  The values one removal handed its unmount,
///  in the names it wrote and the two values it set.
/// Why:
///  A control reads both the names and the values,
///  because a value under another name reaches no handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ValuesHanded = { names: string[]; caller?: string; force?: string };
/// ```
struct ValuesHanded {
    /// Every clone property the removal set beside its intent,
    /// in wire order.
    names: Vec<String>,
    /// The caller's value,
    /// which a removal of one force and of two writes.
    caller: Option<String>,
    /// The force word,
    /// which only a removal of two forces writes.
    force: Option<String>,
}

/// The field of a caller's value that holds one number,
/// read from the value's own grammar of six colon-separated fields after the version word.
fn a_caller_values_field(
    value: &str,
    index: usize,
) -> String {
    let fields: Vec<&str> = value.split(':').collect();
    assert_eq!(
        fields.len(),
        7,
        "a caller's value is the version word and six fields: {value}"
    );
    return String::from(fields[index]);
}

/// What:
///  A removal spelled with two forces hands its intent the caller's value and the force word,
///  both under the intent's own nonce,
///  and the caller's value names this process and the parent the kernel recorded for it.
/// Why:
///  The handler proves the named process is alive before every signal and every unmount,
///  so the value must name the process that carries the request,
///  which is the command that writes the intent;
///  a value naming a process that has gone is the design's `caller-gone`
///  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
///  "The time between the scan and the ending").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unmount = ScriptedUnmount.answering();
/// const entered = enterTheRemovalWithForce({ force: 2, forcedArm: theArmThisBuildHas, unmount });
/// const { caller, force } = theValuesTheRemovalHanded(unmount);
/// expect(caller.nonce).toBe(force.nonce); expect(caller.nonce).toBe(entered.plan.facts.unmountNonce);
/// expect(caller.pid).toBe(process.pid); expect(caller.parent).toBe(os.parentOf(process.pid));
/// ```
#[test]
fn a_removal_spelled_with_two_forces_hands_its_intent_the_callers_value_and_the_force_word() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-values-two-forces");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&TheForcedArmThisBuildHas),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect("two forces pass this removal's refusals");
    let handed: ValuesHanded = the_values_the_removal_handed(&unmount);
    assert_eq!(
        handed.names,
        Vec::from([String::from(CALLER_PROPERTY), String::from(FORCE_PROPERTY),]),
        "the intent is written with the caller's value and the force word, and nothing else"
    );
    let caller: String = handed.caller.expect("two forces write the caller's value");
    let force: String = handed.force.expect("two forces write the force word");
    let nonce: String = String::from(entered.plan.facts.unmount_nonce.as_str());
    assert_eq!(
        a_caller_values_field(caller.as_str(), 1),
        nonce,
        "the caller's value carries the intent's own nonce"
    );
    assert_eq!(
        force,
        format!("v1:{nonce}"),
        "the force word is the version word and the nonce alone"
    );
    assert_eq!(
        a_caller_values_field(caller.as_str(), 2),
        std::process::id().to_string(),
        "the caller's value names the process that writes the intent"
    );
    let mine = crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::read_process_record(
        std::path::Path::new("/proc"),
        std::process::id() as i32,
    );
    let recorded = match mine {
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::ReadOutcome::Found(
            record,
        ) => record,
        other => panic!("this control's own record is readable: {other:?}"),
    };
    assert_eq!(
        a_caller_values_field(caller.as_str(), 4),
        recorded.parent.to_string(),
        "the caller's value carries the parent the kernel recorded for that process"
    );
    assert!(
        a_caller_values_field(caller.as_str(), 3)
            .parse::<u64>()
            .unwrap_or_default()
            >= recorded.started,
        "the caller's value carries its process's own start time: {caller}"
    );
}

/// What:
///  A removal spelled with one force hands its intent the caller's value alone,
///  because the force word is the two-force act's and nothing of a one-force removal.
/// Why:
///  The coordinator's ruling of 2026-12-07 and the design's step list give the force word to the forced act alone,
///  and the holder scan no longer depends on it
///  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`,
///  "The owner's answer of 2026-12-07:
///  root scans at every removal").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { caller, force } = theValuesTheRemovalHanded(unmountOfOneForce);
/// expect(caller).toBeDefined(); expect(force).toBeUndefined();
/// ```
#[test]
fn a_removal_spelled_with_one_force_hands_its_intent_the_callers_value_alone() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-values-one-force");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(1),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&TheForcedArmThisBuildHas),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect("one force passes this removal's refusals");
    let handed: ValuesHanded = the_values_the_removal_handed(&unmount);
    assert_eq!(
        handed.names,
        Vec::from([String::from(CALLER_PROPERTY)]),
        "one force writes the caller's value and no force word"
    );
    let caller: String = handed.caller.expect("one force writes the caller's value");
    assert_eq!(
        a_caller_values_field(caller.as_str(), 1),
        entered.plan.facts.unmount_nonce.as_str(),
        "the caller's value carries the intent's own nonce"
    );
    assert_eq!(handed.force, None, "one force writes no force word");
}

/// What:
///  A removal spelled with no force hands its intent no value at all,
///  and still asks for the unmount.
/// Why:
///  Nothing about such a removal is forced,
///  so no handler may read a caller's value or a force word off its clone,
///  and the intent is the whole of what it writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRemovalWithoutForce.handedValues).toEqual([]); expect(unmount.asked).toBe(1);
/// ```
#[test]
fn a_removal_spelled_with_no_force_hands_no_value_and_still_files_its_intent() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-values-no-force");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let entered: EnteredRemoval = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::none(),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: Some(&TheForcedArmThisBuildHas),
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect("a removal with no force enters");
    let handed: ValuesHanded = the_values_the_removal_handed(&unmount);
    assert!(
        handed.names.is_empty(),
        "a removal with no force sets no clone property beside its intent: {:?}",
        handed.names
    );
    assert_eq!(
        unmount.times_asked(),
        1,
        "the removal asked for its unmount once and wrote its plan"
    );
    assert_eq!(
        entered.plan.facts.unmount_nonce.as_str(),
        unmount_nonce_of(&entered.plan.facts.unmount_nonce),
        "the plan records the request the removal made"
    );
}

/// What:
///  A forced removal this build gave no arm stops before it writes anything,
///  and its sentence says no caller property could be written.
/// Why:
///  A forced removal that wrote no caller property is the defect this value exists to fix:
///  the handler could prove nothing about who asked,
///  so a build that cannot name the caller asks for no unmount at all rather than
///  sending a request no handler could ever prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = enterTheRemovalWithForce({ force: 2, forcedArm: undefined, unmount: fake });
/// expect(stop.kind).toBe('the-intent-values-could-not-be-named');
/// expect(unmount.asked).toBe(0);
/// ```
#[test]
fn a_forced_removal_this_build_gave_no_arm_stops_before_it_writes_anything() {
    let fixture: RemovalFixture = RemovalFixture::healthy("entry-values-no-arm");
    let pool: ScriptedPool = fixture.healthy_pool();
    let unmount: ScriptedUnmount = ScriptedUnmount::answering();
    let stop: RemovalStop = enter_the_removal_with_force(&EnteringTheRemoval {
        entry: &entry(&fixture),
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        force: RemovalForce::of_count(2),
        forced_before: ForcedActs::nothing(),
        holders: None,
        forced_arm: None,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    })
    .expect_err("a forced removal with no arm writes no value and stops");
    assert!(
        matches!(&stop, RemovalStop::TheIntentValuesCouldNotBeNamed { .. }),
        "the stop is the value this build could not name: {stop:?}"
    );
    assert_eq!(
        unmount.times_asked(),
        0,
        "nothing was written on the clone and no handler was asked to unmount anything"
    );
    assert_eq!(fixture.the_plan_folder_holds(), 0, "no plan was written");
    let said: String = stop.message();
    assert!(
        said.contains("no caller property"),
        "the sentence says which value could not be written: {said}"
    );
    assert!(
        said.contains("Nothing was written on the clone"),
        "the sentence says what stands on the clone: {said}"
    );
}

//endregion
