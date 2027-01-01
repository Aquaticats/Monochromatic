//! What:
//!  What a `git worktree` command elsewhere does about an unfinished ZFS add:
//!  it reads a record or two and the one path a kept tree names,
//!  asks the commit service once,
//!  says one line,
//!  and goes on.
//!  It takes no claim and walks no tree.
//! Why:
//!  A try reads every file of the clone.
//!  Made by every command of the repository,
//!  it held commands of other worktrees for minutes and kept a typed removal out of the slot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = whatACommandElsewhereSays(meeting, realGit, overlay);
//! const settled = whatTheServiceSettled(commonDir);
//! ```

/// Import one unfinished add and the scan for them.
/// What:
///  `Meeting` is one add a command meets,
///  and `meetings_for` lists them.
/// Why:
///  The notice and the try are about one such add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Meeting, meetingsFor } from './unfinished_add_recovery_slots';
/// ```
use super::unfinished_add_recovery_slots::Meeting;
/// Import the request to the commit service.
/// What:
///  `ask_the_commit_service` writes one queue record and wakes the service.
/// Why:
///  The service makes the try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askTheCommitService } from './add_ask_the_commit_service';
/// ```
use super::add_ask_the_commit_service::ask_the_commit_service;
/// Import the remembered path that kept a tree.
/// What:
///  `read_kept_path` reads it and `kept_path_still_differs` asks the clone about it.
/// Why:
///  A command notices a difference a person undid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptPath, keptPathStillDiffers } from './add_proof_kept_path';
/// ```
use super::add_proof_kept_path::{
    kept_path_still_differs,
    read_kept_path,
};
/// Import the question whether the clone is mounted at its slot.
/// What:
///  `the_mount_at` reads the mount table.
/// Why:
///  An unmounted clone's folder says nothing about the kept path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theMountAt } from './add_mount';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE;
/// Import the question whether a recorded proof got no answer.
/// What:
///  `unanswered_proof_shortcut` answers while the root handler has not answered since.
/// Why:
///  A try that ended for want of an answer is made again once the handler answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unansweredProofShortcut } from './add_proof_unanswered';
/// ```
use super::add_proof_unanswered::{
    read_unanswered_proof,
    receipts_for_this_thread,
    unanswered_proof_shortcut,
};
/// Import which slot a file of the record folder belongs to.
/// What:
///  `slot_of_an_attempt` answers the slot of a record of a try.
/// Why:
///  The settled adds are found among those records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { slotOfAnAttempt } from './unfinished_add_record_names';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::{
    attempt_name,
    slot_of_an_attempt,
};
/// Import the reading of one slot's binding record.
/// What:
///  `read_binding` reads the binding record a slot's add wrote.
/// Why:
///  A command checks that the add it read is still there after it writes its attempt note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBinding } from './record-publication';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
/// Import the record of a try and what goes with it.
/// What:
///  The record,
///  the question whether a process runs,
///  the word a removal leaves,
///  and the one text of what the add's records say.
/// Why:
///  They are what keeps a second try from being made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAttempt, writeAttempt } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    read_attempt,
    the_named_owner_still_runs,
    what_the_records_say,
    write_attempt,
};
/// Import the add's binding record.
/// What:
///  `BindingRecord` is what the add wrote down about its clone.
/// Why:
///  Its nonce,
/// slot path and clone name are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingRecord } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the record folder's place.
/// What:
///  `home_folder` answers the folder of a repository's records.
/// Why:
///  Every record of a try stands there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homeFolder } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
/// Import the question whether a live process holds a slot's claim.
/// What:
///  `live_owner_of` reads the newest claim file of a slot and says whether the process it names still runs,
///  without taking a claim.
/// Why:
///  A running add or other command holds the slot's claim,
///  and a command elsewhere must leave it alone without writing a claim of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { liveOwnerOf } from './single_owner_claim';
/// ```
use crate::converting_the_main_checkout::single_owner_claim::live_owner_of;
/// Import the start of the file names a slot's claims use.
/// What:
///  `claim_prefix` names the slot whose claim files `live_owner_of` reads.
/// Why:
///  Every claim of one slot starts with that slot's prefix in the record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { claimPrefix } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix;
/// Import where a landing writes its step.
/// What:
///  `CurrentStepRecord::nothing` says this run is no landing.
/// Why:
///  A `GitContext` carries the field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CurrentStepRecord } from './current_step_record';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// Import what one Git call is made with.
/// What:
///  `GitContext` names the Git program and the environment laid over its own.
/// Why:
///  The wake finds the service through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitContext = { realGit: string; overlay: [string, string][] };
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the command that removes an add which stays.
/// What:
///  `the_command_that_removes` writes it from the repository and the slot's path.
/// Why:
///  The short line and `doctor` print the same command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theCommandThatRemoves } from './unfinished_add_doctor_report';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_doctor_report::the_command_that_removes;
/// Import owned text of the operating system.
/// What:
///  `OsString` is text as the system holds it.
/// Why:
///  The environment and file names come in that form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;
/// Import borrowed and owned paths.
/// What:
///  `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///  Every record and every slot is a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The short line that names an add the service found it cannot settle:
///  the slot,
///  the command that removes it,
///  and where the reason is.
/// Why:
///  A person reads it beside the output of a `git worktree` command.
///  The reason is long,
///  and scripts make many calls,
///  so it is left to `doctor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineOfAnAddThatStays(commonDir: string, slot: string, slotPath: string): string;
/// ```
pub(super) fn the_line_of_an_add_that_stays(
    common_dir: &Path,
    slot: &str,
    slot_path: &Path,
) -> String {
    let command: String = the_command_that_removes(common_dir, slot_path);
    return format!(
        "monochromatic-git-policy-cli: the unfinished ZFS add at `{slot}` stays; `{command}` removes it with whatever was changed in it, and `git monochromatic-git-policy-cli doctor` names the reason\n"
    );
}

