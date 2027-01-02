//! Controls for the refusal of a removal of a slot a whole managed clone is bound to:
//! the two states that refuse,
//! the states that stay Git's,
//! the read-only proof a whole clone's refusal prints,
//! every way that proof stops,
//! and the one promise they share,
//! that the command writes no byte and creates no plan.

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::*;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheLiveCleanliness as TheLiveCleanlinessForCounts;
use crate::saving_copies_of_what_a_command_would_throw_away::the_facts_one_worktree_removal_audit_line_carries::worktree_audit::removal_facts;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_removal_a_command_serves::a_typed_removal_of_git_work_refused_with_mounts;
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    ProgramRunningTheTest,
    passed,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::{
    strace_available_or_acknowledged,
    strace_program,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotsCleanliness;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use std::cell::Cell;
use std::rc::Rc;
/// The routine that sets a file's permission bits outright and the private mode it sets,
///  which is how a fixture states a record's mode instead of taking one from the process's file creation mask.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{
    PRIVATE_DIRECTORY_MODE,
    PRIVATE_FILE_MODE,
    protect_path,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    CLONE_DATASET,
    RegisteredSlot,
    a_registered_slot,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::{
    ScriptedMountTable,
    row,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheLiveCleanliness;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_plan::parse_remove_plan;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
    command_of,
    the_words,
};
use std::os::unix::ffi::OsStringExt as _;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::{
    CopyFacts,
    RemovePlan,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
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
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::IntentReading;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::PlanAttempt;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    ORIGIN_CREATETXG,
    ORIGIN_DATASET,
    ORIGIN_SNAPSHOT,
    ORIGIN_SNAPSHOT_GUID,
    OWN_CREATETXG,
    OWN_GUID,
    OWN_SNAPSHOT,
    POOL,
    POOL_GUID,
    RemovalFixture,
    SANOID_SNAPSHOT,
    SLOT,
    ScriptedPool,
    an_object,
    the_stats,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::reading_the_live_state_of_one_clone_slot::slot_state_live_read::{
    CloneIntentReads,
    SlotReadingSources,
};
/// The way forward the unreadable record's sentence prints,
///  which this file's control asserts rather than spelling its words again.
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::a_bound_slots_removal_sentences::THE_WAY_FORWARD_FOR_A_RECORD_THAT_CANNOT_BE_READ;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::{
    MountHoldingAPath,
    MountedDatasetInstance,
    MountedDatasets,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    NvList,
};
use std::ffi::OsString;
/// The trait that adds `mode` to a file's own record.
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// One real registration of one slot,
/// which Git writes,
/// with the facts a removal carries built from it.
fn bound_slot(name: &str) -> RegisteredSlot {
    return a_registered_slot(name);
}

/// The facts a `git worktree remove --force` of one slot carries.
fn facts_of(bound: &RegisteredSlot) -> CopyFacts {
    return CopyFacts {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: bound.common.clone(),
            git_dir: bound.common.clone(),
            worktree_root: bound.repository.clone(),
        },
        common_dir: Some(bound.common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: bound.slot.clone(),
            operand: OsString::from("one"),
            force: true,
        }),
        removal_target: Some(bound.slot.clone()),
        removal_force: 1,
        removal_settings: Vec::new(),
        quiet: false,
    };
}

/// The facts a `git worktree remove --force` of the removal fixture's slot carries.
fn facts_of_the_fixture(fixture: &RemovalFixture) -> CopyFacts {
    return CopyFacts {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: fixture.common_dir.clone(),
            git_dir: fixture.common_dir.clone(),
            worktree_root: fixture.common_dir.clone(),
        },
        common_dir: Some(fixture.common_dir.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: fixture.slot_path.clone(),
            operand: OsString::from(SLOT),
            force: true,
        }),
        removal_target: Some(fixture.slot_path.clone()),
        removal_force: 1,
        removal_settings: Vec::new(),
        quiet: false,
    };
}

/// What:
///  Every name under one folder and the bytes each file holds,
///  sorted by name.
/// Why:
///  The refusal promises that it wrote nothing,
///  and a tree of the same names and bytes is what proves it:
///  no plan,
///  no intent,
///  and no record rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = (root) => walk(root).map(({ name, bytes }) => [name, bytes]);
/// ```
fn the_tree(root: &Path) -> Vec<(String, Option<Vec<u8>>)> {
    let mut found: Vec<(String, Option<Vec<u8>>)> = Vec::new();
    walk(root, root, &mut found);
    found.sort();
    return found;
}

/// One folder's entries,
/// each with its own contents.
fn walk(
    root: &Path,
    folder: &Path,
    found: &mut Vec<(String, Option<Vec<u8>>)>,
) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for listed in entries {
        let listed_entry = listed.expect("the folder lists");
        let path: PathBuf = listed_entry.path();
        let name: String = path
            .strip_prefix(root)
            .expect("the entry is under the root")
            .display()
            .to_string();
        // The removal log is written by every refusal, so the tree of everything else proves no record changed.
        if path.file_name().is_some_and(|file| {
            return file == "monochromatic-git-policy-cli-worktree-removal.log";
        }) {
            continue;
        }
        if path.is_dir() {
            found.push((name, None));
            walk(root, path.as_path(), found);
        } else {
            found.push((
                name,
                Some(std::fs::read(path.as_path()).expect("the entry reads")),
            ));
        }
    }
}

/// The slot and the common directory a removal's facts name,
/// which are the two things the refusal reads,
/// or nothing when the facts name no removal at all.
fn the_slot_and_its_common(facts: &CopyFacts) -> Option<(PathBuf, PathBuf)> {
    let target: PathBuf = facts.removal_target.clone()?;
    let common: PathBuf = facts.common_dir.clone()?;
    return Some((target, common));
}

/// The refusal's printed lines,
/// or the panic that says the command was left to Git.
/// Why:
///  The reading is printed over a slot whose clone stands mounted at it,
///  which is where the pool proof and the loss it names are the ones Git's own removal would meet;
///  a clone unmounted from its slot has no worktree to read and refuses without force before any pool is asked.
fn refusal_of(
    facts: &CopyFacts,
    reads: RemovalReads<'_>,
) -> String {
    let (target, common): (PathBuf, PathBuf) =
        the_slot_and_its_common(facts).expect("the facts name one removal");
    let slot: String = target
        .file_name()
        .expect("a slot's path names it")
        .to_string_lossy()
        .into_owned();
    let clone: String =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::read_the_recorded_binding(
            common.as_path(),
            slot.as_str(),
        )
        .map(|recorded| return recorded.clone_dataset)
        .unwrap_or_else(|_| return String::from(CLONE));
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            target.to_str().expect("a text path"),
            "zfs",
            clone.as_str(),
        ),
    ]);
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    return refusal_of_with(facts, reads, &sources);
}

/// One mount table in which nothing stands at any slot,
/// so a control decides the slot's state without reading this machine's mounts.
fn nothing_is_mounted() -> ScriptedMountTable {
    return ScriptedMountTable::holding(&[row(1, 0, "/", "/", "zfs", "tank/ROOT")]);
}

/// A mount table no control may read:
/// asking it for one fails the test.
/// Why:
///  The refusal answers nothing for a repository with no record folder,
///  and a table that fails when read proves it never looked.
struct ATableNoControlReads;

impl MountedDatasets for ATableNoControlReads {
    fn mounted_datasets(&self) -> Result<Vec<MountedDatasetInstance>, String> {
        panic!("the refusal read the mount table before it looked for a record");
    }

    fn mount_holding(
        &self,
        _path: &Path,
    ) -> Result<Option<MountHoldingAPath>, String> {
        panic!("the refusal read the mount at the slot before it looked for a record");
    }
}

/// A cleanliness reading for a control that never reaches a worktree holding changes.
/// Why:
///  The cleanliness proof is Git's own and reads a person's files,
///  and a control about another state answers here that nothing changed,
///  so a test that expected the slot state to refuse cannot pass on a dirty reading it never named.
struct AWorktreeNothingChanged;

impl TheSlotsCleanliness for AWorktreeNothingChanged {
    fn the_slot_is_clean(
        &self,
        _places: &crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotToCheck<'_>,
    ) -> Result<(), CleanRefusal> {
        return Ok(());
    }
}

/// The refusal's answer for one slot with nothing mounted and no intent set,
/// which the states that stay Git's ask for.
fn refusal_of_or_none(facts: &CopyFacts) -> Option<BoundSlotRemovalAnswer> {
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    return refusal_of_or_none_with(facts, &sources);
}

/// The refusal's answer for one slot over the slot sources a control answers,
/// which the states that stay Git's ask for.
fn refusal_of_or_none_with(
    facts: &CopyFacts,
    sources: &SlotReadingSources<'_>,
) -> Option<BoundSlotRemovalAnswer> {
    let (target, common): (PathBuf, PathBuf) = the_slot_and_its_common(facts)?;
    return the_removal_with(
        &TheSlotRemoval {
            target: target.as_path(),
            common_dir: common.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNothingChanged,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources,
        },
    );
}

/// One scripted mount-intent source.
/// Why:
///  The clone's intent is a raw ZFS request,
///  so a host control answers it instead of opening this machine's device.
struct ScriptedIntent {
    /// The reading every question is answered with,
    /// or the refusal the device would have given.
    answer: Result<IntentReading, String>,
}

impl CloneIntentReads for ScriptedIntent {
    fn intent_of(
        &self,
        _clone: &str,
    ) -> Result<IntentReading, String> {
        return self.answer.clone();
    }
}

/// The intent source a control that says nothing about the intent answers with:
/// a clone whose property was never set,
/// which no program here leaves behind.
fn no_intent_asked() -> ScriptedIntent {
    return ScriptedIntent {
        answer: Ok(IntentReading::Absent),
    };
}

/// What:
///  The request a control hands the removal:
///  the two places,
///  no force,
///  and a worktree nothing changed.
/// Why:
///  Every control of a state expects the slot's own reading to refuse,
///  so a dirty reading it never named would make the test pass for the wrong reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = a_request(target, common);
/// ```
fn a_request<'a>(
    target: &'a Path,
    common: &'a Path,
) -> TheSlotRemoval<'a> {
    return TheSlotRemoval {
        target,
        common_dir: common,
        force: RemovalForce::none(),
        cleanliness: &AWorktreeNothingChanged,
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
    };
}

/// The refusal's printed lines over the reads and the slot sources a control answers.
fn refusal_of_with(
    facts: &CopyFacts,
    reads: RemovalReads<'_>,
    sources: &SlotReadingSources<'_>,
) -> String {
    let (target, common): (PathBuf, PathBuf) =
        the_slot_and_its_common(facts).expect("the facts name one removal");
    return match the_removal_with(
        &TheSlotRemoval {
            target: target.as_path(),
            common_dir: common.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNothingChanged,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads,
            sources,
        },
    ) {
        Some(BoundSlotRemovalAnswer {
            stderr,
            code,
        }) => {
            assert_eq!(
                code, REFUSED_EXIT_CODE,
                "a refusal ends with the wrapper's own status"
            );
            stderr
        }
        other => panic!("a bound slot's removal refuses: {other:?}"),
    };
}

/// What:
///  A removal of a slot whose record proves a whole worktree is refused,
///  and the report names the slot and the clone a Git removal would orphan.
/// Why:
///  Git's own removal deletes the registration and the underlay pointer while the clone dataset keeps the files,
///  which is the loss this refusal prevents in a release with no clone removal.
#[test]
fn a_whole_worktree_refuses_its_removal() {
    let bound: RegisteredSlot = bound_slot("removal-of-a-bound-clone");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let stderr: String = refusal_of(
        &facts_of(&bound),
        RemovalReads::Unreadable("this control reads no pool"),
    );
    for word in [
        "slot",
        "binding",
        "nonce",
        "clone",
        "claim",
        "evidence:",
        "state:",
    ] {
        assert!(
            !stderr.contains(word),
            "the refusal a person reads carries no record word {word:?}: {stderr}"
        );
    }
    assert!(
        stderr.contains("could not run") && stderr.contains("this control reads no pool"),
        "the refusal names what stopped it: {stderr}"
    );
    let logged: String = std::fs::read_to_string(
        bound
            .common
            .join("monochromatic-git-policy-cli-worktree-removal.log"),
    )
    .expect("the removal's log holds what the command used to print");
    assert!(logged.contains("state: mounted managed clone"), "{logged}");
    assert!(
        logged.contains("the removal's lineage proof could not run"),
        "the full proof stands in the log: {logged}"
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    assert!(bound.registration.is_dir(), "the registration stands");
    remove(bound.root.as_path());
}

/// What:
///  A slot with no record,
///  and a slot whose add has recorded a snapshot but no clone,
///  are left to Git.
/// Why:
///  The add's own refusal names `git worktree remove <slot>` as its way forward,
///  and a slot no record names is not this route's to refuse.
#[test]
fn every_other_slot_stays_gits() {
    let unrecorded: RegisteredSlot = bound_slot("removal-of-an-unrecorded-slot");
    assert!(refusal_of_or_none(&facts_of(&unrecorded)).is_none());
    let adding: RegisteredSlot = bound_slot("removal-of-a-pending-add");
    publish_under(
        adding.common.as_path(),
        &record_naming(
            Phase::Snapshotted,
            adding.slot.as_path(),
            adding.registration.as_path(),
            Some(adding.pointer.clone()),
        ),
        "one",
    );
    assert!(refusal_of_or_none(&facts_of(&adding)).is_none());
    remove(unrecorded.root.as_path());
    remove(adding.root.as_path());
}

/// What:
///  A yet unmounted clone stays on the managed removal path even while its add can resume.
/// Why:
///  With an indexless registration and a lone pointer,
///  ordinary folder cleanup would leave the dataset behind.
///  Issue 7191 reached this state after a failed proof and a refused destroy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const state of pendingClones) verifyRemoval(state, { noForce: 'keep', force: 'prove' });
/// ```
#[test]
fn unmounted_pending_clones_keep_the_registration_until_managed_removal() {
    // Both reasons for settling keep the same clone identity.
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::SettleReason;
    for (phase, reason) in [
        (Phase::Settling, Some(SettleReason::Proof)),
        (Phase::Settling, Some(SettleReason::Enospc)),
        (Phase::Cloned, None),
    ] {
        let bound = bound_slot("unmounted-pending-clone");
        let mut record = record_naming(
            phase,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        );
        record.settle_reason = reason;
        publish_under(bound.common.as_path(), &record, "one");
        let before = the_tree(bound.root.as_path());
        let mounts = nothing_is_mounted();
        let intents = no_intent_asked();
        let sources = SlotReadingSources {
            mounts: &mounts,
            intents: &intents,
        };
        let request = TheSlotRemoval {
            cleanliness: &AWorktreeNoControlMayRead,
            ..a_request(bound.slot.as_path(), bound.common.as_path())
        };
        let readings = TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        };
        let ordinary = the_removal_with(&request, &readings)
            .expect("the ordinary folder remover must never see a pending unmounted clone");
        assert_eq!(ordinary.code, REFUSED_EXIT_CODE);
        assert!(ordinary.stderr.contains("is not mounted"), "{ordinary:?}");
        // A force reaches the normal proof. It cannot discard the registration on a pool error.
        let forced = the_removal_with(
            &TheSlotRemoval {
                force: RemovalForce::of_count(1),
                ..request
            },
            &readings,
        )
        .expect("the managed route owns even a forced removal");
        assert!(forced.stderr.contains(NO_POOL_WAS_ASKED), "{forced:?}");
        assert_eq!(the_tree(bound.root.as_path()), before);
        remove(bound.root.as_path());
    }
}

