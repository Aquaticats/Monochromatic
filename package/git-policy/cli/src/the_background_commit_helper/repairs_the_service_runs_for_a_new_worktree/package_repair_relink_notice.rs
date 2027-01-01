//! What:
//!  The notice a relink leaves for the person when the commit service gives the record up,
//!  and the lines a later command in that worktree shows of it.
//! Why:
//!  The relinking runs in the service,
//!  after the command that added the worktree returned,
//!  so a command that never finishes the job has nothing attached to it that could say so.
//!  A work record that reached `failed` is scanned by nothing:
//!  without a notice the person keeps a worktree whose package links name the checkout it was copied from,
//!  and learns of it only when a tool fails in it.
//!  The notice holds what the last try failed with,
//!  which only the round that ran the tool saw (`package_repair_relink_failure.rs`),
//!  and the commands the record asked for,
//!  so the person reads why the wrapper stopped and what is left to do about it.
//!  It is a plain file in the relinked worktree's own Git directory,
//!  so a command in that worktree reads one directory and finds nothing when nothing was given up,
//!  and no command in another worktree answers for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recordGivenUp(gitDir, worktree, tools); for (const line of takeNotices(gitDir)) stderr.write(line + '\n');
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::GIT_FILE_LIMIT;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// Import the one test of the staging name the notice's writer fills beside it.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::is_a_staging_name;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::{
    RelinkEntry,
    decode,
};
/// Import the directory a notice waits in,
/// and the words of one notice,
/// which the library the split gives the repair owns.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_words::{
    NOTICE_DIRECTORY,
    words_for,
};
/// Import the wrapper's own command for chromapm.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::the_commands_a_repair_prints::MANUAL_COMMAND;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The Git directory of `worktree`:
///  `.git` itself when it is a directory,
///  else the path its pointer names,
///  so a notice is written where a command run in that worktree reads it.
/// Why:
///   The work records live in the Git directory of the worktree whose command added the new one,
///   and a notice written there is shown by the next command in that worktree
///   about worktrees the person may never enter.
///   The pointer of a removed worktree does not resolve,
///   and then nothing will run in it again and nothing is owed.
///   The pointer is read the way every other `.git` reader of this crate reads one:
///   the open takes the type from the handle,
///  without following a link and without waiting,
///   and a file past `GIT_FILE_LIMIT` is refused rather than read into this process's memory.
///   A pointer is one line,
///  and a give-up pass may not be the thing that exhausts the host
///   (a 2 GiB pointer file was read whole before this:
///  523 MB peak and the rest in swap).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitDir = (worktree) => stat(join(worktree, '.git')).isDirectory() ? join(worktree, '.git') : parsePointer(readPlainFile(join(worktree, '.git'), GIT_FILE_LIMIT));
/// ```
pub fn git_dir_of_a_worktree(worktree: &Path) -> Option<PathBuf> {
    let pointer: PathBuf = worktree.join(".git");
    // A stat opens nothing, so a pipe or a link at the name cannot hold it.
    let Ok(found) = std::fs::metadata(pointer.as_path()) else {
        return None;
    };
    if found.is_dir() {
        return Some(pointer);
    }
    // A name that is not a plain file, a link, and a file past the bound are all nothing this may write in.
    let bytes: Vec<u8> = read_plain_file(pointer.as_path(), GIT_FILE_LIMIT).ok()?;
    // Git's own rule for the pointer (`git_directory_of_a_pointer_file`): the eight bytes `gitdir: `, then everything
    //  before the last carriage return or line feed, so a directory whose name ends in a space is that directory.
    return crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_git_directory_a_pointer_file_names::git_directory_of_a_pointer_file::directory_named_by(
        worktree,
        bytes.as_slice(),
    );
}

