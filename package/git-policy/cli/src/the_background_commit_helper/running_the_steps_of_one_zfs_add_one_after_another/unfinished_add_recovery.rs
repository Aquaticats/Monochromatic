//! What:
//!  What a wrapper command does when it meets an unfinished ZFS add
//!  at a slot whose clone already stands:
//!  finish the exchange,
//!  or roll the add back,
//!  and say which in one line.
//! Why:
//!  An add ended between making its clone and exchanging the clone's copied Git administration
//!  can leave a mounted worktree whose `.git` is a folder:
//!  Git run there works on that copy and commits are lost when the clone goes.
//!  A later wrapper command must never hand such a folder to Git,
//!  and its next command must settle by the records the add wrote.
//!  The restore has already finished once the exchange is prepared,
//!  so that state finishes its exchange;
//!  every earlier state rolls back the clone,
//!  its origin snapshot and the add's registration and records.
//!  The slot's existing claim keeps two commands apart,
//!  and a command that meets a live claim neither waits nor runs Git against the copy.
//!  No new lock is taken and no holder is waited for: one claim already guards one slot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = recoverUnfinishedAdds({ realGit, overlay, start, addDestination });
//! ```

use super::add_fill_leave_outs::the_trash_of_a_filled_clone;
use super::add_proof_retry::remove_settle_marker;
use super::add_route_claim::take_the_claim;
use super::unfinished_add_finish::finish_the_unfinished_add;
use super::unfinished_add_rollback::roll_back_the_unfinished_add;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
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
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::git_folder_roots::roots_for;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How one unfinished add was settled,
///  which is the word its one line names.
/// Why:
///  The two endings differ in what a person may do next:
///  an exchanged worktree may be used,
///  and a rolled-back slot holds no worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecoveryEnd = 'finished-the-exchange' | 'rolled-back';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RecoveryEnd {
    /// The fill was prepared, or the exchange had run, and the worktree is whole.
    FinishedTheExchange,
    /// The clone and snapshot were destroyed and the registration and records removed.
    RolledBack,
}

impl RecoveryEnd {
    /// The one line a person reads for this ending.
    pub(super) fn line(
        self,
        slot: &str,
    ) -> String {
        return match self {
            RecoveryEnd::FinishedTheExchange => format!(
                "monochromatic-git-policy-cli: finished the exchange for the unfinished ZFS add at `{slot}`: the slot holds the registration's pointer and the worktree is whole\n"
            ),
            RecoveryEnd::RolledBack => format!(
                "monochromatic-git-policy-cli: rolled back the unfinished ZFS add at `{slot}`: its clone, origin snapshot, registration and records are gone and no worktree stands there\n"
            ),
        };
    }
}

/// What:
///  One repository's unfinished add that this command meets.
/// Why:
///  The scan names the common directory and the record together,
///  so the finishing or rolling back step reads the record that matched the slot.
struct Meeting<'a> {
    common_dir: &'a Path,
    slot: &'a str,
    record: &'a BindingRecord,
}

/// What:
///  The slot path an ancestor of a command's start names,
///  when the command stands inside a managed slot's folder.
/// Why:
///  A command started inside the copied administration would otherwise be read by
///  the discovery as a main worktree whose common directory is the copy,
///  and its real repository's records would never be seen.
fn slot_inside(start: &Path) -> Option<(PathBuf, PathBuf)> {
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

/// The slot names a record home holds, in a stable order.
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
fn names_the_same_slot(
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
///  Every record this command must settle,
///  one repository's home at a time.
/// Why:
///  One scan serves every repository the command's start names,
///  and a command inside a slot is moved to the real repository the slot belongs to.
///  A record whose binding cannot be read is left for `doctor`,
///  because nothing here can prove which object a damaged record names.
fn meetings_for(common_dirs: &[PathBuf]) -> Result<Vec<(PathBuf, String, BindingRecord)>, String> {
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
            if !matches!(
                record.phase,
                Phase::Snapshotted | Phase::Cloned | Phase::Mounted | Phase::Settling
            ) {
                continue;
            }
            found.push((common.clone(), slot, record));
        }
    }
    return Ok(found);
}

/// Whether the fill reached the point where only the exchange is left.
fn fill_is_ready_to_exchange(record: &BindingRecord) -> bool {
    let Some(slot_path) = record.slot_path() else {
        return false;
    };
    let Some(admin_path) = record.registration_path() else {
        return false;
    };
    if record.pointer.is_none() {
        return false;
    }
    let git_entry: PathBuf = slot_path.join(".git");
    if git_entry.is_file() {
        return true;
    }
    if !git_entry.is_dir() {
        return false;
    }
    let prepared: bool = match the_trash_of_a_filled_clone(slot_path.as_path()) {
        Ok(Some(manifest)) => manifest.copied_git.is_some(),
        _prepared_nothing => false,
    };
    return prepared
        || crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::published_stands(
            admin_path.as_path(),
        );
}

