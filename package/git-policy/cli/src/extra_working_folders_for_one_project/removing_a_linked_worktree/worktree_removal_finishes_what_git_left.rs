//! What:
//!     finish a `git worktree remove` that ended the registration and then stopped part way through the folder.
//! Why:
//!     Git deletes the folder file by file,
//!     stops at the first entry it cannot delete (a folder without the write bit
//!     is enough) and ends the registration all the same,
//!     so the rest would stand with nothing that names it.
//!     Before Git runs,
//!     one record names the folder by path,
//!     device and inode.
//!     After Git,
//!     a folder that still stands
//!     while no registration names it is deleted by the walk that gives this account's folders their write bit.
//!     A command or service killed in between leaves the record,
//!     which the next command finishes.
//!     A removal Git finishes costs one record written and removed,
//!     and no walk of the tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const handed = beforeGitRemoves(commonDir, target);
//! runGitWorktreeRemove();
//! const left = afterGitRemoved(handed); // 'nothing' | 'finished' | { stays: report }
//! ```

/// Import the walk that deletes a folder tree through held directory handles.
/// What:
///     `remove_tree_beneath` is this crate's deletion that follows no link and crosses no device.
/// Why:
///     It is the one deletion that finishes what Git left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeTreeBeneath } from './removingAFolderTreeBelowAHeldParentFolder';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::remove_tree_beneath;
/// Import the identity of a folder.
/// What:
///     `ObjectId` is a device number,
/// an inode number and a birth time;
/// `identity_at` reads it for one name.
/// Why:
///     Only the very folder Git was asked to remove may be deleted,
/// never a later one at its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObjectId, identityAt } from './folderIdentity';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_at,
};
/// Import the opener of a folder by a path that holds no link.
/// What:
///     `open_root` opens a directory and fails when any part of its path is a symbolic link.
/// Why:
///     The walk starts from a held parent folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openRoot } from './openBeneath';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
/// Import the record's reader and the builder of its bytes.
/// What:
///     the record holds the writer's process,
/// one identity and one path,
/// as the records of a destroy do.
/// Why:
///     One format and one reader serve both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DestroyRecord, readRecord, recordBytes, RECORD_LIMIT } from './interruptedDestroy';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::{
    DestroyRecord,
    RECORD_LIMIT,
    read_record,
    record_bytes,
};
/// Import the question whether a record's writer still runs.
/// What:
///     the answer is `true` unless the process named in the record is certainly gone.
/// Why:
///     A removal that is still running is not finished behind its back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ownerMayBeRunning } from './finishesAnInterruptedDestroy';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_an_interrupted_destroy::owner_may_be_running;
/// Import the two questions about registrations.
/// What:
///     `registered_worktree` finds the registration that serves a path;
/// `a_registration_names` finds any that
///     mentions it.
/// Why:
///     A folder is deleted only when neither answers,
/// which is what shows that the removal was allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { registeredWorktree, aRegistrationNames } from './registry';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::{
    a_registration_names,
    registered_worktree,
};
/// Import the leftover-folder records.
/// What:
///     `leftover_work_item` describes a folder for the commit service,
/// identity included.
/// Why:
///     What cannot be deleted now is handed to what already looks after leftover folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { leftoverWorkItem } from './leftoverRecords';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_records::leftover_work_item;
/// Import the notice the next command shows once.
/// What:
///     `record_leftover_stays` writes one sentence about a path for the next command.
/// Why:
///     A removal no person watches is still told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordLeftoverStays } from './leftoverNotices';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_notices::record_leftover_stays;
/// Import the durable proof of a leftover folder.
/// What:
///     `LeftoverProof` names the folder by path and identity.
/// Why:
///     The service only touches a leftover folder a proof names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftoverProof, createProofIfAbsent } from './leftoverProofs';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leftover_proofs::{
    LeftoverProof,
    create_proof_if_absent,
};
/// Import the reader that opens only a plain file.
/// What:
///     `read_plain_file` reads at most a stated number of bytes and follows no link.
/// Why:
///     A record is read with a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainFile } from './plainFile';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// Import the writers of a private folder and a private file.
/// What:
///     `create_private_directory_all` makes a folder only this account may read;
/// `replace_private_file_unsynced`
///     puts a whole file at a name without flushing it.
/// Why:
///     The record is this account's and need not survive a power loss.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createPrivateDirectoryAll, replacePrivateFileUnsynced } from './privateStorage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
/// Import the list of what stood when the removal was allowed.
/// What:
///     `keep_what_stands` writes it and `forget_what_stood` removes it.
/// Why:
///     It is written before the first deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keepWhatStands, forgetWhatStood } from './whatStood';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_stood_when_it_was_allowed::{
    forget_what_stood,
    keep_what_stands,
};
/// Import the warning line.
/// What:
///     `warn` prints one tagged line on standard error.
/// Why:
///     A record that cannot be written is said,
/// and the removal goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warn } from './standardErrorLines';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
/// Import the extension that gives a path's metadata its Unix fields.
/// What:
///     `MetadataExt` adds `blocks()`,
/// the 512-byte blocks a file takes on disk.
/// Why:
///     The person is told how much stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: (await fs.lstat(path)).blocks
/// ```
use std::os::unix::fs::MetadataExt;
/// Import how a forwarded Git ended.
/// What:
///     `ForwardedRun` is the exit status,
/// signal or refusal of one forwarded command.
/// Why:
///     A removal that was finished here ends with success,
/// whatever Git answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ForwardedRun } from './finishedCommand';
/// ```
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// Import the trait that lets `writeln!` write to a stream.
/// What:
///     `Write` is the standard library's interface of everything bytes can be written to.
/// Why:
///     The lines go to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.stderr.write
/// ```
use std::io::Write;
/// Import the two path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned,
/// growable one (the siblings are `&str` and `String`).
/// Why:
///     Records and targets are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The tag of this file's lines.
const TAG: &str = "worktreeRemovalFinishesWhatGitLeft";

