//! What:
//! Runs one prompt's worker process:
//! starts every slow segment at once,
//! writes each result as it arrives,
//! ends the whole process group when the shell's liveness pipe closes or the
//! hook writes a stop byte through it,
//! and ends by itself when every segment has its result and the shell has drawn
//! each notified result.
//! Why:
//! The design keeps slow prompt work out of the shell's hot path,
//! ends it with the prompt through a pipe rather than a stored process number,
//! and never waits for the terminal.
//! No timeout after which a segment is given up is built,
//! because the design's `Not decided` section leaves that limit open
//! and the pipe ends every worker.
//!

/// Import the file type that owns a descriptor.
/// What:
/// `File` is the standard library's owned file handle;
/// its sibling `OwnedFd` is the raw descriptor type underneath it,
/// and `Stdin` is the borrowed standard-input wrapper.
/// Why:
/// The liveness pipe's read end becomes a `File` so a reader thread can block on it until EOF.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;

/// Import the read and write traits.
/// What:
/// `Read` gives `read` to types that can lend bytes,
/// and `Write` gives `write_all` and `flush` to types that can accept bytes;
/// both are close to TypeScript interfaces.
/// Why:
/// The liveness reader thread blocks in `read` and sees the pipe close as zero bytes,
/// on Unix on the liveness descriptor and on Windows on the worker's standard input,
/// while the main loop writes one notification line to the result pipe for zsh or to standard output for PowerShell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync, writeSync } from 'node:fs';
/// ```
use std::io::Read;
use std::io::Write;

/// Import the raw-descriptor conversion trait.
/// What:
/// `FromRawFd` turns a raw descriptor number back into an owned `File`.
/// Why:
/// The worker receives the liveness descriptor number on its command line and takes ownership of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Node passes numbers and `readSync(fd)` takes them directly.
/// ```
#[cfg(unix)]
use std::os::fd::FromRawFd;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The worker receives the results folder and working folder paths and keeps the state folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;

/// Import the message channel and its ends.
/// What:
/// `channel` makes a one-way queue between threads;
/// `Sender` is the writing end and `Receiver` is the reading end.
/// Its sibling would be a shared `Mutex` and `Condvar`.
/// Why:
/// Every segment thread sends its finished text on the channel,
/// and the liveness thread sends one closure message on the same channel,
/// so the main thread wakes for whichever event comes first without polling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a MessageChannel or SharedArrayBuffer serves this role.
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
};

/// Import the shared reference counter and atomic boolean.
/// What:
/// `Arc` counts references shared between threads and frees the value when the last one drops;
/// `AtomicBool` is a true/false value changed safely from several threads;
/// `Ordering` says how strictly that change is ordered against other memory.
/// Why:
/// The liveness reader thread marks the prompt ended once it reads a stop byte or the pipe closes,
/// and the main loop reads that mark before signalling fish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared `{ value: boolean }` object serves this role in Node.
/// ```
#[cfg(unix)]
use std::sync::Arc;
#[cfg(unix)]
use std::sync::atomic::AtomicBool;
#[cfg(unix)]
use std::sync::atomic::Ordering;

/// Import the thread starter.
/// What:
/// `std::thread::spawn` starts a function beside the caller in the same process.
/// Why:
/// Waiting for several children and watching the liveness pipe at once needs one thread per wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the process and signal calls.
/// What:
/// `kill_current_process_group` sends a signal to every process in this process's group;
/// `kill_process` sends one signal to one named process;
/// `Pid` is a validated process number;
/// `pidfd_open` and `PidfdFlags` open a descriptor that becomes readable when a process ends;
/// `Signal::KILL` cannot be caught or ignored and `Signal::USR1` is fish's repaint signal.
/// Why:
/// Closing the liveness pipe must end the worker and every child it started,
/// Git's own children included,
/// with no process left behind,
/// fish must be told of each result by signal,
/// and its shell ending must end the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(0, 'SIGKILL');
/// process.kill(fishPid, 'SIGUSR1');
/// ```
#[cfg(unix)]
use rustix::process::{
    Pid,
    PidfdFlags,
    Signal,
    kill_current_process_group,
    kill_process,
    pidfd_open,
};

/// Import the wait on a descriptor for one event.
/// What:
/// `poll` waits a bounded or unbounded time for readiness on descriptors,
/// `PollFd` names one watched descriptor and its events,
/// and `PollFlags::IN` asks for readable data.
/// Why:
/// The worker watches the fish shell's descriptor until the shell ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; an event loop watches descriptors in the same role.
/// ```
#[cfg(unix)]
use rustix::event::{
    PollFd,
    PollFlags,
    poll,
};

/// Import the file descriptor flags for keeping the liveness pipe out of children.
/// What:
/// `FdFlags::CLOEXEC` tells the operating system to close a descriptor when a program is started.
/// Why:
/// A segment child must not inherit the liveness pipe's read end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node sets CLOEXEC on descriptors it opens itself.
/// ```
#[cfg(unix)]
use rustix::io::FdFlags;

/// Import the call that changes a descriptor's close-on-exec flag.
/// What:
/// `fcntl_setfd` sets or clears the per-descriptor flags of an open descriptor.
/// Why:
/// The worker marks its liveness descriptor close-on-exec before starting any child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct Node call; Node tracks descriptors internally.
/// ```
#[cfg(unix)]
use rustix::io::fcntl_setfd;

/// Import the Windows job object guard.
/// What:
/// `hold_this_worker_and_its_descendants_in_a_job_object` creates the job object,
/// assigns this worker to it and holds its handle until dropped.
/// Why:
/// On Windows that job object is what ends the worker's children and grandchildren on exit or kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdThisWorkerAndItsDescendantsInAJobObject } from './keeping_this_worker_in_a_job_object.ts';
/// ```
#[cfg(windows)]
use crate::running_a_prompt_worker::keeping_this_worker_in_a_job_object::hold_this_worker_and_its_descendants_in_a_job_object;

/// Import the prompt's results folder owner.
/// What:
/// `ResultsFolder` owns one prompt's results folder and removes it when the value drops.
/// Why:
/// The worker adopts the folder `start` created so the folder lives exactly as long as the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ResultsFolder } from '../keeping_results_for_a_prompt/results_folder_removed_when_its_owner_ends.ts';
/// ```
use crate::keeping_results_for_a_prompt::results_folder_removed_when_its_owner_ends::ResultsFolder;

/// Import the state folder lookup.
/// What:
/// `state_directory` gives the folder that holds each working folder's state file,
/// or `None` when no state folder variable is usable.
/// Why:
/// The worker records each result there as the folder's last value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stateDirectory } from '../keeping_what_a_folder_needed/where_the_state_of_a_folder_lives.ts';
/// ```
use crate::keeping_what_a_folder_needed::where_the_state_of_a_folder_lives::state_directory;

/// Import the configuration reader.
/// What:
/// `load_configuration` merges the shipped default and the person's files into prepared settings.
/// Why:
/// The worker needs the segment names,
/// rewrites,
/// switches and account masking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadConfiguration } from '../reading_the_configuration/reading_the_configuration_folder.ts';
/// ```
use crate::reading_the_configuration::reading_the_configuration_folder::load_configuration;

/// Import the configuration-ready types.
/// What:
/// `Configuration` holds every prepared segment and the account masking.
/// Why:
/// The worker iterates the segments and clones the configuration for the gcloud thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Configuration } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::Configuration;

/// Import the Git status child runner.
/// What:
/// `start_git_status` starts the one `git status` child and `RunningGitStatus` finishes or ends it.
/// Why:
/// The `git-status` slow segment starts its child before any thread waits on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startGitStatus } from '../reading_git_status/running_the_git_status_child.ts';
/// ```
use crate::reading_git_status::running_the_git_status_child::start_git_status;

/// Import the parsed Git status value type.
/// What:
/// `GitStatus` holds the branch headers,
/// stash count and entry counts one completed status call gives.
/// Why:
/// The Git status thread handles the optional parsed status before turning it into result text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitStatus } from '../reading_git_status/git_status_of_a_folder.ts';
/// ```
use crate::reading_git_status::git_status_of_a_folder::GitStatus;

