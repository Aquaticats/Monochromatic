//! Finds,
//! reads and checks `monochromatic-git-policy-cli.config.jsonc`,
//! and names the earlier `cli-git.config.jsonc` for a person to move over,
//! never reading it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `deciding_how_to_load_settings.rs`:
//!   lazy configuration loading for known inspection versus mutation/ambiguous commands.
//! - `file_only_root_may_write.rs`:
//!   reading a file only the account this program runs as may write.
//!   Linux only,
//!   like the handler whose configuration it reads:
//!   the flags and the owner check are the Linux kernel's own.
//! - `handler_configuration_keys.rs`:
//!   the keys the root-owned handler configuration holds,
//!   which the wrapper and the root modes both read.
//! - `rejected_settings.rs`:
//!   the one failure type for rejected configuration content or files.
//! - `the_rules_file_option.rs`:
//!   the `rulesFile` option:
//!   a repository-relative name that stays inside the repository.
//! - `typed_readers_over_json_values.rs`:
//!   key-naming typed readers over parsed JSONC values.
//! - `discarded_copies_settings.rs`:
//!   the `discardedCopies` section of `monochromatic-git-policy-cli.config.jsonc`.
//! - `built_files_settings.rs`:
//!   the `builtFiles` section of `monochromatic-git-policy-cli.config.jsonc`.
//! - `typed_settings.rs`:
//!   typed settings and their defaults.
//! - `checking_the_worktree_place_policy_options.rs`:
//!   validation of the options of the `worktree-place` policy.
//! - `checking_the_markdown_policy_options.rs`:
//!   validation of the options of the `markdown/autofix` policy and of its `rules` list.
//! - `checking_the_policies_section.rs`:
//!   validation of the `policies` section and per-policy options.
//! - `turning_settings_text_into_typed_settings.rs`:
//!   whole-document JSONC validation into typed settings.
//! - `finding_and_reading_the_settings_file.rs`:
//!   repository-root discovery and bounded reading of `monochromatic-git-policy-cli.config.jsonc`.
//! - `settings_of_the_worktree_a_command_runs_in.rs`:
//!   configuration of the repository one invocation selects.
//! - `unix_socket_connect_within_a_deadline.rs`:
//!   a connection to a unix socket that is made within one deadline,
//!   so a socket whose program stopped costs its caller a bounded wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_settings_file_cli_git_config_jsonc/index.ts: one `export * from './file'` per module below.
//! ```
/// The keys the root-owned handler configuration holds,
/// which the wrapper and the root modes both read.
pub mod handler_configuration_keys;

/// Reading a file only the account this program runs as may write.
///
/// Linux only,
/// like the handler whose configuration it reads:
/// the flags and the owner check are the Linux kernel's own.
#[cfg(target_os = "linux")]
pub mod file_only_root_may_write;

/// A connection to a unix socket that is made within one deadline,
///  so a socket whose program stopped costs its caller a bounded wait.
pub mod unix_socket_connect_within_a_deadline;

/// The one failure type for rejected configuration content or files.
pub mod rejected_settings;

/// Repository-root discovery and bounded reading of `monochromatic-git-policy-cli.config.jsonc`.
pub mod finding_and_reading_the_settings_file;

/// Lazy configuration loading for known inspection versus mutation/ambiguous commands.
pub mod deciding_how_to_load_settings;

/// Whole-document JSONC validation into typed settings.
pub mod turning_settings_text_into_typed_settings;

/// Validation of the `policies` section and per-policy options.
pub(crate) mod checking_the_policies_section;

/// Validation of the options of the `markdown/autofix` policy and of its `rules` list.
pub(crate) mod checking_the_markdown_policy_options;

/// The `rulesFile` option:
///  a repository-relative name that stays inside the repository.
pub mod the_rules_file_option;

/// Typed settings and their defaults.
pub mod typed_settings;

/// Validation of the options of the `worktree-place` policy.
pub(crate) mod checking_the_worktree_place_policy_options;

/// Key-naming typed readers over parsed JSONC values.
pub(crate) mod typed_readers_over_json_values;

/// Configuration of the repository one invocation selects.
pub mod settings_of_the_worktree_a_command_runs_in;

/// The `discardedCopies` section of `monochromatic-git-policy-cli.config.jsonc`.
pub mod discarded_copies_settings;

/// The `builtFiles` section of `monochromatic-git-policy-cli.config.jsonc`.
pub(crate) mod built_files_settings;

/// A fixture's configuration file,
/// written with the mode the root modes' reader requires rather than the mode a shell's umask gives it;
///  never part of the release executable.
#[cfg(test)]
#[cfg(unix)]
pub(crate) mod a_fixture_configuration_only_this_account_may_write;
