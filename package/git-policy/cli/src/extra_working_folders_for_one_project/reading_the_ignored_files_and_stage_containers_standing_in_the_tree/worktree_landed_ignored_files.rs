//! What:
//!  The ignored entries of a worktree whose bytes nothing else in the repository holds.
//! Why:
//!   The sweep removes a worktree by itself,
//!  and every route it has deletes what Git ignores:
//!  the btrfs destroy takes the whole directory,
//!  and Git's own removal deletes the files Git ignores without a word.
//!  The owner's rule is that no command of this program discards a person's data,
//!  so an ignored file the person wrote there after the add must keep the worktree.
//!  Nothing in the worktree says who wrote a file,
//!  and the ignored state the add carried is the source's own,
//!  so the one proof available is that the file stands somewhere else,
//!  in the checkout of the branch the work landed on (`worktree_removal_second_look.rs` chooses it):
//!  a file that checkout holds with the same kind,
//!  mode and bytes is state the repository already has,
//!  and a file it does not hold,
//!  or holds differently,
//!  may be the person's.
//!  A ZFS clone or an ordinary add adds one proof:
//!  a file of the worktree that nothing changed since the add's snapshot stands as the add put it there,
//!  so a differing file or a file the compared checkout no longer holds
//!  is that checkout's change and nobody's work in the worktree
//!  (`an_ignored_file_unchanged_since_a_second.rs`).
//!  Ignored directories are not read:
//!  a build writes them into the worktree alone,
//!  which is the state this sweep exists to give back,
//!  and reading every file below them would cost the whole tree on every merge.
//!  A directory the person made under an ignored name goes with the worktree,
//!  and the removal line says that directories go.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const alone = ignoredEntriesAloneHere(git, worktree, admin, source); // { names, more }
//! ```

use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// Import the files a worktree add set aside into its trash because somebody wrote them.
/// What:
///  `written_trash_files` reads each trash's own manifest and names the entries that may be a writer's.
/// Why:
///  The trash parent is ignored,
/// so Git's list names the whole `.claude/` directory
///  and this look must add the writer's entries itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writtenTrashFiles } from './worktree_landed_ignored_kept_trash_files';
/// ```
use super::worktree_landed_ignored_kept_trash_files::written_trash_files;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::checkout_environment;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source_changed_paths::plain;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_compare_entry_match::{
    ComparesRegularFileBytes,
    entry_matches_through,
};
#[cfg(test)]
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_compare_entry_match::LIVE_REGULAR_FILE_OPENER;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::{
    EntryKind,
    WorktreeCopyEntry,
    retained_mode,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::filesystem_path;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_vanished_entry::lstat_or_absent;
/// Import the question whether a file is as the add put it there.
/// What:
///  `unchanged_since` asks the change times of one file and of the folders above it.
/// Why:
///  A file that differs keeps nothing when this answers yes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unchangedSince } from './an_ignored_file_unchanged_since_a_second';
/// ```
use super::an_ignored_file_unchanged_since_a_second::{AddMoment, unchanged_since};
/// Import the memory of comparisons the service already made.
/// What:
///  `ComparisonMemory` and `RememberedComparisons` remember a pair of files by both identities.
/// Why:
///  A repeated look at an unchanged copied file then opens neither file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComparisonMemory, RememberedComparisons } from './worktree_landed_ignored_file_comparisons';
/// ```
#[cfg(test)]
use super::worktree_landed_ignored_file_comparisons::{
    RememberedComparisons,
};
/// The memory of the comparisons.
#[cfg(test)]
use super::worktree_landed_ignored_file_memory::ComparisonMemory;
/// Import the service's log line.
/// What:
///  `log` writes one line to the commit service's log.
/// Why:
///  A file that differs and keeps nothing is named there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { log } from './service_timing_log_entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The query that names every ignored entry Git sees in one worktree,
///  with each whole ignored directory as one name.
/// Why:
///   The restore of a snapshot asks Git the same question with these words
///  (`worktree_dirty_restore.rs`),
/// so the ignore rules that decide what the sweep may not take are Git's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IGNORED_WORDS = ['ls-files', '--others', '--ignored', '--exclude-standard', '--directory', '--no-empty-directory', '-z'];
/// ```
const IGNORED_WORDS: &[&str] = &[
    "ls-files",
    "--others",
    "--ignored",
    "--exclude-standard",
    "--directory",
    "--no-empty-directory",
    "-z",
];

/// How many names the sentence of a kept worktree shows before it counts the rest.
const SHOWN_NAMES: usize = 3;

/// What:
///  An interface (a `trait`) whose one method answers the second the add of a worktree took its snapshot,
///  or nothing.
/// Why:
///  The pool is asked only when a file differs,
///  and a worktree that is no clone has no such second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheAddsSnapshot { moment(): AddMoment | undefined }
/// ```
pub(crate) trait TheAddsSnapshot {
    /// The second,
    /// in whole seconds since 1970.
    fn second(&self) -> Option<i64>;

    /// What:
    ///  The moment the add finished giving the worktree its bytes,
    ///  or nothing when that cannot be read.
    /// Why:
    ///  A clone's snapshot is given in whole seconds,
    ///  while an ordinary add's record carries nanoseconds;
    ///  a test that states only a second gets that second exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const moment = (second: number | undefined) => second === undefined ? undefined : { second, nanosecond: 0 };
    /// ```
    fn moment(&self) -> Option<AddMoment> {
        let second: i64 = self.second()?;
        return Some(AddMoment::snapshot(second));
    }
}

/// The ignored entries of one worktree that the source does not hold,
/// or holds with other bytes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct AloneHere {
    /// Their names,
    /// as Git listed them,
    /// at most `SHOWN_NAMES` of them.
    pub(crate) shown: Vec<String>,
    /// How many of them there were,
    /// the shown ones included.
    pub(crate) count: usize,
}

