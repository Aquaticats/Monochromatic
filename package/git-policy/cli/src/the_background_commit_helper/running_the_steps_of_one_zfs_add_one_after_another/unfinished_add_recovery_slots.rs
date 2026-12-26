//! What:
//!  Finding the slots whose unfinished records a wrapper command meets,
//!  whether the command starts inside one of their folders,
//!  and naming one slot by two spellings.
//! Why:
//!  The recovery scan needs each slot and record before it takes a claim,
//!  and a command started inside a copied slot resolves to its real repository
//!  rather than to the copied administration.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const meetings = meetingsFor(commonDirs);
//! const inside = slotInside(start);
//! const same = namesTheSameSlot(a, b);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    read_binding,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One repository's unfinished add that a command meets.
/// Why:
///  The scan names the common directory and the record together,
///  so the finishing or rolling back step reads the record that matched the slot.
pub(super) struct Meeting<'a> {
    pub(super) common_dir: &'a Path,
    pub(super) slot: &'a str,
    pub(super) record: &'a BindingRecord,
}

/// One common directory as the filesystem names it,
/// or the path unchanged when it cannot be resolved.
pub(super) fn canonical_or_itself(path: &Path) -> PathBuf {
    return match std::fs::canonicalize(path) {
        Ok(found) => found,
        Err(_missing) => path.to_path_buf(),
    };
}

/// The slot path inside one found pair of repository root and slot.
pub(super) fn the_slot_path(inside: &(PathBuf, PathBuf)) -> &Path {
    return inside.1.as_path();
}

/// What:
///  The slot path an ancestor of a command's start names,
///  when the command stands inside a managed slot's folder.
/// Why:
///  A command started inside the copied administration would otherwise be read by
///  the discovery as a main worktree whose common directory is the copy,
///  and its real repository's records would never be seen.
pub(super) fn slot_inside(start: &Path) -> Option<(PathBuf, PathBuf)> {
    for ancestor in start.ancestors() {
        let Some(worktrees) = ancestor.parent() else {
            continue;
        };
        if worktrees.file_name() != Some(std::ffi::OsStr::new("worktrees")) {
            continue;
        }
        let Some(dot_claude) = worktrees.parent() else {
            continue;
        };
        if dot_claude.file_name() != Some(std::ffi::OsStr::new(".claude")) {
            continue;
        }
        let Some(root) = dot_claude.parent() else {
            continue;
        };
        let common_dir: PathBuf = root.join(".git");
        if common_dir.is_dir() {
            return Some((root.to_path_buf(), ancestor.to_path_buf()));
        }
    }
    return None;
}

/// The slot names a record home holds,
/// in a stable order.
fn slots_in(home: &Path) -> Result<Vec<String>, String> {
    let listing: std::fs::ReadDir = match std::fs::read_dir(home) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "the wrapper's record folder {} cannot be listed ({error})",
                home.display()
            ));
        }
    };
    let mut slots: Vec<String> = Vec::new();
    for listed in listing {
        let entry: std::fs::DirEntry = match listed {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "the wrapper's record folder {} cannot be listed ({error})",
                    home.display()
                ));
            }
        };
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        let Some(slot) = name.strip_suffix(
            crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::BINDING_SUFFIX,
        ) else {
            continue;
        };
        if slot.is_empty() || binding_name(slot) != name {
            continue;
        }
        slots.push(String::from(slot));
    }
    slots.sort();
    return Ok(slots);
}

/// Whether one command's add names this record's slot.
pub(super) fn names_the_same_slot(
    destination: &Path,
    slot_path: &Path,
) -> bool {
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lexical_path_resolution::the_lexical_path;
    let left: PathBuf = the_lexical_path(destination);
    let right: PathBuf = the_lexical_path(slot_path);
    if left == right {
        return true;
    }
    let left_canonical: Option<PathBuf> = std::fs::canonicalize(left.as_path()).ok();
    let right_canonical: Option<PathBuf> = std::fs::canonicalize(right.as_path()).ok();
    return left_canonical.is_some() && left_canonical == right_canonical;
}