/// What:
///  A slot a destruction plan names is the removal's own,
///  and the lines it prints say what that run resumes.
/// Why:
///  The design's rule is that a removal reads the plan and then the live pinned
///  parent and that no other fact decides its path
///  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
///  "Which resume path a removal takes"),
///  and the slot state calls such a slot a pending removal whatever its binding's phase says,
///  so the entry took only a mounted or an unmounted clone and left this one to Git.
///  Git's own removal there drops the registration and the slot folder while the plan and the clone stand,
///  which is the state the slot report warns about.
#[test]
fn a_slot_a_destruction_plan_names_is_the_removals_own() {
    let fixture: RemovalFixture = RemovalFixture::healthy("removal-of-a-pending-removal");
    let pool: ScriptedPool = fixture.healthy_pool();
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
    let before: Vec<(String, Option<Vec<u8>>)> = the_tree(fixture.common());
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = an_intent_request(MountOperation::Unmount);
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let left_to_git: Option<BoundSlotRemovalAnswer> = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNothingChanged,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Scripted(&pool),
            sources: &sources,
        },
    );
    let answer: BoundSlotRemovalAnswer = left_to_git.expect(
        "a slot a destruction plan names is the removal's own, and Git's own removal would drop the registration while the clone stands",
    );
    assert_eq!(
        answer.code, REFUSED_EXIT_CODE,
        "a control's own pool answer reports what a removal would do rather than removing"
    );
    let logged: String = std::fs::read_to_string(
        fixture
            .common_dir
            .join("monochromatic-git-policy-cli-worktree-removal.log"),
    )
    .expect("the state page is kept in the removal's log");
    assert!(logged.contains("state: pending removal"), "{logged}");
    assert!(
        logged.contains("next safe action: Stay out of the worktree"),
        "{logged}"
    );
    assert!(
        answer.stderr.contains("was left unfinished")
            && answer.stderr.contains("continues from that record"),
        "the sentence names the unfinished removal and its way on: {}",
        answer.stderr
    );
    assert!(
        answer
            .stderr
            .contains(format!("its record stands at {}", plan.display()).as_str()),
        "the sentence names the removal's own file: {}",
        answer.stderr
    );
    assert_eq!(
        the_tree(fixture.common()),
        before,
        "the answer wrote nothing, the plan it read included"
    );
}

/// What:
///  A pending removal whose plan head is requested or unknown and whose clone the pool proves gone
///  goes on to the removal rather than refusing as unmounted.
/// Why:
///  The head destroy can die after the pool destroyed the clone and before the plan says gone,
///  and then no request survives on the clone to read,
///  so the refused request must not send the person to a cancel that cannot restore it.
#[test]
fn a_pending_removal_whose_head_may_be_gone_and_whose_clone_is_gone_goes_on() {
    for head in [HeadWord::Requested, HeadWord::Unknown] {
        let fixture: RemovalFixture =
            RemovalFixture::healthy(&format!("pending-gone-{}", head.word()));
        let mut gone: ScriptedPool = fixture.healthy_pool();
        gone.identities
            .retain(|(name, _identity)| return name.as_str() != CLONE);
        let _plan: PathBuf = fixture.plant_a_plan(head, Vec::new());
        let mounts: ScriptedMountTable = nothing_is_mounted();
        let intents: ScriptedIntent = no_intent_asked();
        let sources: SlotReadingSources<'_> = SlotReadingSources {
            mounts: &mounts,
            intents: &intents,
        };
        let probe = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::ScriptedDatasetProbe::of(&gone);
        let gate: ScriptedGate = ScriptedGate::passing();
        let answer: BoundSlotRemovalAnswer = the_removal_with(
            &TheSlotRemoval {
                target: fixture.slot_path.as_path(),
                common_dir: fixture.common_dir.as_path(),
                force: RemovalForce::none(),
                cleanliness: &AWorktreeNoControlMayRead,
                forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
                compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
            },
            &TheRemovalsReadings {
                reads: RemovalReads::ScriptedWithProbe {
                    pool: &gone,
                    probe: &probe,
                    gate: &gate,
                },
                sources: &sources,
            },
        )
        .expect("a pending removal whose clone is proved gone goes on to the removal");
        assert!(
            !answer.stderr.contains("is not mounted"),
            "the proved-gone plan is not refused as unmounted: {}",
            answer.stderr
        );
        assert!(
            answer
                .stderr
                .contains("Nothing was removed and Git did not run"),
            "the removal runs rather than refusing at the slot gate: {}",
            answer.stderr
        );
        remove(fixture.common_dir.parent().expect("the fixture root"));
    }
}

/// What:
///  A pending removal whose clone the pool does not prove gone refuses with the pool's unanswered read,
///  not as an unmounted clone,
///  and destroys nothing.
/// Why:
///  An exported pool or a failed read proves nothing either way,
///  so the refusal names that question and leaves every file and record standing.
#[test]
fn a_pending_removal_whose_pool_does_not_answer_refuses_and_destroys_nothing() {
    for head in [HeadWord::Requested, HeadWord::Unknown] {
        let fixture: RemovalFixture =
            RemovalFixture::healthy(&format!("pending-silent-{}", head.word()));
        let plan: PathBuf = fixture.plant_a_plan(head, Vec::new());
        let before: Vec<(String, Option<Vec<u8>>)> = the_tree(fixture.common());
        let mounts: ScriptedMountTable = nothing_is_mounted();
        let intents: ScriptedIntent = no_intent_asked();
        let sources: SlotReadingSources<'_> = SlotReadingSources {
            mounts: &mounts,
            intents: &intents,
        };
        let refusal: BoundSlotRemovalAnswer = the_removal_with(
            &TheSlotRemoval {
                target: fixture.slot_path.as_path(),
                common_dir: fixture.common_dir.as_path(),
                force: RemovalForce::none(),
                cleanliness: &AWorktreeNoControlMayRead,
                forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
                compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
            },
            &TheRemovalsReadings {
                reads: RemovalReads::Unreadable("the pool did not answer"),
                sources: &sources,
            },
        )
        .expect("a pool that does not answer refuses the removal");
        assert_eq!(refusal.code, REFUSED_EXIT_CODE);
        assert!(
            refusal
                .stderr
                .contains("the storage system did not answer whether the worktree"),
            "the refusal names the pool's unanswered question: {}",
            refusal.stderr
        );
        assert!(
            !refusal.stderr.contains("is not mounted"),
            "the refusal does not call the clone unmounted: {}",
            refusal.stderr
        );
        assert_eq!(
            the_tree(fixture.common()),
            before,
            "the refusal destroyed nothing"
        );
        assert!(plan.exists(), "the plan stands");
        let command: String = command_of(refusal.stderr.as_str(), "git worktree remove ");
        let words: Vec<Vec<u8>> =
            the_words(command.as_str()).expect("the printed command reads as shell words");
        let arguments: Vec<OsString> = words.into_iter().skip(1).map(OsString::from_vec).collect();
        let start: &Path = fixture
            .slot_path
            .parent()
            .expect("the slot folder has a parent");
        let parsed: Option<RemovePlan> = parse_remove_plan(arguments.as_slice(), 0, start, None);
        let plan_read: RemovePlan =
            parsed.unwrap_or_else(|| panic!("the printed command {command:?} is no removal"));
        assert_eq!(plan_read.operand, OsString::from(SLOT), "{command:?}");
        assert_eq!(
            plan_read.target,
            std::fs::canonicalize(fixture.slot_path.as_path()).expect("the slot canonicalizes"),
            "{command:?}"
        );
        remove(fixture.common_dir.parent().expect("the fixture root"));
    }
}

/// What:
///  A `git worktree remove` that names a bound slot is refused in every spelling Git accepts,
///  the double force included,
///  because `SPEC.md` exempts none and Git's own lock hint names `-f -f`.
/// Why:
///  The double force is the spelling Git itself suggests for a locked registration,
///  so it is the one a person reaches for,
///  and letting it through deletes the registration and the underlay pointer
///  while the clone stands.
#[test]
fn every_spelling_of_a_bound_slots_removal_is_refused() {
    let fixture: RemovalFixture = RemovalFixture::healthy("command-path-every-spelling");
    let pool: ScriptedPool = fixture.healthy_pool();
    let before: Vec<(String, Option<Vec<u8>>)> = the_tree(fixture.common());
    let mut facts: CopyFacts = facts_of_the_fixture(&fixture);
    // The double force is no plain form, so the served plan is absent and only the refusal's own reading names the slot.
    facts.remove_plan = None;
    let stderr: String = refusal_of(&facts, RemovalReads::Scripted(&pool));
    assert!(
        stderr.contains("Nothing was removed and Git did not run"),
        "{stderr}"
    );
    let logged: String = std::fs::read_to_string(
        fixture
            .common_dir
            .join("monochromatic-git-policy-cli-worktree-removal.log"),
    )
    .expect("the proof is kept in the removal's log");
    assert!(logged.contains("state: mounted managed clone"), "{logged}");
    assert!(
        logged.contains(&format!("the clone `{CLONE}` (GUID `{CLONE_GUID}`")),
        "{logged}"
    );
    assert_eq!(
        the_tree(fixture.common()),
        before,
        "the refusal wrote nothing"
    );
    assert_eq!(fixture.the_plan_folder_holds(), 0);
}

/// What:
///  A record filed under the slot's name that cannot be read refuses the removal,
///  and no mount table is read to decide it.
/// Why:
///  The alpha.47 pass's finding 12:
///  with the record overwritten by garbage the move refused while the removal went to Git,
///  whose `-f -f` deleted the registration and the slot folder;
///  the record is the whole question,
///  so the answer comes before any mount or pool read
///  (`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`).
///  The repair is asserted in the sentence's own words,
///  read from the constant that sentence prints,
///  because the record's own refusal is quoted inside that sentence too
///  (issue 6904).
#[test]
fn a_record_that_cannot_be_read_refuses_the_removal() {
    let bound: RegisteredSlot = bound_slot("removal-of-an-unreadable-record");
    let home: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(
        bound.common.as_path(),
    );
    std::fs::create_dir_all(home.as_path()).expect("the fixture home");
    let record: PathBuf = home.join("one.binding");
    std::fs::write(record.as_path(), b"not a record\n").expect("the foreign record writes");
    // What: `protect_path` sets the record's permission bits outright, and `PRIVATE_FILE_MODE` is the `0600` the
    //  crate's own rule states for a record (`making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/registration_home.rs`, "each record mode
    //  `0600`").
    // Why: `std::fs::write` takes a new file's mode from the process's file creation mask and from nothing else, so
    //  this record was `0644` where that mask is `022` and `0664` where it is `002`, and the second of those is refused
    //  by the reader's group-writable branch instead of by the record's own (issue 6904).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(record, 0o600); // the crate's rule for a record, not the process's umask
    // ```
    protect_path(record.as_path(), PRIVATE_FILE_MODE)
        .expect("the fixture record's mode, which the crate's rule states");
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &ATableNoControlReads,
        intents: &intents,
    };
    let (target, common): (PathBuf, PathBuf) =
        the_slot_and_its_common(&facts_of(&bound)).expect("the facts name one removal");
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &a_request(target.as_path(), common.as_path()),
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable("this control reads no pool"),
            sources: &sources,
        },
    )
    .expect("a record that cannot be read refuses the removal");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("one.binding"),
        "the refusal names the record it could not read: {}",
        refusal.stderr
    );
    assert!(
        refusal.stderr.contains("cannot be read"),
        "{}",
        refusal.stderr
    );
    assert!(
        refusal
            .stderr
            .contains(THE_WAY_FORWARD_FOR_A_RECORD_THAT_CANNOT_BE_READ),
        "the refusal names the repair, in the sentence's own words: {}",
        refusal.stderr
    );
    remove(bound.root.as_path());
}

/// The pool sentence a control hands in where a refusal must read no pool:
/// its text in the report would prove the pool was read.
const NO_POOL_WAS_ASKED: &str = "this control reads no pool";

/// The mode of a record another account could write:
///  both write bits a person types for a group and for every other account,
///  with the owner's read and write bits `0666 & ~002` keeps.
const GROUP_WRITABLE_MODE: u32 = 0o664;

/// What:
///  A record whose mode lets another account write it refuses the removal,
///  and the refusal holds the mode the reader found beside the removal's own advice.
/// Why:
///  The reader refuses a record another account may write
///  (`making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/record_publication.rs`,
///  `RecordRefusalAtTheFile::WritableByOthers`),
///  and every reader refusal arrives inside the removal's one sentence,
///  with the reader's message in the parentheses,
///  so this arm holds that branch's words beside the advice.
///  It is not red on `main`:
///  the one sentence carries either reader refusal,
///  and the fixture plants its mode instead of taking one from the shell,
///  so what it adds is the group-writable branch held beside the advice,
///  not a fault this branch catches (issue 6904).
#[test]
fn a_record_another_account_could_write_refuses_the_removal() {
    let bound: RegisteredSlot = bound_slot("removal-of-a-group-writable-record");
    let home: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(
        bound.common.as_path(),
    );
    std::fs::create_dir_all(home.as_path()).expect("the fixture home");
    let record: PathBuf = home.join("one.binding");
    std::fs::write(record.as_path(), b"not a record\n").expect("the foreign record writes");
    // What: `protect_path` sets the record's bits to `GROUP_WRITABLE_MODE`, and `metadata().mode()` reads the record's
    //  own file record back, its file-type bits included, because that is the value the reader prints.
    // Why: this arm is about the reader's group-writable branch, so the fixture states the mode rather than leaving it
    //  to whichever mask the machine running the tests carries, and the assertion below reads the value the reader read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(record, 0o664);
    // const mode = statSync(record).mode; // the value the reader prints
    // ```
    protect_path(record.as_path(), GROUP_WRITABLE_MODE).expect("the fixture record's mode");
    let mode: u32 = std::fs::metadata(record.as_path())
        .expect("the fixture record stands")
        .mode();
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &ATableNoControlReads,
        intents: &intents,
    };
    let (target, common): (PathBuf, PathBuf) =
        the_slot_and_its_common(&facts_of(&bound)).expect("the facts name one removal");
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &a_request(target.as_path(), common.as_path()),
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a record another account could write refuses the removal");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("one.binding"),
        "the refusal names the record it could not read: {}",
        refusal.stderr
    );
    assert!(
        refusal.stderr.contains("cannot be read"),
        "{}",
        refusal.stderr
    );
    assert!(
        refusal.stderr.contains(format!("{mode:04o}").as_str()),
        "the refusal holds the mode the reader found ({mode:04o}): {}",
        refusal.stderr
    );
    assert!(
        refusal
            .stderr
            .contains(THE_WAY_FORWARD_FOR_A_RECORD_THAT_CANNOT_BE_READ),
        "the refusal keeps the removal's own advice beside that branch's words: {}",
        refusal.stderr
    );
    remove(bound.root.as_path());
}

/// What:
///  A removal of a slot with no binding record and a mount standing at its path is refused,
///  naming the mount,
///  and no pool is read.
/// Why:
///  The owner's answer of 2026-11-26:
///  a slot nothing proves is refused rather than left to Git,
///  because Git's own removal would delete the registration and the underlay
///  folder while the mount at the slot may hold a managed clone's files
///  (`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`).
#[test]
fn a_slot_with_no_record_and_a_mount_at_it_refuses_the_removal() {
    let bound: RegisteredSlot = bound_slot("removal-of-no-record-with-a-mount");
    // A repository the route has served holds its record folder, and this slot has no record in it.
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.root.join("two").as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "two",
    );
    let slot: String = bound
        .slot
        .to_str()
        .expect("the fixture slot path is utf-8")
        .to_string();
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(50, 1, "/", slot.as_str(), "zfs", "tank/some-other-dataset"),
    ]);
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let (target, common): (PathBuf, PathBuf) =
        the_slot_and_its_common(&facts_of(&bound)).expect("the facts name one removal");
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &a_request(target.as_path(), common.as_path()),
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a mount no record names refuses the removal");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("no record is filed under")
            && refusal.stderr.contains("tank/some-other-dataset"),
        "the refusal names the mount it could not prove: {}",
        refusal.stderr
    );
    assert!(
        !refusal.stderr.contains(NO_POOL_WAS_ASKED),
        "the refusal reads no pool: {}",
        refusal.stderr
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    remove(bound.root.as_path());
}

/// What:
///  A removal of a path whose slot name holds a record that names another path is refused,
///  naming both paths,
///  without asking the clone's intent or the pool.
/// Why:
///  The owner's answer of 2026-11-26 refuses the removal of a slot no record proves,
///  and a record keyed by this name for another path proves nothing about the worktree the command names.
///  The intent and the pool are raw ZFS requests,
///  so the refusal decides before them,
///  which the readers this control hands in fail the test over.
#[test]
fn a_record_naming_another_path_refuses_the_removal() {
    let bound: RegisteredSlot = bound_slot("removal-of-a-record-of-another-path");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let elsewhere: PathBuf = bound.root.join("elsewhere").join("one");
    std::fs::create_dir_all(elsewhere.as_path()).expect("the plain folder");
    let plain: PathBuf =
        std::fs::canonicalize(elsewhere.as_path()).expect("canonical plain folder");
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &NoIntentMayBeAsked,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &a_request(plain.as_path(), bound.common.as_path()),
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a record of another path refuses the removal");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("not this slot's record")
            && refusal
                .stderr
                .contains(bound.slot.to_str().expect("the fixture slot path is utf-8")),
        "the refusal names the path the record holds: {}",
        refusal.stderr
    );
    assert!(
        !refusal.stderr.contains(NO_POOL_WAS_ASKED),
        "the refusal reads no pool: {}",
        refusal.stderr
    );
    assert!(plain.is_dir(), "nothing was removed");
    remove(bound.root.as_path());
}