/// The folder under the common Git directory that holds one record for each removal Git is carrying out.
const RECORD_FOLDER: &str = "monochromatic-git-policy-cli/removals-handed-to-git";

/// What:
///     one removal that Git is about to carry out.
///     `PathBuf` and not `&Path`:
///     the value outlives the call that
///     made it.
/// Why:
///     What is needed after Git to say whether the folder went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HandedToGit = { record: string; target: string; folder: ObjectId };
/// ```
pub(crate) struct HandedToGit {
    /// The record on disk.
    pub(crate) record: PathBuf,
    /// The folder's path with no link in it.
    pub(crate) target: PathBuf,
    /// Which folder stood there before Git ran.
    pub(crate) folder: ObjectId,
}

/// What:
///     `enum` names the three things a look after Git can find;
///     the last one carries its report.
/// Why:
///     The caller's exit status and words differ between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatGitLeft = 'nothing' | 'finished' | { stays: string };
/// ```
pub(crate) enum WhatGitLeft {
    /// Git removed the folder,
    /// or ended no registration.
    Nothing,
    /// Git left part of the folder and it is deleted now.
    Finished,
    /// Something of the folder cannot be deleted;
    /// the text is what the person reads.
    Stays(String),
}

/// What:
///     `Option<HandedToGit>` is the record,
///     or `None` where there is nothing to remember:
///     no folder,
///     no
///     registration of this repository there,
///     or a record that could not be written.
/// Why:
///     The record is on disk before Git can end the registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beforeGitRemoves(commonDir: string, target: string): HandedToGit | undefined
/// ```
pub(crate) fn before_git_removes(
    common_dir: &Path,
    target: &Path,
) -> Option<HandedToGit> {
    // What:     `?` returns `None` from this function at once when the value before it is `None`; `.ok()` turns a
    //           success-or-error value into that present-or-absent form.
    // Why:      A target that cannot be read is left wholly to Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = realpathOrUndefined(target); if (real === undefined) return undefined;
    // ```
    let real: PathBuf = std::fs::canonicalize(target).ok()?;
    // The folder that holds the target, held open, and the target's own name below it.
    let parent: std::fs::File = open_root(real.parent()?).ok()?;
    let folder: ObjectId = identity_at(&parent, real.file_name()?).ok()?;
    // The registration's own directory names the record, so two removals never share one.
    let registration = registered_worktree(common_dir, real.as_path()).ok()?;
    let record: PathBuf = common_dir
        .join(RECORD_FOLDER)
        .join(registration.id.as_os_str());
    // What:     `&folder` and `real.as_path()` lend the values to the writer without giving them away; `.clone()`
    //           hands it a second copy of the record's path.
    // Why:      The writer only copies their bytes into the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTheRecord(record, folder, real);
    // ```
    if let Err(reason) = write_the_record(record.as_path(), &folder, real.as_path(), None) {
        warn(TAG, format!("a command killed while Git removes {} leaves what Git had not deleted for you to delete: {reason}", real.display()).as_str());
        return None;
    }
    // What:     `Some(..)` is the present form of `Option`.
    // Why:      The caller hands it back after Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { record, target: real, folder };
    // ```
    return Some(HandedToGit {
        record,
        target: real,
        folder,
    });
}

