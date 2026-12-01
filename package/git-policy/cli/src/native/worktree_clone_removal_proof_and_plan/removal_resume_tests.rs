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

use crate::worktree_clone_binding_record::binding_inventory::EntryKind;
use crate::worktree_clone_mount_handler::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::worktree_clone_mount_protocol::clone_mount_intent::{
    MountIntent,
    MountOperation,
    intent_text,
};
use crate::worktree_clone_mount_protocol::clone_mount_property_names::{
    DESIRED_STATE_PROPERTY,
    PROPERTY_SOURCE_KEY,
    PROPERTY_VALUE_KEY,
};
use crate::worktree_clone_mount_protocol::clone_mount_receipt::ReceiptOutcome;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
use crate::worktree_clone_removal_proof_and_plan::plan_reading::read_the_plan;
use crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan;
use crate::worktree_clone_removal_proof_and_plan::plan_refusal::PlanRefusal;
use crate::worktree_clone_removal_proof_and_plan::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::worktree_clone_removal_proof_and_plan::removal_completion_fixtures::AStagingFolderAControlAnswers;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_fixtures::{
    ADoneUnmount,
    ScriptedClock,
};
use crate::worktree_clone_removal_proof_and_plan::removal_entry::{
    RemovalEntry,
    enter_the_removal,
};
use crate::worktree_clone_removal_proof_and_plan::removal_fixtures::an_object;
use crate::worktree_clone_removal_proof_and_plan::removal_fixtures::the_stats;
use crate::worktree_clone_removal_proof_and_plan::removal_fixtures::{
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
use crate::worktree_clone_removal_proof_and_plan::removal_force::RemovalForce;
use crate::worktree_clone_removal_proof_and_plan::removal_resume::start_the_removal;
use crate::worktree_clone_removal_proof_and_plan::removal_resume::start_the_removal_with_force;
use crate::worktree_clone_removal_proof_and_plan::removal_start_inputs::TheStart;
use crate::worktree_clone_removal_proof_and_plan::removal_start_inputs::TheStartingRemoval;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;
use crate::worktree_clone_removal_proof_and_plan::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use crate::worktree_removal_deferred_origin_check::fixtures::{
    Answer,
    Pool,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
use std::cell::Cell;
use std::path::PathBuf;

/// The slot every control removes.
const SLOT: &str = "fix-flaky-test";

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
        crate::worktree_clone_removal_proof_and_plan::plan_publication::PlanFolder::open_or_create(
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

/// A recorded name that answers another clone's GUID is a reused name and the
/// removal refuses it.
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
///  The design's cell for an unreadable or partial listing commits to exactly
///  those three things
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
        crate::worktree_clone_binding_record::registration_home::plans_folder(fixture.common())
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

/// The same refusal for a plan whose head is `gone` names the finish pass and
/// not the settling command,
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
            forced_arm: None,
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
}

impl RemovalUnmount for AnAnswerThatCountsItsCalls {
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
            forced_arm: None,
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