/// What:
///  A removal of a slot whose binding record says a whole clone was made,
///  at a moment the mount table cannot be read,
///  is refused and names the reader's reason,
///  before any pool read.
/// Why:
///  The owner's answer of 2026-11-26 refuses the removal where the mount table cannot be read:
///  a clone the record calls filled may be mounted at the slot,
///  and Git's own `-f -f` removal would delete inside it
///  (the alpha.47 pass's finding 12).
#[test]
fn an_unreadable_mount_table_refuses_the_removal() {
    let bound: RegisteredSlot = bound_slot("removal-of-an-unreadable-mount-table");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let mounts: ScriptedMountTable =
        ScriptedMountTable::unreadable("the table is too large to read");
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let (target, common): (PathBuf, PathBuf) =
        the_slot_and_its_common(&facts_of(&bound)).expect("the facts name one removal");
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &a_request(target.as_path(), common.as_path()),
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("an unreadable mount table refuses the removal");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("the mount table could not be read")
            && refusal.stderr.contains("the table is too large to read"),
        "the refusal names the reader's reason: {}",
        refusal.stderr
    );
    assert!(
        !refusal.stderr.contains(NO_POOL_WAS_ASKED),
        "the refusal reads no pool: {}",
        refusal.stderr
    );
    assert!(bound.slot.is_dir(), "nothing was removed");
    remove(bound.root.as_path());
}

/// What:
///  An unreadable mount table refuses the removal of a record that has reached the phase that makes a clone,
///  and leaves the removal of an earlier add's phase to Git.
/// Why:
///  `SPEC.md` does not refuse a pending add's removal,
///  because the add's own refusal names `git worktree remove <slot>` as its way forward,
///  but from `cloned` on a clone exists and only the table says whether it is mounted at the slot,
///  which is the case the owner's answer of 2026-11-26 refuses.
#[test]
fn an_unreadable_mount_table_refuses_from_the_phase_that_makes_a_clone() {
    for (phase, refused) in [(Phase::Snapshotted, false), (Phase::Cloned, true)] {
        let bound: RegisteredSlot =
            bound_slot(&format!("removal-of-{}-unreadable-table", phase.word()));
        publish_under(
            bound.common.as_path(),
            &record_naming(
                phase,
                bound.slot.as_path(),
                bound.registration.as_path(),
                Some(bound.pointer.clone()),
            ),
            "one",
        );
        let mounts: ScriptedMountTable =
            ScriptedMountTable::unreadable("the table is too large to read");
        let intents: ScriptedIntent = no_intent_asked();
        let sources: SlotReadingSources<'_> = SlotReadingSources {
            mounts: &mounts,
            intents: &intents,
        };
        let answer: Option<BoundSlotRemovalAnswer> =
            refusal_of_or_none_with(&facts_of(&bound), &sources);
        assert_eq!(
            answer.is_some(),
            refused,
            "phase `{}` and an unreadable table: {answer:?}",
            phase.word()
        );
        remove(bound.root.as_path());
    }
}

/// What:
///  A repository with no record folder answers nothing without reading the mount table.
/// Why:
///  Every removal in an ordinary repository is this case,
///  and the mount table is a file read per command that no record can need:
///  the table this control hands in fails the test if it is asked anything.
#[test]
fn a_repository_without_records_reads_no_mount_table() {
    let bound: RegisteredSlot = bound_slot("removal-of-no-records");
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &ATableNoControlReads,
        intents: &intents,
    };
    let (target, common): (PathBuf, PathBuf) =
        the_slot_and_its_common(&facts_of(&bound)).expect("the facts name one removal");
    assert!(
        the_removal_with(
            &a_request(target.as_path(), common.as_path()),
            &TheRemovalsReadings {
                reads: RemovalReads::Unreadable("this control reads no pool"),
                sources: &sources,
            }
        )
        .is_none()
    );
    remove(bound.root.as_path());
}

/// What:
///  A run that names no worktree to remove,
///  which is every other command,
///  answers nothing.
/// Why:
///  The refusal exists for one removal,
///  and a command that names no directory must not read a slot at all.
#[test]
fn a_command_without_a_removal_target_answers_nothing() {
    let bound: RegisteredSlot = bound_slot("removal-of-no-target");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let mut facts: CopyFacts = facts_of(&bound);
    facts.remove_plan = None;
    facts.removal_target = None;
    assert!(refusal_of_or_none(&facts).is_none());
    remove(bound.root.as_path());
}

/// What:
///  The refusal reads the clone's mount intent through the reader it was given,
///  not through this machine's ZFS device.
/// Why:
///  The slot report prints what that reader answered,
///  so a control that names its own answer proves the command path asks the seam,
///  and a host control opens no device.
///  The clone stands mounted at its slot,
///  because a clone no mount holds refuses an unforced removal before any intent is read.
#[test]
fn the_refusal_asks_the_intent_reader_it_was_given() {
    let fixture: RemovalFixture = RemovalFixture::healthy("command-path-intent-seam");
    let pool: ScriptedPool = fixture.healthy_pool();
    let before: Vec<(String, Option<Vec<u8>>)> = the_tree(fixture.common());
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            fixture.slot_path.to_str().expect("a text path"),
            "zfs",
            CLONE,
        ),
    ]);
    let intents: ScriptedIntent = ScriptedIntent {
        answer: Err(String::from("this control reads no intent")),
    };
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let _stderr: String = refusal_of_with(
        &facts_of_the_fixture(&fixture),
        RemovalReads::Scripted(&pool),
        &sources,
    );
    let logged: String = std::fs::read_to_string(
        fixture
            .common_dir
            .join("monochromatic-git-policy-cli-worktree-removal.log"),
    )
    .expect("the report is kept in the removal's log");
    assert!(
        logged.contains("this control reads no intent"),
        "the report names the reader's own answer: {logged}"
    );
    assert_eq!(
        the_tree(fixture.common()),
        before,
        "the refusal wrote nothing"
    );
    assert_eq!(fixture.the_plan_folder_holds(), 0);
}

/// What:
///  A bound clone's removal prints what its proof matched and every name a removal would lose,
///  and writes no record,
///  no intent and no plan.
/// Why:
///  This control answers the pool itself,
///  so the printed proof and loss are what a person gets from the release's path without the device,
///  and the unchanged tree is the promise that nothing was unmounted or recorded for a step the control cannot finish.
/// What:
///  A binding still settling with the copied `.git` folder at its mounted slot prints no pointer refusal,
///  and its proof and loss are the ones a removal goes on with.
/// Why:
///  The clone was never handed to anybody,
///  so the binding,
///  its registration and its mount prove the slot,
///  and the copied `.git` folder is not a damaged link.
#[test]
fn a_settling_binding_with_a_copied_git_folder_is_not_refused_for_its_pointer() {
    let mut fixture: RemovalFixture = RemovalFixture::healthy("command-path-settling-copied-git");
    fixture
        .binding_lines
        .retain(|line| return !line.starts_with("phase="));
    let at: usize = fixture
        .binding_lines
        .iter()
        .position(|line| return line.starts_with("checkoutDataset="))
        .expect("the binding names its checkout dataset");
    fixture
        .binding_lines
        .insert(at, String::from("settleReason=proof"));
    fixture
        .binding_lines
        .insert(at, String::from("phase=settling"));
    fixture.write_the_binding();
    std::fs::create_dir(fixture.slot_path.join(".git").as_path())
        .expect("the copied Git administration stands at the slot");
    let pool: ScriptedPool = fixture.healthy_pool();
    let stderr: String = refusal_of(
        &facts_of_the_fixture(&fixture),
        RemovalReads::Scripted(&pool),
    );
    assert!(
        !stderr.contains("link: cannot be proved"),
        "the settling clone's pointer is not what proves its slot: {stderr}"
    );
    assert!(
        !stderr.contains("kept: nothing was changed here"),
        "the pointer report of a settling clone is not printed: {stderr}"
    );
    assert!(
        stderr.contains("the lineage proof a removal makes passed without writing anything"),
        "the removal goes on with its proof: {stderr}"
    );
}

/// What:
///  A forced removal of a slot whose add set its clone aside drops the add's binding,
///  leaves the set-aside copy and its records standing,
///  and removes the slot and its registration.
/// Why:
///  The checkout the add began after setting the clone aside may not have finished,
///  and the clone the binding still named is no longer this slot's;
///  a removal that took that clone from the record would destroy what somebody wrote into it before the service looked.
#[test]
fn a_forced_removal_leaves_a_set_aside_clone_standing_and_removes_the_slot() {
    let one: RegisteredSlot = a_registered_slot("command-path-set-aside-given-up");
    let common: &Path = one.common.as_path();
    let slot_name: &str = "one";
    let mut record = record_naming(
        Phase::Settling,
        one.slot.as_path(),
        one.registration.as_path(),
        Some(one.pointer.clone()),
    );
    record.settle_reason = Some(SettleReason::Proof);
    record.repository = common.as_os_str().as_encoded_bytes().to_vec();
    record.repository_identity =
        FolderIdentity::of_folder(common).expect("the common directory's identity");
    record.slot_identity =
        Some(FolderIdentity::of_folder(one.slot.as_path()).expect("the slot's identity"));
    record.registration_identity = Some(
        FolderIdentity::of_folder(one.registration.as_path()).expect("the registration's identity"),
    );
    let home: std::fs::File = open_or_create_home(common).expect("the record home opens");
    write_binding(&home, slot_name, &record).expect("the add's binding writes");
    let key: String = given_up_key(
        record
            .clone_guid
            .expect("a settling record names its clone"),
    );
    let given_up: PathBuf = given_up_folder(common).join(key.as_str());
    std::fs::create_dir_all(given_up.as_path()).expect("the set-aside folder");
    let given_up_home: std::fs::File =
        std::fs::File::open(given_up.as_path()).expect("the set-aside folder opens");
    write_binding(&given_up_home, key.as_str(), &record).expect("the set-aside binding writes");
    let written: PathBuf = given_up.join("written-into-the-copy.txt");
    std::fs::write(written.as_path(), b"somebody's work\n").expect("the copy's written file");
    std::fs::write(one.slot.join("half.txt"), b"the checkout did not finish\n")
        .expect("the half-filled slot");
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let unforced: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: one.slot.as_path(),
            common_dir: common,
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("an unforced removal of a set-aside slot refuses");
    assert_eq!(unforced.code, REFUSED_EXIT_CODE);
    assert!(
        unforced
            .stderr
            .contains("run the same `git worktree add` again"),
        "the unforced refusal names the add again: {}",
        unforced.stderr
    );
    assert!(
        unforced.stderr.contains("git worktree remove --force"),
        "the unforced refusal names the force: {}",
        unforced.stderr
    );
    assert!(
        home_folder(common).join(binding_name(slot_name)).exists(),
        "the binding stands after the unforced refusal"
    );
    let answer: Option<BoundSlotRemovalAnswer> = the_removal_with(
        &TheSlotRemoval {
            target: one.slot.as_path(),
            common_dir: common,
            force: RemovalForce::of_count(1),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    );
    assert_eq!(
        answer, None,
        "the set-aside clone is not this slot's, so ordinary Git removal takes the slot"
    );
    assert!(
        !home_folder(common).join(binding_name(slot_name)).exists(),
        "the add's binding is dropped so the service may look through the set-aside copy"
    );
    let standing = given_up_clones(common);
    assert_eq!(standing.len(), 1, "the set-aside copy's records stand");
    assert_eq!(standing[0].record.clone_dataset, record.clone_dataset);
    assert_eq!(
        std::fs::read(written.as_path()).expect("the written file stays"),
        b"somebody's work\n"
    );
    let removal = git(
        one.repository.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            "--",
            one.slot.to_str().expect("a UTF-8 slot path"),
        ],
    );
    assert!(
        removal.status.success(),
        "the printed removal works: {}",
        String::from_utf8_lossy(removal.stderr.as_slice())
    );
    assert!(!one.slot.exists(), "the slot is removed");
    assert!(!one.registration.exists(), "the registration is removed");
    assert!(
        written.exists(),
        "the set-aside copy's records stay for the service"
    );
    remove(one.root.as_path());
}

/// What:
///  A mounted settling clone whose worktree holds a change still refuses an unforced removal.
/// Why:
///  The copied `.git` folder at a settling slot does not make the worktree the add never handed over,
///  so the cleanliness proof is the guard that keeps a person's change in the clone without `--force`.
#[test]
fn a_settling_worktree_holding_changes_refuses_without_force() {
    let mut fixture: RemovalFixture = RemovalFixture::healthy("settling-worktree-holds-changes");
    fixture
        .binding_lines
        .retain(|line| return !line.starts_with("phase="));
    let at: usize = fixture
        .binding_lines
        .iter()
        .position(|line| return line.starts_with("checkoutDataset="))
        .expect("the binding names its checkout dataset");
    fixture
        .binding_lines
        .insert(at, String::from("settleReason=proof"));
    fixture
        .binding_lines
        .insert(at, String::from("phase=settling"));
    fixture.write_the_binding();
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            fixture.slot_path.to_str().expect("a text path"),
            "zfs",
            CLONE,
        ),
    ]);
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeWithChanges,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a settling clone holding changes refuses the removal without force");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("modified or untracked files")
            && refusal.stderr.contains("`a.txt`: modified"),
        "the cleanliness refusal names the file in the way: {}",
        refusal.stderr
    );
    assert!(
        refusal.stderr.contains("git worktree remove --force"),
        "the sentence names the way through: {}",
        refusal.stderr
    );
    for word in [
        "slot",
        "binding",
        "nonce",
        "clone",
        "claim",
        "evidence:",
        "state:",
    ] {
        assert!(
            !refusal.stderr.contains(word),
            "the refusal carries no record word {word:?}: {}",
            refusal.stderr
        );
    }
    let logged: String = std::fs::read_to_string(
        fixture
            .common_dir
            .join("monochromatic-git-policy-cli-worktree-removal.log"),
    )
    .expect("the refusal is written down in the removal's log");
    assert!(
        logged.contains("`a.txt`: modified"),
        "the log holds the refusal's own sentence: {logged}"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

#[test]
fn a_bound_clone_prints_the_proof_and_the_loss_and_writes_nothing() {
    let fixture: RemovalFixture = RemovalFixture::healthy("command-path-healthy");
    let pool: ScriptedPool = fixture.healthy_pool();
    let before: Vec<(String, Option<Vec<u8>>)> = the_tree(fixture.common());
    let stderr: String = refusal_of(
        &facts_of_the_fixture(&fixture),
        RemovalReads::Scripted(&pool),
    );
    // The proof a person does not need at the terminal is kept in the removal's log.
    println!("{stderr}");
    assert!(
        stderr.contains("Nothing was removed and Git did not run"),
        "the refusal says nothing was removed: {stderr}"
    );
    assert!(
        stderr.contains(&format!("the clone `{CLONE}` (GUID `{CLONE_GUID}`")),
        "the refusal prints the sentence its source wrote: {stderr}"
    );
    let logged: String = std::fs::read_to_string(
        fixture
            .common_dir
            .join("monochromatic-git-policy-cli-worktree-removal.log"),
    )
    .expect("the removal's log holds what the command used to print");
    assert!(logged.contains("state: mounted managed clone"), "{logged}");
    assert!(
        logged.contains(&format!("the clone `{CLONE}` (GUID `{CLONE_GUID}`")),
        "{logged}"
    );
    assert!(
        logged.contains(&format!(
            "descends from the origin snapshot `{ORIGIN_SNAPSHOT}`"
        )),
        "{logged}"
    );
    assert!(
        logged.contains(&format!("snapshot {CLONE}@{OWN_SNAPSHOT}")),
        "{logged}"
    );
    assert!(
        logged.contains(&format!("snapshot {CLONE}@{SANOID_SNAPSHOT}")),
        "{logged}"
    );
    assert!(
        logged.contains("the removal itself did not run here"),
        "{logged}"
    );
    assert_eq!(
        the_tree(fixture.common()),
        before,
        "the command wrote no record, no intent and no plan"
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no destruction plan was written"
    );
}

/// What:
///  A promoted clone's removal is refused with the proof's own sentence,
///  before anything is written.
/// Why:
///  Item 11 measured that a promoted clone's transferred history is the checkout's own,
///  so the proof refuses and names the origin the pool reports beside the recorded one.
#[test]
fn a_promoted_clone_is_refused_by_the_proof_and_nothing_is_written() {
    let fixture: RemovalFixture = RemovalFixture::healthy("command-path-promoted");
    let promoted: ScriptedPool = fixture.healthy_pool().with(
        CLONE,
        DatasetIdentity {
            stats: the_stats(CLONE_GUID, false, CLONE_CREATETXG, 0, ORIGIN_DATASET),
            properties: NvList::new(),
        },
    );
    let before: Vec<(String, Option<Vec<u8>>)> = the_tree(fixture.common());
    let stderr: String = refusal_of(
        &facts_of_the_fixture(&fixture),
        RemovalReads::Scripted(&promoted),
    );
    assert!(
        stderr.contains("the removal's own checks stopped it before anything was written"),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!(
            "the clone `{CLONE}` has origin `{ORIGIN_DATASET}`, where the add recorded `{ORIGIN_SNAPSHOT}`"
        )),
        "{stderr}"
    );
    assert!(
        !stderr.contains("the lineage proof a removal makes passed"),
        "a promoted clone's proof does not pass: {stderr}"
    );
    assert_eq!(
        the_tree(fixture.common()),
        before,
        "the refusal wrote nothing"
    );
    assert_eq!(fixture.the_plan_folder_holds(), 0);
}