/// What:
///  Whether a typed add or removal names this record's slot,
///  so its own route settles the add and prints what it did,
///  and no folder refusal or other route answers for it.
/// Why:
///  The folder refusal and the settling both ask one question,
///  so one function decides it for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aTypedAddOrRemovalNamesThisSlot(record, destinations): boolean;
/// ```
pub(super) fn a_typed_add_or_removal_names_this_slot(
    record: &BindingRecord,
    destinations: [Option<&Path>; 2],
) -> bool {
    let Some(slot_path) = record.slot_path() else {
        return false;
    };
    for destination in destinations.into_iter().flatten() {
        if names_the_same_slot(destination, slot_path.as_path()) {
            return true;
        }
    }
    return false;
}

/// What:
///  The folder of the slot named `slot` of the repository at `common`,
///  when the command stands in it or names it.
///  `stood_in` holds a checkout and a slot's folder for each such place.
/// Why:
///  A command inside a worktree hears of that worktree's add,
///  and a command inside another worktree does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSlotStoodIn(stoodIn: [string, string][], common: string, slot: string): string | undefined;
/// ```
pub(super) fn the_slot_stood_in<'a>(
    stood_in: &'a [(PathBuf, PathBuf)],
    common: &Path,
    slot: &str,
) -> Option<&'a Path> {
    // What: `for (a, b) in list` walks borrowed pairs.
    // Why:  The first place that is this slot of this repository answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [checkout, selected] of stoodIn) if (basename(selected) === slot && checkout === dirname(common)) return selected;
    // ```
    for (checkout, selected) in stood_in {
        // `Some(..)` wraps a value that is there, so it compares with what `file_name` and `parent` answer.
        if selected.file_name() == Some(std::ffi::OsStr::new(slot))
            && Some(checkout.as_path()) == common.parent()
        {
            return Some(selected.as_path());
        }
    }
    return None;
}

/// What:
///  Every record this command must settle,
///  one repository's home at a time.
/// Why:
///  One scan serves every repository the command's start names,
///  and a command inside a slot is moved to the real repository the slot belongs to.
///  `targeted` lends the slot folders the command stands in,
///  each with its checkout,
///  and `stood_in` is a list this function adds their records to,
///  whatever their phase,
///  so no caller reads a record twice.
///  A record whose binding cannot be read is left for `doctor`,
///  because nothing here can prove which object a damaged record names.
pub(super) fn meetings_for(
    common_dirs: &[PathBuf],
    targeted: &[(PathBuf, PathBuf)],
    stood_in: &mut Vec<(PathBuf, String, BindingRecord)>,
) -> Result<Vec<(PathBuf, String, BindingRecord)>, String> {
    let mut found: Vec<(PathBuf, String, BindingRecord)> = Vec::new();
    for common in common_dirs {
        let home_path: PathBuf = home_folder(common.as_path());
        if !home_path.is_dir() {
            continue;
        }
        for slot in slots_in(home_path.as_path())? {
            let record: BindingRecord = match read_binding(home_path.as_path(), slot.as_str()) {
                Ok(record) => record,
                Err(RecordRefusalAtTheFile::Missing) => continue,
                Err(_refusal) => continue,
            };
            // The record of a slot the command stands in is kept for the caller, whatever its phase.
            for (checkout, selected) in targeted {
                if selected.file_name() == Some(std::ffi::OsStr::new(slot.as_str()))
                    && Some(checkout.as_path()) == common.parent()
                {
                    // `.clone()` copies each value, because the list below may keep the originals too.
                    stood_in.push((selected.clone(), slot.clone(), record.clone()));
                }
            }
            if !matches!(
                record.phase,
                Phase::Snapshotted | Phase::Cloned | Phase::Mounted
            ) {
                continue;
            }
            found.push((common.clone(), slot, record));
        }
    }
    return Ok(found);
}

/// Add the lines of the kept copies this command hears of.
pub(super) fn add_the_kept_set_aside_lines(
    lines: &mut Vec<String>,
    directory: &Path,
    a_worktree_command: bool,
    targeted: &[(PathBuf, PathBuf)],
) {
    let stood_slots: Vec<String> = slot_names_this_command_hears(targeted, directory);
    lines.extend(
        crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::set_aside_clone_report::the_lines_of_kept_set_aside_clones_heard_of(
            directory,
            a_worktree_command,
            stood_slots.as_slice(),
        ),
    );
}

