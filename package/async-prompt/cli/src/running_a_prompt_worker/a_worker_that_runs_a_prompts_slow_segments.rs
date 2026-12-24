//! What:
//! Runs one prompt's worker process:
//! starts every slow segment at once,
//! writes each result as it arrives,
//! ends the whole process group when the shell's liveness pipe closes or the
//! hook writes a stop byte through it,
//! and keeps the results until then for a shell that can draw its prompt again.
//! For bash,
//! which never reads them again,
//! it ends by itself once every segment has its result.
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

/// Import the byte-reading trait.
/// What:
/// `Read` gives `read` to types that can lend bytes;
/// `Write` is the sibling trait that accepts them.
/// Why:
/// The liveness reader thread blocks in `read` and sees the pipe close as zero bytes,
/// on Unix on the liveness descriptor and on Windows on the worker's standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs';
/// ```
use std::io::Read;
/// Import the byte-writing trait.
/// What:
/// `Write` gives `write_all` and `flush` to types that can accept bytes;
/// `Read` is the sibling trait that lends bytes.
/// Why:
/// The main loop writes one notification line to the result pipe for zsh or to standard output for PowerShell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeSync } from 'node:fs';
/// ```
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

/// Import the borrowed path type.
/// What:
/// `Path` borrows a file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The worker hands borrowed paths to helpers without giving up the owned folders it keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
#[cfg(unix)]
use std::path::Path;
/// Import the owned path type.
/// What:
/// `PathBuf` owns its text and can grow;
/// its sibling `Path` only borrows a path.
/// Why:
/// The worker keeps the results folder,
/// working folder and state folder paths past the call that received them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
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
    RecvTimeoutError,
    Sender,
};

/// Import the shared reference counter.
/// What:
/// `Arc` counts references shared between threads and frees the value when the last one drops;
/// its sibling `Rc` counts references on one thread only.
/// Why:
/// The liveness reader thread and the main loop share the ended flag and the liveness path holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared object reference serves this role in Node.
/// ```
#[cfg(unix)]
use std::sync::Arc;
/// Import the atomic boolean.
/// What:
/// `AtomicBool` is a true/false value changed safely from several threads;
/// its sibling `Cell<bool>` is not safe to share across threads.
/// Why:
/// The liveness reader thread marks the prompt ended once it reads a stop byte or the pipe closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared `{ value: boolean }` object serves this role in Node.
/// ```
#[cfg(unix)]
use std::sync::atomic::AtomicBool;
/// Import the atomic ordering enum.
/// What:
/// `Ordering` says how strictly an atomic change is ordered against other memory;
/// its siblings are the other memory-order constants such as `Relaxed` and `SeqCst`.
/// Why:
/// The main loop reads the ended flag with an ordering that sees the reader thread's write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript's single-threaded model has no memory ordering.
/// ```
#[cfg(unix)]
use std::sync::atomic::Ordering;

/// Import the span of time type.
/// What:
/// `Duration` is a span of time (sibling:
/// `Instant`,
/// a moment).
/// Why:
/// The main loop waits for a limited time while fish still has a result to draw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A span is a plain number of milliseconds.
/// ```
use std::time::Duration;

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

/// Import the worker's queue events and liveness path owner.
/// What:
/// `WorkerEvent` is what the main loop receives,
/// and `LivenessPathToRemove` removes fish's named-pipe path when the worker ends.
/// Why:
/// The worker loop matches on those events and owns that path for its whole life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkerEvent, LivenessPathToRemove } from './worker_events_and_the_liveness_path.ts';
/// ```
use crate::running_a_prompt_worker::worker_events_and_the_liveness_path::{
    LivenessPathToRemove,
    WorkerEvent,
};

/// Import the count of results fish has still to draw.
/// What:
/// `ResultsFishHasToDraw` says after which pause fish is to be asked again.
/// Why:
/// The main loop is where results are written and drawings are heard of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ResultsFishHasToDraw } from './asking_fish_to_draw_until_every_result_is_shown.ts';
/// ```
#[cfg(unix)]
use crate::running_a_prompt_worker::asking_fish_to_draw_until_every_result_is_shown::ResultsFishHasToDraw;

