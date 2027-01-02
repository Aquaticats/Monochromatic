//! Holds the interface through which a check asks real Git for a repository fact,
//! with each fact's own question and reading,
//! and the events a pass produces with the lines and the hints they become,
//! beside the fixed argument transforms of a forwarded command,
//! the rule about changing a file a fix did not select,
//! the loop that repeats a pass until its content settles,
//! and the scripted facts a policy's own control is handed.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `hints_after_a_finding.rs`:
//!   the intent-guessing hint that follows a finding,
//!   an engine failure or a notice.
//! - `may_a_fix_change_an_unselected_file.rs`:
//!   whether a commit or a direct fix may change a tracked file it did not select,
//!   and the sentences it refuses with.
//! - `repeating_a_pass_until_it_settles.rs`:
//!   the bounded loop that repeats a pass after corrections changed candidate content.
//! - `repository_facts_abort_discard_record.rs`:
//!   the record of the commit an abort restores,
//!   read in bounded time from a regular file only,
//!   read beside the reading that asks for it.
//! - `repository_facts_abort_discard_worktree_entries.rs`:
//!   whether the worktree still holds an entry at a path a listing named,
//!   read beside the reading that asks for it.
//! - `repository_facts_abort_discard_rerere_listings.rs`:
//!   the unmerged paths,
//!   the recorded conflict ids and the cache entries the rerere comparison reads.
//! - `repository_facts_abort_discard_rerere.rs`:
//!   which paths hold exactly the postimage a recorded rerere resolution put there,
//!   applied to the recorded conflict by Git in a private Git directory.
//! - `repository_facts_staged_entries.rs`:
//!   the listed paths whose staged content an abort would discard,
//!   read beside the provider so its interface file stays within its line bound.
//! - `repository_facts_abort_discard_second_pass.rs`:
//!   the paths whose standing difference from Git's recorded conflict result is the word pass's own resolution.
//! - `repository_facts_abort_discard.rs`:
//!   what one abort form would discard besides the state of the operation it undoes.
//! - `repository_facts_staged_selection.rs`:
//!   what one `git add` selects,
//!   counted from real Git's own listings.
//! - `repository_facts_the_marks_the_index_hides_worktree_file.rs`:
//!   whether the worktree holds other bytes,
//!   a different link target or another executable bit than the entry an index mark hides,
//!   and the path and failure helpers the listing's readers share.
//! - `repository_facts_the_marks_the_index_hides.rs`:
//!   the tracked entries an index mark hides a change behind,
//!   compared by their bytes and executable bit with what the index holds.
//! - `repository_facts_submodules_with_changes.rs`:
//!   the submodules whose own worktree holds tracked changes,
//!   asked in each submodule's own repository,
//!   and the configuration that turns the recursion into them on.
//! - `repository_facts_the_remote_branch_a_checkout_guesses.rs`:
//!   whether a repository leaves a remote branch to be guessed,
//!   and the remote-tracking ref a checkout or switch would create.
//! - `repository_facts_the_tree_word_object_queries.rs`:
//!   the Git object questions one tree-word resolution asks,
//!   from a word's object id and kind to the paths of its tree.
//! - `repository_facts_the_tree_word_resolution.rs`:
//!   the tree a forced form writes when its revision word is resolved as its own Git command resolves it.
//! - `repository_facts_written_places.rs`:
//!   the place one written path names inside or outside the worktree,
//!   and the entries standing outside that a form would overwrite.
//! - `repository_facts_entries_in_the_way.rs`:
//!   the entries a forced form would write over and no repository holds,
//!   read beside the provider so its interface file stays within its line bound.
//! - `repository_facts_ignored_files.rs`:
//!   the worktree's ignored files whose paths a revision's tree tracks,
//!   read beside the provider so its interface file stays within its line bound.
//! - `repository_facts_untracked_files.rs`:
//!   the worktree's untracked files whose paths a revision's tree tracks,
//!   read beside the provider so its interface file stays within its line bound.
//! - `repository_facts_policies_need_remote_and_tool_facts.rs`:
//!   the real-Git provider's branch,
//!   index,
//!   stash,
//!   dirty-worktree and clean questions.
//! - `repository_facts_policies_need.rs`:
//!   lazily fetched repository facts behind one interface,
//!   with the real-Git provider.
//! - `repository_path_in_an_event.rs`:
//!   a pathname as events report it:
//!   text,
//!   plus base64 `pathBytes` when it is not UTF-8.
//! - `policy_events_kinds.rs`:
//!   the kinds of event one policy pass produces,
//!   their fields and the hints they carry.
//! - `events_of_a_policy_pass.rs`:
//!   the JSON Lines rendering of those events,
//!   numbered in emission order.
//! - `fixed_changes_to_a_command.rs`:
//!   the fixed argument transforms of a forwarded command,
//!   in order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_repository_facts_the_transforms_and_the_events_of_a_check/index.ts: one `export * from './file'` per module below.
//! ```
/// The real-Git provider's branch,
/// index,
/// stash,
/// dirty-worktree and clean questions.
pub mod repository_facts_policies_need_remote_and_tool_facts;

