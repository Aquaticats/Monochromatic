//! What:
//! The unfilled-copy records one repository's journal root holds:
//! their names,
//! the record one file holds,
//! and the damage a crash leaves named instead of refused.
//! Why:
//! Every reader of these records asks the same three questions,
//! and one record a crash published before its bytes must never stop a command of the repository;
//! the answers sit below the readers that act on them,
//! so no reader depends on another reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const names = await unfilledNames(root); const copy = await readUnfilled(join(root, names[0]));
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    failure_with_cause,
    raw_failure,
    raw_failure_of,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_private_path::{
    Role,
    assert_private_path,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::js_order;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::UNFILLED_SUFFIX;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::UnfilledCopy;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::decode_unfilled;
use std::path::Path;

/// What:
/// The names of the unfilled-copy records under a repository's journal root,
/// in record-name order.
/// Why:
/// The pending check and the sweep read the same set,
/// in an order that does not depend on the directory's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unfilledNames = (root) => readdir(root).filter((name) => name.endsWith(UNFILLED_SUFFIX)).sort(jsOrder);
/// ```
pub(crate) fn unfilled_names(root: &Path) -> Result<Vec<String>, WorktreeCopyError> {
    // `match` treats an absent root as having no records, and every other failure as fatal.
    let listing = match std::fs::read_dir(root) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(raw_failure(&error)),
    };
    let mut names: Vec<String> = Vec::new();
    for listed in listing {
        let name: String = listed
            .map_err(raw_failure_of)?
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(UNFILLED_SUFFIX) {
            names.push(name);
        }
    }
    names.sort_by(by_record_name);
    return Ok(names);
}

/// What:
/// Order two records by name the way JavaScript's default sort does.
/// Why:
/// Which record is settled or named first must not depend on the directory's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.sort((left, right) => compareJs(left, right))
/// ```
fn by_record_name<Name: AsRef<str>>(
    left: &Name,
    right: &Name,
) -> std::cmp::Ordering {
    return js_order(left.as_ref(), right.as_ref());
}

/// What:
/// The moment the record at this path was written,
/// when the filesystem reports one.
/// Why:
/// One worktree's copy can leave more than one record,
/// and which of them a line about the worktree is made from must be a fact of that copy's own history:
/// a record's name begins with a random identifier,
/// so the moment its file holds is the one the reader has for telling an earlier record from a later one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writtenAt = (path) => statSync(path, { throwIfNoEntry: false })?.mtime;
/// ```
pub(crate) fn written_at(path: &Path) -> Option<std::time::SystemTime> {
    // A record removed by another command while this one reads is one nobody can place in time.
    return std::fs::metadata(path).ok()?.modified().ok();
}

/// What:
/// Whether any worktree is named as one a copy gave up on.
/// Why:
/// The pending check runs before every forwarded command and must not skip the line that names such a worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unfilledRecordsExist = (commonDir) => unfilledNames(journalRoot(commonDir)).length > 0;
/// ```
pub fn unfilled_records_exist(common_dir: &Path) -> Result<bool, WorktreeCopyError> {
    return Ok(!unfilled_names(journal_root(common_dir).as_path())?.is_empty());
}

/// What:
/// One record of a worktree a copy gave up on,
/// or the reason its lines are not one this release writes.
/// Why:
/// The sweep that settles an unreadable record needs that reason for its one line,
/// and every other reader needs only the records it may act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnfilledFile = { kind: 'record'; copy: UnfilledCopy } | { kind: 'unreadable'; reason: string };
/// ```
pub enum UnfilledFile {
    /// A record this release reads.
    Record(UnfilledCopy),
    /// A file at a record's name whose lines are not the record this release writes.
    Unreadable {
        /// What one line says about why it does not read.
        reason: String,
    },
}

/// What:
/// The record one file in the journal root holds,
/// nothing when the file is gone,
/// with the damage a crash leaves named instead of refused.
/// Why:
/// A record is published whole by one rename,
/// so a file at its name that does not decode is the mark of a write a crash cut short;
/// the command that found it moves it aside and goes on (`worktree_copy_unreadable_records`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await unfilledFileReading(path); // undefined when the file is gone
/// ```
pub(crate) fn unfilled_file_reading(
    path: &Path
) -> Result<Option<UnfilledFile>, WorktreeCopyError> {
    assert_private_path(path, Role::JournalFile)?;
    // `match` on the read: a record another command settled while this one looked is nobody's fault.
    let bytes: Vec<u8> = match std::fs::read(path) {
        Ok(read) => read,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            let message: String = format!(
                "monochromatic-git-policy-cli: could not read the record {} of a worktree whose ignored-state copy did not finish.",
                quote(path.to_string_lossy().as_ref())
            );
            return Err(failure_with_cause(message.as_str(), Some(&error)));
        }
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(Some(UnfilledFile::Unreadable {
            reason: String::from("its bytes are not text"),
        }));
    };
    return match decode_unfilled(text.as_str()) {
        Ok(copy) => Ok(Some(UnfilledFile::Record(copy))),
        Err(reason) => Ok(Some(UnfilledFile::Unreadable {
            reason: reason.to_string(),
        })),
    };
}

/// What:
/// The record one file in the journal root holds,
/// nothing when the file is gone or its lines are not this release's,
/// and the failure that keeps a file it may not read.
/// Why:
/// A record that does not decode names no worktree,
/// so a sweep has nothing to act on there;
/// the command that found it settles it first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = await readUnfilled(path); // undefined when gone or unreadable
/// ```
pub(crate) fn read_unfilled(path: &Path) -> Result<Option<UnfilledCopy>, WorktreeCopyError> {
    return match unfilled_file_reading(path)? {
        Some(UnfilledFile::Record(copy)) => Ok(Some(copy)),
        Some(UnfilledFile::Unreadable {
            ..
        })
        | None => Ok(None),
    };
}
