//! What:
//!  Whether an open index lock carries no service marker and its content may be removed.
//! Why:
//!  An empty lock or one whose content is not a whole index may be removed on the proof,
//!  while a whole index or content this reader cannot judge keeps the lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! lockContentIsRemovable(file, index); // true for empty or not-whole, false for whole or unjudged
//! ```

use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::whole_index_judged_from_the_file::{
    IndexContent,
    judge_index_at,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_of_file;
use std::io::{
    Seek,
    SeekFrom,
};
use std::path::Path;

/// What:
///  Whether the open lock carries no service marker and its content may be removed:
///  empty,
///  or content that is not a whole index.
/// Why:
///  A whole index is what a native `git commit --all`,
///  `--only` or with paths keeps in the lock through its editor,
///  and content whose index cannot be judged keeps the lock as it did before.
pub(crate) fn lock_content_is_removable(
    file: &mut std::fs::File,
    index: &Path,
) -> bool {
    if file.seek(SeekFrom::Start(0)).is_err() {
        return false;
    }
    if marker_of_file(file).is_some() {
        return false;
    }
    return match judge_index_at(file, index) {
        IndexContent::Empty | IndexContent::NotWholeIndex => true,
        IndexContent::WholeIndex | IndexContent::Unjudged(_) => false,
    };
}
