//! What:
//!  The edits a tracked file holds under a mark that keeps Git from noticing them.
//! Why:
//!  `git update-index --assume-unchanged` and `--skip-worktree` tell every command of Git to believe the index entry
//!  rather than the file,
//!  so `git status` calls the worktree clean and `git worktree remove` deletes it without a word.
//!  The wrapper's own proof of cleanliness refuses an `assume-unchanged` entry by name and hands the removal to Git,
//!  which cannot see the mark,
//!  and a `skip-worktree` entry that sparse-checkout wrote is no edit at all until its file differs.
//!  An edit to a tracked file is Git work,
//!  and the owner's rule is that no removal destroys it however it is hidden
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
//!  "How far the protection of a worktree being removed reaches").
//!  So the file itself is compared with the blob its index entry names:
//!  the bytes,
//!  not the stat data Git was told to ignore.
//!  The comparison reads the files in process under the attributes Git would apply,
//!  as the copy and conversion paths prove a worktree (`paths_whose_content_differs`),
//!  so a file whose bytes differ is named,
//!  a file that is absent (a sparse checkout's entry) is not an edit here,
//!  and no Git is started when no entry carries either mark.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reasons = hiddenEditsBeneath(context, places, commonDir); // string[], or the reason nothing was proven
//! ```

// What:     `use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::{IndexEntry, parse_index};` imports one parsed index entry and the reader of
//           an index file.
// Why:      The mark and the blob each entry names are read from the worktree's own index.
//
// In TS you'd write (pseudocode):
// ```ts
// import { parseIndex, type IndexEntry } from '../repo_read/repo_read_index';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::{
    IndexEntry,
    parse_index,
};
// What:     `use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::ObjectFormat;` imports the two object-name lengths a repository can have.
// Why:      An index file is written for one of them, and its entries cannot be read without knowing which.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ObjectFormat } from '../repo_read/repo_read_layout';
// ```
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
// What:     `use crate::converting_the_main_checkout::subvolume_index_files::repository_hash_length;` imports the reading of the repository's own
//           object format out of its configuration.
// Why:      The index does not say which format it was written in, and the configuration does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { repositoryHashLength } from '../subvolume/subvolume_index_files';
// ```
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::repository_hash_length;
// What:     `use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::for_context;` imports the environment Git's own
//           attributes are read from.
// Why:      A file's bytes are judged under the attributes Git would apply to it, and the caller's context names them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { for_context } from './worktree_clean_content_attribute_sources';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::for_context;
// What:     `use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{ASSUME_VALID, StatEntry};` imports the bit that marks an
//           `assume-unchanged` entry and the stat fields an index entry records.
// Why:      The bit is one of the two marks, and the walk that compares files with their entries reads the fields.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ASSUME_VALID, type StatEntry } from './worktree_clean_stat_verdicts';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    ASSUME_VALID,
    StatEntry,
};
// What:     `use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;` imports the reader of the stat fields an index file
//           records beside its entries.
// Why:      `parse_index` leaves them out, and the content walk needs one row per parsed entry.
//
// In TS you'd write (pseudocode):
// ```ts
// import { stored_stats } from './worktree_clean_state';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
// What:     `use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk::{ContentTarget, paths_whose_content_differs};` imports the walk that
//           names the files whose bytes are not the ones their index entries name.
// Why:      Its answer is the one question this file asks: which marked entries hold an edit.
//
// In TS you'd write (pseudocode):
// ```ts
// import { paths_whose_content_differs, type ContentTarget } from './worktree_clean_tree_walk';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_tree_walk_by_content::{
    ContentTarget,
    paths_whose_content_differs,
};
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_keeps_git_work::Taken;` imports the list of worktrees a removal takes.
// Why:      A removal of an outer worktree takes the checkouts of the worktrees registered inside it,
//           so their hidden edits are asked about too.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Taken } from './worktree_removal_keeps_git_work';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_keeps_git_work::Taken;
// What:     `use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_source_still_being_filled::UnfinishedCopy;` imports the answer an ordinary add's unfinished copy gives.
// Why:      The branch is read only to tell a copy that is still running from one that was cut off.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { UnfinishedCopy } from './worktree_copy_source_still_being_filled';
// ```
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_source_still_being_filled::UnfinishedCopy;
// What:     `use std::os::unix::fs::MetadataExt;` imports the reading of a file's times from its own metadata.
// Why:      The index file's modification time is what tells the walk whether an entry's stat data can be believed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { statSync } from 'node:fs';
// ```
use std::os::unix::fs::MetadataExt as _;
// What:     `use std::path::Path;` imports the borrowed path type.
// Why:      A worktree and its Git directory are lent to this question, never kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::Path;

