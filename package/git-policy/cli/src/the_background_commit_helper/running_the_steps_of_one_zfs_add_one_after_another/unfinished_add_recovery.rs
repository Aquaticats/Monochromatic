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
use super::unfinished_add_recovery_refusals::{
    refuse_a_copied_administration_in_the_slots,
    refuse_a_selected_registration,
};
use super::unfinished_add_recovery_slots::{
    Meeting,
    a_typed_add_or_removal_names_this_slot,
    a_typed_removal_settles_this_add,
    add_the_kept_set_aside_lines,
    canonical_or_itself,
    selected_registration,
    slot_inside,
    the_slot_stood_in,
};
use super::unfinished_add_settling_one_slot::{
    settle_one,
    settle_one_end,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::git_folder_roots::roots_for;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

use super::unfinished_add_recovery_result::{
    RecoveryEnd,
    RecoveryReport,
};

/// What:
///  Meet unfinished ZFS adds of the repository before a wrapper command's own Git,
///  and answer the lines the command prints:
///  a command inside a slot settles its add,
///  a `git worktree` command elsewhere reads every record and asks the commit service,
///  and an ordinary command elsewhere reads no other worktree's record and prints nothing.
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
    process_start: Option<&Path>,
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
            if !common_dirs.contains(&common.to_path_buf()) {
                common_dirs.push(common.to_path_buf());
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
        // What: the slots an ordinary command asks about: the one it stands in and the registration it selects.
        // Why:  An ordinary command elsewhere needs no other worktree's record, so its reads cannot grow with the
        //       repository's worktrees; a `git worktree` command keeps asking about all of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named = aWorktreeCommand ? undefined : slotsOf(targeted, registrations, directory);
        // ```
        let named_slots: Option<Vec<String>> = if a_worktree_command {
            None
        } else {
            let mut named: Vec<String> = Vec::new();
            for (checkout, selected) in &targeted {
                if Some(checkout.as_path()) == directory.parent()
                    && let Some(name) = selected.file_name().and_then(|word| word.to_str())
                    && !named.contains(&String::from(name))
                {
                    named.push(String::from(name));
                }
            }
            for registration in &registrations {
                if registration.parent() == Some(directory.join("worktrees").as_path())
                    && let Some(name) = registration.file_name().and_then(|word| word.to_str())
                    && !named.contains(&String::from(name))
                {
                    named.push(String::from(name));
                }
            }
            Some(named)
        };
        lines.extend(what_the_service_settled(
            directory.as_path(),
            a_worktree_command,
            targeted.as_slice(),
        ));
        // A set-aside copy the service keeps is named as an add that stays is: to a `git worktree` command, and to a
        //  command that stands in its slot or names it.
        add_the_kept_set_aside_lines(
            &mut lines,
            directory.as_path(),
            a_worktree_command,
            targeted.as_slice(),
        );
        let meetings = match scan_and_judge_the_folder(
            directory,
            &targeted,
            [direct_add_destination, direct_removal_destination],
            &mut own,
            a_worktree_list,
            process_start,
            named_slots.as_deref(),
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
            refuse_a_selected_registration(record, registrations.as_slice(), slot.as_str())?;
            let meeting = Meeting {
                common_dir: common.as_path(),
                slot: slot.as_str(),
                record,
            };
            // A typed removal of an add killed before its clone settles that add before Git runs: Git refuses the add's
            //  locked registration with one force and would leave its snapshot and record.
            let settled_before_a_typed_removal: bool =
                a_typed_removal_settles_this_add(record, direct_removal_destination);
            if !settled_before_a_typed_removal
                && a_typed_add_or_removal_names_this_slot(
                    record,
                    [direct_add_destination, direct_removal_destination],
                )
            {
                continue;
            }
            let inside_slot: Option<&Path> =
                the_slot_stood_in(targeted.as_slice(), common.as_path(), slot);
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
            // Only a command inside the worktree settles it itself. A `git worktree` command elsewhere asks the
            //  service, which makes the try; an ordinary command elsewhere never met another worktree's add.
            if inside_slot.is_none() {
                // A `git worktree` command asks the service; only it is told of the add.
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
    refuse_a_copied_administration_in_the_slots(
        targeted.as_slice(),
        own.as_slice(),
        a_worktree_list,
        direct_add_destination,
        direct_removal_destination,
    )?;
    return Ok(RecoveryReport {
        lines,
        typed_removal_removed_the_slot,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unfinished_add_recovery_tests.rs"]
mod tests;
