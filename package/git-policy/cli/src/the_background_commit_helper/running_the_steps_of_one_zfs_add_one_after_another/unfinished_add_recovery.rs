//! What:
//!  What a wrapper command does when it meets an unfinished ZFS add at a slot whose clone already stands:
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
//!  No new lock is taken and no holder is waited for:
//!  one claim already guards one slot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = recoverUnfinishedAdds({ realGit, overlay, start, addDestination });
//! ```

use super::add_proof_kept_path::remove_kept_path;
use super::add_proof_retry::remove_settle_marker;
use super::add_route_claim::take_the_claim;
use super::refusing_a_command_in_the_folder_of_an_unfinished_add::{
    Scan,
    is_the_adds_own,
    scan_and_judge_the_folder,
};
/// Import what a command elsewhere does and what the service settled.
/// What:
///  `what_a_command_elsewhere_says` reads records and asks the service,
///  and `what_the_service_settled` answers the lines of the adds it settled.
/// Why:
///  A command that is not about an unfinished worktree does not settle it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whatACommandElsewhereSays, whatTheServiceSettled } from './unfinished_add_notices';
/// ```
use super::unfinished_add_notices::{
    what_a_command_elsewhere_says,
    what_the_service_settled,
};
/// Import the question whether a removal asked this try to let go.
/// What:
///  `give_way_if_asked` answers a refusal when it did.
/// Why:
///  A try that took the claim after a removal asked gives it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { giveWayIfAsked } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::give_way_if_asked;
use super::unfinished_add_finish::{
    fill_is_ready_to_exchange,
    finish_the_unfinished_add,
};
use super::unfinished_add_recovery_slots::{
    Meeting,
    a_typed_add_or_removal_names_this_slot,
    canonical_or_itself,
    names_the_same_slot,
    selected_registration,
    slot_inside,
    the_slot_path,
    the_slot_stood_in,
};
use super::unfinished_add_rollback::roll_back_the_unfinished_add;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::set_aside_clone_report::the_lines_of_kept_set_aside_clones;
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
    /// The fill was prepared,
    /// or the exchange had run,
    /// and the worktree is whole.
    FinishedTheExchange,
    /// The clone and snapshot were destroyed,
    /// and the registration and records removed.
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
///  What one recovery pass left for its command to print,
///  and whether a typed removal already removed its slot.
/// Why:
///  A typed removal whose add rolled back has nothing left for Git to remove,
///  so the command ends successfully with that line instead of starting Git on a gone path.
///
#[derive(Debug)]
pub(crate) struct RecoveryReport {
    /// The lines the command prints before anything else.
    pub(crate) lines: Vec<String>,
    /// Whether a typed removal's slot was removed by the settle that ran for it.
    pub(crate) typed_removal_removed_the_slot: bool,
}

/// Settle one meeting under its slot's claim.
pub(super) fn settle_one(
    meeting: &Meeting<'_>,
    inside_slot: Option<&Path>,
    add_destination: Option<&Path>,
    removal_destination: Option<&Path>,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
) -> Result<Option<String>, String> {
    return Ok(settle_one_end(
        meeting,
        inside_slot,
        add_destination,
        removal_destination,
        real_git,
        overlay,
    )?
    .map(|end| return end.line(meeting.slot)));
}

