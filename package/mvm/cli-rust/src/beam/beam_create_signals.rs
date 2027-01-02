//! What:
//!     Watches the signals that stop a Beam create,
//!     runs one `beam vm new` call that those signals and its deadline can end,
//!     and ends this process with the signal that stopped it.
//! Why:
//!     A create that is stopped must first remove the machine Beam may have made,
//!     and the call must end the whole process tree it started so nothing runs on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/create-interruption.ts and runner.ts
//! ```

/// Import the atomic integer shared safely with a signal handler.
/// What:
///     `AtomicI32` stores the number of the first ending signal without a lock.
///     Its siblings are `AtomicBool`,
/// which would not name the signal,
///     and `AtomicUsize`,
/// which is wider than a signal number needs.
/// Why:
///     The handler runs in the middle of this program and may only make one safe change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // let state = { interrupted: undefined as NodeJS.Signals | undefined };
/// ```
use std::sync::atomic::{
    AtomicI32,
    Ordering,
};

/// Import the span type that names the create deadline.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     One `beam vm new` runs at most today's five-minute deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(300_000).
/// ```
use std::time::Duration;

/// Import the completed child's output type.
/// What:
///     `Output` holds a finished child's exit status and both streams.
///     Its sibling `Child` is a still-running process.
/// Why:
///     A finished create answer carries the JSON this program parses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: { status, stdout, stderr } from child_process.
/// ```
use std::process::Output;

/// Import the standard-input and stream kinds.
/// What:
///     `Stdio::null` gives the child an empty input and `Stdio::piped` opens a stream.
///     Their sibling `Stdio::inherit` shares one of this process's streams.
/// Why:
///     Beam gets no input and this program reads both answer streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn(..., { stdio: ['ignore', 'pipe', 'pipe'] }).
/// ```
use std::process::Stdio;

/// Import the process-tree reader and killer used at the deadline and on a signal.
/// What:
///     `descendants_of_read` lists the processes below a child before it dies,
///     and `kill_members` signals each through the descriptor that proves its identity.
///     Their sibling is killing only the child itself.
/// Why:
///     An ending create must leave no child of `beam` still running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = descendantsOf(child.pid); for (const member of tree) member.kill('SIGKILL');
/// ```
use monochromatic_starting_and_watching_programs::{
    the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::descendants_of_read,
    watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::kill_members,
};

/// Import safe signalling of one process and the process id type.
/// What:
///     `Pid` and `kill_process` end one process by its number,
///     and `Signal::KILL` asks for a kill no handler can catch.
///     Their sibling `kill_process_group` signals a whole process group.
/// Why:
///     The child stays in this program's own process group and is ended by its own number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(child.pid, 'SIGKILL');
/// ```
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};

/// Import the process builder that can be given up at a deadline or a signal.
/// What:
///     tokio's `Command` starts a program whose output is awaited.
///     Its sibling `std::process::Command` blocks and knows no deadline.
/// Why:
///     Linux,
/// macOS and Windows give this one call the same meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use tokio::process::Command;

/// Import one program call's streams,
/// status and deadline flag.
/// What:
///     `ProgramAnswer` holds the exit status when the program ended by itself,
///     both streams and whether its deadline stopped it.
///     Its sibling is the streaming answer that carries bounded tails.
/// Why:
///     The create flow words its failures from this same answer type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// The number of the first ending signal,
/// or zero when none has arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let interrupted: NodeJS.Signals | undefined;
/// ```
static INTERRUPTED_SIGNAL: AtomicI32 = AtomicI32::new(0);

/// Milliseconds between two looks at the signal flag while a create runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The abort listener fires at once.
/// ```
const SIGNAL_CHECK_MS: u64 = 5;

/// Remember the first ending signal a person or a script sent.
/// What:
///     `extern "C" fn note_ending_signal` stores `signal` when none was stored yet.
///     Its sibling is the caller that reads `interrupted_signal`.
/// Why:
///     A handler may only make an asynchronous-signal-safe change such as this store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onSignal(signal) { if (state.interrupted === undefined) state.interrupted = signal; }
/// ```
extern "C" fn note_ending_signal(signal: libc::c_int) {
    // What: store the signal only when this is the first one.
    // Why:  later signals leave the one question answered.
    let _ = INTERRUPTED_SIGNAL.compare_exchange(0, signal, Ordering::SeqCst, Ordering::SeqCst);
}

