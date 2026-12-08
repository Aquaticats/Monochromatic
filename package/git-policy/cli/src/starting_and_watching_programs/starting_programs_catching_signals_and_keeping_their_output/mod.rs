//! Starts children, relays signals and keeps their output in files.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `captured_child_run_to_its_end.rs`:
//!   a command run to its end like `Command::output`,
//!   awaited on the runtime through a pidfd,
//!   with its output read from anonymous files.
//! - `child_awaited_through_a_pidfd.rs`:
//!   a child started with the standard library and awaited on the runtime through a pidfd,
//!   owned through every failure after its start.
//! - `child_awaited_until_it_exits_or_the_service_is_stopped.rs`:
//!   an owned child awaited until it exits,
//!   or ended and reported when the service's stop is told first.
//! - `child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`:
//!   an owned child awaited until it exits,
//!   or ended and reaped here when its step's ceiling comes,
//!   because a number is safe only while the child is this process's own unreaped child.
//! - `child_number_told_at_start.rs`:
//!   the number of the child a caller waits for,
//!   published the moment the child starts.
//! - `child_output_kept_in_files.rs`:
//!   output of a child captured into anonymous files,
//!   so that the child outlives the command that started it.
//! - `child_waited_for_within_a_ceiling.rs`:
//!   a child waited for by the thread that owns it,
//!   with a ceiling,
//!   so a query that never answers is ended by its owner.
//! - `open_file_of_a_descriptor_in_a_child.rs`:
//!   the same attributes of the file of another process's descriptor,
//!   read in a child that the caller stops waiting for at a ceiling,
//!   for a mount whose file system this process cannot ask in its own name.
//! - `shown_so_it_cannot_rewrite_the_line.rs`:
//!   a name another program chose,
//!   shown so that no byte of it can move a terminal's cursor,
//!   end the line or speak as this program.
//! - `signal_relay_child_published_to_the_handler.rs`:
//!   the child this process publishes to the relay's handler:
//!   the slots a signal caught before that child exists waits in,
//!   and the publishing the handler reaches it through.
//! - `passing_signals_to_the_child.rs`:
//!   catching SIGINT,
//!   SIGTERM,
//!   SIGHUP and SIGQUIT while a Git child runs,
//!   and relaying only process-sent signals.
//! - `signal_relay_descriptor.rs`:
//!   the descriptor the relay sends through:
//!   made once,
//!   pointed at the child being waited for,
//!   and the pidfd that names that child.
//! - `signal_relay_relayed_child.rs`:
//!   a child started by this process and published to the relay,
//!   so a caller's own bounded wait still relays the process's signals.
//! - `signal_relay_relayed_stop.rs`:
//!   the stop signal this process relayed to a child,
//!   and the process the kernel named as its sender,
//!   kept for the command that waits after it.
//! - `signal_relay_without_relay.rs`:
//!   the guard of a system that has no signal relay,
//!   which keeps the relay's name at every call site.
//! - `signal_report.rs`:
//!   what the kernel's own report of a signal says:
//!   whether a process sent it,
//!   and which one,
//!   which the relay and the wait both read.
//! - `step_output_ceiling_carried_by_the_wait.rs`:
//!   the ceiling a wait for a step's output carries,
//!   and which of the two enforcers ends the step at it.
//! - `step_output_held_open_by_a_program_the_step_started.rs`:
//!   what a person is told when a program the step started still holds one of its streams open after it ended,
//!   and the error that carries those words.
//! - `step_output_pipes_attached_before_the_child_starts.rs`:
//!   the read ends of a child's standard output and standard error,
//!   made as pipes and registered with the runtime before the child starts.
//! - `step_output_read_whole_through_pipes.rs`:
//!   the output of a child the caller started,
//!   read whole through pipes on the runtime while the child's exit is awaited through its pidfd.
//! - `waiting_for_a_step_the_kernel_holds.rs`:
//!   the wait for a step the kernel holds in a call a signal cannot end:
//!   its bound,
//!   the one line that says why it lasts,
//!   and its three ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // starting_programs_catching_signals_and_keeping_their_output/index.ts: one `export * from './file'` per module below.
//! ```
/// A name another program chose,
/// shown so that no byte of it can move a terminal's cursor,
/// end the line or speak as this program.
pub mod shown_so_it_cannot_rewrite_the_line;

/// Output of a child captured into anonymous files,
/// so that the child outlives the command that started it.
pub mod child_output_kept_in_files;

/// Catching SIGINT,
/// SIGTERM,
/// SIGHUP and SIGQUIT while a Git child runs,
/// and relaying only process-sent signals.
pub mod passing_signals_to_the_child;

/// The child this process publishes to the relay's handler:
/// the slots a signal caught before that child exists waits in,
/// and the publishing the handler reaches it through.
pub mod signal_relay_child_published_to_the_handler;

/// The stop signal this process relayed to a child,
/// and the process the kernel named as its sender,
/// kept for the command that waits after it.
pub mod signal_relay_relayed_stop;

/// What the kernel's own report of a signal says:
/// whether a process sent it,
/// and which one,
/// which the relay and the wait both read.
pub mod signal_report;

/// A child started by this process and published to the relay,
/// so a caller's own bounded wait still relays the process's signals.
pub mod signal_relay_relayed_child;

/// The guard of a system that has no signal relay,
/// which keeps the relay's name at every call site.
#[cfg(not(unix))]
pub mod signal_relay_without_relay;

/// The descriptor the relay sends through:
/// made once,
/// pointed at the child being waited for,
/// and the pidfd that names that child.
pub mod signal_relay_descriptor;

/// The same attributes of the file of another process's descriptor,
/// read in a child that the caller stops waiting for at a ceiling,
/// for a mount whose file system this process cannot ask in its own name.
pub mod open_file_of_a_descriptor_in_a_child;

/// The number of the child a caller waits for,
/// published the moment the child starts.
pub mod child_number_told_at_start;

/// A child started with the standard library and awaited on the runtime through a pidfd,
/// owned through every failure after its start.
pub mod child_awaited_through_a_pidfd;

/// A child waited for by the thread that owns it,
/// with a ceiling,
/// so a query that never answers is ended by its owner.
pub mod child_waited_for_within_a_ceiling;

/// A command run to its end like `Command::output`,
/// awaited on the runtime through a pidfd,
/// with its output read from anonymous files.
pub mod captured_child_run_to_its_end;

/// The output of a child the caller started,
/// read whole through pipes on the runtime while the child's exit is awaited through its pidfd.
pub mod step_output_read_whole_through_pipes;

/// The read ends of a child's standard output and standard error,
/// made as pipes and registered with the runtime before the child starts.
pub mod step_output_pipes_attached_before_the_child_starts;

/// What a person is told when a program the step started still holds one of its streams open after it ended,
/// and the error that carries those words.
pub mod step_output_held_open_by_a_program_the_step_started;

/// The ceiling a wait for a step's output carries,
/// and which of the two enforcers ends the step at it.
pub mod step_output_ceiling_carried_by_the_wait;

/// An owned child awaited until it exits,
/// or ended and reported when the service's stop is told first.
pub mod child_awaited_until_it_exits_or_the_service_is_stopped;

/// The wait for a step the kernel holds in a call a signal cannot end:
///  its bound,
///  the one line that says why it lasts,
///  and its three ends.
pub mod waiting_for_a_step_the_kernel_holds;

/// An owned child awaited until it exits,
/// or ended and reaped here when its step's ceiling comes,
/// because a number is safe only while the child is this process's own unreaped child.
pub mod child_awaited_until_it_exits_the_stop_or_the_ceiling;
