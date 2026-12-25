//! What:
//! Starts a program as a child with Starship's precautions,
//! waits for it with a caller-given time limit and a caller-controlled end switch,
//! and returns its output only when it exited successfully and wrote valid UTF-8.
//! Why:
//! A prompt's tool-version command must never read the terminal,
//!
//! must not outlive its limit or the prompt that started it,
//! and must not use output from a child that was ended early or failed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CommandOutput = { stdout: string; stderr: string };
//! function runAChildCommand(program: string, arguments_: string[], folder: string, machine: MachineThePromptRunsOn, timeoutMs: number, cancellation: ChildCancellation): CommandOutput | undefined;
//! ```

/// Import the input reader trait.
/// What:
/// `Read` is the trait that adds `read_to_end` to a child's output pipe.
/// Why:
/// Each output pipe is drained on a thread of its own so a child writing more than a pipe buffer cannot block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: streams have readers.
/// ```
use std::io::Read;

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder is lent to the child as its current directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the process types.
/// What:
/// `Command` describes a program to start with its arguments and streams,
/// `Child` is the started process,
/// and `Stdio` says what each standard stream is connected to.
/// Why:
/// The command runs without a shell,
/// with standard input on the null device and the two outputs piped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Import the time types.
/// What:
/// `Duration` is a length of time,
/// and `Instant` is a point on the monotonic clock.
/// Its sibling `SystemTime` is a wall-clock point that can move.
/// Why:
/// The time limit is a span and the deadline is measured from a monotonic point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: performance.now() gives monotonic time.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the join handle of a reader thread.
/// What:
/// `JoinHandle<io::Result<Vec<u8>>>` names a spawned thread and later yields its result.
/// Why:
/// The parent waits for each pipe reader with the same deadline and end switch as for the child itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A promise for the reader's bytes serves this role in TS.
/// ```
use std::thread::JoinHandle;

/// Import the caller's end switch.
/// What:
/// `ChildCancellation` is the shared switch that ends running children.
/// Why:
/// The wait loop checks it and the caller can end a slow child at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildCancellation } from './children_the_caller_can_end.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;

/// Import the search-path lookup.
/// What:
/// `find_program_on_the_search_path` finds the program file on the snapshot's `PATH`.
/// Why:
/// The child is started by its resolved path and never by a name the shell looks up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findProgramOnTheSearchPath } from './finding_a_program_on_the_search_path.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::finding_a_program_on_the_search_path::find_program_on_the_search_path;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot the child receives.
/// Why:
/// The child's whole environment comes from the snapshot,
/// never from the process running the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// How long a waiting parent sleeps before checking a child that has not used the cancel wake-up.
/// Why:
/// A finished child must be noticed promptly while the wait stays off the processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_STATUS_POLL_INTERVAL = 10; // milliseconds
/// ```
const CHILD_STATUS_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What:
/// What a successful child wrote on its two output streams.
/// Why:
/// The readers of the four tools need stdout for their value and reject non-UTF-8 output on either stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutput = { stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOutput {
    /// What:
    /// Everything the child wrote on standard output as UTF-8 text.
    /// Why:
    /// The C compiler and Terraform version parsers read only this stream.
    pub stdout: String,
    /// What:
    /// Everything the child wrote on standard error as UTF-8 text.
    /// Why:
    /// Starship's command runner rejects output that is not valid UTF-8 on either stream even when only stdout is parsed.
    pub stderr: String,
}

/// What:
/// Reads every byte from one output pipe into a byte vector.
/// Why:
/// Each pipe needs a reader thread so the child's writes never fill the small pipe buffer and stop it finishing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAllBytes(pipe: NodeJS.ReadableStream): Buffer
/// ```
fn read_all_bytes<R: Read>(mut reader: R) -> std::io::Result<Vec<u8>> {
    // What:
    // `Vec::new()` creates an empty growable byte list;
    // its sibling `[u8; N]` has a fixed length and cannot take an unknown output.
    // Why:
    // The pipe's size is not known before it is drained.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = [];
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    // What:
    // `reader.read_to_end(&mut bytes)` appends the whole pipe to the vector,
    // returning the count or an input/output error.
    // Why:
    // The parent needs all output before it judges UTF-8 and parses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for await (const chunk of pipe) bytes.push(...chunk);
    // ```
    let read_result = reader.read_to_end(&mut bytes);
    // What:
    // `match` returns the filled vector on success or the read failure.
    // Why:
    // A failed pipe read leaves no trustworthy output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return Buffer.from(bytes); } catch (error) { throw error; }
    // ```
    return match read_result {
        // What:
        // `Ok(_read_bytes)` means the pipe ended normally;
        // the filled vector is the answer.
        // Why:
        // The caller converts its bytes to text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Buffer.from(bytes);
        // ```
        Ok(_read_bytes) => Ok(bytes),
        // What:
        // `Err(error)` returns the pipe's own failure.
        // Why:
        // The caller treats it as no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        Err(error) => Err(error),
    };
}