/// Import the slow-segment starter.
/// What:
/// `start_every_slow_segment` starts every configured slow segment at once and returns the count started.
/// Why:
/// The main loop only waits for results;
/// the segment-starting work lives in that function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startEverySlowSegment } from './starting_every_slow_segment.ts';
/// ```
use crate::running_a_prompt_worker::starting_every_slow_segment::start_every_slow_segment;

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

/// Import the shell names.
/// What:
/// `PromptShell` is the list of shells this program draws for,
/// one of which `start` names.
/// Why:
/// PowerShell on Linux can draw its prompt again and bash cannot,
/// and both come with the same painting settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptShell } from '../making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the kept state of one folder.
/// What:
/// `KeptForFolder` holds the rows each window width needed and the last value of each slow segment.
/// Why:
/// The worker reads which segments have a kept value before it starts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeptForFolder } from '../keeping_what_a_folder_needed/kept_for_a_folder.ts';
/// ```
use crate::keeping_what_a_folder_needed::kept_for_a_folder::KeptForFolder;

/// Import the reader of that state.
/// What:
/// `read_kept_state` reads a folder's state file and gives an empty state for a missing or broken one.
/// Why:
/// A state that cannot be read must not stop the prompt's segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptState } from '../keeping_what_a_folder_needed/reading_and_writing_a_folders_state.ts';
/// ```
use crate::keeping_what_a_folder_needed::reading_and_writing_a_folders_state::read_kept_state;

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
/// The one byte fish's hook writes through the liveness pipe for each result a drawing found.
/// `u8` is one raw byte (siblings:
/// `char`,
/// which is a Unicode scalar value,
/// and `usize`,
/// a count).
/// Why:
/// The worker asks fish again until every result is drawn.
/// zsh's hook wrote it too before `0.1.0-alpha.12`,
/// and a shell opened before an upgrade keeps its old hook,
/// so it must never be taken for the stop byte (`b'.'`) that ends the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESULT_DRAWN_BYTE = 0x0a;
/// ```
#[cfg(unix)]
const RESULT_DRAWN_BYTE: u8 = b'\n';

/// What:
/// Sends fish the signal its hook draws the prompt for,
/// unless the prompt has ended.
/// `fish` is fish's process number,
/// copied;
/// `prompt_has_ended` is the flag the liveness reader sets,
/// borrowed.
/// Why:
/// A result is announced once when it is written and again while fish has not drawn it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askFishToDraw(fish: number, promptHasEnded: { value: boolean }): void {
///   if (!promptHasEnded.value) { try { process.kill(fish, 'SIGUSR1'); } catch {} }
/// }
/// ```
#[cfg(unix)]
fn ask_fish_to_draw(
    fish: Pid,
    prompt_has_ended: &AtomicBool,
) {
    // `load(Ordering::Relaxed)` reads whether the liveness reader has seen the end.
    if !prompt_has_ended.load(Ordering::Relaxed) {
        // `kill_process(fish, Signal::USR1)` delivers the signal;
        // `_signal_result` keeps the outcome unread because a shell that just ended needs no drawing.
        let _signal_result: Result<(), rustix::io::Errno> = kill_process(fish, Signal::USR1);
    }
}

