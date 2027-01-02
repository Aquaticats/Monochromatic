//! What:
//!     What one `mvm run-commit` decides,
//!     sends to its machine and says to the person,
//!     without knowing any provider.
//! Why:
//!     The TypeScript program has this in folders that all use each other,
//!     so nobody could change or move one part alone.
//!     A crate that cannot see a provider keeps the parts apart by the compiler.
//!     [The README](../README.md) says what stands here and what does not.
//!
//! Folders in this crate,
//! each using only folders listed before it:
//!
//! - `sha256_text/`
//! - `numbers_as_javascript_writes_them/`
//! - `one_word_quoted_for_a_posix_shell/`
//! - `sentences_and_exit_statuses/`
//! - `names_of_a_run/`
//! - `what_a_command_needs/`
//! - `tool_releases_from_the_lock/`
//! - `lines_that_install_the_dev_tools/`
//! - `scripts_that_run_in_the_machine/`
//! - `the_pushed_commit/`
//! - `what_a_run_used_and_cost/`
//! - `the_size_a_run_asks_for/`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts of a package that imports nothing from a provider's folder.
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Declare the folder described in its own top comment.
pub(crate) mod sha256_text;

/// Declare the folder described in its own top comment.
pub(crate) mod numbers_as_javascript_writes_them;

/// Declare the folder described in its own top comment.
pub(crate) mod one_word_quoted_for_a_posix_shell;

/// Declare the folder described in its own top comment.
pub mod sentences_and_exit_statuses;

/// Declare the folder described in its own top comment.
pub mod names_of_a_run;

/// Declare the folder described in its own top comment.
pub mod what_a_command_needs;

/// Declare the folder described in its own top comment.
pub mod tool_releases_from_the_lock;

/// Declare the folder described in its own top comment.
pub mod lines_that_install_the_dev_tools;

/// Declare the folder described in its own top comment.
pub mod scripts_that_run_in_the_machine;

/// Declare the folder described in its own top comment.
pub mod the_pushed_commit;

/// Declare the folder described in its own top comment.
pub mod what_a_run_used_and_cost;

/// Declare the folder described in its own top comment.
pub mod the_size_a_run_asks_for;
