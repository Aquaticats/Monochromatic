//! What:
//!  Removing the records of a cut-off ZFS add that left nothing behind:
//!  no clone in the pool,
//!  no snapshot in the pool,
//!  no Git registration,
//!  no mount at its slot,
//!  and no folder at its slot,
//!  or only an empty real folder which the sweep removes last with `rmdir`.
//! Why:
//!  Such a record names an add that can neither be resumed nor rolled back:
//!  every object it would speak of is gone,
//!  so it only makes `doctor` and every `git worktree` command name it for ever.
//!  The records go under the slot's own claim,
//!  so a living add and another service's pass are never touched or blocked by this sweep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = sweepCutOffAddsWithNothingLeft(commonDir, new LivePoolLook());
//! ```

use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    live_owner_at_generation,
    take_claim,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    read_attempt,
    write_attempt,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::attempt_name;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    read_binding,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    is_leave_out_list_temp_name,
    remove_lists_for_slot,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    SWEPT_CUT_OFF_ADD_SUFFIX,
    binding_name,
    claim_prefix,
    home_folder,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use super::sweeping_the_cut_off_adds_with_nothing_left_record_folder::add_record_names;
use super::sweeping_the_cut_off_adds_with_nothing_left_record_folder::an_untold_end_stands;
use super::sweeping_the_cut_off_adds_with_nothing_left_record_folder::slot_still_has_an_add_record;
use super::sweeping_the_cut_off_adds_with_nothing_left_record_folder::slots_to_look_at;

use super::sweeping_the_cut_off_adds_with_nothing_left_pool::PoolLook;

/// Why a slot's record cannot go yet,
/// naming the proof that is missing.
enum Left {
    /// Something the record names still stands.
    Still(String),
    /// A check could not be made.
    Unknown(String),
}