/// What:
///  A snapshot the clone inherited refuses the removal by name,
///  and every protected object the control's pool lists is still listed.
/// Why:
///  The plan's refusal arm asks for the promotion control and the survival of every protected snapshot and bookmark,
///  and the command's own answer is where a person reads it.
#[test]
fn a_transferred_snapshot_is_refused_and_every_protected_object_survives() {
    let fixture: RemovalFixture = RemovalFixture::healthy("command-path-transferred");
    let mut pool: ScriptedPool = fixture.healthy_pool();
    pool.snapshots.push(an_object(
        EntryKind::Snapshot,
        "earliest",
        ORIGIN_SNAPSHOT_GUID,
        ORIGIN_CREATETXG,
    ));
    let listed: Vec<String> = pool
        .snapshots
        .iter()
        .map(|object| return object.full_name())
        .collect();
    let stderr: String = refusal_of(
        &facts_of_the_fixture(&fixture),
        RemovalReads::Scripted(&pool),
    );
    assert!(
        stderr.contains(&format!("the live snapshot `{CLONE}@earliest`")),
        "{stderr}"
    );
    assert!(stderr.contains("history this clone inherited"), "{stderr}");
    assert_eq!(
        pool.snapshots
            .iter()
            .map(|object| return object.full_name())
            .collect::<Vec<String>>(),
        listed,
        "every protected snapshot is still there"
    );
    assert_eq!(fixture.the_plan_folder_holds(), 0);
}

/// What:
///  A bookmark neither a live snapshot nor a plan line explains is refused by name through the command,
///  and no snapshot or bookmark is destroyed.
/// Why:
///  The rule refuses the whole removal and names each bookmark,
///  which is the command's answer a person reads before their own `zfs destroy`.
#[test]
fn an_unexplained_bookmark_is_refused_by_name_through_the_command() {
    let fixture: RemovalFixture = RemovalFixture::healthy("command-path-bookmark");
    let mut pool: ScriptedPool = fixture.healthy_pool();
    pool.bookmarks.push(an_object(
        EntryKind::Bookmark,
        "from-a-gone-snapshot",
        4242,
        19,
    ));
    let stderr: String = refusal_of(
        &facts_of_the_fixture(&fixture),
        RemovalReads::Scripted(&pool),
    );
    assert!(
        stderr.contains(&format!("`{CLONE}#from-a-gone-snapshot`")),
        "{stderr}"
    );
    assert!(
        stderr.contains(
            "the removal stops before its first delete with every snapshot and bookmark still there"
        ),
        "{stderr}"
    );
    assert_eq!(fixture.the_plan_folder_holds(), 0);
}

/// What:
///  A pool this build cannot read still ends in the same refusal,
///  with the reader's reason printed and nothing changed.
/// Why:
///  The gate may refuse a module this build does not know,
///  and a person then learns why the proof did not run instead of reading a refusal that claims a proof it never made.
#[test]
fn a_pool_that_cannot_be_read_still_refuses_and_names_the_reason() {
    let fixture: RemovalFixture = RemovalFixture::healthy("command-path-unreadable-pool");
    let before: Vec<(String, Option<Vec<u8>>)> = the_tree(fixture.common());
    let stderr: String = refusal_of(
        &facts_of_the_fixture(&fixture),
        RemovalReads::Unreadable("the ZFS compatibility gate refused before any pool request"),
    );
    assert!(stderr.contains("the removal's lineage proof could not run, because the ZFS compatibility gate refused before any pool request"), "{stderr}");
    assert!(
        stderr.contains("every snapshot, bookmark, record and registration still stands"),
        "{stderr}"
    );
    assert_eq!(the_tree(fixture.common()), before, "nothing was written");
}

/// What:
///  The pool a live command reads is the release's own device:
///  the proof names the pool the add recorded when the device answers,
///  and the first check is the pool's own GUID.
/// Why:
///  The three checks each refuse on one recorded identity,
///  and a control that could only reach the scripted arm would leave the release answer unexercised.
#[test]
fn the_scripted_pool_reaches_every_identity_the_proof_compares() {
    let fixture: RemovalFixture = RemovalFixture::healthy("command-path-identities");
    let another_pool: ScriptedPool = fixture.healthy_pool().with(
        POOL,
        DatasetIdentity {
            stats: the_stats(POOL_GUID + 1, false, 1, 0, ""),
            properties: NvList::new(),
        },
    );
    let stderr: String = refusal_of(
        &facts_of_the_fixture(&fixture),
        RemovalReads::Scripted(&another_pool),
    );
    assert!(
        stderr.contains(&format!("for `{POOL}`'s `poolGuid`")),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!("where the add recorded `{POOL_GUID}`")),
        "{stderr}"
    );
    assert!(
        stderr.contains("cannot be proved"),
        "the sentence names two forces as the way through: {stderr}"
    );
    assert_eq!(fixture.the_plan_folder_holds(), 0);
}

/// An intent source no control may ask:
/// a question fails the test instead of answering.
/// Why:
///  The clone's intent is read through this machine's ZFS device,
///  and the control below proves the refusal never asks it for a worktree the record does not name.
struct NoIntentMayBeAsked;

impl CloneIntentReads for NoIntentMayBeAsked {
    fn intent_of(
        &self,
        _clone: &str,
    ) -> Result<IntentReading, String> {
        panic!("the refusal asked the clone's intent before it compared the record's slot path");
    }
}

/// What:
///  A removal of a plain worktree that shares a bound slot's last name is refused,
///  and neither the clone's intent nor the pool is asked.
/// Why:
///  The record is keyed by the slot's last name,
///  so a removal of another worktree with that last name reads a record that names a different path,
///  and the owner's answer of 2026-11-26 refuses a removal no record proves.
///  The read must not ask the clone's intent or the plan folder first:
///  that was one guarded open of the kernel's ZFS device for a command that
///  endangers nothing (the alpha.47 pass's Low finding 5),
///  and the readers this control hands in fail the test if they are asked.
#[test]
fn a_plain_worktree_that_shares_a_slots_last_name_opens_no_device() {
    let bound: RegisteredSlot = bound_slot("removal-of-a-same-leaf-worktree");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let plain_made: PathBuf = bound.root.join("elsewhere").join("one");
    std::fs::create_dir_all(bound.root.join("elsewhere")).expect("elsewhere");
    git(
        bound.repository.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            plain_made.to_str().expect("utf-8"),
            "HEAD",
        ],
    );
    let plain: PathBuf =
        std::fs::canonicalize(plain_made.as_path()).expect("canonical plain worktree");
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &NoIntentMayBeAsked,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &a_request(plain.as_path(), bound.common.as_path()),
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a record that names another path refuses the removal without asking the pool");
    assert!(
        refusal.stderr.contains("not this slot's record"),
        "the refusal names the record's own path: {}",
        refusal.stderr
    );
    assert!(
        !refusal.stderr.contains(NO_POOL_WAS_ASKED),
        "the refusal reads no pool: {}",
        refusal.stderr
    );
    assert!(plain.is_dir(), "the plain worktree stands");
    assert!(bound.slot.is_dir(), "the bound slot stands");
    remove(bound.root.as_path());
}

/// What:
///  The unreadable record's sentence names no command this release lacks,
///  and each piece of advice beside it does what the sentence says:
///  restoring the record from a copy brings the proof back,
///  and deleting it makes the removal Git's own,
///  which removes the registration and the slot folder for a slot nothing then proves.
/// Why:
///  The sentence used to say "settle it",
/// and no management grammar of this release admits the settling command
///  (`git monochromatic-git-policy-cli settle-worktree-clone-record` answers the usage text with exit 2,
/// as the sibling sentences changed by `5defef5371` say);
///  the record's own reason offers "delete it and run the command again",
/// and the sentence now says what that costs.
#[test]
fn restoring_or_deleting_an_unreadable_record_does_what_the_sentence_says() {
    let bound: RegisteredSlot = bound_slot("removal-advice-after-an-unreadable-record");
    let home: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(
        bound.common.as_path(),
    );
    std::fs::create_dir_all(home.as_path()).expect("the fixture home");
    let record: PathBuf = home.join("one.binding");
    publish_under(
        bound.common.as_path(),
        &record_naming(
            Phase::Filled,
            bound.slot.as_path(),
            bound.registration.as_path(),
            Some(bound.pointer.clone()),
        ),
        "one",
    );
    let copy: PathBuf = bound.root.join("one.binding.copy");
    std::fs::copy(record.as_path(), copy.as_path()).expect("the record is copied");
    std::fs::write(record.as_path(), b"not a record\n").expect("the record is overwritten");
    // The ladder's own fast removal stays out, so the run below is Git's own removal once the refusal answers
    //  nothing.
    let mut facts: CopyFacts = facts_of(&bound);
    facts.remove_plan = None;
    let stderr: String = refusal_of(&facts, RemovalReads::Unreadable(NO_POOL_WAS_ASKED));
    assert!(stderr.contains("cannot be read"), "{stderr}");
    assert!(
        !stderr.contains("settle it"),
        "the sentence sends nobody to a settling command: {stderr}"
    );
    assert!(
        !stderr.contains("settle-worktree-clone-record"),
        "and names none: {stderr}"
    );
    assert!(
        stderr.contains("Deleting it makes `git worktree remove` delete the worktree itself"),
        "the sentence says what deleting the record does: {stderr}"
    );
    assert!(
        stderr.contains("leave the saved copy unreachable"),
        "and what a clone bound to the slot then loses: {stderr}"
    );
    // "restore it from a copy": the record reads again, and the refusal is the one a whole clone gets.
    std::fs::copy(copy.as_path(), record.as_path()).expect("the record is restored");
    let restored: String = refusal_of(&facts, RemovalReads::Unreadable(NO_POOL_WAS_ASKED));
    assert!(
        restored.contains("Nothing was removed and Git did not run"),
        "the restored record proves the slot again: {restored}"
    );
    // "delete it and run the command again": nothing files under the slot name and nothing is mounted at it,
    //  so the refusal answers nothing and Git's own removal ends well.
    std::fs::remove_file(record.as_path()).expect("the record goes");
    let words: Vec<OsString> = [
        "-C",
        bound.repository.to_str().expect("utf-8"),
        "worktree",
        "remove",
        "-f",
        "-f",
        "one",
    ]
    .iter()
    .map(|word| return OsString::from(word))
    .collect();
    let run: crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun =
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::run_forwarded_git(
            Path::new(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT),
            words.as_slice(),
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay().as_slice(),
            Some(&facts),
            &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        );
    assert_eq!(
        run,
        crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun::Ran(0),
        "Git's own removal ends well once no record proves the slot"
    );
    assert!(!bound.slot.exists(), "Git removed the slot folder");
    assert!(!bound.registration.exists(), "and its registration");
    remove(bound.root.as_path());
}

