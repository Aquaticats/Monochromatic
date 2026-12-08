//! The option tables of Git commands, one per command, and the list of Git's own commands.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `branch_delete_audit.rs`:
//!   the facts one audit line of a deleted branch carries.
//! - `command_add.rs`:
//!   the Git 2.56.0 option table of `git add` and its bulk-staging facts.
//! - `command_branch_create.rs`:
//!   branch-creation facts of `git branch`,
//!   `git checkout` and `git switch`.
//! - `command_branch_delete.rs`:
//!   which branches a `git branch` region deletes.
//! - `command_branch_mode.rs`:
//!   which action a tokenized `git branch` region selects.
//! - `command_branch_table.rs`:
//!   the complete Git 2.56.0 option table of `git branch`.
//! - `command_branch_target.rs`:
//!   explicit creation and the remote-guess candidate of `git checkout` and `git switch`.
//! - `command_checkout_table.rs`:
//!   the complete Git 2.56.0 option tables of `git checkout` and `git switch`.
//! - `command_clean.rs`:
//!   the Git 2.56.0 option table of `git clean` and its deletion facts.
//! - `command_clean_nested_repositories.rs`:
//!   which nested Git repositories a clean's two dry runs say it would delete.
//! - `command_commit.rs`:
//!   facts about the arguments after `git commit`.
//! - `command_commit_table.rs`:
//!   the complete Git 2.56.0 option table of `git commit`.
//! - `command_config.rs`:
//!   the form and file scope of a `git config` region.
//! - `command_config_table.rs`:
//!   the Git 2.56.0 option groups of `git config`.
//! - `command_discard.rs`:
//!   the commands that can overwrite or delete uncommitted state,
//!   read as Git reads them.
//! - `command_discard_written_paths.rs`:
//!   the paths a forced `git checkout-index` and a forced `git mv` write.
//! - `command_discard_written_paths_from_the_top.rs`:
//!   the words a forced `git checkout-index` and a forced `git mv` name,
//!   read from the worktree's top.
//! - `command_discard_written_paths_refusals.rs`:
//!   the sentences those readings answer with when they have no paths to give.
//! - `command_push.rs`:
//!   the Git 2.56.0 option table of `git push` and its facts.
//! - `command_remote.rs`:
//!   the subcommand of a `git remote` region and where it starts.
//! - `command_remote_table.rs`:
//!   the one option `git remote` reads before a subcommand.
//! - `command_reset.rs`:
//!   the Git 2.56.0 option table of `git reset` and its mode.
//! - `command_stash.rs`:
//!   `git stash` subcommand dispatch and wrapper-flag positions.
//! - `command_stash_table.rs`:
//!   the Git 2.56.0 option tables of every `git stash` subcommand.
//! - `command_status.rs`:
//!   the Git 2.56.0 option table of `git status`,
//!   its facts and the advice-key reading.
//! - `command_worktree.rs`:
//!   whether a `git worktree` invocation changes worktree registrations (an add or a move),
//!   and which directory a removal takes.
//! - `conflict_side_modes.rs`:
//!   the pathspec modes and their spellings,
//!   which decide whether a token names one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_each_git_command_accepts/index.ts: one `export * from './file'` per module below.
//! ```
/// Real-Git fixtures and table oracles for command tests;
///  never in the release build.
#[cfg(test)]
pub(crate) mod command_test_support;

/// Per-case copies of a pristine fixture and worker threads for independent test cases;
///  never in the release build.
#[cfg(test)]
pub(crate) mod command_test_cases;

/// Differential harness over `git rev-parse --parseopt`;
///  never in the release build.
#[cfg(test)]
pub(crate) mod command_test_parseopt;

/// Table oracle over `--git-completion-helper-all`;
///  never in the release build.
#[cfg(test)]
pub(crate) mod command_test_completion;

/// Facts about the arguments after `git commit`.
pub mod command_commit;

/// The complete Git 2.56.0 option table of `git commit`.
pub mod command_commit_table;

/// The Git 2.56.0 option table of `git push` and its facts.
pub mod command_push;

/// The Git 2.56.0 option table of `git status`,
///  its facts and the advice-key reading.
pub mod command_status;

/// The Git 2.56.0 option table of `git add` and its bulk-staging facts.
pub mod command_add;

/// The Git 2.56.0 option table of `git clean` and its deletion facts.
pub mod command_clean;

/// Which nested Git repositories a clean's two dry runs say it would delete.
pub mod command_clean_nested_repositories;

/// The Git 2.56.0 option table of `git reset` and its mode.
pub mod command_reset;

/// `git stash` subcommand dispatch and wrapper-flag positions.
pub mod command_stash;

/// The sentences those readings answer with when they have no paths to give.
pub mod command_discard_written_paths_refusals;

/// The words a forced `git checkout-index` and a forced `git mv` name,
/// read from the worktree's top.
pub mod command_discard_written_paths_from_the_top;

/// The paths a forced `git checkout-index` and a forced `git mv` write.
pub mod command_discard_written_paths;

/// The commands that can overwrite or delete uncommitted state,
/// read as Git reads them.
pub mod command_discard;

/// The Git 2.56.0 option tables of every `git stash` subcommand.
pub mod command_stash_table;

/// Branch-creation facts of `git branch`,
///  `git checkout` and `git switch`.
pub mod command_branch_create;

/// Which action a tokenized `git branch` region selects.
pub(crate) mod command_branch_mode;

/// The complete Git 2.56.0 option table of `git branch`.
pub mod command_branch_table;

/// Explicit creation and the remote-guess candidate of `git checkout` and `git switch`.
pub(crate) mod command_branch_target;

/// The complete Git 2.56.0 option tables of `git checkout` and `git switch`.
pub mod command_checkout_table;

/// The Git 2.56.0 option groups of `git config`.
pub mod command_config_table;

/// The form and file scope of a `git config` region.
pub mod command_config;

/// The one option `git remote` reads before a subcommand.
pub mod command_remote_table;

/// The subcommand of a `git remote` region and where it starts.
pub mod command_remote;

/// Whether a `git worktree` invocation changes worktree registrations (an add or a move),
///  and which directory a removal takes.
pub mod command_worktree;

/// Which branches a `git branch` region deletes.
pub mod command_branch_delete;

/// The facts one audit line of a deleted branch carries.
pub mod branch_delete_audit;

/// The pathspec modes and their spellings,
/// which decide whether a token names one file.
pub mod conflict_side_modes;
