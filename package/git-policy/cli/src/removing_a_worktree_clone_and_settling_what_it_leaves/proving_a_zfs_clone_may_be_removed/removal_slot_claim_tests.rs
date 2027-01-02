//! What:
//!  The controls of the per-slot claim a whole removal holds:
//!  a second removal and an add of the same slot refused while one removal works,
//!  the claim held to the order's last step,
//!  given back on every way the order ends,
//!  taken over from a removal that was killed,
//!  and the release a person reads when it cannot rewrite its file.
//! Why:
//!  Two removals of one slot write the same binding,
//!  plan folder and registration,
//!  and this path took no claim at all before this round,
//!  so the controls assert the state a second command meets rather than a return value:
//!  the claim file's own record,
//!  the owner `live_owner_of` names,
//!  and the records a refused removal left whole
//!  (`SPEC.md`,
//!  "The per-slot claim";
//!  `doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The removal's one order of writes and removals",
//!  steps 1 and 14).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const first = takeTheRemovalsClaim(commonDir, slot);
//! expect(() => complete(theCompletion({...}))).toThrow(TheSlotIsClaimed);
//! expect(liveOwnerOf(home, prefix)).toBeUndefined(); first.release();
//! ```

use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    live_owner_of,
    plant_claim_for_tests,
    take_claim,
    take_claim_with_purpose_seamed,
    unused_pid_for_tests,
};
use crate::converting_the_main_checkout::single_owner_claim_record::{
    ClaimPurpose,
    ClaimRecord,
    decode,
};
use crate::converting_the_main_checkout::single_owner_claim_files::{
    rewrite_as_released,
    rewrite_as_released_seamed,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    claim_generation_of,
    claim_prefix,
    home_folder,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion::complete_the_removal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::{
    REMOVED_EXIT_CODE,
    the_answer_of_a_stop,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ADoneUnmount,
    AStagingFolderAControlAnswers,
    ClearingDevice,
    EpochProbe,
    LivePool,
    ORIGIN_OWN_NAME,
    ScriptedClock,
    ScriptedHead,
    ScriptedHolders,
    ScriptedSettle,
    TheCompletion,
    a_clear_scan,
    a_fixture,
    a_record_stands,
    a_scan_with_a_holder,
    complete,
    complete_in_a_claim_holder_wait,
    the_budget,
    the_checks_pool,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::{
    RemovalEntry,
    enter_the_removal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    RemovalFixture,
    ScriptedPool,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::{
    RegistrationSettle,
    SettleAnswer,
    SettleRequest,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::{
    ClaimEnd,
    RemovalClaim,
    TheClaimTheOrderTook,
    hand_the_claim_to_the_child,
    release_at_the_last_step,
    take_the_claim_for_the_order,
    take_the_claim_over_a_try_to_settle,
    take_the_removals_claim,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_removal_claim::{
    HeldClaim,
    LiveTheRemovalClaim,
    TheRemovalClaim,
};
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    give_way_if_asked,
    watch_for_the_word,
    write_attempt,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::Pool;
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::current_birth_identity;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::current_pid_namespace;
use std::cell::{
    Cell,
    RefCell,
};
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
use std::time::{
    Duration,
    Instant,
};

/// The slot every control removes,
/// which the fixture files its records under.
const THE_SLOT: &str = "fix-flaky-test";

/// The first line of the note that names what a claim is for.
const PURPOSE_NOTE_HEADER: &str = "monochromatic-git-policy-cli owner-claim-purpose v1";

/// The note beside a claim that names what the claim is for,
/// carrying its claim file's name and the suffix `.purpose`.
fn the_purpose_note_path(claim_path: &Path) -> PathBuf {
    let mut name: OsString = claim_path.as_os_str().to_os_string();
    name.push(".purpose");
    return PathBuf::from(name);
}

/// Write a note beside `claim_path` that names one owner and one purpose.
fn write_a_note_naming(
    claim_path: &Path,
    pid: i64,
    birth: &str,
    namespace: &str,
    purpose: &str,
) -> PathBuf {
    let note_path: PathBuf = the_purpose_note_path(claim_path);
    let text: String = format!(
        "{PURPOSE_NOTE_HEADER}\npid={pid}\nbirth={birth}\nnamespace={namespace}\npurpose={purpose}\n"
    );
    std::fs::write(note_path.as_path(), text).expect("the purpose note");
    return note_path;
}

/// The claim file one generation of the slot's claim is filed under.
fn the_claim_file(
    fixture: &RemovalFixture,
    generation: u64,
) -> PathBuf {
    let mut name: OsString = claim_prefix(THE_SLOT);
    name.push(format!(".{generation}"));
    return home_folder(fixture.common()).join(name);
}

/// Every claim generation the record folder holds for the slot,
/// ascending.
fn the_claim_generations(fixture: &RemovalFixture) -> Vec<u64> {
    let folder: PathBuf = home_folder(fixture.common());
    let mut found: Vec<u64> = std::fs::read_dir(folder.as_path())
        .expect("the record folder lists")
        .flatten()
        .filter_map(|entry| return claim_generation_of(entry.file_name().to_str()?, THE_SLOT))
        .collect();
    found.sort_unstable();
    return found;
}

/// The record the newest claim file holds,
/// read the way every claimant reads it.
fn the_newest_claim_record(fixture: &RemovalFixture) -> ClaimRecord {
    let newest: u64 = *the_claim_generations(fixture)
        .last()
        .expect("a claim file stands");
    let text: String = std::fs::read_to_string(the_claim_file(fixture, newest).as_path())
        .expect("the claim file reads");
    return decode(text.as_str()).expect("the file is a claim this command wrote");
}

/// The owner the slot's claim names while one command holds it,
/// by process id,
/// and nothing when the claim was released.
fn the_claim_owner(fixture: &RemovalFixture) -> Option<i64> {
    return live_owner_of(
        home_folder(fixture.common()).as_path(),
        claim_prefix(THE_SLOT).as_os_str(),
    )
    .expect("the claim folder answers")
    .map(|owner| return owner.pid);
}

/// What:
///  A Git settle that records the claim's owner at the moment it is asked,
///  which is the order's step 13.
/// Why:
///  The claim must be held from the first step to the last,
///  and only a seam this late can show the hold outlasted the destroys and the origin attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchingSettle { settle(request) { this.seen.push(liveOwnerOf(home, prefix)); return this.inner.settle(request) } }
/// ```
struct WatchingSettle<'a> {
    inner: &'a dyn RegistrationSettle,
    home: PathBuf,
    prefix: OsString,
    seen: Rc<RefCell<Vec<Option<i64>>>>,
}

impl RegistrationSettle for WatchingSettle<'_> {
    fn settle_the_registration(
        &self,
        request: &SettleRequest<'_>,
    ) -> Result<SettleAnswer, RemovalStop> {
        let owner: Option<i64> = live_owner_of(self.home.as_path(), self.prefix.as_os_str())
            .expect("the claim folder answers")
            .map(|found| return found.pid);
        self.seen.borrow_mut().push(owner);
        return self.inner.settle_the_registration(request);
    }
}

/// A reader whose clone name and parent's children answer nothing,
/// which is the pool a removal meets after its head destroy.
struct AnAbsentClone;

impl DatasetReader for AnAbsentClone {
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

/// The one whole-removal call over a fixture whose origin snapshot a record can name.
fn the_healthy_input<'a>(
    fixture: &'a RemovalFixture,
    pool: &'a LivePool,
    probe: &'a dyn DatasetReader,
    device: &'a dyn crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice,
    head: &'a dyn crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_head_destroy::DatasetDestroyDevice,
    holders: &'a dyn crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::FreshHolderScan,
    settle: &'a dyn RegistrationSettle,
) -> TheCompletion<'a> {
    return TheCompletion {
        fixture,
        pool,
        check: probe,
        probe,
        device,
        head,
        holders,
        settle,
        cancelling: None,
        budget: the_budget(),
    };
}

#[test]
fn a_second_removal_of_the_slot_is_refused_while_the_first_holds_the_claim() {
    let fixture: RemovalFixture = a_fixture("claim-second-removal");
    let mut first = take_the_removals_claim(fixture.common(), THE_SLOT)
        .expect("the first removal takes the claim");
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
    let input: TheCompletion<'_> =
        the_healthy_input(&fixture, &pool, &probe, &device, &head, &holders, &settle);
    let stop: RemovalStop =
        complete_in_a_claim_holder_wait(&input, Some(a_short_wait(Duration::from_millis(300))))
            .expect_err("a held slot is refused after its wait");
    match &stop {
        RemovalStop::TheSlotIsClaimed {
            slot,
            pid,
            path,
            ..
        } => {
            assert_eq!(
                slot, THE_SLOT,
                "the refusal names the slot the first removal holds"
            );
            assert_eq!(
                *pid,
                i64::from(std::process::id()),
                "the refusal names the owner's process"
            );
            assert_eq!(
                path.file_name(),
                the_claim_file(&fixture, 1).file_name(),
                "the refusal names the claim file that holds the slot"
            );
        }
        other => {
            panic!("the claim refusal is the one that stops the second removal, not {other:?}")
        }
    }
    let message: String = stop.message();
    assert!(message.contains("Nothing was destroyed"), "{message}");
    assert!(message.contains("Ways forward:"), "{message}");
    assert!(
        device.sent.borrow().is_empty(),
        "the second removal sent no snapshot request"
    );
    assert!(
        head.sent.borrow().is_empty(),
        "the second removal sent no head request"
    );
    assert!(
        a_record_stands(&fixture, binding_name(THE_SLOT).as_str()),
        "the binding the first removal works from stands"
    );
    assert_eq!(
        the_claim_owner(&fixture),
        Some(i64::from(std::process::id())),
        "the first removal's claim is untouched"
    );
    assert_eq!(release_at_the_last_step(&mut first), ClaimEnd::Released);
}

#[test]
fn an_add_of_the_slot_meets_the_claim_a_removal_holds() {
    let fixture: RemovalFixture = RemovalFixture::healthy("claim-add-meets");
    let home: PathBuf = home_folder(fixture.common());
    let mut claim =
        take_the_removals_claim(fixture.common(), THE_SLOT).expect("the removal takes the claim");
    // The add route's own call, so an add that changed its claim's key or folder would fail this control.
    let refused =
        crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_route_claim::take_the_claim(home.as_path(), THE_SLOT)
            .expect_err("an add must not take the claim a removal holds");
    assert!(
        refused
            .message
            .contains("another command holds the claim on"),
        "the add's own refusal is the one that stops it, and it says: {}",
        refused.message
    );
    assert!(
        refused
            .message
            .contains(format!("(process {})", std::process::id()).as_str()),
        "the add names the live owner's process: {}",
        refused.message
    );
    assert_eq!(release_at_the_last_step(&mut claim), ClaimEnd::Released);
    match take_claim(home.as_path(), claim_prefix(THE_SLOT).as_os_str())
        .expect("the claim folder answers")
    {
        ClaimOutcome::Held(_next) => assert_eq!(
            the_claim_generations(&fixture),
            vec![2],
            "the released claim is replaced by the next generation, which removes the older one"
        ),
        ClaimOutcome::Busy(owner) => panic!(
            "a released claim stops no add, and process {} still holds it",
            owner.pid
        ),
    }
}

#[test]
fn a_healthy_removal_holds_the_claim_to_its_last_step_and_releases_it() {
    let fixture: RemovalFixture = a_fixture("claim-healthy");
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
    let seen: Rc<RefCell<Vec<Option<i64>>>> = Rc::new(RefCell::new(Vec::new()));
    let inner: ScriptedSettle = ScriptedSettle::succeeding();
    let settle: WatchingSettle<'_> = WatchingSettle {
        inner: &inner,
        home: home_folder(fixture.common()),
        prefix: claim_prefix(THE_SLOT),
        seen: Rc::clone(&seen),
    };
    let done = complete(&the_healthy_input(
        &fixture, &pool, &probe, &device, &head, &holders, &settle,
    ))
    .expect("a healthy removal finishes");
    assert_eq!(
        seen.borrow().clone(),
        vec![Some(i64::from(std::process::id()))],
        "the claim was held when the order reached its settle"
    );
    assert_eq!(
        done.claim,
        ClaimEnd::Released,
        "the order's last step released the claim"
    );
    assert_eq!(
        the_claim_owner(&fixture),
        None,
        "no live owner stands after the removal returns"
    );
    assert_eq!(
        the_newest_claim_record(&fixture),
        ClaimRecord::Released,
        "the claim file says `released`"
    );
    assert!(
        done.text()
            .contains("the slot's per-slot claim is released"),
        "{}",
        done.text()
    );
}

#[test]
fn a_removal_refused_at_a_holder_gives_the_claim_back() {
    let fixture: RemovalFixture = a_fixture("claim-holder-refused");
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
    let stop: RemovalStop = complete(&the_healthy_input(
        &fixture, &pool, &probe, &device, &head, &holders, &settle,
    ))
    .expect_err("a holder stops the removal");
    assert!(
        matches!(stop, RemovalStop::HoldersSeeTheClone { .. }),
        "the holder refusal is the one that stops, not {stop:?}"
    );
    assert!(
        device.sent.borrow().is_empty(),
        "no snapshot request follows a holder"
    );
    assert_eq!(
        the_claim_owner(&fixture),
        None,
        "the refusal gave the slot back"
    );
    assert_eq!(
        the_newest_claim_record(&fixture),
        ClaimRecord::Released,
        "the claim file says `released`"
    );
}

#[test]
fn a_removal_refused_at_the_settle_gives_the_claim_back_and_the_next_run_finishes() {
    let fixture: RemovalFixture = a_fixture("claim-settle-refused");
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
    let stop: RemovalStop = complete(&the_healthy_input(
        &fixture, &pool, &probe, &device, &head, &holders, &refusing,
    ))
    .expect_err("the settle refuses");
    assert!(
        matches!(stop, RemovalStop::TheSettleRefused { .. }),
        "the settle refusal is the one that stops, not {stop:?}"
    );
    assert_eq!(
        the_claim_owner(&fixture),
        None,
        "the error gave the slot back"
    );
    let succeeding: ScriptedSettle = ScriptedSettle::succeeding();
    let done = complete(&the_healthy_input(
        &fixture,
        &pool,
        &probe,
        &device,
        &head,
        &holders,
        &succeeding,
    ))
    .expect("the next run finishes the removal");
    assert_eq!(
        device.sent.borrow().len(),
        2,
        "the first run destroyed the clone's snapshots and the origin snapshot, and the second sent nothing"
    );
    assert_eq!(head.sent.borrow().len(), 1, "the head was destroyed once");
    assert_eq!(
        done.claim,
        ClaimEnd::Released,
        "the next run took the claim and released it too"
    );
    assert_eq!(
        the_claim_generations(&fixture),
        vec![2],
        "the second run took the next generation, and a take removes the older one"
    );
}

#[test]
fn a_claim_a_killed_removal_left_is_taken_over_and_released() {
    let fixture: RemovalFixture = a_fixture("claim-killed");
    let dead: i64 = unused_pid_for_tests();
    plant_claim_for_tests(
        home_folder(fixture.common()).as_path(),
        claim_prefix(THE_SLOT).as_os_str(),
        1,
        dead,
        "1:linux:1",
    );
    assert_eq!(
        the_claim_owner(&fixture),
        None,
        "a claim whose owner no longer runs is not live"
    );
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
    let done = complete(&the_healthy_input(
        &fixture, &pool, &probe, &device, &head, &holders, &settle,
    ))
    .expect("a killed removal's claim stops nothing");
    assert_eq!(done.claim, ClaimEnd::Released);
    assert_eq!(
        the_claim_generations(&fixture),
        vec![2],
        "the new claim is the next generation and the killed one's file is gone"
    );
    assert_eq!(the_newest_claim_record(&fixture), ClaimRecord::Released);
}

#[test]
fn a_claim_file_no_wrapper_command_wrote_stops_the_removal_and_is_named() {
    let fixture: RemovalFixture = a_fixture("claim-foreign-file");
    let foreign: PathBuf = the_claim_file(&fixture, 1);
    std::fs::write(foreign.as_path(), "not a claim this command wrote\n")
        .expect("a file no wrapper command wrote");
    let stop: RemovalStop = take_the_removals_claim(fixture.common(), THE_SLOT)
        .expect_err("a file that is not a claim stops the removal");
    match &stop {
        RemovalStop::TheClaimCannotBeTaken {
            slot,
            said,
        } => {
            assert_eq!(slot, THE_SLOT);
            assert!(
                said.contains("not a claim file this command wrote"),
                "{said}"
            );
        }
        other => panic!("the take refusal is the one that stops, not {other:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(foreign.as_path()).expect("the file stands"),
        "not a claim this command wrote\n",
        "the removal changed nothing of the file it refused"
    );
}

#[test]
fn the_claim_is_taken_before_the_first_read_so_a_refused_removal_leaves_it_released() {
    let fixture: RemovalFixture = a_fixture("claim-before-the-first-read");
    let clone_guid = fixture.recorded().clone_guid;
    std::fs::remove_file(
        home_folder(fixture.common())
            .join(binding_name(THE_SLOT))
            .as_path(),
    )
    .expect("the binding goes, as a slot whose add never wrote one");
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
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    // The completion is called directly: the fixture's own `complete` reads the binding to build the entry, which is the
    // very read this control removes.
    let entry: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: THE_SLOT,
    };
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid,
    };
    let input = RemovalCompletion {
        entry: &entry,
        reads: &pool,
        unmount: &unmount,
        staging: &AStagingFolderAControlAnswers::making_nothing(),
        clock: &ScriptedClock,
        check: &probe,
        probe: &probe,
        snapshots: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
        now: "2026-11-25T09:12:44-05:00",
        force: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce::none(),
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: None,
    };
    let stop: RemovalStop =
        complete_the_removal(&input).expect_err("a slot with no binding refuses");
    assert!(
        matches!(stop, RemovalStop::NoBinding { .. }),
        "the binding's own refusal is the one that stops, not {stop:?}"
    );
    assert_eq!(
        the_claim_generations(&fixture),
        vec![1],
        "the claim was taken at the very first step, before the binding was read"
    );
    assert_eq!(
        the_newest_claim_record(&fixture),
        ClaimRecord::Released,
        "and the refusal gave it back"
    );
}

