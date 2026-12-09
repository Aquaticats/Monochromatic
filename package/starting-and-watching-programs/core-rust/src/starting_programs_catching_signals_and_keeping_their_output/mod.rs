//! What:
//!  Starts children,
//!  relays signals and keeps their output in files.
//!  A program is started with the standard library,
//!  awaited through a pidfd on the runtime,
//!  read through pipes made before it starts,
//!  and its two streams are kept in anonymous files,
//!  while the signals a caller relays reach it and no other process.
//! Why:
//!  One folder of the program watch library,
//!  holding the files that answer one thing a caller asks it,
//!  so a reader finds a file by the question it answers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `child_number_told_at_start.rs`:
//!   The child a caller is waiting for,
//!   published the moment it starts,
//!   its number,
//!   and,
//!   when the caller asks for one,
//!   the descriptor that names it for good.
//! - `child_output_kept_in_files.rs`:
//!   Output of a child process captured into two anonymous files instead of two pipes,
//!   and read back from the start whenever the caller asks.
//! - `child_waited_for_within_a_ceiling.rs`:
//!   A child waited for by the thread that owns it,
//!   with a ceiling,
//!   so a query that never answers is ended by its owner.
//! - `child_awaited_through_a_pidfd.rs`:
//!   A child started with the standard library and awaited on the tokio runtime through a pidfd (a file descriptor that the kernel makes readable when the process it names exits),
//!   with no thread and no signal handler of its own.
//! - `child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started.rs`:
//!   The library's own stop of a child its caller owns,
//!   the whole tree the child started,
//!   ended the way a watched wait ends one,
//!   and what the caller asked to run once both are gone.
//! - `child_awaited_until_it_exits_or_the_service_is_stopped.rs`:
//!   Awaits an owned child's exit,
//!   or ends the child and says so when the service's stop is told first.
//! - `how_a_child_program_ended.rs`:
//!   How a started program ended:
//!   the exit code it called with,
//!   or the signal number that ended it.
//! - `open_file_of_a_descriptor_in_a_child.rs`:
//!   The device and the inode of the file an open descriptor of another process refers to,
//!   read in a child of this process that the reader stops waiting for at a ceiling.
//! - `shown_so_it_cannot_rewrite_the_line.rs`:
//!   Text another program chose,
//!   shown inside one line a person reads on a terminal,
//!   escaped for the characters the sentence it lands in puts around it,
//!   every control character and every character outside printable ASCII written as an escape,
//!   the backslash escaped,
//!   and the character that would end the wrapping escaped too (a parenthesis,
//!   or a backtick).
//! - `signal_relay_descriptor.rs`:
//!   The descriptor the signal relay sends through,
//!   made once for the process,
//!   pointed at the child that is being waited for,
//!   and the pidfd that names that child.
//! - `signal_relay_relayed_stop.rs`:
//!   The stop signal this process relayed to a child,
//!   and the process the kernel named as its sender,
//!   kept for the command that waits after it.
//! - `signal_report.rs`:
//!   What the kernel's own report of a signal says,
//!   whether a process sent it,
//!   and which process that was.
//! - `starting_a_program_again_when_processes_run_out.rs`:
//!   Starting a child process again when the operating system refuses it for lack of processes.
//! - `captured_child_run_to_its_end.rs`:
//!   Runs a command to its end and returns its status and output,
//!   the way `Command::output` does,
//!   with the child started by the standard library,
//!   awaited through its pidfd on the runtime,
//!   and its output read from anonymous files.
//! - `signal_relay_without_relay.rs`:
//!   The guard of a system with no signal relay,
//!   it starts the child and waits for it,
//!   and publishes nothing,
//!   because there is no handler to point.
//! - `step_output_ceiling_carried_by_the_wait.rs`:
//!   The ceiling a wait for a step's output carries,
//!   why that wait and not a watch ends the step at it,
//!   and the sentence the ending gives.
//! - `step_output_held_open_by_a_program_the_step_started.rs`:
//!   What a person is told when a program the step started still holds one of its streams open after the step ended,
//!   and the error that carries those words and the bytes read before the drain ended.
//! - `step_output_pipes_attached_before_the_child_starts.rs`:
//!   The read ends of a child's standard output and standard error,
//!   made as pipes,
//!   registered with the runtime's reactor,
//!   and handed to a command as its two streams.
//! - `step_output_read_whole_through_pipes.rs`:
//!   The output of a child that a caller started itself,
//!   read to the end through two pipes on the runtime,
//!   with every byte kept,
//!   while the child's end is awaited through its pidfd.
//! - `waiting_for_a_step_the_kernel_holds.rs`:
//!   The wait for an owned step the kernel holds in a call a signal cannot end,
//!   the bound it is given,
//!   counted from the step's own start,
//!   the one line that says why the wait lasts,
//!   and the three ways it ends.
//! - `child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`:
//!   Waits for a child this path owns until that child ends,
//!   a stop of the service ends it,
//!   or the ceiling of the step comes,
//!   when the ceiling comes,
//!   the child and everything it started are ended,
//!   the child is reaped here,
//!   and the stop is answered as a record beside the child's end.
//! - `signal_relay_child_published_to_the_handler.rs`:
//!   The child this process publishes to the relay's handler,
//!   the slots a signal that arrives before the child exists waits in,
//!   the publishing and retiring of the child the handler signals,
//!   and the wait that starts the child under its ceiling.
//! - `passing_signals_to_the_child.rs`:
//!   Catching `SIGINT`,
//!   `SIGTERM`,
//!   `SIGHUP` and `SIGQUIT` while the wrapper waits for a Git child,
//!   relaying a signal to that child only when a process sent it,
//!   and reporting how the child ended,
//!   `SignalGuard` owns the handlers for its lifetime and restores the previous dispositions on drop.
//! - `signal_relay_relayed_child.rs`:
//!   A child this process started and handed to the signal relay,
//!   a signal a process sends to the wrapper reaches that child until the token is dropped,
//!   and the caller's own wait owns the child meanwhile.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // starting_programs_catching_signals_and_keeping_their_output/index.ts: one `export * from './file'` per module below.
//! ```

