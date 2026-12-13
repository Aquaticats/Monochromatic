//! Which direct children of the checkout's worktree folder have clone records?
//!
//! An adopted folder alone says nothing about who made a worktree.
//! Only a binding sends a slot to the per-clone checks.
//! Keep the other files visible so an orphan does not look like a clean absence.
//! Enumerate the account's own records without opening symlinks or creating the folder.

use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_name_refusal;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    CLAIM_PREFIX_SEPARATOR,
    CLAIM_WORD,
    RecordKind,
    claim_generation_of,
    home_folder,
    is_known_staging_name,
    record_name_of,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names,
    open_folder,
};
use std::collections::BTreeSet;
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
    /// A remaining inventory or a claim can be evidence of interrupted work.
    pub(super) other_records: BTreeSet<String>,
    /// Include each failure beside the successful reads.
    pub(super) notes: Vec<String>,
    /// Do not turn an unknown into a claim of absence.
    pub(super) incomplete: bool,
}

impl SlotNames {
    /// Include the exact path without letting file names supply an extra line.
    pub(super) fn unknown(&mut self, why: String) {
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
    let suffix = path.strip_prefix(checkout).map_err(|error| {
        return format!("cannot list {path:?} outside the checkout {checkout:?} ({error})");
    })?;
    let mut here = PathBuf::from(checkout);
    for part in suffix {
        here.push(part);
        match open_folder(&here) {
            Ok(folder) => {
                if here == path {
                    let mut names = entry_names(&folder).map_err(|error| {
                        return format!("could not list {path:?} ({error})");
                    })?;
                    names.sort_unstable();
                    return Ok(names);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(format!("could not open {here:?} to list {path:?} ({error})")),
        }
    }
    return Err(format!("no folder under {checkout:?} names {path:?}"));
}

/// Split at the final generation only.
/// A slot may itself contain the claim separator.
fn claimed_slot(name: &str) -> Option<&str> {
    let (prefix, _) = name.rsplit_once(CLAIM_PREFIX_SEPARATOR)?;
    let slot = prefix.strip_suffix(CLAIM_WORD)?.strip_suffix(CLAIM_PREFIX_SEPARATOR)?;
    claim_generation_of(name, slot)?;
    return Some(slot);
}

/// Preserve unrecognized entries without ever treating their text as a path to read.
fn read_name(slots: &mut SlotNames, home: &Path, name: &str) {
    if is_known_staging_name(name) {
        return;
    }
    let (slot, binding) = if let Some(record) = record_name_of(name) {
        (record.slot, matches!(record.kind, RecordKind::Binding))
    } else if let Some(slot) = claimed_slot(name) {
        (String::from(slot), false)
    } else {
        slots.unknown(format!("unrecognized entry {name:?} in {home:?}"));
        return;
    };
    if let Some(why) = slot_name_refusal(&slot) {
        slots.unknown(format!("refused entry {name:?} in {home:?} ({why})"));
        return;
    }
    if binding {
        slots.bindings.insert(slot);
    } else {
        slots.other_records.insert(slot);
    }
}

/// One list per checkout,
/// with no pool open for an empty list.
pub(super) fn names_in(checkout: &Path, common: &Path) -> SlotNames {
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
        }
        Err(why) => slots.unknown(why),
    }
    return slots;
}

#[cfg(test)]
#[path = "the_names_in_the_clone_record_folder_tests.rs"]
mod tests;