#[test]
fn the_head_gone_removal_takes_the_claim_and_releases_it_at_its_last_step() {
    let fixture: RemovalFixture = RemovalFixture::healthy("claim-head-gone");
    let pool: ScriptedPool = fixture.healthy_pool();
    let recorded = fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let entry: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.common(),
        slot: THE_SLOT,
    };
    let _written = enter_the_removal(
        &entry,
        &pool,
        &unmount,
        &ScriptedClock,
        &AStagingFolderAControlAnswers::making_nothing(),
    )
    .expect("the entry writes the plan");
    let mut plan: DestructionPlan =
        read_the_plan(fixture.common(), recorded.clone_guid).expect("the plan stands");
    plan.head = HeadWord::Gone;
    PlanFolder::open_or_create(fixture.common())
        .expect("the plan folder opens")
        .publish(&plan)
        .expect("the plan is rewritten as a killed head destroy leaves it");
    let absent: AnAbsentClone = AnAbsentClone;
    let empty: LivePool = LivePool::healthy(ORIGIN_OWN_NAME);
    let device: ClearingDevice = ClearingDevice::over(&empty);
    let hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let head: ScriptedHead = ScriptedHead::succeeding(
        fixture.plan_folder(),
        recorded.clone_guid,
        Rc::clone(&hidden),
    );
    let holders: ScriptedHolders = ScriptedHolders::always(a_clear_scan());
    let settle: ScriptedSettle = ScriptedSettle::succeeding();
    let done = complete(&TheCompletion {
        fixture: &fixture,
        pool: &pool,
        check: &absent,
        probe: &absent,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    })
    .expect("the head-gone removal finishes");
    assert_eq!(done.head, HeadWord::Gone);
    assert!(
        done.records.plan_removed,
        "the plan went, which is the order's step before the release"
    );
    assert_eq!(
        done.claim,
        ClaimEnd::Released,
        "the head-gone path releases the claim at its last step too"
    );
    assert_eq!(the_claim_owner(&fixture), None);
    assert!(
        the_claim_generations(&fixture).len() == 1,
        "the head-gone removal took one claim"
    );
}