/// What:
///     put the record on disk whole,
///     without asking the disk to flush it.
///     `std::io::Result<()>` is success or the
///     operating system's refusal.
/// Why:
///     A power loss that takes the record costs only the finishing of a folder,
///     so no removal pays two flushes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheRecord(record: string, folder: ObjectId, target: string, owner?: string): void
/// ```
fn write_the_record(
    record: &Path,
    folder: &ObjectId,
    target: &Path,
    owner: Option<&str>,
) -> std::io::Result<()> {
    // What:     the `?` after a call returns its failure from this function at once.
    // Why:      A folder that cannot be made means no record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(record), { recursive: true, mode: 0o700 });
    // ```
    if let Some(parent) = record.parent() {
        create_private_directory_all(parent)?;
    }
    return replace_private_file_unsynced(record, record_bytes(folder, target, owner).as_slice());
}

/// What:
///     look at the folder after Git ran,
///     and delete what Git left where Git ended the registration.
/// Why:
///     Git ends the registration only for a removal it allowed,
///     so from then on what stands in the folder is to go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterGitRemoved(commonDir: string, handed: HandedToGit): WhatGitLeft
/// ```
pub(crate) fn after_git_removed(
    common_dir: &Path,
    handed: &HandedToGit,
) -> WhatGitLeft {
    if !still_the_folder_git_left(common_dir, handed) {
        forget(handed);
        return WhatGitLeft::Nothing;
    }
    // What:     `if let Err(reason) = ..` runs the block only for a failure.
    // Why:      Without the list a later try judges by the record, which keeps more; the deletion now goes on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { keepWhatStands(record, target); } catch (reason) { warn(reason); }
    // ```
    if let Err(reason) = keep_what_stands(handed.record.as_path(), handed.target.as_path()) {
        warn(TAG, format!("what stands in {} could not be listed: {reason}", handed.target.display()).as_str());
    }
    return delete_the_rest(common_dir, handed);
}

/// What:
///     whether the folder that stands at the path is the one Git was asked to remove and no registration names it.
/// Why:
///     Only that folder may be deleted,
///     and only once Git allowed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stillTheFolderGitLeft(commonDir: string, handed: HandedToGit): boolean
/// ```
pub(crate) fn still_the_folder_git_left(
    common_dir: &Path,
    handed: &HandedToGit,
) -> bool {
    let target: &Path = handed.target.as_path();
    // A registration that still names the folder means Git ended nothing: the removal was refused or cut short.
    if registered_worktree(common_dir, target).is_ok() || a_registration_names(common_dir, target) {
        return false;
    }
    // What:     `let .. else` unpacks the two present values or takes the `else` branch, which must leave.
    // Why:      A path with no parent or name is no worktree folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parentPath === undefined || name === undefined) return false;
    // ```
    let (Some(parent_path), Some(name)) = (target.parent(), target.file_name()) else {
        return false;
    };
    let Ok(parent) = open_root(parent_path) else {
        return false;
    };
    // What:     `match` takes the success-or-error value apart: `Ok(found)` carries the identity, and `_` is every
    //           other case.
    // Why:      A folder that is gone, or another folder that took the path, is not this removal's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (identityOrUndefined(parent, name) !== handed.folder) return false;
    // ```
    match identity_at(&parent, name) {
        Ok(found) if found == handed.folder => {}
        _ => return false,
    }
    // A `.git` that is a directory is a repository somebody made there since; a removed worktree has a file.
    return !target.join(".git").is_dir();
}

