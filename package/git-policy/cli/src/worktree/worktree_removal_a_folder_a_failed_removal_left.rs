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

use crate::foundation::plain_file::read_plain_text;
use crate::landing::service_work_acceptable_records_and_claims::work_directory;
use crate::landing::work_item_kinds_and_their_names::WorkKind;
use crate::landing::work_item_record::WorkItem;
use crate::landing::work_item_state_directories_and_claim_names::{
    FAILED,
    entries_oldest_first,
    state_directory,
};
// What:     `use crate::worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;`
//           imports the reference a whole-worktree removal is recorded under.
// Why:      A record of a renamed subvolume carries another reference, and that
//           one is a leaving a different step reads and queues again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WORKTREE_REMOVAL_REFERENCE } from './worktree_remove_hand_over_queue_and_wake';
// ```
use crate::worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE;
// What:     `use crate::worktree::worktree_remove_registry::registered_worktree;` imports the
//           question which registration serves a directory, and the reason none does.
// Why:      A folder the repository still registers is a worktree the removal's own
//           queue and service still act on, and this step leaves it to them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { registeredWorktree } from './worktree_remove_registry';
// ```
use crate::worktree::worktree_remove_registry::registered_worktree;
// What:     `use crate::worktree::worktree_remove_reports::NAMED_NAMES;` imports how many names of a
//           folder one line prints before it says that the list goes on.
// Why:      The sentence below cuts a folder's top to one line, and that bound is the
//           one every line about a folder in this crate uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NAMED_NAMES } from './worktree_remove_reports';
// ```
use crate::worktree::worktree_remove_reports::NAMED_NAMES;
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
    let operand_target: String = crate::worktree::shell_quote::operand_after_the_end_of_options(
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
///  One sentence for every record of a handed-over removal whose folder still stands
///  while no registration serves it,
///  each record taken as its sentence is made.
/// Why:
///   The sentence is the person's only statement about that folder,
///  so it is made while the record that decides it is still read,
///  and the record is removed by the command that prints it:
///  two commands that read the same record must not both print,
///  and this command says it once.
///  A folder that is not there is a removal that finished,
///  and one a registration still serves belongs to the queue and the service,
///  so both are left exactly as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFoldersAFailedRemovalLeft(commonDir: Path): string[]; // one line per record this command took
/// ```
pub(crate) fn the_folders_a_failed_removal_left(common_dir: &Path) -> Vec<String> {
    // What:     the lines this command prints, one per record it took.
    // Why:      a command says every folder it met, in the order the records were written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said: string[] = [];
    // ```
    let mut said: Vec<String> = Vec::new();
    // What:     the folder the queue keeps its records in, and the one state of it this step reads.
    // Why:      one listing of `failed` is the whole of what a command looks at when nothing was refused,
    //           and a repository with no such folder pays one failed open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const work = workDirectory(commonDir); const failed = path.join(work, FAILED);
    // ```
    let work: PathBuf = work_directory(common_dir);
    let failed: PathBuf = state_directory(work.as_path(), FAILED);
    // What:     every record of `failed`, oldest first, with the moment each was written,
    //           which this step does not read and the record's name it does.
    // Why:      `entries_oldest_first` is the one order every reader of the queue uses,
    //           so two commands that meet two records say them in the same order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [id, writtenAt] of entriesOldestFirst(work, FAILED)) { ... }
    // ```
    for (id, _queued) in entries_oldest_first(work.as_path(), FAILED) {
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
        // What:     whether this record is a whole-worktree removal, told apart from the record of a
        //           renamed subvolume the leaving step reads and from a push, a review or a relink.
        // Why:      this step says one sentence about one folder, and every other kind of record
        //           belongs to the step that owns it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (item.kind !== 'subvolume-delete' || item.branch_ref !== WORKTREE_REMOVAL_REFERENCE) continue;
        // ```
        if item.kind != WorkKind::SubvolumeDelete || item.branch_ref != WORKTREE_REMOVAL_REFERENCE {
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
            _ => continue,
        }
        // What:     why the repository does not serve this folder as a worktree, which is the
        //           sentence's plain reason, or nothing when it still does.
        // Why:      a worktree the repository still registers is one the queue and the
        //           service still act on, and this step would only say what they say better.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let reason: string;
        // const served = registeredWorktree(commonDir, target);
        // if (served.ok) continue; else reason = served.reason;
        // ```
        let reason: String = match registered_worktree(common_dir, target.as_path()) {
            Ok(_served) => continue,
            Err(reason) => reason,
        };
        // What:     the names standing at the top of the folder, and whether the list was cut.
        // Why:      the sentence says what stands there, which is what a person checks before taking it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { names, more } = aFoldersFirstNames(target);
        // ```
        let (names, more): (Vec<String>, bool) = a_folders_first_names(target.as_path());
        // What:     the one sentence about the folder, made while the record that decides it has been read.
        // Why:      the words of every report of this subject stand in one file, so two steps cannot
        //           describe one state in two ways.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = aRemovalThatDidNotFinishLeftAFolderReport(commonDir, target, reason, names, more);
        // ```
        let line: String = a_removal_that_did_not_finish_left_a_folder_report(
            common_dir,
            target.as_path(),
            reason.as_str(),
            names.as_slice(),
            more,
        );
        // What:     whether this command is the one that took the record, which is the one that prints.
        // Why:      the sentence is said once: a record another command removed is a sentence that
        //           command already printed, and a record that cannot be removed stays for the
        //           command that can.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { rmSync(record); said.push(line); } catch { /* the next command says it */ }
        // ```
        match std::fs::remove_file(record.as_path()) {
            Ok(()) => said.push(line),
            Err(_kept_for_the_next_command) => {}
        }
    }
    // What:     the lines this command says, which its caller writes to standard error.
    // Why:      the step decides nothing about the command's ending, so its answer is what to say.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return said;
    // ```
    return said;
}

/// Controls of the folder a failed removal left stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_a_folder_a_failed_removal_left_tests.rs"]
mod tests;
