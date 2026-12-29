//! What:
//!  The folder a removal that ended in `failed` left standing at a worktree's path,
//!  and the one sentence the next command of the repository says about it.
//! Why:
//!  A landed sweep hands a worktree's removal to the commit service
//!  (`worktree_remove_hand_over_queue_and_wake.rs`),
//!  and the service proves the worktree again before it destroys anything.
//!  One of those readings can fail after the worktree's own `.git` file is gone
//!  while the folder stays:
//!  the service kept one such folder on 2026-12-08T17:03:16-05:00,
//!  because the worktree's pointer did not exist,
//!  and its record settled `failed`.
//!  A record in `failed` is read by `requeue_removals_an_earlier_release_refused`,
//!  which asks the repository to register the worktree again,
//!  and it passes over one whose registration is gone.
//!  A folder whose registration went is then read by no command at all,
//!  so the copies of this repository's ignored state hold their space for good.
//!  A removal finishes or says once,
//!  by name,
//!  what it kept and why.
//!  This is the step that says it for that state.
//!  Nothing here deletes anything:
//!  the proof that the folder is the worktree's lived beside the registration,
//!  and inside the worktree's own Git directory,
//!  and both are gone with the registration.
//!  A command that deleted the folder would be discarding something,
//!  and nothing here proves it wrote what stands there
//!  (`SPEC.md`,
//!  "A removal reports success only for a folder that is gone";
//!  the same file's "Every other folder stays" for the look a removal takes).
//!  The sentence is said once because the record goes with it:
//!  the command that takes the record is the one that prints,
//!  and a command whose standard error no reader takes never reaches this step.
//!  The look reads the record's own fields and the folder's own state,
//!  and never the worktree of the command that runs it:
//!  a folder is judged by its own record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said: string[] = theFoldersAFailedRemovalLeft(commonDir); // one line per record this command took
//! ```

// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::a_line_a_command_printed_once_kept_in_the_journal::keep_the_line_in_the_journal;`
//           imports the one call that writes a line a command printed once into the journal.
// Why:      The record is taken once the sentence is out, and a person whose command's standard error
//           was a program's capture has no other place to read it: the journal keeps the line itself,
//           as the forced removal of a clone already does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { keepTheLineInTheJournal } from '../foundation/a_line_a_command_printed_once_kept_in_the_journal';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::a_line_a_command_printed_once_kept_in_the_journal::keep_the_line_in_the_journal;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::names_a_subvolume_delete;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    FAILED,
    state_directory,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;`
//           imports the reference a whole-worktree removal is recorded under.
// Why:      A record of a renamed subvolume carries another reference, and that
//           one is a leaving a different step reads and queues again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WORKTREE_REMOVAL_REFERENCE } from './worktree_remove_hand_over_queue_and_wake';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;
/// Import the leftover provenance record and its queueing.
/// Why:
///  The failed record is taken once,
/// so this step first leaves durable proof of the folder and queues the service lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureLeftoverQueued, leftoverWorkItem } from './worktree_removal_leftover_records';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::{
    LeftoverStanding,
    LeftoverState,
    leftover_work_item,
    remember_leftover,
    standing_of_leftover,
    state_of_leftover,
};
/// Import the proof record that proves the folder's provenance after the failed record goes.
/// Why:
///  The failed record is taken once,
/// and the small proof folder is what later commands read without walking the work queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProofIfAbsent, LeftoverProof } from './worktree_removal_leftover_proofs';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::{
    LeftoverProof,
    create_proof_if_absent,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree;` imports the
