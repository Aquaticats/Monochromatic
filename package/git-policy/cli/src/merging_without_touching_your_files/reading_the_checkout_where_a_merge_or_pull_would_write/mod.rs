//! Reads what stands at every path a merge or pull would write and stops it,
//! naming every way forward,
//! for a directory,
//! a named pipe,
//! a socket or an untracked or unsaved file it would destroy,
//! opens the editor the merge's message comes from,
//! works the merge out from objects,
//! and writes the record and the merge commit before the checkout moves.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `merge_isolation_a_special_file_the_merge_changes.rs`:
//!   a named pipe,
//!   a socket or a device standing where the merge writes or deletes a path,
//!   which no layer of the carry can hold and which no command may open,
//!   and the sentence that stops the merge before anything is written.
//! - `merge_isolation_editor_words.rs`:
//!   the words of the editor command,
//!   which no shell makes.
//! - `merge_isolation_worktree_entry.rs`:
//!   what stands at one worktree path,
//!   as a merge reads it.
//! - `merge_isolation_carry.rs`:
//!   reading the person's own work in the paths a merge changes:
//!   one capture of every layer.
//! - `merge_isolation_a_directory_the_merge_replaces.rs`:
//!   a directory standing where the merge puts a file,
//!   whether it holds only what the merge deletes,
//!   which no layer of the carry can hold,
//!   and the sentence that stops the merge before anything is written.
//! - `merge_isolation_ignored_paths.rs`:
//!   the ignored untracked files of the person's that stand at the paths a merge writes,
//!   which `git status` never lists.
//! - `merge_isolation_dirty_paths.rs`:
//!   the paths a merge that writes or deletes them would discard.
//! - `merge_isolation_report.rs`:
//!   the refusal findings of an isolated merge.
//! - `merge_isolation_park_conflict.rs`:
//!   the parking of a merge in conflict in the main checkout:
//!   its side ref,
//!   its record with the conflicts and typed branch,
//!   and the line that names where to resolve it.
//! - `merge_isolation_marks_the_status_hides.rs`:
//!   the paths a merge changes whose edit Git's status does not show,
//!   because their index entry carries the `assume-unchanged` or `skip-worktree` mark.
//! - `merge_isolation_open_merge.rs`:
//!   the bounded wait for that merge to conclude.
//! - `merge_isolation_stale_branch_paths_git_answers.rs`:
//!   the Git questions about history,
//!   index,
//!   disk and tree objects that find stale branch paths.
//! - `merge_isolation_stale_branch_paths.rs`:
//!   the paths whose bytes are only an earlier commit's bytes on this branch,
//!   which are no uncommitted change of a person.
//! - `merge_isolation_editor.rs`:
//!   the editor a merge opens for its message when the checkout holds the person's own work:
//!   the file it reads,
//!   the program Git resolves,
//!   and the message that comes back.
//! - `pull_untracked_paths_in_the_way_kept_copies.rs`:
//!   one such file or link copied beside the Git directory,
//!   and the numbered folder a pull's copies go into.
//! - `pull_untracked_paths_in_the_way_kept.rs`:
//!   what a pull kept of the person's untracked files,
//!   and what it could not keep.
//! - `pull_untracked_paths_in_the_way_words.rs`:
//!   the sentences a pull prints about the copies it kept,
//!   and the reset Git's own words offer.
//! - `pull_untracked_paths_in_the_way.rs`:
//!   the untracked files a pull's branch move would overwrite,
//!   kept before the failure is worded,
//!   and the words that name every copy.
//! - `built_files_in_conflict_snapshot.rs`:
//!   the snapshot of a build folder and the paths a task changed.
//! - `built_files_in_conflict_selection.rs`:
//!   which conflicts the builtFiles setting covers and whether a task wrote only its own files.
//! - `built_files_in_conflict_task.rs`:
//!   running the commands of a conflicted built-file rebuild under measured time,
//!   memory and process bounds.
//! - `built_files_in_conflict_folder_checkout.rs`:
//!   the parallel checkout of a merge tree into the build folder.
//! - `built_files_in_conflict_folder_built_file_bytes_and_mode.rs`:
//!   the bytes and Git mode of one built file a merge takes into its tree.
//! - `built_files_in_conflict_folder.rs`:
//!   the separate folder a merge builds in,
//!   its dependency links and its built-file reader.
//! - `built_files_in_conflict.rs`:
//!   rebuilding the built files a merge conflicts on and taking their bytes into the merge tree.
//! - `merge_isolation_merge_tree.rs`:
//!   the merge tree of an isolated merge,
//!   computed from objects,
//!   and the word-level second pass over its conflicts.
//! - `merge_isolation_apply_record.rs`:
//!   what an isolated merge writes before any byte of the checkout changes:
//!   the intent record,
//!   the look at `index.lock`,
//!   and the marker phase a crash control arms.
//! - `merge_isolation_apply_commit.rs`:
//!   the merge commit of an isolated merge,
//!   signed as the options and the settings ask.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_checkout_where_a_merge_or_pull_would_write/index.ts: one `export * from './file'` per module below.
//! ```
/// The paths a merge that writes or deletes them would discard.
pub mod merge_isolation_dirty_paths;