/// Check the five proofs and remove the records when all hold.
/// What proves each of the five:
///  - no clone:
///    the pool answers that the record's clone dataset is absent;
///    a record naming no clone dataset has none to own,
///    and the pool is still asked to answer first;
///  - no snapshot:
///    the pool answers that the record's origin snapshot is absent;
///  - no registration:
///    neither the registration the record names nor one under
///    the common directory's `worktrees` folder stands for the slot;
///  - no mount:
///    opening the slot answers nothing mounted there,
///    which fails as a missing slot before any mount is read;
///  - no folder:
///    the slot is absent,
///    or is a real folder with no entry,
///    which `rmdir` removes without following a link.
///    The folder comes last,
///    so a clone,
///    a snapshot,
///    a registration or a mount that stands keeps an empty folder too.
///    A folder holding any entry stays,
///    with the reason the sweep always gave it.
fn settle_this_slot(
    common_dir: &Path,
    home: &Path,
    slot: &str,
    pool: &dyn PoolLook,
) -> Result<Option<String>, Left> {
    let binding: Option<BindingRecord> = match read_binding(home, slot) {
        Ok(record) => Some(record),
        Err(RecordRefusalAtTheFile::Missing) => None,
        Err(refusal) => {
            return Err(Left::Unknown(format!(
                "the binding record of `{slot}` cannot be read ({})",
                refusal.message(&home.join(binding_name(slot)))
            )));
        }
    };
    if let Some(record) = binding.as_ref()
        && record.phase == Phase::Filled
    {
        return Ok(None);
    }
    let checkout: PathBuf = common_dir.parent().unwrap_or(common_dir).to_path_buf();
    let parent: PathBuf = checkout.join(".claude").join("worktrees");
    let slot_path: PathBuf = match binding.as_ref().and_then(BindingRecord::slot_path) {
        Some(path) => path,
        None => parent.join(slot),
    };
    // Proof four: the mount table shows nothing mounted at the slot.
    let clone_name: &str = match binding.as_ref() {
        Some(record) => record.clone_dataset.as_str(),
        None => "",
    };
    match crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at(
        slot_path.as_path(),
        clone_name,
    ) {
        Ok(None) => {}
        Ok(Some(_mount)) => {
            return Err(Left::Still(format!(
                "a mount still stands at {}",
                slot_path.display()
            )));
        }
        Err(error) => return Err(Left::Unknown(error)),
    }
    // Proof three: Git holds no registration for this slot.
    if let Some(record) = binding.as_ref()
        && let Some(registration) = record.registration_path()
        && std::fs::symlink_metadata(registration.as_path()).is_ok()
    {
        return Err(Left::Still(format!(
            "the Git registration {} still stands",
            registration.display()
        )));
    }
    let registered: PathBuf = common_dir.join("worktrees").join(slot);
    if std::fs::symlink_metadata(registered.as_path()).is_ok() {
        return Err(Left::Still(format!(
            "the Git registration {} still stands",
            registered.display()
        )));
    }
    // Proofs one and two: the pool says no clone and no snapshot is left.
    match binding.as_ref() {
        Some(record) => {
            match pool.object_is_absent(record.clone_dataset.as_str()) {
                Ok(true) => {}
                Ok(false) => {
                    return Err(Left::Still(format!(
                        "the clone `{}` still stands in the pool",
                        record.clone_dataset
                    )));
                }
                Err(reason) => return Err(Left::Unknown(reason)),
            }
            match pool.object_is_absent(record.origin_snapshot.as_str()) {
                Ok(true) => {}
                Ok(false) => {
                    return Err(Left::Still(format!(
                        "the origin snapshot `{}` still stands in the pool",
                        record.origin_snapshot
                    )));
                }
                Err(reason) => return Err(Left::Unknown(reason)),
            }
        }
        None => {
            if let Err(reason) = pool.pool_is_readable() {
                return Err(Left::Unknown(reason));
            }
        }
    }
    // Proof five: no folder is left at the slot, or its empty folder is removed now.
    let empty_folder_went: bool = remove_the_empty_slot_folder(slot_path.as_path())?;
    leave_the_mark_and_remove_the_records(home, slot).map_err(Left::Unknown)?;
    if empty_folder_went {
        return Ok(Some(format!(
            "removed the cut-off add record of `{slot}`: no clone, no snapshot, no registration and no mount is left, and the empty slot folder went too"
        )));
    }
    return Ok(Some(format!(
        "removed the cut-off add record of `{slot}`: no clone, no snapshot, no registration, no mount and no folder is left"
    )));
}

/// What:
///  Remove the slot folder when it is a real empty folder,
///  or answer that no folder stood.
/// Why:
///  `rmdir` is the kernel's own check that the folder has no entry and is no mount point,
///  so no look before it can be outdated.
///  A link or a folder holding anything keeps today's reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheEmptySlotFolder(slotPath: string): boolean; // true when an empty folder went
/// ```
fn remove_the_empty_slot_folder(slot_path: &Path) -> Result<bool, Left> {
    // What: the one reason a folder that stays is given, as the sweep always gave it.
    // Why:  the call that refused `rmdir` does not change that reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const still = `the slot folder ${slotPath} still stands`;
    // ```
    let still: String = format!("the slot folder {} still stands", slot_path.display());
    // What: `symlink_metadata` looks at the slot itself and never follows a link.
    // Why:  a link to an empty folder is not a real slot folder and stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = lstatSync(slotPath);
    // ```
    return match std::fs::symlink_metadata(slot_path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Ok(found) if found.file_type().is_dir() => {
            // What: `remove_dir` is the kernel's `rmdir`, which refuses a folder with an entry or a mount.
            // Why:  the refusal is the proof the folder still holds something, without an earlier look going stale.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { rmdirSync(slotPath); return true; } catch { return false; }
            // ```
            match std::fs::remove_dir(slot_path) {
                Ok(()) => Ok(true),
                Err(_refusal) => Err(Left::Still(still.clone())),
            }
        }
        Ok(_) => Err(Left::Still(still)),
        Err(error) => Err(Left::Unknown(format!(
            "the slot folder {} cannot be examined ({error})",
            slot_path.display()
        ))),
    };
}