#[test]
fn a_release_that_cannot_rewrite_its_file_is_reported_and_leaves_the_owner_named() {
    let fixture: RemovalFixture = RemovalFixture::healthy("claim-release-refused");
    let home: PathBuf = home_folder(fixture.common());
    let mut claim =
        take_the_removals_claim(fixture.common(), THE_SLOT).expect("the claim is taken");
    std::fs::set_permissions(home.as_path(), std::fs::Permissions::from_mode(0o500))
        .expect("the folder refuses a new file");
    let end: ClaimEnd = release_at_the_last_step(&mut claim);
    std::fs::set_permissions(home.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the folder takes its mode back");
    match &end {
        ClaimEnd::RefusedToRelease {
            said,
        } => assert!(said.contains("could not be released"), "{said}"),
        other => panic!("a release that cannot write its file is a refusal, not {other:?}"),
    }
    assert_eq!(
        the_claim_owner(&fixture),
        Some(i64::from(std::process::id())),
        "the claim names this process until it ends"
    );
    assert_ne!(
        the_newest_claim_record(&fixture),
        ClaimRecord::Released,
        "the file was not rewritten as released"
    );
}

/// A removal that meets the claim of a running try to settle asks it to let go and takes the claim when it has;
/// a claim no try holds is refused as before.
#[test]
fn a_removal_takes_the_claim_over_from_a_try_that_lets_go() {
    let root: PathBuf = fixture("removal-over-a-try");
    let common: PathBuf = root.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the repository folder");
    let held: RemovalClaim = take_the_removals_claim(common.as_path(), "topic").expect("the claim");
    let home: PathBuf = home_folder(common.as_path());
    let refused: RemovalStop = take_the_claim_over_a_try_to_settle(common.as_path(), "topic")
        .expect_err("no record says the owner is a try");
    assert!(
        matches!(refused, RemovalStop::TheSlotIsClaimed { .. }),
        "{refused:?}"
    );
    let running: Attempt = Attempt {
        state: AttemptState::Running,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", "any", &running).expect("the record writes");
    let watched: PathBuf = home.clone();
    let holder: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        watch_for_the_word(Some((watched.as_path(), "topic")));
        while give_way_if_asked().is_ok() {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        drop(held);
    });
    let taken: RemovalClaim =
        take_the_claim_over_a_try_to_settle(common.as_path(), "topic").expect("the try let go");
    holder.join().expect("the holder ends");
    assert!(
        std::fs::symlink_metadata(home.join("topic.give-way")).is_err(),
        "the word is withdrawn"
    );
    drop(taken);
    remove(root.as_path());
}

/// A short wait a control hands the removal order,
/// long enough to see a release and short enough to bound a broken holder.
fn a_short_wait(span: Duration) -> TheWaitForAHolderToLeave {
    return TheWaitForAHolderToLeave::for_the_own_service(
        span,
        Duration::from_millis(20),
        Duration::from_secs(60),
    );
}

/// One healthy completion over the scripted ZFS seams with the control's claim wait.
fn complete_over_a_healthy_fixture(
    fixture: &RemovalFixture,
    wait: Option<TheWaitForAHolderToLeave>,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>{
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
    let the: TheCompletion<'_> = TheCompletion {
        fixture,
        pool: &pool,
        check: &probe,
        probe: &probe,
        device: &device,
        head: &head,
        holders: &holders,
        settle: &settle,
        cancelling: None,
        budget: the_budget(),
    };
    return complete_in_a_claim_holder_wait(&the, wait);
}

/// Write the slot's first claim naming `purpose` in the note beside it,
/// owned by this live process.
fn write_a_claim_naming_purpose(
    fixture: &RemovalFixture,
    purpose: &str,
) -> PathBuf {
    let path: PathBuf = the_claim_file(fixture, 1);
    let pid: i64 = i64::from(std::process::id());
    let birth: String = current_birth_identity().expect("this process's birth identity");
    let namespace: String = current_pid_namespace().unwrap_or_else(|| return String::from("-"));
    let text: String = format!(
        "monochromatic-git-policy-cli owner-claim v1\npid={pid}\nbirth={birth}\nnamespace={namespace}\n"
    );
    std::fs::write(path.as_path(), text).expect("a claim file in the released versions' text");
    let _note: PathBuf = write_a_note_naming(
        path.as_path(),
        pid,
        birth.as_str(),
        namespace.as_str(),
        purpose,
    );
    return path;
}

/// The commit service's own removal ends during the wait,
/// and its worktree and registration are gone.
#[test]
fn a_removal_that_waits_for_the_services_removal_answers_the_line_when_it_took_the_worktree() {
    let fixture: RemovalFixture = a_fixture("removal-waits-service-removal-gone");
    let home: PathBuf = home_folder(fixture.common());
    let claim_path: PathBuf = write_a_claim_naming_purpose(&fixture, "service-removal");
    let slot_path: PathBuf = fixture.slot_path.clone();
    let registration: PathBuf = fixture.registration.clone();
    let holder: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        std::fs::remove_dir_all(slot_path.as_path()).expect("the worktree goes");
        std::fs::remove_dir_all(registration.as_path()).expect("the registration goes");
        rewrite_as_released(home.as_path(), claim_path.as_path())
            .expect("the holder releases its claim");
    });
    let result =
        complete_over_a_healthy_fixture(&fixture, Some(a_short_wait(Duration::from_secs(5))));
    holder.join().expect("the holder ends");
    remove(fixture.common().parent().expect("the fixture root"));
    let stop: RemovalStop = result.expect_err("the worktree was already removed");
    let answer = the_answer_of_a_stop(stop);
    assert_eq!(answer.code, REMOVED_EXIT_CODE, "{}", answer.lines);
    assert_eq!(answer.lines.lines().count(), 1, "{}", answer.lines);
    assert!(
        answer.lines.contains("had just been removed"),
        "{}",
        answer.lines
    );
    assert!(answer.lines.contains("commit service"), "{}", answer.lines);
}

