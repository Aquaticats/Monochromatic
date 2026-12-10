//! Asks a commit service that already runs whether it accepts a connection and will compile this repository's rules,
//! and retires the unit files an earlier release left on this machine together with the socket unit that still holds a worktree's address.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_earlier_releases_unit_files_and_their_markers.rs`:
//!   the unit files an earlier release left on a machine:
//!   the folder they stand in,
//!   the names the single service was called by,
//!   the words that mark a file as this wrapper's own,
//!   and the two steps a sweep needs to stop or remove one.
//! - `service_server_start_greeting.rs`:
//!   what a service answers on one connection,
//!   and the two bounds of a look at it.
//! - `service_server_earlier_release_units.rs`:
//!   what this release does at the first service of another release a command meets:
//!   the earlier release's own files go,
//!   and the socket unit that holds this worktree's address is stopped through the manager's own client.
//! - `service_warm_request.rs`:
//!   the client's one-way request to a running service to compile a repository's rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/index.ts: one `export * from './file'` per module below.
//! ```
/// What a service answers on one connection,
/// and the two bounds of a look at it.
pub mod service_server_start_greeting;

/// What this release does at the first service of another release a command meets:
/// the earlier release's own files go,
/// and the socket unit that holds this worktree's address is stopped through the manager's own client.
pub mod service_server_earlier_release_units;

/// The client's one-way request to a running service to compile a repository's rules.
pub mod service_warm_request;

pub mod the_earlier_releases_unit_files_and_their_markers;

/// The same re-export for the request's control point.
pub use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_warm_request_control_window;