/// What:
///  A destruction plan that cannot be read refuses the removal with no force,
///  and the sentence names the plan's file and the settling command.
/// Why:
///  The owner answered on 2026-11-28 that such a slot refuses,
///  and that the refusal names those two
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`'s own words:
///  "the refusal names the plan file and `git monochromatic-git-policy-cli settle-worktree-clone-record`").
///  This control failed on `main`,
///  which left such a slot to Git.
#[test]
fn a_plan_that_cannot_be_read_refuses_the_removal_naming_its_file_and_the_command() {
    let fixture: RemovalFixture = RemovalFixture::healthy("removal-of-an-unreadable-plan");
    let plan: PathBuf = fixture.plan_folder().join(CLONE_GUID.to_string().as_str());
    std::fs::create_dir_all(fixture.plan_folder().as_path()).expect("the plan folder");
    // What: the plan folder's mode is the crate's rule, not the process's file creation mask.
    // Why: `create_dir_all` takes the folder's mode from the process's umask, so a fixture that left it to that mask
    //       would test the refusal of a public folder instead of the refusal of an unreadable plan.
    protect_path(fixture.plan_folder().as_path(), PRIVATE_DIRECTORY_MODE)
        .expect("the plan folder's private mode");
    std::fs::write(plan.as_path(), b"not a plan\n").expect("the unreadable plan writes");
    let before: Vec<(String, Option<Vec<u8>>)> = the_tree(fixture.common());
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = an_intent_request(MountOperation::Unmount);
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &a_request(fixture.slot_path.as_path(), fixture.common_dir.as_path()),
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a plan that cannot be read refuses the removal");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains(plan.display().to_string().as_str()),
        "the sentence names the plan's file: {}",
        refusal.stderr
    );
    assert!(
        refusal
            .stderr
            .contains("git monochromatic-git-policy-cli settle-worktree-clone-record")
            && refusal
                .stderr
                .contains("cannot settle a record it cannot read"),
        "the sentence names the settling command: {}",
        refusal.stderr
    );
    assert_eq!(
        the_tree(fixture.common()),
        before,
        "the refusal wrote nothing and left the plan where it stood"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A clone mounted on a staging folder with no plan refuses the removal with no force,
///  and the sentence names `cancel-worktree-removal`;
///  with one force the removal runs.
/// Why:
///  The owner answered on 2026-11-28 that the refusal names the cancel command
///  and that one force unmounts the clone there and destroys it
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "A clone mounted at the staging folder,
///  with no plan").
///  This control failed on `main`,
///  which left such a slot to Git.
#[test]
fn a_clone_at_the_staging_folder_refuses_without_force_and_one_force_lets_the_removal_run() {
    let fixture: RemovalFixture = RemovalFixture::healthy("removal-of-a-staged-clone");
    let staging: PathBuf = PathBuf::from(control_home(
        "u",
        ".cache/monochromatic-git-policy-cli-staging-7828944690444299989",
    ));
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            staging.to_str().expect("a text path"),
            "zfs",
            CLONE,
        ),
    ]);
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &a_request(fixture.slot_path.as_path(), fixture.common_dir.as_path()),
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a clone at the staging folder refuses the removal without force");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal
            .stderr
            .contains("git monochromatic-git-policy-cli cancel-worktree-removal"),
        "the sentence names the cancel command: {}",
        refusal.stderr
    );
    let forced: Option<BoundSlotRemovalAnswer> = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::of_count(1),
            cleanliness: &AWorktreeNothingChanged,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    );
    let answer: BoundSlotRemovalAnswer =
        forced.expect("one force goes through a clone on the staging folder");
    assert!(
        answer
            .stderr
            .contains("Nothing was removed and Git did not run"),
        "one force runs the removal rather than refusing it: {}",
        answer.stderr
    );
    assert_eq!(
        answer.code, REFUSED_EXIT_CODE,
        "a control's own pool answer reports what a removal would prove and lose"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A bound slot whose registration holds no index and whose checked-out files match `HEAD`
///  is not refused by the cleanliness sentence,
///  and reaches the removal's own reads.
/// Why:
///  The cleanliness proof runs before the removal on a mounted managed clone,
///  and an add cut off before its index was published leaves checked-out files without an index (issue 7002),
///  which the earlier proof refused as unreadable.
#[test]
fn an_indexless_worktree_matching_head_is_not_refused_by_the_bound_slots_cleanliness() {
    let root: PathBuf = fixture("removal-of-indexless-bound-slot");
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repository_path.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(repository_path.as_path(), &["add", "--", "tracked.txt"]);
    git(
        repository_path.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=tracked",
            "--",
            "tracked.txt",
        ],
    );
    let slot_path: PathBuf = root.join("slot");
    git(
        repository_path.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "side",
            slot_path.to_str().expect("the fixture path is text"),
        ],
    );
    let common: PathBuf = repository_path.join(".git");
    let registration: PathBuf = common.join("worktrees").join("slot");
    let pointer: Vec<u8> = std::fs::read(slot_path.join(".git")).expect("the pointer reads");
    publish_under(
        common.as_path(),
        &record_naming(
            Phase::Filled,
            slot_path.as_path(),
            registration.as_path(),
            Some(pointer),
        ),
        "slot",
    );
    std::fs::remove_file(registration.join("index").as_path())
        .expect("the index is taken away before it was published");
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            slot_path.to_str().expect("a text path"),
            "zfs",
            CLONE_DATASET,
        ),
    ]);
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let context = git_context();
    let cleanliness = TheLiveCleanliness {
        context: &context,
    };
    let answer: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: slot_path.as_path(),
            common_dir: common.as_path(),
            force: RemovalForce::none(),
            cleanliness: &cleanliness,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a filled record mounted at its slot is the bound removal's");
    assert!(
        !answer.stderr.contains("`git worktree remove` is refused"),
        "an indexless worktree matching HEAD is not refused for cleanliness: {}",
        answer.stderr
    );
    assert!(
        answer
            .stderr
            .contains("the removal's lineage proof could not run"),
        "the removal reaches its own reads: {}",
        answer.stderr
    );
    remove(root.as_path());
}

/// What:
///  A worktree Git would refuse to delete for its changes refuses the removal without force and passes with one.
/// Why:
///  Git runs its cleanliness proof only while the count is zero
///  (`builtin/worktree.c:1464` at Git `v2.56.1`),
///  and this route answers before Git does,
///  so the coordinator's pick of 2026-11-28 is Git's own gradation:
///  no force refuses and names `--force`,
///  and one force passes.
///  Nothing on `main` read the files at a bound slot,
///  so this control failed there by passing straight to the pool.
#[test]
fn a_worktree_holding_changes_refuses_without_force_and_one_force_passes() {
    let fixture: RemovalFixture = RemovalFixture::healthy("removal-of-a-dirty-clone");
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            fixture.slot_path.to_str().expect("a text path"),
            "zfs",
            CLONE,
        ),
    ]);
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeWithChanges,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a worktree holding changes refuses the removal without force");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("modified or untracked files"),
        "{}",
        refusal.stderr
    );
    assert!(
        refusal.stderr.contains("git worktree remove --force"),
        "the sentence names the way through: {}",
        refusal.stderr
    );
    let forced: Option<BoundSlotRemovalAnswer> = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::of_count(1),
            cleanliness: &AWorktreeWithChanges,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    );
    let answer: BoundSlotRemovalAnswer = forced.expect("one force passes the cleanliness refusal");
    assert!(
        answer
            .stderr
            .contains("Nothing was removed and Git did not run"),
        "{}",
        answer.stderr
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  An unforced removal of a clone unmounted from its slot refuses,
///  naming what it could not read and the one force that passes it,
///  and one force runs the removal.
/// Why:
///  Git removes the registration of a worktree whose folder is missing without asking for `--force`,
///  because for Git the files went with that folder;
///  here the files stand on the clone's dataset,
///  which this removal destroys,
///  so only a refusal naming the unread files keeps uncommitted work from going with no force given
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "An unforced removal of an unmounted clone refuses,
/// where no run of the removal read it while it was mounted").
///  Nothing on `main` asked any question here:
///  the cleanliness read was made for a mounted clone alone,
///  so this control failed there by passing straight to the pool.
#[test]
fn an_unmounted_clone_refuses_without_force_and_one_force_passes() {
    let fixture: RemovalFixture = RemovalFixture::healthy("removal-of-an-unmounted-clone");
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("an unmounted clone refuses the removal without force");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("is not mounted"),
        "the sentence names what it could not read: {}",
        refusal.stderr
    );
    assert!(
        refusal.stderr.contains("git worktree remove --force"),
        "the sentence names the one force that passes it: {}",
        refusal.stderr
    );
    let forced: Option<BoundSlotRemovalAnswer> = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::of_count(1),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    );
    let answer: BoundSlotRemovalAnswer =
        forced.expect("one force runs the removal of an unmounted clone");
    assert!(
        answer
            .stderr
            .contains("Nothing was removed and Git did not run"),
        "one force runs the removal rather than refusing it: {}",
        answer.stderr
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A live claim keeps every entry of the bare slot folder where it is,
///  because the removal takes the slot's claim before it moves anything.
#[test]
fn a_live_claim_keeps_the_bare_folders_entries_in_place() {
    let fixture: RemovalFixture = RemovalFixture::healthy("removal-claim-before-move");
    std::fs::write(fixture.slot_path.join("notes.txt").as_path(), b"keep me")
        .expect("a person's file in the bare slot folder");
    let _held = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::take_the_removals_claim(
        fixture.common_dir.as_path(),
        SLOT,
    )
    .expect("the control holds the slot's claim");
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a claimed slot refuses the removal");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(refusal.stderr.contains("claim"), "{}", refusal.stderr);
    assert_eq!(
        std::fs::read(fixture.slot_path.join("notes.txt").as_path()).expect("the file stays"),
        b"keep me"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A removal that resumes a plan its own earlier run wrote goes on without force and reads no cleanliness,
///  because that run read the clone while it was mounted.
/// Why:
///  The refusal the pick asks for holds where no run of this same removal read the clone while it was mounted,
///  and a plan standing for this clone is that earlier run's own record
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "An unforced removal of an unmounted clone refuses,
/// where no run of the removal read it while it was mounted"),
///  so a resume must not refuse and must not read a worktree that is unmounted.
#[test]
fn a_removal_that_resumes_its_own_plan_reads_no_cleanliness_and_goes_on() {
    let fixture: RemovalFixture = RemovalFixture::healthy("removal-resuming-an-unmounted-clone");
    let plan: PathBuf = fixture.plant_a_plan(HeadWord::Present, Vec::new());
    assert!(plan.exists(), "the plan a control plants is published");
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = an_intent_request(MountOperation::Unmount);
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let resumed: Option<BoundSlotRemovalAnswer> = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    );
    let answer: BoundSlotRemovalAnswer =
        resumed.expect("a removal resuming its own plan goes on without force");
    assert!(
        answer
            .stderr
            .contains("Nothing was removed and Git did not run"),
        "the resume runs the removal rather than refusing it: {}",
        answer.stderr
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A removal that resumes a standing plan on a clone mounted at its slot reads cleanliness now.
#[test]
fn a_resumed_plan_on_a_mounted_clone_holding_changes_refuses_without_force() {
    let fixture: RemovalFixture = RemovalFixture::healthy("resumed-plan-mounted-changes");
    let _plan: PathBuf = fixture.plant_a_plan(HeadWord::Present, Vec::new());
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            fixture.slot_path.to_str().expect("a text path"),
            "zfs",
            CLONE,
        ),
    ]);
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeWithChanges,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a mounted clone holding changes refuses the removal");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("modified or untracked files"),
        "the cleanliness refusal is printed: {}",
        refusal.stderr
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// The nonce a fixture plan records for its removal's unmount request.
const A_PLAN_UNMOUNT_NONCE: &str = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";

/// A scripted standing request on the clone.
fn an_intent_request(operation: MountOperation) -> ScriptedIntent {
    return ScriptedIntent {
        answer: Ok(IntentReading::Request(MountIntent {
            operation,
            nonce: RequestNonce::parse(A_PLAN_UNMOUNT_NONCE).expect("the fixture nonce reads"),
        })),
    };
}

/// What:
///  A plan that records a loss does not resume after a cancel's mount request and a later unmount.
#[test]
fn a_plan_that_records_a_loss_does_not_resume_while_unmounted() {
    let fixture: RemovalFixture = RemovalFixture::healthy("resumed-plan-loss-unmounted");
    let pool: ScriptedPool = fixture.healthy_pool();
    let line: PlanAttempt = fixture.a_line_of_the_plan(
        "worktree-own",
        OWN_GUID,
        OWN_CREATETXG,
        0,
        SnapshotOutcome::Destroyed,
    );
    let plan: PathBuf = fixture.plant_a_plan(HeadWord::Present, vec![line]);
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = an_intent_request(MountOperation::Mount);
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let probe = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::ScriptedDatasetProbe::of(&pool);
    let gate: ScriptedGate = ScriptedGate::passing();
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::ScriptedWithProbe {
                pool: &pool,
                probe: &probe,
                gate: &gate,
            },
            sources: &sources,
        },
    )
    .expect("the unmounted loss plan refuses without force");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal
            .stderr
            .contains("nothing could read whether it holds changes you have not committed"),
        "the refusal says why nothing was removed: {}",
        refusal.stderr
    );
    assert!(plan.exists(), "the plan stands");
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A removal killed after its first snapshot went finishes by the plain repeat.
#[test]
fn a_removal_killed_after_its_first_snapshot_finishes_by_the_plain_repeat() {
    let fixture: RemovalFixture = RemovalFixture::healthy("resumed-plan-loss-unmounted-same-run");
    let line: PlanAttempt = fixture.a_line_of_the_plan(
        "worktree-own",
        OWN_GUID,
        OWN_CREATETXG,
        1,
        SnapshotOutcome::Destroyed,
    );
    let _plan: PathBuf = fixture.plant_a_plan(HeadWord::Present, vec![line]);
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = an_intent_request(MountOperation::Unmount);
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let answer: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("the plain repeat goes on to the removal");
    assert!(
        answer
            .stderr
            .contains("Nothing was removed and Git did not run"),
        "the repeat reaches the removal rather than refusing the plan: {}",
        answer.stderr
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  An unforced removal whose standing unmount request carries another run's nonce
///  refuses as an unmounted clone rather than resuming the plan.
/// Why:
///  A plan kept by a cancelled removal and a later removal's request a kill left can name two runs;
///  only the plan's own nonce proves the standing request still describes what the plan witnessed,
///  so a request of another run refuses even while the clone stands.
#[test]
fn a_standing_unmount_request_of_another_run_refuses_the_unmounted_clone() {
    let fixture: RemovalFixture = RemovalFixture::healthy("resumed-plan-another-nonce");
    let pool: ScriptedPool = fixture.healthy_pool();
    let line: PlanAttempt = fixture.a_line_of_the_plan(
        "worktree-own",
        OWN_GUID,
        OWN_CREATETXG,
        1,
        SnapshotOutcome::Destroyed,
    );
    let plan: PathBuf = fixture.plant_a_plan(HeadWord::Present, vec![line]);
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = ScriptedIntent {
        answer: Ok(IntentReading::Request(MountIntent {
            operation: MountOperation::Unmount,
            nonce: RequestNonce::parse("ffffffffffffffffffffffffffffffff")
                .expect("the fixture nonce reads"),
        })),
    };
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let probe = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::ScriptedDatasetProbe::of(&pool);
    let gate: ScriptedGate = ScriptedGate::passing();
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::ScriptedWithProbe {
                pool: &pool,
                probe: &probe,
                gate: &gate,
            },
            sources: &sources,
        },
    )
    .expect("another run's unmount request refuses the standing plan");
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal.stderr.contains("is not mounted"),
        "the refusal is the unmounted clone's sentence: {}",
        refusal.stderr
    );
    assert!(plan.exists(), "the plan stands after the refusal");
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// A compatibility gate a control answers with:
/// it passes,
/// or refuses with one detail a sentence must name.
struct ScriptedGate {
    /// The detail of the refusal,
    /// or nothing when the gate passes.
    refusal: Option<String>,
}

impl ScriptedGate {
    /// A gate that passed.
    fn passing() -> ScriptedGate {
        return ScriptedGate {
            refusal: None,
        };
    }

    /// A gate that refuses with one detail.
    fn refusing(detail: &str) -> ScriptedGate {
        return ScriptedGate {
            refusal: Some(String::from(detail)),
        };
    }
}

impl crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::BeforeRequests
    for ScriptedGate
{
    fn verdict(
        &self
    ) -> crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::Verdict
    {
        let Some(detail) = &self.refusal else {
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::Verdict::Compatible(
                crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::Facts {
                    target: "x86_64-unknown-linux-gnu",
                    version: None,
                    absent: Vec::new(),
                    base_btf_bytes: 0,
                    module_btf_bytes: 0,
                    header_bytes: (0, 0),
                },
            );
        };
        return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::Verdict::Refused(
            monochromatic_zfs_request_to_openzfs_kernel_device::CompatibilityRefusal {
                step: monochromatic_zfs_request_to_openzfs_kernel_device::CompatibilityStep::Device,
                file: None,
                detail: detail.clone(),
            },
        );
    }
}

/// The one kept folder the message names under the checkout's trash parent,
/// which is the folder a pending removal moved the bare slot's entries into.
fn the_kept_folder_of(
    slot_path: &Path,
    said: &str,
) -> PathBuf {
    let checkout: &Path = slot_path
        .parent()
        .and_then(|worktrees| return worktrees.parent())
        .and_then(|worktrees| return worktrees.parent())
        .expect("the slot stands under the checkout's worktrees folder");
    let parent: PathBuf = checkout.join(".claude").join("cli-git-trash");
    let mut folders: Vec<PathBuf> = Vec::new();
    for listed in std::fs::read_dir(parent.as_path())
        .expect("the trash parent stands")
        .flatten()
    {
        let path: PathBuf = listed.path();
        if path.is_dir() && said.contains(path.to_string_lossy().as_ref()) {
            folders.push(path);
        }
    }
    assert_eq!(folders.len(), 1, "one kept folder named: {folders:?}");
    return folders.remove(0);
}

/// What:
///  A pending removal whose bare slot folder holds a file moves it into a kept folder first,
///  names that folder,
///  and goes on rather than destroying the clone with the file still in the way.
/// Why:
///  A removal killed after its plan was written leaves a pending removal whose slot is bare;
///  a person can write there before the repeat,
///  and the settle's underlay removal would refuse the folder after the registration went.
#[test]
fn a_pending_removal_moves_a_file_below_the_mount_aside_and_names_the_folder() {
    let fixture: RemovalFixture = RemovalFixture::healthy("pending-removal-moves-file");
    let plan: PathBuf = fixture.plant_a_plan(HeadWord::Present, Vec::new());
    let notes: PathBuf = fixture.slot_path.join("notes.txt");
    std::fs::write(notes.as_path(), b"written after the kill").expect("a file in the bare slot");
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = an_intent_request(MountOperation::Unmount);
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let answer: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a pending removal is the removal's own");
    assert!(
        !notes.exists(),
        "the file left the bare slot folder: {}",
        answer.stderr
    );
    let kept: PathBuf = the_kept_folder_of(fixture.slot_path.as_path(), answer.stderr.as_str());
    assert_eq!(
        std::fs::read(kept.join("notes.txt").as_path()).expect("the moved file stays"),
        b"written after the kill"
    );
    assert!(
        answer.stderr.contains("were moved to"),
        "the sentence names the kept folder: {}",
        answer.stderr
    );
    assert!(
        answer
            .stderr
            .contains("Nothing was removed and Git did not run"),
        "the removal goes on after the move: {}",
        answer.stderr
    );
    assert!(plan.exists(), "the scripted run destroyed nothing");
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A pending removal whose head is requested or unknown,
///  whose clone the pool proves gone,
///  also moves a file written into the bare folder into a kept folder before it goes on.
/// Why:
///  The gone clone's request cannot be read,
///  and the gate now lets such a plan through to the settle,
///  so the bare folder must still be emptied before anything is destroyed.
#[test]
fn a_pending_removal_of_a_gone_clone_moves_a_file_below_the_mount_aside() {
    for head in [HeadWord::Requested, HeadWord::Unknown] {
        let fixture: RemovalFixture =
            RemovalFixture::healthy(&format!("pending-gone-file-{}", head.word()));
        let mut gone: ScriptedPool = fixture.healthy_pool();
        gone.identities
            .retain(|(name, _identity)| return name.as_str() != CLONE);
        let _plan: PathBuf = fixture.plant_a_plan(head, Vec::new());
        let notes: PathBuf = fixture.slot_path.join("notes.txt");
        std::fs::write(notes.as_path(), b"after the clone went").expect("a file in the bare slot");
        let mounts: ScriptedMountTable = nothing_is_mounted();
        let intents: ScriptedIntent = no_intent_asked();
        let sources: SlotReadingSources<'_> = SlotReadingSources {
            mounts: &mounts,
            intents: &intents,
        };
        let probe = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::ScriptedDatasetProbe::of(&gone);
        let gate: ScriptedGate = ScriptedGate::passing();
        let answer: BoundSlotRemovalAnswer = the_removal_with(
            &TheSlotRemoval {
                target: fixture.slot_path.as_path(),
                common_dir: fixture.common_dir.as_path(),
                force: RemovalForce::none(),
                cleanliness: &AWorktreeNoControlMayRead,
                forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
                compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
            },
            &TheRemovalsReadings {
                reads: RemovalReads::ScriptedWithProbe {
                    pool: &gone,
                    probe: &probe,
                    gate: &gate,
                },
                sources: &sources,
            },
        )
        .expect("a pending removal of a gone clone is the removal's own");
        assert!(
            !notes.exists(),
            "the file left the bare slot folder for head {}: {}",
            head.word(),
            answer.stderr
        );
        let kept: PathBuf = the_kept_folder_of(fixture.slot_path.as_path(), answer.stderr.as_str());
        assert_eq!(
            std::fs::read(kept.join("notes.txt").as_path()).expect("the moved file stays"),
            b"after the clone went"
        );
        assert!(
            answer.stderr.contains("were moved to"),
            "the sentence names the kept folder for head {}: {}",
            head.word(),
            answer.stderr
        );
        assert!(
            answer
                .stderr
                .contains("Nothing was removed and Git did not run"),
            "the gone clone's removal goes on: {}",
            answer.stderr
        );
        remove(fixture.common_dir.parent().expect("the fixture root"));
    }
}

/// What:
///  A pending removal whose bare folder cannot be emptied refuses before anything is destroyed,
///  keeps the file and the plan,
///  and names the way out.
/// Why:
///  A process working in the folder keeps the file where it is,
///  and a refusal after the clone's destroy would leave the person a repeat that cannot finish.
#[test]
fn a_pending_removals_set_aside_refusal_keeps_the_file_and_names_the_way_out() {
    let fixture: RemovalFixture = RemovalFixture::healthy("pending-removal-set-aside-refused");
    let plan: PathBuf = fixture.plant_a_plan(HeadWord::Present, Vec::new());
    let notes: PathBuf = fixture.slot_path.join("notes.txt");
    std::fs::write(notes.as_path(), b"keep me").expect("a file in the bare slot");
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command
        .arg("30")
        .current_dir(fixture.slot_path.as_path())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut child: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
            .expect("a process working in the folder");
    let mounts: ScriptedMountTable = nothing_is_mounted();
    let intents: ScriptedIntent = an_intent_request(MountOperation::Unmount);
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let refusal: BoundSlotRemovalAnswer = the_removal_with(
        &TheSlotRemoval {
            target: fixture.slot_path.as_path(),
            common_dir: fixture.common_dir.as_path(),
            force: RemovalForce::none(),
            cleanliness: &AWorktreeNoControlMayRead,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    )
    .expect("a pending removal whose folder is in use refuses");
    let _killed = child.kill();
    let _waited = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
        child,
        std::time::Duration::from_secs(5),
    );
    assert_eq!(refusal.code, REFUSED_EXIT_CODE);
    assert!(
        refusal
            .stderr
            .contains("because a process still works there"),
        "the refusal names the process holding the folder: {}",
        refusal.stderr
    );
    assert!(
        refusal.stderr.contains("Ways forward:")
            && refusal.stderr.contains("git worktree remove --"),
        "the sentence names the way out: {}",
        refusal.stderr
    );
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the file stays"),
        b"keep me"
    );
    assert!(
        plan.exists(),
        "the plan stands, so the refusal destroyed nothing"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A pending removal's absence proof takes the compatibility gate's verdict first,
///  and its answer when the gate refuses is a sentence that says so.
/// Why:
///  The absence proof opens the kernel's ZFS device,
///  and every other account-side pool read takes the gate before its first request.
#[test]
fn a_pending_removals_absence_proof_names_the_compatibility_gate_that_refused() {
    for head in [HeadWord::Requested, HeadWord::Unknown] {
        let fixture: RemovalFixture =
            RemovalFixture::healthy(&format!("pending-gate-refused-{}", head.word()));
        let mut gone: ScriptedPool = fixture.healthy_pool();
        gone.identities
            .retain(|(name, _identity)| return name.as_str() != CLONE);
        let plan: PathBuf = fixture.plant_a_plan(head, Vec::new());
        let mounts: ScriptedMountTable = nothing_is_mounted();
        let intents: ScriptedIntent = no_intent_asked();
        let sources: SlotReadingSources<'_> = SlotReadingSources {
            mounts: &mounts,
            intents: &intents,
        };
        let probe = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::ScriptedDatasetProbe::of(&gone);
        let gate: ScriptedGate = ScriptedGate::refusing("it is absent");
        let refusal: BoundSlotRemovalAnswer = the_removal_with(
            &TheSlotRemoval {
                target: fixture.slot_path.as_path(),
                common_dir: fixture.common_dir.as_path(),
                force: RemovalForce::none(),
                cleanliness: &AWorktreeNoControlMayRead,
                forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
                compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
            },
            &TheRemovalsReadings {
                reads: RemovalReads::ScriptedWithProbe {
                    pool: &gone,
                    probe: &probe,
                    gate: &gate,
                },
                sources: &sources,
            },
        )
        .expect("a refusing gate refuses the pending removal's absence proof");
        assert_eq!(refusal.code, REFUSED_EXIT_CODE);
        assert!(
            refusal
                .stderr
                .contains("the ZFS compatibility gate refused before any pool request"),
            "the refusal names the gate: {}",
            refusal.stderr
        );
        assert!(
            refusal.stderr.contains("it is absent"),
            "the refusal carries the gate's own detail: {}",
            refusal.stderr
        );
        assert!(plan.exists(), "the plan stands, so nothing was destroyed");
        remove(fixture.common_dir.parent().expect("the fixture root"));
    }
}

/// A cleanliness reading no control may reach.
/// Why:
///  An unmounted clone holds no worktree to read,
///  and a resume read it in its first run,
///  so a reading that fails the test proves neither decision asked Git about files this machine does not have mounted.
struct AWorktreeNoControlMayRead;

impl TheSlotsCleanliness for AWorktreeNoControlMayRead {
    fn the_slot_is_clean(
        &self,
        _places: &crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotToCheck<'_>,
    ) -> Result<(), CleanRefusal> {
        panic!("a removal read the cleanliness of a clone that is unmounted");
    }
}

/// A cleanliness reading of a worktree holding one change.
struct AWorktreeWithChanges;

impl TheSlotsCleanliness for AWorktreeWithChanges {
    fn the_slot_is_clean(
        &self,
        _places: &crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotToCheck<'_>,
    ) -> Result<(), CleanRefusal> {
        return Err(CleanRefusal::new(
            CleanRefusalKind::FileChanged,
            "`a.txt`: modified",
        ));
    }
}

/// What:
///  A cleanliness reading of a slot whose worktree holds `tracked.txt` when that file stands there.
/// Why:
///  A control writes that file while another removal holds the claim and reads the refusal the first check words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ACleanlinessOfTheSlotFile implements TheSlotsCleanliness { theSlotIsClean(places) { if (exists(join(places.slot, 'tracked.txt'))) throw FileChanged; } }
/// ```
struct ACleanlinessOfTheSlotFile;

