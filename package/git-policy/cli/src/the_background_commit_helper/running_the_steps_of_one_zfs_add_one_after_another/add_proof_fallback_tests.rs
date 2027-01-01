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
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_fallback_safe_checkout::entries_beside_the_pointer;
use super::super::add_proof_settle::{
    ResumedSettle,
    resume_a_proof_settle,
};
use super::super::add_route_steps_waiting::resume_the_mount;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::{
    FillTreeProof,
    read_fill_tree_proof,
};
/// Import the question whether Git's own checkout already ended in a slot.
/// What:
///  `gits_own_checkout_ended` reads the registration's index,
///  the slot folder's entries and the clone's mount.
/// Why:
///  One control takes the slot's files away and asks again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitsOwnCheckoutEnded } from './add_proof_fallback_checkout';
/// ```
use super::super::add_proof_fallback_checkout::gits_own_checkout_ended;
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
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::the_removal_with;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    RemovalReads,
    TheRemovalsReadings,
    TheSlotRemoval,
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
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_synchronize::synchronize_created_worktree_noting;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_amount::amount_a_copy_would_take;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
use super::super::add_proof_fallback_finish::{
    finish_the_ignored_state_and_repair,
    what_the_worktree_has_and_what_comes,
};
use super::super::add_route_run_end::TheAddsRepair;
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
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    fixture,
    git_text,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;
use std::cell::RefCell;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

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
    let exclude: PathBuf = repo.join(".git").join("info").join("exclude");
    if let Some(parent) = exclude.parent() {
        std::fs::create_dir_all(parent).expect("the git exclude folder");
    }
    std::fs::write(exclude.as_path(), b"node_modules/\n").expect("the ignore rule");
    for (folder, wanted) in [
        (repo.join("node_modules").join("usable"), "root-usable"),
        (
            repo.join("packages")
                .join("one")
                .join("node_modules")
                .join("usable"),
            "package-usable",
        ),
    ] {
        std::fs::create_dir_all(folder.as_path()).expect("the ignored folder");
        let program: PathBuf = folder.join("print.sh");
        std::fs::write(
            program.as_path(),
            format!("#!/bin/sh\necho {wanted}\n").as_bytes(),
        )
        .expect("the ignored program");
        std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o755))
            .expect("the ignored program's mode");
    }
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
        matches!(&resumed, ResumedSettle::FellBack(_)),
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
    for (relative, wanted) in [
        ("node_modules/usable/print.sh", "root-usable"),
        (
            "packages/one/node_modules/usable/print.sh",
            "package-usable",
        ),
    ] {
        let program: PathBuf = slot.join(relative);
        // What: one short copied program runs inside the fixture.
        // Why:  the wait has a bound of its own, as every child wait of this crate has.
        const PROGRAM_BOUND: Duration = Duration::from_secs(10);
        let mut command = std::process::Command::new(program.as_path());
        command.current_dir(slot.as_path());
        let output = output_of_within_bound(&mut command, PROGRAM_BOUND)
            .expect("the copied ignored program runs");
        assert!(
            output.status.success(),
            "the copied ignored program {relative} runs: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        assert_eq!(
            String::from_utf8_lossy(output.stdout.as_slice()).trim(),
            wanted,
            "the copied ignored program {relative} answers from the new worktree"
        );
    }
    if let ResumedSettle::FellBack(lines) = &resumed {
        let last: String = lines
            .iter()
            .flat_map(|line| return line.lines())
            .filter(|line| return !line.trim().is_empty())
            .next_back()
            .unwrap_or("")
            .to_string();
        assert!(
            last.contains("ignored files") && last.contains("`node_modules`"),
            "the last line says what the worktree has: {last}"
        );
    }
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

/// What:
///  A second add at a slot whose Git checkout already wrote its index keeps a person's edits,
///  staged change,
///  commit and untracked file,
///  and removes only the add's records.
/// Why:
///  Git writes the index at the end of a checkout,
///  so an index names a slot whose checkout ended;
///  running the checkout again would reset the person's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(resumeAPoofSettle(steps, record).kind).toBe('fell-back');
/// ```
#[test]
fn a_rerun_after_a_finished_checkout_keeps_edits_stages_a_commit_and_an_untracked_file() {
    a_rerun_keeps_the_persons_work("fallback-rerun-keeps-work", false);
}