/// Another removal ends during the wait while the worktree stands,
/// and the typed removal takes over its own work.
#[test]
fn a_removal_that_waits_for_another_removal_takes_the_slot_when_the_worktree_stands() {
    let fixture: RemovalFixture = a_fixture("removal-waits-other-removal-lives");
    let held: RemovalClaim = take_the_removals_claim(fixture.common(), THE_SLOT)
        .expect("the other removal holds the claim");
    let claim_text: String = std::fs::read_to_string(the_claim_file(&fixture, 1).as_path())
        .expect("the claim file reads");
    assert!(
        !claim_text.contains("purpose="),
        "the claim file keeps the released versions' text without a purpose line: {claim_text:?}"
    );
    assert!(
        the_purpose_note_path(the_claim_file(&fixture, 1).as_path()).exists(),
        "the claim's purpose stands in a note beside it"
    );
    let holder: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        drop(held);
    });
    let result =
        complete_over_a_healthy_fixture(&fixture, Some(a_short_wait(Duration::from_secs(5))));
    holder.join().expect("the holder ends");
    let done = result.expect("the typed removal runs once the other removal ends");
    assert_eq!(
        done.claim,
        ClaimEnd::Released,
        "the typed removal ran and released its claim"
    );
    assert_eq!(
        the_claim_generations(&fixture),
        vec![2],
        "the typed removal took the next generation"
    );
    remove(fixture.common().parent().expect("the fixture root"));
}

