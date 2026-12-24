//! What:
//!     finish a removal a kill cut short,
//!     some time after it:
//!     by the next command only as far as queueing it,
//!     and by the commit service for everything else.
//! Why:
//!     Hours can pass,
//!     and the folder looks like any other to a person or a program standing in it.
//!     So the service asks first who works there,
//!     takes only what stood there when the removal was allowed,
//!     and leaves everything else to the look for leftover folders,
//!     which proves by content what may go.
//!     A person's command waits for none of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (queueWhatAKillLeft(commonDir)) wakeTheService(); // the next command
//! const verdict = finishLate(item, sight);            // the commit service
//! ```

/// Import the record of one queued piece of work.
/// What:
///     `WorkItem` is what the commit service reads from its queue;
/// `WorkKind` says which family it is.
/// Why:
///     The finish is queued as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkItem, WorkKind } from './workItem';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::{
    Verdict,
    WorkKind,
};
/// Import the service's sight of every program.
/// What:
///     `SightOfEveryProgram` answers who works below a folder,
/// and says when it cannot tell.
/// Why:
///     Nothing is deleted below somebody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SightOfEveryProgram } from './whetherThisServiceSeesEveryProgram';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::SightOfEveryProgram;
/// Import the deletion after Git and its record.
/// What:
///     these are the record of one removal,
/// its deletion and the sentences about it.
/// Why:
///     A late finish ends as an immediate one does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as immediate from './finishesWhatGitLeft';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_what_git_left::{
    HandedToGit,
    WhatGitLeft,
    a_registration_still_names,
    delete_the_rest,
    finished_line,
    forget,
    hand_to_leftover_folders,
    records_a_kill_left,
    still_the_folder_git_left,
    tell_what_stays,
};
/// Import the list of what stood.
/// What:
///     `what_is_newer` answers the first entry that did not stand there;
/// `keep_what_stands` writes the list.
/// Why:
///     Only what stood there then is taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keepWhatStands, whatIsNewer } from './whatStood';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_stood_when_it_was_allowed::{
    keep_what_stands,
    what_is_newer,
};
/// Import the queueing that replaces a settled record.
/// What:
///     `requeue_leftover` removes a `done` or `failed` record of the same name and queues the item,
/// unless it is queued.
/// Why:
///     A removal left for later is queued again by a later command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requeueLeftover } from './leftoverRecords';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::requeue_leftover;
/// Import the hash and its hexadecimal spelling.
/// What:
///     `sha1` hashes bytes and `hexadecimal_of_bytes` spells them as text.
/// Why:
///     A queued item is named by a hexadecimal name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// Import the maker of a private folder.
/// What:
///     `create_private_directory_all` makes a folder only this account may read.
/// Why:
///     The mark stands in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createPrivateDirectoryAll } from './privateStorage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the line a service writes about its own work.
/// What:
///     `warn` adds one line to the service's log.
/// Why:
///     A telling that cannot be kept is logged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warn } from './serviceTimingLog';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// Import the wake of the commit service and what it needs to run Git.
/// What:
///     `wake_the_service` tells the service of a repository to read its queue;
/// `GitContext` names the Git and the settings.
/// Why:
///     A queued finish waits until the service is told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wakeTheService, type GitContext } from './queueAndWake';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::wake_the_service;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the two path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one (the siblings are `&str` and `String`).
/// Why:
///     Records and folders are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     the name a queued record carries in place of a branch,
///     which tells the service what the record asks for.
/// Why:
///     The queue's records are told apart by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CUT_SHORT_REMOVAL_REFERENCE = 'refs/worktree/cli-git-service/removal-cut-short';
/// ```
pub(crate) const CUT_SHORT_REMOVAL_REFERENCE: &str =
    "refs/worktree/cli-git-service/removal-cut-short";

/// What:
///     the queued record for one removal.
///     `Option` is absent for a path that is not UTF-8 text,
///     which a queued record cannot hold.
/// Why:
///     Its name comes from the record's own path,
///     so it is never the name of a leftover folder's look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function itemOf(commonDir: string, handed: HandedToGit): WorkItem | undefined
/// ```
fn item_of(
    common_dir: &Path,
    handed: &HandedToGit,
) -> Option<WorkItem> {
    // What:     `?` returns `None` at once for a path that is not text.
    // Why:      Such a folder stays until a person removes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isUtf8(handed.target)) return undefined;
    // ```
    let parent: String = String::from(handed.target.to_str()?);
    let mut named: Vec<u8> = b"cut-short\0".to_vec();
    named.extend_from_slice(handed.record.as_os_str().as_encoded_bytes());
    return Some(WorkItem {
        kind: WorkKind::SubvolumeDelete,
        repository: common_dir.to_path_buf(),
        git_dir: common_dir.to_path_buf(),
        branch_ref: String::from(CUT_SHORT_REMOVAL_REFERENCE),
        oid: hexadecimal_of_bytes(sha1(named.as_slice()).as_slice()),
        parent,
        created: now_iso(),
        tries: 0,
        transport: false,
    });
}

