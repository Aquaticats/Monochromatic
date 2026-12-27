//! What:
//!  The removal's own records,
//! removed after the settle proved the clone gone:
//!  the two inventories first,
//!  the binding last,
//!  and the plan only once the binding's files are proved gone.
//! Why:
//!  The plan is the last witness of a removal,
//!  so it is removed only after the binding that names the same clone is proved gone,
//!  and the binding's own end puts its inventories first so a kill inside that step can never
//!  leave an inventory without the binding,
//! which would refuse the next add at the slot
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "When it is removed";
//!  `doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The record's end").
//!  A binding that names another clone is a new slot's and is left,
//!  and a binding whose fields disagree with the plan is refused rather than removed:
//!  the plan's own condition is that the two records name one clone.
//!  Nothing here removes a registration,
//! a pointer or a directory a person filled;
//!  those belong to the settle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gone = removeTheRemovalRecords(commonDir, slot, plan);
//! ```

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    clone_written_name,
    kept_path_name,
    left_out_changes_name,
    restore_changes_name,
    unanswered_proof_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::{
    attempt_name,
    clean_removes_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::fill_tree_name;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::path_as_hexadecimal;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    clone_inventory_name,
    home_folder,
    origin_inventory_name,
    plans_folder,
};
use super::plan_record::{
    DestructionPlan,
    the_guid_file_name,
    the_txg_spelling,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What one removal's records looked like before they went.
/// Why:
///  A person reads which records the removal removed,
///  and a control asserts the order without reading three directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordsGone = { files: string[]; planRemoved: boolean; folderRemoved: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordsGone {
    /// The record files this run removed,
    /// in the order it removed them.
    pub files: Vec<String>,
    /// Whether the plan's file went.
    pub plan_removed: bool,
    /// Whether the empty plan folder went with it.
    pub folder_removed: bool,
}

/// What:
///  Which clone this run destroyed,
///  as the records it settles afterwards may tell it.
/// Why:
///  The steps after the head destroy compare the plan with the binding the add wrote,
///  and a binding that names another clone is a new slot's work rather than this removal's leftover.
///  A removal that destroyed a clone the pool answered with another GUID cannot pass that comparison and must not:
///  the plan records the object the pool answered,
///  the binding records the one the add wrote,
///  and the slot's claim is what proves the binding is still this removal's.
///  The settle's own proof is built from the clone the binding names in that case,
///  because the name answers nothing and both GUIDs are absent from the pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhichCloneThisRunDestroyed = 'the-records-own' | 'the-pools-answer-under-the-records-name';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhichCloneThisRunDestroyed {
    /// The plan names the clone the add recorded,
    /// field for field.
    TheRecordsOwn,
    /// The pool answered another GUID under the name the add recorded,
    /// and this run destroyed that object.
    ThePoolsAnswerUnderTheRecordsName,
}

/// What:
///  The removal's records removed under the plan's own condition:
///  the binding names this clone and this slot,
///  and its five origin fields equal the plan's.
/// Why:
///  The plan is the last witness,
///  and a binding that names another clone is a new slot's work rather than this removal's leftover.
///
/// # Throws
/// A binding that cannot be read,
/// one whose fields disagree with the plan,
/// or a file that could not be proved gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = removeTheRemovalRecords(commonDir, slot, plan, theUnreadablePlan, theRecordTheBindingMustName);
/// ```
fn a_binding_or_its_records_stop<T, E: std::fmt::Debug>(
    result: Result<T, E>,
    binding_path: &std::path::Path,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(record) => Ok(record),
        Err(refusal) => Err(RemovalStop::TheRecordsCouldNotGo {
            path: binding_path.to_path_buf(),
            said: format!("{refusal:?}"),
        }),
    };
}