/// What:
/// Kills a child and waits for the operating system to reap it.
/// Why:
/// A timed-out or ended child must leave no running process and no zombie behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopChild(child: ChildProcess): void
/// ```
/// What:
/// Waits for one pipe reader thread under the command's deadline and the caller's end switch.
/// `Option<Vec<u8>>` is either the bytes the pipe gave or nothing;
/// its siblings are `Result<Vec<u8>, Error>` for a failure with a reason,
/// and a plain `Vec<u8>` that cannot say "no complete output".
/// Why:
/// A child that exited successfully but left a descendant holding its pipe must not hold the prompt past its limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function collectReaderOutput(handle: JoinHandle, started: number, timeout: number, cancellation: ChildCancellation): Uint8Array | undefined
/// ```
fn collect_reader_output(
    handle: JoinHandle<std::io::Result<Vec<u8>>>,
    started_waiting: Instant,
    timeout: Duration,
    cancellation: &ChildCancellation,
) -> Option<Vec<u8>> {
    // What:
    // `loop` polls the thread's finished state and stops when it finishes,
    // the caller ends the children or the deadline passes.
    // Why:
    // Joining directly could block past the deadline when a descendant still holds the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { if (handle.done) break; if (cancelled) return undefined; if (past deadline) return undefined; await sleep(10); }
    // ```
    loop {
        if handle.is_finished() {
            break;
        }
        if cancellation.is_ended() {
            return None;
        }
        // What:
        // `timeout.checked_sub(started_waiting.elapsed())?` gives the remaining span or returns `None` past the deadline.
        // Why:
        // A reader that has not finished within the command's limit gives no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remaining = timeout - (performance.now() - started);
        // if (remaining <= 0) return undefined;
        // ```
        let remaining: Duration = timeout.checked_sub(started_waiting.elapsed())?;
        if remaining.is_zero() {
            return None;
        }
        cancellation.wait_for(remaining.min(CHILD_STATUS_POLL_INTERVAL));
    }
    // What:
    // `handle.join()` consumes the finished handle and returns the thread's own `Result`.
    // Why:
    // The bytes are available once the thread has finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await handle;
    // ```
    return match handle.join() {
        Ok(Ok(bytes)) => Some(bytes),
        Ok(Err(_error)) => None,
        Err(_panicked) => None,
    };
}

/// What:
/// Kills a child and waits for the operating system to reap it.
/// Why:
/// A timed-out or ended child must leave no running process and no zombie behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopChild(child: ChildProcess): void
/// ```
fn stop_child(child: &mut Child) {
    // What:
    // `&mut Child` lends the child so its process can be killed and reaped.
    // `child.kill()` sends the termination signal once.
    // Why:
    // The child may already have ended, so the kill's result is ignored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { child.kill(); } catch { /* already gone */ }
    // ```
    if child.kill().is_err() {
        // The child had already ended; waiting below still reaps it.
    }
    // What:
    // `child.wait()` reaps the ended child and discards its exit status.
    // Why:
    // No zombie process should remain after a cancelled or timed-out command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await once(child, 'exit');
    // ```
    if child.wait().is_err() {
        // There is no further cleanup this function can do.
    }
}