/// What:
///     the records a kill left whose registration Git did end.
///     A record of a registration that still stands is dropped here.
///     `Vec<HandedToGit>` is a growable list of the rest.
/// Why:
///     Where the registration stands nothing is left over:
///     the worktree is there,
///     and its removal,
///     typed again or taken up again by the commit service,
///     writes a record of its own.
///     So nothing waits for such a record,
///     and nobody is told that the worktree is gone or asked to delete it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordsOfEndedRegistrations(commonDir: string): HandedToGit[]
/// ```
fn records_of_ended_registrations(common_dir: &Path) -> Vec<HandedToGit> {
    let mut ended: Vec<HandedToGit> = Vec::new();
    for handed in records_a_kill_left(common_dir) {
        // What:     `&handed.target` lends the record's path to the question.
        // Why:      The record is kept only where no registration names it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (aRegistrationStillNames(commonDir, handed.target)) forget(handed); else ended.push(handed);
        // ```
        if a_registration_still_names(common_dir, &handed.target) {
            forget(&handed);
        } else {
            ended.push(handed);
        }
    }
    return ended;
}

/// What:
///     whether a late finish of `target` still has a record to work from.
/// Why:
///     The service asks this before it asks who works where:
///     with nothing owed there is nothing a service that cannot see every program has to wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLateFinishIsOwed(commonDir: string, target: string): boolean
/// ```
pub(crate) fn a_late_finish_is_owed(
    common_dir: &Path,
    target: &Path,
) -> bool {
    let mut owed: bool = false;
    for handed in records_of_ended_registrations(common_dir) {
        if handed.target.as_path() == target {
            owed = true;
        }
    }
    return owed;
}

/// What:
///     queue the finish of every removal whose writer is gone.
///     `true` means the service has something to hear about.
/// Why:
///     A person's command deletes nothing itself and waits for no walk.
///     A repository with no record pays one failed listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queueWhatAKillLeft(commonDir: string): boolean
/// ```
pub(crate) fn queue_what_a_kill_left(common_dir: &Path) -> bool {
    let mut queued: bool = false;
    for handed in records_of_ended_registrations(common_dir) {
        let Some(item) = item_of(common_dir, &handed) else {
            continue;
        };
        // What:     `match` takes the success-or-error answer apart.
        // Why:      A record already queued still needs the service told of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { requeueLeftover(commonDir, item); queued = true; } catch (reason) { warn(reason); }
        // ```
        match requeue_leftover(common_dir, &item) {
            Ok(_added_or_already_there) => queued = true,
            Err(reason) => {
                warn(format!("the finish of a removal could not be queued: {reason}").as_str())
            }
        }
    }
    return queued;
}

/// What:
///     queue what a kill left and tell the commit service;
///     `Option<String>` is a line for the person only where the service could not be told.
/// Why:
///     A person's command deletes nothing itself,
///     so all it does is this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOnWhatAKillLeft(context: GitContext, commonDir: string): string | undefined
/// ```
pub(crate) fn hand_on_what_a_kill_left(
    context: &GitContext,
    common_dir: &Path,
) -> Option<String> {
    if !queue_what_a_kill_left(common_dir) {
        return None;
    }
    // What:     `match` takes the success-or-error answer of the wake apart.
    // Why:      Only a service that could not be told leaves the person something to do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { wakeTheService(context, commonDir); } catch (why) { return line(why); }
    // ```
    return match wake_the_service(context, common_dir) {
        Ok(()) => None,
        Err(why) => Some(format!(
            "monochromatic-git-policy-cli: the removal of a worktree was cut short and waits for the commit service of this repository, which could not be told ({why}); the next git commit here tells it."
        )),
    };
}

/// What:
///     `enum` names what one late finish found;
///     three of its answers carry a text or a path.
/// Why:
///     Each is told differently,
///     and one of them is left for later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Late = 'gone' | 'finished' | { stays: string } | { held: string } | { newer: string };
/// ```
pub(crate) enum Late {
    /// Nothing of the removal's stands there.
    Gone,
    /// What was left is deleted.
    Finished,
    /// Something cannot be deleted;
    /// the text is what the person reads.
    Stays(String),
    /// Somebody works there,
    /// or nothing shows that nobody does;
    /// nothing was deleted.
    Held(String),
    /// Something there is newer than the removal;
    /// the folder went to the leftover folders.
    Newer(PathBuf),
}

