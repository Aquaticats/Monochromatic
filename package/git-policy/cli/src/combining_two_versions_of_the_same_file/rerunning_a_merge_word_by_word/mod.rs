//! Tries again word by word on the files a Git merge left conflicted.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `merge_second_pass_stage_line_places.rs`:
//!   where a run of lines sits in one stage of a file:
//!   the byte offset of a line's text at or after a place,
//!   and the lines counted between two places.
//! - `merge_second_pass_line_regions.rs`:
//!   the line merge Git makes for a conflicted file,
//!   cut into the text it settled and the regions it left.
//! - `merge_second_pass_conflicts.rs`:
//!   the conflicted files of a merge tree and the reading of `git merge-tree` output into conflicts.
//! - `merge_second_pass_git_runner.rs`:
//!   how the word-level second pass starts Git.
//! - `merge_second_pass_git_lines.rs`:
//!   the line merge Git makes for one candidate file,
//!   and the word pass over the regions it leaves.
//! - `merge_second_pass_verdicts.rs`:
//!   the limits a file is merged under,
//!   the reasons a conflicted path is left,
//!   and what became of each path.
//! - `merge_second_pass_objects.rs`:
//!   the blob of a merged file,
//!   the index record that stages it as resolved,
//!   and the tree a merge from objects is carried by.
//! - `merge_second_pass_report.rs`:
//!   the words that list a merged part and the journal entry for a merged file.
//! - `word_level_second_pass.rs`:
//!   the conflicted files a merge left,
//!   which of them the word pass may re-merge,
//!   and the lines that list each merged part.
//! - `merge_second_pass_finish_stops.rs`:
//!   which options make the finish of a stopped operation stop where Git would stop.
//! - `merge_second_pass_finish_words.rs`:
//!   the words a finish reads:
//!   a `branch.<name>.mergeoptions` value split as Git splits it,
//!   the command that ends the operation,
//!   and the message without Git's conflict hint.
//! - `merge_second_pass_finish_nesting.rs`:
//!   how deep one finish may start the next,
//!   and the todo lines that bound it.
//! - `merge_second_pass_finish.rs`:
//!   the finish of a stopped operation,
//!   like a clean run,
//!   after the second pass resolved every conflicted file.
//! - `merge_second_pass_finish_step.rs`:
//!   that finish as a step:
//!   the commit it makes first,
//!   and the rest of the sequence afterwards.
//! - `merge_second_pass_tree_attributes.rs`:
//!   the tree a merge computed from objects reads its `merge` attribute from,
//!   and the attribute source that merge names.
//! - `merge_second_pass_tree.rs`:
//!   the word-level second pass for merges computed from objects,
//!   and the attribute tree those merges read.
//! - `merge_second_pass_message.rs`:
//!   the pass's per-part lines as they enter the message of the commit that carries the merge,
//!   and the message a merge waiting in the checkout leaves for the commit that concludes it.
//! - `merge_second_pass_worktree_words.rs`:
//!   the sentences the word-level second pass ends a stopped operation with.
//! - `merge_second_pass_worktree_watch_index.rs`:
//!   the index `GIT_INDEX_FILE` names,
//!   read through a window to answer whether any entry carries a conflict stage.
//! - `merge_second_pass_worktree_watch.rs`:
//!   the paths a stopped operation had already left unmerged before it ran,
//!   and the conflicts the index holds for the paths it created.
//! - `merge_second_pass_worktree_install.rs`:
//!   the files a forwarded second pass merged,
//!   staged as resolved and written to the worktree.
//! - `merge_second_pass_worktree_unchanged.rs`:
//!   what the word-level second pass will not replace:
//!   a path another command moved while it computed its merge.
//! - `merge_second_pass_worktree_remerge.rs`:
//!   the awaited re-merge of the conflicts a stopped operation created,
//!   and the install of every file no other command moved.
//! - `merge_second_pass_worktree_resolution.rs`:
//!   what a second pass leaves for the caller that ends the operation,
//!   and what the words of a finish that failed read.
//! - `merge_second_pass_worktree.rs`:
//!   the word-level second pass after a forwarded merge,
//!   rebase,
//!   cherry-pick or revert that Git stopped with a conflict.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rerunning_a_merge_word_by_word/index.ts: one `export * from './file'` per module below.
//! ```
/// The limits a file is merged under,
/// the reasons a conflicted path is left,
/// and what became of each path.
pub mod merge_second_pass_verdicts;