/// What:
///  Whether a record that says the add stays still speaks of the add as it is.
/// Why:
///  Something changed since,
///  the kept path no longer differs,
///  or the root handler answers again,
///  and the next try may end otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stillStays(home, slot, record, attempt): boolean;
/// ```
pub(super) fn still_stays(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    attempt: &Attempt,
) -> bool {
    if attempt.seen != what_the_records_say(home, slot, record) {
        return false;
    }
    if the_kept_difference_is_gone(home, slot, record) {
        return false;
    }
    if read_unanswered_proof(home, slot, &record.nonce).is_none() {
        return true;
    }
    // `unwrap_or_default` answers an empty path where the record names none.
    let slot_path: PathBuf = record.slot_path().unwrap_or_default();
    // `.is_some()` is true while no receipt shows an answer since.
    return unanswered_proof_shortcut(
        home,
        slot,
        &record.nonce,
        slot_path.as_path(),
        &receipts_for_this_thread(),
    )
    .is_some();
}

/// What:
///  Whether the one path that kept a mounted tree no longer differs.
///  Both the service and a command ask:
///  the question reads one path of the clone and no whole tree.
/// Why:
///  A person who undid the difference gets a new try from the next command or the service woken by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theKeptDifferenceIsGone(home: string, slot: string, record: BindingRecord): boolean;
/// ```
fn the_kept_difference_is_gone(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
) -> bool {
    // What: `let .. else` returns at once where there is no such record or path.
    // Why:  A refusal without a remembered path waits for another change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = readKeptPath(home, slot, record.nonce); if (!kept || !path) return false;
    // ```
    let Some(kept) = read_kept_path(home, slot, &record.nonce) else {
        return false;
    };
    let Some(slot_path) = record.slot_path() else {
        return false;
    };
    // An unmounted clone's folder is empty and says nothing about the path.
    if !matches!(
        the_mount_at(slot_path.as_path(), record.clone_dataset.as_str()),
        Ok(Some(_))
    ) {
        return false;
    }
    return matches!(
        kept_path_still_differs(slot_path.as_path(), &kept),
        Ok(false)
    );
}

