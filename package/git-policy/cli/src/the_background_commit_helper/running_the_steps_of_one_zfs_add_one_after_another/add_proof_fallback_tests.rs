//! What:
//!  Controls for the proof-refusal fallback that finishes a slot with Git's own checkout.
//! Why:
//!  A kill during that checkout leaves the add's binding naming the clone it already set aside;
//!  the next add at the same slot must finish the checkout instead of setting the clone aside again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const end = await resumeAProofSettle(steps, record);
//! ```

/// Import what the resumed settle answers.
/// What:
///  `resume_a_proof_settle` continues the settle the marker names,
///  and `ResumedSettle` is the ending it answers with.
/// Why:
///  The control runs the entry point a rerun reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resumeAProofSettle, type ResumedSettle } from './add_proof_settle';
/// ```
use super::super::add_proof_settle::{
    ResumedSettle,
    resume_a_proof_settle,
};
/// Import the settle marker writer and its fallback word.
/// What:
///  `write_settle_marker` publishes the marker a killed command leaves,
///  and `SettleNext::Fallback` says the marker continues Git's own checkout.
/// Why:
///  The state a rerun meets is the marker an interrupted fallback wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SettleNext, writeSettleMarker } from './add_proof_retry';
/// ```
use super::super::add_proof_retry::{
    SettleNext,
    write_settle_marker,
};
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::{
    BoundSlotRemovalAnswer,
    RemovalReads,
    TheRemovalsReadings,
    TheSlotRemoval,
    the_removal_with,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::{
    SnapshotSource,
    common_source,
};
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotsCleanliness;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::{
    ScriptedMountTable,
    row,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::IntentReading;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::reading_the_live_state_of_one_clone_slot::slot_state_live_read::{
    CloneIntentReads,
    SlotReadingSources,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::main_identity;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::Steps;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::RouteFacts;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::{
    AddNames,
    Stops,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::{
    given_up_clones,
    given_up_folder,
    given_up_key,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
    open_or_create_home,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::{
    fixture,
    git_context,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;
use std::cell::RefCell;
use std::ffi::OsString;
use std::path::PathBuf;

/// A mount-intent source that answers no clone has an intent set.
/// Why:
///  The removal's stand-in sources ask it before the refusal that never reads a pool.
struct NoIntent;

impl CloneIntentReads for NoIntent {
    fn intent_of(
        &self,
        _clone: &str,
    ) -> Result<IntentReading, String> {
        return Ok(IntentReading::Absent);
    }
}

/// A cleanliness reader that no unforced removal in this control may reach.
/// Why:
///  The refusal happens before any file is read,
/// and reaching this proves the order changed.
struct NoCleanlinessRead;

impl TheSlotsCleanliness for NoCleanlinessRead {
    fn the_slot_is_clean(
        &self,
        _places: &crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotToCheck<'_>,
    ) -> Result<(), CleanRefusal> {
        panic!("an unforced removal of a set-aside clone reached the cleanliness proof");
    }
}

/// What:
///  One add whose Git checkout was interrupted after its clone was set aside.
/// Why:
///  The rerun must skip clone work and finish the checkout at the same slot,
///  leaving the set-aside copy's records for the commit service.
#[test]
fn a_rerun_after_an_interrupted_checkout_ends_with_a_whole_worktree() {
    let root: PathBuf =
        std::fs::canonicalize(fixture("fallback-resume-after-set-aside")).expect("the root");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the repository");
    std::fs::write(repo.join("kept.txt"), b"kept\n").expect("the first tracked file");
    std::fs::write(repo.join("second.txt"), b"second\n").expect("the second tracked file");
    age(repo.join("kept.txt").as_path());
    age(repo.join("second.txt").as_path());
    git(repo.as_path(), &["add", "--", "kept.txt", "second.txt"]);
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=fixture",
            "--",
            "kept.txt",
            "second.txt",
        ],
    );
    let slot: PathBuf = root.join("worktrees").join("topic");
    std::fs::create_dir_all(slot.parent().expect("the worktrees folder"))
        .expect("the worktrees folder");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            slot.to_str().expect("a UTF-8 slot path"),
            "HEAD",
        ],
    );
    let common: PathBuf = repo.join(".git");
    let registration: PathBuf = common.join("worktrees").join("topic");
    let pointer: Vec<u8> = std::fs::read(slot.join(".git")).expect("the pointer reads");
    let mut record = record_naming(
        Phase::Settling,
        slot.as_path(),
        registration.as_path(),
        Some(pointer),
    );
    record.settle_reason = Some(SettleReason::Proof);
    record.repository = common.as_os_str().as_encoded_bytes().to_vec();
    record.repository_identity =
        FolderIdentity::of_folder(common.as_path()).expect("the common directory's identity");
    record.slot_identity =
        Some(FolderIdentity::of_folder(slot.as_path()).expect("the slot's identity"));
    record.registration_identity = Some(
        FolderIdentity::of_folder(registration.as_path()).expect("the registration's identity"),
    );
    let home: std::fs::File = open_or_create_home(common.as_path()).expect("the record home");
    let home_path: PathBuf = home_folder(common.as_path());
    write_binding(&home, "topic", &record).expect("the add's binding");
    let key: String = given_up_key(
        record
            .clone_guid
            .expect("a settling record names its clone"),
    );
    let given_up: PathBuf = given_up_folder(common.as_path()).join(key.as_str());
    std::fs::create_dir_all(given_up.as_path()).expect("the set-aside folder");
    let given_up_home: std::fs::File =
        std::fs::File::open(given_up.as_path()).expect("the set-aside folder opens");
    write_binding(&given_up_home, key.as_str(), &record).expect("the set-aside binding");
    write_settle_marker(
        home_path.as_path(),
        "topic",
        &record.nonce,
        SettleNext::Fallback,
        2,
        "both proof attempts refused",
        None,
    )
    .expect("the settle marker");
    std::fs::write(slot.join("kept.txt"), b"half a checkout\n")
        .expect("the changed file a half checkout left");
    let mounts: ScriptedMountTable =
        ScriptedMountTable::holding(&[row(1, 0, "/", "/", "zfs", "tank/ROOT")]);
    let intents: NoIntent = NoIntent;
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let refused: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: slot.as_path(),
            common_dir: common.as_path(),
            force: RemovalForce::none(),
            cleanliness: &NoCleanlinessRead,
            forced_arm: &TheArmThatEndsNothing,
            compare_clone_cleanup: &no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable("this control reads no pool"),
            sources: &sources,
        },
    )
    .expect("an unforced removal of a set-aside slot refuses");
    assert_eq!(refused.code, REFUSED_EXIT_CODE);
    assert!(
        refused
            .stderr
            .contains("run the same `git worktree add` again"),
        "the refusal names the add again: {}",
        refused.stderr
    );
    assert!(
        refused.stderr.contains("git worktree remove --force"),
        "the refusal names the force: {}",
        refused.stderr
    );
    assert!(
        home_path.join(binding_name("topic")).exists(),
        "the binding stands after the unforced refusal"
    );
    let route: RouteFacts = RouteFacts {
        source_root: repo.clone(),
        common_dir: common.clone(),
        git_dir: common.clone(),
        destination: slot.clone(),
        slot: String::from("topic"),
        checkout_dataset: record.checkout_dataset.clone(),
        container_dataset: String::from("tank/clones"),
        pool: String::from("tank"),
    };
    let names: AddNames = AddNames {
        nonce: record.nonce.clone(),
        origin_snapshot: record.origin_snapshot.clone(),
        clone_dataset: record.clone_dataset.clone(),
        request: record.request.clone(),
    };
    let context = git_context();
    let source: SnapshotSource =
        common_source(&context, &main_identity(repo.as_path())).expect("a clean source");
    let plan: AddPlan = AddPlan {
        destination: slot.clone(),
        insert_at: 2,
        quiet: false,
        target: Some(OsString::from("HEAD")),
        checks_out_a_branch: false,
    };
    let device_file: PathBuf = root.join("a-file-opened-as-the-device");
    std::fs::write(
        device_file.as_path(),
        b"the resumed checkout makes no pool request",
    )
    .expect("the device file");
    let device: OpenedDevice = OpenedDevice {
        device: ZfsDevice::open_at(device_file.as_path()).expect("the device file opens"),
    };
    let stops: Stops = Stops::none();
    let arguments: Vec<OsString> = [
        String::from("worktree"),
        String::from("add"),
        slot.display().to_string(),
        String::from("HEAD"),
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let steps: Steps<'_> = Steps {
        route: &route,
        names: &names,
        source: &source,
        plan: &plan,
        context: &context,
        home: &home,
        home_path: home_path.as_path(),
        device: &device,
        checkout_guid: DatasetGuid::parse("4815162342109876543").expect("the checkout guid"),
        pool_guid: DatasetGuid::parse("17293822569102704641").expect("the pool guid"),
        arguments: arguments.as_slice(),
        real_git: context.real_git.as_path(),
        overlay: context.overlay.as_slice(),
        quiet: false,
        stops: &stops,
        out: RefCell::new(Vec::new()),
        holder_wait: TheWaitForAHolderToLeave::for_an_add(),
    };
    let resumed: ResumedSettle =
        resume_a_proof_settle(&steps, &mut record).expect("the rerun finishes the checkout");
    assert!(
        matches!(resumed, ResumedSettle::FellBack(_)),
        "the rerun answers the fallback's lines"
    );
    assert_eq!(
        std::fs::read(slot.join("kept.txt")).expect("the tracked file is checked out"),
        b"kept\n"
    );
    assert_eq!(
        std::fs::read(slot.join("second.txt")).expect("the second tracked file is checked out"),
        b"second\n"
    );
    assert!(
        registration.join("index").is_file(),
        "the worktree's index stands, so Git can use the folder"
    );
    assert!(
        !home_path.join(binding_name("topic")).exists(),
        "the add's binding is removed once the checkout finished"
    );
    assert!(
        !home_path.join("topic.settle").exists(),
        "the settle marker is removed once the checkout finished"
    );
    let standing = given_up_clones(common.as_path());
    assert_eq!(
        standing.len(),
        1,
        "the set-aside copy stays for the commit service"
    );
    assert_eq!(standing[0].record.clone_dataset, record.clone_dataset);
    remove(root.as_path());
}