/// The same work stays when a Git command of the person died in the finished worktree and left its `index.lock`:
/// the lock goes,
/// and the index with the staged change is not written anew.
#[test]
fn a_rerun_at_a_dead_lock_beside_a_finished_index_keeps_the_staged_change() {
    a_rerun_keeps_the_persons_work("fallback-rerun-dead-lock-keeps-stage", true);
}

/// A slot folder that cannot be listed is refused and never taken for an empty one,
/// whose checkout would write over what stands there.
#[test]
fn a_slot_folder_that_cannot_be_listed_is_not_taken_for_empty() {
    let root: PathBuf = std::fs::canonicalize(fixture("fallback-unlisted-slot")).expect("the root");
    let refused = entries_beside_the_pointer(root.join("no-such-folder").as_path());
    assert!(refused.is_err(), "the unreadable folder is refused");
    remove(root.as_path());
}

/// Run the same add again at a slot whose checkout ended and where a person worked,
/// with or without a dead `index.lock` beside the index.
fn a_rerun_keeps_the_persons_work(
    fixture_name: &str,
    a_dead_lock_stands: bool,
) {
    let root: PathBuf = std::fs::canonicalize(fixture(fixture_name)).expect("the root");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the repository");
    std::fs::write(repo.join("kept.txt"), b"kept\n").expect("the first tracked file");
    std::fs::write(repo.join("second.txt"), b"second\n").expect("the second tracked file");
    std::fs::write(repo.join("committed.txt"), b"committed base\n")
        .expect("the third tracked file");
    age(repo.join("kept.txt").as_path());
    age(repo.join("second.txt").as_path());
    age(repo.join("committed.txt").as_path());
    git(
        repo.as_path(),
        &["add", "--", "kept.txt", "second.txt", "committed.txt"],
    );
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=fixture",
            "--",
            "kept.txt",
            "second.txt",
            "committed.txt",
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
    git(slot.as_path(), &["reset", "--hard", "--quiet"]);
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
    std::fs::write(slot.join("committed.txt"), b"committed in slot\n").expect("the committed edit");
    git(slot.as_path(), &["add", "--", "committed.txt"]);
    git(
        slot.as_path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "--message=person",
            "--",
            "committed.txt",
        ],
    );
    std::fs::write(slot.join("second.txt"), b"staged in slot\n").expect("the staged edit");
    git(slot.as_path(), &["add", "--", "second.txt"]);
    std::fs::write(slot.join("kept.txt"), b"edited in slot\n").expect("the edited file");
    std::fs::write(slot.join("untracked.txt"), b"untracked in slot\n").expect("the untracked file");
    if a_dead_lock_stands {
        std::fs::write(registration.join("index.lock"), b"").expect("the dead lock");
    }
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
        resume_a_proof_settle(&steps, &mut record).expect("the rerun finishes the add");
    assert!(
        matches!(resumed, ResumedSettle::FellBack(_)),
        "the rerun answers the fallback's lines"
    );
    assert_eq!(
        std::fs::read(slot.join("kept.txt")).expect("the edited file stays"),
        b"edited in slot\n"
    );
    assert_eq!(
        std::fs::read(slot.join("second.txt")).expect("the staged file stays"),
        b"staged in slot\n"
    );
    assert_eq!(
        std::fs::read(slot.join("committed.txt")).expect("the committed file stays"),
        b"committed in slot\n"
    );
    assert_eq!(
        std::fs::read(slot.join("untracked.txt")).expect("the untracked file stays"),
        b"untracked in slot\n"
    );
    let status: String = git_text(slot.as_path(), &["status", "--porcelain"]);
    assert!(status.contains(" M kept.txt"), "the edit stays: {status}");
    assert!(
        status.contains("M  second.txt"),
        "the stage stays: {status}"
    );
    assert!(
        status.contains("?? untracked.txt"),
        "the untracked file stays: {status}"
    );
    assert!(
        !home_path.join(binding_name("topic")).exists(),
        "the add's binding is removed once the checkout finished"
    );
    assert!(
        !home_path.join("topic.settle").exists(),
        "the settle marker is removed once the checkout finished"
    );
    remove(root.as_path());
}