pub fn remove_the_removal_records(
    common_dir: &Path,
    slot: &str,
    plan: &DestructionPlan,
    the_unreadable_plan: Option<&Path>,
    which_clone_this_run_destroyed: WhichCloneThisRunDestroyed,
) -> Result<RecordsGone, RemovalStop> {
    let home: PathBuf = home_folder(common_dir);
    let binding_path: PathBuf = home.join(binding_name(slot));
    let record =
        a_binding_or_its_records_stop(read_binding(home.as_path(), slot), binding_path.as_path())?;
    refuse_a_binding_of_another_clone(
        &record,
        plan,
        binding_path.as_path(),
        which_clone_this_run_destroyed,
    )?;
    let mut gone: RecordsGone = RecordsGone {
        files: Vec::new(),
        plan_removed: false,
        folder_removed: false,
    };
    // The leave-out lists go while the binding still names the slot,
    // because a slot with only a list left reads as a cut-off add to the service's sweep.
    remove_lists_for_slot(home.as_path(), slot);
    let names: [String; 11] = [
        origin_inventory_name(slot),
        clone_inventory_name(slot),
        kept_path_name(slot),
        fill_tree_name(slot),
        left_out_changes_name(slot),
        restore_changes_name(slot),
        unanswered_proof_name(slot),
        clone_written_name(slot),
        clean_removes_name(slot),
        attempt_name(slot),
        binding_name(slot),
    ];
    for name in names.clone() {
        let path: PathBuf = home.join(name.as_str());
        remove_one_file(path.as_path())?;
        gone.files.push(name);
    }
    for name in names {
        let path: PathBuf = home.join(name.as_str());
        if std::fs::symlink_metadata(path.as_path()).is_ok() {
            return Err(RemovalStop::TheRecordsCouldNotGo {
                path,
                said: String::from("the file still answers after its removal"),
            });
        }
    }
    let plan_path: PathBuf = plans_folder(common_dir).join(plan.facts.clone_guid.file_name());
    remove_one_file(plan_path.as_path())?;
    gone.plan_removed = true;
    // A forced removal that went past a plan it could not read removes that file here, after the destruction that makes
    //  removing it safe and under the same proof as this run's own plan
    //  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
    if let Some(unreadable) = the_unreadable_plan
        && unreadable != plan_path.as_path()
    {
        remove_one_file(unreadable)?;
        gone.files.push(format!(
            "the plan at {}, which could not be read",
            unreadable.display()
        ));
    }
    let folder: PathBuf = plans_folder(common_dir);
    if std::fs::remove_dir(folder.as_path()).is_ok() {
        gone.folder_removed = true;
    }
    return Ok(gone);
}

