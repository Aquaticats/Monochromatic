//! Rules that say a command may run only in a certain kind of worktree.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `rule_branch_worktree_only.rs`:
//!   pure decision of the branch-worktree-only policy and its one-query remote guess.
//! - `rule_clean_interactive_nested_repositories.rs`:
//!   the transform that keeps a nested Git repository out of an interactive clean's menu.
//! - `rule_keep_ignored_files.rs`:
//!   the transform that stops a `checkout` or `switch` replacing an ignored file.
//! - `rule_repository_stash.rs`:
//!   the one-query question whether the repository holds a stash entry.
//! - `rule_require_root.rs`:
//!   pure decision of the require-root policy.
//! - `rule_shared_remote.rs`:
//!   pure decision of the shared-remote-settings refusal:
//!   which `git remote` and `git config` commands write the remote settings every worktree shares.
//! - `rule_shared_remote_messages.rs`:
//!   the rejection texts of the shared-remote-settings refusal.
//! - `does_this_worktree_hold_uncommitted_state.rs`:
//!   the query and reading of "does this worktree hold uncommitted state?".
//! - `the_guarded_commands.rs`:
//!   the command forms the linked-worktree policy guards,
//!   and the list of all of them that a control walks.
//! - `rule_worktree_the_marks_the_index_hides.rs`:
//!   which index marks a guarded form writes over.
//! - `rule_submodules_a_form_recurses_into.rs`:
//!   whether a guarded form moves each submodule's worktree,
//!   and what the region said about it.
//! - `rejection_texts_of_the_linked_worktree_rule.rs`:
//!   the rejection texts of the linked-worktree-only policy.
//! - `rule_linked_worktree_entry_messages.rs`:
//!   the texts for a forced form whose paths hold entries Git did not put there.
//! - `rule_linked_worktree_marks_messages.rs`:
//!   the texts for a form that would write over work an index mark or a submodule hides from the status.
//! - `rule_linked_worktree_dirty_refusal.rs`:
//!   the state a dirty refusal names,
//!   and that refusal's text.
//! - `rule_linked_worktree_target_tree.rs`:
//!   the tree a guarded form writes into the worktree.
//! - `rule_linked_worktree_only.rs`:
//!   pure decision of the linked-worktree-only policy.
//! - `rule_abort_operation.rs`:
//!   the operation each abort form undoes,
//!   and whether that operation waits.
//! - `rule_abort_messages.rs`:
//!   the plain-language texts of the abort carve-out.
//! - `rule_linked_worktree_nested_repository_messages.rs`:
//!   the notice that names where a clean's nested repository went,
//!   and the rejection when it could not be moved there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rules_about_where_a_command_may_run/index.ts: one `export * from './file'` per module below.
//! ```
/// The query and reading of "does this worktree hold uncommitted state?".
pub mod does_this_worktree_hold_uncommitted_state;

/// Pure decision of the require-root policy.
pub mod rule_require_root;

/// The forms the linked-worktree policy guards:
///  every command form that can throw away uncommitted work.
pub mod the_guarded_commands;

/// Which index marks a guarded form writes over.
pub mod rule_worktree_the_marks_the_index_hides;

/// Whether a guarded form moves each submodule's worktree.
pub(crate) mod rule_submodules_a_form_recurses_into;

/// Pure decision of the linked-worktree-only policy.
pub mod rule_linked_worktree_target_tree;

pub mod rule_linked_worktree_only;

/// The rejection texts of the linked-worktree-only policy.
pub mod rejection_texts_of_the_linked_worktree_rule;

/// The texts for a forced form whose paths hold entries Git did not put there.
pub mod rule_linked_worktree_entry_messages;

/// The texts for a form that would write over work an index mark or a submodule hides from the status.
pub(crate) mod rule_linked_worktree_marks_messages;

/// The state a dirty refusal names,
/// and that refusal's text.
pub mod rule_linked_worktree_dirty_refusal;

/// The notice that names where a clean's nested repository went,
/// and the rejection when it could not be moved there.
pub mod rule_linked_worktree_nested_repository_messages;

/// Pure decision of the shared-remote-settings refusal:
///  which `git remote` and `git config` commands write the remote settings every worktree shares.
pub mod rule_shared_remote;

/// The rejection texts of the shared-remote-settings refusal.
pub mod rule_shared_remote_messages;

/// The operation each abort form undoes,
/// and whether that operation waits.
pub mod rule_abort_operation;

/// The plain-language texts of the abort carve-out.
pub mod rule_abort_messages;

/// The transform that stops a `checkout` or `switch` replacing an ignored file.
pub mod rule_keep_ignored_files;

/// The transform that keeps a nested Git repository out of an interactive clean's menu.
pub mod rule_clean_interactive_nested_repositories;

/// The one-query question whether the repository holds a stash entry.
pub mod rule_repository_stash;

/// Pure decision of the branch-worktree-only policy and its one-query remote guess.
pub mod rule_branch_worktree_only;
