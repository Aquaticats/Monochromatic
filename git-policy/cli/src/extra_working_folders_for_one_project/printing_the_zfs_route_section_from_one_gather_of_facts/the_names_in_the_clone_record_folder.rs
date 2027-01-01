//! Which direct children of the checkout's worktree folder have clone records?
//!
//! An adopted folder alone says nothing about who made a worktree.
//! Only a binding sends a slot to the per-clone checks.
//! Keep the other files visible so an orphan does not look like a clean absence.
//! Enumerate the account's own records without opening symlinks or creating the folder.

use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_name_refusal;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    CAPTURE_STAGING_SUFFIX,
    CAPTURE_SUFFIX,
    CLONE_WRITTEN_SUFFIX,
    COMPARE_CLONE_SUFFIX,
    KEPT_PATH_SUFFIX,
    LEFT_OUT_CHANGES_SUFFIX,
    LEFT_OVER_FOLDER,
    MARKER_SUFFIX,
    RESTORE_CHANGES_SUFFIX,
    SETTLE_SUFFIX,
    UNANSWERED_PROOF_SUFFIX,
};
/// The folder a forced removal keeps its receipts and lines in.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::FORCED_ACTS_FOLDER;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::{
    ATTEMPT_SUFFIX,
    CLEAN_REMOVES_SUFFIX,
    GIVE_WAY_SUFFIX,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::FILL_TREE_SUFFIX;
/// Import the folder of the clones an add gave up.
/// What:
///     `GIVEN_UP_FOLDER` is the name of the folder of the record folder
///     that holds one folder for each of them.
/// Why:
///     It is a folder of records and no record of a slot,
///     so this reading passes over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GIVEN_UP_FOLDER } from './given_up_clone_records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::GIVEN_UP_FOLDER;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    is_leave_out_list_temp_name,
    list_file_owner,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    CLAIM_PREFIX_SEPARATOR,
    CLAIM_WORD,
    RETIRED_MOUNT_SUFFIX,
    SWEPT_CUT_OFF_ADD_SUFFIX,
    RecordKind,
    claim_generation_of,
    claim_prefix,
    home_folder,
    is_known_staging_name,
    record_name_of,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names,
    open_folder,
};
use crate::converting_the_main_checkout::single_owner_claim::live_owner_at_generation;
use crate::converting_the_main_checkout::single_owner_claim_purpose_note::PURPOSE_NOTE_SUFFIX;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// An incomplete listing cannot rule out a binding for an ordinary registration.
#[derive(Default)]
pub(super) struct SlotNames {
    /// The per-clone checks run in slot order,
    /// once per name.
    pub(super) bindings: BTreeSet<String>,
    /// A leftover record can be evidence of interrupted work.
    pub(super) other_records: BTreeSet<String>,
    /// Slots whose finished removal left its `.retired` receipt.
    pub(super) retired: BTreeSet<String>,
    /// Slots whose cut-off add sweep left its `.swept` mark.
    pub(super) swept_cut_off_adds: BTreeSet<String>,
    /// Slots an add left its capture for.
    pub(super) captured: BTreeSet<String>,
    /// Slots a live process claims now.
    pub(super) claimed: BTreeSet<String>,
    /// The notes that need nobody,
    /// each with the words a short report counts it under.
    pub(super) need_nobody: BTreeMap<String, &'static str>,
    /// Include each failure beside the successful reads.
    pub(super) notes: Vec<String>,
    /// Do not turn an unknown into a claim of absence.
    pub(super) incomplete: bool,
    /// Claim files can include several generations of one slot.
    claims: usize,
    /// Inventory and add records count even when the corresponding binding is missing.
    records: usize,
    /// Only the newest generation can still own a slot.
    newest: BTreeMap<String, u64>,
}

impl SlotNames {
    /// A note that needs nobody:
    /// the long report prints it and the short one counts it under `counted_as`.
    pub(super) fn note_that_needs_nobody(
        &mut self,
        note: String,
        counted_as: &'static str,
    ) {
        // What:     `clone` copies the text so the map and the list each own one.
        // Why:      the short report finds the note in the map by its text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.needNobody.set(note, countedAs); this.notes.push(note);
        // ```
        self.need_nobody.insert(note.clone(), counted_as);
        self.notes.push(note);
    }