impl AloneHere {
    /// Whether the worktree holds any,
    /// so the sweep must keep it.
    pub(crate) fn is_empty(&self) -> bool {
        return self.count == 0;
    }

    /// What:
    ///  The names for a person reading why the worktree stays.
    /// Why:
    ///   A person decides about their own files,
    ///  so the files are named,
    ///  and a list longer than a few is counted rather than printed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// alone.list() // '.env and 2 more'
    /// ```
    pub(crate) fn list(&self) -> String {
        let mut parts: Vec<String> = self.shown.clone();
        let rest: usize = self.count - self.shown.len();
        return match rest {
            0 => parts.join(", "),
            1 => {
                parts.push(String::from("1 more"));
                parts.join(", ")
            }
            _ => {
                parts.push(format!("{rest} more"));
                parts.join(", ")
            }
        };
    }
}

/// What:
///  The ignored entries of `worktree` that `source` does not hold with the same kind,
///  mode and bytes,
/// named as far as a sentence needs them.
///  A file that differs is left out when `snapshot` answers a moment before which nothing changed it.
/// Why:
///   A file the source holds identically came from the add or from the repository,
///  so removing this worktree takes a copy and nothing else;
///  anything else may be the person's and keeps the worktree.
///  The question is asked of Git,
///  so an entry Git does not ignore is never judged here:
///  a tracked modification or an untracked file already makes Git refuse the removal in Git's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ignoredEntriesAloneHere(git, worktree, admin, source, snapshot) // throws the reason
/// ```
///
/// With no `source`,
/// every ignored file and link is alone here.
///
/// ```ts
/// ignoredEntriesAloneHere(git, worktree, admin, undefined, noSnapshot)
/// ```
///
/// # Errors
///
/// The words for a query or a comparison this cannot make,
/// which leaves the worktree kept rather than read as empty.
#[cfg(test)]
pub(crate) fn ignored_entries_alone_here(
    git: &GitContext,
    worktree: &Path,
    admin: &Path,
    source: Option<&Path>,
    // What: `&dyn TheAddsSnapshot` borrows any value that implements the interface.
    // Why:  the look hands a clone's snapshot and a control hands a fixed second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // snapshot: TheAddsSnapshot
    // ```
    snapshot: &dyn TheAddsSnapshot,
) -> Result<AloneHere, String> {
    let comparisons: RememberedComparisons<'_> = RememberedComparisons::new(
        ComparisonMemory::service(),
        worktree,
        &LIVE_REGULAR_FILE_OPENER,
    );
    return ignored_entries_alone_here_through(
        git,
        worktree,
        admin,
        source,
        snapshot,
        &comparisons,
    );
}

/// What:
///  The same question with the regular-file comparison the caller names,
///  so a look can hand in the service's memory and a control one that counts opens.
/// Why:
///  The sweep's memory lives in the service process,
///  and a control proves its reuse through an opener of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ignoredEntriesAloneHereThrough(git, worktree, admin, source, snapshot, comparisons)
/// ```
pub(crate) fn ignored_entries_alone_here_through(
    git: &GitContext,
    worktree: &Path,
    admin: &Path,
    source: Option<&Path>,
    snapshot: &dyn TheAddsSnapshot,
    comparisons: &dyn ComparesRegularFileBytes,
) -> Result<AloneHere, String> {
    let request: GitRequest = GitRequest {
        cwd: worktree.to_path_buf(),
        arguments: IGNORED_WORDS.iter().map(OsString::from).collect(),
        without_prefix: true,
        environment: checkout_environment(admin, worktree),
        ..GitRequest::default()
    };
    let output: GitOutput = match run_git(git, &request) {
        Ok(finished) => finished,
        Err(error) => {
            return Err(format!(
                "the ignored files in {} cannot be asked of Git ({error})",
                worktree.display()
            ));
        }
    };
    if output.code != Some(0) {
        let said: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_owned();
        return Err(format!(
            "Git cannot list the ignored files in {} ({said})",
            worktree.display()
        ));
    }
    let mut alone: AloneHere = AloneHere::default();
    for name in output
        .stdout
        .split(crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte)
    {
        if name.is_empty() {
            continue;
        }
        match alone_in_the_worktree(worktree, source, snapshot, name, comparisons) {
            Ok(true) => {
                alone.count += 1;
                if alone.shown.len() < SHOWN_NAMES {
                    alone
                        .shown
                        .push(plain(String::from_utf8_lossy(name).as_ref()));
                }
            }
            Ok(false) => {}
            Err(reason) => return Err(reason),
        }
    }
    let written: Vec<String> = written_trash_files(worktree)?;
    for name in written {
        alone.count += 1;
        if alone.shown.len() < SHOWN_NAMES {
            alone.shown.push(name);
        }
    }
    return Ok(alone);
}

