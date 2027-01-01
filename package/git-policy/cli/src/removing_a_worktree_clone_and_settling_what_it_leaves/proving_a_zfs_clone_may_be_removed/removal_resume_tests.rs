//! What:
//!  The controls of where a removal starts:
//!  a fresh entry,
//!  the head-gone path for a clone that is proved gone,
//!  the settling command's case for a head that was never requested,
//!  the live intent an adopted plan needs,
//!  and the forced start past a plan whose own file refuses.
//! Why:
//!  The plan's head word and the clone's own absence decide the path,
//!  and a plan with no live intent while the head stands is refused
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "Which resume path a removal takes" and "The removal intent").
//!  A plan whose bytes refuse is gone past by force,
//!  and the run that goes past it must not read it again
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(startTheRemoval(...).kind).toBe('gone');
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    TheHoldersAForceEnds,
    WhatTheRemovalChangedBeforeTheRefusal,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::TheForcedArmThisBuildHas;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
    intent_text,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::{
    DESIRED_STATE_PROPERTY,
    PROPERTY_SOURCE_KEY,
    PROPERTY_VALUE_KEY,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::FreshHolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_refusal::PlanRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::AStagingFolderAControlAnswers;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ADoneUnmount,
    AnArmThatRefusesOverTheStateItWasHanded,
    ScriptedClock,
    ScriptedForcedArm,
    ScriptedHolders,
    a_clear_scan,
    a_scan_with_a_holder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::{
    RemovalEntry,
    ThePreparedInputs,
    enter_the_removal,
    prepare_the_removal_over_a_plan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_types::WhatTheEntryDoesWithAPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry_unmount_and_plan::{
    TheUnmountAndThePlan,
    the_plan_a_resumed_removal_writes,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    ORIGIN_DATASET,
    ORIGIN_SNAPSHOT,
    OWN_CREATETXG,
    OWN_GUID,
    OWN_SNAPSHOT,
    RemovalFixture,
    ScriptedPool,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    an_object,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_resume::{
    start_the_removal,
    start_the_removal_with_force,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_start_inputs::{
    TheStart,
    TheStartingRemoval,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatThePlanCouldNotDo,
    WhatThisRunDidToTheClone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::{
    Answer,
    Pool,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::cell::Cell;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// The slot every control removes.
const SLOT: &str = "fix-flaky-test";

/// What:
///  How long a control waits for a child of its own it has just ended.
/// Why:
///  A child that has been signalled ends at once on this machine,
///  and a wait with a ceiling of its own is what keeps a control that the kernel delays from holding the
///  run open with nothing to report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CEILING_OF_A_CONTROLS_WAIT = seconds(30);
/// ```
const THE_CEILING_OF_A_CONTROLS_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

/// One fixture whose plan the entry wrote.
fn a_written_plan(name: &str) -> (RemovalFixture, ScriptedPool) {
    let fixture: RemovalFixture = RemovalFixture::healthy(name);
    let pool: ScriptedPool = fixture.healthy_pool();
    let recorded = fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let _ = enter_the_removal(
        &at,
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect("the entry writes the plan");
    return (fixture, pool);
}

/// Rewrite the standing plan's head word,
/// as a run that sent the head destroy and was killed would leave it.
fn set_the_head(
    fixture: &RemovalFixture,
    head: HeadWord,
) {
    let mut plan: DestructionPlan =
        read_the_plan(fixture.common(), fixture.recorded().clone_guid).expect("the plan reads");
    plan.head = head;
    let folder =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder::open_or_create(
            fixture.common(),
        )
        .expect("the folder opens");
    folder.publish(&plan).expect("the plan is rewritten");
}

/// A probe whose clone name and parent's children answer nothing.
struct GoneProbe;

impl DatasetReader for GoneProbe {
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

#[test]
fn a_plan_whose_head_was_requested_and_whose_clone_is_gone_takes_the_head_gone_path() {
    let (fixture, pool) = a_written_plan("resume-gone");
    set_the_head(&fixture, HeadWord::Requested);
    let recorded = fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let started: TheStart = start_the_removal(
        &at,
        &pool,
        &unmount,
        &ScriptedClock,
        &GoneProbe,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect("the absence proves the path");
    match started {
        TheStart::Gone {
            plan,
            ..
        } => assert_eq!(
            plan.head,
            HeadWord::Requested,
            "the plan the run took is kept whole"
        ),
        TheStart::Present {
            ..
        } => panic!("a plan whose clone is gone is never the head-present path"),
    }
}

#[test]
fn a_plan_whose_head_is_present_and_whose_clone_is_gone_names_the_settling_command() {
    let (fixture, pool) = a_written_plan("resume-settling");
    let recorded = fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let started: Result<TheStart, RemovalStop> = start_the_removal(
        &at,
        &pool,
        &unmount,
        &ScriptedClock,
        &GoneProbe,
        &AStagingFolderAControlAnswers::making_nothing(),
    );
    let stop: RemovalStop = match started {
        Ok(_) => panic!("a head never requested cannot have been destroyed by this run"),
        Err(refusal) => refusal,
    };
    match &stop {
        RemovalStop::TheCloneIsTheSettlingCommands {
            head,
            ..
        } => assert_eq!(head, "present"),
        other => panic!("the settling command's case, not {other:?}"),
    }
    assert!(
        stop.message().contains("settle-worktree-clone-record"),
        "the way forward is named"
    );
}

#[test]
fn an_adopted_plan_needs_a_live_intent() {
    let (fixture, pool) = a_written_plan("resume-intent");
    let recorded = fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let probe: Pool = Pool::new(vec![
        (
            CLONE,
            Answer::of(
                the_stats(CLONE_GUID, false, CLONE_CREATETXG, 0, ORIGIN_SNAPSHOT),
                NvList::new(),
            ),
        ),
        (
            ORIGIN_DATASET,
            Answer::of(
                the_stats(4_815_162_342_109_876_543, false, 2, 1, ""),
                NvList::new(),
            ),
        ),
    ]);
    let started: Result<TheStart, RemovalStop> = start_the_removal(
        &at,
        &pool,
        &unmount,
        &ScriptedClock,
        &probe,
        &AStagingFolderAControlAnswers::making_nothing(),
    );
    let stop: RemovalStop = match started {
        Ok(_) => panic!("a plan with no live intent proves no unmount"),
        Err(refusal) => refusal,
    };
    assert!(matches!(stop, RemovalStop::NoLiveIntent { .. }), "{stop:?}");
}

#[test]
fn a_fresh_repository_with_no_plan_enters_afresh() {
    let fixture: RemovalFixture = RemovalFixture::healthy("resume-fresh");
    let pool: ScriptedPool = fixture.healthy_pool();
    let recorded = fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let started: TheStart = start_the_removal(
        &at,
        &pool,
        &unmount,
        &ScriptedClock,
        &GoneProbe,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect("a repository with no plan enters");
    assert!(
        matches!(started, TheStart::Present { .. }),
        "the entry's own proof decides, and the plan it writes stands"
    );
}

/// The GUID another clone answers under the recorded name.
const ANOTHER_CLONES_GUID: u64 = 17_157_080_670_377_245_571;

/// What:
///  A probe that answers one GUID under any name,
///  or fails every read,
///  and lists no child of anything.
/// Why:
///  The resume path is chosen from the plan and the live clone alone,
///  so a probe that answers only that one question decides it.
struct AProbeThatAnswers {
    /// The GUID every name answers with,
    /// or nothing when the reads fail instead.
    clone_guid: Option<u64>,
    /// The read that fails in place of an answer.
    failure: Option<ReadFailure>,
}

impl DatasetReader for AProbeThatAnswers {
    fn identity(
        &self,
        _dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if let Some(failure) = &self.failure {
            return Err(failure.clone());
        }
        let value: u64 = self.clone_guid.unwrap_or(CLONE_GUID);
        return Ok(DatasetIdentity {
            stats: the_stats(value, false, CLONE_CREATETXG, 0, ORIGIN_SNAPSHOT),
            properties: NvList::new(),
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

/// The start one written plan with the head word a control names takes.
fn the_start_of(
    fixture: &RemovalFixture,
    pool: &ScriptedPool,
    head: HeadWord,
    probe: &dyn DatasetReader,
) -> Result<TheStart, RemovalStop> {
    set_the_head(fixture, head);
    let recorded = fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    return start_the_removal(
        &at,
        pool,
        &unmount,
        &ScriptedClock,
        probe,
        &AStagingFolderAControlAnswers::making_nothing(),
    );
}

/// A plan whose head is `gone` and whose clone is gone takes the head-gone path,
/// which is the ordinary kill inside the head's destroy.
#[test]
fn a_plan_whose_head_is_gone_and_whose_clone_is_gone_takes_the_head_gone_path() {
    let (fixture, pool) = a_written_plan("resume-head-gone");
    let started: TheStart = the_start_of(&fixture, &pool, HeadWord::Gone, &GoneProbe)
        .expect("the absence proves the path");
    match started {
        TheStart::Gone {
            plan,
            ..
        } => assert_eq!(plan.head, HeadWord::Gone, "the plan is kept whole"),
        TheStart::Present {
            ..
        } => panic!("a clone proved gone is never the head-present path"),
    }
}

/// A recorded name that answers another clone's GUID is a reused name and the removal refuses it.
#[test]
fn a_clone_name_that_answers_another_guid_is_refused_as_reused() {
    let (fixture, pool) = a_written_plan("resume-reused-name");
    let reuse: AProbeThatAnswers = AProbeThatAnswers {
        clone_guid: Some(ANOTHER_CLONES_GUID),
        failure: None,
    };
    let stop: RemovalStop = match the_start_of(&fixture, &pool, HeadWord::Requested, &reuse) {
        Ok(_) => panic!("a recorded name carrying another GUID is a reuse"),
        Err(stop) => stop,
    };
    match &stop {
        RemovalStop::TheCloneNameWasReused {
            name,
            recorded_guid,
            live_guid,
        } => {
            assert_eq!(name, CLONE);
            assert_eq!(recorded_guid, &CLONE_GUID.to_string());
            assert_eq!(live_guid, &ANOTHER_CLONES_GUID.to_string());
        }
        other => panic!("the reuse's own refusal, not {other:?}"),
    }
}

/// What:
///  A pool that cannot prove the clone's absence refuses the resume,
///  names the plan and the failed read,
///  and names the settling command for every head word but `gone`.
/// Why:
///  The design's cell for an unreadable or partial listing commits to exactly those three things
///  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
///  "Which resume path a removal takes").
#[test]
fn a_pool_that_cannot_prove_the_absence_names_the_plan_and_the_settling_command() {
    let (fixture, pool) = a_written_plan("resume-unproved-present");
    let unreadable: AProbeThatAnswers = AProbeThatAnswers {
        clone_guid: None,
        failure: Some(ReadFailure {
            said: String::from("the pool answered EIO"),
            errno: Some(libc::EIO),
        }),
    };
    let stop: RemovalStop = match the_start_of(&fixture, &pool, HeadWord::Present, &unreadable) {
        Ok(_) => panic!("a read that stopped proves no path"),
        Err(stop) => stop,
    };
    let plan: std::path::PathBuf =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder(fixture.common())
            .join(fixture.recorded().clone_guid.file_name());
    match &stop {
        RemovalStop::TheClonesAbsenceCouldNotBeProved {
            head,
            path,
            ..
        } => {
            assert_eq!(head, "present");
            assert_eq!(path, &plan);
        }
        other => panic!("the unproved absence's own refusal, not {other:?}"),
    }
    let said: String = stop.message();
    assert!(said.contains(plan.display().to_string().as_str()), "{said}");
    assert!(said.contains("the pool answered EIO"), "{said}");
    assert!(
        said.contains("settle-worktree-clone-record"),
        "a head that is not `gone` names the settling command: {said}"
    );
    assert!(said.contains("changes nothing"), "{said}");
}

/// The same refusal for a plan whose head is `gone` names the finish pass and not the settling command,
/// which refuses such a plan.
#[test]
fn a_pool_that_cannot_prove_the_absence_of_a_gone_head_names_the_finish_pass() {
    let (fixture, pool) = a_written_plan("resume-unproved-gone");
    let unreadable: AProbeThatAnswers = AProbeThatAnswers {
        clone_guid: None,
        failure: Some(ReadFailure {
            said: String::from("the pool answered EIO"),
            errno: Some(libc::EIO),
        }),
    };
    let stop: RemovalStop = match the_start_of(&fixture, &pool, HeadWord::Gone, &unreadable) {
        Ok(_) => panic!("a read that stopped proves no path"),
        Err(stop) => stop,
    };
    let said: String = stop.message();
    assert!(said.contains("the finish pass"), "{said}");
    assert!(
        !said.contains("settle-worktree-clone-record"),
        "the settling command refuses a `gone` plan and is not named: {said}"
    );
}

/// What:
///  The plan file a removal leaves when its first write stopped after the version line,
///  which is the state the refusal a person reads quotes as `1 of 19 header lines`.
/// Why:
///  The control plants the record through the removal's own writer first and then
///  takes out every line after the first,
///  so the file is one this build's reader refuses rather than text a control made up,
///  and the control asserts the reader's own words for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = aPlanThatStopsBeforeItsHeader(fixture);
/// expect(readThePlan(...).refusal).toContain('1 of 19 header lines');
/// ```
fn a_plan_that_stops_before_its_header(fixture: &RemovalFixture) -> PathBuf {
    let path: PathBuf = fixture.plant_a_plan(HeadWord::Present, Vec::new());
    let text: String = std::fs::read_to_string(path.as_path()).expect("the planted plan reads");
    let first: &str = text
        .lines()
        .next()
        .expect("a plan holds its own version line");
    std::fs::write(path.as_path(), format!("{first}\n"))
        .expect("the plan keeps only its version line");
    return path;
}

/// What:
///  A plan whose own file refuses is gone past by one force and by two,
///  and the run that goes past it reads it no second time and refuses nothing on it.
/// Why:
///  The refusal without force prints a sentence promising that one force goes past the plan,
///  and a guest round met that same refusal again with one force and with two
///  because the entry read the file a second time
///  (issue 6671).
///  The subject is where the start enters and what it holds afterwards,
///  so the control asks `start_the_removal_with_force` itself over the real plan
///  folder rather than the entry over a scripted absence.
#[test]
fn a_forced_start_goes_past_a_plan_it_cannot_read() {
    for count in [1_usize, 2] {
        let fixture: RemovalFixture =
            RemovalFixture::healthy(format!("resume-forced-past-a-plan-{count}").as_str());
        let clone_guid = fixture.recorded().clone_guid;
        let plan: PathBuf = a_plan_that_stops_before_its_header(&fixture);
        let refused: PlanRefusal = read_the_plan(fixture.common(), clone_guid)
            .expect_err("the plan's own bytes refuse this build's reader");
        assert!(
            refused
                .message(plan.as_path())
                .contains("1 of 19 header lines"),
            "the file is the state the refusal quotes: {}",
            refused.message(plan.as_path())
        );
        let pool: ScriptedPool = fixture.healthy_pool();
        let unmount: ADoneUnmount = ADoneUnmount {
            clone_guid,
        };
        let probe: AProbeThatAnswers = AProbeThatAnswers {
            clone_guid: Some(CLONE_GUID),
            failure: None,
        };
        let at: RemovalEntry<'_> = RemovalEntry {
            common_dir: fixture.common(),
            slot: SLOT,
        };
        let started: TheStart = start_the_removal_with_force(&TheStartingRemoval {
            entry: &at,
            reads: &pool,
            unmount: &unmount,
            staging: &AStagingFolderAControlAnswers::making_nothing(),
            clock: &ScriptedClock,
            probe: &probe,
            force: RemovalForce::of_count(count),
            holders: None,
            forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        })
        .unwrap_or_else(|stop| {
            panic!(
                "{count} force(s) go past a plan that cannot be read, and this run stopped instead: {}",
                stop.message()
            )
        });
        let entered = match started {
            TheStart::Present {
                entered,
            } => entered,
            TheStart::Gone {
                ..
            } => panic!("a clone the pool answers is never the head-gone path"),
        };
        assert_eq!(
            entered.forced.the_unreadable_plan.as_deref(),
            Some(plan.as_path()),
            "the run carries the file it went past, so its records remove it"
        );
        assert!(
            entered
                .forced
                .lines
                .iter()
                .any(|line| return line.contains(plan.display().to_string().as_str())),
            "the report names the plan the run went past: {:?}",
            entered.forced.lines
        );
        let written: DestructionPlan = read_the_plan(fixture.common(), clone_guid)
            .expect("the plan this run wrote at the same name reads");
        assert_eq!(
            written, entered.plan,
            "the file the unreadable plan stood in holds this run's own plan"
        );
    }
}

//region A plan that stands beside a bookmark nothing explains

/// What:
///  The bookmark the clone holds and no live snapshot and no plan line explains:
///  a person snapshots the clone after the plan was written,
///  bookmarks that snapshot,
///  and destroys the snapshot,
///  because a bookmark outlives it.
/// Why:
///  A plan line explains a bookmark whatever its outcome,
///  so the bookmark has to carry a tuple the plan never named,
///  and its group is above the clone's own so it is no history the clone inherited.
const AN_UNEXPLAINED_BOOKMARK: &str = "from-made-after";
/// The GUID that bookmark carries,
/// which is its destroyed source snapshot's and no identity of the fixture's objects.
const AN_UNEXPLAINED_BOOKMARK_GUID: u64 = 2_048_113_550_771_444_121;
/// The transaction group that bookmark carries.
const AN_UNEXPLAINED_BOOKMARK_CREATETXG: u64 = CLONE_CREATETXG + 2;
/// The nonce of the `unmount` request the first attempt filed on the clone.
const THE_FILED_REQUESTS_NONCE: &str = "5a5b5c5d5e5f60718293a4b5c6d7e8f9";

/// What:
///  The `unmount` request a first attempt of this removal filed on the clone,
///  which is the record a resume reads after the property write and before the receipt.
/// Why:
///  The design keeps the whole request in the clone's own property,
///  and the plan's `unmountNonce` names the same request,
///  so one nonce stands for both sides of a state a kill leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = { operation: 'unmount', nonce: THE_FILED_REQUESTS_NONCE };
/// ```
fn the_request_a_first_attempt_filed() -> MountIntent {
    let nonce =
        RequestNonce::parse(THE_FILED_REQUESTS_NONCE).expect("the control's nonce is canonical");
    return MountIntent {
        operation: MountOperation::Unmount,
        nonce,
    };
}

/// What:
///  One property of a dataset reply in the shape OpenZFS writes,
///  which is a nested list of a value and the dataset the value is set on.
/// Why:
///  The intent reader tells a local value from an inherited one by that source,
///  so a control that wrote a bare value would be told the intent is unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pair = { value: text, source: CLONE };
/// ```
fn a_property_pair(
    value: &str,
    source: &str,
) -> NvList {
    let mut pair: NvList = NvList::new();
    pair.add_str(PROPERTY_VALUE_KEY, value);
    pair.add_str(PROPERTY_SOURCE_KEY, source);
    return pair;
}

/// What:
///  A probe that answers the clone the record names as present,
///  carrying the `unmount` request a control states and no inherited value.
/// Why:
///  The resume proves the clone's absence and reads its own intent through one seam,
///  so one answer for the name decides both,
///  and a control that states no request gives the reader an absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const probe = { identity: () => ({ stats, properties: intent ? { [DESIRED_STATE_PROPERTY]: pair } : {} }) };
/// ```
struct ACloneThatAnswersWithARequest {
    /// The request the clone's own property carries,
    /// or nothing when it carries none.
    request: Option<MountIntent>,
}

impl DatasetReader for ACloneThatAnswersWithARequest {
    fn identity(
        &self,
        _dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        let mut properties: NvList = NvList::new();
        if let Some(request) = &self.request {
            properties.add_nvlist(
                DESIRED_STATE_PROPERTY,
                a_property_pair(
                    intent_text(request.operation, &request.nonce).as_str(),
                    CLONE,
                ),
            );
        }
        return Ok(DatasetIdentity {
            stats: the_stats(CLONE_GUID, false, CLONE_CREATETXG, 0, ORIGIN_SNAPSHOT),
            properties,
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
///  The unmount answer the resume scenes are given,
///  and a count of how often the entry asked for one.
/// Why:
///  A scene that refuses at the bookmark rule must not have reached the unmount,
///  and a scripted answer that counted its calls is what says so,
///  where the receipt's own fields are the ones the answer carries back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unmount = { asked: 0, requestTheUnmount: (intent) => ({ done, nonce: intent.nonce }) };
/// ```
struct AnAnswerThatCountsItsCalls {
    /// The GUID the answer is filed for.
    clone_guid: DatasetGuid,
    /// How many requests reached this answer.
    asked: Cell<usize>,
    /// The request the last answer carried,
    /// which is what the plan's own `unmountNonce` must name.
    nonce_asked: std::cell::RefCell<Option<RequestNonce>>,
}

impl RemovalUnmount for AnAnswerThatCountsItsCalls {
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        // What: the clone-local values a forced removal writes beside its intent, which this control states as none.
        // Why:  a stand-in files nothing on a clone, and the one call's shape is the release's.
        _the_values: &NvList,
        _the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        self.asked.set(self.asked.get() + 1);
        *self.nonce_asked.borrow_mut() = Some(intent.nonce.clone());
        return Ok(UnmountAnswer {
            dataset: self.clone_guid,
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

/// What:
///  The state the resume's force scenes start from:
///  the plan a first attempt wrote,
///  the clone that stands with the one snapshot the plan named,
///  and a bookmark that carries a tuple nothing explains.
/// Why:
///  The scenes' subject is the force count at such a bookmark,
///  so each of them reads the same record rather than one it made itself,
///  and the plan comes from the removal's own writer so the reader cannot refuse it
///  for a field the control got wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [fixture, pool] = theStateTheResumeMeets('resume-bookmark');
/// ```
fn the_state_the_resume_meets(name: &str) -> (RemovalFixture, ScriptedPool) {
    let fixture: RemovalFixture = RemovalFixture::healthy(name);
    let mut pool: ScriptedPool = fixture.healthy_pool();
    pool.bookmarks.push(an_object(
        EntryKind::Bookmark,
        AN_UNEXPLAINED_BOOKMARK,
        AN_UNEXPLAINED_BOOKMARK_GUID,
        AN_UNEXPLAINED_BOOKMARK_CREATETXG,
    ));
    let line = fixture.a_line_of_the_plan(
        OWN_SNAPSHOT,
        OWN_GUID,
        OWN_CREATETXG,
        0,
        SnapshotOutcome::Planned,
    );
    fixture.plant_a_plan(HeadWord::Present, vec![line]);
    return (fixture, pool);
}

/// What:
///  One resume at the state `the_state_the_resume_meets` makes,
///  and how often it asked for an unmount.
/// Why:
///  The three force counts are one scene read three times,
///  so the call is written once and each control names only its count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [started, asked] = theResumeMet(fixture, pool, force);
/// ```
fn the_resume_met(
    fixture: &RemovalFixture,
    pool: &ScriptedPool,
    request: Option<MountIntent>,
    force: RemovalForce,
) -> (Result<TheStart, RemovalStop>, usize) {
    let recorded = fixture.recorded();
    let unmount: AnAnswerThatCountsItsCalls = AnAnswerThatCountsItsCalls {
        clone_guid: recorded.clone_guid,
        asked: Cell::new(0),
        nonce_asked: std::cell::RefCell::new(None),
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let probe: ACloneThatAnswersWithARequest = ACloneThatAnswersWithARequest {
        request,
    };
    let started: Result<TheStart, RemovalStop> =
        start_the_removal_with_force(&TheStartingRemoval {
            entry: &at,
            reads: pool,
            unmount: &unmount,
            staging: &staging,
            clock: &ScriptedClock,
            probe: &probe,
            force,
            holders: None,
            forced_arm: Some(&crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing),
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        });
    return (started, unmount.asked.get());
}

/// What:
///  The bookmark a stop refused,
///  or a panic naming the stop when it refused at something else.
/// Why:
///  A scene that passed because it met another refusal is not green,
///  so each control reads the stop it expects and names the one it met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = theOneBookmarkTheStopRefused(started);
/// ```
fn the_one_bookmark_the_stop_refused(started: Result<TheStart, RemovalStop>) -> String {
    let stop: RemovalStop = match started {
        Ok(_) => panic!(
            "a bookmark nothing explains must refuse this removal before it destroys anything"
        ),
        Err(stop) => stop,
    };
    assert!(
        stop.message().contains("--force --force"),
        "the refusal names the two forces that pass it: {}",
        stop.message()
    );
    match &stop {
        RemovalStop::BookmarksRefused {
            refused,
            ..
        } => {
            assert_eq!(
                refused.len(),
                1,
                "the clone holds one bookmark nothing explains: {refused:?}"
            );
            return refused[0].name.clone();
        }
        other => panic!("the bookmark rule's own refusal, not {other:?}"),
    }
}

/// A plan that stands beside a bookmark nothing explains refuses a removal with no force:
/// the refusal names the bookmark and the two forces that pass it,
/// the unmount is never asked,
/// and the plan stands as it stood.
#[test]
fn no_force_refuses_at_a_bookmark_nothing_explains_beside_a_plan_that_stands() {
    let (fixture, pool) = the_state_the_resume_meets("resume-bookmark-none");
    let standing: DestructionPlan = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("the planted plan reads");
    let (started, asked) = the_resume_met(
        &fixture,
        &pool,
        Some(the_request_a_first_attempt_filed()),
        RemovalForce::none(),
    );
    assert_eq!(
        the_one_bookmark_the_stop_refused(started),
        format!("{CLONE}#{AN_UNEXPLAINED_BOOKMARK}")
    );
    assert_eq!(
        asked, 0,
        "the bookmark rule refuses before the removal asks for an unmount"
    );
    assert_eq!(
        read_the_plan(fixture.common(), fixture.recorded().clone_guid)
            .expect("the plan still reads"),
        standing,
        "a refused resume leaves the plan's own bytes as they stood"
    );
}

/// One force refuses at the same bookmark,
/// which is the gradation the record of 2026-11-28 gives:
/// a bookmark nothing explains is what another person put there.
#[test]
fn one_force_refuses_at_a_bookmark_nothing_explains_beside_a_plan_that_stands() {
    let (fixture, pool) = the_state_the_resume_meets("resume-bookmark-one");
    let standing: DestructionPlan = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("the planted plan reads");
    let (started, asked) = the_resume_met(
        &fixture,
        &pool,
        Some(the_request_a_first_attempt_filed()),
        RemovalForce::of_count(1),
    );
    assert_eq!(
        the_one_bookmark_the_stop_refused(started),
        format!("{CLONE}#{AN_UNEXPLAINED_BOOKMARK}")
    );
    assert_eq!(
        asked, 0,
        "one force refuses at the bookmark rule before the removal asks for an unmount"
    );
    assert_eq!(
        read_the_plan(fixture.common(), fixture.recorded().clone_guid)
            .expect("the plan still reads"),
        standing,
        "a refused resume leaves the plan's own bytes as they stood"
    );
}

/// What:
///  Two forces adopt the plan that stands,
///  ask for the unmount again,
///  rewrite the plan under this run's own request,
///  keep every earlier line,
///  and name the bookmark that goes with the clone's head.
#[test]
fn two_forces_adopt_the_plan_beside_a_bookmark_nothing_explains_and_name_it_as_lost() {
    let (fixture, pool) = the_state_the_resume_meets("resume-bookmark-two");
    let standing: DestructionPlan = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("the planted plan reads");
    let (started, asked) = the_resume_met(
        &fixture,
        &pool,
        Some(the_request_a_first_attempt_filed()),
        RemovalForce::of_count(2),
    );
    let entered = match started {
        Ok(TheStart::Present {
            entered,
        }) => entered,
        Ok(TheStart::Gone {
            ..
        }) => panic!("a clone the pool answers is never the head-gone path"),
        Err(stop) => panic!(
            "two forces pass a bookmark nothing explains, and this run stopped instead: {}",
            stop.message()
        ),
    };
    assert_eq!(
        asked, 1,
        "the adopted plan's run asks for the unmount the design requires before it rewrites the plan"
    );
    assert_ne!(
        entered.plan.facts.unmount_nonce, standing.facts.unmount_nonce,
        "the rewritten plan names this run's own request"
    );
    assert_eq!(
        entered.plan.head, standing.head,
        "the head word is the plan's own and no force changes it"
    );
    assert_eq!(
        entered.plan.attempts.first(),
        standing.attempts.first(),
        "every earlier line of the record is kept"
    );
    assert!(
        entered.plan.attempts.len() > standing.attempts.len(),
        "the settlement writes one new line at the name it read live: {:?}",
        entered.plan.attempts
    );
    assert!(
        entered
            .lost
            .bookmarks
            .contains(&format!("{CLONE}#{AN_UNEXPLAINED_BOOKMARK}")),
        "the loss names the bookmark that goes with the clone's head: {}",
        entered.lost.text()
    );
    assert_eq!(
        read_the_plan(fixture.common(), fixture.recorded().clone_guid)
            .expect("the rewritten plan reads"),
        entered.plan,
        "the file holds the plan this run wrote"
    );
}

/// What:
///  The same two forces with no live intent on the clone refuse at the intent,
///  which is the step after the bookmark rule,
///  so the resume a scene can go on from needs the property the first attempt filed.
/// Why:
///  The bookmark rule runs inside the preparation and the intent is read after it,
///  and a scene that cannot say which of the two refused would read a plant in the rule as a green pass.
#[test]
fn two_forces_beside_a_bookmark_nothing_explains_need_the_filed_request_to_go_on() {
    let (fixture, pool) = the_state_the_resume_meets("resume-bookmark-no-request");
    let standing: DestructionPlan = read_the_plan(fixture.common(), fixture.recorded().clone_guid)
        .expect("the planted plan reads");
    let (started, asked) = the_resume_met(&fixture, &pool, None, RemovalForce::of_count(2));
    let stop: RemovalStop = match started {
        Ok(_) => panic!("a plan with no live request proves no unmount"),
        Err(stop) => stop,
    };
    assert!(
        matches!(stop, RemovalStop::NoLiveIntent { .. }),
        "two forces pass the bookmark rule, and the clone's own request is what they need next: {stop:?}"
    );
    assert_eq!(
        asked, 0,
        "no unmount is asked while the clone carries no request this run may go on from"
    );
    assert_eq!(
        read_the_plan(fixture.common(), fixture.recorded().clone_guid)
            .expect("the plan still reads"),
        standing,
        "a run that stopped at the intent rewrote nothing"
    );
}

//endregion A plan that stands beside a bookmark nothing explains

//region Round C6: the resumed entry reads its holders before its own unmount and says what stands

/// What:
///  One resumed removal of a scene at a force count,
///  with the scan and the arm a control states,
///  and the unmount answer and the staging folder whose own records the control reads afterwards.
/// Why:
///  The resumed entry asks the arm at two positions before its second unmount,
///  and a control of where each of them stands reads how often each was asked,
///  whether the unmount was asked at all,
///  and that the folder the handler opens was never made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [started, unmount, staging] = theResumeOf(fixture, pool, request, holders, arm, two);
/// ```
fn the_resume_of(
    fixture: &RemovalFixture,
    pool: &ScriptedPool,
    request: Option<MountIntent>,
    holders: Option<&dyn FreshHolderScan>,
    arm: Option<&dyn TheHoldersAForceEnds>,
    force: RemovalForce,
) -> (
    Result<TheStart, RemovalStop>,
    AnAnswerThatCountsItsCalls,
    AStagingFolderAControlAnswers,
) {
    let recorded = fixture.recorded();
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let probe: ACloneThatAnswersWithARequest = ACloneThatAnswersWithARequest {
        request,
    };
    let unmount: AnAnswerThatCountsItsCalls = AnAnswerThatCountsItsCalls {
        clone_guid: recorded.clone_guid,
        asked: Cell::new(0),
        nonce_asked: std::cell::RefCell::new(None),
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let started: Result<TheStart, RemovalStop> =
        start_the_removal_with_force(&TheStartingRemoval {
            entry: &at,
            reads: pool,
            unmount: &unmount,
            staging: &staging,
            clock: &ScriptedClock,
            probe: &probe,
            force,
            holders,
            forced_arm: arm,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        });
    return (started, unmount, staging);
}

/// What:
///  The stop a scene's removal answered,
///  or a panic naming the start it made instead.
/// Why:
///  `TheStart` is a removal's whole entry and carries no debug form,
///  so a scene that read its stop through `expect_err` would print a value it cannot print;
///  this says what the scene expected instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = theResumeRefused(started, 'a holder the read refuses stops the removal');
/// ```
fn the_resume_refused(
    started: Result<TheStart, RemovalStop>,
    expected: &str,
) -> RemovalStop {
    return match started {
        Ok(_) => panic!("{expected}, and this removal entered instead"),
        Err(stop) => stop,
    };
}

/// What:
///  The plan file this fixture's clone is recorded against.
/// Why:
///  A control that says the standing plan was not rewritten reads the file's own bytes,
///  and a path built here is that file and no other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const planFile = fixture.planFolder().join(fixture.recorded().cloneGuid.fileName());
/// ```
fn the_plan_file(fixture: &RemovalFixture) -> PathBuf {
    return fixture
        .plan_folder()
        .join(fixture.recorded().clone_guid.file_name());
}

/// What:
///  A resumed removal whose holder refuses at the read ends nothing and leaves the standing plan as it was,
///  and the state it handed the arm says that plan stands and was not rewritten.
/// Why:
///  The resumed entry asks the handler for a second unmount over a plan an earlier run left,
///  so a refusal at its read must leave that plan's own bytes,
///  the person's door to the removal as they were:
///  the plan is what a cancel and a later resume read,
///  and the second-pass read of `0.6.1-alpha.60` named a refusal at this entry that said no plan was
///  written while one stood (its finding M2).
///  Red first,
///  against the tree that hands the arm nothing-yet:
///  that tree's sentence names a plan file that does not exist
///  and this control reads the state for the plan's own fact.
#[test]
fn a_resumed_removal_whose_holder_refuses_ends_nothing_and_leaves_the_standing_plan_as_it_was() {
    let (fixture, pool) = a_written_plan("resume-c6-holder-refuses");
    let plan: PathBuf = the_plan_file(&fixture);
    let before: Vec<u8> = std::fs::read(plan.as_path()).expect("the standing plan reads");
    // What: a lock a person put on the registration, which two forces delete where the order answers it.
    // Why:  the resumed entry's read stands before that answer, so a refusal at the read leaves the lock
    //  where the person wrote it, and this file's own presence is the observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(fixture.registration, 'locked'), "a person's words\n");
    // ```
    let lock: PathBuf = fixture.registration.join("locked");
    std::fs::write(lock.as_path(), b"a person's words\n").expect("the person's lock writes");
    let holders: ScriptedHolders = ScriptedHolders::in_order(vec![a_scan_with_a_holder()]);
    let refusal: String =
        String::from("the read before the second unmount refused, in the arm's own words");
    let arm: ScriptedForcedArm = ScriptedForcedArm::refusing_at_the_read(refusal.clone());
    let (started, unmount, staging) = the_resume_of(
        &fixture,
        &pool,
        Some(the_request_a_first_attempt_filed()),
        Some(&holders),
        Some(&arm),
        RemovalForce::of_count(2),
    );
    let stop: RemovalStop = the_resume_refused(
        started,
        "a holder the read refuses stops the resumed removal",
    );
    assert_eq!(
        stop.message(),
        refusal,
        "the stop carries the arm's own sentence"
    );
    assert_eq!(
        arm.early_changes.borrow().as_slice(),
        &[
            WhatTheRemovalChangedBeforeTheRefusal::TheCloneStandsAtItsSlot {
                an_earlier_runs_plan_stands: true,
            }
        ],
        "the read was asked once, over a plan an earlier run left"
    );
    assert_eq!(
        arm.times_asked_to_end_the_holders(),
        0,
        "the position that ends the holders was never asked"
    );
    assert_eq!(
        arm.times_asked(),
        0,
        "the act after the plan was never reached"
    );
    assert_eq!(
        unmount.asked.get(),
        0,
        "the resumed removal refused before it asked for its second unmount"
    );
    assert_eq!(
        staging.asked.get(),
        0,
        "the staging folder the handler binds was never made"
    );
    assert!(
        lock.exists(),
        "the person's lock stands, because the read refused before the removal answered it"
    );
    let after: Vec<u8> = std::fs::read(plan.as_path()).expect("the standing plan still reads");
    assert_eq!(
        after, before,
        "the standing plan is not rewritten by a removal that refused at its read"
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        1,
        "the plan file an earlier run left stands where it was"
    );
}

/// What:
///  A resumed removal whose holder is one the command may not end is refused by name,
///  and the sentence it prints says the plan an earlier run left stands and that this removal did not rewrite it.
/// Why:
///  This is the sentence the second-pass read's finding M2 is about,
///  printed by the release's own arm over the state the removal hands it,
///  so the assertion rests on no sentence this control wrote:
///  the control states only the read that refused,
///  and the project decided on 2026-12-02 that a holder the command may not end is refused by name
///  and not handed to another program
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "A two-force removal stops and names its own shell").
///  The holder is a child of this control standing in a folder the scan states as the clone's mount,
///  in this command's own mount namespace,
///  so the read of the command's own namespace finds it and the set that spares it is read from the
///  kernel's own control-group file.
#[test]
fn a_resumed_removal_refuses_a_holder_it_may_not_end_by_name_and_says_the_plan_stands() {
    let (fixture, pool) = a_written_plan("resume-c6-holder-may-not-end");
    let plan: PathBuf = the_plan_file(&fixture);
    let before: Vec<u8> = std::fs::read(plan.as_path()).expect("the standing plan reads");
    let held: (Child, HolderScan) = a_holder_the_scan_names("resume-c6-holder-may-not-end");
    let mut holder: Child = held.0;
    let holders: ScriptedHolders = ScriptedHolders::in_order(vec![held.1]);
    let (started, unmount, staging) = the_resume_of(
        &fixture,
        &pool,
        Some(the_request_a_first_attempt_filed()),
        Some(&holders),
        Some(&TheForcedArmThisBuildHas),
        RemovalForce::of_count(2),
    );
    let said: String = the_resume_refused(
        started,
        "a holder this command may not end stops the resumed removal",
    )
    .message();
    let number: String = holder.id().to_string();
    for part in [
        "two forces were given",
        number.as_str(),
        "sleep",
        "a job of the unit that asked for this removal",
        "the destruction plan an earlier run left stands, and this removal did not rewrite it",
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
    assert!(
        !said.contains("no destruction plan was written"),
        "the sentence does not say no plan was written while one stands: {said}"
    );
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "the holder the removal refused is not ended"
    );
    assert_eq!(
        unmount.asked.get(),
        0,
        "the resumed removal refused before it asked for its second unmount"
    );
    assert_eq!(
        staging.asked.get(),
        0,
        "the staging folder the handler binds was never made"
    );
    let after: Vec<u8> = std::fs::read(plan.as_path()).expect("the standing plan still reads");
    assert_eq!(after, before, "the standing plan is not rewritten");
    let _ended: std::io::Result<()> = holder.kill();
    let _waited: std::io::Result<std::process::ExitStatus> =
        wait_within(holder, THE_CEILING_OF_A_CONTROLS_WAIT);
}

/// What:
///  A resumed removal whose read passes and whose live intent then refuses ends nothing.
/// Why:
///  Every refusal a read can make stands before every ending,
///  and the live intent is the refusal this entry makes from a read after its holder read:
///  two forces replace the lineage proof and pass the bookmark rule,
///  so the intent is the step a resumed removal can still stop at.
///  The endings' position was never asked and the holder still stands,
///  the plan was not rewritten and the unmount was never asked.
#[test]
fn a_resumed_removal_whose_read_passes_and_whose_live_intent_refuses_ends_nothing() {
    let (fixture, pool) = a_written_plan("resume-c6-live-intent");
    let plan: PathBuf = the_plan_file(&fixture);
    let before: Vec<u8> = std::fs::read(plan.as_path()).expect("the standing plan reads");
    let holders: ScriptedHolders = ScriptedHolders::in_order(vec![a_scan_with_a_holder()]);
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let (started, unmount, staging) = the_resume_of(
        &fixture,
        &pool,
        None,
        Some(&holders),
        Some(&arm),
        RemovalForce::of_count(2),
    );
    let stop: RemovalStop =
        the_resume_refused(started, "a plan with no live request proves no unmount");
    assert!(
        matches!(stop, RemovalStop::NoLiveIntent { .. }),
        "the clone's own request is what this removal needs next: {stop:?}"
    );
    assert_eq!(
        arm.early_changes.borrow().as_slice(),
        &[
            WhatTheRemovalChangedBeforeTheRefusal::TheCloneStandsAtItsSlot {
                an_earlier_runs_plan_stands: true,
            }
        ],
        "the read was asked once, over a plan an earlier run left"
    );
    assert_eq!(
        arm.times_asked_to_end_the_holders(),
        0,
        "the position that ends the holders was never asked"
    );
    assert_eq!(
        unmount.asked.get(),
        0,
        "no unmount is asked while the clone carries no request this run may go on from"
    );
    assert_eq!(
        staging.asked.get(),
        0,
        "the staging folder the handler binds was never made"
    );
    assert_eq!(
        std::fs::read(plan.as_path()).expect("the standing plan still reads"),
        before,
        "a run that stopped at the intent rewrote nothing"
    );
}

/// What:
///  The plan an adoption writes names the request the handler's receipt answers.
/// Why:
///  The resumed entry asks for a second unmount under its own request and then rewrites the plan,
///  and a person and a later run read the plan's `unmountNonce` as the receipt's own.
///  The two positions this round places before that request change nothing about it,
///  so this control stands as a guard
///  and it holds before the round and after it.
#[test]
fn the_plans_nonce_after_an_adoption_is_the_request_the_receipt_answers() {
    let (fixture, pool) = a_written_plan("resume-c6-nonce");
    let holders: ScriptedHolders = ScriptedHolders::in_order(vec![a_clear_scan()]);
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    let (started, unmount, staging) = the_resume_of(
        &fixture,
        &pool,
        Some(the_request_a_first_attempt_filed()),
        Some(&holders),
        Some(&arm),
        RemovalForce::of_count(2),
    );
    let entered = match started {
        Ok(TheStart::Present {
            entered,
        }) => entered,
        Ok(TheStart::Gone {
            ..
        }) => panic!("a clone the pool answers is never the head-gone path"),
        Err(stop) => panic!(
            "a plan that stands beside its own request is adopted: {}",
            stop.message()
        ),
    };
    assert_eq!(
        unmount.asked.get(),
        1,
        "the entry asked for its second unmount"
    );
    let asked: Option<RequestNonce> = unmount.nonce_asked.borrow().clone();
    assert_eq!(
        asked.as_ref(),
        Some(&entered.plan.facts.unmount_nonce),
        "the plan names the request the answer carries"
    );
    assert_eq!(
        read_the_plan(fixture.common(), fixture.recorded().clone_guid)
            .expect("the rewritten plan reads"),
        entered.plan,
        "the file holds the plan this run wrote"
    );
    assert_eq!(
        staging.asked.get(),
        1,
        "a read that found nothing to refuse reaches the folder the handler opens"
    );
    assert_eq!(arm.times_asked_before_the_unmount(), 0);
}

/// One unmount answer that reads the standing plan's nonce at the moment its request is asked.
///
/// What:
///  The receipt answer the resume's order needs and the plan nonce the file held when the request reached it.
/// Why:
///  Whether the plan was published before or after the request is the state a kill in the wait leaves,
///  so the control reads the plan file at the request call and compares it afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unmount = { nonceInTheFileAtRequest: undefined, requestTheUnmount(intent) { this.nonceInTheFileAtRequest = readPlan().unmountNonce; return done(intent); } };
/// ```
struct AnAnswerThatReadsThePlanAtItsRequest<'a> {
    /// The GUID the answer is filed for.
    clone_guid: DatasetGuid,
    /// The common directory the plan file stands under.
    common_dir: &'a Path,
    /// The plan's nonce the file held when the request was made.
    nonce_in_the_file: std::cell::RefCell<Option<RequestNonce>>,
    /// The request's own nonce,
    /// kept so the rewritten plan can be compared with it.
    intent_nonce: std::cell::RefCell<Option<RequestNonce>>,
}

impl RemovalUnmount for AnAnswerThatReadsThePlanAtItsRequest<'_> {
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        _the_values: &NvList,
        _the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        let plan: DestructionPlan = read_the_plan(self.common_dir, self.clone_guid)
            .expect("the standing plan reads while the request waits");
        *self.nonce_in_the_file.borrow_mut() = Some(plan.facts.unmount_nonce.clone());
        *self.intent_nonce.borrow_mut() = Some(intent.nonce.clone());
        return Ok(UnmountAnswer {
            dataset: self.clone_guid,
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

/// What:
///  A resumed removal publishes the plan under its new nonce before the request only while the clone is mounted nowhere.
/// Why:
///  A clone mounted at its slot can gain work while the command waits,
///  so a kill there must leave the old plan nonce beside the new request for the next unforced removal to refuse;
///  a clone mounted nowhere cannot gain work,
///  so its plan takes the new nonce first and a kill after the request finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const mountedNowhere of [false, true]) {
///   const during = resumeAndReadPlanNonceAtRequest(mountedNowhere);
///   expect(during.atRequest === (mountedNowhere ? during.intent : standing.facts.unmountNonce)).toBe(true);
/// }
/// ```
#[test]
fn a_resumed_removal_publishes_before_its_request_only_while_the_clone_is_mounted_nowhere() {
    for clone_mounted_nowhere in [false, true] {
        let name: String = format!(
            "resume-mounted-plan-late-{}",
            if clone_mounted_nowhere {
                "nowhere"
            } else {
                "mounted"
            }
        );
        let (fixture, pool) = a_written_plan(name.as_str());
        let recorded = fixture.recorded();
        let standing: DestructionPlan =
            read_the_plan(fixture.common(), recorded.clone_guid).expect("the planted plan reads");
        let at: RemovalEntry<'_> = RemovalEntry {
            common_dir: fixture.common(),
            slot: SLOT,
        };
        let (prepared, plan) = prepare_the_removal_over_a_plan(
            &ThePreparedInputs {
                entry: &at,
                reads: &pool,
                force: RemovalForce::none(),
                forced_before: ForcedActs::nothing(),
            },
            WhatTheEntryDoesWithAPlan::AdoptsOneThatStands,
        )
        .expect("the standing plan prepares for adoption");
        let adopted_plan: DestructionPlan = plan.expect("an adopted plan stands");
        let unmount: AnAnswerThatReadsThePlanAtItsRequest<'_> =
            AnAnswerThatReadsThePlanAtItsRequest {
                clone_guid: recorded.clone_guid,
                common_dir: fixture.common(),
                nonce_in_the_file: std::cell::RefCell::new(None),
                intent_nonce: std::cell::RefCell::new(None),
            };
        let staging: AStagingFolderAControlAnswers =
            AStagingFolderAControlAnswers::making_nothing();
        let (rewritten, _path): (DestructionPlan, PathBuf) = the_plan_a_resumed_removal_writes(
            &TheUnmountAndThePlan {
                common_dir: fixture.common(),
                slot: SLOT,
                staging: &staging,
                unmount: &unmount,
                clock: &ScriptedClock,
                prepared: &prepared,
                force: RemovalForce::none(),
                values: None,
                after_a_wait: None,
            },
            adopted_plan,
            clone_mounted_nowhere,
        )
        .expect("the resumed plan rewrites under its request");
        let at_request: RequestNonce = unmount
            .nonce_in_the_file
            .borrow()
            .clone()
            .expect("the request read the plan file");
        let intent_nonce: RequestNonce = unmount
            .intent_nonce
            .borrow()
            .clone()
            .expect("the request carried its own nonce");
        let expected_at_request: &RequestNonce = if clone_mounted_nowhere {
            &intent_nonce
        } else {
            &standing.facts.unmount_nonce
        };
        assert_eq!(
            &at_request, expected_at_request,
            "mounted nowhere: {clone_mounted_nowhere}, the plan at the request carries the expected nonce"
        );
        assert_eq!(
            rewritten.facts.unmount_nonce, intent_nonce,
            "the rewritten plan names the request's own nonce"
        );
        assert_eq!(
            read_the_plan(fixture.common(), recorded.clone_guid).expect("the rewritten plan reads"),
            rewritten,
            "the plan file ends as the rewritten plan"
        );
    }
}

/// What:
///  A full disk between a publish's staging file and its published name,
///  made to meet the next publish this thread makes.
/// Why:
///  A publish the filesystem refuses is the state this control needs,
///  and no fixture folder gives it,
///  so this arms the seam the publish already offers a control
///  (`private_storage`'s `AFTER_THE_STAGING_FILE_IS_WRITTEN`),
///  which is also the point `write_then_publish` lets a control fail at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterTheStagingFileIsWritten = () => { throw Object.assign(new Error('no space left on device'), { code: 'ENOSPC' }); };
/// ```
fn a_publish_that_meets_a_full_disk() {
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(|| {
            return Err(std::io::Error::from_raw_os_error(libc::ENOSPC));
        }));
    });
}

/// What:
///  The seam above taken away again,
///  so no publish after this control meets it.
/// Why:
///  The seam is this thread's own,
///  so leaving it armed would fail the next thing this test did rather than the state it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterTheStagingFileIsWritten = undefined;
/// ```
fn no_publish_is_refused() {
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::AFTER_THE_STAGING_FILE_IS_WRITTEN.with(|hook| {
        *hook.borrow_mut() = None;
    });
}

/// What:
///  A resumed removal publishes the standing plan under its new unmount nonce before it asks,
///  so a publish the filesystem refuses stops it before any unmount request,
///  says this run unmounted nothing and the plan an earlier run left stands,
///  and names the cancellation command.
/// Why:
///  The publish now stands before the request that writes the nonce into the clone,
///  so a stop here leaves the clone as the earlier run left it,
///  and the sentence names the state and both ways on.
///  The seam is armed after the plan this entry adopts was written,
///  so the only publish it meets is this run's own.
#[test]
fn a_resumed_removals_refused_publish_stops_before_the_request_and_names_the_way_on() {
    let (fixture, pool) = a_written_plan("resume-publish-stop");
    let holders: ScriptedHolders = ScriptedHolders::in_order(vec![a_clear_scan()]);
    let arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
    a_publish_that_meets_a_full_disk();
    let (started, unmount, _staging) = the_resume_of(
        &fixture,
        &pool,
        Some(the_request_a_first_attempt_filed()),
        Some(&holders),
        Some(&arm),
        RemovalForce::of_count(2),
    );
    no_publish_is_refused();
    let stop: RemovalStop = the_resume_refused(
        started,
        "a publish the filesystem refused stops the removal",
    );
    assert_eq!(
        unmount.asked.get(),
        0,
        "no unmount request is asked while the plan under its nonce could not be published"
    );
    assert!(
        matches!(
            &stop,
            RemovalStop::PlanUnreadable {
                what_the_plan_could_not_do: WhatThePlanCouldNotDo::BePublished,
                what_this_run_did_to_the_clone:
                    WhatThisRunDidToTheClone::NothingWasUnmountedAndItsPlanStands,
                ..
            }
        ),
        "the stop is the plan's own publish, before this run asked for an unmount: {stop:?}"
    );
    let said: String = stop.message();
    assert!(
        said.contains("unmounted nothing"),
        "the sentence says this removal unmounted nothing: {said}"
    );
    assert!(
        said.contains("destruction plan that stands"),
        "the sentence says the plan an earlier run left stands: {said}"
    );
    assert!(
        said.contains("cancel-worktree-removal"),
        "the way back a slot whose plan stands allows is named: {said}"
    );
    assert!(
        !said.contains("the clone stands"),
        "a stop before the unmount never says the clone stands: {said}"
    );
    assert!(
        read_the_plan(fixture.common(), fixture.recorded().clone_guid).is_ok(),
        "the plan an earlier run left still reads, because nothing was published over it"
    );
}

/// What:
///  An entry past a plan that could not be read,
///  with a holder the read refuses,
///  does not say that no plan was written.
/// Why:
///  That entry is the second place the second-pass read's finding M2 named:
///  a plan file stands and the entry reads none,
///  so a refusal that said no plan was written would name a state that is not true of it.
///  It is the same third state the resumed entry uses,
///  because a plan file an earlier run left stands here too and this removal has not rewritten it yet.
#[test]
fn an_entry_past_a_plan_that_could_not_be_read_does_not_say_no_plan_was_written() {
    let fixture: RemovalFixture = RemovalFixture::healthy("resume-c6-past-a-plan-refusal");
    let clone_guid = fixture.recorded().clone_guid;
    let _plan: PathBuf = a_plan_that_stops_before_its_header(&fixture);
    let pool: ScriptedPool = fixture.healthy_pool();
    let holders: ScriptedHolders = ScriptedHolders::in_order(vec![a_scan_with_a_holder()]);
    let refusal: String = String::from("the read refused, and this sentence is the control's own");
    let arm: AnArmThatRefusesOverTheStateItWasHanded =
        AnArmThatRefusesOverTheStateItWasHanded::at_the_read(refusal.clone());
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid,
    };
    let probe: AProbeThatAnswers = AProbeThatAnswers {
        clone_guid: Some(CLONE_GUID),
        failure: None,
    };
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let started: Result<TheStart, RemovalStop> =
        start_the_removal_with_force(&TheStartingRemoval {
            entry: &at,
            reads: &pool,
            unmount: &unmount,
            staging: &staging,
            clock: &ScriptedClock,
            probe: &probe,
            force: RemovalForce::of_count(2),
            holders: Some(&holders),
            forced_arm: Some(&arm),
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
            after_a_wait: None,
        });
    let said: String =
        the_resume_refused(started, "the read that refuses stops the removal").message();
    assert_eq!(
        arm.changes.borrow().as_slice(),
        &[
            WhatTheRemovalChangedBeforeTheRefusal::TheCloneStandsAtItsSlot {
                an_earlier_runs_plan_stands: true,
            }
        ],
        "the read was asked once, over the plan file that stands and was not read"
    );
    assert!(
        said.contains(refusal.as_str()),
        "the stop carries the read's own sentence: {said}"
    );
    assert!(
        said.contains(
            "the destruction plan an earlier run left stands, and this removal did not rewrite it"
        ),
        "the sentence says the plan file stands: {said}"
    );
    assert!(
        !said.contains("no destruction plan was written"),
        "the sentence does not say no plan was written while one stands: {said}"
    );
    assert_eq!(
        staging.asked.get(),
        0,
        "the staging folder the handler binds was never made"
    );
}

/// What:
///  One holder of this control standing in a folder the scan states as the clone's mount,
///  in this command's own mount namespace,
///  with the scan that names it.
/// Why:
///  The read of the command's own namespace walks the task list of the namespace a scan names,
///  and a holder with a namespace of its own would make every read of it the only task there
///  and would be a locked namespace besides;
///  this control is about a plain holder the set spares,
///  so the holder stays where this command stands and the folder it stands in is the one the scan
///  calls the clone's mount.
///  Its own working directory is the folder
///  so the read that shows it holding is the kernel's own.
fn a_holder_the_scan_names(name: &str) -> (Child, HolderScan) {
    let mount: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name).join("the-clone");
    std::fs::create_dir_all(mount.as_path()).expect("the clone's own folder");
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.current_dir(mount.as_path());
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    let child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let namespace: String = std::fs::read_link(Path::new("/proc/self/ns/mnt"))
        .expect("the kernel names this process's own mount namespace")
        .to_string_lossy()
        .into_owned();
    let mut scan: HolderScan = a_clear_scan();
    scan.own_namespace = Some(namespace);
    scan.own_mounts = vec![HeldMount {
        mount_id: 41,
        root: PathBuf::from("/"),
        mount_point: mount,
    }];
    return (child, scan);
}

//endregion Round C6: the resumed entry reads its holders before its own unmount and says what stands
