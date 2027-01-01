//! What:
//! The folder in memory that one container reads its certificate lists from,
//! the lock that its door holds on that folder,
//! and the removal of old folders that no door holds.
//! Why:
//! A container that never starts still leaves its folder,
//! and a door that is killed cannot remove it,
//! so the preparation of the next container clears what nobody holds.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `locks_and_stale_folders_of_certificates.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './locks_and_stale_folders_of_certificates';
//! ```

/// The lock a door holds and the removal of old folders nobody holds.
pub mod locks_and_stale_folders_of_certificates;