/// The extended-flags bit Git uses for a `skip-worktree` entry.
/// Why:
///  The reader keeps a version 3 or 4 entry's extended flags as the number Git wrote,
///  and this bit is the mark itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SKIP_WORKTREE = 0x4000;
/// ```
const SKIP_WORKTREE: u16 = 0x4000;

/// How many edited paths one answer names before it counts the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_PATHS = 3;
/// ```
const SHOWN_PATHS: usize = 3;

/// How many bytes of a worktree's index this reads.
/// Why:
///  An index holds one entry per tracked path,
///  so a file past this bound is not one Git wrote for a repository this program meets:
///  on 2026-11-14 this repository's index held 3,333,744 bytes for about 13,500 tracked paths,
///  and the readers of packed references and of one object stop at 256 MiB as well.
///  A file past the bound keeps the worktree rather than being read whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_LIMIT = 256 * 1024 * 1024;
/// ```
const INDEX_LIMIT: u64 = 256 << 20;

/// How many bytes one object name has when the repository is a SHA-256 one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHA256_HASH_LENGTH = 32;
/// ```
const SHA256_HASH_LENGTH: usize = 32;

/// What:
///  The tracked files of these worktrees whose bytes are not the blob their index entry names,
///  under a mark that keeps Git from noticing,
///  as the sentences a person reads,
///  or the reason that could not be proven.
/// Why:
///  The one question a removal asks about hidden edits,
///  and the same answer serves the sweep,
///  the service's removal and the person's own command.
///  A worktree with no marked entry costs one index read and no Git start,
///  which is the ordinary case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reasons = hiddenEditsBeneath(context, places, commonDir); // string[]; throws the reason
/// ```
///
/// # Errors
///
/// The words for an index or a file this cannot read,
/// which leaves the worktree kept rather than read as clear.
pub(crate) fn hidden_edits_beneath(
    context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    places: &[Taken],
    common_dir: &Path,
) -> Result<Vec<String>, String> {
    let mut said: Vec<String> = Vec::new();
    for one in places {
        let mut edits: Vec<String> =
            hidden_edits_in_one(context, one.root.as_path(), one.admin.as_path(), common_dir)?;
        said.append(&mut edits);
    }
    return Ok(said);
}

/// What:
///  The tracked edits one worktree hides from Git behind a mark,
///  as the sentences a person reads.
/// Why:
///  The worktree's own index says which entries are marked and its files say whether their bytes differ,
///  so this is asked of one worktree at a time and the caller asks it of every worktree the removal takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hiddenEditsInOne(context, worktree, admin, commonDir) // string[]; throws the reason
/// ```
fn hidden_edits_in_one(
    context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    worktree: &Path,
    admin: &Path,
    common_dir: &Path,
) -> Result<Vec<String>, String> {
    // The object format is a setting of the repository, whose configuration a linked worktree keeps in its common Git
    // directory and no copy of its own, so it is read there and never from the worktree's own directory.
    let Some(hash_length) = repository_hash_length(common_dir) else {
        return Err(String::from(
            "the repository configuration cannot be read, so no marked entry can be compared with its file",
        ));
    };
    let format: ObjectFormat = if hash_length == SHA256_HASH_LENGTH {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    // One open file gives both the bytes and the time, so the time belongs to the bytes that were read.
    let index_path: std::path::PathBuf = admin.join("index");
    let index_file: std::fs::File =
        match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::open_regular_file(index_path.as_path()) {
            Ok(opened) => opened,
            Err(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::Missing) => {
                return hidden_edits_of_an_index_that_is_absent(worktree, common_dir);
            }
            Err(refusal) => {
                return Err(format!(
                    "the index of {} cannot be read as one plain file ({}), so no marked entry can be compared with its file",
                    worktree.display(),
                    refusal_words(&refusal)
                ));
            }
        };
    let index_seconds: u32 = match index_file.metadata() {
        Ok(metadata) => metadata.mtime() as u32,
        Err(error) => {
            return Err(format!(
                "the index of {} cannot be examined ({error})",
                worktree.display()
            ));
        }
    };
    let mut bytes: Vec<u8> = Vec::new();
    match std::io::Read::read_to_end(
        &mut std::io::Read::take(index_file, INDEX_LIMIT),
        &mut bytes,
    ) {
        Ok(_) => {}
        Err(error) => {
            return Err(format!(
                "the index of {} cannot be read ({error})",
                worktree.display()
            ));
        }
    }
    let Some(entries) = parse_index(bytes.as_slice(), format) else {
        return Err(format!(
            "the index of {} has a layout this program does not know, so no marked entry can be compared with its file",
            worktree.display()
        ));
    };
    let Some(stats) = stored_stats(bytes.as_slice(), hash_length) else {
        return Err(format!(
            "the index entries of {} have a layout this program does not know",
            worktree.display()
        ));
    };
    let mut marked: Vec<StatEntry> = Vec::new();
    let mut indexed: Vec<IndexEntry> = Vec::new();
    for (stat, entry) in stats.into_iter().zip(entries) {
        if stat.flags & ASSUME_VALID != 0 || entry.extended & SKIP_WORKTREE != 0 {
            marked.push(stat);
            indexed.push(entry);
        }
    }
    if marked.is_empty() {
        return Ok(Vec::new());
    }
    let environment: crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content_attribute_sources::ConversionEnvironment =
        for_context(context);
    let target: ContentTarget<'_> = ContentTarget {
        root: worktree,
        git_dir: admin,
        common_dir,
        environment: &environment,
        format,
    };
    let differing: Vec<Vec<u8>> =
        match paths_whose_content_differs(&target, marked.as_slice(), indexed.as_slice(), index_seconds) {
            Ok(differing) => differing,
            Err(refusal) => {
                return Err(format!(
                    "nothing proves the marked entries of {} hold what their index entries name, so nothing is removed: {}",
                    worktree.display(),
                    refusal.reason
                ));
            }
        };
    let mut said: Vec<String> = Vec::new();
    let mut counted: usize = 0;
    for path in differing {
        counted += 1;
        if said.len() < SHOWN_PATHS {
            said.push(sentence(worktree, path.as_slice()));
        }
    }
    if counted > said.len() {
        said.push(format!(
            "and {} more files whose edits no command of Git sees",
            counted - said.len()
        ));
    }
    return Ok(said);
}

