//! Reads the text of a Git settings file and gives its entries in file order,
//! with each key in the spelling `git config --list` prints and a bare name read as the boolean true,
//! and gives up rather than guess on any spelling it cannot prove it reads as Git reads it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `repo_read_config_text.rs`:
//!   in-process repository reads:
//!   the plain-text configuration reader that gives up on any spelling it cannot prove.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // turning_the_text_of_a_git_settings_file_into_entries/index.ts: one `export * from './file'` per module below.
//! ```
/// In-process repository reads:
/// the plain-text configuration reader that gives up on any spelling it cannot prove.
pub mod repo_read_config_text;