/// Settle one meeting under its slot's claim.
fn settle_one(
    meeting: &Meeting<'_>,
    inside_slot: Option<&Path>,
    add_destination: Option<&Path>,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
) -> Result<Option<String>, String> {
    let slot_path: PathBuf = match meeting.record.slot_path() {
        Some(path) => path,
        None => {
            return Err(String::from(
                "the record names no slot path, so nothing settles it",
            ));
        }
    };
    if let Some(destination) = add_destination
        && names_the_same_slot(destination, slot_path.as_path())
    {
        // The add itself continues its recorded request through the route's own resume.
        return Ok(None);
    }
    let home_path: PathBuf = home_folder(meeting.common_dir);
    let mut claim = match take_the_claim(home_path.as_path(), meeting.slot) {
        Ok(claim) => claim,
        Err(refusal) => {
            if inside_slot == Some(slot_path.as_path()) {
                return Err(format!(
                    "the slot `{}` is held by another running add ({}) and its folder may hold the clone's copied Git administration, so this command did not run there",
                    meeting.slot, refusal.message
                ));
            }
            return Ok(None);
        }
    };
    let settled: Result<RecoveryEnd, String> = if fill_is_ready_to_exchange(meeting.record) {
        finish_the_unfinished_add(
            meeting.common_dir,
            home_path.as_path(),
            meeting.slot,
            meeting.record,
            real_git,
            overlay,
        )
        .map(|()| return RecoveryEnd::FinishedTheExchange)
    } else {
        roll_back_the_unfinished_add(
            meeting.common_dir,
            home_path.as_path(),
            meeting.record,
            &mut claim,
        )
        .map(|()| return RecoveryEnd::RolledBack)
    };
    let end: RecoveryEnd = match settled {
        Ok(end) => end,
        Err(reason) => {
            let _released: Result<(), _> = claim.release();
            return Err(format!(
                "the unfinished ZFS add at `{}` cannot be settled ({reason}), so this command did not run{}",
                meeting.slot,
                if inside_slot == Some(slot_path.as_path()) {
                    " against its folder"
                } else {
                    ""
                }
            ));
        }
    };
    if let Err(error) = claim.release() {
        return Err(format!(
            "the unfinished ZFS add at `{}` was settled and its claim could not be released ({error:?})",
            meeting.slot
        ));
    }
    remove_capture(home_path.as_path(), meeting.slot);
    let _marker: Result<(), String> = remove_settle_marker(home_path.as_path(), meeting.slot);
    return Ok(Some(end.line(meeting.slot)));
}

/// What:
///  Settle every unfinished ZFS add a wrapper command meets,
///  and answer the one line each ending prints.
/// Why:
///  The command path calls this before its own Git starts,
///  and a command started inside a slot that holds a copied administration
///  is moved to that slot's real repository before the scan.
///
/// # Errors
/// A slot's claim could not be taken while inside its folder,
/// a record's home cannot be listed,
/// or settling the add refused.
pub fn recover_unfinished_adds_before_a_command(
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    command_start: Option<&Path>,
    direct_add_destination: Option<&Path>,
) -> Result<Vec<String>, String> {
    let Some(start) = command_start else {
        return Ok(Vec::new());
    };
    let inside: Option<(PathBuf, PathBuf)> = slot_inside(start);
    let common_dirs: Vec<PathBuf> = match &inside {
        Some((root, _slot)) => {
            let common: PathBuf = root.join(".git");
            vec![std::fs::canonicalize(common.as_path()).unwrap_or(common)]
        }
        None => {
            let roots: Vec<PathBuf> = roots_for(start, None);
            match roots.last() {
                Some(common) => vec![
                    std::fs::canonicalize(common.as_path())
                        .unwrap_or_else(|_missing| return common.clone()),
                ],
                None => Vec::new(),
            }
        }
    };
    let meetings: Vec<(PathBuf, String, BindingRecord)> = meetings_for(common_dirs.as_slice())?;
    let inside_slot: Option<&Path> = inside.as_ref().map(|(_root, slot)| return slot.as_path());
    let mut lines: Vec<String> = Vec::new();
    for (common, slot, record) in &meetings {
        let meeting: Meeting<'_> = Meeting {
            common_dir: common.as_path(),
            slot: slot.as_str(),
            record,
        };
        if let Some(line) = settle_one(
            &meeting,
            inside_slot,
            direct_add_destination,
            real_git,
            overlay,
        )? {
            lines.push(line);
        }
    }
    return Ok(lines);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unfinished_add_recovery_tests.rs"]
mod tests;