/// What:
///     delete the folder,
///     hand what cannot be deleted to the leftover folders,
///     and forget the record.
/// Why:
///     The command that ran Git and the finish after a kill end the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteTheRest(commonDir: string, handed: HandedToGit): WhatGitLeft
/// ```
pub(crate) fn delete_the_rest(
    common_dir: &Path,
    handed: &HandedToGit,
) -> WhatGitLeft {
    let target: &Path = handed.target.as_path();
    let (Some(parent_path), Some(name)) = (target.parent(), target.file_name()) else {
        return WhatGitLeft::Nothing;
    };
    let Ok(parent) = open_root(parent_path) else {
        return WhatGitLeft::Nothing;
    };
    let left: WhatGitLeft = match remove_tree_beneath(parent_path, &parent, name, Some(handed.folder)) {
        Ok(_removed_or_absent) => WhatGitLeft::Finished,
        Err(reason) => {
            hand_to_leftover_folders(common_dir, target);
            WhatGitLeft::Stays(what_stays_report(target, reason.as_str()))
        }
    };
    forget(handed);
    return left;
}

/// What:
///     remove the record of one removal and the list beside it.
/// Why:
///     A removal that is done with leaves nothing for a later command to read.
///     A record that cannot be removed is
///     read again,
///     and finds nothing to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forget(handed: HandedToGit): void
/// ```
pub(crate) fn forget(handed: &HandedToGit) {
    let _removed: std::io::Result<()> = std::fs::remove_file(handed.record.as_path());
    forget_what_stood(handed.record.as_path());
}

/// What:
///     write the proof of a leftover folder.
/// Why:
///     The next command queues the commit service's look at each proof it finds and wakes the service,
///     which deletes
///     the folder if what is left is what `main` holds or ignores.
///     Queuing here would leave a record nobody woke for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handToLeftoverFolders(commonDir: string, target: string): void
/// ```
pub(crate) fn hand_to_leftover_folders(
    common_dir: &Path,
    target: &Path,
) {
    // The `.git` file of the ended registration points nowhere, and a leftover folder is one without it.
    if target.join(".git").is_file() {
        let _removed: std::io::Result<()> = std::fs::remove_file(target.join(".git"));
    }
    // What:     `to_str()` answers `None` for a path that is not UTF-8 text.
    // Why:      A leftover record holds text, so such a path is only reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isUtf8(target)) return;
    // ```
    let Some(text) = target.to_str() else {
        return;
    };
    let Some(item) = leftover_work_item(common_dir, text) else {
        return;
    };
    let proof: LeftoverProof = LeftoverProof {
        target: String::from(text),
        identity: item.oid.clone(),
        main: None,
        blocker: None,
    };
    if let Err(reason) = create_proof_if_absent(common_dir, &proof) {
        warn(
            TAG,
            format!("{text} is not handed to the leftover folders: {reason}").as_str(),
        );
    }
}

/// What:
///     the sentence about a folder that stays:
///     where,
///     how large,
///     why,
///     and the command that ends it.
/// Why:
///     The person must be able to act on it without looking anything up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatStaysReport(target: string, reason: string): string
/// ```
fn what_stays_report(
    target: &Path,
    reason: &str,
) -> String {
    let operand: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
        target.as_os_str().as_encoded_bytes(),
    );
    // What:     `format!` builds a new owned `String` with each `{name}` replaced by that value.
    // Why:      One line holds all four facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `... ${target} ... ${bytes} ... ${reason} ... ${operand}`;
    // ```
    return format!(
        "monochromatic-git-policy-cli: the worktree {target} is removed from Git, but {bytes} bytes of its folder \
         cannot be deleted: {reason}. `sudo rm --recursive --one-file-system {operand}` deletes them.",
        target = target.display(),
        bytes = bytes_on_disk_below(target),
    );
}

