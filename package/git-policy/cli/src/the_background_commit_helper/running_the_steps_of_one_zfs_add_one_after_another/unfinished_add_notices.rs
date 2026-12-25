//! What:
//!  What a command that is not about an unfinished ZFS add does about it:
//!  it reads a record or two,
//!  asks the commit service once,
//!  says one line,
//!  and goes on.
//!  It reads no file below the add's slot and takes no claim.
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
use super::unfinished_add_recovery_slots::{
    Meeting,
};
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
/// Import the queue's writer.
/// What:
///  `enqueue` writes one record the commit service reads.
/// Why:
///  A record outlives the command and a service that could not be woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { enqueue } from './work_item_enqueue';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
/// Import the record of the queue and its folder.
/// What:
///  `WorkItem` is one record,
///  and `work_directory` the folder they stand in.
/// Why:
///  The try is asked for with a record of the upkeep kind,
///  which every release of the service knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type WorkItem, workDirectory } from './work_item_record';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
/// Import the wake of the service.
/// What:
///  `wake_the_service` starts the service where none runs and tells it to read its queue.
/// Why:
///  Without a wake the record waits for the next commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wakeTheService } from './worktree_remove_hand_over_queue_and_wake';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::wake_the_service;
/// Import the names of files of the record folder.
/// What:
///  Each is a file name or the end of one.
/// Why:
///  Every name of the folder is made in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attemptName } from './add_capture_store';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::{
    ATTEMPT_SUFFIX,
};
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
    a_process_runs,
    read_attempt,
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
/// Import the short checksum.
/// What:
///  `sha1` answers 20 bytes that differ when the input does.
/// Why:
///  A queue record's object field holds 40 digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha1').update(text).digest();
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
/// Import the hexadecimal text of bytes.
/// What:
///  Each byte as two digits.
/// Why:
///  The checksum is written into a text field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bytes.toString('hex');
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
/// Import the time stamp.
/// What:
///  The time as text,
/// never the same twice.
/// Why:
///  Two requests must not share an id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date().toISOString();
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso_never_the_same_twice;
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
/// Import the two ways a printed command names a path.
/// What:
///  `operand_under_a_dot_slash` quotes a path so no program reads it as an option,
///  and `operand_after_the_end_of_options` puts `--` before it.
/// Why:
///  The line prints a command a person pastes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { operandAfterTheEndOfOptions, operandUnderADotSlash } from './quoting';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::{
    operand_after_the_end_of_options,
    operand_under_a_dot_slash,
};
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

/// The reference a queue record of a try names.
const UNFINISHED_ADD_REFERENCE: &str = "refs/worktree/cli-git-service/unfinished-add";

/// What:
///  The one line that names an add the service found it cannot settle,
///  with the command that settles it.
/// Why:
///  A person reads it beside the output of an unrelated command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineOfAnAddThatStays(commonDir, slot, slotPath, reason): string;
/// ```
pub(super) fn the_line_of_an_add_that_stays(
    common_dir: &Path,
    slot: &str,
    slot_path: &Path,
    reason: &str,
) -> String {
    // What: `.parent().unwrap_or(x)` takes the folder above, or `x` where there is none.
    // Why:  Git runs the removal from the main checkout, which holds `.git`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkout = dirname(commonDir) ?? commonDir;
    // ```
    let checkout: &Path = common_dir.parent().unwrap_or(common_dir);
    // What: `split_whitespace` with `join` turns every run of blanks and newlines into one space.
    // Why:  The notice is one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flat = reason.split(/\s+/).join(' ');
    // ```
    let flat: String = reason.split_whitespace().collect::<Vec<&str>>().join(" ");
    let from: String = operand_under_a_dot_slash(checkout.as_os_str().as_encoded_bytes());
    let removed: String =
        operand_after_the_end_of_options(slot_path.as_os_str().as_encoded_bytes());
    return format!(
        "monochromatic-git-policy-cli: the unfinished ZFS add at `{slot}` stays and is not tried again until something about it changes; `git -C {from} worktree remove --force {removed}` removes it with whatever was changed in it. Why: {flat}\n"
    );
}

