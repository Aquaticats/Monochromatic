//! The option tables of Git commands,
//! one per command,
//! and the list of Git's own commands.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `command_branch_table.rs`:
//!   the complete Git 2.56.0 option table of `git branch`.
//! - `command_branch_delete.rs`:
//!   which branches a `git branch` region deletes.
//! - `command_branch_mode.rs`:
//!   which action a tokenized `git branch` region selects.
//! - `command_checkout_table.rs`:
//!   the complete Git 2.56.0 option tables of `git checkout` and `git switch`.
//! - `command_branch_target.rs`:
//!   explicit creation and the remote-guess candidate of `git checkout` and `git switch`.
//! - `command_branch_create.rs`:
//!   branch-creation facts of `git branch`,
//!   `git checkout` and `git switch`.
//! - `command_commit_table.rs`:
//!   the complete Git 2.56.0 option table of `git commit`.
//! - `command_commit.rs`:
//!   facts about the arguments after `git commit`.
//! - `command_config_table.rs`:
//!   the Git 2.56.0 option groups of `git config`.
//! - `command_fetch.rs`:
//!   the Git 2.56.1 option tables of `git fetch` and `git pull`,
//!   and which typed options would cut history.
//! - `command_discard_written_paths_refusals.rs`:
//!   the sentences those readings answer with when they have no paths to give.
//! - `command_discard_written_paths_from_the_top.rs`:
//!   the words a forced `git checkout-index` and a forced `git mv` name,
//!   read from the worktree's top.
//! - `command_discard_written_paths.rs`:
//!   the paths a forced `git checkout-index` and a forced `git mv` write.
//! - `command_discard.rs`:
//!   the commands that can overwrite or delete uncommitted state,
//!   read as Git reads them.
//! - `command_push.rs`:
//!   the Git 2.56.0 option table of `git push` and its facts.
//! - `command_remote_table.rs`:
//!   the one option `git remote` reads before a subcommand.
//! - `command_remote.rs`:
//!   the subcommand of a `git remote` region and where it starts.
//! - `command_reset.rs`:
//!   the Git 2.56.0 option table of `git reset` and its mode.
//! - `command_stash_table.rs`:
//!   the Git 2.56.0 option tables of every `git stash` subcommand.
//! - `command_stash.rs`:
//!   `git stash` subcommand dispatch and wrapper-flag positions.
//! - `command_worktree.rs`:
//!   whether a `git worktree` invocation changes worktree registrations (an add or a move),
//!   and which directory a removal takes.
//! - `conflict_side_modes.rs`:
//!   the pathspec modes and their spellings,
//!   which decide whether a token names one file.
//! - `git_builtins.rs`:
//!   The names of the commands built into Git 2.56.0,
//!   and the test "is this word one of them".
//! - `global_arguments_the_option_tables.rs`:
//!   The globals Git itself reads before a command:
//!   the separated-value options,
//!   the options that take no value,
//!   the inline-value forms and the ones that change its environment.
//! - `global_arguments.rs`:
//!   Locate Git 2.56.0 command boundaries without reconstructing native arguments.
//! - `command_add.rs`:
//!   the Git 2.56.0 option table of `git add` and its bulk-staging facts.
//! - `command_status.rs`:
//!   the Git 2.56.0 option table of `git status`,
//!   its facts and the advice-key reading.
//! - `global_arguments_pathspec_modes.rs`:
//!   The pathspec-mode options of a global prefix:
//!   which of them the caller wrote,
//!   and what the prefix.
//! - `worktree_add_option_table.rs`:
//!   the option table of `git worktree add` and the rules that read it.
//! - `worktree_add_arguments.rs`:
//!   the global prefix and the `git worktree add` region read into a start directory and operands.
//! - `asks_for_help.rs`:
//!   whether a typed command asks Git for a help page instead of doing its work.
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

/// The option tables of `git fetch` and `git pull`,
///  and which typed options would cut history.
pub mod command_fetch;

/// The Git 2.56.0 option table of `git status`,
///  its facts and the advice-key reading.
pub mod command_status;

/// The Git 2.56.0 option table of `git add` and its bulk-staging facts.
pub mod command_add;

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

/// The one option `git remote` reads before a subcommand.
pub mod command_remote_table;

/// The subcommand of a `git remote` region and where it starts.
pub mod command_remote;

/// Whether a `git worktree` invocation changes worktree registrations (an add or a move),
///  and which directory a removal takes.
pub mod command_worktree;

/// Which branches a `git branch` region deletes.
pub mod command_branch_delete;

/// The pathspec modes and their spellings,
/// which decide whether a token names one file.
pub mod conflict_side_modes;

/// The globals Git itself reads before a command,
/// and which of them take a value.
pub mod global_arguments_the_option_tables;

/// Git 2.56.0 global-argument boundaries over unchanged operating-system strings.
pub mod global_arguments;

/// The pathspec-mode options of a global prefix and the prefix without them.
pub mod global_arguments_pathspec_modes;

/// The names of the commands built into Git 2.56.0.
pub mod git_builtins;

/// The option table of `git worktree add` and the rules that read it.
pub(crate) mod worktree_add_option_table;

/// The global prefix and the `git worktree add` region read into a start directory and operands.
pub(crate) mod worktree_add_arguments;

/// Whether a typed command asks Git for a help page instead of doing its work.
pub(crate) mod asks_for_help;