/// What:
///  An index in the registration counts as a finished checkout only while files stand in the slot.
/// Why:
///  The add's own fill publishes an index before its clone's `.git` is exchanged,
///  so once that clone is gone the slot holds only the pointer:
///  skipping the checkout there would leave a worktree whose every file reads as deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(join(slot, 'kept.txt')); expect(gitsOwnCheckoutEnded(slot, 'topic', record)).toBe(false);
/// ```
#[test]
fn an_index_over_a_slot_holding_only_its_pointer_is_no_finished_checkout() {
    let root: PathBuf =
        std::fs::canonicalize(fixture("fallback-index-without-files")).expect("the root");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the repository");
    std::fs::write(repo.join("kept.txt"), b"kept\n").expect("the tracked file");
    git(repo.as_path(), &["add", "--", "kept.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=fixture", "--", "kept.txt"],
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
    let registration: PathBuf = repo.join(".git").join("worktrees").join("topic");
    let pointer: Vec<u8> = std::fs::read(slot.join(".git")).expect("the pointer reads");
    let record = record_naming(
        Phase::Settling,
        slot.as_path(),
        registration.as_path(),
        Some(pointer),
    );
    /// Whether the slot counts as finished now.
    fn ended(
        slot: &std::path::Path,
        record: &crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord,
    ) -> bool {
        return match gits_own_checkout_ended(slot, "topic", record) {
            Ok(answer) => answer,
            Err(refusal) => panic!("the slot reads: {}", refusal.message),
        };
    }
    assert!(
        !ended(slot.as_path(), &record),
        "no index stands before the checkout"
    );
    git(slot.as_path(), &["reset", "--hard", "--quiet"]);
    assert!(
        registration.join("index").is_file(),
        "the checkout wrote the index"
    );
    assert!(
        ended(slot.as_path(), &record),
        "an index and the checked out files stand"
    );
    for entry in std::fs::read_dir(slot.as_path()).expect("the slot lists") {
        let path: PathBuf = entry.expect("the entry").path();
        if path != slot.join(".git") {
            std::fs::remove_file(path.as_path()).expect("the checked out file goes");
        }
    }
    assert!(
        !ended(slot.as_path(), &record),
        "an index over a slot holding only its pointer is no finished checkout"
    );
    std::fs::write(slot.join("kept.txt"), b"kept\n").expect("a file stands again");
    std::fs::write(registration.join("index.lock"), b"").expect("a dead lock stands");
    assert!(
        !ended(slot.as_path(), &record),
        "a standing index.lock means the checkout did not end"
    );
    std::fs::remove_file(registration.join("index.lock")).expect("the lock goes");
    remove(root.as_path());
}

/// What:
///  A second add at a slot with no finished checkout and a file at a tracked path
///  finishes without overwriting the file,
///  writes the index and creates the tracked file that is missing.
/// Why:
///  A file may stand from a killed checkout or a person's work;
///  the add keeps every standing file byte for byte and says so in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const end = resumeAProofSettle(steps, record); expect(end.kind).toBe('fell-back');
/// expect(readFile(join(slot, 'kept.txt'), 'utf8')).toBe('written by a person\n');
/// ```
#[test]
fn a_rerun_finishes_a_slot_holding_a_file_without_overwriting_it() {
    let root: PathBuf =
        std::fs::canonicalize(fixture("fallback-refuses-slot-file")).expect("the root");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the repository");
    std::fs::write(repo.join("kept.txt"), b"kept\n").expect("the tracked file");
    age(repo.join("kept.txt").as_path());
    git(repo.as_path(), &["add", "--", "kept.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=fixture", "--", "kept.txt"],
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
    std::fs::write(slot.join("kept.txt"), b"written by a person\n")
        .expect("the person's file at a tracked path");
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
        b"the refused checkout makes no pool request",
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
    let resumed = resume_a_proof_settle(&steps, &mut record)
        .expect("the rerun finishes the slot without overwriting the file");
    assert!(
        matches!(resumed, ResumedSettle::FellBack(_)),
        "the rerun answers the fallback's lines"
    );
    assert_eq!(
        std::fs::read(slot.join("kept.txt")).expect("the person's file stays"),
        b"written by a person\n"
    );
    assert!(
        registration.join("index").is_file(),
        "the checkout wrote the index"
    );
    assert!(
        !home_path.join(binding_name("topic")).exists(),
        "the add's binding is removed"
    );
    assert!(
        !home_path.join("topic.settle").exists(),
        "the settle marker is removed"
    );
    let status: String = git_text(slot.as_path(), &["status", "--porcelain"]);
    assert!(
        status.contains(" M kept.txt"),
        "the person's file shows changed: {status}"
    );
    remove(root.as_path());
}

/// What:
///  A kill inside Git's own checkout leaves files,
///  no index and a dead `index.lock`;
///  the same add removes the dead lock,
///  keeps the files it finds and creates the missing ones.
/// Why:
///  Git's own checkout held `index.lock` when it was killed,
///  and the safe finish removes it on the package's proof instead of failing on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(join(slot, 'kept.txt'), 'part'); writeFile(join(registration, 'index.lock'), '');
/// expect(resumeAProofSettle(steps, record).kind).toBe('fell-back');
/// ```
#[test]
fn a_rerun_after_a_kill_inside_git_checkout_keeps_files_and_clears_the_dead_lock() {
    let root: PathBuf =
        std::fs::canonicalize(fixture("fallback-dead-index-lock")).expect("the root");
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
    std::fs::write(slot.join("kept.txt"), b"part").expect("a partial file Git wrote");
    std::fs::write(registration.join("index.lock"), b"").expect("the dead lock");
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
    let resumed = resume_a_proof_settle(&steps, &mut record)
        .expect("the rerun finishes the checkout with the dead lock cleared");
    assert!(
        matches!(resumed, ResumedSettle::FellBack(_)),
        "the rerun answers the fallback's lines"
    );
    assert_eq!(
        std::fs::read(slot.join("kept.txt")).expect("the partial file stays"),
        b"part"
    );
    assert_eq!(
        std::fs::read(slot.join("second.txt")).expect("the missing file is created"),
        b"second\n"
    );
    assert!(
        !registration.join("index.lock").exists(),
        "the dead index lock is removed"
    );
    assert!(
        registration.join("index").is_file(),
        "the checkout wrote the index"
    );
    assert!(
        !home_path.join(binding_name("topic")).exists(),
        "the add's binding is removed"
    );
    remove(root.as_path());
}

/// Count the files and links below `folder`,
/// without following links.
fn count_copied_files_and_links(folder: &std::path::Path) -> u64 {
    let mut pending: Vec<PathBuf> = vec![folder.to_path_buf()];
    let mut count: u64 = 0;
    while let Some(current) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(current.as_path()) else {
            continue;
        };
        for listed in entries {
            let Ok(entry) = listed else {
                continue;
            };
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                pending.push(entry.path());
            } else {
                count += 1;
            }
        }
    }
    return count;
}