impl TheSlotsCleanliness for ACleanlinessOfTheSlotFile {
    fn the_slot_is_clean(
        &self,
        places: &crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotToCheck<'_>,
    ) -> Result<(), CleanRefusal> {
        if places.slot.join("tracked.txt").exists() {
            return Err(CleanRefusal::new(
                CleanRefusalKind::FileChanged,
                "`tracked.txt`: modified",
            ));
        }
        return Ok(());
    }
}

/// A cleanliness reading that answers clean and carries the command's Git context.
struct ACleanlinessWithGitContext<'a> {
    context: &'a crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
}

impl TheSlotsCleanliness for ACleanlinessWithGitContext<'_> {
    fn the_slot_is_clean(
        &self,
        _places: &crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::TheSlotToCheck<'_>,
    ) -> Result<(), CleanRefusal> {
        return Ok(());
    }

    fn git_context(
        &self
    ) -> Option<&crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext>{
        return Some(self.context);
    }
}

/// A mount table a control can change while another removal holds the claim.
struct AMutableMounts {
    rows: std::sync::Mutex<Vec<MountedDatasetInstance>>,
}

impl AMutableMounts {
    /// A mount table with nothing at the slot.
    fn nothing() -> AMutableMounts {
        return AMutableMounts {
            rows: std::sync::Mutex::new(Vec::new()),
        };
    }

    /// A mount table where the clone stands at the fixture's slot.
    fn holding_the_clone_at(fixture: &RemovalFixture) -> AMutableMounts {
        let mounts: AMutableMounts = AMutableMounts::nothing();
        mounts.mount_the_clone_at_slot(fixture.slot_path.as_path());
        return mounts;
    }

    /// Put the clone's mount at one slot path.
    fn mount_the_clone_at_slot(
        &self,
        slot: &Path,
    ) {
        self.rows
            .lock()
            .expect("the mount table lock")
            .push(MountedDatasetInstance {
                dataset: String::from(CLONE),
                mount_point: slot.to_path_buf(),
                root: PathBuf::from("/"),
            });
    }
}

impl MountedDatasets for AMutableMounts {
    fn mounted_datasets(&self) -> Result<Vec<MountedDatasetInstance>, String> {
        return Ok(self.rows.lock().expect("the mount table lock").clone());
    }

    fn mount_holding(
        &self,
        _path: &Path,
    ) -> Result<Option<MountHoldingAPath>, String> {
        return Ok(None);
    }
}

/// A holder thread that keeps the slot's claim until the control releases it.
struct AClaimHolder {
    let_go: std::sync::mpsc::Sender<()>,
    thread: std::thread::JoinHandle<()>,
}

impl AClaimHolder {
    /// Let the holder give the claim back and wait for its thread to end.
    fn release(self) {
        let _ = self.let_go.send(());
        self.thread.join().expect("the claim holder ends");
    }
}

/// Take the slot's claim on a thread of its own and wait until it stands.
fn hold_the_slots_claim_until_released(common: &Path) -> AClaimHolder {
    let (held_tx, held_rx) = std::sync::mpsc::channel();
    let (let_go_tx, let_go_rx) = std::sync::mpsc::channel::<()>();
    let common_dir: PathBuf = common.to_path_buf();
    let thread: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        let claim = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::take_the_removals_claim(common_dir.as_path(), SLOT)
            .expect("the holder takes the slot's claim");
        let _ = held_tx.send(());
        let _ = let_go_rx.recv();
        drop(claim);
    });
    held_rx.recv().expect("the holder says it holds the claim");
    return AClaimHolder {
        let_go: let_go_tx,
        thread,
    };
}

/// A short claim wait a control hands the removal order.
fn a_short_claim_wait() -> crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave
{
    return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave::for_a_claim_holder(
        std::time::Duration::from_secs(5),
        std::time::Duration::from_millis(20),
        std::time::Duration::from_secs(5),
    );
}

/// A short unmount wait a control hands its scripted unmount.
fn a_short_unmount_wait() -> crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave
{
    return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave::over(
        std::time::Duration::from_secs(5),
        std::time::Duration::from_millis(20),
    );
}

/// An unmount that answers holder-held a stated number of times,
/// then succeeds.
struct AHeldUnmount {
    clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
    refusals: Cell<usize>,
    calls: Cell<usize>,
    wait: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave,
}

impl crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount for AHeldUnmount {
    fn the_wait_for_a_holder(
        &self
    ) -> Option<&crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave> {
        return Some(&self.wait);
    }

    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        _values: &NvList,
        _the_pools_answer: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
    ) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::UnmountAnswer, RemovalStop> {
        let calls: usize = self.calls.get() + 1;
        self.calls.set(calls);
        let left: usize = self.refusals.get();
        if left > 0 {
            self.refusals.set(left - 1);
            return Err(RemovalStop::UnmountFailed {
                step: String::from(crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord::HolderHeld.word()),
                said: String::from("a holder still uses the clone"),
            });
        }
        return Ok(crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::UnmountAnswer {
            dataset: self.clone_guid,
            operation: MountOperation::Unmount,
            nonce: intent.nonce.clone(),
            outcome: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome::Done,
            mount_id: None,
            failed_step: None,
            errno: None,
            said: None,
        });
    }
}

/// The binding reading of one fixture's slot.
fn the_fixture_binding(fixture: &RemovalFixture) -> BindingReading {
    return crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::read_binding_reading(
        home_folder(fixture.common()).as_path(),
        SLOT,
    );
}

/// The request one fixture's typed removal of a mounted clone carries.
fn a_typed_request<'a>(
    fixture: &'a RemovalFixture,
    cleanliness: &'a dyn TheSlotsCleanliness,
    force: RemovalForce,
) -> TheSlotRemoval<'a> {
    return TheSlotRemoval {
        target: fixture.slot_path.as_path(),
        common_dir: fixture.common_dir.as_path(),
        force,
        cleanliness,
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
    };
}

/// The claim is released after a refusal under it.
fn the_claim_is_released(fixture: &RemovalFixture) -> bool {
    return crate::converting_the_main_checkout::single_owner_claim::live_owner_of(
        home_folder(fixture.common()).as_path(),
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix(SLOT).as_os_str(),
    )
    .expect("the claim folder answers")
    .is_none();
}