/// What:
///  Where the words about `worktree` go,
///  when this repository can prove that the worktree at that path is the one the record is about:
///  its own Git directory.
///  Nothing when it cannot be proved,
///  and then the caller writes in the directory the record was drained from.
/// Why:
///   The pointer alone proves nothing:
///   an interrupted removal leaves a checkout whose pointer names a directory that is gone,
///   and a notice written into a directory made again there is one no command in that checkout can read
///   (Git refuses the worktree:
///  `gitfile does not point to a valid repository`).
///   The registration's own `gitdir` and `commondir` back-links are what a working Git directory of this repository
///   holds,
///  so the words go where a command reads them or somewhere the caller can be sure of.
///   A registration made after the record was queued is another worktree at the same path:
///   the administrative directory is named after the path,
///   so a later worktree would otherwise show words about an earlier one,
///   and the moment the record carries is the only thing that tells them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = (drain, worktree, queuedAt) => { const admin = gitDirOf(worktree); const proved = registrationOf(commonDirOf(drain), worktree); return admin && proved && sameFile(admin, proved) && mtime(join(worktree, '.git')) <= instantOf(queuedAt) ? proved : undefined; };
/// ```
pub fn notice_target_of_a_worktree(
    drain_git_dir: &Path,
    worktree: &Path,
    queued_at: &str,
) -> Option<PathBuf> {
    let named: PathBuf = git_dir_of_a_worktree(worktree)?;
    // The registration proves the directory is a worktree of this repository, at this path, with the back-links a
    //  working Git directory of it holds.
    let common: PathBuf =
        crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of(drain_git_dir);
    let proved: PathBuf =
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::registration_of(common.as_path(), worktree)
            .ok()?;
    if std::fs::canonicalize(named.as_path()).ok().as_deref() != Some(proved.as_path()) {
        return None;
    }
    // A registration made after the record was queued is a worktree added at that path later. Both moments are
    //  compared in milliseconds, which is the resolution a record's `created` is written with: a `.git` written in the
    //  same millisecond as the record that names it is this worktree's, and a file's own moment is finer than that.
    let registered: std::time::SystemTime = std::fs::symlink_metadata(worktree.join(".git"))
        .ok()?
        .modified()
        .ok()?;
    let queued: std::time::SystemTime = crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso(queued_at)?;
    if milliseconds_of(registered) > milliseconds_of(queued) {
        return None;
    }
    return Some(proved);
}

/// What:
///  `moment` in whole milliseconds since the Unix epoch,
///  the resolution a record's own stamp is written with.
/// Why:
///   A file's moment is finer than a millisecond,
///  so comparing the two as they are would call a `.git` written inside
///   the record's own millisecond a later registration and hold the words back from the worktree they are about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const millis = (moment) => Math.floor(moment.getTime());
/// ```
fn milliseconds_of(moment: std::time::SystemTime) -> u128 {
    return moment
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
}

/// What:
///  Write the notice one given-up record leaves,
///  named after the record,
///  replacing any words an earlier telling of that record left.
/// Why:
///   The record is gone from the queue by the time the person reads the notice,
///   so the name it leaves has to be one a command can show and remove without knowing the record.
///   A pass killed between the words and the move to `failed` is told again by the next pass
///   (`work_item_recovery.rs`),
///   and the record's reason is kept until it is in `failed`,
///   so the second telling words exactly what the first did:
///   the same bytes over the same name,
///   which a command either reads whole or finds replaced.
///   Words that could not replace the first would hold the record unsettled for ever,
///   because the recovery settles nothing while the person cannot be told.
///   A Git directory that is not there refuses them,
///   rather than being made again for them:
///  a directory made again is one no command in the worktree reads,
///   and the caller has somewhere a command does read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = (gitDir, id, text) => { mkdir(noticeDirectory(gitDir)); replaceFile(join(noticeDirectory(gitDir), id), text) };
/// ```
pub fn record_notice(
    git_dir: &Path,
    id: &str,
    text: &str,
) -> Result<(), String> {
    // The words never bring a Git directory into being: a directory that is not there is no place a command in that
    //  worktree reads, and making one again is how a notice came to land where Git refuses the worktree
    //  (`fatal: gitfile does not point to a valid repository`). The caller writes where it knows a command reads.
    if !git_dir.is_dir() {
        return Err(format!(
            "{} is no directory that exists, so no command there would read words written in it",
            git_dir.display()
        ));
    }
    let directory: PathBuf = git_dir.join(NOTICE_DIRECTORY);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "the notice directory {} could not be made ({error})",
            directory.display()
        ));
    }
    let path: PathBuf = directory.join(id);
    return match replace_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the notice {} could not be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  The notices this worktree's Git directory holds,