    /// Include the exact path without letting file names supply an extra line.
    pub(super) fn unknown(
        &mut self,
        why: String,
    ) {
        self.incomplete = true;
        self.notes.push(format!("clone records: unknown: {why}"));
    }
}

/// Distinguish a missing directory from a link,
/// a file or an unreadable directory.
/// Reuse the open descriptor for the listing so a replacement cannot redirect that read.
pub(super) fn entries(
    checkout: &Path,
    path: &Path,
) -> Result<Vec<OsString>, String> {
    let suffix = match path.strip_prefix(checkout) {
        Ok(suffix) => suffix,
        Err(error) => {
            return Err(format!(
                "cannot list {path:?} outside the checkout {checkout:?} ({error})"
            ));
        }
    };
    let mut here = PathBuf::from(checkout);
    for part in suffix {
        here.push(part);
        match open_folder(&here) {
            Ok(folder) => {
                if here == path {
                    let mut names = match entry_names(&folder) {
                        Ok(names) => names,
                        Err(error) => return Err(format!("could not list {path:?} ({error})")),
                    };
                    names.sort_unstable();
                    return Ok(names);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(format!(
                    "could not open {here:?} to list {path:?} ({error})"
                ));
            }
        }
    }
    return Err(format!("no folder under {checkout:?} names {path:?}"));
}

/// Split at the final generation only.
/// A slot may itself contain the claim separator.
fn claimed_slot(name: &str) -> Option<(&str, u64)> {
    let (prefix, _) = name.rsplit_once(CLAIM_PREFIX_SEPARATOR)?;
    let slot = prefix
        .strip_suffix(CLAIM_WORD)?
        .strip_suffix(CLAIM_PREFIX_SEPARATOR)?;
    let generation = claim_generation_of(name, slot)?;
    return Some((slot, generation));
}

/// These names describe one add.
/// Only that slot needs investigation if its binding is missing.
fn add_record_slot(name: &str) -> Option<&str> {
    for suffix in [
        CAPTURE_SUFFIX,
        CAPTURE_STAGING_SUFFIX,
        MARKER_SUFFIX,
        SETTLE_SUFFIX,
        FILL_TREE_SUFFIX,
        KEPT_PATH_SUFFIX,
        UNANSWERED_PROOF_SUFFIX,
        LEFT_OUT_CHANGES_SUFFIX,
        RESTORE_CHANGES_SUFFIX,
        CLONE_WRITTEN_SUFFIX,
        COMPARE_CLONE_SUFFIX,
        CLEAN_REMOVES_SUFFIX,
        ATTEMPT_SUFFIX,
        GIVE_WAY_SUFFIX,
    ] {
        if let Some(slot) = name.strip_suffix(suffix) {
            return Some(slot);
        }
    }
    // What:     `strip_suffix` answers the rest of the name, or nothing when it ends otherwise.
    // Why:      the proof marker while it is written is spelled by two suffixes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stripSuffix(stripSuffix(name, '.pending'), MARKER_SUFFIX);
    // ```
    // `?` leaves at once with nothing when the name does not end so.
    return name.strip_suffix(".pending")?.strip_suffix(MARKER_SUFFIX);
}

/// Preserve unrecognized entries without ever treating their text as a path to read.
fn read_name(
    slots: &mut SlotNames,
    home: &Path,
    name: &str,
) {
    // The two folders the wrapper itself keeps beside its records hold no slot's record.
    if is_known_staging_name(name)
        || is_leave_out_list_temp_name(name)
        || name == FORCED_ACTS_FOLDER
        || name == LEFT_OVER_FOLDER
        || name == GIVEN_UP_FOLDER
    {
        return;
    }
    if let Some((slot, generation)) = claimed_slot(name) {
        if let Some(why) = slot_name_refusal(slot) {
            slots.unknown(format!("refused claim {name:?} in {home:?} ({why})"));
            return;
        }
        slots.claims += 1;
        let newest = slots.newest.entry(String::from(slot)).or_default();
        *newest = (*newest).max(generation);
        return;
    }
    // What: the note beside a claim names what the claim is for;
    //       it belongs to the claim generation whose name stands before its suffix.
    // Why:  a sweep must know the note's name and report no unknown entry for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claimName = name.endsWith('.purpose') ? name.slice(0, -'.purpose'.length) : undefined;
    // if (claimName && claimedSlot(claimName)) return;
    // ```
    if let Some(claim_name) = name.strip_suffix(PURPOSE_NOTE_SUFFIX)
        && let Some((slot, _generation)) = claimed_slot(claim_name)
    {
        if let Some(why) = slot_name_refusal(slot) {
            slots.unknown(format!("refused claim note {name:?} in {home:?} ({why})"));
            return;
        }
        return;
    }
    // A completed mount receipt needs no registration. Keep rejecting malformed names.
    if let Some(slot) = name.strip_suffix(RETIRED_MOUNT_SUFFIX)
        && slot_name_refusal(slot).is_none()
    {
        slots.retired.insert(String::from(slot));
        return;
    }
    // A swept cut-off add's mark needs no registration either, and tells doctor why its folder is gone.
    if let Some(slot) = name.strip_suffix(SWEPT_CUT_OFF_ADD_SUFFIX)
        && slot_name_refusal(slot).is_none()
    {
        slots.swept_cut_off_adds.insert(String::from(slot));
        return;
    }
    let (slot, is_binding) = if let Some(record) = record_name_of(name) {
        (record.slot, matches!(record.kind, RecordKind::Binding))
    } else if let Some(owner) = add_record_slot(name) {
        (String::from(owner), false)
    } else if let Some((owner, _snapshot)) = list_file_owner(name) {
        (owner, false)
    } else {
        slots.unknown(format!(
            "unrecognized entry {name:?} in {home:?}. This release writes no such name. Read it, and remove it only when nothing of yours, and no newer release, needs it."
        ));
        return;
    };
    if let Some(why) = slot_name_refusal(&slot) {
        slots.unknown(format!("refused entry {name:?} in {home:?} ({why})"));
        return;
    }
    slots.records += 1;
    if name.ends_with(CAPTURE_SUFFIX) || name.ends_with(CAPTURE_STAGING_SUFFIX) {
        slots.captured.insert(slot.clone());
    }
    if is_binding {
        slots.bindings.insert(slot);
    } else {
        slots.other_records.insert(slot);
    }
}

/// Reuse the claim owner's identity check without listing the whole folder once per claim.
/// Released files count as claims but never identify a process.
fn report_owners(
    slots: &mut SlotNames,
    home: &Path,
) {
    if slots.claims != 0 || slots.records != 0 {
        slots.note_that_needs_nobody(
            format!(
                "clone records in {home:?}: claims={}, records={}",
                slots.claims, slots.records
            ),
            "tallies of the clone record folder",
        );
    }
    for (slot, generation) in std::mem::take(&mut slots.newest) {
        let prefix = claim_prefix(&slot);
        match live_owner_at_generation(home, &prefix, generation) {
            Ok(Some(owner)) => {
                slots.note_that_needs_nobody(
                    format!("slot `{slot}` is claimed by process {}", owner.pid),
                    "slots a running process claims",
                );
                slots.claimed.insert(slot.clone());
                slots.other_records.insert(slot);
            }
            Ok(None) => {}
            Err(error) => slots.unknown(format!(
                "cannot identify the owner of slot `{slot}` in {home:?} ({error})"
            )),
        }
    }
}

/// One list per checkout,
/// with no pool open for an empty list.
pub(super) fn names_in(
    checkout: &Path,
    common: &Path,
) -> SlotNames {
    let mut slots = SlotNames::default();
    let home = home_folder(common);
    match entries(checkout, &home) {
        Ok(names) => {
            for name in names {
                match name.to_str() {
                    Some(text) => read_name(&mut slots, &home, text),
                    None => slots.unknown(format!("non-UTF-8 entry {name:?} in {home:?}")),
                }
            }
            report_owners(&mut slots, &home);
        }
        Err(why) => slots.unknown(why),
    }
    return slots;
}

#[cfg(test)]
#[path = "the_names_in_the_clone_record_folder_tests.rs"]
mod tests;
