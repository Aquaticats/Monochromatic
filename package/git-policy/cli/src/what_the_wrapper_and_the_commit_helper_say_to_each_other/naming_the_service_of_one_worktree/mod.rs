//! The name of the service instance that belongs to a worktree.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_files_of_a_stopped_instance.rs`:
//!   what a stopped instance's journal comes to:
//!   the records of the batches that landed,
//!   and the work a person may still want in it.
//! - `service_files_of_a_stopped_instance_journal_entries.rs`:
//!   the entries of a stopped instance's journal,
//!   and what each name in it says about keeping the journal.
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
//! - `service_instance.rs`:
//!   which commit service instance belongs to a worktree:
//!   its name,
//!   socket and unit instances.
//! - `service_instance_fixture_test_support.rs`
//! - `service_instances_with_units_and_their_survey.rs`:
//!   which instances have a service or a journal,
//!   and the survey that sorts them by whether their worktree is gone.
//! - `service_unit_manager_recorder_test_support.rs`
//! - `service_units_of_removed_worktrees.rs`:
//!   the commit services of worktrees that no longer exist:
//!   which worktree a service belongs to,
//!   whether it is gone,
//!   and the ending of its service through the record it left.
//! - `session_runtime_directory_and_bus_address.rs`:
//!   the one place this crate reads this session's runtime directory and its session-bus address,
//!   which a build made for tests takes from what a control handed in and never from the environment
//!   the test process inherited.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // naming_the_service_of_one_worktree/index.ts: one `export * from './file'` per module below.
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

/// The note an instance's units leave beside their socket,
/// and the two functions that write it.
pub mod service_files_of_a_stopped_instance_note_beside_socket;

/// Which commit service instance belongs to a worktree:
/// its name,
/// socket and unit instances.
pub mod service_instance;

/// The files an instance of the commit service keeps between runs:
/// the note beside its socket,
/// the note and socket file that say it has units,
/// and the journal that remembers its batches.
pub mod service_files_of_a_stopped_instance;

/// The entries of a stopped instance's journal,
/// and what each name in it says about keeping the journal.
pub mod service_files_of_a_stopped_instance_journal_entries;

/// Which instances have a unit or a journal,
/// and the survey that sorts them by whether their worktree is gone.
pub mod service_instances_with_units_and_their_survey;

/// The commit services of worktrees that no longer exist:
/// which worktree a service belongs to,
/// whether it is gone,
/// and the ending of its service through the record it left.
pub mod service_units_of_removed_worktrees;

/// A manager that records the stops it is asked for,
/// for the controls of the service that stops its own socket through it.
#[cfg(test)]
pub mod service_unit_manager_recorder_test_support;

/// One disposable machine for the controls of a removed worktree's service and of the files an instance keeps.
#[cfg(test)]
pub mod service_instance_fixture_test_support;