/// What:
///  The last line names `node_modules` only when the worktree has it,
///  and in a repository without `node_modules` it names the ignored files of the main checkout.
#[test]
fn the_last_line_names_node_modules_only_when_the_worktree_has_it() {
    let root: PathBuf =
        std::fs::canonicalize(fixture("fallback-without-node-modules")).expect("the root");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the repository");
    std::fs::write(repo.join(".gitignore"), b"ignored/\n").expect("the ignore rule");
    std::fs::create_dir_all(repo.join("ignored").as_path()).expect("the ignored folder");
    std::fs::write(repo.join("ignored").join("kept.txt"), b"kept\n").expect("the ignored file");
    let destination: PathBuf = root.join("worktree");
    std::fs::create_dir_all(destination.as_path()).expect("the destination");
    let common: PathBuf = repo.join(".git");
    let context = git_context();
    let mut notice: Vec<u8> = Vec::new();
    synchronize_created_worktree_noting(
        &context,
        common.as_path(),
        repo.as_path(),
        destination.as_path(),
        &[],
        &CopySelection::MainCheckout,
        None,
        None,
        &CopyCeiling::unbounded(),
        &mut notice,
        false,
    )
    .expect("the ignored file is copied");
    assert_eq!(
        std::fs::read(destination.join("ignored").join("kept.txt")).expect("the copied file"),
        b"kept\n"
    );
    assert!(
        !destination.join("node_modules").exists(),
        "the repository has no node_modules"
    );
    let has_node_modules: bool = destination.join("node_modules").exists();
    assert!(!has_node_modules, "the worktree has no node_modules");
    let repair: TheAddsRepair = TheAddsRepair {
        queued: false,
        needs_a_step: false,
    };
    let line: String = what_the_worktree_has_and_what_comes(&repair, false, has_node_modules);
    assert!(
        !line.contains("node_modules"),
        "the line does not name node_modules when the worktree has none: {line}"
    );
    assert!(
        line.contains("The worktree has the ignored files of the main checkout"),
        "the line says the ignored files are there: {line}"
    );
    remove(root.as_path());
}

