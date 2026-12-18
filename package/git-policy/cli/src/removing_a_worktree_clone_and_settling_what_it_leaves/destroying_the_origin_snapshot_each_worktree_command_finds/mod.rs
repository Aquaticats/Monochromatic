//! Looks once at the origin cleanup folder in the name of each worktree command,
//! reads and attempts every record it finds there,
//! and prints the one line the project allows for a destruction,
//! a refusal or a record whose reason changed.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `origin_cleanup_look_pending_origins.rs`:
//!   the pending origin names and the attempts over them.
//!
//! - `origin_cleanup_look.rs`:
//!   the look the five worktree commands make.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record = OriginCleanupRecord.owed({ origin, clone, slotPath, startedAt });
//! folder.publish(record);
//! const outcome = attemptTheCleanup({ record, reads, device, attemptedAt });
//! ```
mod origin_cleanup_look_pending_origins;

pub mod origin_cleanup_look;

pub use origin_cleanup_look::{
    LookAnswer,
    OriginCleanupLook,
    the_origin_cleanup_look,
};
