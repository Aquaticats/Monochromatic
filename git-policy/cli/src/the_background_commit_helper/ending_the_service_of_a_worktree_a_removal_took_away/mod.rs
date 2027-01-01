//! Ends the background commit service of a worktree once a removal has taken that worktree away:
//! reads the instance's name from the registration before the removal starts,
//! and stops the service only when the worktree's own Git directory is certainly gone,
//! so a removal Git refused leaves its units alone and a removal Git performed stops them.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_removal_stops_units.rs`:
//!   the stop of a removed worktree's commit service units,
//!   named from the registration before the removal and stopped after it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ending_the_service_of_a_worktree_a_removal_took_away/index.ts: one `export * from './file'` per module below.
//! ```
/// The stop of a removed worktree's commit service units,
/// named from the registration before the removal and stopped after it.
pub mod worktree_removal_stops_units;