/// What:
/// Runs one prompt's slow segments and keeps their results until the liveness pipe closes,
/// or,
/// for bash,
/// until every segment has its result.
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
    // On Unix `liveness_ended` is a shared true/false flag the liveness reader thread sets when it reads a stop byte or the pipe closes.
    // Why:
    // The main loop checks that mark before sending fish `SIGUSR1`, and the painter checks it before every paint.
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
    // `the_shell_can_draw_again` is true for every shell but bash:
    // `cfg!(windows)` is PowerShell there, `result_pipe_fd` is zsh's, `shell_pid` is fish's,
    // and `painting.as_ref().is_some_and(...)` looks at the shell name for PowerShell on Linux.
    // Why:
    // Those shells run `render` again for the same prompt, for example after the window changed size,
    // and without the results it could only draw the kept values, dimmed as if they were old.
    // Bash prints its prompt once, so its worker need not stay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theShellCanDrawAgain = process.platform === 'win32' || resultPipeFd !== undefined
    //   || shellPid !== undefined || painting?.shell === 'powershell';
    // ```
    let the_shell_can_draw_again: bool = cfg!(windows)
        || result_pipe_fd.is_some()
        || shell_pid.is_some()
        || painting
            .as_ref()
            .is_some_and(|settings| return settings.shell == PromptShell::PowerShell);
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
    let mut reserved_rows_painter: Option<ReservedRowsPainter> =
        painting.map(ReservedRowsPainter::for_settings);
    // What:
    // `#[cfg(target_os = "linux")]` compiles this block on Linux only, the one system whose worker waits before painting.
    // `if let Some(painter) = reserved_rows_painter.as_mut()` runs it when this worker paints,
    // borrowing the painter so it can be changed.
    // Why:
    // A painter waiting for its prompt must stop when the shell has already ended the prompt,
    // and it learns that from its own duplicate of the liveness pipe and from the flag the pipe's reader sets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (painter) painter.stopWaitingWhenThePipeEnds(duplicate(livenessFile));
    // ```
    #[cfg(target_os = "linux")]
    if let Some(painter) = reserved_rows_painter.as_mut() {
        // What:
        // `liveness_file.try_clone()` returns a second owned handle to the same pipe, closed on exec;
        // `if let Ok(probe_file)` takes it when the duplication worked.
        // Why:
        // Without a handle the painter still ends with the worker, so a failure changes nothing else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { painter.stopWaitingWhenThePipeEnds(duplicate(livenessFile)); } catch {}
        // ```
        if let Ok(probe_file) = liveness_file.try_clone() {
            // `liveness_ended.clone()` makes another owner of the same flag, not a copy of its value.
            painter.stop_waiting_when_this_pipe_ends(probe_file, liveness_ended.clone());
        }
    }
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
                // `Ok(bytes_read)` means some bytes arrived on the pipe.
                // Why:
                // A hook's stop byte must end the whole group at once.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bytes = buf.slice(0, bytesRead);
                // ```
                Ok(bytes_read) => {
                    // What:
                    // `saw_stop_byte` becomes true at the first byte that is no report of a drawn result;
                    // `buf.iter().take(bytes_read)` walks the received bytes only.
                    // Why:
                    // Several reports and a stop byte can arrive in one reading.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (const byte of bytes) {
                    //   if (byte === RESULT_DRAWN_BYTE) sender.send({ kind: 'result-drawn' });
                    //   else sawStopByte = true;
                    // }
                    // ```
                    let mut saw_stop_byte: bool = false;
                    for received_byte in buf.iter().take(bytes_read) {
                        // `*received_byte` reads the byte behind the borrowed reference.
                        if *received_byte == RESULT_DRAWN_BYTE {
                            let _send_result = liveness_sender.send(WorkerEvent::ResultDrawn);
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
    // `state_folder.as_deref()` lends the optional state folder, `.map(...)` reads this folder's kept state when there is one,
    // and `.unwrap_or_default()` gives an empty state otherwise.
    // Why:
    // A segment that is switched off here now must clear the value it kept from when it was on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = stateFolder === undefined ? emptyState() : readKeptState(workingFolder, stateFolder);
    // ```
    let kept: KeptForFolder = state_folder
        .as_deref()
        .map(|folder| return read_kept_state(&working_folder, folder))
        .unwrap_or_default();
    // What:
    // `remaining` counts slow segments whose result or no-result event has not arrived yet.
    // `usize` is the whole number type `len` and collection counts use on this platform;
    // its siblings `u32` and `i64` would need conversions from those counts.
    // Why:
    // Bash's worker ends by itself exactly when every started segment has reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let remaining = 0;
    // ```
    let mut remaining: usize =
        start_every_slow_segment(&sender, &configuration, &working_folder, &machine, &kept);
    // What:
    // `if remaining == 0` checks whether no slow segment was started or all failed to start.
    // Why:
    // There is nothing to wait for and no result to keep, so the worker ends without waiting for the pipe, in every shell.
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
    // `ResultsFishHasToDraw::default()` starts with no result written and none drawn.
    #[cfg(unix)]
    let mut results_fish_has_to_draw: ResultsFishHasToDraw = ResultsFishHasToDraw::default();
    // What:
    // `loop { ... }` receives events until the pipe closes, or in bash until every segment reported.
    // Why:
    // Each event is one segment reaching its result or the shell ending the prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:
        // `pause_before_asking_again` is how long to wait for the next event, or `None` for as long as it takes;
        // only fish, the one shell with a `shell_process`, has a pause.
        // Why:
        // fish drops a repaint asked for during a repaint, and only another signal shows the result it left out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pause = shellProcess === undefined ? undefined : resultsFishHasToDraw.pauseBeforeAskingAgain();
        // ```
        #[cfg(unix)]
        let pause_before_asking_again: Option<Duration> =
            shell_process.and_then(|_fish| return results_fish_has_to_draw.pause_before_asking_again());
        // No shell on Windows is sent a signal, so its worker always waits for the next event.
        #[cfg(not(unix))]
        let pause_before_asking_again: Option<Duration> = None;
        // What:
        // `receiver.recv()` blocks until one event arrives, and `receiver.recv_timeout(pause)` gives up after the pause.
        // `match` breaks the loop when every sending end dropped, which should not happen before all results.
        // Why:
        // The main thread sleeps on the channel instead of polling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const event = await channel.receive(pause);
        // if (event === 'timeout') { askFishToDraw(shellProcess, promptHasEnded); resultsFishHasToDraw.fishWasAskedAgain(); continue; }
        // ```
        let event: WorkerEvent = match pause_before_asking_again {
            None => match receiver.recv() {
                Ok(event) => event,
                Err(_closed) => break,
            },
            Some(pause) => match receiver.recv_timeout(pause) {
                Ok(event) => event,
                Err(RecvTimeoutError::Timeout) => {
                    #[cfg(unix)]
                    if let Some(fish) = shell_process {
                        ask_fish_to_draw(fish, &liveness_ended);
                        results_fish_has_to_draw.fish_was_asked_again();
                    }
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            },
        };
        // What:
        // `match event` handles the kinds: a segment result, a result fish has drawn, or the pipe's closure.
        // Why:
        // A result is written and counted, a drawn one is not asked for again,
        // and closure removes the folder and ends the group.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (event.kind) { ... }
        // ```
        match event {
            #[cfg(unix)]
            WorkerEvent::ResultDrawn => {
                results_fish_has_to_draw.a_result_was_drawn();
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
                    // `a_result_was_written(...)` counts the file just written, and whether fish is asked to draw for it.
                    #[cfg(unix)]
                    results_fish_has_to_draw.a_result_was_written(changes_what_is_shown);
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
                            // `.and_then(...)` runs the flush only after the write succeeds.
                            // Why:
                            // `_notified` keeps the outcome without reading it, because a closed pipe means the prompt is gone.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // try { resultPipe.write(line); resultPipe.flush(); } catch {}
                            // ```
                            let _notified: std::io::Result<()> = result_pipe
                                .write_all(RESULT_NOTIFICATION_LINE)
                                .and_then(|_written| return result_pipe.flush());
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
                        // `if let Some(fish) = shell_process` sends fish its signal.
                        // Why:
                        // Fish's `--on-signal SIGUSR1` handler asks for a repaint so a late result shows without a key press.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (shellProcess !== undefined) askFishToDraw(shellProcess, promptHasEnded);
                        // ```
                        #[cfg(unix)]
                        if let Some(fish) = shell_process {
                            ask_fish_to_draw(fish, &liveness_ended);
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
                // `remaining == 0 && !the_shell_can_draw_again` asks whether every started segment reported
                // and nothing will read the results again.
                // `break` leaves the receive loop.
                // Why:
                // Bash's worker ends by itself here; any other shell's waits for the prompt to end.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (remaining === 0 && !theShellCanDrawAgain) break;
                // ```
                if remaining == 0 && !the_shell_can_draw_again {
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
