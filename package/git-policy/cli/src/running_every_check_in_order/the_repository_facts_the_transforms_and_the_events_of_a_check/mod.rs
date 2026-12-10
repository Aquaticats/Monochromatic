//! Holds the interface through which a check asks real Git for a repository fact, with each fact's own question and reading, and the events a pass produces with the lines and the hints they become, beside the fixed argument transforms of a forwarded command, the rule about changing a file a fix did not select, the loop that repeats a pass until its content settles, and the scripted facts a policy's own control is handed.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `repository_facts_abort_discard_record.rs`:
//!   the record of the commit an abort restores,
//!   read in bounded time from a regular file only,
//!   read beside the reading that asks for it.
//! - `repository_facts_abort_discard_worktree_entries.rs`:
//!   whether the worktree still holds an entry at a path a listing named,
//!   read beside the reading that asks for it.
//! - `repository_facts_the_tree_a_form_writes.rs`:
//!   the tree a forced form writes,
//!   read from one real-Git `git ls-tree` answer,
//!   or the refusal that names the word Git did not read as a tree.
//! - `repository_facts_ignored_files.rs`:
//!   the worktree's ignored files whose paths a revision's tree tracks,
//!   read beside the provider so its interface file stays within its line bound.
//! - `repository_facts_staged_entries.rs`:
//!   the listed paths whose staged content an abort would discard,
//!   read beside the provider so its interface file stays within its line bound.
//! - `repository_facts_abort_discard.rs`:
//!   what one abort form would discard besides the state of the operation it undoes.
//! - `repository_facts_staged_selection.rs`:
//!   what one `git add` selects,
//!   counted from real Git's own listings.
//! - `repository_facts_untracked_files.rs`:
//!   the worktree's untracked files whose paths a revision's tree tracks,
//!   read beside the provider so its interface file stays within its line bound.
//! - `repository_facts_entries_in_the_way.rs`:
//!   the entries a forced form would write over and no repository holds,
//!   read beside the provider so its interface file stays within its line bound.
//! - `repository_facts_the_marks_the_index_hides.rs`:
//!   the tracked entries an index mark hides a change behind,
//!   compared by their bytes with the object the index holds.
//! - `repository_facts_submodules_with_changes.rs`:
//!   the submodules whose own worktree holds tracked changes,
//!   asked in each submodule's own repository,
//!   and the configuration that turns the recursion into them on.
//! - `repository_facts_policies_need.rs`:
//!   lazily fetched repository facts behind one interface,
//!   with the real-Git provider.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_repository_facts_the_transforms_and_the_events_of_a_check/index.ts: one `export * from './file'` per module below.
//! ```
/// Lazily fetched repository facts behind one interface,
///  with the real-Git provider.
pub mod repository_facts_policies_need;

/// What one `git add` selects,
///  counted from real Git's own listings.
pub mod repository_facts_staged_selection;

/// The tree a forced form writes,
///  read from one real-Git `git ls-tree` answer.
pub mod repository_facts_the_tree_a_form_writes;

/// The worktree's ignored files whose paths a revision's tree tracks,
///  read beside the provider so its interface file stays within its line bound.
pub mod repository_facts_ignored_files;

/// The worktree's untracked files whose paths a revision's tree tracks,
///  read beside the provider so its interface file stays within its line bound.
pub mod repository_facts_untracked_files;

/// The entries a forced form would write over and no repository holds,
///  read beside the provider so its interface file stays within its line bound.
pub mod repository_facts_entries_in_the_way;

/// The tracked entries an index mark hides a change behind,
///  compared by their bytes with the object the index holds.
pub mod repository_facts_the_marks_the_index_hides;

/// The submodules whose own worktree holds tracked changes,
///  and the configuration that turns the recursion into them on.
pub mod repository_facts_submodules_with_changes;

/// The listed paths whose staged content an abort would discard,
///  read beside the provider so its interface file stays within its line bound.
pub mod repository_facts_staged_entries;

/// What one abort form would discard besides the state of the operation it undoes.
pub mod repository_facts_abort_discard;

/// The record of the commit an abort restores,
/// read in bounded time from a regular file only,
///  read beside the reading that asks for it.
pub mod repository_facts_abort_discard_record;

/// Whether the worktree still holds an entry at a path a listing named,
///  read beside the reading that asks for it.
pub mod repository_facts_abort_discard_worktree_entries;
