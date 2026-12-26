//! What:
//!  The fallback's checkout half:
//!  releasing the managed lock,
//!  running Git's own checkout in the kept slot,
//!  and removing the records the add left.
//! Why:
//!  The fallback's next step needs the registration,
//!  so the lock goes but the registration and slot folder stay;
//!  the checkout runs only against the association this add's record and pointer prove.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = await releaseAndCheckoutWithGit(steps, record, fate);
//! removeTheAddsRecords(steps);
//! ```

use super::add_proof_objects::remove_a_record;
use super::add_proof_retry::remove_settle_marker;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_finish_git_checkout::checkout_like_git_with;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    capture_name,
    clone_written_name,
    marker_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_git::RouteGit;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::clone_destruction_proof::{
    CloneDestructionProof,
    TheLiveCloneAnswer,
    prove_the_recorded_clone_is_gone,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_installation::{
    InstallAnswer,
    write_the_lost_lock,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_release::release_the_managed_lock;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::recorded_lock_facts::read_the_recorded_facts;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    clone_inventory_name,
    home_folder,
    origin_inventory_name,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_slot_folder_contents::{
    SlotFolderRefusal,
    check_the_slot_folder,
    listed_slot_entries_text,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What became of the clone whose worktree Git's own checkout is about to fill.
///  An `enum` is one of several shapes,
///  like a TypeScript union.
/// Why:
///  The managed lock is released on the word that the clone was destroyed,
///  or that it was set aside and is this worktree's no longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheClonesFate = 'destroyed' | 'set-aside';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TheClonesFate {
    /// The clone and its origin snapshot are destroyed.
    Destroyed,
    /// The clone stands,
    /// unmounted,
    /// for the commit service.
    SetAside,
}

/// What:
///  Whether Git's own checkout already ended in the slot:
///  the registration has its index,
///  the slot folder holds files beside its `.git` pointer,
///  and the add's clone is not mounted there.
/// Why:
///  Git writes the index at the end of a checkout,
///  and a second add at such a slot must keep whatever a person did there
///  rather than run the checkout over it.
///  The index alone does not say that:
///  the add's fill publishes one while its clone is still mounted at the slot,
///  and once that clone is gone the folder holds the pointer and no file,
///  so taking the index for a finished checkout would leave a worktree whose every file reads as deleted.
///
/// # Errors
/// The slot's mount cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = exists(join(registration, 'index')) && holdsMoreThanItsPointer(slot) && !isMounted(clone, slot);
/// ```
pub(super) fn gits_own_checkout_ended(
    slot_path: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Result<bool, StepRefusal> {
    // `let Some` leaves when the record names no registration.
    let Some(registration) = record.registration_path() else {
        return Ok(false);
    };
    if !registration.join("index").is_file() {
        return Ok(false);
    }
    // A folder that cannot be opened proves no finished checkout, and the steps after this one refuse it in their own words.
    let Ok(folder) = open_folder(slot_path) else {
        return Ok(false);
    };
    // `matches!` answers whether the folder holds an entry other than the pointer.
    let holds_files: bool = matches!(
        check_the_slot_folder(&folder, slot_path, registration.as_path(), slot),
        Err(SlotFolderRefusal::ForeignEntries { .. })
    );
    if !holds_files {
        return Ok(false);
    }
    return match the_mount_at(slot_path, record.clone_dataset.as_str()) {
        Ok(mounted) => Ok(mounted.is_none()),
        Err(reason) => Err(StepRefusal::refused(reason)),
    };
}

/// What:
///  Refuse to run Git's own checkout over a slot folder that holds anything beside its `.git` pointer while it has no index.
/// Why:
///  A checkout that never ran has no index,
///  so entries beside the pointer came from a person or program,
///  and a hard reset would write over files at tracked paths.
///  Nothing is changed and the refusal names the entries and the way on.
///
/// # Errors
/// The slot folder cannot be opened or listed,
/// its `.git` is not the registration's pointer,
/// or it holds another entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseForeignEntries(slotPath, record); // throws with the names and the way forward
/// ```
pub(super) fn refuse_a_slot_holding_work_before_checkout(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<(), StepRefusal> {
    // `let Some` leaves when the record names no registration, which the later read refuses on its own.
    let Some(registration) = record.registration_path() else {
        return Ok(());
    };
    let slot: &Path = steps.route.destination.as_path();
    // What: the slot folder held open without following a link, or the answer that nothing is there.
    // Why:  the check reads names relative to the held folder and never through a link a person placed there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = openFolder(slotPath); // O_DIRECTORY | O_NOFOLLOW
    // ```
    let folder: std::fs::File = match open_folder(slot) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the slot folder {} cannot be opened without following a link ({error}), so Git's own checkout did not run over it and nothing in it was changed. Ways forward: make the slot a plain folder holding only its `.git` pointer, or move its entries out, then run the same `git worktree add` again at that slot",
                slot.display()
            )));
        }
    };
    // `match` takes the three reasons a slot holds something the add did not leave.
    return match check_the_slot_folder(
        &folder,
        slot,
        registration.as_path(),
        steps.route.slot.as_str(),
    ) {
        Ok(()) => Ok(()),
        Err(SlotFolderRefusal::Unlistable {
            reason,
        }) => Err(StepRefusal::refused(format!(
            "the slot folder {} cannot be listed ({reason}), so Git's own checkout did not run over it and nothing in it was changed. Ways forward: make the slot readable to this account, or move its entries out, then run the same `git worktree add` again at that slot",
            slot.display()
        ))),
        Err(SlotFolderRefusal::ForeignEntries {
            names,
            more,
        }) => {
            let text: String = listed_slot_entries_text(names.as_slice(), more);
            Err(StepRefusal::refused(format!(
                "the slot folder {} holds {text} beside its `.git` pointer and has no index, so this add did not run Git's own checkout over them and nothing in the folder was overwritten or removed. The add's records stay as they are. Ways forward: move those entries out of the folder, then run the same `git worktree add` again at that slot",
                slot.display()
            )))
        }
        Err(SlotFolderRefusal::Pointer {
            refusal,
        }) => Err(StepRefusal::refused(format!(
            "the slot folder {} holds a `.git` this add cannot accept: {}, so this add did not run Git's own checkout over it and nothing in the folder was changed. Ways forward: move that entry out of the folder or let Git write this slot's pointer again, then run the same `git worktree add` again at that slot",
            slot.display(),
            refusal.message()
        ))),
    };
}