/// What:
/// Runs one program with arguments in the working folder with the snapshot environment and returns its output.
/// `Option<CommandOutput>` is either the complete output or no result;
/// its siblings are `Result<CommandOutput, Error>` for a failure with a reason,
/// and a plain `CommandOutput` that cannot say "no result".
/// Why:
/// Every command of the four tools goes through one runner,
/// so the time limit,
/// the environment snapshot and the caller's end switch apply everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runAChildCommand(program: string, arguments_: string[], folder: string, machine: MachineThePromptRunsOn, timeout: number, cancellation: ChildCancellation): CommandOutput | undefined
/// ```
pub fn run_a_child_command(
    program: &str,
    arguments: &[&str],
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    timeout: Duration,
    cancellation: &ChildCancellation,
) -> Option<CommandOutput> {
    // What:
    // The early `if` returns `None` when the caller ended its children before this command started.
    // Why:
    // A command the caller has already ended must neither run nor give a result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cancellation.isEnded()) return undefined;
    // ```
    if cancellation.is_ended() {
        return None;
    }
    // What:
    // The search-path lookup returns `Option<PathBuf>`, and `?` returns `None` when no executable program has this name.
    // Why:
    // Starship's `create_command` gives no result when `which` finds nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programPath = findProgramOnTheSearchPath(machine, program);
    // if (programPath === undefined) return undefined;
    // ```
    let program_path = find_program_on_the_search_path(machine, program)?;
    // What:
    // `Command::new(&program_path)` describes starting the resolved executable,
    // without a shell to split or expand any argument.
    // `&program_path` borrows the path as the program's name.
    // Why:
    // Starting the resolved path avoids a second lookup and runs no shell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(programPath, arguments_, { shell: false });
    // ```
    let mut command = Command::new(&program_path);
    // What:
    // `command.args(...)` adds every argument exactly as given,
    // `.current_dir(...)` lends the working folder,
    // `.env_clear()` removes the inherited environment,
    // `.envs(&machine.environment)` fills it from the snapshot,
    // and the three `.std*` calls choose null input and piped outputs.
    // Why:
    // Starship sets input to null and outputs to pipes,
    // and a test's snapshot must be the child's whole environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(arguments_).cwd(folder).env({}).stdin('ignore').stdout('pipe').stderr('pipe');
    // ```
    command
        .args(arguments)
        .current_dir(working_folder)
        .env_clear()
        .envs(&machine.environment)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // What:
    // `.spawn()` starts the child and returns `Result<Child, Error>`;
    // `.ok()` turns it into `Option`, and `?` gives no result when the start fails.
    // Why:
    // Starship's `exec_timeout` returns no output when spawning fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(...);
    // ```
    let mut child = command.spawn().ok()?;
    // What:
    // `child.stdout.take()` takes the child's standard output pipe out of the child as an `Option`,
    // and `let Some(...) = ... else { ... }` stops the child and returns `None` when no pipe exists.
    // Why:
    // A child started without a pipe cannot give the output the reader needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdoutPipe = child.stdout;
    // if (stdoutPipe === null) { child.kill(); child.wait(); return undefined; }
    // ```
    let Some(stdout_pipe) = child.stdout.take() else {
        stop_child(&mut child);
        return None;
    };
    // What:
    // The same extraction takes the child's standard error pipe.
    // Why:
    // Both streams must be drained and checked as valid UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderrPipe = child.stderr;
    // if (stderrPipe === null) { child.kill(); child.wait(); return undefined; }
    // ```
    let Some(stderr_pipe) = child.stderr.take() else {
        stop_child(&mut child);
        return None;
    };
    // What:
    // `std::thread::spawn(move || { ... })` runs each pipe reader on its own thread;
    // `move` takes the pipe into the thread's closure.
    // Why:
    // A child can write more than a pipe buffer before exiting,
    // and draining both streams at once keeps it from blocking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdoutDone = new Promise(resolve => { /* read stream */ });
    // ```
    let stdout_reader = std::thread::spawn(move || {
        return read_all_bytes(stdout_pipe);
    });
    // What:
    // The second reader thread drains standard error in the same way.
    // Why:
    // A failing or noisy child must not fill its error pipe before exiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderrDone = new Promise(resolve => { /* read stream */ });
    // ```
    let stderr_reader = std::thread::spawn(move || {
        return read_all_bytes(stderr_pipe);
    });
    // What:
    // `Instant::now()` records the monotonic moment the wait starts.
    // Why:
    // The time limit counts from the child's start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startedWaiting = performance.now();
    // ```
    let started_waiting = Instant::now();
    // What:
    // `loop` repeats until the child ends, the caller ends it or the limit passes;
    // the `break` hands the exit status out of the loop.
    // Why:
    // A blocking wait could not notice either the cancel switch or the time limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let status;
    // while (true) {
    // ```
    let status = loop {
        if cancellation.is_ended() {
            stop_child(&mut child);
            return None;
        }
        // What:
        // `child.try_wait()` asks whether the child has ended without blocking,
        // returning `Ok(Some(status))`, `Ok(None)` or an error;
        // the `match` breaks out with a finished status,
        // continues the loop when the child still runs,
        // and stops on an error.
        // Why:
        // The status is the only proof a result is complete.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = child.pollStatus();
        // if (result.finished) { status = result.status; break; }
        // ```
        match child.try_wait() {
            Ok(Some(finished_status)) => break finished_status,
            Ok(None) => {
                // The child still runs; the deadline check follows.
            }
            Err(_error) => {
                stop_child(&mut child);
                return None;
            }
        }
        // What:
        // `.elapsed()` gives how long the wait has run as a `Duration`.
        // Why:
        // Subtracting it from the limit gives what remains for this wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const elapsed = performance.now() - startedWaiting;
        // ```
        let elapsed: Duration = started_waiting.elapsed();
        // What:
        // `timeout.checked_sub(elapsed)` returns `Some(remaining)` when time is left and `None` when the limit passed;
        // `let Some(remaining) = ... else { ... }` stops the child and returns `None` when no time is left.
        // Why:
        // A child past its limit gives no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remaining = timeout - elapsed;
        // if (remaining <= 0) { child.kill(); child.wait(); return undefined; }
        // ```
        let Some(remaining) = timeout.checked_sub(elapsed) else {
            stop_child(&mut child);
            return None;
        };
        if remaining.is_zero() {
            stop_child(&mut child);
            return None;
        }
        // What:
        // `.min(CHILD_STATUS_POLL_INTERVAL)` takes the smaller of the time left and one poll interval.
        // Why:
        // The wait wakes on a cancel at once and otherwise long enough to notice a finished child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(Math.min(remaining, CHILD_STATUS_POLL_INTERVAL));
        // ```
        cancellation.wait_for(remaining.min(CHILD_STATUS_POLL_INTERVAL));
    };
    if !status.success() {
        // What:
        // Dropping the reader handles ends this function's wait for them;
        // each thread ends by itself when the pipes close.
        // Why:
        // A failing or signal-ended child gives no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!status.success) return undefined;
        // ```
        drop(stdout_reader);
        drop(stderr_reader);
        return None;
    }
    if cancellation.is_ended() {
        drop(stdout_reader);
        drop(stderr_reader);
        return None;
    }
    // What:
    // `collect_reader_output` waits for the standard output thread under the same deadline and end switch.
    // Why:
    // A successful child's complete output is needed before parsing,
    // and a descendant holding the pipe must not hang the prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdoutBytes = await collectReaderOutput(stdoutDone, startedWaiting, timeout, cancellation);
    // if (stdoutBytes === undefined) return undefined;
    // ```
    let stdout_bytes = collect_reader_output(
        stdout_reader,
        started_waiting,
        timeout,
        cancellation,
    )?;
    // What:
    // The standard error reader is collected the same way.
    // Why:
    // Both streams must be drained and valid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderrBytes = await collectReaderOutput(stderrDone, startedWaiting, timeout, cancellation);
    // if (stderrBytes === undefined) return undefined;
    // ```
    let stderr_bytes = collect_reader_output(
        stderr_reader,
        started_waiting,
        timeout,
        cancellation,
    )?;
    // What:
    // `String::from_utf8` turns bytes into an owned `String` or reports invalid UTF-8;
    // `.ok()` turns that `Result` into an `Option`, and `?` returns `None` when either stream is not valid UTF-8.
    // Why:
    // Starship's `exec_timeout` rejects invalid UTF-8 on either stream as no result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = new TextDecoder('utf-8', { fatal: true }).decode(stdoutBytes);
    // ```
    let stdout: String = String::from_utf8(stdout_bytes).ok()?;
    let stderr: String = String::from_utf8(stderr_bytes).ok()?;
    // What:
    // `Some(CommandOutput { ... })` wraps the two streams as a result.
    // Why:
    // The caller receives the child's complete successful output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { stdout, stderr };
    // ```
    return Some(CommandOutput { stdout, stderr });
}