/// What:
///  A removal taking the claim is held at the seam between publishing its claim and writing its note,
///  and a typed removal that looks at that moment waits for it rather than refusing.
/// Why:
///  The gap between the claim and its note is what made a waiter see the owner as an add and give up;
///  the seam holds that moment open without a pause so the look is the test's own.
#[test]
fn a_waiting_removal_that_looks_while_another_takes_its_claim_waits_and_takes_the_slot() {
    let fixture: RemovalFixture = a_fixture("removal-waits-while-claim-is-taken");
    let common: PathBuf = fixture.common().to_path_buf();
    let home: PathBuf = home_folder(common.as_path());
    let slot: String = String::from(THE_SLOT);
    let (reached_tx, reached_rx) = std::sync::mpsc::channel::<()>();
    let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
    let taker_home: PathBuf = home.clone();
    let taker_slot: String = slot.clone();
    let taker: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        let mut reached = Some(reached_tx);
        let mut go = Some(go_rx);
        let outcome = take_claim_with_purpose_seamed(
            taker_home.as_path(),
            claim_prefix(taker_slot.as_str()).as_os_str(),
            ClaimPurpose::Removal,
            &mut || {},
            &mut || {
                if let Some(sender) = reached.take() {
                    let _sent: Result<(), std::sync::mpsc::SendError<()>> = sender.send(());
                }
                if let Some(receiver) = go.take() {
                    let _waited: Result<(), std::sync::mpsc::RecvTimeoutError> =
                        receiver.recv_timeout(Duration::from_secs(30));
                }
            },
            &mut || {},
        )
        .expect("the taker reads the claim folder");
        match outcome {
            ClaimOutcome::Held(mut claim) => {
                claim.release().expect("the taker gives the claim back");
            }
            ClaimOutcome::Busy(owner) => {
                panic!("the taker expected the free slot, found {}", owner.pid)
            }
        }
    });
    reached_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the taker reached the moment its claim stands before its note is written");
    let go_at_first_wait = go_tx.clone();
    let wait: TheWaitForAHolderToLeave =
        a_short_wait(Duration::from_secs(5)).with_wait_hook(Box::new(move || {
            let _sent: Result<(), std::sync::mpsc::SendError<()>> = go_at_first_wait.send(());
        }));
    let taken: Result<TheClaimTheOrderTook, RemovalStop> = take_the_claim_for_the_order(
        common.as_path(),
        THE_SLOT,
        ClaimPurpose::Removal,
        Some(&wait),
        None,
    );
    let _unblock: Result<(), std::sync::mpsc::SendError<()>> = go_tx.send(());
    taker.join().expect("the taker ends");
    let failure: Option<String> = match &taken {
        Ok(TheClaimTheOrderTook::Held(_)) => None,
        Ok(TheClaimTheOrderTook::JustRemoved {
            ..
        }) => Some(String::from(
            "the worktree stands, so the order should hold the claim rather than answer it was just removed",
        )),
        Err(stop) => Some(stop.message()),
    };
    let waited: bool = wait.did_wait();
    remove(fixture.common().parent().expect("the fixture root"));
    assert!(failure.is_none(), "{}", failure.unwrap_or_default());
    assert!(
        waited,
        "the waiting removal waited for the taker rather than refusing at once"
    );
}