//           question which registration serves a directory, and the reason none does.
// Why:      A folder the repository still registers is a worktree the removal's own
//           queue and service still act on, and this step leaves it to them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { registeredWorktree } from './worktree_remove_registry';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::NAMED_NAMES;` imports how many names of a
//           folder one line prints before it says that the list goes on.
// Why:      The sentence below cuts a folder's top to one line, and that bound is the
//           one every line about a folder in this crate uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NAMED_NAMES } from './worktree_remove_reports';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_reports::NAMED_NAMES;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The one sentence a command says about a folder a removal that did not finish left standing
///  while no registration of this repository serves it.
/// Why:
///  The record of that removal is the only thing left that names the folder,
///  and the person has to read three things from it:
///  which folder stands there,
///  what stands in it,
///  and what takes it.
///  `git worktree remove` cannot take a directory this repository does not register,
///  so a line that named it would send a person to a command that refuses.
///  The reason the removal stopped is the repository's own words for why it no longer serves the path,
///  so a person reads the file that is missing rather than this program's guess at it,
///  and the sentence says in plain words that nothing in the folder was deleted,
///  because nothing here proves the folder is still the worktree's.
///  The names at the top are what tells a copy of this repository's ignored state from something a person wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRemovalThatDidNotFinishLeftAFolderReport(commonDir: Path, target: Path, reason: string, names: string[], more: boolean): string;
/// ```
fn a_removal_that_did_not_finish_left_a_folder_report(
    common_dir: &Path,
    target: &Path,
    reason: &str,
    names: &[String],
    more: bool,
) -> String {
    // What:     the folder's path as one word a shell reads back unchanged,
    //           quoting whatever it holds that the shell would otherwise split.
    // Why:      the sentence hands a person a command to paste, and a path with a space in it
    //           would run as two words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operandTarget = shellQuote(pathBytes(target));
    // ```
    let operand_target: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
        target.as_os_str().as_encoded_bytes(),
    );
    // What:     the names standing at the top of the folder, or the one line that says it could not be listed.
    // Why:      a copy of an ignored `node_modules` is told from something else by those names,
    //           and a folder this process may not read still has to be named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holds = names.length === 0 ? 'and nothing of it can be listed' : `holding ${names.join(', ')}${more ? ' and more' : ''}`;
    // ```
    let holds: String = match names.is_empty() {
        true => String::from("and nothing of it can be listed"),
        false => format!(
            "holding {}{}",
            names.join(", "),
            if more { " and more" } else { "" }
        ),
    };
    // What:     the sentence itself, one line, with the folder, what it holds, the
    //           repository's own reason and the command that takes it.
    // Why:      a person acts on one line and not on a paragraph, and the line has to
    //           hold everything they need to decide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `monochromatic-git-policy-cli: a removal of the worktree ${target} ... did not finish, and the folder stands at that path, ${holds}. ...: ${reason}. ... rm --recursive ${operandTarget} ...`;
    // ```
    return format!(
        "monochromatic-git-policy-cli: a removal of the worktree {target} that a merge handed over did not finish, and \
         the folder stands at that path, {holds}. This repository does not serve a worktree there any more, so nothing \
         proves the folder is still the one that removal was written for, and nothing in it was deleted: {reason}. \
         The registration that named it is gone from {worktrees}, and `git worktree remove` cannot take a folder this \
         repository does not register, so once you are sure it holds nothing of yours, `rm --recursive {operand_target}` \
         takes it, and the `git worktree add` you want then finds the path free.",
        target = target.display(),
        holds = holds,
        reason = reason.trim_end_matches('.'),
        worktrees = common_dir.join("worktrees").display(),
        operand_target = operand_target
    );
}

/// What:
///  The one sentence a command says about a hidden folder a removal renamed aside whose deletion failed.
/// Why:
///  The person must learn the folder that still stands,
///  what entry kept it,
///  and the command that removes it by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLeavingFolderAFailedRemovalLeftReport(target: Path, reason: string): string;
/// ```
fn a_leaving_folder_a_failed_removal_left_report(
    target: &Path,
    reason: &str,
) -> String {
    let operand_target: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
        target.as_os_str().as_encoded_bytes(),
    );
    return format!(
        "monochromatic-git-policy-cli: the folder {target} that a removal renamed aside still stands, because an entry in it could not be deleted: {reason}. Nothing else in it belongs to the worktree. Once you are sure it holds nothing of yours, `rm --recursive {operand_target}` removes it.",
        target = target.display(),
        reason = reason.trim_end_matches('.'),
    );
}