/// What:
///  Leave the sweep's mark in place of one slot's records and then remove them,
///  keeping the claim generation files.
/// Why:
///  Doctor must still tell a swept cut-off add from a folder a person deleted by hand,
///  and writing the mark before removing anything keeps that truth if the pass is killed between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveTheMarkAndRemoveTheRecords(home: string, slot: string): Result<void, string>;
/// ```
fn leave_the_mark_and_remove_the_records(
    home: &Path,
    slot: &str,
) -> Result<(), String> {
    // What: the mark is one private file named for the slot, beside the records it replaces.
    // Why:  it survives the removal without growing the store by more than the records took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mark = join(home, `${slot}${SWEPT_CUT_OFF_ADD_SUFFIX}`);
    // ```
    let mark: PathBuf = home.join(format!("{slot}{SWEPT_CUT_OFF_ADD_SUFFIX}"));
    // What: `replace_private_file` publishes the mark whole in one rename.
    // Why:  a kill leaves either no mark with the records still standing or the whole mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // replacePrivateFile(mark, 'swept\n');
    // ```
    if let Err(error) = replace_private_file(mark.as_path(), b"swept\n") {
        return Err(format!(
            "the mark of the swept cut-off add `{slot}` cannot be written at {} ({error}), so its records stay",
            mark.display()
        ));
    }
    remove_capture(home, slot);
    // The word that the add ended stays until a command has told it.
    let untold: Option<String> = if an_untold_end_stands(home, slot) {
        Some(attempt_name(slot))
    } else {
        None
    };
    for name in add_record_names(slot) {
        if untold.as_ref() == Some(&name) {
            continue;
        }
        let path: PathBuf = home.join(name.as_str());
        let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
    }
    remove_lists_for_slot(home, slot);
    return Ok(());
}

/// Record why the sweep could not settle one slot,
/// once for the slot,
/// where `doctor` shows it;
/// the word that the add ended is never written over before somebody was told.
fn note_why(
    home: &Path,
    slot: &str,
    nonce: &str,
    why: &str,
) {
    let same: bool = match read_attempt(home, slot, None) {
        Some(attempt) => {
            attempt.state == AttemptState::Done
                || (attempt.state == AttemptState::Stays && attempt.said == why)
        }
        None => false,
    };
    if same {
        return;
    }
    let attempt: Attempt = Attempt {
        state: AttemptState::Stays,
        pid: std::process::id(),
        seen: String::new(),
        said: String::from(why),
        tries: 0,
    };
    let _written: std::io::Result<()> = write_attempt(home, slot, nonce, &attempt);
}