/// Install the handlers for the two signals that end a Beam create.
/// What:
///     `pub(crate) fn watch_ending_signals() -> Result<(), String>` installs `note_ending_signal`
///     for the terminal's interrupt and the termination request.
///     Its sibling is today's `watchingBeamCreateSignals` on `SIGINT` and `SIGTERM`.
/// Why:
///     A stopped create reads the signal that arrived after cleaning up and ends with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, onSignal);
/// ```
pub(crate) fn watch_ending_signals() -> Result<(), String> {
    // What: the two signals today's create watches.
    // Why:  an interrupt or a termination request ends the create and removes what it made.
    let ending_signals: [libc::c_int; 2] = [libc::SIGINT, libc::SIGTERM];
    for signal in ending_signals {
        // What: `libc::sigaction` installs one handler record.
        // Why:  this program reads the arrived signal after cleanup instead of dying at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.on('SIGINT', onSignal);
        // ```
        let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
        // What: the handler the kernel calls when the signal arrives.
        // Why:  the kernel calls this address and the handler stores only the signal number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.on('SIGINT', onSignal);
        // ```
        action.sa_sigaction = note_ending_signal as *const () as libc::sighandler_t;
        // What: an empty mask, so the other ending signal still arrives during the handler.
        // Why:  one signal must not block the other.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Node installs its own handler flags.
        // ```
        unsafe {
            libc::sigemptyset(&mut action.sa_mask);
        }
        // What: `SA_RESTART` keeps a blocked call from turning a signal into an error.
        // Why:  this program reads the flag instead of handling interrupted calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Node installs its own handler flags.
        // ```
        action.sa_flags = libc::SA_RESTART;
        // What: the sigaction call's result.
        // Why:  a handler that could not be installed is reported instead of ignored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.on('SIGINT', onSignal);
        // ```
        let installed: libc::c_int =
            unsafe { libc::sigaction(signal, &action, std::ptr::null_mut()) };
        if installed != 0 {
            // What: the operating system's reason for refusing the handler.
            // Why:  the caller reports it in one line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`... ${error.message}`);
            // ```
            let error: std::io::Error = std::io::Error::last_os_error();
            return Err(format!(
                "the handler for ending signal {signal} could not be installed: {error}"
            ));
        }
    }
    return Ok(());
}

/// Tell the first ending signal that arrived,
/// or nothing when none has.
/// What:
///     `pub(crate) fn interrupted_signal() -> Option<i32>` reads the shared signal number.
///     Its sibling is the handler that stores it.
/// Why:
///     The create flow checks this after each step and names the signal in its lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const interrupted = () => state.interrupted;
/// ```
pub(crate) fn interrupted_signal() -> Option<i32> {
    // What: the stored signal number, zero when none arrived.
    // Why:  the handler only ever stores a positive signal number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = state.interrupted;
    // ```
    let value: i32 = INTERRUPTED_SIGNAL.load(Ordering::SeqCst);
    if value == 0 {
        return None;
    }
    return Some(value);
}

/// Name one ending signal as today's sentences spell it.
/// What:
///     `pub(crate) fn signal_name(signal: i32) -> &'static str` answers `SIGINT` or `SIGTERM`.
///     Its sibling is the signal number the handler stored.
/// Why:
///     The interruption line and the removal line name the signal a person sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = signal === libc.SIGINT ? 'SIGINT' : 'SIGTERM';
/// ```
pub(crate) fn signal_name(signal: i32) -> &'static str {
    if signal == libc::SIGINT {
        return "SIGINT";
    }
    return "SIGTERM";
}

/// End this process with the signal that stopped the create.
/// What:
///     `pub(crate) fn end_with_signal(signal: i32) -> !` restores the signal's default action
///     and raises it against this process,
///     so the caller sees a process ended by that signal.
///     Its sibling is today's `process.kill(process.pid, signal)` after removing its listeners.
/// Why:
///     The create ends the same way today's program does after it has cleaned up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// detachSignals(); process.kill(process.pid, signal);
/// ```
pub(crate) fn end_with_signal(signal: i32) -> ! {
    // What: the default action record the kernel installs before the signal is raised.
    // Why:  today's program removed its listener first, so the signal ends it at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.removeListener(signal, onSignal);
    // ```
    let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
    // What: the default handler address.
    // Why:  the raised signal must terminate the process rather than run this program's handler again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.removeListener(signal, onSignal);
    // ```
    action.sa_sigaction = libc::SIG_DFL;
    // What: an empty signal mask for the raise.
    // Why:  the signal must not be blocked while it is raised.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.removeListener(signal, onSignal);
    // ```
    unsafe {
        libc::sigemptyset(&mut action.sa_mask);
    }
    // What: install the default action, then raise the signal.
    // Why:  the operating system ends this process with the same status a killed process has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(process.pid, signal);
    // ```
    unsafe {
        libc::sigaction(signal, &action, std::ptr::null_mut());
        libc::raise(signal);
    }
    // What: a nonzero exit status if raising the signal somehow returned.
    // Why:  a stopped create must never look like a success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(128 + signal);
    // ```
    std::process::exit(128 + signal);
}