/// Lazily fetched repository facts behind one interface,
///  with the real-Git provider.
pub mod repository_facts_policies_need;

/// What one `git add` selects,
///  counted from real Git's own listings.
pub mod repository_facts_staged_selection;

/// Whether a repository leaves a remote branch to be guessed,
///  and the remote-tracking ref a checkout or switch would create.
pub mod repository_facts_the_remote_branch_a_checkout_guesses;

/// The Git object questions one tree-word resolution asks,
///  from a word's object id and kind to the paths of its tree.
pub(crate) mod repository_facts_the_tree_word_object_queries;

/// The tree a forced form writes when its revision word is resolved as its own Git command resolves it.
pub mod repository_facts_the_tree_word_resolution;

/// The worktree's ignored files whose paths a revision's tree tracks,
///  read beside the provider so its interface file stays within its line bound.
pub mod repository_facts_ignored_files;

/// The worktree's untracked files whose paths a revision's tree tracks,
///  read beside the provider so its interface file stays within its line bound.
pub mod repository_facts_untracked_files;

/// The place one written path names inside or outside the worktree,
///  and the entries standing outside that a form would overwrite.
pub mod repository_facts_written_places;

/// The entries a forced form would write over and no repository holds,
///  read beside the provider so its interface file stays within its line bound.
pub mod repository_facts_entries_in_the_way;

/// Whether the worktree holds other bytes,
///  a different link target or another executable bit than the entry an index mark hides.
pub mod repository_facts_the_marks_the_index_hides_worktree_file;

/// The tracked entries an index mark hides a change behind,
///  compared by their bytes and executable bit with what the index holds.
pub mod repository_facts_the_marks_the_index_hides;

/// The submodules whose own worktree holds tracked changes,
///  and the configuration that turns the recursion into them on.
pub mod repository_facts_submodules_with_changes;

/// The listed paths whose staged content an abort would discard,
///  read beside the provider so its interface file stays within its line bound.
pub mod repository_facts_staged_entries;

/// The paths whose standing difference from Git's recorded conflict result is Git's own work:
///  a recorded rerere postimage or the word-level second merge pass's own resolution.
pub mod repository_facts_abort_discard_second_pass;

/// What one abort form would discard besides the state of the operation it undoes.
pub mod repository_facts_abort_discard;

/// The record of the commit an abort restores,
/// read in bounded time from a regular file only,
///  read beside the reading that asks for it.
pub mod repository_facts_abort_discard_record;

/// Whether the worktree still holds an entry at a path a listing named,
///  read beside the reading that asks for it.
pub mod repository_facts_abort_discard_worktree_entries;

/// The unmerged paths,
/// the recorded conflict ids and the cache entries the rerere comparison reads.
pub mod repository_facts_abort_discard_rerere_listings;

/// Which paths hold exactly the postimage a recorded rerere resolution put there,
/// applied to the recorded conflict by Git in a private Git directory.
pub mod repository_facts_abort_discard_rerere;

/// A pathname as events report it:
///  text,
///  plus base64 `pathBytes` when it is not UTF-8.
pub mod repository_path_in_an_event;

/// The intent-guessing hint that follows a finding,
/// an engine failure or a notice.
pub mod hints_after_a_finding;

/// The kinds of event one policy pass produces,
///  their fields and the hints they carry.
pub mod policy_events_kinds;

/// The JSON Lines rendering of those events,
///  numbered in emission order.
pub mod events_of_a_policy_pass;

/// The fixed argument transforms of a forwarded command,
///  in order.
pub mod fixed_changes_to_a_command;

/// Whether a commit or a direct fix may change a tracked file it did not select.
pub mod may_a_fix_change_an_unselected_file;

/// A scripted repository-facts provider for unit tests;
///  never in the release build.
#[cfg(test)]
pub(crate) mod policy_test_support;

/// The scripted provider's answers to the facts interface;
///  never in the release build.
#[cfg(test)]
pub(crate) mod policy_test_support_answers;

/// The bounded loop that repeats a pass after corrections changed candidate content.
pub mod repeating_a_pass_until_it_settles;
