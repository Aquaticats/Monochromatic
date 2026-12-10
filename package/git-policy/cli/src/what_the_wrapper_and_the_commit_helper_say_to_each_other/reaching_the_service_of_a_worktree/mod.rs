//! Connects to a worktree's service within a bound,
//! reads and writes its lines,
//! asks an older one to retire,
//! and keeps the runtime folder,
//! the note beside the socket and the address facts a command reaches that service by.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_client_connect_within_a_bound.rs`:
//!   the connect itself,
//!   waited for with a bound because a socket whose queue of unaccepted connections is full takes no connection until
//!   something accepts.
//! - `service_client_listen_and_ask_to_retire_write_within.rs`:
//!   what became of writing one line into a connection,
//!   and the write itself.
//! - `service_client_listen_and_ask_to_retire.rs`:
//!   connecting to the service,
//!   reading one line from it,
//!   writing a request within a bound,
//!   and asking an older service to retire.
//! - `service_files_of_a_stopped_instance_note_beside_socket.rs`:
//!   the note an instance's service leaves beside its address,
//!   and the two functions that write it.
//! - `service_host_of_a_worktree.rs`:
//!   what one command knows about a worktree's service:
//!   its folders,
//!   its instance,
//!   its address,
//!   its journal and the program that serves it,
//!   and the folder of the home that stands in for a session's runtime directory.
//! - `session_runtime_directory_and_bus_address.rs`:
//!   the one place this crate reads this session's runtime directory and its session-bus address,
//!   which a build made for tests takes from what a control handed in and never from the environment
//!   the test process inherited.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reaching_the_service_of_a_worktree/index.ts: one `export * from './file'` per module below.
//! ```
/// The one place this crate reads this session's runtime directory and its session-bus address,
/// which a build made for tests takes from what a control handed in and never from the environment
/// the test process inherited.
pub mod session_runtime_directory_and_bus_address;

/// What one command knows about a worktree's service:
/// its folders,
/// its instance,
/// its address,
/// its journal and the program that serves it,
/// and the folder of the home that stands in for a session's runtime directory.
pub mod service_host_of_a_worktree;

/// What became of writing one line into a connection of the service,
/// and the write itself.
pub(crate) mod service_client_listen_and_ask_to_retire_write_within;

/// Connecting to the service,
/// reading one line from it,
/// writing a request within a bound,
/// and asking an older service to retire.
pub mod service_client_listen_and_ask_to_retire;

/// The connect itself,
/// waited for with a bound because a socket whose queue of unaccepted connections is full takes no connection
/// until something accepts.
pub mod service_client_connect_within_a_bound;

/// The note an instance's units leave beside their socket,
/// and the two functions that write it.
pub mod service_files_of_a_stopped_instance_note_beside_socket;

/// A manager that records the stops it is asked for,
/// for the controls of the service that stops its own socket through it.
#[cfg(test)]
pub mod service_unit_manager_recorder_test_support;

/// One disposable machine for the controls of a removed worktree's service and of the files an instance keeps.
#[cfg(test)]
pub mod service_instance_fixture_test_support;

/// Which folder a runtime directory stands in,
/// and the runtime directory built to a length inside it;
///  never part of the release executable.
#[cfg(test)]
pub(crate) mod runtime_directory_folders;