/// What one `beam vm new` call came to.
/// What:
///     `Answer` holds the command's streams,
/// status and deadline flag,
///     and `Interrupted` holds the signal that stopped it.
///     Its sibling is the program's start error,
/// which is a `Result` error.
/// Why:
///     A stopped create ignores the answer and removes what may have been made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { kind: 'answer'; answer: BeamAnswer } | { kind: 'interrupted'; signal: number };
/// ```
pub(crate) enum CreateRunOutcome {
    /// The command ended by itself or at its deadline.
    Answer {
        /// Streams,
        /// status and deadline flag of the command.
        answer: ProgramAnswer,
    },
    /// A signal stopped the command.
    Interrupted {
        /// Signal number that arrived.
        signal: i32,
    },
}

/// Build one finished child answer the way today's stream collector decodes it.
/// What:
///     `fn answer_from_output` copies the exit status and lossily decodes both streams.
///     Its sibling is the interrupted answer that carries the same fields with no status.
/// Why:
///     Node decodes text with replacement characters,
/// so lossy UTF-8 matches its answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answerFromOutput = (output, timedOut) => ({ status: output.status.code(), stdout: output.stdout.toString(), stderr: output.stderr.toString(), timedOut });
/// ```
fn answer_from_output(
    output: Output,
    timed_out: bool,
) -> ProgramAnswer {
    return ProgramAnswer {
        status: output.status.code(),
        stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        timed_out,
    };
}

/// End one started child and every process below it.
/// What:
///     `fn kill_process_tree(child_number: Option<u32>)` reads the tree while the child leads it,
///     kills the child and then each member through its descriptor.
///     Its sibling is today's abort listener that kills only the child with `SIGKILL`.
/// Why:
///     A deadline or a signal must leave no Beam client child still running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.kill('SIGKILL');
/// ```
fn kill_process_tree(child_number: Option<u32>) {
    if let Some(number) = child_number
        && let Ok(raw) = i32::try_from(number)
    {
        // What: the processes below the child before it dies.
        // Why:  the tree is read while the child still leads it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tree = descendantsOf(child.pid);
        // ```
        let below = descendants_of_read(raw);
        if let Some(own) = Pid::from_raw(raw) {
            let _ = kill_process(own, Signal::KILL);
        }
        let _ = kill_members(below.as_deref().unwrap_or_default());
    }
}

