//! Finds, reads and checks `monochromatic-git-policy-cli.config.jsonc`, and names the earlier `cli-git.config.jsonc` for a person to move over, never reading it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `file_only_root_may_write.rs`:
//!   reading a file only the account this program runs as may write.
//!   Linux only,
//!   like the handler whose configuration it reads:
//!   the flags and the owner check are the Linux kernel's own.
//! - `handler_configuration_keys.rs`:
//!   the keys the root-owned handler configuration holds,
//!   which the wrapper and the root modes both read.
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
/// the flags and the owner check are the
/// Linux kernel's own.
#[cfg(target_os = "linux")]
pub mod file_only_root_may_write;

/// A connection to a unix socket that is made within one deadline,
///  so a socket whose program stopped costs its caller a bounded wait.
pub mod unix_socket_connect_within_a_deadline;