/// What:
///  A removal giving its claim back is held at the seam between replacing its claim and removing its note,
///  and a typed removal that looks at that moment takes the slot rather than refusing.
/// Why:
///  The gap between the claim and its note is what made a waiter see the owner as an add and give up;
///  the seam holds that moment open without a pause so the look is the test's own.
#[test]
fn a_waiting_removal_that_looks_while_another_gives_back_its_claim_takes_the_slot() {
    let fixture: RemovalFixture = a_fixture("removal-waits-while-claim-is-given-back");
    let common: PathBuf = fixture.common().to_path_buf();
    let home: PathBuf = home_folder(common.as_path());
    let slot: String = String::from(THE_SLOT);
    let (reached_tx, reached_rx) = std::sync::mpsc::channel::<()>();
    let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
    let giver_common: PathBuf = common.clone();
    let giver_slot: String = slot.clone();
    let giver_home: PathBuf = home.clone();
    let giver: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        let mut held: RemovalClaim =
            take_the_removals_claim(giver_common.as_path(), giver_slot.as_str())
                .expect("the giver takes the claim");
        let claim_path: PathBuf = held.path().to_path_buf();
        let mut reached = Some(reached_tx);
        let mut go = Some(go_rx);
        rewrite_as_released_seamed(giver_home.as_path(), claim_path.as_path(), &mut || {
            if let Some(sender) = reached.take() {
                let _sent: Result<(), std::sync::mpsc::SendError<()>> = sender.send(());
            }
            if let Some(receiver) = go.take() {
                let _waited: Result<(), std::sync::mpsc::RecvTimeoutError> =
                    receiver.recv_timeout(Duration::from_secs(30));
            }
        })
        .expect("the giver rewrites its claim as released");
        hand_the_claim_to_the_child(&mut held);
    });
    reached_rx
        .recv_timeout(Duration::from_secs(30))
        .expect("the giver reached the moment between the two writes of its release");
    let taken: Result<TheClaimTheOrderTook, RemovalStop> = take_the_claim_for_the_order(
        common.as_path(),
        THE_SLOT,
        ClaimPurpose::Removal,
        Some(&a_short_wait(Duration::from_secs(5))),
        None,
    );
    let _unblock: Result<(), std::sync::mpsc::SendError<()>> = go_tx.send(());
    giver.join().expect("the giver ends");
    let failure: Option<String> = match &taken {
        Ok(TheClaimTheOrderTook::Held(_)) => None,
        Ok(TheClaimTheOrderTook::JustRemoved {
            ..
        }) => Some(String::from(
            "the worktree stands, so the order should hold the claim rather than answer it was just removed",
        )),
        Err(stop) => Some(stop.message()),
    };
    let generations: Vec<u64> = the_claim_generations(&fixture);
    remove(fixture.common().parent().expect("the fixture root"));
    assert!(failure.is_none(), "{}", failure.unwrap_or_default());
    assert_eq!(
        generations,
        vec![2],
        "the waiting removal took the next generation"
    );
}