//region The files of this folder

/// The child a caller is waiting for,
/// published the moment it starts,
/// its number,
/// and,
/// when the caller asks for one,
/// the descriptor that names it for good.
pub mod child_number_told_at_start;

/// Output of a child process captured into two anonymous files instead of two pipes,
/// and read back from the start whenever the caller asks.
pub mod child_output_kept_in_files;

/// A child waited for by the thread that owns it,
/// with a ceiling,
/// so a query that never answers is ended by its owner.
pub mod child_waited_for_within_a_ceiling;

/// A child started with the standard library and awaited on the tokio runtime through a pidfd (a file descriptor that the kernel makes readable when the process it names exits),
/// with no thread and no signal handler of its own.
pub mod child_awaited_through_a_pidfd;

/// The library's own stop of a child its caller owns,
/// the whole tree the child started,
/// ended the way a watched wait ends one,
/// and what the caller asked to run once both are gone.
pub mod child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started;

/// Awaits an owned child's exit,
/// or ends the child and says so when the service's stop is told first.
pub mod child_awaited_until_it_exits_or_the_service_is_stopped;

/// How a started program ended:
/// the exit code it called with,
/// or the signal number that ended it.
pub mod how_a_child_program_ended;

/// The device and the inode of the file an open descriptor of another process refers to,
/// read in a child of this process that the reader stops waiting for at a ceiling.
pub mod open_file_of_a_descriptor_in_a_child;

/// Text another program chose,
/// shown inside one line a person reads on a terminal,
/// escaped for the characters the sentence it lands in puts around it,
/// every control character and every character outside printable ASCII written as an escape,
/// the backslash escaped,
/// and the character that would end the wrapping escaped too (a parenthesis,
/// or a backtick).
pub mod shown_so_it_cannot_rewrite_the_line;

/// The descriptor the signal relay sends through,
/// made once for the process,
/// pointed at the child that is being waited for,
/// and the pidfd that names that child.
pub mod signal_relay_descriptor;

/// The stop signal this process relayed to a child,
/// and the process the kernel named as its sender,
/// kept for the command that waits after it.
pub mod signal_relay_relayed_stop;

/// What the kernel's own report of a signal says,
/// whether a process sent it,
/// and which process that was.
pub mod signal_report;

/// Starting a child process again when the operating system refuses it for lack of processes.
pub mod starting_a_program_again_when_processes_run_out;

/// Runs a command to its end and returns its status and output,
/// the way `Command::output` does,
/// with the child started by the standard library,
/// awaited through its pidfd on the runtime,
/// and its output read from anonymous files.
pub mod captured_child_run_to_its_end;

/// The guard of a system with no signal relay,
/// it starts the child and waits for it,
/// and publishes nothing,
/// because there is no handler to point.
#[cfg(not(unix))]
pub mod signal_relay_without_relay;

/// The ceiling a wait for a step's output carries,
/// why that wait and not a watch ends the step at it,
/// and the sentence the ending gives.
pub mod step_output_ceiling_carried_by_the_wait;

/// What a person is told when a program the step started still holds one of its streams open after the step ended,
/// and the error that carries those words and the bytes read before the drain ended.
pub mod step_output_held_open_by_a_program_the_step_started;

/// The read ends of a child's standard output and standard error,
/// made as pipes,
/// registered with the runtime's reactor,
/// and handed to a command as its two streams.
pub mod step_output_pipes_attached_before_the_child_starts;

/// The output of a child that a caller started itself,
/// read to the end through two pipes on the runtime,
/// with every byte kept,
/// while the child's end is awaited through its pidfd.
pub mod step_output_read_whole_through_pipes;

/// The wait for an owned step the kernel holds in a call a signal cannot end,
/// the bound it is given,
/// counted from the step's own start,
/// the one line that says why the wait lasts,
/// and the three ways it ends.
pub mod waiting_for_a_step_the_kernel_holds;

/// Waits for a child this path owns until that child ends,
/// a stop of the service ends it,
/// or the ceiling of the step comes,
/// when the ceiling comes,
/// the child and everything it started are ended,
/// the child is reaped here,
/// and the stop is answered as a record beside the child's end.
pub mod child_awaited_until_it_exits_the_stop_or_the_ceiling;

/// The child this process publishes to the relay's handler,
/// the slots a signal that arrives before the child exists waits in,
/// the publishing and retiring of the child the handler signals,
/// and the wait that starts the child under its ceiling.
pub mod signal_relay_child_published_to_the_handler;

/// Catching `SIGINT`,
/// `SIGTERM`,
/// `SIGHUP` and `SIGQUIT` while the wrapper waits for a Git child,
/// relaying a signal to that child only when a process sent it,
/// and reporting how the child ended,
/// `SignalGuard` owns the handlers for its lifetime and restores the previous dispositions on drop.
pub mod passing_signals_to_the_child;

/// A child this process started and handed to the signal relay,
/// a signal a process sends to the wrapper reaches that child until the token is dropped,
/// and the caller's own wait owns the child meanwhile.
pub mod signal_relay_relayed_child;

//endregion The files of this folder
