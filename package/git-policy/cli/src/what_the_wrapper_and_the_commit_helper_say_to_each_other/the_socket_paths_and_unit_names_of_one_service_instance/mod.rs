//! Works out the paths and unit instance names the name of one worktree's commit service gives:
//! the socket path and its length limit,
//! the unit instances of this release and of the one before,
//! the journal folder,
//! the notes folder and the one program link a unit runs.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_instance.rs`:
//!   which commit service instance belongs to a worktree:
//!   the socket and unit instances that its name gives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_socket_paths_and_unit_names_of_one_service_instance/index.ts: one `export * from './file'` per module below.
//! ```
/// Which commit service instance belongs to a worktree:
/// its name,
/// socket and unit instances.
pub mod service_instance;