/// Settle one meeting under its slot's claim and answer which ending it made.
fn settle_one_end(
    meeting: &Meeting<'_>,
    inside_slot: Option<&Path>,
    add_destination: Option<&Path>,
    removal_destination: Option<&Path>,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
) -> Result<Option<RecoveryEnd>, String> {
    let slot_path: PathBuf = match meeting.record.slot_path() {
        Some(path) => path,
        None => {
            return Err(String::from(
                "the record names no slot path, so nothing settles it",
            ));
        }
    };
    // The add continues its recorded request through the route's own resume, and the removal route clears the slot
    //  and prints what it removed.
    if a_typed_add_or_removal_names_this_slot(
        meeting.record,
        [add_destination, removal_destination],
    ) {
        return Ok(None);
    }
    let inside_this_slot: bool = match inside_slot {
        Some(path) => names_the_same_slot(path, slot_path.as_path()),
        None => false,
    };
    let home_path: PathBuf = home_folder(meeting.common_dir);
    let mut claim = match take_the_claim(home_path.as_path(), meeting.slot) {
        Ok(claim) => claim,
        Err(refusal) => {
            if inside_this_slot {
                return Err(format!(
                    "the slot `{}` is held by another running add ({}) and its folder may hold the clone's copied Git administration, so this command did not run there",
                    meeting.slot, refusal.message
                ));
            }
            return Ok(None);
        }
    };
    let record: BindingRecord = match read_binding(home_path.as_path(), meeting.slot) {
        Ok(record) => record,
        Err(RecordRefusalAtTheFile::Missing) => {
            let _released: Result<(), _> = claim.release();
            return Ok(None);
        }
        Err(refusal) => {
            let _released: Result<(), _> = claim.release();
            if inside_this_slot {
                return Err(format!(
                    "the record of the slot `{}` cannot be read ({}) and its folder may hold the clone's copied Git administration, so this command did not run there",
                    meeting.slot,
                    refusal.message(&home_path.join(binding_name(meeting.slot)))
                ));
            }
            return Ok(None);
        }
    };
    if !matches!(
        record.phase,
        Phase::Snapshotted | Phase::Cloned | Phase::Mounted
    ) {
        let _released: Result<(), _> = claim.release();
        return Ok(None);
    }
    // A removal that asked while this try took the claim gets it at once.
    if let Err(word) = give_way_if_asked() {
        let _released: Result<(), _> = claim.release();
        return Err(word);
    }
    let settled: Result<RecoveryEnd, String> = if fill_is_ready_to_exchange(&record) {
        match finish_the_unfinished_add(
            meeting.common_dir,
            home_path.as_path(),
            meeting.slot,
            &record,
            real_git,
            overlay,
        ) {
            Ok(()) => Ok(RecoveryEnd::FinishedTheExchange),
            Err(reason) => Err(reason),
        }
    } else {
        match roll_back_the_unfinished_add(
            meeting.common_dir,
            home_path.as_path(),
            &record,
            &mut claim,
        ) {
            Ok(()) => Ok(RecoveryEnd::RolledBack),
            Err(reason) => Err(reason),
        }
    };
    let end: RecoveryEnd = match settled {
        Ok(end) => end,
        Err(reason) => {
            let _released: Result<(), _> = claim.release();
            return Err(format!(
                "the unfinished ZFS add at `{}` cannot be settled ({reason})",
                meeting.slot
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
    remove_kept_path(home_path.as_path(), meeting.slot);
    let _marker: Result<(), String> = remove_settle_marker(home_path.as_path(), meeting.slot);
    return Ok(Some(end));
}

/// What:
///  Meet every unfinished ZFS add of the repository before a wrapper command's own Git,
///  and answer the lines the command prints:
///  a command inside the worktree settles its add,
///  a command elsewhere asks the commit service,
///  and only a `git worktree` command elsewhere prints anything about it
///  (`a_worktree_command`).
/// Why:
///  The command path calls this before its own Git starts,
///  and a command started inside a slot that holds a copied administration
///  is moved to that slot's real repository before the scan.
///  Scripts make many calls,
///  so a command that is not about worktrees says nothing about another worktree's add.
///
/// # Errors
/// The command itself needs a worktree whose state cannot be proved safe.
/// An add of a different worktree is not tried here and ends no command.
pub(crate) fn recover_unfinished_adds_before_a_command(
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    command_start: Option<&Path>,
    explicit_targets: &[PathBuf],
    direct_add_destination: Option<&Path>,
    direct_removal_destination: Option<&Path>,
    a_worktree_command: bool,
    a_worktree_list: bool,
) -> Result<RecoveryReport, String> {
    let Some(start) = command_start else {
        return Ok(RecoveryReport {
            lines: Vec::new(),
            typed_removal_removed_the_slot: false,
        });
    };
    let mut lines: Vec<String> = Vec::new();
    let mut typed_removal_removed_the_slot: bool = false;
    let mut targeted = Vec::new();
    let mut registrations = Vec::new();
    let mut common_dirs = Vec::new();
    for path in std::iter::once(start).chain(explicit_targets.iter().map(PathBuf::as_path)) {
        let resolved = canonical_or_itself(path);
        if let Some(inside) = slot_inside(&resolved) {
            let common = canonical_or_itself(&inside.0.join(".git"));
            if !common_dirs.contains(&common) {
                common_dirs.push(common);
            }
            if !targeted.contains(&inside) {
                targeted.push(inside);
            }
        } else if let Some((common, registration)) = selected_registration(&resolved) {
            let directory = common.to_path_buf();
            if !common_dirs.contains(&directory) {
                common_dirs.push(directory);
            }
            registrations.push(registration.to_path_buf());
        } else if path == start {
            let roots = roots_for(start, None);
            if let Some(common) = roots.last() {
                common_dirs.push(canonical_or_itself(common));
            }
        }
    }
    // Slots whose running add typed this command: the add holds their claim, so nothing here settles them.
    let mut own: Vec<PathBuf> = Vec::new();
    for directory in &common_dirs {
        lines.extend(what_the_service_settled(
            directory.as_path(),
            a_worktree_command,
            targeted.as_slice(),
        ));
        // A set-aside copy the service keeps is named as an add that stays is: to a `git worktree` command, and to a
        //  command that stands in its slot or names it. `|slot|` begins an arrow function over one slot's name.
        lines.extend(the_lines_of_kept_set_aside_clones(
            directory.as_path(),
            &|slot| {
                return a_worktree_command
                    || the_slot_stood_in(targeted.as_slice(), directory.as_path(), slot).is_some();
            },
        ));
        let routed = [direct_add_destination, direct_removal_destination];
        let meetings = match scan_and_judge_the_folder(
            directory,
            &targeted,
            routed,
            &mut own,
            a_worktree_list,
        ) {
            Scan::Meets(records) => records,
            Scan::Refused(line) => return Err(line),
            Scan::Unreadable(reason) => {
                lines.push(format!(
                    "monochromatic-git-policy-cli: unfinished worktree recovery could not inspect {} ({reason}). Its unfinished worktrees were left alone.\n",
                    directory.display()
                ));
                continue;
            }
        };
        for (common, slot, record) in &meetings {
            // The running add typed this command, and holds the claim the settling would ask for.
            if is_the_adds_own(&own, slot) {
                continue;
            }
            if let Some(registration) = record.registration_path()
                && registrations.contains(&canonical_or_itself(&registration))
            {
                return Err(format!(
                    "the command selected {} for unfinished worktree `{slot}`. Its registration can be removed during recovery. Finish or remove that worktree from the main checkout before using the registration",
                    registration.display()
                ));
            }
            let meeting = Meeting {
                common_dir: common.as_path(),
                slot: slot.as_str(),
                record,
            };
            let inside_slot: Option<&Path> =
                the_slot_stood_in(targeted.as_slice(), common.as_path(), slot);
            // What: a typed removal of a `snapshotted` add with no clone GUID settles that add before Git runs.
            // Why:  the removal route leaves a pending add before the clone to Git,
            //  while Git refuses the add's locked registration with one force and leaves its snapshot and record.
            let settled_before_a_typed_removal: bool =
                direct_removal_destination.is_some_and(|destination| {
                    return match record.slot_path() {
                        Some(slot_path) => names_the_same_slot(destination, slot_path.as_path()),
                        None => false,
                    } && record.phase == Phase::Snapshotted
                        && record.clone_guid.is_none();
                });
            let typed_add: bool =
                a_typed_add_or_removal_names_this_slot(record, [direct_add_destination, None]);
            let typed_removal_elsewhere: bool =
                a_typed_add_or_removal_names_this_slot(record, [None, direct_removal_destination])
                    && !settled_before_a_typed_removal;
            if typed_add || typed_removal_elsewhere {
                continue;
            }
            // A worktree listing inside the slot is read-only, and no refusal or settle stops it.
            if a_worktree_list && inside_slot.is_some() {
                continue;
            }
            if settled_before_a_typed_removal {
                match settle_one_end(&meeting, inside_slot, None, None, real_git, overlay) {
                    Ok(Some(RecoveryEnd::RolledBack)) => {
                        lines.push(format!(
                            "monochromatic-git-policy-cli: removed the unfinished ZFS add at `{}` by rolling it back: its clone, origin snapshot, registration and records are gone and no worktree stands there\n",
                            meeting.slot
                        ));
                        typed_removal_removed_the_slot = true;
                    }
                    Ok(Some(end)) => lines.push(end.line(meeting.slot)),
                    Ok(None) => {}
                    Err(reason) => lines.push(format!("monochromatic-git-policy-cli: {reason}\n")),
                }
                continue;
            }
            // Only a command inside the worktree settles it itself. For every other command the add costs a record
            //  read: the commit service makes the try.
            if inside_slot.is_none() {
                // Every command asks the service; only a `git worktree` command is told of the add.
                let said: Option<String> =
                    what_a_command_elsewhere_says(&meeting, real_git, overlay);
                if a_worktree_command {
                    lines.extend(said);
                }
                continue;
            }
            match settle_one(&meeting, inside_slot, None, None, real_git, overlay) {
                Ok(Some(line)) => lines.push(line),
                Ok(None) => {}
                Err(reason) => return Err(reason),
            }
        }
    }
    for slot_path in targeted.iter().map(the_slot_path) {
        if own.contains(&slot_path.to_path_buf()) {
            continue;
        }
        // The add, a removal, and a worktree listing are never stopped by the copied-administration check.
        if a_worktree_list
            || [direct_add_destination, direct_removal_destination]
                .into_iter()
                .flatten()
                .any(|destination| return names_the_same_slot(destination, slot_path))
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
    return Ok(RecoveryReport {
        lines,
        typed_removal_removed_the_slot,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unfinished_add_recovery_tests.rs"]
mod tests;