/// What:
///  Whether the binding that stands names this plan's clone and slot,
///  with the plan's five origin fields,
///  or only this slot when the clone was destroyed without a proof.
/// Why:
///  A binding that names another clone is a new slot's,
///  and the plan's own condition refuses to remove it or itself in that state.
///  A removal whose clone the pool answered with another GUID knows the binding's clone fields cannot match,
///  so it requires the slot's own path and nothing else;
///  the plan's line about the GUIDs is what tells a person which object went.
///
/// # Throws
/// The field in which the two records disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseABindingOfAnotherClone(read, plan, path, theRecordTheBindingMustName);
/// ```
fn refuse_a_binding_of_another_clone(
    record: &crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord,
    plan: &DestructionPlan,
    path: &Path,
    which_clone_this_run_destroyed: WhichCloneThisRunDestroyed,
) -> Result<(), RemovalStop> {
    let slot_pair: (&'static str, String, String) = (
        "slot",
        path_as_hexadecimal(record.slot_path().unwrap_or_default().as_path()),
        path_as_hexadecimal(plan.facts.target.as_path()),
    );
    if slot_pair.1 != slot_pair.2 {
        return Err(RemovalStop::TheRecordsCouldNotGo {
            path: path.to_path_buf(),
            said: format!(
                "the binding's `{}` is `{}` and the plan's is `{}`",
                slot_pair.0, slot_pair.1, slot_pair.2
            ),
        });
    }
    if which_clone_this_run_destroyed
        == WhichCloneThisRunDestroyed::ThePoolsAnswerUnderTheRecordsName
    {
        return Ok(());
    }
    let binding_guid: String = record
        .clone_guid
        .map(the_guid_file_name)
        .unwrap_or_default();
    let plan_guid: String = plan.facts.clone_guid.file_name();
    if binding_guid != plan_guid {
        return Err(RemovalStop::TheRecordsCouldNotGo {
            path: path.to_path_buf(),
            said: format!(
                "the binding's `cloneGuid` is `{binding_guid}` and the plan's is `{plan_guid}`"
            ),
        });
    }
    let origins: [(&'static str, Option<String>, String); 5] = [
        (
            "originDataset",
            record.origin_dataset.clone(),
            plan.facts.origin_dataset.clone(),
        ),
        (
            "originDatasetGuid",
            record.origin_dataset_guid.map(the_guid_file_name),
            plan.facts.origin_dataset_guid.file_name(),
        ),
        (
            "originSnapshot",
            Some(record.origin_snapshot.clone()),
            plan.facts.origin_snapshot.clone(),
        ),
        (
            "originSnapshotGuid",
            record.origin_snapshot_guid.map(the_guid_file_name),
            plan.facts.origin_snapshot_guid.file_name(),
        ),
        (
            "originSnapshotCreatetxg",
            record.origin_snapshot_createtxg.map(the_txg_spelling),
            plan.facts.origin_snapshot_createtxg.to_string(),
        ),
    ];
    for (field, binding_value, plan_value) in origins {
        if binding_value.as_deref() != Some(plan_value.as_str()) {
            return Err(RemovalStop::TheRecordsCouldNotGo {
                path: path.to_path_buf(),
                said: format!(
                    "the binding's `{field}` is `{}` and the plan's is `{plan_value}`",
                    binding_value.unwrap_or_default()
                ),
            });
        }
    }
    return Ok(());
}

/// What:
///  The binding and its two inventories removed while the plan stays as the record of a destruction that is owed.
/// Why:
///  The slot's name is free at once,
///  so a new worktree of the same name can be a clone again,
///  while the plan keyed by the old clone's GUID carries the owed destruction past a crash.
///
/// # Throws
/// A binding that cannot be read or disagrees,
/// or a file that could not go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = removeTheBindingAndInventoriesKeepingThePlan(commonDir, slot, plan);
/// ```
pub(crate) fn remove_the_binding_and_inventories_keeping_the_plan(
    common_dir: &Path,
    slot: &str,
    plan: &DestructionPlan,
) -> Result<RecordsGone, RemovalStop> {
    let home: PathBuf = home_folder(common_dir);
    let binding_path: PathBuf = home.join(binding_name(slot));
    let record =
        a_binding_or_its_records_stop(read_binding(home.as_path(), slot), binding_path.as_path())?;
    refuse_a_binding_of_another_clone(
        &record,
        plan,
        binding_path.as_path(),
        WhichCloneThisRunDestroyed::TheRecordsOwn,
    )?;
    let mut gone: RecordsGone = RecordsGone {
        files: Vec::new(),
        plan_removed: false,
        folder_removed: false,
    };
    // The leave-out lists go while the binding still names the slot,
    // because a slot with only a list left reads as a cut-off add to the service's sweep.
    remove_lists_for_slot(home.as_path(), slot);
    let names: [String; 11] = [
        origin_inventory_name(slot),
        clone_inventory_name(slot),
        kept_path_name(slot),
        fill_tree_name(slot),
        left_out_changes_name(slot),
        restore_changes_name(slot),
        unanswered_proof_name(slot),
        clone_written_name(slot),
        clean_removes_name(slot),
        attempt_name(slot),
        binding_name(slot),
    ];
    for name in names.clone() {
        let path: PathBuf = home.join(name.as_str());
        remove_one_file(path.as_path())?;
        gone.files.push(name);
    }
    for name in names {
        let path: PathBuf = home.join(name.as_str());
        if std::fs::symlink_metadata(path.as_path()).is_ok() {
            return Err(RemovalStop::TheRecordsCouldNotGo {
                path,
                said: String::from("the file still answers after its removal"),
            });
        }
    }
    return Ok(gone);
}

/// One record file removed,
/// with a name already gone read as the same removal.
///
/// # Throws
/// The unlink that failed.
fn remove_one_file(path: &Path) -> Result<(), RemovalStop> {
    return match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(RemovalStop::TheRecordsCouldNotGo {
            path: path.to_path_buf(),
            said: error.to_string(),
        }),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_records_end_tests.rs"]
mod tests;