/// Import the Google Cloud reader.
/// What:
/// `read_google_cloud_account_and_region` resolves the account and region from this process's files and variables.
/// Why:
/// The `gcloud` slow segment runs this work in its own thread at the same time as the other segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGoogleCloudAccountAndRegion } from '../reading_the_google_cloud_account_and_region/resolving_account_and_region.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::resolving_account_and_region::read_google_cloud_account_and_region;

/// Import the machine view for the switch decision.
/// What:
/// `MachineThePromptRunsOn` holds the file-tree root and the environment variables.
/// Why:
/// Tool-version entry switches read environment variables through this view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the entry switch decision.
/// What:
/// `entry_is_switched_on` checks a tool-version entry's file,
/// extension,
/// folder and environment switches.
/// Why:
/// The worker starts only the tool-version entries the configuration and folder switch on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entryIsSwitchedOn } from '../running_a_tool_version_entry/deciding_whether_an_entry_is_switched_on.ts';
/// ```
use crate::running_a_tool_version_entry::deciding_whether_an_entry_is_switched_on::entry_is_switched_on;

/// Import the tool-version command starter.
/// What:
/// `start_entry_command` starts one entry's command and gives a handle with `result` and `end`.
/// Why:
/// Each switched-on entry's child starts before any thread waits for its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startEntryCommand } from '../running_a_tool_version_entry/starting_a_command_its_caller_can_end.ts';
/// ```
use crate::running_a_tool_version_entry::starting_a_command_its_caller_can_end::start_entry_command;

/// Import the started tool command handle type.
/// What:
/// `StartedCommand` is one running tool-version child handle.
/// Why:
/// The thread that waits for a tool command moves this handle and calls its `result` method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StartedCommand } from '../running_a_tool_version_entry/starting_a_command_its_caller_can_end.ts';
/// ```
use crate::running_a_tool_version_entry::starting_a_command_its_caller_can_end::StartedCommand;

/// Import the compiled output pattern type.
/// What:
/// `OutputPattern` is one compiled regex and its source text.
/// Why:
/// The command starter takes the entry's output pattern by value,
/// so each thread gets its copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OutputPattern } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::OutputPattern;

/// Import the compiled rewrite type.
/// What:
/// `CompiledRewrite` is one compiled regex and its resolved template.
/// Why:
/// Each segment thread applies its segment's rewrite to the finished text before sending it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CompiledRewrite } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::CompiledRewrite;

/// Import the code-backed tool-version reader.
/// What:
/// `is_a_code_backed_tool_version` says whether a segment name is one of the seven tools whose value comes from code,
/// `code_backed_entry_is_switched_on` applies its switch decision,
/// and `read_a_code_backed_tool_version_result` returns the rewritten visible result text.
/// Why:
/// The worker gives those seven tools their values through their code instead of a `run` list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   codeBackedEntryIsSwitchedOn,
///   isACodeBackedToolVersion,
///   readACodeBackedToolVersionResult,
/// } from './reading_a_code_backed_tool_version.ts';
/// ```
use crate::running_a_prompt_worker::reading_a_code_backed_tool_version::{
    code_backed_entry_is_switched_on,
    is_a_code_backed_tool_version,
    read_a_code_backed_tool_version_result,
};

/// Import the function that makes text visible for the terminal.
/// What:
/// `visible` replaces control and hidden characters with visible names.
/// Why:
/// Every text stored for the prompt is made safe before layout reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// Import the result text builders for Git status and Google Cloud.
/// What:
/// `git_status_text`,
/// `gcloud_text` and `text_after_rewrite` turn finished values into written result text.
/// Why:
/// Each slow segment's result is the text after its rewrites and visible names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitStatusText, gcloudText, textAfterRewrite } from './a_segment_result_after_its_rewrites.ts';
/// ```
use crate::running_a_prompt_worker::a_segment_result_after_its_rewrites::{
    gcloud_text,
    git_status_text,
    text_after_rewrite,
};

/// Import the writer that stores a result and its folder's last value.
/// What:
/// `write_a_result` writes one result into the prompt's results folder and updates the state file.
/// Why:
/// The main thread calls it for each segment that arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeAResult } from './writing_a_result_and_its_last_value.ts';
/// ```
use crate::running_a_prompt_worker::writing_a_result_and_its_last_value::write_a_result;

/// Import the reserved-row painter and its settings.
/// What:
/// `ReservedRowsPainter` writes the rows bash or PowerShell on Linux reserved on the prompt's terminal;
/// `PaintingSettings` holds the shell,
/// width,
/// reserved count and render values for that paint.
/// Why:
/// The worker repaints the reserved rows each time a result arrives when `start` gave it painting settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReservedRowsPainter, type PaintingSettings } from './painting_the_reserved_rows.ts';
/// ```
use crate::running_a_prompt_worker::painting_the_reserved_rows::{
    PaintingSettings,
    ReservedRowsPainter,
};

/// What:
/// The one line the worker writes to the result notification pipe after each stored result.
/// `&[u8]` is a borrowed byte slice (siblings:
/// `Vec<u8>`,
/// owned and growable;
/// `String`,
/// which only holds Unicode text).
/// Why:
/// zsh's `zle -F` handler reads one line for each result and redraws its prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESULT_NOTIFICATION_LINE = new Uint8Array([0x0a]);
/// ```
const RESULT_NOTIFICATION_LINE: &[u8] = b"\n";

/// What:
/// The one non-empty line the worker writes to its standard output after each stored result on Windows.
/// `&[u8]` is a borrowed byte slice (siblings:
/// `Vec<u8>`,
/// owned and growable;
/// `String`,
/// which only holds Unicode text).
/// Why:
/// PowerShell reads the worker's standard output line by line with `BeginOutputReadLine()` and
/// calls `async-prompt render` for each line;
/// the fixed `result` word cannot carry a hostile segment name or newline into the protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_RESULT_NOTIFICATION_LINE = new TextEncoder().encode('result\n');
/// ```
#[cfg(windows)]
const WINDOWS_RESULT_NOTIFICATION_LINE: &[u8] = b"result\n";

/// What:
/// The one byte zsh and fish write back through the liveness pipe after they have drawn a result.
/// `u8` is one raw byte (siblings:
/// `char`,
/// which is a Unicode scalar value,
/// and `usize`,
/// a count).
/// Why:
/// The worker keeps the results folder until the shell finishes rendering each notified result,
/// while another shell's stop byte (`b'.'`) or a closed pipe still ends the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESULT_ACKNOWLEDGED_BYTE = 0x0a;
/// ```
#[cfg(unix)]
const RESULT_ACKNOWLEDGED_BYTE: u8 = b'\n';

/// What:
/// Owns the fish liveness named-pipe path and removes it when the worker ends.
/// Why:
/// Fish writes one byte to that path to end the worker;
/// removing it on every way the worker ends keeps the runtime folder clean and stops a later write blocking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LivenessPathToRemove {
///   path: string | undefined;
///   removeNow(): void;
///   // a finalizer removes the file when the object is collected
/// }
/// ```
struct LivenessPathToRemove {
    /// The named-pipe path still to remove,
    /// or `None` after removal.
    path: Option<PathBuf>,
}

impl LivenessPathToRemove {
    /// What:
    /// Removes the named-pipe path now when it has not been removed yet.
    /// Why:
    /// The worker calls this before ending its group,
    /// where a drop step cannot run after SIGKILL.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removeNow(): void {
    ///   if (this.path === undefined) return;
    ///   const path = this.path;
    ///   this.path = undefined;
    ///   try { unlinkSync(path); } catch {}
    /// }
    /// ```
    fn remove_now(&mut self) {
        // `if let Some(path) = self.path.take()` moves the path out only when one remains.
        if let Some(path) = self.path.take() {
            // `std::fs::remove_file(&path)` deletes the named pipe;
            // `let _ = ...` ignores a missing path because another end may have removed it first.
            let _remove_result: Result<(), std::io::Error> = std::fs::remove_file(&path);
        }
    }
}

impl Drop for LivenessPathToRemove {
    /// What:
    /// Removes the named-pipe path when the owner value is dropped.
    /// Why:
    /// The worker removes it on every ordinary return,
    /// including an early error and a finished prompt.
    fn drop(&mut self) {
        self.remove_now();
    }
}