/// What:
///  The names of what a folder holds at its top,
///  at most as many as the words name.
/// Why:
///  A person reading a line about a folder needs to know what wrote there rather than that something did,
///  and the first names are what tells a copy of an ignored `node_modules` from something else.
///  The listing reads the top only,
///  follows no link,
///  and counts nothing.
///  It stands beside the sentence about a folder a removal left
///  because two reports cut a folder's top to one line,
///  one for a folder a writer of this program put back where a removal freed the name,
///  which is `worktree_removal_the_folder_a_removal_left.rs`,
///  and one for the folder this step is about,
///  and a folder has one top however many sentences are made about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFoldersFirstNames(folder: string): { names: string[]; more: boolean };
/// ```
pub(crate) fn a_folders_first_names(folder: &Path) -> (Vec<String>, bool) {
    // What:     the names kept, which the words print in one list.
    // Why:      a folder of thousands of entries is one line, so the count of names is the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = [];
    // ```
    let mut names: Vec<String> = Vec::new();
    // What:     the listing of the folder, which a folder this process may not read answers as none.
    // Why:      the words are worth less than the removal, so an unreadable listing is no failure here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = fs.readdirSync(folder, { withFileTypes: true }); // throws -> []
    // ```
    let listing = match std::fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(_unreadable) => return (names, false),
    };
    // What:     the count of names the words name before they say that the list goes on.
    // Why:      one line stays one line, whatever a writer left behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = NAMED_NAMES;
    // ```
    let named: usize = NAMED_NAMES;
    for entry in listing.flatten() {
        if names.len() == named {
            return (names, true);
        }
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    // What:     the names, and that the list is whole.
    // Why:      a reader that printed no "and more" is reading every name the folder holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { names, more: false };
    // ```
    return (names, false);
}

/// What:
///  What one command's pass over `failed` came to:
///  how many records it opened and decoded,
///  and how many of them it took.
/// Why:
///  The two are the whole of what this step costs and does,
///  and a control holds each of them:
///  a folder of other kinds' records must leave `read` at the one removal's own,
///  and a sentence that did not reach the stream must leave `taken` at nought.
///  `read` is counted when a record's own bytes are read,
///  before any field is decoded,
///  because the cost the filter saves is the open and the read and not the decode alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStepsAnswer = { read: number; taken: number; queued: boolean };
/// ```
pub(crate) struct TheStepsAnswer {
    /// The records this pass opened and decoded.
    pub(crate) read: u32,
    /// The records this command took with its sentence.
    pub(crate) taken: u32,
    /// Whether this pass queued a leftover lookup the service must be woken for.
    pub(crate) queued: bool,
}