/// What:
///  A waiter that just saw a removal as the owner looks again
///  when that same owner stands without its note,
///  and ends at its bound rather than refusing at once.
/// Why:
///  An installed release removes the note before it marks its claim released,
///  so a newer waiter meets that gap too;
///  looking again keeps it waiting for the same owner until released.
#[test]
fn a_waiting_removal_that_saw_its_holder_as_a_removal_looks_again_when_the_same_owner_stands_without_a_note()
 {
    let fixture: RemovalFixture = a_fixture("removal-waits-same-owner-without-note");
    let held: RemovalClaim =
        take_the_removals_claim(fixture.common(), THE_SLOT).expect("the holder takes the claim");
    let claim_path: PathBuf = the_claim_file(&fixture, 1);
    let note_path: PathBuf = the_purpose_note_path(claim_path.as_path());
    let wait: TheWaitForAHolderToLeave =
        a_short_wait(Duration::from_millis(200)).with_wait_hook(Box::new(move || {
            let _removed: std::io::Result<()> = std::fs::remove_file(note_path.as_path());
        }));
    let result: Result<TheClaimTheOrderTook, RemovalStop> = take_the_claim_for_the_order(
        fixture.common(),
        THE_SLOT,
        ClaimPurpose::Removal,
        Some(&wait),
        None,
    );
    drop(held);
    remove(fixture.common().parent().expect("the fixture root"));
    let stop: RemovalStop = match result {
        Err(stop) => stop,
        Ok(TheClaimTheOrderTook::Held(_)) => {
            panic!("the holder never gave its claim back, so the waiter must not hold the slot")
        }
        Ok(TheClaimTheOrderTook::JustRemoved {
            ..
        }) => panic!("the holder never gave its claim back, so nothing was just removed"),
    };
    match &stop {
        RemovalStop::TheSlotIsClaimed {
            waited,
            ..
        } => assert_eq!(
            *waited,
            Some(Duration::from_millis(200)),
            "the waiter looked again and ended at its bound"
        ),
        other => panic!("the claim refusal is the one that stops the removal, not {other:?}"),
    }
    let message: String = stop.message();
    assert!(
        message.contains("another command holds the lock on the worktree"),
        "{message}"
    );
    assert!(
        message.contains("waited 200 ms"),
        "the refusal says how long it waited: {message}"
    );
}

/// Another removal never ends,
/// and the refusal comes at the bound with how long this removal waited.
#[test]
fn a_removal_that_waits_for_a_removal_forever_refuses_at_the_bound_and_names_the_wait() {
    let fixture: RemovalFixture = a_fixture("removal-waits-forever-bound");
    let held: RemovalClaim =
        take_the_removals_claim(fixture.common(), THE_SLOT).expect("the holder takes the claim");
    let began: Instant = Instant::now();
    let result =
        complete_over_a_healthy_fixture(&fixture, Some(a_short_wait(Duration::from_millis(300))));
    let elapsed: Duration = began.elapsed();
    drop(held);
    remove(fixture.common().parent().expect("the fixture root"));
    let stop: RemovalStop = result.expect_err("the holder never ends");
    assert!(
        elapsed >= Duration::from_millis(300),
        "the removal waited its bound: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "the removal refused soon after its bound: {elapsed:?}"
    );
    let message: String = stop.message();
    assert!(
        message.contains("another command holds the lock on the worktree"),
        "{message}"
    );
    assert!(
        !message.contains("refused rather than queued"),
        "a removal that waited must not say the worktree is refused rather than queued: {message}"
    );
    assert!(
        message.contains("waited 300 ms"),
        "the refusal says how long it waited: {message}"
    );
}

/// An add holds the claim,
/// and the typed removal refuses at once with today's sentence.
#[test]
fn a_removal_meeting_an_adds_claim_refuses_at_once() {
    let fixture: RemovalFixture = a_fixture("removal-meets-an-adds-claim");
    let _claim_path: PathBuf = write_a_claim_naming_purpose(&fixture, "add");
    let began: Instant = Instant::now();
    let result =
        complete_over_a_healthy_fixture(&fixture, Some(a_short_wait(Duration::from_secs(5))));
    let elapsed: Duration = began.elapsed();
    remove(fixture.common().parent().expect("the fixture root"));
    let stop: RemovalStop = result.expect_err("an add's claim refuses the removal");
    assert!(
        matches!(stop, RemovalStop::TheSlotIsClaimed { .. }),
        "{stop:?}"
    );
    assert!(
        elapsed < Duration::from_secs(1),
        "the removal refused at once: {elapsed:?}"
    );
    let message: String = stop.message();
    assert!(
        message.contains("another command holds the lock on the worktree"),
        "{message}"
    );
    assert!(
        message.contains("an unfinished removal is refused rather than queued"),
        "{message}"
    );
    assert!(!message.contains("waited"), "{message}");
}

/// What:
///  A cancel holds the slot's claim,
///  and a typed removal refuses at once rather than waiting behind it.
/// Why:
///  A cancel is not a removal,
///  so nothing waits behind it.
#[test]
fn a_typed_removal_refuses_at_once_behind_the_cancels_claim() {
    let fixture: RemovalFixture = a_fixture("removal-meets-a-cancels-claim");
    let cancel: LiveTheRemovalClaim<'_> = LiveTheRemovalClaim {
        common_dir: fixture.common(),
    };
    let held: HeldClaim = cancel.take(THE_SLOT).expect("the cancel holds the claim");
    let result =
        complete_over_a_healthy_fixture(&fixture, Some(a_short_wait(Duration::from_millis(300))));
    drop(held);
    remove(fixture.common().parent().expect("the fixture root"));
    let stop: RemovalStop = result.expect_err("a cancel's claim refuses the removal");
    match &stop {
        RemovalStop::TheSlotIsClaimed {
            waited,
            ..
        } => assert!(
            waited.is_none(),
            "a typed removal refuses at once rather than waiting: {waited:?}"
        ),
        other => panic!("the claim refusal is the one that stops the removal, not {other:?}"),
    }
    let message: String = stop.message();
    assert!(!message.contains("waited"), "{message}");
}