/// What:
///  Whether one listed ignored entry is state `source` does not hold identically.
/// Why:
///   Directories are the build state the sweep gives back and are never read;
///  a file or a link is compared with the source by kind,
///  mode and bytes,
///  and an entry that went away while it was read has nothing left to lose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aloneInTheWorktree(worktree, source, snapshot, name) // boolean, or the reason
/// ```
fn alone_in_the_worktree(
    worktree: &Path,
    source: Option<&Path>,
    snapshot: &dyn TheAddsSnapshot,
    name: &[u8],
    comparisons: &dyn ComparesRegularFileBytes,
) -> Result<bool, String> {
    // The listing names a whole ignored directory with the separator that ends it, which names no entry of its own.
    let entry_name: &[u8] = name.strip_suffix(b"/").unwrap_or(name);
    let inside: PathBuf = match filesystem_path(worktree, entry_name) {
        Ok(inside) => inside,
        Err(error) => {
            return Err(format!(
                "{} names no path this program can read ({})",
                String::from_utf8_lossy(entry_name),
                error.0
            ));
        }
    };
    let here = match lstat_or_absent(inside.as_path()) {
        Ok(Some(metadata)) => metadata,
        Ok(None) => return Ok(false),
        Err(error) => {
            return Err(format!(
                "the ignored entry {} cannot be read ({})",
                String::from_utf8_lossy(entry_name),
                error.0
            ));
        }
    };
    if here.is_dir() {
        return Ok(false);
    }
    let kind: EntryKind = if here.file_type().is_symlink() {
        EntryKind::Symlink
    } else if here.is_file() {
        EntryKind::File
    } else {
        // A socket, a FIFO or a device node holds no bytes a removal can lose.
        return Ok(false);
    };
    let entry: WorktreeCopyEntry = WorktreeCopyEntry {
        kind,
        mode: retained_mode(&here),
        relative_path: entry_name.to_vec(),
    };
    // What: `let Some(folder) = source else` takes the folder out, or answers at once when there is none.
    // Why:  with nowhere to compare, every file and link listed here would be lost with the worktree.
    let Some(folder) = source else {
        return Ok(true);
    };
    match entry_matches_through(worktree, folder, &entry, None, comparisons) {
        Ok(true) => return Ok(false),
        Ok(false) => {}
        Err(error) => {
            return Err(format!(
                "the ignored entry {} cannot be compared with {} ({})",
                String::from_utf8_lossy(entry_name),
                folder.display(),
                error.0
            ));
        }
    }
    // What: `let Some(moment) = .. else` takes the moment out, or answers at once when there is none.
    // Why:  with no moment to date the file against, a difference keeps the worktree.
    let Some(moment) = snapshot.moment() else {
        return Ok(true);
    };
    if !unchanged_since(worktree, inside.as_path(), moment) {
        return Ok(true);
    }
    // `format!` builds the line; `display()` turns a path into printable text.
    let sentence: String = if holds_the_same_kind_of_entry(folder, entry_name, kind) {
        format!(
            "{} differs from the one in {} and was not changed in the worktree {} since the add, so it keeps nothing",
            String::from_utf8_lossy(entry_name),
            folder.display(),
            worktree.display()
        )
    } else {
        format!(
            "{} has no such file in {} and was not changed in the worktree {} since the add, so it keeps nothing",
            String::from_utf8_lossy(entry_name),
            folder.display(),
            worktree.display()
        )
    };
    log(sentence.as_str());
    return Ok(false);
}

/// What:
///  Whether `folder` holds an entry of the same kind as `kind` at `entry_name`.
/// Why:
///  The journal names a file the compared checkout lacks as absent there,
///  and names one it holds with other bytes as differing from it.
fn holds_the_same_kind_of_entry(
    folder: &Path,
    entry_name: &[u8],
    kind: EntryKind,
) -> bool {
    let Ok(there) = filesystem_path(folder, entry_name) else {
        return false;
    };
    let Ok(Some(metadata)) = lstat_or_absent(there.as_path()) else {
        return false;
    };
    return match kind {
        EntryKind::File => metadata.is_file(),
        EntryKind::Symlink => metadata.file_type().is_symlink(),
        EntryKind::Directory => false,
    };
}

/// The controls of this question stay out of the release executable.
#[cfg(test)]
#[path = "worktree_landed_ignored_files_tests.rs"]
mod tests;

/// Controls for the files an add set aside into a kept trash stay with the ignored-file look.
#[cfg(test)]
#[path = "worktree_landed_ignored_kept_trash_tests.rs"]
mod kept_trash_tests;
