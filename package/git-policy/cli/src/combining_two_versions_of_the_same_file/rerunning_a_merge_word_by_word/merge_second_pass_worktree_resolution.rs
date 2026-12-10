//! What:
//!  What a second pass leaves for the caller that ends the operation:
//!  the finish to run,
//!  and what the words of a finish that failed read.
//! Why:
//!   The pass itself reads the index and re-merges the conflicts
//!  (`merge_second_pass_worktree.rs`);
//!  the commands that end the operation are the top level's to run,
//!  so what follows them is a value of its own here
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Resolution = { nothing: true } | { handed: UnfinishedOperation };
//! ```

/// The paths an index lists as conflicted,
/// and the command that ends a stopped operation.
use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::operation_in_progress::conflicted_paths;
/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The tag this folder's diagnostics carry.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_remerge::TAG;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_watch::index_entries;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_worktree_words::{
    ending_command,
    unfinished_words,
};
/// The repository layout,
/// whose index is read again once a finish answered.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
/// The bytes of a path as text a message may name.
use crate::safe_file_saving::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text;
use std::io::Write;

/// What:
///  What a second pass leaves for the caller that ends the operation.
/// Why:
///   The pass either changed nothing this caller must end,
///   or planned a finish whose commands only the top level runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Resolution = { nothing: true } | { handed: UnfinishedOperation };
/// ```
pub(crate) enum Resolution {
    /// Nothing more follows,
    /// and what the pass said is the whole of its account.
    Nothing,
    /// The operation is ended by a finish,
    /// which hands its commands up.
    Handed(Box<UnfinishedOperation>),
}

/// What:
///  The finish of a stopped operation,
///  and what the words of a finish that failed read.
/// Why:
///   A commit that fails leaves the operation stopped,
///   and the person must be told what the index holds now and how to go on,
///   which is a read of the index after the finish answered,
///   never before it ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnfinishedOperation = { finishing: Finishing; listed: string; operation: string; layout: RepoLayout };
/// ```
pub(crate) struct UnfinishedOperation {
    /// The finish that ends the operation.
    pub(crate) finishing: Box<crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_step::Finishing>,
    /// What the words of a failed finish read,
    /// kept from the pass's own frame.
    pub(crate) left: WhatAFailedFinishLeft,
}

/// What:
///  What the words of a finish that failed read.
/// Why:
///   Those words list what the pass staged,
///   name the operation,
///   and read the index again once the finish answered,
///  so the three travel with the finish until it does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatAFailedFinishLeft = { listed: string; operation: string; layout: RepoLayout };
/// ```
pub(crate) struct WhatAFailedFinishLeft {
    /// The paths the second pass staged,
    /// which the words of a failed finish list.
    pub(crate) listed: String,
    /// The operation's own name,
    /// which those words begin with.
    pub(crate) operation: String,
    /// The repository layout,
    /// whose index is read again once the finish answered.
    pub(crate) layout: RepoLayout,
}

/// What:
///  The words a finish that failed adds:
///  what the index holds now,
///  and the command that ends the operation.
/// Why:
///   The ending step's words are its own,
///   and the merge changed before it ran,
///   so the person must be told what the index holds now;
///   an index that cannot be read again is not a clean one,
///   so the line says the state could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWordsOfAFailedFinish(unfinished, ended, stderr): void
/// ```
pub(crate) fn the_words_of_a_failed_finish(
    left: &WhatAFailedFinishLeft,
    ended: i32,
    stderr: &mut dyn Write,
) {
    if ended == 0 {
        return;
    }
    let mut conflicted_now: Option<Vec<String>> = None;
    if let Some(entries_after) = index_entries(&left.layout) {
        let mut left_now: Vec<String> = Vec::new();
        for path in conflicted_paths(entries_after.as_slice()) {
            left_now.push(path_message_text(path.as_slice()));
        }
        conflicted_now = Some(left_now);
    }
    let ending: &'static str =
        ending_command(left.layout.git_dir.as_path(), left.operation.as_str());
    let after: String = format!(
        "{}\n",
        unfinished_words(
            left.operation.as_str(),
            left.listed.as_str(),
            conflicted_now.as_deref(),
            ending
        )
    );
    if let Err(error) = stderr.write_all(after.as_bytes()) {
        debug(
            TAG,
            format!("standard error did not take the line about the unfinished operation: {error}")
                .as_str(),
        );
    }
}