/// What:
///  The hidden edits a worktree whose registration holds no index can hide.
/// Why:
///  An add cut off before its checkout leaves a registered folder holding nothing but its own `.git` file,
///  where no index exists and no tracked entry can carry a hidden edit.
///  The worktree is let go only when its folder holds that one file and its add is no longer at work:
///  any other file keeps it and is named,
///  and a live add claim keeps it untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hiddenEditsOfAnIndexThatIsAbsent(worktree: Path, commonDir: Path): string[];
/// ```
pub(crate) fn hidden_edits_of_an_index_that_is_absent(
    worktree: &Path,
    common_dir: &Path,
) -> Result<Vec<String>, String> {
    // The folder's own entries decide whether it is the underlay an interrupted add leaves, so the listing is sorted
    //  once and every answer below reads that one list.
    let listing: std::fs::ReadDir = match std::fs::read_dir(worktree) {
        Ok(found) => found,
        Err(error) => return Err(folder_listing_failure(worktree, &error)),
    };
    let mut names: Vec<std::ffi::OsString> = Vec::new();
    for listed in listing {
        let entry: std::fs::DirEntry = match listed {
            Ok(found) => found,
            Err(error) => return Err(folder_listing_failure(worktree, &error)),
        };
        names.push(entry.file_name());
    }
    names.sort();
    if names.len() == 1 && names[0].as_os_str() == std::ffi::OsStr::new(".git") {
        let git_entry: std::path::PathBuf = worktree.join(".git");
        let metadata: std::fs::Metadata = match std::fs::symlink_metadata(git_entry.as_path()) {
            Ok(found) => found,
            Err(error) => {
                return Err(format!(
                    "the .git of {} cannot be examined ({error}), so no marked entry can be compared with its file",
                    worktree.display()
                ));
            }
        };
        if metadata.is_file() {
            if let Some(holder) = add_still_at_work(worktree, common_dir)? {
                return Err(format!(
                    "the add of {} is still at work ({holder}), so no marked entry is compared with its file",
                    worktree.display()
                ));
            }
            // What: no index and nothing in the folder but its own `.git` file means no marked entry can exist.
            // Why:  the add was cut off before its checkout, so the removal may go on and the branch stays.
            return Ok(Vec::new());
        }
        return Err(format!(
            "the index of {} cannot be read as one plain file (nothing exists at that name), so no marked entry can be compared with its file, and {} is not its plain .git file",
            worktree.display(),
            git_entry.display()
        ));
    }
    let mut named: String = String::new();
    for name in &names {
        if name.as_os_str() != std::ffi::OsStr::new(".git") {
            named = format!(
                ", and the folder holds {}",
                worktree.join(name.as_os_str()).display()
            );
            break;
        }
    }
    return Err(format!(
        "the index of {} cannot be read as one plain file (nothing exists at that name), so no marked entry can be compared with its file{named}",
        worktree.display()
    ));
}