/// What:
///  In a main checkout shaped like this repository's node_modules
///  the fallback copy takes the package links at once and leaves the two cache and log trees for later,
///  and the step is timed with that many files present.
#[test]
fn the_fallback_copy_takes_the_first_commands_entries_and_leaves_the_caches_for_later() {
    const ROOT_NODE_MODULES_LINKS: usize = 80;
    const PACKAGE_COUNT: usize = 253;
    const PACKAGE_LINKS: usize = 2300;
    const MONOCHROMATIC_FILES: usize = 28_127;
    const CACHE_FILES: usize = 24_542;
    const LEFT_FOR_LATER: u64 = 28_128 + 24_543;
    let root: PathBuf =
        std::fs::canonicalize(fixture("fallback-large-node-modules")).expect("the root");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the repository");
    std::fs::write(repo.join(".gitignore"), b"node_modules/\n").expect("the ignore rule");
    let store: PathBuf = root.join("pnpm-store");
    std::fs::create_dir_all(store.as_path()).expect("the store outside the checkout");
    for index in 0..PACKAGE_LINKS {
        std::fs::write(store.join(format!("item-{index}")).as_path(), b"").expect("the store item");
    }
    let root_modules: PathBuf = repo.join("node_modules");
    std::fs::create_dir_all(root_modules.join(".monochromatic").as_path()).expect("the log folder");
    std::fs::create_dir_all(root_modules.join(".cache").as_path()).expect("the cache folder");
    for index in 0..MONOCHROMATIC_FILES {
        std::fs::write(
            root_modules
                .join(".monochromatic")
                .join(format!("log-{index}"))
                .as_path(),
            b"",
        )
        .expect("the log entry");
    }
    for index in 0..CACHE_FILES {
        std::fs::write(
            root_modules
                .join(".cache")
                .join(format!("cache-{index}"))
                .as_path(),
            b"",
        )
        .expect("the cache entry");
    }
    for index in 0..ROOT_NODE_MODULES_LINKS {
        std::os::unix::fs::symlink(
            store.join(format!("item-{index}")),
            root_modules.join(format!("package-{index}")),
        )
        .expect("the root package link");
    }
    let mut link: usize = 0;
    for package in 0..PACKAGE_COUNT {
        let package_folder: PathBuf = repo.join("packages").join(format!("package-{package}"));
        let modules: PathBuf = package_folder.join("node_modules");
        std::fs::create_dir_all(modules.as_path()).expect("the package node_modules");
        let links_here: usize = if package < PACKAGE_LINKS % PACKAGE_COUNT {
            PACKAGE_LINKS / PACKAGE_COUNT + 1
        } else {
            PACKAGE_LINKS / PACKAGE_COUNT
        };
        for _ in 0..links_here {
            std::os::unix::fs::symlink(
                store.join(format!("item-{link}")),
                modules.join(format!("dep-{link}")),
            )
            .expect("the package link");
            link += 1;
        }
    }
    assert_eq!(link, PACKAGE_LINKS, "every package link is made");
    let destination: PathBuf = root.join("worktree");
    std::fs::create_dir_all(destination.as_path()).expect("the destination");
    let common: PathBuf = repo.join(".git");
    let context = git_context();
    let amount =
        amount_a_copy_would_take(&context, repo.as_path(), &[], &CopySelection::MainCheckout)
            .expect("the copy amount");
    assert_eq!(
        amount.files,
        (ROOT_NODE_MODULES_LINKS + PACKAGE_LINKS) as u64,
        "the copy carries the root package links and the package links at once"
    );
    let started: Instant = Instant::now();
    let mut notice: Vec<u8> = Vec::new();
    synchronize_created_worktree_noting(
        &context,
        common.as_path(),
        repo.as_path(),
        destination.as_path(),
        &[],
        &CopySelection::MainCheckout,
        None,
        None,
        &CopyCeiling::unbounded(),
        &mut notice,
        false,
    )
    .expect("the fallback copy finishes");
    let elapsed = started.elapsed();
    assert!(
        !destination
            .join("node_modules")
            .join(".monochromatic")
            .exists(),
        "the log tree is left for later"
    );
    assert!(
        !destination.join("node_modules").join(".cache").exists(),
        "the cache tree is left for later"
    );
    let copied: u64 = count_copied_files_and_links(destination.as_path());
    assert_eq!(
        copied,
        (ROOT_NODE_MODULES_LINKS + PACKAGE_LINKS) as u64,
        "the worktree holds the copied package links at once"
    );
    eprintln!(
        "MEASURE fallback-copy copied_entries={} left_for_later={} millis={}",
        copied,
        LEFT_FOR_LATER,
        elapsed.as_millis()
    );
    remove(root.as_path());
}

