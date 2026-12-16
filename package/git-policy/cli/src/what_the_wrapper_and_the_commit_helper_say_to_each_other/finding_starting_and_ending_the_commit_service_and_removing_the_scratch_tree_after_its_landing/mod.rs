//! Holds the way to one worktree's background commit service and the way to start and end it:
//! the socket address it answers on and the claim a replacement takes on that address,
//! the note that says which process is the service,
//! the log its output goes to,
//! the start as a detached process or through the service manager,
//! the end through a handle the kernel ties to that process,
//! the link a unit starts,
//! and the stop of an earlier release's socket unit,
//! with the removal of a commit's scratch tree once the landing that read it is over.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_scratch_release_removal.rs`:
//!   the removal of a commit's scratch directory once the client that held it is gone,
//!   beside the landing loop.
//! - `service_address_takeover_claim.rs`:
//!   the right to replace one address's socket file,
//!   held for the three system calls of a takeover and no longer.
//! - `service_server_socket_binding.rs`:
//!   gets the listening socket of the commit service.
//! - `service_server_pid_note_of_an_instance.rs`:
//!   the note that names the process of a worktree's service,
//!   the birth identity and the boot that prove the number still names it,
//!   and the removal of the note whichever way the service ends.
//! - `service_ended_through_a_pinned_handle.rs`:
//!   the ending of a service through the kernel's own handle for the process its note names,
//!   the boot a note names that proves nothing here,
//!   and the service another command started that is left alone.
//! - `service_address_of_a_worktree.rs`:
//!   the address one worktree's service listens at:
//!   a socket file under the runtime directory when that path fits one socket address,
//!   and an abstract name when it does not.
//! - `service_server_log_file_of_an_instance.rs`:
//!   the file a service the wrapper started writes its output to.
//! - `service_server_start_spawns_a_detached_process.rs`:
//!   the service's program started as a process of its own,
//!   in a session of its own and with its output in that file.
//! - `service_server_start_what_a_start_needs.rs`:
//!   what starting a worktree's service needs,
//!   and what one call to the start came to.
//! - `service_server_start_through_the_manager.rs`:
//!   the enhancement of the base's start:
//!   a transient scope of this session's own service manager,
//!   when that session has one,
//!   with every way the ask can fail left to the plain start.
//! - `service_server_earlier_release_units_the_stop.rs`:
//!   the one stop an earlier release's retirement makes:
//!   the manager's own client,
//!   one call of it per socket unit of this worktree,
//!   each child given what is left of one bound.
//! - `the_program_link_a_service_unit_runs.rs`:
//!   the one per-user link a commit service unit's `ExecStart=` names,
//!   pointed at the program of the release that is running.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/index.ts: one `export * from './file'` per module below.
//! ```
/// The removal of a commit's scratch directory once the client that held it is gone,
/// beside the landing loop.
pub mod service_scratch_release_removal;

/// The note that says which process is a worktree's commit service,
/// and how a reused process number is told apart from it.
pub mod service_server_pid_note_of_an_instance;

/// The ending of a service through the kernel's own handle for the process its note names,
/// which is what keeps a reused process number from being signalled.
pub mod service_ended_through_a_pinned_handle;

/// The file a service the wrapper started writes its output to.
pub mod service_server_log_file_of_an_instance;

/// The service's program started as a process of its own,
/// in a session of its own and with its output in that file.
pub mod service_server_start_spawns_a_detached_process;

/// What starting a worktree's service needs,
/// and what one call to the start came to.
pub mod service_server_start_what_a_start_needs;

/// The enhancement of the base's start:
/// a transient scope of this session's own service manager,
/// when that session has one,
/// with every way the ask can fail left to the plain start.
pub mod service_server_start_through_the_manager;

/// The one stop an earlier release's retirement makes:
/// the manager's own client,
/// one call of it per socket unit of this worktree,
/// each child given what is left of one bound.
pub mod service_server_earlier_release_units_the_stop;

/// The one per-user link a commit service unit's `ExecStart=` names,
/// pointed at the program of the release that is running.
pub mod the_program_link_a_service_unit_runs;

/// The right to replace one address's socket file,
/// held for the three system calls of a takeover and no longer.
pub mod service_address_takeover_claim;

/// Gets the listening socket of the commit service.
pub mod service_server_socket_binding;

/// The address one worktree's service listens at:
/// a socket file under the runtime directory when that path fits one socket address,
/// and an abstract name when it does not.
pub mod service_address_of_a_worktree;