/// What:
///  Sweep one repository's record folder:
///  every cut-off add whose five proofs hold loses its records and yields one line saying so,
///  and every other record yields the reason it stays in its attempt record for `doctor`.
/// Why:
///  The pass needs no pass-wide claim:
///  each slot is claimed on its own,
///  so two services finish their own rounds and a living add is never touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sweepCutOffAddsWithNothingLeft(commonDir: string, pool: PoolLook): string[];
/// ```
pub(crate) fn sweep_cut_off_adds_with_nothing_left(
    common_dir: &Path,
    pool: &dyn PoolLook,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let home: PathBuf = home_folder(common_dir);
    let slots: BTreeSet<String> = match slots_to_look_at(home.as_path()) {
        Ok(slots) => slots,
        Err(reason) => {
            lines.push(reason);
            return lines;
        }
    };
    for slot in slots {
        // Leave a finished worktree and a late-phase unfinished add before anything of theirs is touched.
        // Why: a finished worktree stands and owes nothing, and there are many of them, so neither a claim nor a note
        //      is made for one; a late-phase add has its own settle, which reads the clone's tree.
        if let Ok(record) = read_binding(home.as_path(), slot.as_str())
            && matches!(
                record.phase,
                Phase::Snapshotted
                    | Phase::Cloned
                    | Phase::Mounted
                    | Phase::Settling
                    | Phase::Filled
            )
        {
            continue;
        }
        let prefix: OsString = claim_prefix(slot.as_str());
        let mut claim = match take_claim(home.as_path(), prefix.as_os_str()) {
            Ok(ClaimOutcome::Held(claim)) => claim,
            // Whoever holds the claim is a living command at work on this slot.
            // Why: its attempt record is its own, with the tries it has counted, so no note is written over it.
            Ok(ClaimOutcome::Busy(_owner)) => continue,
            Err(error) => {
                let why: String = format!(
                    "the records of `{slot}` were not looked at: the slot's claim cannot be taken ({error:?})"
                );
                note_why(home.as_path(), slot.as_str(), "", why.as_str());
                continue;
            }
        };
        // Leave a slot whose records another service removed between the listing and this claim.
        // Why: every proof holds for it too, so this pass would report a removal it never made.
        if !slot_still_has_an_add_record(home.as_path(), slot.as_str()) {
            let _released: Result<(), _> = claim.release();
            continue;
        }
        let nonce: String = match read_binding(home.as_path(), slot.as_str()) {
            Ok(record) => String::from(record.nonce.as_str()),
            Err(_unreadable) => String::new(),
        };
        let result = settle_this_slot(common_dir, home.as_path(), slot.as_str(), pool);
        let _released: Result<(), _> = claim.release();
        match result {
            Ok(Some(line)) => lines.push(format!("`{slot}`: {line}")),
            // The add finished between the first read and the claim, so the slot is a worktree now.
            Ok(None) => {}
            Err(Left::Still(why)) | Err(Left::Unknown(why)) => {
                note_why(home.as_path(), slot.as_str(), nonce.as_str(), why.as_str());
            }
        }
    }
    remove_leave_out_list_temps_when_no_writer_lives(home.as_path());
    return lines;
}

/// What:
///  The slot and claim generation a claim file name carries,
///  or nothing when the name is no claim's.
/// Why:
///  A sweep removes temporary kept-list files only when no live claim stands beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimSlotAndGeneration = (name: string) => { /* rsplitOnce('.claim.') and parse the generation */ };
/// ```
fn claim_slot_and_generation(name: &str) -> Option<(&str, u64)> {
    let (slot, number) = name.rsplit_once(".claim.")?;
    let generation: u64 = number.parse().ok()?;
    if slot.is_empty() || generation == 0 {
        return None;
    }
    return Some((slot, generation));
}

/// Remove temporary kept-list files left by killed writers,
/// when no live claim stands in the record folder.
/// Why:
///  A list write happens under its slot's claim,
/// so while any claim is live,
///  no temporary list in the folder is proven to have lost its writer;
///  an unreadable claim also keeps every temporary list.
fn remove_leave_out_list_temps_when_no_writer_lives(home: &Path) {
    let Ok(listing) = std::fs::read_dir(home) else {
        return;
    };
    let mut temps: Vec<PathBuf> = Vec::new();
    for listed in listing {
        let Ok(entry) = listed else {
            return;
        };
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        if is_leave_out_list_temp_name(name.as_str()) {
            temps.push(entry.path());
        }
        let Some((slot, generation)) = claim_slot_and_generation(name.as_str()) else {
            continue;
        };
        let prefix: OsString = claim_prefix(slot);
        match live_owner_at_generation(home, prefix.as_os_str(), generation) {
            Ok(None) => {}
            Ok(Some(_)) | Err(_) => return,
        }
    }
    for path in temps {
        let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "sweeping_the_cut_off_adds_with_nothing_left_tests.rs"]
mod tests;
