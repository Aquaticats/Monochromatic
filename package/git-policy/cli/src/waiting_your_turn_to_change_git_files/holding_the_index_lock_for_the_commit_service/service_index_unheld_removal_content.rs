//! What:
//!  Whether an open index lock carries no service marker and which removable content it holds.
//! Why:
//!  An empty lock keeps its own proof,
//!  while a lock whose content is not a whole index may be removed only where the proof
//!  covers a cut lock too;
//!  a whole index or content this reader cannot judge keeps the lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! removableContent(file, index); // 'empty' | 'not-whole' | undefined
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

/// The removable content an open lock was judged to hold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RemovableIndexContent {
    /// No bytes at all:
    /// the owner's removal of 2026-11-07 covers it.
    Empty,
    /// Bytes that are not a whole index:
    /// a writer died before its last byte.
    NotWholeIndex,
}

/// What:
///  The open lock's removable content,
///  when it carries no service marker and holds either no bytes or content that is not a whole index.
/// Why:
///  A whole index is what a native `git commit --all`,
///  `--only` or with paths keeps in the lock through its editor;
///  the empty lock and the cut lock also differ in which PID-file proofs may remove them.
pub(crate) fn removable_content(
    file: &mut std::fs::File,
    index: &Path,
) -> Option<RemovableIndexContent> {
    if file.seek(SeekFrom::Start(0)).is_err() {
        return None;
    }
    if marker_of_file(file).is_some() {
        return None;
    }
    return match judge_index_at(file, index) {
        IndexContent::Empty => Some(RemovableIndexContent::Empty),
        IndexContent::NotWholeIndex => Some(RemovableIndexContent::NotWholeIndex),
        IndexContent::WholeIndex | IndexContent::Unjudged(_) => None,
    };
}