/// What:
///  Why one folder could not be listed in the missing-index reading,
///  naming the folder and the system's answer.
/// Why:
///  A listing that fails leaves nothing proven about the folder's files,
///  so the same sentence is built in one place for both the folder's own read and an entry's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderListingFailure(worktree: Path, error: Error): string;
/// ```
fn folder_listing_failure(
    worktree: &Path,
    error: &std::io::Error,
) -> String {
    return format!(
        "the folder {} cannot be listed to see what stands in it ({error}), so no marked entry can be compared with its file",
        worktree.display()
    );
}

/// What:
///  The owner that keeps one worktree's add at work,
///  when a live claim stands for its ZFS clone slot or for an ordinary add,
///  or nothing when the add was cut off.
/// Why:
///  A live claim owner may still be writing the checkout,
///  and the wrapper's existing claim liveness rules tell a live add from one cut off before its checkout:
///  the newest generation of the slot's claim is read with the shared liveness check,
///  and the copy records already judge an ordinary add's claim and journal as running or interrupted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addStillAtWork(worktree: Path, commonDir: Path): string | undefined;
/// ```
fn add_still_at_work(
    worktree: &Path,
    common_dir: &Path,
) -> Result<Option<String>, String> {
    if let Ok(slot) =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of(worktree)
    {
        let home: std::path::PathBuf =
            crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(common_dir);
        let prefix: std::ffi::OsString =
            crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix(slot.as_str());
        match crate::converting_the_main_checkout::single_owner_claim::live_owner_of(
            home.as_path(),
            prefix.as_os_str(),
        ) {
            Ok(Some(owner)) => {
                return Ok(Some(format!(
                    "process {} holds the ZFS clone slot's claim in {}",
                    owner.pid,
                    owner.path.display()
                )));
            }
            Ok(None) => {}
            Err(error) => {
                return Err(format!(
                    "whether the ZFS clone slot's add is still at work cannot be decided ({error}), so nothing is removed"
                ));
            }
        }
    }
    let source_root: std::path::PathBuf =
        std::fs::canonicalize(worktree).unwrap_or(worktree.to_path_buf());
    let unfinished = match crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_source_still_being_filled::source_is_still_being_filled(
        common_dir,
        source_root.as_path(),
    ) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "whether an ordinary add of {} is still at work cannot be decided ({}), so nothing is removed",
                worktree.display(),
                error.0
            ));
        }
    };
    if unfinished == Some(UnfinishedCopy::Running) {
        return Ok(Some(String::from(
            "the ordinary add's copy is still running",
        )));
    }
    return Ok(None);
}

/// What:
///  Why an index could not be read,
///  in words a person reads.
/// Why:
///  A named pipe or a device at the name is the state this read must refuse rather than wait on,
///  and a person has to know which of the two happened to them:
///  nothing there is a file Git wrote,
///  while an input-output error is the disk's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalWords(refusal): string;
/// ```
fn refusal_words(
    refusal: &crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal
) -> String {
    return match refusal {
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::Missing => {
            String::from("nothing exists at that name")
        }
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::NotRegular => {
            String::from("it is not a plain file (a named pipe, a device or a directory)")
        }
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::TooLarge => {
            format!("it holds more than {INDEX_LIMIT} bytes")
        }
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::Io(error) => {
            format!("the file system refused the read ({error})")
        }
    };
}

/// What:
///  The sentence for one tracked file whose edit a mark hides.
/// Why:
///  The person decides about their own file,
///  so the sentence names it,
///  says why nothing has seen the edit,
///  and gives the ways forward:
///  commit it,
///  move it,
///  or remove the mark so Git itself refuses the removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sentence(worktree, path) // 'the tracked file base.txt in /a/b is marked ..., and its bytes are not ...'
/// ```
fn sentence(
    worktree: &Path,
    path: &[u8],
) -> String {
    let shown: String = String::from_utf8_lossy(path).into_owned();
    // The worktree the edit is in is named too: a removal of an outer worktree takes the worktrees registered inside it,
    // and a sentence that named only the file left a person looking for it in the directory they typed.
    let inside: String = worktree.display().to_string();
    // The path is quoted where it enters the commands the person copies: a name with a space, a quote, a dollar sign
    // or a line break otherwise turns one of them into another one.
    let quoted: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(path);
    return format!(
        "the tracked file {shown} in {inside} is marked assume-unchanged or skip-worktree, and its bytes are not the \
         ones its index entry names, so no command of Git sees that edit. Commit it, move it somewhere else, or remove \
         the mark (`git update-index --no-assume-unchanged -- {quoted}` or `git update-index --no-skip-worktree -- \
         {quoted}`), and remove the worktree again"
    );
}

/// The controls of this question stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_hidden_edits_tests.rs"]
mod tests;
