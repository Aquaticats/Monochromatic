//! What:
//!  The crate root of the program watch library:
//!  it declares the folders every file of this crate stands in.
//! Why:
//!  A crate needs one root,
//!  and this library keeps one folder for each thing a caller asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/index.ts
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Starts a child again when the kernel refuses it for lack of processes,
/// and keeps what a child writes in two anonymous files,
/// so that output outlives the command that started the child and no reader has to wait for it.
pub mod a_start_that_is_tried_again_and_output_that_outlives_the_command;

/// Holds the child a caller owns,
/// adopted at its start so no later failure can lose it and awaited on the runtime through a descriptor that names it;
/// waits for a child at a ceiling,
/// by the thread that owns it,
/// so a query that never answers is ended by its owner;
/// and reads the file an open descriptor refers to,
/// as a device and an inode,
/// in a child the reader stops waiting for at a ceiling.
pub mod holding_a_child_waiting_for_it_and_reading_an_open_file_through_it;

/// Names a signal from its number,
/// the way Node's child process reports `signalCode`.
pub mod naming_a_signal_from_its_number;

/// Waits for a step whose ceiling's SIGKILL did not end it,
/// reaps it there,
/// and says once,
/// naming the process,
/// that the kernel has not released it.
pub mod reaping_a_step_that_a_kill_signal_did_not_end;

/// Starts a server that keeps running after the command that needed it has ended:
/// as a process of its own with its output in a file,
/// or,
/// where there is a service manager that can be asked,
/// as something that manager looks after;
/// and,
/// in one call,
/// waits until the server answers.
pub mod starting_a_background_server_apart_from_the_command_that_needs_it;

/// Starts children,
/// relays signals and keeps their output in files.
pub mod starting_programs_catching_signals_and_keeping_their_output;

/// Holds the processes below one process,
/// read from the kernel with the start time that proves each is still that process and signalled after its root is stopped;
/// the device number and the inode number that name the file an open descriptor refers to;
/// and the connected TCP sockets of this machine,
/// with the bytes each has sent,
/// had acknowledged and received,
/// and the sockets a process holds.
pub mod the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets;

/// Holds the watch a caller starts,
/// which prints a notice while a wait lasts and ends a child that shows no sign of work,
/// and the two one-shot runs of a whole step that use it,
/// one for a caller that blocks and one for a caller that is itself a task of the runtime.
pub mod the_watch_a_caller_starts_and_the_runs_that_use_it;

/// Watches a child and ends it when it shows no sign of work.
pub mod watching_a_started_program_until_it_stops_making_progress;

/// Process facts:
/// birth identity,
/// start time,
/// tree,
/// users of a file,
/// and network connections.
pub mod which_programs_are_running_and_since_when;
