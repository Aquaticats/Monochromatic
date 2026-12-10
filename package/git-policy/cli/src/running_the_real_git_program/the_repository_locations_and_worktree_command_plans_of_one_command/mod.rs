//! Holds what one command's repository is and what the worktree command it typed plans: which repository and worktree real Git selects, where inside the worktree the command runs, the Git directory and the index it would write, the facts a forwarded run must copy, and the add and remove plans other folders carry.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `landing_location.rs`:
//!   the landing location a forwarded index writer coordinates with:
//!   the real index and the registry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_repository_locations_and_worktree_command_plans_of_one_command/index.ts: one `export * from './file'` per module below.
//! ```
/// The landing location a forwarded index writer coordinates with:
///  the real index and the registry.
pub mod landing_location;
