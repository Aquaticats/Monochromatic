//! What:
//!  Forgetting one kept-worktree retry record only while it is the record a sweep read.
//! Why:
//!  A sweep reads the records before its candidate pass writes new ones,
//!  and deleting by name would remove a newer statement another sweep or this one wrote for the same worktree.

use super::worktree_landed_kept_retry::{
    decode,
    kept_retry_directory,
    record_name,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "landedKeptRetry";

/// What:
///  Drop the record of one worktree only while the file still holds the record that was read.
/// Why:
///  A sweep reads the records before a candidate pass writes new ones,
///  and deleting by name would remove a newer statement another sweep or this one wrote for the same worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetKeptIfItIsTheRecord(commonDir, recordRead); // rm only when the file still equals recordRead
/// ```
pub(crate) fn forget_kept_if_it_is_the_record(
    common_dir: &Path,
    record_read: &RememberedKept,
) {
    let path: PathBuf =
        kept_retry_directory(common_dir).join(record_name(record_read.worktree.as_path()));
    let Ok(text) = read_plain_text(path.as_path()) else {
        return;
    };
    let Ok(standing) = decode(path.as_path(), text.as_str()) else {
        return;
    };
    if standing != *record_read {
        return;
    }
    match std::fs::remove_file(path.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            debug(
                TAG,
                format!(
                    "the kept-worktree retry record {} cannot be removed ({error})",
                    path.display()
                )
                .as_str(),
            );
        }
    }
}