/// What:
///  Whether a record that says the add stays still speaks of the add as it is.
/// Why:
///  Something changed since,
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
///  Write one queue record that asks for a try,
///  and wake the service that reads it.
/// Why:
///  The upkeep step of the service makes the tries,
///  and a command waits for the service's greeting at most.
///
/// # Errors
/// The record cannot be written,
/// or no service could be woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askTheService(commonDir, slot, context): Promise<void>;
/// ```
fn ask_the_service(
    common_dir: &Path,
    slot: &str,
    context: &GitContext,
) -> Result<(), String> {
    let created: String = now_iso_never_the_same_twice();
    let named: String = format!("{slot}\0{created}");
    // What: `WorkItem { .. }` builds the record field by field.
    // Why:  An upkeep record needs no new kind, so a service of another release reads it too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const item: WorkItem = { kind: 'maintenance', repository, gitDir, ref, oid, parent: '', created, tries: 0 };
    // ```
    let item: WorkItem = WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Maintenance,
        repository: common_dir.parent().unwrap_or(common_dir).to_path_buf(),
        git_dir: common_dir.to_path_buf(),
        branch_ref: String::from(UNFINISHED_ADD_REFERENCE),
        oid: hexadecimal_of_bytes(sha1(named.as_bytes()).as_slice()),
        parent: String::new(),
        created,
        tries: 0,
        transport: false,
    };
    // `?` returns the writer's reason at once.
    enqueue(work_directory(common_dir).as_path(), &item)?;
    return wake_the_service(context, common_dir);
}

/// What:
///  What a command that is not about this worktree does with one unfinished add:
///  nothing where the service was asked or is trying,
///  one line where the add stays,
///  and otherwise asks the service and says so once.
///  It reads no file below the slot and takes no claim.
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
    // What: `if let Some(x) = y` runs the block only when there is a record.
    // Why:  An add never tried is asked for below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (attempt !== undefined) { ... }
    // ```
    if let Some(attempt) = read_attempt(home.as_path(), slot, Some(nonce)) {
        if attempt.state == AttemptState::Asked {
            return None;
        }
        if attempt.state == AttemptState::Running && a_process_runs(attempt.pid) {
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
                attempt.said.as_str(),
            ));
        }
    }
    let asked: Attempt = Attempt {
        state: AttemptState::Asked,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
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
    let context: GitContext = GitContext {
        real_git: real_git.to_path_buf(),
        overlay: overlay.to_vec(),
        global_prefix: Vec::new(),
        common_dir: Some(meeting.common_dir.to_path_buf()),
        step_record: CurrentStepRecord::nothing(),
    };
    return match ask_the_service(meeting.common_dir, slot, &context) {
        Ok(()) => Some(format!(
            "monochromatic-git-policy-cli: asked the commit service to settle the unfinished ZFS add at `{slot}`; this command did not wait for it\n"
        )),
        Err(reason) => Some(format!(
            "monochromatic-git-policy-cli: the unfinished ZFS add at `{slot}` is settled after the next commit, because the commit service could not be woken ({reason})\n"
        )),
    };
}

/// What:
///  The lines of the adds the service settled since a command last looked,
///  each said once.
/// Why:
///  A person learns that a slot is free or a worktree whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheServiceSettled(commonDir: string): string[];
/// ```
pub(super) fn what_the_service_settled(common_dir: &Path) -> Vec<String> {
    let home: PathBuf = home_folder(common_dir);
    let mut lines: Vec<String> = Vec::new();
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
        let Some(slot) = name.to_str().and_then(slot_of_a_try) else {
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

/// The slot whose record of a try a file name is.
fn slot_of_a_try(name: &str) -> Option<&str> {
    return name.strip_suffix(ATTEMPT_SUFFIX);
}