/// What:
///     finish one removal late:
///     ask who works there,
///     ask what is newer,
///     and only then delete.
/// Why:
///     In that order a held folder is not walked,
///     and nothing is deleted below somebody or over somebody's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishOneLate(commonDir: string, handed: HandedToGit, sight: SightOfEveryProgram): Late
/// ```
pub(crate) fn finish_one_late(
    common_dir: &Path,
    handed: &HandedToGit,
    sight: &SightOfEveryProgram,
) -> Late {
    if !still_the_folder_git_left(common_dir, handed) {
        forget(handed);
        return Late::Gone;
    }
    let target: &Path = handed.target.as_path();
    // What:     `match` on the answer: `Ok(Some(..))` is somebody, `Err(..)` is no sight, `Ok(None)` is nobody.
    // Why:      Both of the first leave the folder for later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const working = sight.whoWorksIn(target, gitDir); if (working) return { held: working.why() };
    // ```
    match sight.who_works_in(target, target.join(".git").as_path()) {
        Ok(Some(working)) => return Late::Held(working.why()),
        Ok(None) => {}
        Err(reason) => return Late::Held(reason),
    }
    if let Some(newer) = what_is_newer(handed.record.as_path(), target) {
        hand_to_leftover_folders(common_dir, target);
        forget(handed);
        return Late::Newer(newer);
    }
    // The list is written before the first deletion, so a try after this one knows the folders this one will change.
    if let Err(reason) = keep_what_stands(handed.record.as_path(), target) {
        return Late::Held(format!("what stands there could not be listed ({reason})"));
    }
    return match delete_the_rest(common_dir, handed) {
        WhatGitLeft::Nothing => Late::Gone,
        WhatGitLeft::Finished => Late::Finished,
        WhatGitLeft::Stays(report) => Late::Stays(report),
    };
}

/// What:
///     the finish of the removal of `target` as one ending of a queued record.
/// Why:
///     The service's two ways to it,
///     the record a command queued and a removal of its own taken up again,
///     end alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishTheCutShortRemoval(commonDir: string, target: string, sight: SightOfEveryProgram): Verdict | undefined
/// ```
pub(crate) fn finish_the_cut_short_removal(
    common_dir: &Path,
    target: &Path,
    sight: &SightOfEveryProgram,
) -> Option<Verdict> {
    // What:     a `for` loop walks the records and keeps the one of this worktree; `?` then answers `None` with none.
    // Why:      A record of another worktree is that record's own item.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const record of records) if (record.target === target) found = record; if (!found) return undefined;
    // ```
    let mut found: Option<HandedToGit> = None;
    for record in records_of_ended_registrations(common_dir) {
        if record.target.as_path() == target {
            found = Some(record);
        }
    }
    let handed: HandedToGit = found?;
    let late: Late = finish_one_late(common_dir, &handed, sight);
    return Some(match late {
        Late::Gone => Verdict::Done,
        Late::Finished => {
            tell_what_stays(common_dir, target, finished_line(target).as_str());
            Verdict::Done
        }
        Late::Stays(report) => {
            tell_what_stays(common_dir, target, report.as_str());
            Verdict::Done
        }
        Late::Newer(newer) => {
            tell_what_stays(
                common_dir,
                target,
                newer_words(target, newer.as_path()).as_str(),
            );
            Verdict::Done
        }
        Late::Held(why) => held_for_later(common_dir, &handed, sight, why),
    });
}

/// The sentence about a folder in which something newer than its removal stands.
fn newer_words(
    target: &Path,
    newer: &Path,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: the removal of the worktree {} was cut short, and {} is newer than it, so it \
         is not finished over that. The folder is now a leftover folder: the commit service removes it only if nothing \
         in it differs from what main holds or ignores.",
        target.display(),
        newer.display()
    );
}

/// What:
///     leave the removal for later,
///     saying so the first time.
///     A service that lost its sight of the programs answers with the ending the package has for that,
///     which tells the person itself.
/// Why:
///     The record stays,
///     so a later command queues it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldForLater(commonDir, handed, sight, why): Verdict
/// ```
fn held_for_later(
    common_dir: &Path,
    handed: &HandedToGit,
    sight: &SightOfEveryProgram,
    why: String,
) -> Verdict {
    if let Some(lost) = sight.lost() {
        return Verdict::LeftForAServiceThatSees(lost);
    }
    // What:     `create_new(true)` opens the file only if nothing has its name yet.
    // Why:      The one who makes the mark is the one who tells.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openSync(mark, 'wx'); // throws when it was told before
    // ```
    let mark: PathBuf = told_mark(handed.record.as_path());
    if let Some(parent) = mark.parent() {
        let _made: std::io::Result<()> = create_private_directory_all(parent);
    }
    let first: bool = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(mark.as_path())
        .is_ok();
    if first {
        let words: String = format!(
            "monochromatic-git-policy-cli: the removal of the worktree {} was cut short, and its folder stays for \
             now: {why}. The commit service looks again when a later git command of this repository asks it.",
            handed.target.display()
        );
        tell_what_stays(common_dir, handed.target.as_path(), words.as_str());
    }
    return Verdict::Skipped(why);
}

/// The mark,
/// beside the lists,
/// that says the person has been told this removal waits.
pub(crate) fn told_mark(record: &Path) -> PathBuf {
    let mut name = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_stood_when_it_was_allowed::list_of(record).into_os_string();
    name.push(".told");
    return PathBuf::from(name);
}

#[cfg(test)]
#[path = "worktree_removal_finishes_a_removal_cut_short_tests.rs"]
mod tests;