/// Run the fallback copy into a registered worktree after `prepare` wrote its source and destination files,
/// then check the destination.
fn run_fallback_ignored_copy_control(
    fixture_name: &str,
    prepare: &dyn Fn(&Path, &Path),
    check: &dyn Fn(&Path, &TheAddsRepair),
) {
    let root: PathBuf = std::fs::canonicalize(fixture(fixture_name)).expect("the root");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the repository");
    std::fs::write(repo.join(".gitignore"), b"node_modules/\n").expect("the ignore rule");
    std::fs::write(repo.join("plain.txt"), b"plain\n").expect("the tracked file");
    age(repo.join(".gitignore").as_path());
    age(repo.join("plain.txt").as_path());
    git(repo.as_path(), &["add", "--", ".gitignore", "plain.txt"]);
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=fixture",
            "--",
            ".gitignore",
            "plain.txt",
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
            "-b",
            "topic",
            slot.to_str().expect("a UTF-8 slot path"),
            "HEAD",
        ],
    );
    git(slot.as_path(), &["reset", "--hard", "--quiet"]);
    prepare(repo.as_path(), slot.as_path());
    let common: PathBuf = repo.join(".git");
    let registration: PathBuf = common.join("worktrees").join("topic");
    let pointer: Vec<u8> = std::fs::read(slot.join(".git")).expect("the pointer reads");
    let record = record_naming(
        Phase::Settling,
        slot.as_path(),
        registration.as_path(),
        Some(pointer),
    );
    let home: std::fs::File = open_or_create_home(common.as_path()).expect("the record home");
    let home_path: PathBuf = home_folder(common.as_path());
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
    let repair: TheAddsRepair = finish_the_ignored_state_and_repair(&steps)
        .expect("the fallback copy keeps what stands and finishes");
    check(slot.as_path(), &repair);
    remove(root.as_path());
}

/// What:
///  The ZFS add's finish in a folder with a pnpm lockfile and no chromapm plan
///  queues nothing and says nothing about package repair.
/// Why:
///  The owner decided the wrapper knows no package manager but chromapm,
///  and chromapm refuses a folder without `chromapm.plan.jsonc`;
///  this is the ZFS way of an add,
///  beside the copy way's control.
#[test]
fn a_fallback_add_in_a_folder_with_no_chromapm_plan_queues_nothing_and_says_nothing_about_packages() {
    run_fallback_ignored_copy_control(
        "fallback-no-chromapm-plan",
        &|_repo, slot| {
            std::fs::write(
                slot.join("pnpm-lock.yaml"),
                b"lockfileVersion: '9.0'\n",
            )
            .expect("the lockfile");
            std::fs::create_dir_all(slot.join("node_modules/dep").as_path())
                .expect("the copied node_modules");
        },
        &|slot, repair| {
            assert!(
                !repair.queued && !repair.needs_a_step,
                "the add reported package work in a folder with no chromapm plan: queued={} needs_a_step={}",
                repair.queued,
                repair.needs_a_step
            );
            let line: String = what_the_worktree_has_and_what_comes(
                repair,
                false,
                slot.join("node_modules").exists(),
            );
            assert!(
                !line.contains("package-manager") && !line.contains("package state"),
                "the add said something about package repair: {line}"
            );
            let root: &Path = slot
                .parent()
                .and_then(|folder| return folder.parent())
                .expect("the fixture root");
            let work: PathBuf =
                git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(
                    root.join("checkout/.git").as_path(),
                );
            assert!(
                !work.exists(),
                "a record was queued for a folder with no chromapm plan"
            );
        },
    );
}

