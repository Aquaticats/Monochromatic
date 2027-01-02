//! What:
//!     Starts programs with deadlines and streams output,
//!     runs SSH calls and reads the notes of a host.
//! Why:
//!     Every provider starts programs and SSH calls through one runner.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `configuring_a_started_program.rs`:
//!   Gives a started program the environment and working folder of who asked,
//!   and splits a variable of who asked into path folders.
//! - `running_a_program_with_a_deadline.rs`:
//!   Reads a program command from its environment variable,
//!   and runs one program with its words,
//! - `running_git_with_a_deadline.rs`:
//!   Runs one program by its name from PATH,
//!   with a deadline and a trimmed standard output.
//! - `ssh_host_command_types.rs`:
//!   Holds one host command's answer and its failure sentence shape.
//!   The host call,
//!   direct call and Po...
//! - `streaming_a_programs_output.rs`:
//!   Forwards a program's output streams to the caller as bytes arrive,
//!   keeps a bounded tail of each s...
//! - `started_program_streams.rs`:
//!   Holds the stream choices,
//!   answers and pipe events a started program's start and pump share.
//! - `settings.rs`:
//!   Reads the settings and OpenSSH options every host call shares,
//!   and finds the folder and name of a...
//! - `host_ssh_caller.rs`:
//!   Holds one command's SSH caller with its settings,
//!   warnings and cached plans and reaches.
//! - `starting_the_readers_of_a_started_program.rs`:
//!   Starts the standard-input writer and the two pipe reader threads of one started child.
//! - `pumping_a_started_programs_streams.rs`:
//!   Pumps one started child's two output pipes while it runs,
//!   forwarding standard output byte for byt...
//! - `streaming_a_started_program.rs`:
//!   Pumps both streams of one started child while it runs,
//!   forwards standard output byte for byte or...
//! - `running_a_program_with_streamed_output.rs`:
//!   Starts one program with its words,
//!   forwards both output pipes to the caller as bytes arrive,
//! - `client.rs`:
//!   Runs one configured SSH program with both streams kept,
//!   optional standard input,
//! - `stream_once.rs`:
//!   Runs one ssh call whose standard output lines are forwarded as they arrive.
//! - `reach.rs`:
//!   Asks ssh -G what a host alias reaches,
//!   probes the name's addresses with plain TCP connections,
//! - `connection_failures.rs`:
//!   Words and actions for a host call that got no answer or a broke connection.
//! - `direct_call.rs`:
//!   Sends one host call over the kept connection or directly without one.
//!   A missing socket or a broke...
//! - `opener.rs`:
//!   Opens a host's kept SSH connection in a process group of its own,
//!   in a user scope where one can b...
//! - `host_call.rs`:
//!   Runs one command on a host over the kept SSH connection,
//!   opens the connection when absent,
//! - `stream_call.rs`:
//!   Runs one long-lived command on a host over the kept SSH connection,
//!   handing each completed standa...
//! - `power_shell.rs`:
//!   Builds the words and standard input of one PowerShell call on a Windows host.
//! - `ssh_to_a_host.rs`:
//!   Runs commands on a host computer over SSH with today's words,
//!   kept connection,
//! - `note_json.rs`:
//!   Holds one host note's fields,
//!   checks a parsed JSON value as a note,
//!   parses one note file with tod...
//! - `host_files.rs`:
//!   Names mvm's own folder and files on a Windows host or a Mac,
//!   quotes words for PowerShell and the...
//! - `notes.rs`:
//!   Reads every note file and the old notes file from one host command,
//!   parses each whole note,
//! - `notes_on_a_host.rs`:
//!   Reads the notes every host backend keeps for its machines,
//!   moves an old single notes file into fi...
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // starting_programs_and_ssh/index.ts: one export per file in this folder.
//! ```

/// Reads the notes every host backend keeps for its machines,
/// moves an old single notes file into fi...
pub(crate) mod notes_on_a_host;
/// Reads a program command from its environment variable,
/// and runs one program with its words,
pub(crate) mod running_a_program_with_a_deadline;
/// Starts one program with its words,
/// forwards both output pipes to the caller as bytes arrive,
pub(crate) mod running_a_program_with_streamed_output;
/// Runs one program by its name from PATH,
/// with a deadline and a trimmed standard output.
pub(crate) mod running_git_with_a_deadline;
/// Holds one host command's answer and its failure sentence shape.
/// The host call,
/// direct call and Po...
pub(crate) mod ssh_host_command_types;
/// Runs commands on a host computer over SSH with today's words,
/// kept connection,
pub(crate) mod ssh_to_a_host;
/// Forwards a program's output streams to the caller as bytes arrive,
/// keeps a bounded tail of each s...
pub(crate) mod streaming_a_programs_output;