/// What:
///  One sentence for every record of a handed-over removal whose folder still stands
///  while nothing the repository registers serves it,
///  each record taken as its sentence is out.
/// Why:
///   The sentence is the person's only statement about that folder,
///  so it is written before the record that decides it goes:
///  a write that did not reach the stream keeps the record for the next command,
///  and two commands that read the same record never both print it,
///  because the command that takes the record is the one whose write came out.
///  `write` answers whether the line reached the stream,
///  which is what the command's own stderr writer answers.
///  The line is also kept in the journal,
///  so a person whose command's standard error was another program's still has one place to read it.
///  A folder that is not there is a removal that finished,
///  one a registration still serves belongs to the queue and the service,
///  and one whose pointer stands is one the repository may still serve.
///  That last one keeps its record,
///  and nothing is said about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFoldersAFailedRemovalLeft(commonDir: Path, write: (line: string) => boolean): { read: number; taken: number };
/// ```
pub(crate) fn the_folders_a_failed_removal_left(
    common_dir: &Path,
    write: &mut dyn TheLineWriter,
) -> TheStepsAnswer {
    // What:     what this pass came to, which the caller ignores and a control holds.
    // Why:      the two counts are the whole of what the step read and took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer: TheStepsAnswer = { read: 0, taken: 0, queued: false };
    // ```
    let mut answer: TheStepsAnswer = TheStepsAnswer {
        read: 0,
        taken: 0,
        queued: false,
    };
    // What:     the folder the queue keeps its records in, and the one state of it this step reads.
    // Why:      a repository with no such folder pays one failed open and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = workDirectory(commonDir); const failed = path.join(work, FAILED);
    // ```
    let work: PathBuf = work_directory(common_dir);
    let failed: PathBuf = state_directory(work.as_path(), FAILED);
    // What:     the names of the records whose work is a removal's, gathered from one listing,
    //           with no `stat` per entry and no read of any other record.
    // Why:      the folder holds every kind of work this repository queues, and a speaking command
    //           runs this step: opening 1439 records to find 46 is a cost every command pays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = []; for (const entry of readdirSync(failed)) if (namesASubvolumeDelete(entry)) names.push(entry); names.sort();
    // ```
    let mut names: Vec<String> = Vec::new();
    if let Ok(listing) = std::fs::read_dir(failed.as_path()) {
        for entry in listing.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if names_a_subvolume_delete(name.as_str()) {
                names.push(name);
            }
        }
    }
    // What:     one order over the names, so two commands that meet two records say them alike.
    // Why:      the listing's own order is the filesystem's, and a sorted list is the same on every run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // names.sort();
    // ```
    names.sort();
    for id in names {
        // What:     the file one record is published at, named by the record's own id.
        // Why:      the id is the record's idempotency key, so the same work always reaches the same file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = path.join(failed, id);
        // ```
        let record: PathBuf = failed.join(id.as_str());
        // What:     the record's bytes, which a named pipe or a device at its name answers
        //           as unreadable at once rather than holding the command.
        // Why:      a file this command cannot read as a record says nothing about a folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text: string; try { text = readPlainText(record); } catch { continue; }
        // ```
        let Ok(text) = read_plain_text(record.as_path()) else {
            continue;
        };
        // What:     this record was opened and its bytes read, which is what the point of the name filter is:
        //           only a record whose name says a removal reaches this line.
        // Why:      a control counts the reads, so a folder of other kinds' records must not raise it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // answer.read += 1;
        // ```
        answer.read = answer.read.saturating_add(1);
        // What:     the record's own fields, decoded by the one reader every state of the queue shares,
        //           or the loop goes on when the file is not a record of this release's shape.
        // Why:      `continue` rather than a failure: a file another writer left is not this command's to read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let item: WorkItem; try { item = WorkItem.decode(text); } catch { continue; }
        // ```
        let Ok(item) = WorkItem::decode(text.as_str()) else {
            continue;
        };
        // What: the reason the failed record itself carries, when its handler wrote one.
        // Why:  a plain folder's delete fails for an entry the service cannot remove, and that entry's reason is
        //       what the person needs to act on.
        let failure_reason: Option<String> = match WorkItem::failure_fields_of(text.as_str()) {
            Some((reason, _at)) => reason,
            None => None,
        };
        // What:     whether this record is a whole-worktree removal, told apart from a renamed
        //           subvolume's leaving, which the leave step queues again.
        // Why:      the name allowed this record's kind; the reference it holds decides which step's
        //           work it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (item.kind !== 'subvolume-delete' || item.branch_ref !== WORKTREE_REMOVAL_REFERENCE) continue;
        // ```
        let plain_leaving: bool = item.branch_ref
            == crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_plain_folder_hand_over::PLAIN_WORKTREE_DELETE_REFERENCE;
        if item.kind != WorkKind::SubvolumeDelete
            || (item.branch_ref != WORKTREE_REMOVAL_REFERENCE && !plain_leaving)
        {
            continue;
        }
        // What:     the folder the record names, from the bytes its `parent` field holds.
        // Why:      a record names its path in text, so the folder is spelled the way the removal spelled it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = pathFrom(item.parent);
        // ```
        let target: PathBuf = PathBuf::from(item.parent.as_str());
        // What:     whether that path is absolute, which is the only kind a sentence can name and a
        //           `rm --recursive` can be spelled for.
        // Why:      a relative path would be read against whatever folder the command happens to run in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!path.isAbsolute(target)) continue;
        // ```
        if !target.is_absolute() {
            continue;
        }
        // What:     what the kernel says stands at the path, read without following a link.
        // Why:      a path with nothing at it is a removal that finished, and one a file or a link
        //           stands at is no folder a removal left: both keep the record that names them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found: Stats; try { found = lstatSync(target); } catch { continue; }
        // if (!found.isDirectory()) continue;
        // ```
        match std::fs::symlink_metadata(target.as_path()) {
            Ok(found) if found.is_dir() => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                // What: the folder is gone, so the removal finished and its failed record has done its work.
                // Why: a record for a finished removal would otherwise stand for ever and be read by every command.
                // In TS you'd write (pseudocode):
                // ```ts
                // rmSync(record, { force: true }); continue;
                // ```
                let _removed: Result<(), std::io::Error> = std::fs::remove_file(record.as_path());
                continue;
            }
            _ => continue,
        }
        let reason: String = if plain_leaving {
            if !crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::leaving_folder_name::is_a_leaving_name(
                target.as_path(),
            ) {
                continue;
            }
            match failure_reason {
                Some(reason) => reason,
                None => String::from("the commit service gave no reason"),
            }
        } else {
            // What:     whether the worktree's own pointer file stands at the path, which is the first
            //           recording a registration is read through.
            // Why:      a pointer that is not there is the reading this step acts on and a decided one:
            //           no later reading of the registration can find anything but that it is missing.
            //           A pointer that stands is a worktree the repository may still serve, or one whose
            //           records this command cannot decide about, and then nothing is said and the
            //           record stays for a command that can.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pointer = path.join(target, '.git');
            // const standing = lstatSync(pointer, { throwIfNoEntry: false });
            // if (standing !== undefined) continue;
            // ```
            match std::fs::symlink_metadata(target.join(".git").as_path()) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                _ => continue,
            }
            // What:     why the repository does not serve this folder as a worktree, in its own words.
            // Why:      the sentence's plain reason is the recording that is missing, named as the
            //           proof names it, and a reply that serves the path would contradict the pointer
            //           reading above.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const served = registeredWorktree(commonDir, target);
            // if (served.ok) continue; else reason = served.reason;
            // ```
            match registered_worktree(common_dir, target.as_path()) {
                Ok(_served) => continue,
                Err(reason) => reason,
            }
        };
        // What: whether a registration names this path even without the folder's own pointer.
        // Why: a worktree the repository still lists is the queue's and the service's, not a leftover.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (aRegistrationNames(commonDir, target)) continue;
        // ```
        if crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::a_registration_names(
            common_dir,
            target.as_path(),
        ) {
            continue;
        }
        // What:     whether this directory is a Git repository that can compare the folder against main.
        // Why:      a folder without a repository has nothing on disk to prove provenance or read main's rules,
        //           and the old report says so once rather than queueing work that can never run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repositoryStands = existsSync(join(commonDir, 'HEAD'));
        // ```
        if !plain_leaving && common_dir.join("HEAD").is_file() {
            // What:     the durable provenance and queued lookup for this leftover folder.
            // Why:      the failed record goes once its sentence is out, and this record is what lets a later
            //           command find the folder again without guessing a folder beside the worktrees is ours.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const item = leftoverWorkItem(commonDir, target); if (!item) continue;
            // ```
            let Some(leftover) =
                leftover_work_item(common_dir, target.display().to_string().as_str())
            else {
                continue;
            };
            // What:     what stands at the record's path compared with the folder it names.
            // Why:      a replaced folder or a worktree registered again is not this record's leftover.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (standingOfLeftover(commonDir, leftover) !== 'still-leftover') continue;
            // ```
            if !matches!(
                standing_of_leftover(common_dir, &leftover),
                LeftoverStanding::StillLeftover
            ) {
                continue;
            }
            // What:     what the queue holds for this leftover lookup.
            // Why:      an unqueued folder queues once, a queued one waits for the service,
            //           and a settled one is the kept answer whose sentence the person now reads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (stateOfLeftover(commonDir, leftover)) {
            //   case 'none': if (rememberLeftover(commonDir, leftover)) answer.queued = true; break;
            //   case 'queued': continue;
            //   case 'done': case 'failed': break;
            // }
            // ```
            // What: the proof record that outlives the failed removal record.
            // Why: a later command reads this small folder, and a kill before the queue write still leaves the proof.
            // In TS you'd write (pseudocode):
            // ```ts
            // const proof = { target, identity: leftover.oid, main: undefined, blocker: undefined };
            // createProofIfAbsent(commonDir, proof);
            // ```
            let proof: LeftoverProof = LeftoverProof {
                target: target.display().to_string(),
                identity: leftover.oid.clone(),
                main: None,
                blocker: None,
            };
            if create_proof_if_absent(common_dir, &proof).is_err() {
                continue;
            }
            match state_of_leftover(common_dir, &leftover) {
                LeftoverState::None => {
                    if matches!(remember_leftover(common_dir, &leftover), Ok(true)) {
                        answer.queued = true;
                    }
                }
                LeftoverState::Queued => continue,
                LeftoverState::Done | LeftoverState::Failed => {}
            }
        }
        // What:     the names standing at the top of the folder, and whether the list was cut.
        // Why:      the sentence says what stands there, which is what a person checks before taking it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { names, more } = aFoldersFirstNames(target);
        // ```
        let (top, more): (Vec<String>, bool) = a_folders_first_names(target.as_path());
        // What:     the one sentence about the folder.
        // Why:      the words of every report of this subject stand in one function, so two steps
        //           cannot describe one state in two ways.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = aRemovalThatDidNotFinishLeftAFolderReport(commonDir, target, reason, top, more);
        // ```
        let line: String = if plain_leaving {
            a_leaving_folder_a_failed_removal_left_report(target.as_path(), reason.as_str())
        } else {
            a_removal_that_did_not_finish_left_a_folder_report(
                common_dir,
                target.as_path(),
                reason.as_str(),
                top.as_slice(),
                more,
            )
        };
        // What:     whether the line reached the stream this command says its words on.
        // Why:      a stream that took no line leaves the person's one sentence unsaid, so the record
        //           stays and the next command says it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!write(line)) continue;
        // ```
        if !write.write(line.as_str()) {
            continue;
        }
        // What:     the same line kept in the journal, one entry of the wrapper's own identifier.
        // Why:      a command whose standard error is another program's capture leaves no place to read
        //           the sentence later, and the journal is what this program keeps for exactly that.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // keepTheLineInTheJournal(line, [['worktree', target], ['record', record]]);
        // ```
        let _kept: bool = keep_the_line_in_the_journal(
            line.as_str(),
            &[
                ("worktree", target.display().to_string()),
                ("record", record.display().to_string()),
            ],
        );
        // What:     whether this command is the one that took the record, which is the one that said it.
        // Why:      the sentence is said once: a record another command removed is a sentence that
        //           command already wrote, and a record that cannot be removed stays for the command
        //           that can.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { rmSync(record); taken += 1; } catch { /* the next command says it */ }
        // ```
        match std::fs::remove_file(record.as_path()) {
            Ok(()) => {
                answer.taken = answer.taken.saturating_add(1);
                if plain_leaving {
                    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaving_that_outlives_its_record::forget_the_leaving(
                        common_dir,
                        item.id().as_str(),
                    );
                }
            }
            Err(_kept_for_the_next_command) => {}
        }
    }
    // What:     what this pass read and took.
    // Why:      the step decides nothing about the command's ending, so its answer is these two counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answer;
    // ```
    return answer;
}

/// What:
///  Write one line and answer whether the stream took it.
/// Why:
///  `the_folders_a_failed_removal_left` asks a named callable rather than a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheLineWriter { write(line: string): boolean }
/// ```
pub(crate) trait TheLineWriter {
    /// Write one line and answer whether it was taken.
    fn write(
        &mut self,
        line: &str,
    ) -> bool;
}

impl<Writer> TheLineWriter for Writer
where
    Writer: FnMut(&str) -> bool,
{
    fn write(
        &mut self,
        line: &str,
    ) -> bool {
        return self(line);
    }
}

/// Controls of the folder a failed removal left stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_a_folder_a_failed_removal_left_tests.rs"]
mod tests;
