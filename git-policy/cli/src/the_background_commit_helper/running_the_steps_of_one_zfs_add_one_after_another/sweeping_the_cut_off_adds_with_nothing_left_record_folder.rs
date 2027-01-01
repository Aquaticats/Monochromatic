//! What:
//!  The file names one add leaves in the record folder,
//!  and the slots that folder names for a sweep of cut-off adds.
//! Why:
//!  The sweep reads every add's record names to list the slots and to remove one slot's records,
//!  apart from the sweep's own proof of what the pool and Git hold.

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    capture_name,
    clone_written_name,
    kept_path_name,
    left_out_changes_name,
    marker_name,
    restore_changes_name,
    settle_name,
    unanswered_proof_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::fill_tree_name;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::{
    attempt_name,
    clean_removes_name,
    give_way_name,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    list_file_owner,
    remove_lists_for_slot,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    CLONE_INVENTORY_SUFFIX,
    ORIGIN_INVENTORY_SUFFIX,
    SWEPT_CUT_OFF_ADD_SUFFIX,
    binding_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    read_attempt,
    write_attempt,
};
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

/// The records one add at one slot leaves in the record folder.
fn add_record_names(slot: &str) -> Vec<String> {
    return vec![
        String::from(binding_name(slot)),
        capture_name(slot),
        marker_name(slot),
        settle_name(slot),
        fill_tree_name(slot),
        kept_path_name(slot),
        unanswered_proof_name(slot),
        left_out_changes_name(slot),
        restore_changes_name(slot),
        clone_written_name(slot),
        clean_removes_name(slot),
        attempt_name(slot),
        give_way_name(slot),
        format!("{slot}.capture.pending"),
        format!("{slot}.compare-clone"),
        format!("{slot}{ORIGIN_INVENTORY_SUFFIX}"),
        format!("{slot}{CLONE_INVENTORY_SUFFIX}"),
    ];
}

/// What:
///  Whether the slot's note says how its add ended and no command has told anybody yet.
/// Why:
///  That note is the only word a person gets that the worktree was not made.
///  The next `git worktree` command says it and removes it,
///  so the sweep neither counts it as a leftover,
///  nor removes it,
///  nor writes over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const untold = readAttempt(home, slot)?.state === 'done';
/// ```
fn an_untold_end_stands(
    home: &Path,
    slot: &str,
) -> bool {
    return read_attempt(home, slot, None)
        .is_some_and(|attempt| return attempt.state == AttemptState::Done);
}

/// The slot whose add record a file name is,
/// or nothing for another file such as a claim or a retirement receipt.
/// An attempt record counts as an add record too,
/// so the sweep reaches a slot an ended add left only its ask note at;
/// whoever lists the folder leaves out the note of an end nobody was told of.
fn slot_of_add_record(name: &str) -> Option<String> {
    // What: the suffixes of the files one add leaves in the record folder, as a slice.
    // Why:  a fixed array length would need editing when one suffix is added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suffixes: string[] = ['.binding', '.capture', ...];
    // ```
    let suffixes: &[&str] = &[
        ".binding",
        ".capture",
        ".capture.passed",
        ".settle",
        ".fill-tree",
        ".kept-tree",
        ".proof-unanswered",
        ".left-out-changes",
        ".restore-changes",
        ".clone-written",
        ".clean-removes",
        ".attempt",
        ".capture.pending",
        ".compare-clone",
        ORIGIN_INVENTORY_SUFFIX,
        CLONE_INVENTORY_SUFFIX,
    ];
    for suffix in suffixes {
        if let Some(slot) = name.strip_suffix(suffix)
            && !slot.is_empty()
        {
            return Some(String::from(slot));
        }
    }
    if let Some((slot, _snapshot)) = list_file_owner(name) {
        return Some(slot);
    }
    return None;
}

/// What:
///  Whether one slot still has an add record,
///  asked while the slot's claim is held.
/// Why:
///  Another service can remove a slot's records after this one listed them and before this one holds the claim;
///  the folder is listed again only when none of the plain names stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const still = addRecordNames(slot).some(exists) || slotsToLookAt(home).has(slot);
/// ```
pub(crate) fn slot_still_has_an_add_record(
    home: &Path,
    slot: &str,
) -> bool {
    let note: String = attempt_name(slot);
    let untold: bool = an_untold_end_stands(home, slot);
    let named: bool = add_record_names(slot).iter().any(|name| {
        return slot_of_add_record(name.as_str()).is_some()
            && !(untold && *name == note)
            && std::fs::symlink_metadata(home.join(name.as_str())).is_ok();
    });
    return named || slots_to_look_at(home).is_ok_and(|slots| return slots.contains(slot));
}

/// Each slot with an add record in the record folder.
pub(crate) fn slots_to_look_at(home: &Path) -> Result<BTreeSet<String>, String> {
    let listing: std::fs::ReadDir = match std::fs::read_dir(home) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(error) => {
            return Err(format!(
                "the record folder {} cannot be listed ({error})",
                home.display()
            ));
        }
    };
    let mut slots: BTreeSet<String> = BTreeSet::new();
    for listed in listing {
        let entry: std::fs::DirEntry = match listed {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "the record folder {} cannot be listed ({error})",
                    home.display()
                ));
            }
        };
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        if let Some(slot) = slot_of_add_record(name.as_str()) {
            // A note nobody was told of is no leftover; the slot's other records still list it.
            if name == attempt_name(slot.as_str()) && an_untold_end_stands(home, slot.as_str()) {
                continue;
            }
            slots.insert(slot);
        }
    }
    return Ok(slots);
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
pub(super) fn leave_the_mark_and_remove_the_records(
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
pub(super) fn note_why(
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