/// The Git questions about history,
/// index,
/// disk and tree objects that find stale branch paths.
pub(crate) mod merge_isolation_stale_branch_paths_git_answers;

/// The paths whose bytes are only an earlier commit's bytes on this branch.
pub mod merge_isolation_stale_branch_paths;

/// What a pull kept of the person's untracked files,
/// and what it could not keep.
pub mod pull_untracked_paths_in_the_way_kept;

/// The sentences a pull prints about the copies it kept,
/// and the reset Git's own words offer.
pub mod pull_untracked_paths_in_the_way_words;

/// The untracked files a pull's branch move would overwrite,
/// kept before the failure is worded,
/// and the words that name every copy.
pub mod pull_untracked_paths_in_the_way;

/// One such file or link copied beside the Git directory,
/// and the numbered folder a pull's copies go into.
pub mod pull_untracked_paths_in_the_way_kept_copies;

/// The refusal findings of an isolated merge.
pub mod merge_isolation_report;

/// The parking of a merge in conflict in the main checkout.
pub mod merge_isolation_park_conflict;

/// Reading the person's own work in the paths a merge changes:
/// what stands at one worktree path,
/// the mode and permission bits Git records for it,
/// and one capture of every layer.
pub mod merge_isolation_carry;

/// What stands at one worktree path,
/// as a merge reads it.
pub mod merge_isolation_worktree_entry;

/// A directory standing where the merge puts a file,
/// which no layer of the carry can hold,
/// and the sentence that stops the merge before anything is written.
pub mod merge_isolation_a_directory_the_merge_replaces;

/// A named pipe,
/// a socket or a device standing where the merge writes or deletes a path,
/// which no layer of the carry can hold and which no command may open,
/// and the sentence that stops the merge before anything is written.
pub mod merge_isolation_a_special_file_the_merge_changes;

/// The paths a merge changes whose edit Git's status does not show,
/// because their index entry carries the `assume-unchanged` or `skip-worktree` mark.
pub mod merge_isolation_marks_the_status_hides;

/// What a merge wrote before any byte of the checkout changed:
/// its intent record,
/// its look at `index.lock`,
/// and the marker phase a crash control arms.
pub mod merge_isolation_apply_record;

/// The merge commit of an isolated merge,
/// signed as the options and the settings ask.
pub mod merge_isolation_apply_commit;

/// The snapshot of a build folder and the paths a task changed.
pub(crate) mod built_files_in_conflict_snapshot;

/// Which conflicts the builtFiles setting covers and whether a task wrote only its own files.
pub(crate) mod built_files_in_conflict_selection;

/// Running the commands of a conflicted built-file rebuild under measured bounds.
pub(crate) mod built_files_in_conflict_task;

/// The parallel checkout of a merge tree into the build folder.
pub(crate) mod built_files_in_conflict_folder_checkout;

/// The bytes and Git mode of one built file a merge takes into its tree.
pub(crate) mod built_files_in_conflict_folder_built_file_bytes_and_mode;

/// The separate folder a merge builds in,
/// its package links from chromapm and its built-file reader.
pub(crate) mod built_files_in_conflict_folder;

/// Rebuilding the built files a merge conflicts on and taking their bytes into the merge tree.
pub(crate) mod built_files_in_conflict;

/// The merge tree of an isolated merge,
/// computed from objects,
/// and the word-level second pass over its conflicts.
pub mod merge_isolation_merge_tree;

/// The bounded wait for the merge another command left open to conclude.
pub mod merge_isolation_open_merge;

/// The ignored untracked files of the person's that stand at the paths a merge writes,
/// which `git status` never lists.
pub mod merge_isolation_ignored_paths;

/// The editor a merge opens for its message when the checkout holds the person's own work:
/// the file it reads,
/// the program Git resolves,
/// and the message that comes back.
pub mod merge_isolation_editor;

/// The words of the editor command,
/// which no shell makes.
pub mod merge_isolation_editor_words;