///  each removed after it was read,
///  so the person is told once,
///  and never a staging file a writer is still filling beside one.
/// Why:
///   A notice is worded already,
///   so showing it is one read of each file;
///   a file that cannot be read is left for the next command rather than lost.
///  `record_notice` stages a notice's bytes in a file beside it,
/// through `replace_private_file_unsynced`,
/// so a name the maker's own test accepts is a file another command has not published yet:
/// reading it would show half a notice,
/// and removing it would lose the notice whole.
/// A file of any other shape is read and removed exactly as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const take = (gitDir) => readdir(join(gitDir, NOTICE_DIRECTORY)).filter((name) => !isStagingName(name)).flatMap((name) => { const text = readFile(...); unlink(...); return [text] });
/// ```
pub fn take_notices(git_dir: &Path) -> Vec<String> {
    let directory: PathBuf = git_dir.join(NOTICE_DIRECTORY);
    let Ok(names) = std::fs::read_dir(directory.as_path()) else {
        return Vec::new();
    };
    let mut lines: Vec<String> = Vec::new();
    for name in names.flatten() {
        // A name that is not text is no staging name this crate makes,
        // and a staging name is another command's file.
        let is_staging: bool = match name.file_name().to_str() {
            Some(text) => is_a_staging_name(text),
            None => false,
        };
        if is_staging {
            continue;
        }
        let path: PathBuf = name.path();
        // A notice that is a named pipe answers as unreadable at once, where a plain read would wait for a writer.
        let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path.as_path()) else {
            continue;
        };
        // The read is what the person is owed; a notice that cannot be removed is shown again rather than lost.
        let _removed = std::fs::remove_file(path.as_path());
        lines.push(text);
    }
    return lines;
}

/// What:
///  The one line a person reads when chromapm could not make a new worktree's packages right.
/// Why:
///  It names the reason and the wrapper's own chromapm command,
///  so the line is shown once in that worktree.
///
pub(crate) fn the_unrepaired_package_state_line(
    root: &Path,
    reason: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: {reason}; the package state of {} was not repaired. Run `{MANUAL_COMMAND}` (or `chromapm install --frozen-lockfile --folder {}`) to make it right.",
        root.display(),
        root.display()
    );
}

/// What:
///  The notice a record of this kind leaves when it is given up on,
///  or nothing when the record is of another kind or its payload cannot be read.
/// Why:
///   The words name the tools the record asked for,
///   which only the payload knows,
///   and a record whose payload cannot be read names no command;
///   the service's journal line about that record is then the person's only word,
///   and it says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noticeFor = (item) => item.kind === 'relink' && decode(item.parent) ? wordsFor(item.repository, decode(item.parent), MAX_TRIES, recall(item.gitDir, item.id)) : undefined;
/// ```
pub fn notice_for_given_up(
    item: &crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem,
    tries_the_record_allows: u32,
) -> Option<String> {
    if item.kind != crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Relink {
        return None;
    }
    let entry: RelinkEntry = match decode(item.parent.as_str()) {
        Ok(decoded) => decoded,
        Err(_unreadable) => return None,
    };
    let last_failure: Option<String> = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_failure::recall(
        item.git_dir.as_path(),
        item.id().as_str(),
    );
    if entry.tools.is_empty() && entry.same_allowance_as.is_some() {
        return Some(the_unrepaired_package_state_line(
            item.repository.as_path(),
            last_failure
                .as_deref()
                .unwrap_or("the commit service gave up before the install answered"),
        ));
    }
    return Some(words_for(
        item.repository.as_path(),
        entry.tools.as_slice(),
        tries_the_record_allows,
        last_failure.as_deref(),
    ));
}

/// Notice controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_relink_notice_tests.rs"]
mod tests;