/// A note of an earlier owner is not believed as the present owner's purpose.
#[test]
fn a_note_of_an_earlier_owner_is_not_believed() {
    let fixture: RemovalFixture = a_fixture("removal-note-earlier-owner");
    let held: RemovalClaim =
        take_the_removals_claim(fixture.common(), THE_SLOT).expect("the removal holds the claim");
    let claim_path: PathBuf = the_claim_file(&fixture, 1);
    let _note: PathBuf = write_a_note_naming(
        claim_path.as_path(),
        unused_pid_for_tests(),
        "linux:not-a-birth",
        "-",
        "removal",
    );
    let result =
        complete_over_a_healthy_fixture(&fixture, Some(a_short_wait(Duration::from_millis(300))));
    drop(held);
    remove(fixture.common().parent().expect("the fixture root"));
    let stop: RemovalStop = result.expect_err("an earlier owner's note is not believed");
    match &stop {
        RemovalStop::TheSlotIsClaimed {
            waited,
            ..
        } => assert!(
            waited.is_none(),
            "the unknown purpose refuses at once: {waited:?}"
        ),
        other => panic!("the claim refusal is the one that stops the removal, not {other:?}"),
    }
    let message: String = stop.message();
    assert!(!message.contains("waited"), "{message}");
}

/// What:
///  The released decoder's reading of a claim file,
///  copied from release 0.6.1-alpha.151
///  (the same decoder in 0.6.1-alpha.149, .150 and .151),
///  so a line this release adds to a claim file cannot break older releases unseen.
/// Why:
///  Services of older releases run beside this one,
///  and a claim line they do not know makes them tell a person to remove a live claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReleasedClaim = { kind: 'released' } | { kind: 'owned'; pid: number; birth: string; namespace?: string; forcedActSince?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
enum ReleasedClaimRecord {
    Released,
    Owned {
        pid: i64,
        birth: String,
        namespace: Option<String>,
        forced_act_since: Option<String>,
    },
}

/// The header release 0.6.1-alpha.151's decoder accepts.
const RELEASED_CLAIM_HEADER: &str = "monochromatic-git-policy-cli owner-claim v1";

/// The forced act line release 0.6.1-alpha.151's decoder accepts.
const RELEASED_FORCED_ACT_LINE: &str = "act=forced-act";

/// The since prefix release 0.6.1-alpha.151's decoder accepts.
const RELEASED_SINCE_PREFIX: &str = "since=";

/// What:
///  The decoder of release 0.6.1-alpha.151's claim file,
///  copied word for word.
/// Why:
///  The control must pass through the released decoder itself,
///  not through this release's decoder,
///  so every line this release writes is judged as an older command reads it.
fn released_decode(text: &str) -> Option<ReleasedClaimRecord> {
    let mut lines = text.lines();
    let earlier_header: String =
        RELEASED_CLAIM_HEADER.replacen(DATA_FOLDER.current, DATA_FOLDER.earlier, 1);
    let first: &str = lines.next()?;
    if first != RELEASED_CLAIM_HEADER && first != earlier_header {
        return None;
    }
    let second: &str = lines.next()?;
    if second == "released" {
        return Some(ReleasedClaimRecord::Released);
    }
    let pid: i64 = second.strip_prefix("pid=")?.parse().ok()?;
    if pid <= 0 {
        return None;
    }
    let birth: String = lines.next()?.strip_prefix("birth=")?.to_string();
    let namespace: String = lines.next()?.strip_prefix("namespace=")?.to_string();
    if birth.is_empty() {
        return None;
    }
    let forced_act_since: Option<String> = match lines.next() {
        None => None,
        Some(RELEASED_FORCED_ACT_LINE) => {
            let since: &str = lines.next()?.strip_prefix(RELEASED_SINCE_PREFIX)?;
            if since.is_empty() {
                return None;
            }
            Some(String::from(since))
        }
        Some(_other) => return None,
    };
    return Some(ReleasedClaimRecord::Owned {
        pid,
        birth,
        namespace: if namespace == "-" {
            None
        } else {
            Some(namespace)
        },
        forced_act_since,
    });
}

/// A copy of `text` whose owner lines name a dead process.
fn a_dead_owners_copy_of_claim(
    text: &str,
    dead_pid: i64,
    dead_birth: &str,
) -> String {
    let mut copy: String = String::new();
    for line in text.lines() {
        if line.starts_with("pid=") {
            copy.push_str(format!("pid={dead_pid}\n").as_str());
        } else if line.starts_with("birth=") {
            copy.push_str(format!("birth={dead_birth}\n").as_str());
        } else {
            copy.push_str(line);
            copy.push('\n');
        }
    }
    return copy;
}

/// What:
///  The released decoder reads a removal's claim,
///  both a live owner's and a dead owner's.
/// Why:
///  An older release beside this one must not meet a line it refuses.
#[test]
fn the_released_decoder_reads_a_removals_claim_live_and_dead() {
    let fixture: RemovalFixture = a_fixture("released-decoder-removal-claim");
    let held: RemovalClaim =
        take_the_removals_claim(fixture.common(), THE_SLOT).expect("the removal holds the claim");
    let live_text: String = std::fs::read_to_string(the_claim_file(&fixture, 1).as_path())
        .expect("the claim file reads");
    let dead_pid: i64 = unused_pid_for_tests();
    let dead_birth: &str = "linux:not-a-birth";
    let dead_text: String = a_dead_owners_copy_of_claim(live_text.as_str(), dead_pid, dead_birth);
    let live: Option<ReleasedClaimRecord> = released_decode(live_text.as_str());
    let dead: Option<ReleasedClaimRecord> = released_decode(dead_text.as_str());
    drop(held);
    remove(fixture.common().parent().expect("the fixture root"));
    assert!(
        matches!(
            live,
            Some(ReleasedClaimRecord::Owned {
                pid,
                ..
            }) if pid == i64::from(std::process::id())
        ),
        "the released decoder reads a live removal's claim {live_text:?}"
    );
    assert!(
        matches!(
            dead,
            Some(ReleasedClaimRecord::Owned {
                pid,
                ..
            }) if pid == dead_pid
        ),
        "the released decoder reads a dead removal's claim {dead_text:?}"
    );
}