/// What:
///  A branch tracks a path the main checkout holds as ignored and untracked with other bytes;
///  the fallback copy keeps the Git checkout's file,
///  copies the rest and ends well.
#[test]
fn a_fallback_keeps_a_tracked_path_the_main_checkout_ignores_and_copies_the_rest() {
    run_fallback_ignored_copy_control(
        "fallback-branch-tracks-ignored",
        &|repo, slot| {
            std::fs::create_dir_all(repo.join("node_modules").as_path())
                .expect("the source ignored folder");
            std::fs::write(repo.join("node_modules/data"), b"main checkout\n")
                .expect("the source ignored file");
            std::fs::write(repo.join("node_modules/rest"), b"rest\n")
                .expect("the source ignored file to copy");
            std::fs::create_dir_all(slot.join("node_modules").as_path())
                .expect("the destination ignored folder");
            std::fs::write(slot.join("node_modules/data"), b"branch\n")
                .expect("the tracked ignored file");
            git(slot, &["add", "--force", "--", "node_modules/data"]);
            git(
                slot,
                &[
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "user.email=fixture@example.invalid",
                    "commit",
                    "--quiet",
                    "--message=branch",
                    "--",
                    "node_modules/data",
                ],
            );
        },
        &|slot, _repair| {
            assert_eq!(
                std::fs::read(slot.join("node_modules/data")).expect("kept file"),
                b"branch\n",
                "the branch's file is kept and never copied over"
            );
            assert_eq!(
                std::fs::read(slot.join("node_modules/rest")).expect("copied file"),
                b"rest\n",
                "the rest of the ignored files are copied"
            );
        },
    );
}

/// What:
///  A repeat after a kill finds a copied ignored file that changed in the main checkout meanwhile;
///  the fallback keeps the worktree's copy,
///  copies the rest and ends well.
#[test]
fn a_repeat_fallback_keeps_a_copied_file_that_changed_in_the_main_checkout() {
    run_fallback_ignored_copy_control(
        "fallback-repeat-after-kill",
        &|repo, slot| {
            std::fs::create_dir_all(repo.join("node_modules").as_path())
                .expect("the source ignored folder");
            std::fs::write(repo.join("node_modules/data"), b"changed main\n")
                .expect("the changed source file");
            std::fs::write(repo.join("node_modules/rest"), b"rest\n")
                .expect("the source ignored file to copy");
            std::fs::create_dir_all(slot.join("node_modules").as_path())
                .expect("the destination ignored folder");
            std::fs::write(slot.join("node_modules/data"), b"old copy\n")
                .expect("the copied file that stands");
        },
        &|slot, _repair| {
            assert_eq!(
                std::fs::read(slot.join("node_modules/data")).expect("kept file"),
                b"old copy\n",
                "the copied file that stood is kept and never overwritten"
            );
            assert_eq!(
                std::fs::read(slot.join("node_modules/rest")).expect("copied file"),
                b"rest\n",
                "the rest of the ignored files are copied"
            );
        },
    );
}