/// Run one `beam vm new` call with today's words and a deadline that a signal can also end.
/// What:
///     `pub(crate) fn run_beam_new(executable, leading, args, deadline_ms)` starts the configured Beam command
///     with `--no-input --json` and this call's words,
///     waits for its streams and status,
///     ends the process tree at the deadline or on an ending signal,
///     and answers the partial streams a stopped call had written.
///     Its sibling is today's `runBeam` with an abort signal.
/// Why:
///     A create can be interrupted during its one long call and still remove the machine Beam made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runBeamNew(executable, leading, args, deadlineMs) { ... }
/// ```
pub(crate) fn run_beam_new(
    executable: &str,
    leading: &[String],
    args: &[String],
    deadline_ms: u64,
) -> Result<CreateRunOutcome, std::io::Error> {
    // What: the complete command builder with today's fixed Beam options.
    // Why:  every Beam call carries `--no-input --json` before its own words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(executable, [...leading, '--no-input', '--json', ...args]);
    // ```
    let mut command: Command = Command::new(executable);
    command.args(leading);
    command.arg("--no-input");
    command.arg("--json");
    command.args(args);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    // What: kill the child if this program drops it.
    // Why:  a panic or early exit must not leave the Beam client running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node kills its child at exit through the abort listener.
    // ```
    command.kill_on_drop(true);
    // What: the runtime that awaits one child and its clock.
    // Why:  a synchronous call needs no worker threads beyond the pipes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function main() { ... }
    // ```
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    return runtime.block_on(async {
        // What: the started Beam client.
        // Why:  its number names the tree to end and its streams carry the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(executable, words);
        // ```
        let child = command.spawn()?;
        // What: the child's process number before its output is awaited.
        // Why:  the number names the tree to end at the deadline or on a signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const childPid = child.pid;
        // ```
        let child_number: Option<u32> = child.id();
        // What: the future that reads both streams and answers the finished child.
        // Why:  the streams close before it answers, so a killed child still yields what it wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const closed = once(child, 'close');
        // ```
        let waited = child.wait_with_output();
        tokio::pin!(waited);
        // What: the future that ends at today's five-minute deadline.
        // Why:  one create may not wait without bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = AbortSignal.timeout(deadlineMs);
        // ```
        let deadline = tokio::time::sleep(Duration::from_millis(deadline_ms));
        tokio::pin!(deadline);
        // What: whether the deadline ended this call.
        // Why:  the answer's timedOut field is true only for the deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let timedOut = false;
        // ```
        let mut timed_out: bool = false;
        // What: the signal that ended this call, if one did.
        // Why:  an interrupted call ignores the answer and leaves cleanup to the create flow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let interrupted: number | undefined;
        // ```
        let mut interrupted: Option<i32> = None;
        // What: the finished output, or neither for a stopped child.
        // Why:  the stopped child is killed and then read once more for its partial streams.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let result: Output | undefined;
        // ```
        let result: Option<std::io::Result<Output>> = loop {
            tokio::select! {
                result = &mut waited => break Some(result),
                _ = &mut deadline => {
                    timed_out = true;
                    break None;
                }
                _ = tokio::time::sleep(Duration::from_millis(SIGNAL_CHECK_MS)) => {
                    if let Some(signal) = interrupted_signal() {
                        interrupted = Some(signal);
                        break None;
                    }
                }
            }
        };
        if let Some(signal) = interrupted {
            // What: end the whole tree the stopped create had started.
            // Why:  a killed create must leave no Beam client running.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // onAbort(); child.kill('SIGKILL');
            // ```
            kill_process_tree(child_number);
            let _ = waited.await;
            return Ok(CreateRunOutcome::Interrupted {
                signal,
            });
        }
        if timed_out {
            // What: end the tree at the deadline and read what the child wrote before it died.
            // Why:  today's timeout answer quotes the partial words the command wrote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // child.kill('SIGKILL'); const output = await ended;
            // ```
            kill_process_tree(child_number);
            let output: std::io::Result<Output> = waited.await;
            return match output {
                Ok(finished) => Ok(CreateRunOutcome::Answer {
                    answer: answer_from_output(finished, true),
                }),
                Err(cannot_read) => Ok(CreateRunOutcome::Answer {
                    answer: ProgramAnswer {
                        status: None,
                        stdout: String::new(),
                        stderr: format!(
                            "{executable} was started, and its answer could not be read: {cannot_read}\n"
                        ),
                        timed_out: true,
                    },
                }),
            };
        }
        // What: the signal that may have arrived just as the child ended.
        // Why:  today's flow checks the interruption before judging the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (state.interrupted !== undefined) break;
        // ```
        if let Some(signal) = interrupted_signal() {
            return Ok(CreateRunOutcome::Interrupted {
                signal,
            });
        }
        return match result {
            Some(Ok(finished)) => Ok(CreateRunOutcome::Answer {
                answer: answer_from_output(finished, false),
            }),
            Some(Err(cannot_read)) => Ok(CreateRunOutcome::Answer {
                answer: ProgramAnswer {
                    status: None,
                    stdout: String::new(),
                    stderr: format!(
                        "{executable} was started, and its answer could not be read: {cannot_read}\n"
                    ),
                    timed_out: false,
                },
            }),
            None => Ok(CreateRunOutcome::Answer {
                answer: ProgramAnswer {
                    status: None,
                    stdout: String::new(),
                    stderr: String::new(),
                    timed_out: true,
                },
            }),
        };
    });
}

/// What:
///     The control of a create call that never answers.
/// Why:
///     The deadline and its sentence are shown without waiting out the real five minutes.
#[cfg(test)]
#[path = "beam_create_signals_tests.rs"]
mod tests;