/// Run one typed removal's order over the scripted ZFS seams with its check after a wait.
fn complete_the_typed_removal_under_the_claim(
    fixture: &RemovalFixture,
    request: &TheSlotRemoval<'_>,
    mounts: &dyn MountedDatasets,
    unmount: &dyn crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount,
    wait: Option<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave>,
    looks: &std::sync::Arc<std::sync::atomic::AtomicUsize>,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>{
    let recorded = fixture.recorded();
    let entry = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry {
        common_dir: fixture.common(),
        slot: SLOT,
    };
    let pool = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::LivePool::healthy(
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::ORIGIN_OWN_NAME,
    );
    let hidden = Rc::new(Cell::new(false));
    let probe = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::EpochProbe {
        pool: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::the_checks_pool(),
        hidden: Rc::clone(&hidden),
    };
    let device = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::ClearingDevice::over(&pool);
    let head = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::ScriptedHead::succeeding(
        fixture.plan_folder(),
        recorded.clone_guid,
        Rc::clone(&hidden),
    );
    let holders = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::ScriptedHolders::always(
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_clear_scan(),
    );
    let settle = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::ScriptedSettle::succeeding();
    let staging = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::AStagingFolderAControlAnswers::making_nothing();
    let check = || {
        looks.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        return super::super::worktree_removal_checking_under_the_claim::the_refusals_after_a_wait(
            request, SLOT, mounts,
        );
    };
    let input = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion {
        entry: &entry,
        reads: &pool,
        unmount,
        staging: &staging,
        clock: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::ScriptedClock,
        check: &probe,
        probe: &probe,
        snapshots: &device,
        head: &head,
        holders: &holders,
        compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::NoCompareCloneCleanup,
        after_a_wait: Some(&check),
        settle: &settle,
        cancelling: None,
        budget: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::the_budget(),
        now: "2026-11-25T09:12:44-05:00",
        force: request.force,
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    };
    let removed = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::TheRemovedWorktree::of_recorded_binding(
        fixture.common(),
        &recorded,
    );
    return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion::complete_after_check_for_the_order(
        &input,
        &check,
        crate::converting_the_main_checkout::single_owner_claim_record::ClaimPurpose::Removal,
        wait,
        Some(removed),
    );
}

/// A done unmount answer for one fixture's clone.
fn a_done_unmount(
    fixture: &RemovalFixture
) -> crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::ADoneUnmount{
    return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::ADoneUnmount {
        clone_guid: fixture.recorded().clone_guid,
    };
}

/// What:
///  A cancel mounts the copy back during the wait and a file is written:
///  the check reads the mount under the claim and keeps the worktree.
#[test]
fn a_cancel_mounting_the_copy_back_during_the_wait_keeps_a_written_file() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-cancelled-mount");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = std::sync::Arc::new(AMutableMounts::nothing());
    let holder = hold_the_slots_claim_until_released(fixture.common());
    let slot_path: PathBuf = fixture.slot_path.clone();
    let mounts_in_hook = std::sync::Arc::clone(&mounts);
    let slot_in_hook = slot_path.clone();
    let wait = a_short_claim_wait().with_wait_hook(Box::new(move || {
        mounts_in_hook.mount_the_clone_at_slot(slot_in_hook.as_path());
        std::fs::write(
            slot_in_hook.join("tracked.txt").as_path(),
            b"written during the wait",
        )
        .expect("a file written during the wait");
        holder.release();
    }));
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = a_done_unmount(&fixture);
    let result = complete_the_typed_removal_under_the_claim(
        &fixture,
        &request,
        mounts.as_ref(),
        &unmount,
        Some(wait),
        &looks,
    );
    let stop =
        result.expect_err("a file written after a cancel mounted the copy back keeps the worktree");
    assert!(matches!(stop, RemovalStop::WorktreeKept(_)), "{stop:?}");
    assert!(
        stop.message().contains("modified or untracked files")
            && stop.message().contains("`tracked.txt`: modified"),
        "{}",
        stop.message()
    );
    assert_eq!(
        std::fs::read(fixture.slot_path.join("tracked.txt").as_path()).expect("the file stays"),
        b"written during the wait"
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no removal record was written"
    );
    assert!(the_claim_is_released(&fixture), "the claim is given back");
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "one look after the wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// A mount table that cannot be read.
struct AMountTableNobodyCanRead;

impl MountedDatasets for AMountTableNobodyCanRead {
    fn mounted_datasets(&self) -> Result<Vec<MountedDatasetInstance>, String> {
        return Err(String::from("the mount table went away"));
    }

    fn mount_holding(
        &self,
        _path: &Path,
    ) -> Result<Option<MountHoldingAPath>, String> {
        return Ok(None);
    }
}

/// What:
///  The mount table cannot be read after the wait:
///  an unforced removal keeps the worktree and says why,
///  and a forced one asks nothing.
#[test]
fn a_mount_table_nobody_can_read_after_the_wait_keeps_the_worktree_unforced() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-cancelled-mount");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let unforced = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let said: String =
        super::super::worktree_removal_checking_under_the_claim::the_refusals_after_a_wait(
            &unforced,
            SLOT,
            &AMountTableNobodyCanRead,
        )
        .expect_err("an unread mount table keeps the worktree");
    assert!(
        said.contains("the mount table went away") && said.contains("Nothing was removed"),
        "{said}"
    );
    let forced = a_typed_request(&fixture, &cleanliness, RemovalForce::of_count(1));
    assert_eq!(
        super::super::worktree_removal_checking_under_the_claim::the_refusals_after_a_wait(
            &forced,
            SLOT,
            &AMountTableNobodyCanRead,
        ),
        Ok(())
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A file written while another removal holds the claim keeps the worktree when the typed removal takes it,
///  unforced,
///  and leaves the claim given back and no removal record written.
#[test]
fn a_file_written_during_the_wait_keeps_the_worktree_unforced() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-file-written");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let holder = hold_the_slots_claim_until_released(fixture.common());
    let written: PathBuf = fixture.slot_path.join("tracked.txt");
    let written_in_hook: PathBuf = written.clone();
    let wait = a_short_claim_wait().with_wait_hook(Box::new(move || {
        std::fs::write(written_in_hook.as_path(), b"written during the wait")
            .expect("a file written during the wait");
        holder.release();
    }));
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = a_done_unmount(&fixture);
    let result = complete_the_typed_removal_under_the_claim(
        &fixture,
        &request,
        &mounts,
        &unmount,
        Some(wait),
        &looks,
    );
    let stop = result.expect_err("a file written during the wait keeps the worktree");
    assert!(matches!(stop, RemovalStop::WorktreeKept(_)), "{stop:?}");
    assert!(
        stop.message().contains("modified or untracked files")
            && stop.message().contains("`tracked.txt`: modified")
            && stop.message().contains("git worktree remove --force"),
        "{}",
        stop.message()
    );
    assert_eq!(
        std::fs::read(written.as_path()).expect("the file stays"),
        b"written during the wait"
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no removal record was written"
    );
    assert!(the_claim_is_released(&fixture), "the claim is given back");
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "one look after the wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  An ignored file a worktree add set aside in its trash,
///  written while another removal holds the claim,
///  refuses under the claim in the words the check before the claim uses.
#[test]
fn an_ignored_trash_file_written_during_the_wait_refuses_as_before_the_claim() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-trash-written");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let binding = the_fixture_binding(&fixture);
    let holder = hold_the_slots_claim_until_released(fixture.common());
    let slot_path: PathBuf = fixture.slot_path.clone();
    let wait = a_short_claim_wait().with_wait_hook(Box::new(move || {
        use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of;
        use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
            MANIFEST_FILE_NAME,
            TRASH_PARENT,
        };
        let trash: PathBuf = slot_path.join(TRASH_PARENT).join("ab".repeat(20));
        let entry: PathBuf = trash.join("d0");
        std::fs::create_dir_all(trash.as_path()).expect("the trash folder");
        std::fs::write(entry.as_path(), b"a writer's line\n").expect("the writer's file");
        let trash_file = std::fs::File::open(trash.as_path()).expect("the trash opens");
        let entry_file = std::fs::File::open(entry.as_path()).expect("the entry opens");
        let trash_identity = identity_of(&trash_file).expect("the trash's identity");
        let entry_identity = identity_of(&entry_file).expect("the entry's identity");
        std::fs::write(
            trash.join(MANIFEST_FILE_NAME).as_path(),
            format!(
                "k{};{};w0",
                trash_identity.encode(),
                entry_identity.encode()
            )
            .as_bytes(),
        )
        .expect("the trash manifest");
        holder.release();
    }));
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = a_done_unmount(&fixture);
    let result = complete_the_typed_removal_under_the_claim(
        &fixture,
        &request,
        &mounts,
        &unmount,
        Some(wait),
        &looks,
    );
    let stop = result.expect_err("the writer's trash file keeps the worktree under the claim");
    let first = refusals_before_the_removal(&request, true, &binding, SLOT, &None)
        .expect("the check before the claim refuses the writer's trash file");
    assert!(matches!(stop, RemovalStop::WorktreeKept(_)), "{stop:?}");
    assert!(
        first.stderr.contains("files a worktree add set aside")
            && stop.message().contains("files a worktree add set aside"),
        "first={} second={}",
        first.stderr,
        stop.message()
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no removal record was written"
    );
    assert!(the_claim_is_released(&fixture), "the claim is given back");
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  An ordinary ignored file written during the wait is treated as it is before the claim:
///  the cleanliness proof does not name it,
///  and the removal goes on.
#[test]
fn an_ordinary_ignored_file_written_during_the_wait_is_treated_as_before_the_claim() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-ignored-file");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let holder = hold_the_slots_claim_until_released(fixture.common());
    let ignored: PathBuf = fixture.slot_path.join("ignored.log");
    let ignored_in_hook: PathBuf = ignored.clone();
    let wait = a_short_claim_wait().with_wait_hook(Box::new(move || {
        std::fs::write(ignored_in_hook.as_path(), b"ignored during the wait")
            .expect("an ignored file");
        holder.release();
    }));
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = a_done_unmount(&fixture);
    let result = complete_the_typed_removal_under_the_claim(
        &fixture,
        &request,
        &mounts,
        &unmount,
        Some(wait),
        &looks,
    );
    assert!(
        result.is_ok(),
        "an ordinary ignored file does not keep the worktree: {:?}",
        result.err().map(|stop| return stop.message())
    );
    assert!(the_claim_is_released(&fixture), "the claim is released");
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "one look after the wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  With nothing written during the wait,
///  the typed removal takes the claim and removes as before.
#[test]
fn nothing_written_during_the_wait_is_removed_as_now() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-nothing-written");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let holder = hold_the_slots_claim_until_released(fixture.common());
    let wait = a_short_claim_wait().with_wait_hook(Box::new(move || {
        holder.release();
    }));
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = a_done_unmount(&fixture);
    let done = complete_the_typed_removal_under_the_claim(
        &fixture,
        &request,
        &mounts,
        &unmount,
        Some(wait),
        &looks,
    )
    .expect("nothing written lets the removal finish");
    assert_eq!(done.head, HeadWord::Gone, "the clone's head was destroyed");
    assert!(the_claim_is_released(&fixture), "the claim is released");
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "one look after the claim wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  With a force,
///  a file written during the wait is allowed to be lost after the claim as before it:
///  the removal goes on and destroys the clone.
#[test]
fn with_force_a_file_written_during_the_wait_does_not_keep_the_worktree() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-force");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::of_count(1));
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let holder = hold_the_slots_claim_until_released(fixture.common());
    let written: PathBuf = fixture.slot_path.join("tracked.txt");
    let written_in_hook: PathBuf = written.clone();
    let wait = a_short_claim_wait().with_wait_hook(Box::new(move || {
        std::fs::write(written_in_hook.as_path(), b"written during the wait")
            .expect("a file written during the wait");
        holder.release();
    }));
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = a_done_unmount(&fixture);
    let done = complete_the_typed_removal_under_the_claim(
        &fixture,
        &request,
        &mounts,
        &unmount,
        Some(wait),
        &looks,
    )
    .expect("one force passes the refusal after the claim too");
    assert_eq!(done.head, HeadWord::Gone, "the clone's head was destroyed");
    assert!(the_claim_is_released(&fixture), "the claim is released");
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "one look after the wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A removal that resumes an unmounted clone whose earlier run already destroyed something
///  meets no cleanliness refusal under the claim for a file that stands there.
#[test]
fn a_resumed_unmounted_removal_is_not_stopped_by_a_check_it_would_not_have_met() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-resumed-unmounted");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::nothing();
    let holder = hold_the_slots_claim_until_released(fixture.common());
    let slot_path: PathBuf = fixture.slot_path.clone();
    let wait = a_short_claim_wait().with_wait_hook(Box::new(move || {
        std::fs::write(slot_path.join("tracked.txt").as_path(), b"a resumed file")
            .expect("a file in the unmounted slot");
        holder.release();
    }));
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = a_done_unmount(&fixture);
    let done = complete_the_typed_removal_under_the_claim(
        &fixture,
        &request,
        &mounts,
        &unmount,
        Some(wait),
        &looks,
    )
    .expect("an unmounted resume is not stopped by the cleanliness check");
    assert_eq!(done.head, HeadWord::Gone);
    assert_eq!(
        std::fs::read(fixture.slot_path.join("tracked.txt").as_path()).expect("the file stays"),
        b"a resumed file"
    );
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "one look after the wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A holder writes a file and leaves during the unmount's wait:
///  the check runs right before the next unmount try and keeps the clone mounted with no record.
#[test]
fn a_file_written_during_the_unmount_wait_keeps_the_copy_mounted_and_writes_no_record() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-unmount-wait-file");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let written: PathBuf = fixture.slot_path.join("tracked.txt");
    let written_in_hook: PathBuf = written.clone();
    let wait = a_short_unmount_wait().with_wait_hook(Box::new(move || {
        std::fs::write(
            written_in_hook.as_path(),
            b"written during the unmount wait",
        )
        .expect("a file written during the unmount wait");
    }));
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = AHeldUnmount {
        clone_guid: fixture.recorded().clone_guid,
        refusals: Cell::new(1),
        calls: Cell::new(0),
        wait,
    };
    let result = complete_the_typed_removal_under_the_claim(
        &fixture, &request, &mounts, &unmount, None, &looks,
    );
    let stop = result.expect_err("a file written during the unmount wait keeps the clone");
    assert!(matches!(stop, RemovalStop::WorktreeKept(_)), "{stop:?}");
    assert!(
        stop.message().contains("modified or untracked files")
            && stop.message().contains("`tracked.txt`: modified"),
        "{}",
        stop.message()
    );
    assert_eq!(unmount.calls.get(), 1, "the second unmount try did not run");
    assert_eq!(
        super::super::worktree_removal_checking_under_the_claim::whether_the_clone_is_mounted_at_the_slot(
            &the_fixture_binding(&fixture),
            &mounts,
            fixture.slot_path.as_path(),
        ),
        Ok(true),
        "the copy is still mounted at its slot"
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no removal record was written"
    );
    assert!(the_claim_is_released(&fixture), "the claim is given back");
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "one look after the holder wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A holder leaves during the unmount's wait and nothing was written:
///  the next try unmounts and the removal finishes.
#[test]
fn a_holder_that_leaves_the_unmount_wait_with_nothing_written_is_removed() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-unmount-wait-clear");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = AHeldUnmount {
        clone_guid: fixture.recorded().clone_guid,
        refusals: Cell::new(1),
        calls: Cell::new(0),
        wait: a_short_unmount_wait(),
    };
    let done = complete_the_typed_removal_under_the_claim(
        &fixture, &request, &mounts, &unmount, None, &looks,
    )
    .expect("a holder that left lets the removal finish");
    assert_eq!(done.head, HeadWord::Gone, "the clone's head was destroyed");
    assert_eq!(
        unmount.calls.get(),
        2,
        "the unmount was tried again after the wait"
    );
    assert!(the_claim_is_released(&fixture), "the claim is released");
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "one look after the holder wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  A removal that waited for nothing makes no second look.
#[test]
fn a_removal_without_a_wait_makes_no_second_look() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-no-wait-look");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = a_done_unmount(&fixture);
    let done = complete_the_typed_removal_under_the_claim(
        &fixture,
        &request,
        &mounts,
        &unmount,
        Some(a_short_claim_wait()),
        &looks,
    )
    .expect("the removal with no wait finishes");
    assert_eq!(done.head, HeadWord::Gone);
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "no look without a wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  Each unmount try after a holder wait is looked at once.
#[test]
fn each_unmount_try_after_a_holder_wait_is_looked_at_once() {
    let fixture: RemovalFixture = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture("under-claim-each-look");
    let cleanliness = ACleanlinessOfTheSlotFile;
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = AHeldUnmount {
        clone_guid: fixture.recorded().clone_guid,
        refusals: Cell::new(2),
        calls: Cell::new(0),
        wait: a_short_unmount_wait(),
    };
    let done = complete_the_typed_removal_under_the_claim(
        &fixture, &request, &mounts, &unmount, None, &looks,
    )
    .expect("two holder waits let the third try finish");
    assert_eq!(done.head, HeadWord::Gone);
    assert_eq!(unmount.calls.get(), 3, "three unmount tries ran");
    assert_eq!(
        looks.load(std::sync::atomic::Ordering::SeqCst),
        2,
        "one look for each wait"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// A real Git repository and linked worktree with the binding and pool fixture the removal reads.
fn a_real_git_removal_fixture(name: &str) -> (RemovalFixture, crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext){
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
        bytes_as_hexadecimal,
        path_as_hexadecimal,
    };
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
        ORIGIN_CREATETXG,
        ORIGIN_DATASET_GUID,
    };
    let root: PathBuf = fixture(&format!("under-claim-real-git-{name}"));
    let main: PathBuf = repository(root.as_path(), "main");
    let tracked: PathBuf = main.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"tracked\n").expect("a tracked file");
    git(main.as_path(), &["add", "--", "tracked.txt"]);
    git(main.as_path(), &["commit", "--quiet", "--message=initial"]);
    let slot: PathBuf = root.join(SLOT);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            slot.to_str().expect("a UTF-8 slot path"),
        ],
    );
    let common: PathBuf = main.join(".git");
    let registration: PathBuf = common.join("worktrees").join(SLOT);
    let origin_own_name: &str = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::ORIGIN_OWN_NAME;
    let full_origin: String = format!("{ORIGIN_DATASET}@{origin_own_name}");
    let repository_identity: FolderIdentity =
        FolderIdentity::of_folder(common.as_path()).expect("the common directory's identity");
    let slot_identity: FolderIdentity =
        FolderIdentity::of_folder(slot.as_path()).expect("the slot's identity");
    let registration_identity: FolderIdentity =
        FolderIdentity::of_folder(registration.as_path()).expect("the registration's identity");
    let lines: Vec<String> = vec![
        String::from(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::BINDING_HEADER),
        String::from("claim=1"),
        String::from("nonce=00112233445566778899aabbccddeeff"),
        format!("request=branch {}", bytes_as_hexadecimal(b"main")),
        String::from("phase=filled"),
        format!("checkoutDataset={ORIGIN_DATASET}"),
        format!("checkoutDatasetGuid={ORIGIN_DATASET_GUID}"),
        format!("repository={}", path_as_hexadecimal(common.as_path())),
        format!("repositoryIdentity={}", repository_identity.encode()),
        format!("slot={}", path_as_hexadecimal(slot.as_path())),
        format!("slotIdentity={}", slot_identity.encode()),
        format!("registration={}", path_as_hexadecimal(registration.as_path())),
        format!("registrationIdentity={}", registration_identity.encode()),
        format!("pool={POOL}"),
        format!("poolGuid={POOL_GUID}"),
        format!("originSnapshot={full_origin}"),
        format!("originSnapshotGuid={ORIGIN_SNAPSHOT_GUID}"),
        format!("originSnapshotCreatetxg={ORIGIN_CREATETXG}"),
        format!("originDataset={ORIGIN_DATASET}"),
        format!("originDatasetGuid={ORIGIN_DATASET_GUID}"),
        format!("cloneDataset={CLONE}"),
        format!("cloneGuid={CLONE_GUID}"),
        format!("cloneCreatetxg={CLONE_CREATETXG}"),
        format!("pointer={}", bytes_as_hexadecimal(b"gitdir: /nowhere\n")),
    ];
    let fixture_value: RemovalFixture = RemovalFixture {
        common_dir: common.clone(),
        slot_path: slot,
        registration,
        binding_lines: lines,
        origin_snapshot: full_origin,
    };
    fixture_value.write_the_binding();
    fixture_value.write_the_origin_inventory();
    let mut context = git_context();
    context.common_dir = Some(common);
    return (fixture_value, context);
}