/// What:
///  The fallback copy keeps every existing file and its line names a few and counts the rest;
///  a caller of the same copy that was not told to keep them still refuses.
#[test]
fn a_fallback_keeps_and_names_existing_files_while_other_callers_still_refuse() {
    let root: PathBuf =
        std::fs::canonicalize(fixture("fallback-keeps-and-names")).expect("the root");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the repository");
    std::fs::write(repo.join(".gitignore"), b"node_modules/\n").expect("the ignore rule");
    std::fs::create_dir_all(repo.join("node_modules").as_path())
        .expect("the source ignored folder");
    for index in 0..4 {
        std::fs::write(
            repo.join("node_modules").join(format!("data-{index}")),
            format!("source {index}\n"),
        )
        .expect("the source file");
    }
    std::fs::write(repo.join("node_modules/rest"), b"rest\n").expect("the rest file");
    let common: PathBuf = repo.join(".git");
    let context = git_context();
    let mut kept_notice: Vec<u8> = Vec::new();
    let keeping_destination: PathBuf = root.join("keeping");
    std::fs::create_dir_all(keeping_destination.join("node_modules").as_path())
        .expect("the keeping destination");
    for index in 0..4 {
        std::fs::write(
            keeping_destination
                .join("node_modules")
                .join(format!("data-{index}")),
            format!("other {index}\n"),
        )
        .expect("the existing destination file");
    }
    synchronize_created_worktree_noting(
        &context,
        common.as_path(),
        repo.as_path(),
        keeping_destination.as_path(),
        &[],
        &CopySelection::MainCheckout,
        None,
        None,
        &CopyCeiling::unbounded(),
        &mut kept_notice,
        true,
    )
    .expect("the fallback copy keeps every existing file and finishes");
    for index in 0..4 {
        assert_eq!(
            std::fs::read(
                keeping_destination
                    .join("node_modules")
                    .join(format!("data-{index}")),
            )
            .expect("kept destination file"),
            format!("other {index}\n").as_bytes(),
            "existing file data-{index} is never overwritten"
        );
    }
    assert_eq!(
        std::fs::read(keeping_destination.join("node_modules/rest")).expect("rest"),
        b"rest\n"
    );
    let said: String = String::from_utf8_lossy(kept_notice.as_slice()).into_owned();
    assert!(
        said.contains("kept 4 ignored entries")
            && said.contains("\"node_modules/data-0\"")
            && said.contains("\"node_modules/data-1\"")
            && said.contains("\"node_modules/data-2\"")
            && said.contains("and 1 more")
            && said.contains("Nothing was copied over them"),
        "one line names a few kept files and how many more: {said}"
    );
    let refusing_destination: PathBuf = root.join("refusing");
    std::fs::create_dir_all(refusing_destination.join("node_modules").as_path())
        .expect("the refusing destination");
    std::fs::write(refusing_destination.join("node_modules/data-0"), b"other\n")
        .expect("the differing destination file");
    let refused = synchronize_created_worktree_noting(
        &context,
        common.as_path(),
        repo.as_path(),
        refusing_destination.as_path(),
        &[],
        &CopySelection::MainCheckout,
        None,
        None,
        &CopyCeiling::unbounded(),
        &mut Vec::new(),
        false,
    )
    .expect_err("another caller still refuses a differing destination file");
    assert!(
        refused
            .0
            .contains("would overwrite differing destination entry \"node_modules/data-0\""),
        "the other caller's refusal is kept: {}",
        refused.0
    );
    assert_eq!(
        std::fs::read(refusing_destination.join("node_modules/data-0")).expect("kept"),
        b"other\n"
    );
    remove(root.as_path());
}

/// What:
///  A repeated add that finds the clone already mounted records the fill tree proof before the mounted phase.
/// Why:
///  A kill between the half's mount appearing at the slot and the first mount's finish leaves the record at cloned with no fill tree record;
///  recording it on the resume path closes that gap without a pool or a ZFS mount.
#[test]
fn a_resumed_mount_records_the_fill_tree_before_the_mounted_phase() {
    let root: PathBuf =
        std::fs::canonicalize(fixture("resume-mount-records-fill-tree")).expect("the root");
    let repo: PathBuf =
        std::fs::canonicalize(repository(root.as_path(), "checkout")).expect("the repository");
    std::fs::write(repo.join("kept.txt"), b"kept\n").expect("the tracked file");
    age(repo.join("kept.txt").as_path());
    git(repo.as_path(), &["add", "--", "kept.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=fixture", "--", "kept.txt"],
    );
    let slot: PathBuf = root.join("slot");
    std::fs::create_dir_all(slot.as_path()).expect("the slot");
    std::fs::write(slot.join(".git"), b"gitdir: ../admin\n").expect("the slot pointer");
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir_all(admin.as_path()).expect("the registration");
    std::fs::write(admin.join("index"), b"stand-in index\n").expect("the published index");
    let pointer: Vec<u8> = std::fs::read(slot.join(".git")).expect("the pointer reads");
    let mut record = record_naming(
        Phase::Mounted,
        slot.as_path(),
        admin.as_path(),
        Some(pointer),
    );
    let common: PathBuf = repo.join(".git");
    let home: std::fs::File = open_or_create_home(common.as_path()).expect("the record home");
    let home_path: PathBuf = home_folder(common.as_path());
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
        b"the resumed mount makes no pool request",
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
    resume_the_mount(&steps, &mut record).expect("the resumed mount records its proof");
    assert_eq!(record.phase, Phase::Mounted);
    let proof = read_fill_tree_proof(home_path.as_path(), "topic", &record.nonce)
        .expect("the fill tree record is readable");
    assert!(
        matches!(
            proof,
            Some(FillTreeProof::OriginSnapshot(found))
                if found == record.origin_snapshot
        ),
        "the resumed mount publishes the origin snapshot proof before the mounted phase"
    );
    remove(root.as_path());
}