/// The blob of a merged file,
/// the index record that stages it as resolved,
/// and the tree a merge from objects is carried by.
pub mod merge_second_pass_objects;

/// The conflicted files a merge left,
/// which of them the word pass may re-merge,
/// and the lines that list each merged part.
pub mod word_level_second_pass;

/// Where a run of lines sits in one stage of a file:
/// the byte offset of a line's text at or after a place,
/// and the lines counted between two places.
pub mod merge_second_pass_stage_line_places;

/// The line merge Git makes for a conflicted file,
/// cut into the text it settled and the regions it
/// left.
pub mod merge_second_pass_line_regions;

/// The line merge Git makes for one candidate file,
/// and the word pass over the regions it leaves.
pub mod merge_second_pass_git_lines;

/// The words that list a merged part and the journal entry for a merged file.
pub mod merge_second_pass_report;

/// The conflicted files of a merge tree and the reading of `git merge-tree` output into conflicts.
pub mod merge_second_pass_conflicts;

/// How the word-level second pass starts Git.
pub mod merge_second_pass_git_runner;

/// The tree a merge computed from objects reads its `merge` attribute from,
/// and the attribute source that merge names.
pub mod merge_second_pass_tree_attributes;

/// The word-level second pass for merges computed from objects,
/// and the attribute tree those merges read.
pub mod merge_second_pass_tree;

/// The pass's per-part lines as they enter the message of the commit that carries the merge,
/// and the message a merge waiting in the checkout leaves for the commit that concludes it.
pub mod merge_second_pass_message;

/// The word-level second pass after a forwarded merge,
/// rebase,
/// cherry-pick or revert that Git stopped with a conflict.
pub mod merge_second_pass_worktree_resolution;

/// The word-level second pass after a forwarded merge,
/// rebase,
/// cherry-pick or revert that Git stopped with a conflict.
pub mod merge_second_pass_worktree;

/// What:
///  The paths a stopped operation had already left unmerged before it ran,
///  the conflicts the index holds for the paths it created,
///  and the windowed read of the index `GIT_INDEX_FILE` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // merge_second_pass_worktree_watch_index.ts: indexHoldsConflictStages(path, format, limit)
/// ```
pub mod merge_second_pass_worktree_watch_index;

/// What:
///  The paths a stopped operation had already left unmerged before it ran,
///  and the conflicts the index holds for the paths it created.
pub mod merge_second_pass_worktree_watch;

/// The awaited re-merge of the conflicts a stopped operation created,
/// and the install of every file no other command moved.
pub mod merge_second_pass_worktree_remerge;

/// The files a forwarded second pass merged,
/// staged as resolved and written to the worktree.
pub mod merge_second_pass_worktree_install;

/// What the word-level second pass will not replace:
/// a path another command moved while it computed its merge.
pub mod merge_second_pass_worktree_unchanged;

/// The sentences the word-level second pass ends a stopped operation with.
pub mod merge_second_pass_worktree_words;

/// The words a finish reads:
/// a `branch.<name>.mergeoptions` value split as Git splits it,
/// the command that ends the operation,
/// and the message without Git's conflict hint.
pub mod merge_second_pass_finish_words;

/// How deep one finish may start the next,
/// and the todo lines that bound it.
pub mod merge_second_pass_finish_nesting;

/// The finish of a stopped operation,
/// like a clean run,
/// after the second pass resolved every conflicted file.
pub mod merge_second_pass_finish;

/// The finish of a stopped operation as a step:
/// the commit it makes first,
/// and the rest of the sequence afterwards.
pub mod merge_second_pass_finish_step;

/// Which options make the finish of a stopped operation stop where Git would stop.
pub mod merge_second_pass_finish_stops;