/// What:
/// The events the worker's main loop waits for.
/// Why:
/// Segment finishes and the liveness pipe's closure arrive on one channel,
/// so whichever happens first wakes the main thread without polling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkerEvent =
///   | { kind: 'segment'; segmentName: string; text: string | undefined }
///   | { kind: 'result-acknowledged' }
///   | { kind: 'pipe-closed' };
/// ```
enum WorkerEvent {
    /// One slow segment reached its answer,
    /// or finished without one.
    SegmentFinished {
        /// The configured segment name whose result this is.
        segment_name: String,
        /// The rewritten,
        /// visible text to show (empty when the check found nothing),
        /// or `None` when the segment failed to run and its old value stays.
        text: Option<String>,
    },
    /// The shell finished drawing one result it was notified of.
    #[cfg(unix)]
    ResultAcknowledged,
    /// The shell's end of the liveness pipe closed,
    /// or its standard input on Windows reached end of file.
    PipeClosed,
}

/// What:
/// Runs one prompt's slow segments until every one has a result and any
/// shell watching a result pipe has drawn each notification,
/// or the liveness pipe closes.
/// `liveness_path` is the optional named-pipe path fish passed and the worker removes when it ends.
/// `result_pipe_fd` is the optional descriptor of the pipe the shell watches for results.
/// `shell_pid` is the optional fish shell process number the worker signals after each stored result.
/// `results_folder_path` is adopted as the folder the worker owns and removes when it ends.
/// `working_folder` is the folder whose Git status,
/// tool switches and state file the worker reads.
/// `painting` is the optional settings for painting the reserved rows,
/// or `None` when the shell redraws itself.
/// `Result<(), String>` is success or a message;
/// `Result` carries failure as a value
/// and its sibling `Option` could not say why.
/// Why:
/// This is the worker process's whole job after its command line is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheWorker(livenessFd: number, livenessPath: string | undefined, resultPipeFd: number | undefined, shellPid: number | undefined, resultsFolder: string, workingFolder: string, painting: PaintingSettings | undefined): void | Error
/// ```
pub fn run_the_worker(
    liveness_fd: i32,
    liveness_path: Option<PathBuf>,
    result_pipe_fd: Option<i32>,
    shell_pid: Option<i32>,
    results_folder_path: PathBuf,
    working_folder: PathBuf,
    painting: Option<PaintingSettings>,
) -> Result<(), String> {
    // What:
    // On Windows `_worker_job_object` is the held job object created and assigned to this worker
    // before any child or thread starts; on other systems it is absent.
    // Why:
    // Closing its last handle ends every process in the job, so holding it for the worker's whole life
    // covers both an ordinary exit and a killed worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workerJobObject = process.platform === 'win32' ? holdThisWorkerAndItsDescendantsInAJobObject() : undefined;
    // ```
    #[cfg(windows)]
    let worker_job_object = hold_this_worker_and_its_descendants_in_a_job_object()?;
    // What:
    // On a non-Unix system the three Unix pipe descriptors are unused because the PowerShell hook
    // will supply its own worker ending route in a later piece.
    // Why:
    // Compiling on Windows must not warn about the command line fields Unix reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void livenessFd; void resultPipeFd; void shellPid;
    // ```
    #[cfg(not(unix))]
    let _ = (liveness_fd, result_pipe_fd, shell_pid);
    // What:
    // `liveness_path_to_remove` takes ownership of the fish named-pipe path for the worker's whole life.
    // Why:
    // Every return, including an early error, removes the path through its drop step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const livenessPathToRemove = new LivenessPathToRemove(livenessPath);
    // ```
    let mut liveness_path_to_remove: LivenessPathToRemove = LivenessPathToRemove {
        path: liveness_path,
    };
    // What:
    // On Unix the tuple holds the liveness file and the optional fish shell process;
    // on Windows neither exists, because the shell-ending route is a later piece.
    // Why:
    // Only the Unix liveness code uses raw descriptors and signals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [livenessFile, shellProcess] = process.platform === 'win32' ? [] : openUnixLiveness(...);
    // ```
    #[cfg(unix)]
    let (mut liveness_file, shell_process) = {
    // What:
    // The `if` checks that the descriptor number names an entry this process holds before taking ownership of it.
    // Why:
    // `File::from_raw_fd` requires a valid open descriptor, and a wrong number must be an ordinary failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(`/proc/self/fd/${livenessFd}`)) throw new Error('bad liveness descriptor');
    // ```
    if !Path::new(&format!("/proc/self/fd/{liveness_fd}")).exists() {
        return Err(format!(
            "the liveness descriptor {liveness_fd} is not open in the worker"
        ));
    }
    // What:
    // `unsafe { File::from_raw_fd(liveness_fd) }` takes ownership of the open descriptor number.
    // The `unsafe` is required because giving a number to the standard library promises it is open
    // and not owned elsewhere; the check above and the worker's command line make that true.
    // `File` is chosen over `OwnedFd` because its `Read` implementation gives the blocking read directly.
    // Why:
    // The liveness reader thread blocks on this file until the pipe closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const livenessFile = new FileDescriptor(livenessFd);
    // ```
    let liveness_file: File = unsafe { File::from_raw_fd(liveness_fd) };
    // What:
    // `fcntl_setfd(&liveness_file, FdFlags::CLOEXEC)` sets the descriptor's close-on-exec flag.
    // `&liveness_file` lends the file to the call without taking it out.
    // Why:
    // Git and tool children started by the worker must not inherit the liveness pipe's read end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node sets CLOEXEC on descriptors it opens itself.
    // ```
    let _close_on_exec_result = fcntl_setfd(&liveness_file, FdFlags::CLOEXEC);
    // What:
    // `shell_process` is the fish shell's validated process number, or `None` for a shell that redraws another way.
    // Why:
    // The worker signals this process after each result and watches it for its end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shellProcess = shellPid === undefined ? undefined : toPid(shellPid);
    // ```
    let shell_process: Option<Pid> = shell_pid.and_then(Pid::from_raw);
    (liveness_file, shell_process)
    };
    // What:
    // `liveness_probe_file` duplicates the liveness descriptor for the painter so it can notice the prompt ending
    // while it waits for the prompt to be drawn.
    // `try_clone` returns a second owned handle to the same pipe, and close-on-exec keeps it out of children.
    // Why:
    // A painter waiting for its prompt must stop when the shell has already ended the prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const livenessProbeFile = painting === undefined ? undefined : tryCloneFile(livenessFile, /* cloexec */ true);
    // ```
    let liveness_probe_file: Option<File> = if painting.is_some() {
        match liveness_file.try_clone() {
            // `Ok(probe_file)` owns the duplicated descriptor; it is marked close-on-exec before use.
            Ok(probe_file) => {
                let _probe_close_on_exec: Result<(), rustix::io::Errno> =
                    fcntl_setfd(&probe_file, FdFlags::CLOEXEC);
                // `Some(probe_file)` wraps the duplicated handle as present.
                Some(probe_file)
            }
            // `Err(_)` keeps no probe; the worker still ends on its liveness pipe.
            Err(_) => None,
        }
    } else {
        // `None` means no painter wait needs a probe handle.
        None
    };
    // On Unix `liveness_ended` is a shared true/false flag the liveness reader thread sets when it reads a stop byte or the pipe closes.
    // Why:
    // The main loop checks that mark before sending fish `SIGUSR1`, without mistaking an acknowledgement newline for an ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const livenessEnded = { value: false };
    // ```
    #[cfg(unix)]
    let liveness_ended: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // What:
    // On Unix `match result_pipe_fd` takes the optional result notification descriptor,
    // checks it is open, wraps it as a `File`, and marks it close-on-exec;
    // `None` keeps no result pipe.
    // Why:
    // The shell's own redraw route watches this pipe, and neither Git nor a tool child may inherit its write end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let resultPipeFile: File | undefined = resultPipeFd === undefined ? undefined : fileFromFd(resultPipeFd, /* cloexec */ true);
    // ```
    #[cfg(unix)]
    let mut result_pipe_file: Option<File> = match result_pipe_fd {
        // `Some(fd)` names the inherited result pipe descriptor.
        Some(fd) => {
            // What:
            // `if !Path::new(&format!("/proc/self/fd/{fd}")).exists()` checks the descriptor is open.
            // Why:
            // `File::from_raw_fd` requires a valid descriptor, and a wrong number must be an ordinary failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!existsSync(`/proc/self/fd/${fd}`)) throw new Error('bad result pipe descriptor');
            // ```
            if !Path::new(&format!("/proc/self/fd/{fd}")).exists() {
                // `Err(format!(...))` returns a failure naming the bad descriptor.
                return Err(format!(
                    "the result pipe descriptor {fd} is not open in the worker"
                ));
            }
            // What:
            // `unsafe { File::from_raw_fd(fd) }` takes ownership of the open descriptor number.
            // Why:
            // The main loop writes notification lines through this owned file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const resultPipeFile = new FileDescriptor(fd);
            // ```
            let file: File = unsafe { File::from_raw_fd(fd) };
            // `fcntl_setfd(&file, FdFlags::CLOEXEC)` keeps the write end out of the worker's children.
            let _result_close_on_exec: Result<(), rustix::io::Errno> =
                fcntl_setfd(&file, FdFlags::CLOEXEC);
            // `Some(file)` wraps the opened result pipe as present.
            Some(file)
        }
        // `None` means this shell learns of results another way.
        None => None,
    };
    // What:
    // On a non-Unix system no result pipe descriptor is opened, so the optional file is absent.
    // Why:
    // Windows has no `/proc/self/fd` descriptor to wrap; a later piece gives PowerShell its own route.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resultPipeFile = undefined;
    // ```
    #[cfg(not(unix))]
    let mut result_pipe_file: Option<File> = None;
    // What:
    // `ResultsFolder::from_existing_path(results_folder_path)` wraps the path `start` created
    // in an owner that removes the folder when dropped; `mut` lets `remove` mark it removed.
    // Why:
    // The folder lives as long as the worker, including a panic's unwind and the natural end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let resultsFolder = ResultsFolder.fromExistingPath(resultsFolderPath);
    // ```
    let mut results_folder: ResultsFolder = ResultsFolder::from_existing_path(results_folder_path);
    // What:
    // `?` after `load_configuration()` returns a failure early or takes the loaded configuration out.
    // Why:
    // The worker reads the same configuration folder `start` read, so rewrite and masking rules match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loaded = loadConfiguration();
    // ```
    let loaded = load_configuration()?;
    // What:
    // The struct literal takes out the prepared configuration and drops the notices.
    // Why:
    // The worker uses only the settings; notices were printed when `start` ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configuration = loaded.configuration;
    // ```
    let configuration: Configuration = loaded.configuration;
    // What:
    // `state_directory()` returns the state folder wrapped in `Option<PathBuf>`.
    // Why:
    // Results can still be written when no state folder is named, so the state folder is optional.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stateFolder = stateDirectory();
    // ```
    let state_folder: Option<PathBuf> = state_directory();
    // What:
    // `MachineThePromptRunsOn::as_it_is()` copies this process's environment into a machine view.
    // Why:
    // The tool-version switch decision reads folder names and environment variables through it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const machine = MachineThePromptRunsOn.asItIs();
    // ```
    let machine: MachineThePromptRunsOn = MachineThePromptRunsOn::as_it_is();
    // What:
    // `painting.map(ReservedRowsPainter::for_settings)` builds an optional painter from the settings `start` passed.
    // `Option::map` runs the constructor only when settings are present and keeps `None` otherwise.
    // Why:
    // Only bash and PowerShell on Linux get a painter; zsh, fish and PowerShell on Windows get `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const painter = painting === undefined ? undefined : new ReservedRowsPainter(painting);
    // ```
    let mut reserved_rows_painter: Option<ReservedRowsPainter> = painting.map(|settings| {
        // What:
        // `liveness_probe_file.as_ref().and_then(|probe| probe.try_clone().ok())` gives the painter its own duplicate of the liveness probe.
        // Why:
        // The painter stops waiting when the prompt ends while the main loop keeps its own probe for fish.
        let painter_liveness_probe: Option<File> = liveness_probe_file
            .as_ref()
            .and_then(|probe_file| return probe_file.try_clone().ok());
        return ReservedRowsPainter::for_settings(settings, painter_liveness_probe);
    });
    // What:
    // `mpsc::channel::<WorkerEvent>()` makes a queue and its two ends.
    // Why:
    // Segment threads and the liveness thread all report to the main loop through this one channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [sender, receiver] = channel<WorkerEvent>();
    // ```
    let (sender, receiver): (Sender<WorkerEvent>, Receiver<WorkerEvent>) =
        mpsc::channel::<WorkerEvent>();
    // What:
    // `sender.clone()` makes another writing end for the liveness thread, `move ||` moves the file into it,
    // and `thread::spawn` starts that thread.
    // Why:
    // A blocked read on the pipe must not stop the main loop from receiving segment results.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawnThread(() => { ...liveness read... });
    // ```
    #[cfg(unix)]
    let liveness_sender: Sender<WorkerEvent> = sender.clone();
    // What:
    // `liveness_ended_reader` is this same flag cloned for the liveness reader thread to set.
    // Why:
    // The main loop needs its own handle to read the ending mark the reader thread writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const livenessEndedReader = livenessEnded;
    // ```
    #[cfg(unix)]
    let liveness_ended_reader: Arc<AtomicBool> = liveness_ended.clone();
    #[cfg(unix)]
    thread::spawn(move || {
        // What:
        // `buf` is a small byte array the read may fill; `[u8; 64]` is a fixed array
        // whose siblings `Vec<u8>` and `&mut [u8]` are growable or borrowed.
        // Why:
        // The shell writes nothing to the pipe; the read only waits for zero bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buf = new Uint8Array(64);
        // ```
        let mut buf: [u8; 64] = [0_u8; 64];
        // What:
        // `loop { ... }` repeats the read until the pipe closes or fails.
        // Why:
        // A read can return early bytes or an interrupted error and the pipe stays open until EOF.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // What:
            // `liveness_file.read(&mut buf)` reads bytes and returns their count or an error;
            // `&mut buf` lends the buffer for writing.
            // Why:
            // A zero count is the operating system's EOF when every writing end closed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const read = readSync(livenessFd, buf);
            // ```
            let read_result: std::io::Result<usize> = liveness_file.read(&mut buf);
            match read_result {
                // What:
                // `Ok(0)` is the end of the pipe.
                // Why:
                // End of file ends the worker's group, as the design says,
                // because the shell closed its end of the liveness pipe.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (read === 0) { sender.send({ kind: 'pipe-closed' }); return; }
                // ```
                Ok(0) => {
                    // `liveness_ended_reader.store(true, Ordering::Relaxed)` marks the prompt ended for the main loop.
                    liveness_ended_reader.store(true, Ordering::Relaxed);
                    // `liveness_sender.send(WorkerEvent::PipeClosed)` hands the closure event to the main loop.
                    let _send_result = liveness_sender.send(WorkerEvent::PipeClosed);
                    return;
                }
                // What:
                // `Ok(bytes_read)` means some bytes arrived on the pipe;
                // newlines acknowledge notifications and any other byte stops the worker.
                // Why:
                // zsh writes an acknowledge newline after drawing a result,
                // while a bash hook's stop byte must still end the whole group at once.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bytes = buf.slice(0, bytes_read);
                // for (const byte of bytes) sender.send(byte === 0x0a ? { kind: 'result-acknowledged' } : { kind: 'pipe-closed' });
                // ```
                Ok(bytes_read) => {
                    // What:
                    // `saw_stop_byte` records whether any byte other than the acknowledgement arrived.
                    // Why:
                    // A stop byte still has to end the whole process group after any acknowledgements.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let sawStopByte = false;
                    // ```
                    let mut saw_stop_byte: bool = false;
                    // What:
                    // `buf.iter().take(bytes_read)` borrows the received bytes as an iterator ending after this read;
                    // `received_byte_ref` borrows one byte and `*received_byte_ref` reads its value.
                    // Why:
                    // Walking each received byte lets a newline acknowledge a notification and any other byte stop the worker.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (const byte of buf.slice(0, bytesRead)) { ... }
                    // ```
                    for received_byte_ref in buf.iter().take(bytes_read) {
                        // `*received_byte_ref` copies out the one byte behind the borrowed reference.
                        let received_byte: u8 = *received_byte_ref;
                        if received_byte == RESULT_ACKNOWLEDGED_BYTE {
                            // `liveness_sender.send(WorkerEvent::ResultAcknowledged)` tells the main loop one result was drawn.
                            let _send_result = liveness_sender.send(WorkerEvent::ResultAcknowledged);
                        } else {
                            saw_stop_byte = true;
                        }
                    }
                    if saw_stop_byte {
                        // `liveness_ended_reader.store(true, Ordering::Relaxed)` marks the prompt ended for the main loop.
                        liveness_ended_reader.store(true, Ordering::Relaxed);
                        // `liveness_sender.send(WorkerEvent::PipeClosed)` hands the stop event to the main loop.
                        let _send_result = liveness_sender.send(WorkerEvent::PipeClosed);
                        return;
                    }
                }
                // What:
                // `Err(error) if error.kind() == std::io::ErrorKind::Interrupted` matches a signal-interrupted read.
                // `continue` starts the loop again without treating it as closure.
                // Why:
                // A signal may interrupt a blocking read while the pipe is still open.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (error.code === 'EINTR') continue;
                // ```
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                // What:
                // Any other read error means this process can no longer watch the pipe.
                // Why:
                // Treating it as closure ends the whole group rather than leaving an unwatched worker.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sender.send({ kind: 'pipe-closed' });
                // ```
                Err(_error) => {
                    // `liveness_ended_reader.store(true, Ordering::Relaxed)` marks the prompt ended for the main loop.
                    liveness_ended_reader.store(true, Ordering::Relaxed);
                    let _send_result = liveness_sender.send(WorkerEvent::PipeClosed);
                    return;
                }
            }
        }
    });
    // What:
    // On Windows a thread reads this worker's standard input until it reaches end of file.
    // Why:
    // The shell holds the pipe's writing end for this prompt and closes it at prompt end,
    // and a shell that exits or is killed closes it too, so this read reports the same ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === 'win32') {
    //   spawnThread(() => {
    //     const stdin = process.stdin;
    //     const bytes = new Uint8Array(64);
    //     while (true) {
    //       const read = stdin.read(bytes);
    //       if (read <= 0) { sender.send({ kind: 'pipe-closed' }); return; }
    //     }
    //   });
    // }
    // ```
    #[cfg(windows)]
    {
        // `sender.clone()` gives the standard-input watcher its own writing end.
        let standard_input_sender: Sender<WorkerEvent> = sender.clone();
        // What:
        // `thread::spawn(move || { ... })` starts a thread that blocks on standard input.
        // Why:
        // Waiting for end of file must not stop the main loop receiving segment results.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawnThread(() => { ...stdin read... });
        // ```
        thread::spawn(move || {
            // `stdin` borrows this process's standard input, which is the shell's pipe on Windows.
            let mut stdin = std::io::stdin();
            // What:
            // `buf` is a small byte array the read may fill; `[u8; 64]` is a fixed array
            // whose siblings `Vec<u8>` and `&mut [u8]` are growable or borrowed.
            // Why:
            // The shell writes nothing, so the read only waits for the zero-byte end-of-file answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const buf = new Uint8Array(64);
            // ```
            let mut buf: [u8; 64] = [0_u8; 64];
            // `loop { ... }` repeats the read until the pipe ends or fails.
            loop {
                // `stdin.read(&mut buf)` reads bytes and returns their count or an error;
                // `&mut buf` lends the buffer for writing.
                let read_result: std::io::Result<usize> = stdin.read(&mut buf);
                // What:
                // `match read_result` treats end of file or any read error as the prompt ending.
                // Why:
                // A closed pipe or a dead shell must end the worker and every process in its job.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (read.error || read.count === 0) { sender.send({ kind: 'pipe-closed' }); return; }
                // ```
                match read_result {
                    // `Ok(_bytes)` means end of file or bytes arrived, either of which ends this prompt.
                    Ok(_bytes) => {
                        // `standard_input_sender.send(WorkerEvent::PipeClosed)` hands the closure event to the main loop.
                        let _send_result = standard_input_sender.send(WorkerEvent::PipeClosed);
                        // `return` leaves the watcher thread after its one event.
                        return;
                    }
                    // `Err(error) if error.kind() == ErrorKind::Interrupted` retries an interrupted read.
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    // Any other read error means the shell's pipe can no longer be watched, so the prompt ends.
                    Err(_error) => {
                        // `standard_input_sender.send(WorkerEvent::PipeClosed)` hands the closure event to the main loop.
                        let _send_result = standard_input_sender.send(WorkerEvent::PipeClosed);
                        // `return` leaves the watcher thread after its one event.
                        return;
                    }
                }
            }
        });
    }
    // What:
    // `if let Some(pid) = shell_process` starts one thread that watches the fish shell end.
    // Why:
    // Fish cannot hold the liveness pipe's writing end open, so the worker also ends when the shell process itself ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (shellProcess !== undefined) {
    //   const pidfd = pidfdOpen(shellProcess);
    //   spawnThread(() => { waitForReadable(pidfd); sender.send({ kind: 'pipe-closed' }); });
    // }
    // ```
    #[cfg(unix)]
    if let Some(pid) = shell_process {
        // `pidfd_open(pid, PidfdFlags::empty())` asks the kernel for a descriptor naming that process.
        if let Ok(pidfd) = pidfd_open(pid, PidfdFlags::empty()) {
            // `sender.clone()` gives the watcher thread its own writing end.
            let shell_sender: Sender<WorkerEvent> = sender.clone();
            // `thread::spawn(move || { ... })` waits on the descriptor until the process ends.
            thread::spawn(move || {
                // `watched` is the one-entry poll list: a readable pidfd means the process ended.
                let mut watched: [PollFd<'_>; 1] = [PollFd::new(&pidfd, PollFlags::IN)];
                // What:
                // `poll(&mut watched, None)` blocks with no timeout until the shell ends.
                // Why:
                // The worker's group must end even if the shell was killed without running its exit handler.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await waitForReadable(pidfd);
                // ```
                let _poll_result: Result<usize, rustix::io::Errno> = poll(&mut watched, None);
                // `shell_sender.send(WorkerEvent::PipeClosed)` hands the end event to the main loop.
                let _send_result = shell_sender.send(WorkerEvent::PipeClosed);
            });
        }
    }
    // What:
    // `remaining` counts slow segments whose result or no-result event has not arrived yet.
    // `usize` is the whole number type `len` and collection counts use on this platform;
    // its siblings `u32` and `i64` would need conversions from those counts.
    // Why:
    // The worker ends by itself exactly when every started segment has reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let remaining = 0;
    // ```
    let mut remaining: usize = 0;
    // What:
    // `pending_result_acknowledgements` counts the results the shell was notified of and has not yet drawn.
    // `usize` matches the other segment and notification counts here
    // (its siblings `u32` and `i64` would need casts).
    // Why:
    // The worker keeps the results folder until the shell finishes reading each notified result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pendingResultAcknowledgements = 0;
    // ```
    let mut pending_result_acknowledgements: usize = 0;
    // What:
    // `configuration.segments.get("git-status")` borrows the optional settings for the built-in `git-status` segment.
    // Why:
    // The shipped default lists `git-status` in its lines without a `segments` entry,
    // so starting it always is what the configuration calls for, and a rewrite is optional.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitStatusSettings = configuration.segments.get('git-status');
    // ```
    let git_status_settings = configuration.segments.get("git-status");
    // What:
    // `if configuration.is_named_by_any_line("git-status")` checks whether any configured line names this built-in segment.
    // Why:
    // A segment that no line names must start no process,
    // so Git runs only when a line would show its value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (configuration.isNamedByAnyLine('git-status')) { ... }
    // ```
    if configuration.is_named_by_any_line("git-status") {
        // What:
        // `start_git_status(&working_folder)` starts the child and returns `Result<RunningGitStatus, io::Error>`.
        // `match` handles a started child and a spawn failure; the failure gives no result.
        // Why:
        // Starting here, before any thread waits, lets Git run at the same time as every other segment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const running = startGitStatus(workingFolder); ... } catch { /* no result */ }
        // ```
        match start_git_status(&working_folder) {
            Ok(mut running_git_status) => {
                // `remaining += 1` adds this segment to the count of awaited results.
                remaining += 1;
                // What:
                // `String::from("git-status")` copies the segment name into an owned `String`.
                // Why:
                // The thread sends the name back after the borrowed configuration is gone.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const segmentName = 'git-status';
                // ```
                let segment_name: String = String::from("git-status");
                // What:
                // `.clone()` copies the optional compiled rewrite so the thread owns it.
                // Why:
                // The rewrite must outlive the borrowed settings and be available when Git finishes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const rewrite = gitStatusSettings.rewrite;
                // ```
                let rewrite: Option<CompiledRewrite> =
                    git_status_settings.and_then(|settings| return settings.rewrite.clone());
                // `sender.clone()` gives this thread its own writing end.
                let segment_sender: Sender<WorkerEvent> = sender.clone();
                // What:
                // `thread::spawn(move || { ... })` starts a thread that moves the child handle, name, rewrite and sender.
                // Why:
                // The main loop can keep receiving other segments while this thread blocks in `finish`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // spawnThread(() => {
                //   const status = running.finish();
                //   const text = status === undefined ? undefined : visible(rewrite ? rewrite.apply(gitStatusText(status)) : gitStatusText(status));
                //   sender.send({ kind: 'segment', segmentName, text });
                // });
                // ```
                thread::spawn(move || {
                    // What:
                    // `running_git_status.finish()` consumes or borrows the handle and gives `Option<GitStatus>`,
                    // or `None` when Git failed or was ended early.
                    // Why:
                    // The design says a failing or ended Git status gives no result.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const status = running.finish();
                    // ```
                    let status: Option<GitStatus> = running_git_status.finish();
                    // What:
                    // `match status` builds the result text for a finished status and `None` for no status.
                    // Why:
                    // The result sent to the main loop carries either the rewritten visible text or no result.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const text = status === undefined ? undefined : visible(textAfterRewrite(rewrite, gitStatusText(status)));
                    // ```
                    let text: Option<String> = match status {
                        Some(git_status) => {
                            // `git_status_text(&git_status)` borrows the status and returns Starship's default status marks.
                            let summary: String = git_status_text(&git_status);
                            // What:
                            // `rewrite.as_ref()` borrows the optional rewrite as `Option<&CompiledRewrite>`.
                            // Why:
                            // `text_after_rewrite` only reads the rewrite while applying it.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const rewritten = textAfterRewrite(rewrite, summary);
                            // ```
                            let rewritten: String = text_after_rewrite(rewrite.as_ref(), summary);
                            // `Some(visible(&rewritten))` wraps the visible owned text as present.
                            Some(visible(&rewritten))
                        }
                        // What:
                        // `None` is the absent case of `Option`.
                        // Why:
                        // A failed Git child gives no result to write.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // undefined;
                        // ```
                        None => None,
                    };
                    // What:
                    // `WorkerEvent::SegmentFinished { ... }` constructs the finished-segment event.
                    // `segment_sender.send(...)` hands it to the main loop; `let _ =` ignores a closed channel.
                    // Why:
                    // The main loop writes the text and counts this segment as done.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // segmentSender.send({ kind: 'segment', segmentName, text });
                    // ```
                    let _send_result = segment_sender.send(WorkerEvent::SegmentFinished {
                        segment_name,
                        text,
                    });
                });
            }
            // What:
            // `Err(_error)` means the Git child could not start.
            // Why:
            // A missing Git gives no result and is not counted as an awaited segment.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // no result, nothing to count
            // ```
            Err(_error) => {}
        }
    }
    // The `if contains_key("gcloud")` block starts the Google Cloud file reading in its own thread.
    if configuration.segments.contains_key("gcloud") {
        // `remaining += 1` awaits this segment's result event.
        remaining += 1;
        // `String::from("gcloud")` owns the segment name for the thread.
        let segment_name: String = String::from("gcloud");
        // `configuration.clone()` copies the masking rules and segment writes for the thread.
        let gcloud_configuration: Configuration = configuration.clone();
        // `sender.clone()` gives the gcloud thread its own writing end.
        let segment_sender: Sender<WorkerEvent> = sender.clone();
        // What:
        // `thread::spawn(move || { ... })` runs the file reading beside the children already started.
        // Why:
        // The Google Cloud files are read at the same time as Git and the tool commands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawnThread(() => {
        //   const values = readGoogleCloudAccountAndRegion();
        //   const text = gcloudText(configuration, values);
        //   sender.send({ kind: 'segment', segmentName, text });
        // });
        // ```
        thread::spawn(move || {
            // `read_google_cloud_account_and_region()` reads this process's environment and files.
            let values = read_google_cloud_account_and_region();
            // `gcloud_text(&gcloud_configuration, &values)` borrows both and gives the masked rewritten text or `None`.
            let masked_text: Option<String> = gcloud_text(&gcloud_configuration, &values);
            // What:
            // `.unwrap_or_default()` turns `None`, meaning neither account nor region was found, into an empty owned `String`.
            // Why:
            // Reading the Google Cloud files is a completed check: no known value replaces the folder's old value and clears its mark.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = gcloudText(configuration, values) ?? '';
            // ```
            let found_text: String = masked_text.unwrap_or_default();
            // `Some(found_text)` wraps the completed check's text, possibly empty, as a fresh result.
            let text: Option<String> = Some(found_text);
            // `WorkerEvent::SegmentFinished { ... }` carries the result to the main loop.
            let _send_result = segment_sender.send(WorkerEvent::SegmentFinished {
                segment_name,
                text,
            });
        });
    }
    // What:
    // `for (segment_name, settings) in &configuration.segments` borrows each configured segment pair.
    // Why:
    // Every switched-on tool-version entry with a command starts here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [segmentName, settings] of configuration.segments) { ... }
    // ```
    for (segment_name, settings) in &configuration.segments {
        // What:
        // `if segment_name == "git-status" || segment_name == "gcloud"` skips the two segments this file started already.
        // Why:
        // They are slow segments with their own start code and must not start twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (segmentName === 'git-status' || segmentName === 'gcloud') continue;
        // ```
        if segment_name == "git-status" || segment_name == "gcloud" {
            continue;
        }
        // What:
        // `if !configuration.is_named_by_any_line(segment_name)` checks whether any configured line names this segment.
        // Why:
        // A segment that no line names must start no process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!configuration.isNamedByAnyLine(segmentName)) continue;
        // ```
        if !configuration.is_named_by_any_line(segment_name) {
            continue;
        }
        // What:
        // `if is_a_code_backed_tool_version(segment_name)` tests whether this name is one of the seven tools whose value comes from code.
        // Why:
        // Those seven entries give their values through their code when switched on, not through a `run` list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isACodeBackedToolVersion(segmentName)) { ... }
        // ```
        if is_a_code_backed_tool_version(segment_name) {
            // What:
            // `code_backed_entry_is_switched_on` checks the entry's switches and keeps an empty default `package` entry on.
            // Why:
            // A code-backed entry runs only when its configuration switches it on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!codeBackedEntryIsSwitchedOn(segmentName, workingFolder, machine, settings.switches)) continue;
            // ```
            if !code_backed_entry_is_switched_on(
                segment_name,
                &working_folder,
                &machine,
                &settings.switches,
            ) {
                continue;
            }
            // `remaining += 1` awaits this entry's result event.
            remaining += 1;
            // `.clone()` copies the entry's name into an owned thread argument.
            let segment_name_owned: String = segment_name.clone();
            // `.clone()` copies the entry's optional rewrite into the thread.
            let rewrite: Option<CompiledRewrite> = settings.rewrite.clone();
            // `sender.clone()` gives this entry's thread its own writing end.
            let segment_sender: Sender<WorkerEvent> = sender.clone();
            // `.clone()` copies the working folder into the thread.
            let code_backed_folder: PathBuf = working_folder.clone();
            // `.clone()` copies the machine view into the thread so its readers see the same snapshot.
            let code_backed_machine: MachineThePromptRunsOn = machine.clone();
            // What:
            // `thread::spawn(move || { ... })` starts the thread that reads this code-backed value.
            // Why:
            // The main loop receives whichever segment finishes first while slower readers keep running.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // spawnThread(() => {
            //   const text = readACodeBackedToolVersionResult(segmentNameOwned, codeBackedFolder, codeBackedMachine, rewrite);
            //   sender.send({ kind: 'segment', segmentName: segmentNameOwned, text });
            // });
            // ```
            thread::spawn(move || {
                // `read_a_code_backed_tool_version_result` reads the value through its reader, applies the rewrite and makes it visible.
                let found_value: Option<String> = read_a_code_backed_tool_version_result(
                    &segment_name_owned,
                    &code_backed_folder,
                    &code_backed_machine,
                    rewrite.as_ref(),
                );
                // What:
                // `.unwrap_or_default()` turns a reader's `None` into an empty owned `String`.
                // Why:
                // The reader checked the folder and environment and found no value,
                // so the empty fresh result replaces the kept old value instead of leaving its mark.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const value = readACodeBackedToolVersionResult(...) ?? '';
                // ```
                let value_text: String = found_value.unwrap_or_default();
                // `Some(value_text)` wraps the completed reader's text, possibly empty, as a fresh result.
                let text: Option<String> = Some(value_text);
                // `WorkerEvent::SegmentFinished { ... }` carries the result to the main loop.
                let _send_result = segment_sender.send(WorkerEvent::SegmentFinished {
                    segment_name: segment_name_owned,
                    text,
                });
            });
            // `continue` moves on to the next configured segment.
            continue;
        }
        // What:
        // `let Some(run) = &settings.run else { continue; }` borrows the entry's command list
        // or skips a segment with no command, such as a code-backed version or a known-at-once segment.
        // Why:
        // Only declared tool-version entries with a command start a child here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const run = settings.run;
        // if (run === undefined) continue;
        // ```
        let Some(run) = &settings.run else {
            continue;
        };
        // What:
        // `entry_is_switched_on(&working_folder, &machine, &settings.switches)` decides whether the folder and environment switch this entry on.
        // Why:
        // Only a switched-on entry's command should start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!entryIsSwitchedOn(workingFolder, machine, settings.switches)) continue;
        // ```
        if !entry_is_switched_on(&working_folder, &machine, &settings.switches) {
            continue;
        }
        // What:
        // `.clone()` copies the optional compiled output pattern into an owned value.
        // Why:
        // `start_entry_command` takes the pattern by value so the handle owns it until the command ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outputPattern = settings.outputPattern;
        // ```
        let output_pattern: Option<OutputPattern> = settings.output_pattern.clone();
        // What:
        // `match start_entry_command(...)` starts the child; `Some(started)` binds the handle and `None` skips a missing program.
        // `&working_folder` lends the folder, `run` borrows the command list, `&machine` lends the environment, and `output_pattern` moves in.
        // Why:
        // A command that cannot start gives no result, while a started child is awaited on its own thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = startEntryCommand(workingFolder, run, machine, outputPattern);
        // if (started === undefined) continue;
        // ```
        let started_command: StartedCommand =
            match start_entry_command(&working_folder, run, &machine, output_pattern) {
                // What:
                // `Some(started)` is a started child handle.
                // Why:
                // It moves into a thread that waits for its version text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // started;
                // ```
                Some(started) => started,
                // What:
                // `None` means the program was missing or the command empty.
                // Why:
                // No child started, so this segment gives no result and is not awaited.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue;
                // ```
                None => continue,
            };
        // `remaining += 1` awaits this entry's result event.
        remaining += 1;
        // `.clone()` copies the entry's name into an owned thread argument.
        let segment_name_owned: String = segment_name.clone();
        // `.clone()` copies the entry's optional rewrite into the thread.
        let rewrite: Option<CompiledRewrite> = settings.rewrite.clone();
        // `sender.clone()` gives this entry's thread its own writing end.
        let segment_sender: Sender<WorkerEvent> = sender.clone();
        // What:
        // `thread::spawn(move || { ... })` starts the thread that waits for the command's output.
        // Why:
        // The main loop receives whichever segment finishes first while slower commands keep running.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawnThread(() => {
        //   const version = started.result();
        //   const text = version === undefined ? undefined : visible(textAfterRewrite(rewrite, version));
        //   sender.send({ kind: 'segment', segmentName: segmentNameOwned, text });
        // });
        // ```
        thread::spawn(move || {
            // What:
            // `started_command.completed_result()` consumes the handle, waits for the child and reads its text,
            // giving `Option<String>` with an empty text for a successful run with nothing to show
            // and `None` for a failed or ended child.
            // Why:
            // A completed empty check replaces the kept value, while a failed child keeps it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const version = started.completedResult();
            // ```
            let version: Option<String> = started_command.completed_result();
            // `match version` turns the optional version into the optional rewritten visible result text.
            let text: Option<String> = match version {
                Some(version_text) => {
                    // What:
                    // `rewrite.as_ref()` borrows the optional rewrite for `text_after_rewrite`.
                    // Why:
                    // The rewrite is only read while the result text is built.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const rewritten = textAfterRewrite(rewrite, versionText);
                    // ```
                    let rewritten: String = text_after_rewrite(rewrite.as_ref(), version_text);
                    // `Some(visible(&rewritten))` wraps the visible rewritten text (possibly empty) as present.
                    Some(visible(&rewritten))
                }
                // `None` means the command failed or was ended, so its old value stays.
                None => None,
            };
            // `WorkerEvent::SegmentFinished { ... }` carries the result to the main loop.
            let _send_result = segment_sender.send(WorkerEvent::SegmentFinished {
                segment_name: segment_name_owned,
                text,
            });
        });
    }
    // What:
    // `if remaining == 0` checks whether no slow segment was started or all failed to start.
    // Why:
    // The worker ends by itself when there is nothing left to wait for, without waiting for the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (remaining === 0) { resultsFolder.remove(); return; }
    // ```
    if remaining == 0 {
        // `results_folder.remove()?` removes the folder and returns any failure to the caller.
        results_folder.remove()?;
        // `Ok(())` constructs the success variant with no value.
        // Why:
        // Every segment has finished (or none started), so the worker ends normally.
        return Ok(());
    }
    // What:
    // `loop { ... }` receives events until every segment reported or the pipe closes.
    // Why:
    // Each event is one segment reaching its result or the shell ending the prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:
        // `receiver.recv()` blocks until one event arrives and returns `Result<WorkerEvent, RecvError>`.
        // `match` breaks the loop when every sending end dropped, which should not happen before all results.
        // Why:
        // The main thread sleeps on the channel instead of polling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const event = await channel.receive();
        // ```
        let event: WorkerEvent = match receiver.recv() {
            Ok(event) => event,
            Err(_closed) => break,
        };
        // What:
        // `match event` handles the three kinds: a segment result,
        // one result acknowledged by the shell, or the pipe's closure.
        // Why:
        // A result is written and counted,
        // an acknowledgement lets the worker end after the shell has drawn the last result,
        // and closure removes the folder and ends the group.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (event.kind) { ... }
        // ```
        match event {
            #[cfg(unix)]
            WorkerEvent::ResultAcknowledged => {
                // What:
                // `pending_result_acknowledgements.saturating_sub(1)` subtracts one and stops at zero.
                // Why:
                // The shell drew one notified result, so the folder can be removed once all are.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pendingResultAcknowledgements = Math.max(0, pendingResultAcknowledgements - 1);
                // ```
                pending_result_acknowledgements = pending_result_acknowledgements.saturating_sub(1);
                // What:
                // `if remaining == 0 && pending_result_acknowledgements == 0` asks whether every segment
                // finished and the shell drew every notified result.
                // Why:
                // Only then can the worker end by itself and remove the results folder safely.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (remaining === 0 && pendingResultAcknowledgements === 0) break;
                // ```
                if remaining == 0 && pending_result_acknowledgements == 0 {
                    break;
                }
            }
            WorkerEvent::PipeClosed => {
                // What:
                // `results_folder.remove()` removes the prompt's results folder before the process is killed.
                // `let _ = ...` discards a cleanup failure because the group must end regardless.
                // Why:
                // A killed process's drop step cannot run, so the folder is removed explicitly first.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // try { resultsFolder.remove(); } catch {}
                // ```
                // `liveness_path_to_remove.remove_now()` removes fish's named pipe before the process is killed.
                liveness_path_to_remove.remove_now();
                let _remove_result = results_folder.remove();
                // What:
                // On Windows `worker_job_object.end_every_process_in_the_job()` closes the last job handle.
                // Why:
                // The kill-on-close limit then ends Git's children, a tool's children and the worker itself.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (process.platform === 'win32') return workerJobObject.endEveryProcessInTheJob();
                // ```
                #[cfg(windows)]
                {
                    return worker_job_object.end_every_process_in_the_job();
                }
                // What:
                // `kill_current_process_group(Signal::KILL)` sends SIGKILL to every process in the worker's process group,
                // the worker itself included.
                // Why:
                // The design says the worker ends its whole group and itself when it sees the pipe closed,
                // ending Git's children and a tool's children together.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // process.kill(0, 'SIGKILL');
                // ```
                #[cfg(unix)]
                let _kill_result = kill_current_process_group(Signal::KILL);
                // What:
                // `Err(String::from(...))` returns a failure if the kill call somehow returned.
                // Why:
                // The signal normally ends this process at once, and this branch only runs if that failed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new Error('the liveness pipe closed');
                // ```
                #[cfg(unix)]
                return Err(String::from(
                    "the worker's liveness pipe closed and the process group did not end with it",
                ));
            }
            WorkerEvent::SegmentFinished {
                segment_name,
                text,
            } => {
                // What:
                // `if let Some(result_text) = text` runs when the segment reached a fresh result,
                // including an empty text that says the check found nothing to show.
                // Why:
                // A failed segment sends `None` and keeps its old value; a completed empty result replaces it and clears its mark.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (text !== undefined) { writeAResult(...); }
                // ```
                if let Some(result_text) = text {
                    // What:
                    // `write_a_result` writes the result (even empty) and records it as the folder's last value
                    // or removes that value when the text is empty;
                    // `results_folder.path()` borrows the folder path, `state_folder.as_deref()` lends the optional state folder as `Option<&Path>`.
                    // Why:
                    // The shell reads the result now and the next prompt can show it until a fresh one arrives.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // writeAResult(resultsFolder.path(), workingFolder, stateFolder, segmentName, resultText);
                    // ```
                    let changes_what_is_shown: bool = write_a_result(
                        results_folder.path(),
                        &working_folder,
                        state_folder.as_deref(),
                        &segment_name,
                        &result_text,
                    );
                    // What:
                    // `if changes_what_is_shown` runs the notifications and repaint only when the prompt changes visibly.
                    // Why:
                    // An empty fresh result with no kept value behind it leaves the prompt as it was,
                    // so no shell needs a redundant repaint or signal.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (changesWhatIsShown) { /* notify and paint */ }
                    // ```
                    if changes_what_is_shown {
                        // What:
                        // `if let Some(result_pipe) = result_pipe_file.as_mut()` writes one notification line
                        // when the shell watches a result pipe.
                        // Why:
                        // zsh's `zle -F` handler wakes on this line and redraws the prompt without a key press.
                        // A closed pipe is ignored so the worker still finishes its other segments.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // try { resultPipeFile?.write(RESULT_NOTIFICATION_LINE); } catch {}
                        // ```
                        if let Some(result_pipe) = result_pipe_file.as_mut() {
                            // What:
                            // `write_all` writes the whole notification line and `flush` pushes it into the pipe now;
                            // `.and_then(...)` runs the flush only after the write succeeds and `.is_ok()` asks whether both did.
                            // Why:
                            // Only a notification the shell can receive gets a pending acknowledgement to wait for.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const notified = (() => { try { resultPipe.write(line); resultPipe.flush(); return true; } catch { return false; } })();
                            // ```
                            let notified: std::io::Result<()> = result_pipe
                                .write_all(RESULT_NOTIFICATION_LINE)
                                .and_then(|_written| return result_pipe.flush());
                            if notified.is_ok() {
                                pending_result_acknowledgements += 1;
                            }
                        }
                        // What:
                        // `if shell_process.is_some()` counts one pending acknowledgement before
                        // `SIGUSR1` tells fish a result is stored.
                        // Why:
                        // fish writes one acknowledgement newline for each result its next draw
                        // finds in the folder, so the folder stays until fish has drawn the result.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (shellProcess !== undefined) pendingResultAcknowledgements += 1;
                        // ```
                        #[cfg(unix)]
                        if shell_process.is_some() {
                            // `pending_result_acknowledgements += 1` adds the result fish will acknowledge.
                            pending_result_acknowledgements += 1;
                        }
                        // What:
                        // On Windows `std::io::stdout()` borrows this worker's standard output,
                        // `write_all` writes the fixed result line, and `flush` pushes it out now.
                        // Why:
                        // The PowerShell hook reads each line as a fresh result and repaints;
                        // a failed write cannot stop the worker from finishing its other segments.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (process.platform === 'win32') {
                        //   try { process.stdout.write(WINDOWS_RESULT_NOTIFICATION_LINE); } catch {}
                        // }
                        // ```
                        #[cfg(windows)]
                        {
                            // `result_stdout` borrows standard output for this one notification.
                            let mut result_stdout = std::io::stdout();
                            // `_notified` keeps the write result to ignore a closed pipe.
                            let _notified: std::io::Result<()> =
                                result_stdout.write_all(WINDOWS_RESULT_NOTIFICATION_LINE);
                            // `_flushed` keeps the flush result so the line leaves the buffer immediately.
                            let _flushed: std::io::Result<()> = result_stdout.flush();
                        }
                        // What:
                        // `if let Some(pid) = shell_process` sends fish `SIGUSR1` while the liveness reader has not marked the prompt ended.
                        // Why:
                        // Fish's `--on-signal SIGUSR1` handler asks for a repaint so a late result shows without a key press.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (shellProcess !== undefined && !livenessEnded.value) {
                        //   kill(shellProcess, 'SIGUSR1');
                        // }
                        // ```
                        #[cfg(unix)]
                        if let Some(pid) = shell_process {
                            // `liveness_ended.load(Ordering::Relaxed)` reads whether the liveness reader has seen the end.
                            if !liveness_ended.load(Ordering::Relaxed) {
                                // `kill_process(pid, Signal::USR1)` delivers fish's repaint signal;
                                // `let _ = ...` ignores a shell that ended just before the signal.
                                let _signal_result: Result<(), rustix::io::Errno> =
                                    kill_process(pid, Signal::USR1);
                            }
                        }
                        // What:
                        // `if let Some(painter) = reserved_rows_painter.as_mut()` paints when this prompt belongs to bash or PowerShell on Linux.
                        // Why:
                        // Each result that arrives repaints the reserved rows with the rows `render` would draw at that moment.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // painter?.paint(configuration, workingFolder, machine, resultsFolder.path(), stateFolder);
                        // ```
                        if let Some(painter) = reserved_rows_painter.as_mut() {
                            // `painter.paint(...)` draws through the shared render and writes to the shell's terminal.
                            painter.paint(
                                &configuration,
                                &working_folder,
                                &machine,
                                results_folder.path(),
                                state_folder.as_deref(),
                            );
                        }
                    }
                }
                // What:
                // `remaining.saturating_sub(1)` subtracts one but stops at zero instead of wrapping.
                // Why:
                // The worker ends when the count reaches zero, and a stray extra event cannot underflow it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // remaining = Math.max(0, remaining - 1);
                // ```
                remaining = remaining.saturating_sub(1);
                // What:
                // `remaining == 0 && pending_result_acknowledgements == 0` asks whether every started segment
                // reported and no notified result is still waiting to be drawn.
                // `break` leaves the receive loop.
                // Why:
                // The worker ends by itself when every segment has its result and the shell drew it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (remaining === 0 && pendingResultAcknowledgements === 0) break;
                // ```
                if remaining == 0 && pending_result_acknowledgements == 0 {
                    break;
                }
            }
        }
    }
    // `liveness_path_to_remove.remove_now()` removes fish's named pipe at the worker's natural end.
    liveness_path_to_remove.remove_now();
    // What:
    // `results_folder.remove()?` removes the folder at the worker's natural end.
    // Why:
    // The design says the results folder is removed when the worker ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resultsFolder.remove();
    // ```
    results_folder.remove()?;
    // What:
    // `Ok(())` wraps the finished work as success.
    // Why:
    // The worker ends with exit status zero when every segment gave its answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