/// What:
///  What a `git worktree` command that is not about this worktree does with one unfinished add:
///  nothing where a live process holds the slot's claim or the service was asked or is trying,
///  one line where the add stays,
///  and otherwise asks the service and says so once.
///  It reads only the one path a kept tree names below the slot,
///  and takes no claim.
///  An ordinary command elsewhere never calls it,
///  because it reads no other worktree's record.
/// Why:
///  The command is not about that worktree,
///  so the add costs it nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatACommandElsewhereSays(meeting, realGit, overlay): string | undefined;
/// ```
pub(super) fn what_a_command_elsewhere_says(
    meeting: &Meeting<'_>,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
) -> Option<String> {
    let slot: &str = meeting.slot;
    let home: PathBuf = home_folder(meeting.common_dir);
    let nonce: &str = meeting.record.nonce.as_str();
    // What: `matches!` is true when `live_owner_of` answers the busy case; it reads the newest claim file
    //       without taking a claim.
    // Why:  a running add or other command holds the slot's claim, so this command says nothing,
    //       writes no attempt and queues no record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (liveOwnerOf(home, claimPrefix(slot)) !== undefined) return undefined;
    // ```
    if matches!(
        live_owner_of(home.as_path(), claim_prefix(slot).as_os_str()),
        Ok(Some(_))
    ) {
        return None;
    }
    // What: `if let Some(x) = y` runs the block only when there is a record.
    // Why:  An add never tried is asked for below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (attempt !== undefined) { ... }
    // ```
    if let Some(attempt) = read_attempt(home.as_path(), slot, Some(nonce)) {
        // An asking command that has ended asked for a try that nothing made: the next command asks again.
        let owner_still_runs: bool = the_named_owner_still_runs(home.as_path(), slot);
        if attempt.state == AttemptState::Asked && owner_still_runs {
            return None;
        }
        if attempt.state == AttemptState::Running && owner_still_runs {
            return None;
        }
        if attempt.state == AttemptState::Stays
            && still_stays(home.as_path(), slot, meeting.record, &attempt)
        {
            let slot_path: PathBuf = meeting.record.slot_path().unwrap_or_default();
            return Some(the_line_of_an_add_that_stays(
                meeting.common_dir,
                slot,
                slot_path.as_path(),
            ));
        }
    }
    let asked: Attempt = Attempt {
        state: AttemptState::Asked,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    // What: `if let Err(e) = ..` runs the block only on a failure.
    // Why:  Without a record the next command would ask again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeAttempt(...) } catch (error) { return ... }
    // ```
    if let Err(error) = write_attempt(home.as_path(), slot, nonce, &asked) {
        return Some(format!(
            "monochromatic-git-policy-cli: the unfinished ZFS add at `{slot}` was left alone, because no record of asking for it could be written ({error})\n"
        ));
    }
    // What: `read_binding` answers the add's binding record now, after the ask note was written.
    //  `matches!` with a guard is true only when the readable record still names this add's nonce.
    // Why:  A rollback, removal or finish can end the add between the listing and this write;
    //  an ask note written then must not outlive the add it speaks of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stillTheAdd = readBinding(home, slot)?.nonce === meeting.record.nonce;
    // ```
    let still_the_add: bool = matches!(
        read_binding(home.as_path(), slot),
        Ok(current) if current.nonce.as_str() == meeting.record.nonce.as_str()
    );
    if !still_the_add {
        // What: `read_attempt` with this add's nonce is Some only while the note on disk is this command's.
        // Why:  a new add at the same slot may have written its own note, and that one must stay.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (readAttempt(home, slot, nonce)) unlink(join(home, attemptName(slot)));
        // ```
        if read_attempt(home.as_path(), slot, Some(nonce)).is_some() {
            let _removed: std::io::Result<()> =
                std::fs::remove_file(home.join(attempt_name(slot).as_str()));
        }
        return None;
    }
    let context: GitContext = GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        global_prefix: Vec::new(),
        common_dir: Some(meeting.common_dir.to_path_buf()),
        step_record: CurrentStepRecord::nothing(),
    };
    return match ask_the_commit_service(
        meeting.common_dir,
        UNFINISHED_ADD_REFERENCE,
        slot,
        &context,
    ) {
        Ok(()) => Some(format!(
            "monochromatic-git-policy-cli: asked the commit service to settle the unfinished ZFS add at `{slot}`; this command did not wait for it\n"
        )),
        Err(reason) => Some(format!(
            "monochromatic-git-policy-cli: the unfinished ZFS add at `{slot}` is settled after the next commit, because the commit service could not be woken ({reason})\n"
        )),
    };
}

/// What:
///  The lines of the adds the service settled since a command that hears of adds last looked,
///  each said once.
///  A `git worktree` command hears of every slot,
///  and any other command only of the slot it stands in or names.
/// Why:
///  A person learns that a slot is free or a worktree whole,
///  and the commands of other worktrees print nothing about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheServiceSettled(commonDir: string, aWorktreeCommand: boolean, stoodIn: [string, string][]): string[];
/// ```
pub(super) fn what_the_service_settled(
    common_dir: &Path,
    a_worktree_command: bool,
    stood_in: &[(PathBuf, PathBuf)],
) -> Vec<String> {
    let home: PathBuf = home_folder(common_dir);
    let mut lines: Vec<String> = Vec::new();
    // What: an ordinary command elsewhere reads no record of another worktree.
    // Why:  A repository holds a record for every worktree, and the command needs none of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!aWorktreeCommand && stoodIn.length === 0) return [];
    // ```
    if !a_worktree_command && stood_in.is_empty() {
        return lines;
    }
    if !a_worktree_command {
        let mut seen: Vec<String> = Vec::new();
        for (checkout, selected) in stood_in {
            if Some(checkout.as_path()) != common_dir.parent() {
                continue;
            }
            let Some(slot) = selected.file_name().and_then(|word| return word.to_str()) else {
                continue;
            };
            if seen.iter().any(|known| return known == slot) {
                continue;
            }
            seen.push(String::from(slot));
            let Some(attempt) = read_attempt(home.as_path(), slot, None) else {
                continue;
            };
            if attempt.state != AttemptState::Done {
                continue;
            }
            if std::fs::remove_file(home.join(attempt_name(slot)).as_path()).is_ok() {
                lines.push(attempt.said);
            }
        }
        return lines;
    }
    // What: `let .. else` returns at once when there is no listing.
    // Why:  A repository without records has nothing to say.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries; try { entries = readdirSync(home) } catch { return []; }
    // ```
    let Ok(listing) = std::fs::read_dir(home.as_path()) else {
        return lines;
    };
    // `.flatten()` walks the entries that could be read.
    for entry in listing.flatten() {
        let name: OsString = entry.file_name();
        let Some(slot) = name.to_str().and_then(slot_of_an_attempt) else {
            continue;
        };
        let Some(attempt) = read_attempt(home.as_path(), slot, None) else {
            continue;
        };
        if attempt.state != AttemptState::Done {
            continue;
        }
        // Only the command that removes the record says the line.
        if std::fs::remove_file(entry.path()).is_ok() {
            lines.push(attempt.said);
        }
    }
    return lines;
}
