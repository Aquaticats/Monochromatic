//! Clears the reference locks a killed Git left behind before one fetch or push is handed to real Git,
//! and writes the notice that goes ahead of Git's own refusal,
//! with the command that clears a lock it will not remove.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `forwarded_lock_notice.rs`:
//!   the notice a forwarded fetch or push is preceded by when reference locks of a killed Git are found.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // clearing_the_locks_before_a_fetch_or_push_goes_to_git/index.ts: one `export * from './file'` per module below.
//! ```
/// The notice a forwarded fetch or push is preceded by when reference locks of a killed Git are found.
pub mod forwarded_lock_notice;