/// The slot names one command stood in,
/// for the kept copies it hears of.
pub(super) fn slot_names_this_command_hears(
    stood_in: &[(PathBuf, PathBuf)],
    common: &Path,
) -> Vec<String> {
    let mut slots: Vec<String> = Vec::new();
    for (checkout, selected) in stood_in {
        if Some(checkout.as_path()) != common.parent() {
            continue;
        }
        let Some(name) = selected.file_name() else {
            continue;
        };
        let Some(text) = name.to_str() else {
            continue;
        };
        slots.push(String::from(text));
    }
    return slots;
}

/// Refuse a command that names a registration recovery may remove.
pub(super) fn refuse_a_selected_registration(
    record: &BindingRecord,
    registrations: &[PathBuf],
    slot: &str,
) -> Result<(), String> {
    if let Some(registration) = record.registration_path()
        && registrations.contains(&canonical_or_itself(&registration))
    {
        return Err(format!(
            "the command selected {} for unfinished worktree `{slot}`. Its registration can be removed during recovery. Finish or remove that worktree from the main checkout before using the registration",
            registration.display()
        ));
    }
    return Ok(());
}

/// Whether a command that starts at `inside_slot` stands in the folder of `slot_path`.
pub(super) fn inside_this_slot(
    slot_path: &Path,
    inside_slot: Option<&Path>,
) -> bool {
    return match inside_slot {
        Some(path) => names_the_same_slot(path, slot_path),
        None => false,
    };
}

/// Whether one of the two command destinations names `slot_path`.
fn a_command_names_the_slot(
    slot_path: &Path,
    destinations: [Option<&Path>; 2],
) -> bool {
    for destination in destinations.into_iter().flatten() {
        if names_the_same_slot(destination, slot_path) {
            return true;
        }
    }
    return false;
}

/// Whether a typed removal settles this add before Git runs:
/// the add at the slot it names was killed after its snapshot and before its clone.
/// Why:
///  The removal route leaves such an add to Git,
///  and Git refuses its locked registration with one force and leaves its snapshot and record.
pub(super) fn a_typed_removal_settles_this_add(
    record: &BindingRecord,
    removal_destination: Option<&Path>,
) -> bool {
    let Some(slot_path) = record.slot_path() else {
        return false;
    };
    return record.phase == Phase::Snapshotted
        && record.clone_guid.is_none()
        && a_command_names_the_slot(slot_path.as_path(), [removal_destination, None]);
}

/// Refuse a command beside a slot whose copied Git administration stands and whose record could not settle it.
pub(super) fn refuse_a_copied_administration_in_the_slots(
    targeted: &[(PathBuf, PathBuf)],
    own: &[PathBuf],
    a_worktree_list: bool,
    direct_add_destination: Option<&Path>,
    direct_removal_destination: Option<&Path>,
) -> Result<(), String> {
    for slot_path in targeted.iter().map(the_slot_path) {
        if own.contains(&slot_path.to_path_buf()) {
            continue;
        }
        // The add, a removal, and a worktree listing are never stopped by the copied-administration check.
        if a_worktree_list
            || a_command_names_the_slot(
                slot_path,
                [direct_add_destination, direct_removal_destination],
            )
        {
            continue;
        }
        let git_entry: PathBuf = slot_path.join(".git");
        let unsafe_entry: bool = match std::fs::symlink_metadata(git_entry.as_path()) {
            Ok(metadata) => !metadata.is_file(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => {
                return Err(format!(
                    "the slot `{}` `.git` entry {} cannot be examined ({error}), so this command did not run there",
                    slot_path.display(),
                    git_entry.display()
                ));
            }
        };
        if unsafe_entry {
            return Err(format!(
                "the slot `{}` holds a copied Git administration at {} that this command could not settle from its record, so this command did not run there",
                slot_path.display(),
                git_entry.display()
            ));
        }
    }
    return Ok(());
}

/// A command can select the registration under the main Git directory directly.
/// That directory can disappear on rollback even though it is outside the clone.
pub(super) fn selected_registration(path: &Path) -> Option<(&Path, &Path)> {
    for candidate in path.ancestors() {
        let parent = candidate.parent()?;
        if parent.file_name() != Some(std::ffi::OsStr::new("worktrees")) {
            continue;
        }
        let common = parent.parent()?;
        if common.file_name() == Some(std::ffi::OsStr::new(".git")) {
            return Some((common, candidate));
        }
    }
    return None;
}