/// What:
///  A commit made on a detached `HEAD` during the wait for the claim is kept by the check after the wait.
#[test]
fn a_commit_on_a_detached_head_during_the_claim_wait_is_kept() {
    let (fixture, context) = a_real_git_removal_fixture("detached-commit");
    let cleanliness = ACleanlinessWithGitContext {
        context: &context,
    };
    let request = a_typed_request(&fixture, &cleanliness, RemovalForce::none());
    let mounts = AMutableMounts::holding_the_clone_at(&fixture);
    let holder = hold_the_slots_claim_until_released(fixture.common());
    let slot_path: PathBuf = fixture.slot_path.clone();
    let wait = a_short_claim_wait().with_wait_hook(Box::new(move || {
        git(
            slot_path.as_path(),
            &["checkout", "--quiet", "--detach", "HEAD"],
        );
        git(
            slot_path.as_path(),
            &["commit", "--quiet", "--allow-empty", "--message=late"],
        );
        holder.release();
    }));
    let looks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unmount = a_done_unmount(&fixture);
    let result = complete_the_typed_removal_under_the_claim(
        &fixture,
        &request,
        &mounts,
        &unmount,
        Some(wait),
        &looks,
    );
    let stop = result.expect_err("a commit on a detached HEAD during the wait keeps the worktree");
    assert!(matches!(stop, RemovalStop::WorktreeKept(_)), "{stop:?}");
    assert!(
        stop.message()
            .contains("keeps Git work that a removal would destroy")
            && stop.message().contains("detached HEAD")
            && stop.message().contains("--force"),
        "{}",
        stop.message()
    );
    assert_eq!(
        fixture.the_plan_folder_holds(),
        0,
        "no removal record was written"
    );
    assert!(the_claim_is_released(&fixture), "the claim is given back");
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  One clean linked worktree of a fixture repository and the binding record that makes it a filled bound slot.
struct ACloneAtItsRecord {
    root: PathBuf,
    repository: PathBuf,
    common: PathBuf,
    slot: PathBuf,
}

/// What:
///  Read the fixture paths a clean clone at its record already has.
fn clone_paths(root: &Path) -> ACloneAtItsRecord {
    return ACloneAtItsRecord {
        root: root.to_path_buf(),
        repository: std::fs::canonicalize(root.join("repo")).expect("the repository path"),
        common: std::fs::canonicalize(root.join("repo/.git")).expect("the common directory"),
        slot: std::fs::canonicalize(root.join("topic")).expect("the slot path"),
    };
}

/// What:
///  Make one clean repository with a linked worktree whose binding record says filled.
fn a_clone_at_its_record(name: &str) -> ACloneAtItsRecord {
    let root: PathBuf = fixture(name);
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repository_path.join("counted-one.txt"), b"one\n")
        .expect("the first tracked file");
    std::fs::write(repository_path.join("counted-two.txt"), b"two\n")
        .expect("the second tracked file");
    git(
        repository_path.as_path(),
        &["add", "--", "counted-one.txt", "counted-two.txt"],
    );
    git(
        repository_path.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    git(
        repository_path.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let clone: ACloneAtItsRecord = clone_paths(root.as_path());
    let registration: PathBuf = clone.common.join("worktrees").join("topic");
    let pointer: Vec<u8> = std::fs::read(clone.slot.join(".git")).expect("the pointer reads");
    publish_under(
        clone.common.as_path(),
        &record_naming(
            Phase::Filled,
            clone.slot.as_path(),
            registration.as_path(),
            Some(pointer),
        ),
        "topic",
    );
    let epoch: std::time::SystemTime = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1);
    std::fs::File::open(registration.join("index"))
        .expect("the index opens")
        .set_modified(epoch)
        .expect("the index gets an older time");
    return clone;
}

/// What:
///  The seam's answer and the bound route's answer for one mounted clone removal
///  over the context and mount table given.
fn mounted_clone_removal_answers(
    clone: &ACloneAtItsRecord,
    context: &GitContext,
) -> (
    Option<crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::ServedAnswer>,
    Option<BoundSlotRemovalAnswer>,
){
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            clone.slot.to_str().expect("a text path"),
            "zfs",
            CLONE_DATASET,
        ),
    ]);
    let facts: CopyFacts = CopyFacts {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: clone.common.clone(),
            git_dir: clone.common.clone(),
            worktree_root: clone.repository.clone(),
        },
        common_dir: Some(clone.common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: clone.slot.clone(),
            operand: clone.slot.clone().into_os_string(),
            force: false,
        }),
        removal_target: Some(clone.slot.clone()),
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let seam = a_typed_removal_of_git_work_refused_with_mounts(
        context.real_git.as_path(),
        context.overlay.as_slice(),
        &facts,
        &mounts,
    );
    let intents: ScriptedIntent = no_intent_asked();
    let sources: SlotReadingSources<'_> = SlotReadingSources {
        mounts: &mounts,
        intents: &intents,
    };
    let cleanliness = TheLiveCleanlinessForCounts {
        context,
    };
    let bound: Option<BoundSlotRemovalAnswer> = the_removal_with(
        &TheSlotRemoval {
            target: clone.slot.as_path(),
            common_dir: clone.common.as_path(),
            force: RemovalForce::none(),
            cleanliness: &cleanliness,
            forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
            compare_clone_cleanup: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::no_compare_clone_cleanup,
        },
        &TheRemovalsReadings {
            reads: RemovalReads::Unreadable(NO_POOL_WAS_ASKED),
            sources: &sources,
        },
    );
    return (seam, bound);
}

/// What:
///  The call lines of one traced file that name one syscall.
fn traced_calls_on(
    trace: &str,
    file_name: &str,
    syscalls: &[&str],
) -> usize {
    return trace
        .lines()
        .filter(|line| {
            return syscalls.iter().any(|call| {
                return line.contains(format!("{call}(").as_str());
            }) && line.contains(file_name);
        })
        .count();
}

/// What:
///  The starts of one Git subcommand in the counting stand-in's log.
fn git_starts_of(
    starts: &str,
    subcommand: &str,
) -> usize {
    return starts
        .lines()
        .filter(|line| {
            return line
                .split_whitespace()
                .any(|word| return word == subcommand);
        })
        .count();
}

/// What:
///  How often the proof's own walk states one tracked file by its name:
///  once on its first pass over the metadata,
///  twice before it opens the file (that it may be read at all and what it is),
///  and once after reading,
///  so a file replaced while it was read is noticed.
/// Why:
///  A second walk over the same files raises the number,
///  which is what `a_mounted_clean_clone_removal_asks_about_its_files_once` counts.
const STATS_OF_ONE_FILE_IN_THE_PROOF: usize = 4;

/// What:
///  The most Git programs one removal of a mounted clean clone starts:
///  its own references,
///  the objects behind them,
///  the references of the repository,
///  the commits none of them reaches,
///  and the untracked files.
/// Why:
///  A start that comes back makes every removal slower,
///  and one that goes away is an improvement and no fault.
const MOST_GIT_STARTS_OF_ONE_CLEAN_REMOVAL: usize = 5;

/// What:
///  A mounted clean clone's removal asks about each tracked file in one walk of the proof and once for untracked files,
///  with no audit status and no half-removed status asking again.
#[test]
fn a_mounted_clean_clone_removal_asks_about_its_files_once() {
    const WORKSPACE: &str = "CLI_GIT_BOUND_CLONE_REMOVAL_COUNT_WORKSPACE";
    const CONTROL: &str = "extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::tests::a_mounted_clean_clone_removal_asks_about_its_files_once";
    if let Some(root_word) = std::env::var_os(WORKSPACE) {
        let root: PathBuf = PathBuf::from(root_word);
        let clone: ACloneAtItsRecord = clone_paths(root.as_path());
        let shim: PathBuf = root.join("counting-git");
        let overlay: Vec<(std::ffi::OsString, std::ffi::OsString)> = isolated_overlay()
            .into_iter()
            .chain(switch_off())
            .chain([(
                std::ffi::OsString::from("GIT_ATTR_NOSYSTEM"),
                std::ffi::OsString::from("1"),
            )])
            .collect();
        let context: GitContext = GitContext {
            real_git: shim,
            overlay,
            global_prefix: Vec::new(),
            common_dir: Some(root.clone()),
            step_record: CurrentStepRecord::nothing(),
        };
        let _audit = removal_facts(
            &context,
            clone.slot.as_path(),
            clone.slot.as_os_str(),
            false,
            true,
        );
        let (seam, bound) = mounted_clone_removal_answers(&clone, &context);
        let mut outcome: String = format!("seam={}\n", seam.is_some());
        if let Some(answer) = bound {
            outcome.push_str(answer.stderr.as_str());
        }
        std::fs::write(root.join("outcome.txt"), outcome.as_bytes()).expect("the outcome writes");
        return;
    }
    let clone: ACloneAtItsRecord = a_clone_at_its_record("bound-clone-removal-counts");
    let starts: PathBuf = clone.root.join("git-starts.log");
    let shim: PathBuf = clone.root.join("counting-git");
    let script: String = format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec {} \"$@\"\n", starts.display(), monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT);
    executable(shim.as_path(), script.as_bytes());
    if !strace_available_or_acknowledged(CONTROL) {
        remove(clone.root.as_path());
        return;
    }
    let tracer: PathBuf = strace_program().expect("the tracer the rule above found");
    let trace: PathBuf = clone.root.join("trace.txt");
    let words: Vec<String> = vec![
        String::from("-f"),
        String::from("-e"),
        String::from("trace=openat,openat2,newfstatat,statx,readlink,readlinkat"),
        String::from("-o"),
        trace.display().to_string(),
    ];
    let borrowed: Vec<&str> = words.iter().map(String::as_str).collect();
    let _ran: std::process::Output = passed(ChildTest {
        exact_test: CONTROL,
        environment: &[(WORKSPACE, clone.root.as_os_str())],
        running_program: Some(ProgramRunningTheTest {
            program: tracer.to_str().expect("a tracer path that is text"),
            arguments_before_the_test_binary: borrowed.as_slice(),
        }),
        ..Default::default()
    });
    let starts_text: String =
        std::fs::read_to_string(starts.as_path()).expect("the starts log reads");
    let trace_text: String = std::fs::read_to_string(trace.as_path()).expect("the trace reads");
    let outcome: String =
        std::fs::read_to_string(clone.root.join("outcome.txt")).expect("the outcome reads");
    let status_starts: usize = git_starts_of(starts_text.as_str(), "status");
    let listing_starts: usize = git_starts_of(starts_text.as_str(), "ls-files");
    let total_starts: usize = starts_text
        .lines()
        .filter(|line| return !line.is_empty())
        .count();
    let mut wrong: Vec<String> = Vec::new();
    if !outcome.contains("seam=false") {
        wrong.push(format!(
            "the seam asked the half-removed question again: {outcome}"
        ));
    }
    if !outcome.contains("this control reads no pool") {
        wrong.push(format!(
            "the removal did not reach its own reads: {outcome}"
        ));
    }
    if status_starts != 0 {
        wrong.push(format!("the removal started git status {status_starts} times and must not ask it for files:\n{starts_text}"));
    }
    if listing_starts != 1 {
        wrong.push(format!("the proof must start git ls-files once for the untracked question, and started it {listing_starts} times:\n{starts_text}"));
    }
    if total_starts > MOST_GIT_STARTS_OF_ONE_CLEAN_REMOVAL {
        wrong.push(format!(
            "the removal started {total_starts} Git programs in all, more than {MOST_GIT_STARTS_OF_ONE_CLEAN_REMOVAL}:\n{starts_text}"
        ));
    }
    for name in ["counted-one.txt", "counted-two.txt"] {
        let opened: usize = traced_calls_on(trace_text.as_str(), name, &["openat", "openat2"]);
        let stated: usize = traced_calls_on(trace_text.as_str(), name, &["newfstatat", "statx"]);
        let link_read: usize =
            traced_calls_on(trace_text.as_str(), name, &["readlink", "readlinkat"]);
        if opened != 1 {
            wrong.push(format!(
                "{name} was opened {opened} times and must be opened once"
            ));
        }
        if stated != STATS_OF_ONE_FILE_IN_THE_PROOF {
            wrong.push(format!(
                "{name} was stated {stated} times and the proof alone states it {STATS_OF_ONE_FILE_IN_THE_PROOF} times"
            ));
        }
        if link_read != 0 {
            wrong.push(format!(
                "{name} had its link read {link_read} times and is no link"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "one mounted clean clone removal:\n{}\nGit starts: {total_starts}\nstatus: {status_starts}\nls-files: {listing_starts}\nthe trace:\n{trace_text}",
        wrong.join("\n")
    );
    remove(clone.root.as_path());
}

/// What:
///  A mounted bound copy whose tracked file is missing is still refused,
///  by the proof's cleanliness sentence rather than as half removed.
#[test]
fn a_mounted_bound_copy_with_a_missing_tracked_file_is_refused_by_its_proof() {
    let clone: ACloneAtItsRecord = a_clone_at_its_record("bound-clone-missing-tracked");
    std::fs::remove_file(clone.slot.join("counted-one.txt")).expect("the tracked file goes");
    let context: GitContext = git_context();
    let (seam, bound) = mounted_clone_removal_answers(&clone, &context);
    if let Some(served) = seam {
        let said: String = match served.run {
            ForwardedRun::Failed {
                stderr,
                ..
            } => stderr,
            other => panic!("a refusal carries its words, and it answered {other:?}"),
        };
        assert!(
            !said.contains("half removed"),
            "a mounted bound copy is no half-removed plain worktree: {said}"
        );
    }
    let answer: BoundSlotRemovalAnswer =
        bound.expect("a mounted bound copy is the bound route's answer");
    assert_eq!(
        answer.code,
        crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE,
        "{}",
        answer.stderr
    );
    assert!(
        answer.stderr.contains("is missing from the worktree"),
        "the proof names the missing tracked file: {}",
        answer.stderr
    );
    assert!(
        !answer.stderr.contains("half removed"),
        "the refusal is the proof's and not the half-removed report: {}",
        answer.stderr
    );
    assert!(
        clone.slot.join("counted-two.txt").is_file(),
        "nothing was removed"
    );
    remove(clone.root.as_path());
}