/// What:
///  Release the managed lock and run Git's own checkout in the kept slot.
/// Why:
///  The fallback's next step needs the registration,
///  so the lock goes but the registration and slot folder stay;
///  the checkout runs only against the association this add's record and pointer prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = await releaseAndCheckoutWithGit(steps, record, fate);
/// ```
pub(super) fn release_and_checkout_with_git(
    steps: &Steps<'_>,
    record: &BindingRecord,
    fate: TheClonesFate,
) -> Result<Vec<String>, StepRefusal> {
    // What: nothing is left to check out where Git's own checkout already ended.
    // Why:  the managed lock was released before that checkout,
    //  and only the add's records still need removing; running the checkout again would reset a person's work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gitsOwnCheckoutEnded(slotPath, slot, record)) return [];
    // ```
    if gits_own_checkout_ended(
        steps.route.destination.as_path(),
        steps.route.slot.as_str(),
        record,
    )? {
        return Ok(Vec::new());
    }
    // `?` stops before the lock is released when the slot holds work a checkout would overwrite.
    refuse_a_slot_holding_work_before_checkout(steps, record)?;
    let mut lines: Vec<String> = Vec::new();
    let home_path: PathBuf = home_folder(steps.route.common_dir.as_path());
    let facts = match read_the_recorded_facts(
        steps.route.common_dir.as_path(),
        steps.route.slot.as_str(),
    ) {
        Ok(facts) => facts,
        Err(refusal) => {
            return Err(StepRefusal::refused(format!(
                "the lock's facts cannot be read ({})",
                refusal.words(steps.route.slot.as_str(), home_path.as_path())
            )));
        }
    };
    let Some(registration_path) = record.registration_path() else {
        return Err(StepRefusal::refused(String::from(
            "the record names no registration, so the managed lock cannot be released",
        )));
    };
    let registration: std::fs::File = match std::fs::File::open(registration_path.as_path()) {
        Ok(registration) => registration,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the registration {} cannot be opened ({error})",
                registration_path.display()
            )));
        }
    };
    match write_the_lost_lock(
        registration_path.as_path(),
        steps.route.slot.as_str(),
        &facts.nonce,
    ) {
        InstallAnswer::Wrote {
            line,
        } => lines.push(format!("monochromatic-git-policy-cli: {line}\n")),
        InstallAnswer::ALockStands => {}
        InstallAnswer::Refused {
            reason,
        } => {
            return Err(StepRefusal::refused(format!(
                "the managed lock could not be written again before its release ({reason})"
            )));
        }
    }
    // `match` takes the two variants apart: a destroyed clone is proved gone, a clone set aside still stands.
    let proof: CloneDestructionProof = match fate {
        TheClonesFate::Destroyed => match prove_the_recorded_clone_is_gone(
            steps.route.slot.as_str(),
            &facts.clone,
            &TheLiveCloneAnswer::Absent,
        ) {
            Ok(proof) => proof,
            Err(refusal) => return Err(StepRefusal::refused(refusal.words())),
        },
        TheClonesFate::SetAside => {
            let Some(guid) = facts.clone.guid else {
                return Err(StepRefusal::refused(String::from(
                    "the record names no clone GUID, so the managed lock cannot be released for the clone set aside",
                )));
            };
            CloneDestructionProof::a_clone_set_aside(
                steps.route.slot.as_str(),
                facts.clone.dataset.as_str(),
                guid,
            )
        }
    };
    let released = match release_the_managed_lock(
        &registration,
        registration_path.as_path(),
        steps.route.slot.as_str(),
        &facts,
        &proof,
    ) {
        Ok(released) => released,
        Err(refusal) => return Err(StepRefusal::refused(refusal.words())),
    };
    let _registration: &Path = released.registration.as_path();
    if let Some(recorded) = record.slot_identity {
        let live: FolderIdentity =
            match FolderIdentity::of_folder(steps.route.destination.as_path()) {
                Ok(live) => live,
                Err(error) => {
                    return Err(StepRefusal::refused(format!(
                        "the slot {} cannot be identified ({error})",
                        steps.route.destination.display()
                    )));
                }
            };
        if live != recorded {
            return Err(StepRefusal::refused(format!(
                "the slot {} is another folder than the one the registration was made in, so Git's own checkout did not run",
                steps.route.destination.display()
            )));
        }
    }
    let bound = bind_registration(
        steps.route.common_dir.as_path(),
        steps.route.destination.as_path(),
    )
    .map_err(StepRefusal::refused)?;
    let mut runner: RouteGit<'_> = RouteGit {
        real_git: steps.real_git,
        overlay: steps.overlay,
    };
    let status = checkout_like_git_with((steps.plan, &bound, &mut runner), None, steps.quiet);
    if !status.succeeded() {
        let ended: String = match status.code {
            Some(code) => code.to_string(),
            None => String::from("signal"),
        };
        return Err(StepRefusal::refused(format!(
            "Git's own checkout in {} did not succeed (status {ended})",
            steps.route.destination.display()
        )));
    }
    return Ok(lines);
}

/// Remove every record the add left,
/// the marker and capture before the settle marker and the binding last.
pub(super) fn remove_the_adds_records(steps: &Steps<'_>) -> Result<(), StepRefusal> {
    remove_a_record(
        steps.home_path,
        marker_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        capture_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        clone_written_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_settle_marker(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?;
    remove_a_record(
        steps.home_path,
        origin_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        clone_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        binding_name(steps.route.slot.as_str()).as_str(),
    )?;
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot(steps.home_path, steps.route.slot.as_str());
    return Ok(());
}