/// What:
///     add up the disk blocks of everything below `folder`.
///     `u64` and not `usize` or `u32`:
///     a size on disk is a
///     64-bit number on every platform.
/// Why:
///     Only a removal that failed pays this walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bytesOnDiskBelow(folder: string): bigint
/// ```
fn bytes_on_disk_below(folder: &Path) -> u64 {
    let mut total: u64 = 0;
    // What:     `vec![..]` makes a growable list, used here as a work stack in place of recursion.
    // Why:      A deep tree must not deepen the call stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiting = [folder];
    // ```
    let mut waiting: Vec<PathBuf> = vec![folder.to_path_buf()];
    while let Some(path) = waiting.pop() {
        // `symlink_metadata` describes a link itself, so no link is followed out of the folder.
        let Ok(facts) = std::fs::symlink_metadata(path.as_path()) else {
            continue;
        };
        total = total.saturating_add(facts.blocks().saturating_mul(512));
        if !facts.is_dir() {
            continue;
        }
        let Ok(listing) = std::fs::read_dir(path.as_path()) else {
            continue;
        };
        for entry in listing.flatten() {
            waiting.push(entry.path());
        }
    }
    return total;
}

/// What:
///     the records on disk whose writer is gone.
///     `Vec<HandedToGit>` is a growable list of them.
/// Why:
///     A command or a service killed between Git's run and the end of the deletion leaves only its record.
///     A repository with no record pays one failed listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordsAKillLeft(commonDir: string): HandedToGit[]
/// ```
pub(crate) fn records_a_kill_left(common_dir: &Path) -> Vec<HandedToGit> {
    let mut records: Vec<HandedToGit> = Vec::new();
    let Ok(listing) = std::fs::read_dir(common_dir.join(RECORD_FOLDER)) else {
        return records;
    };
    for entry in listing.flatten() {
        let Ok(bytes) = read_plain_file(entry.path().as_path(), RECORD_LIMIT) else {
            continue;
        };
        let Ok(read) = read_record(bytes.as_slice()) else {
            continue;
        };
        // What:     `.as_ref()` lends the text inside the `Option` instead of moving it out.
        // Why:      The question only reads it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ownerMayBeRunning(read.owner)) continue;
        // ```
        if owner_may_be_running(read.owner.as_ref()) {
            continue;
        }
        let record: DestroyRecord = read;
        records.push(HandedToGit {
            record: entry.path(),
            target: record.target,
            folder: record.admin,
        });
    }
    return records;
}

/// What:
///     keep the sentence about a folder that stays for the next command of the repository,
///     which shows it once.
/// Why:
///     The commit service has no terminal to say it on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellWhatStays(commonDir: string, target: string, report: string): void
/// ```
pub(crate) fn tell_what_stays(
    common_dir: &Path,
    target: &Path,
    report: &str,
) {
    if let Err(reason) = record_leftover_stays(common_dir, target, report) {
        warn(
            TAG,
            format!("{report} This could not be kept for the next command: {reason}").as_str(),
        );
    }
}

/// What:
///     run the forwarded removal and then delete what it left.
///     `impl FnOnce() -> ForwardedRun` is a function the
///     caller hands in and this one calls once.
/// Why:
///     Every typed removal that real Git carries out is run through here,
///     so each gets the same ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whileGitRemoves(commonDir: string, target: string, run: () => ForwardedRun): ForwardedRun
/// ```
pub(crate) fn while_git_removes(
    common_dir: &Path,
    target: &Path,
    run: impl FnOnce() -> ForwardedRun,
) -> ForwardedRun {
    let handed: Option<HandedToGit> = before_git_removes(common_dir, target);
    let ran: ForwardedRun = run();
    // What:     `if let Some(found) = ..` runs the block only when the record is there; `else` leaves early.
    // Why:      With nothing recorded there is nothing to look at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (handed === undefined) return ran;
    // ```
    let Some(found) = handed else {
        return ran;
    };
    return match after_git_removed(common_dir, &found) {
        WhatGitLeft::Nothing => ran,
        WhatGitLeft::Finished => {
            let _written = writeln!(
                std::io::stderr(),
                "{}",
                finished_line(found.target.as_path())
            );
            ForwardedRun::Ran(0)
        }
        WhatGitLeft::Stays(report) => {
            let _written = writeln!(std::io::stderr(), "{report}");
            ran
        }
    };
}

/// The line a person reads when this program deleted what Git had left.
pub(crate) fn finished_line(target: &Path) -> String {
    return format!(
        "monochromatic-git-policy-cli: Git stopped before it had deleted the worktree {}; this program deleted the \
         rest, giving its own folders the write permission they lacked.",
        target.display()
    );
}

/// The guards' tests stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_finishes_what_git_left_tests.rs"]
mod tests;
