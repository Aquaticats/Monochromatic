//! Reads the whole Git configuration in one start of Git,
//! with the scope order Git lists the entries in,
//! and answers the lookups a commit makes against that one reading instead of starting Git for each key.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `config_snapshot.rs`:
//!   one `git config --list` read,
//!   parsed,
//!   and the lookups the commit path makes against it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_every_git_setting_once_and_looking_them_up/index.ts: one `export * from './file'` per module below.
//! ```
/// One `git config --list` read,
/// parsed,
/// and the lookups the commit path makes against it.
pub mod config_snapshot;
