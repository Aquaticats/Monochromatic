//! What:
//! Starts one tool command as a child process whose caller can end it,
//! captures its output,
//! and reports whether it finished with a status.
//! Why:
//! A tool version is read by starting its program;
//! the worker must be able to end every child when the prompt ends,
//! and a child that was ended before it finished must give no result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CommandText = { stdout: string; stderr: string };
//! type CommandRun =
//!   | { kind: 'finished'; success: boolean; stdout: Uint8Array; stderr: Uint8Array }
//!   | { kind: 'no-result' };
//! class ToolCommands {
//!   run(program: string, args: string[], cwd: string, envAdditions: [string, string][]): CommandRun;
//!   endAll(): void;
//! }
//! ```

/// Import the sorted maps.
/// What:
/// `BTreeMap` is the standard map that keeps its keys sorted and owns them;
/// its sibling `HashMap` finds a key faster but forgets the order.
/// Why:
/// The environment snapshot is a map of variable names to values,
/// and the active children are kept by their own number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const environment = new Map<string, string>();
/// const activeChildren = new Map<number, ActiveChild>();
/// ```
use std::collections::BTreeMap;

/// Import the operating system text type.
/// What:
/// `OsString` is an owned string whose bytes the operating system allows,
/// even when they are not UTF-8;
/// its sibling `String` is always valid UTF-8.
/// Why:
/// Environment values are kept exactly as the operating system gives them,
/// and `Command::env` takes them in that form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
use std::ffi::OsString;

/// Import the owned descriptor type.
/// What:
/// `OwnedFd` is a file descriptor that closes itself when dropped.
/// Its sibling `BorrowedFd` only lends a descriptor one call at a time.
/// Why:
/// A `pidfd` names the child process so ending it cannot reach a reused process number,
/// and owning it closes the descriptor when the child is forgotten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no descriptor value type in its standard library;
/// // a child is named by its ChildProcess object instead.
/// ```
#[cfg(unix)]
use std::os::fd::OwnedFd;

/// Import the Windows process handle type and conversions.
/// What:
/// `OwnedHandle` is a Windows kernel handle that closes itself when dropped;
/// `AsRawHandle` and `FromRawHandle` lend and take its raw handle value.
/// Why:
/// A process handle names the child so ending it cannot reach a reused process number,
/// and owning it closes the handle when the child is forgotten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node names a child by its ChildProcess object.
/// ```
#[cfg(windows)]
use std::os::windows::io::{
    AsRawHandle,
    FromRawHandle,
    OwnedHandle,
};

/// Import the Unix permission bits.
/// What:
/// `PermissionsExt` adds `.mode()` to file metadata on Unix.
/// Why:
/// A program on `PATH` counts only when someone may execute it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node checks executable permission itself through fs.accessSync(path, fs.constants.X_OK).
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Import the Unix exit-status signal reader.
/// What:
/// `ExitStatusExt` adds `.signal()` to a finished child's status.
/// Why:
/// A child killed by a signal was ended early and must give no result,
/// which is different from a program exiting with a failing status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reports `signal` on the close event beside the exit code.
/// ```
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Commands take borrowed paths,
/// while a found program path is returned owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments,
/// its folder and its variables;
/// `Stdio` chooses what the child sees on its three streams.
/// Why:
/// Each tool command runs as a child with its output captured and its input closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// Import the atomic flag and number.
/// What:
/// `AtomicBool` is a shared true-or-false value safe to change from any thread;
/// `AtomicU64` is a shared 64-bit unsigned counter safe to add to from any thread.
/// Their siblings are a `Mutex<bool>` and a `Mutex<u64>`,
/// which need a lock for every read.
/// Why:
/// The caller of a command may end the prompt from another thread,
/// and each started child needs a number that no other child shares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node runs on one thread per isolate, so plain variables suffice there.
/// ```
use std::sync::atomic::{
    AtomicBool,
    AtomicU64,
    Ordering,
};

/// Import the lock.
/// What:
/// `Mutex` lets one thread at a time read or change a value it wraps.
/// Why:
/// The active children list is changed while a command starts and while another thread ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map operations on one Node thread need no lock.
/// ```
use std::sync::Mutex;

/// Import the process syscalls of rustix.
/// What:
/// `rustix` is the safe wrapper around the operating system's Unix calls used across this repository.
/// `Pid` is a process number,
/// `PidfdFlags` are options for opening a process descriptor,
/// `Signal::Kill` ends a process at once,
/// `pidfd_open`,
/// `pidfd_send_signal` and `kill_process` are the calls used here.
/// Why:
/// The repository's process groups and signals are written with rustix,
/// and a process descriptor names exactly the child this runner started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { kill } from 'node:process';
/// // Node names a child by its ChildProcess object rather than a process descriptor.
/// ```
#[cfg(unix)]
use rustix::process::{
    Pid,
    PidfdFlags,
    Signal,
    kill_process,
    pidfd_open,
    pidfd_send_signal,
};

/// Import the Windows process calls.
/// What:
/// `HANDLE` is the opaque Windows kernel handle type.
/// Why:
/// `OpenProcess` returns one for the child process that `end_all` ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node names a child by its ChildProcess object.
/// ```
#[cfg(windows)]
use windows::Win32::Foundation::HANDLE;
/// Import the Windows threading calls.
/// What:
/// `OpenProcess` opens a handle to a running process,
/// `TerminateProcess` ends it through that handle,
/// and `PROCESS_TERMINATE` requests only the right to end it.
/// Why:
/// `end_all` must end each child the runner started on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node calls process.kill(pid); a native handle would call TerminateProcess.
/// ```
#[cfg(windows)]
use windows::Win32::System::Threading::{
    OpenProcess,
    PROCESS_TERMINATE,
    TerminateProcess,
};

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot and file-tree root the prompt reads.
/// Why:
/// Tests give a snapshot with made-up variables,
/// so a command never inherits this process's real home or toolchain paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// The variable that lists where programs are found.
const PATH_VARIABLE_NAME: &str = "PATH";

/// The permission bits that let someone execute a file.
/// It is the union of owner,
/// group and other execute bits.
#[cfg(unix)]
const EXECUTE_BITS: u32 = 0o111;

/// The integer zero used to start the unique child counter.
const FIRST_CHILD_NUMBER: u64 = 0;

/// What:
/// The text of a command that finished,
/// one string for each output stream.
/// Why:
/// Starship reads stdout first and stderr when stdout is empty,
/// and the rust checks read a failed command's stderr for two exact messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandText = { stdout: string; stderr: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandText {
    /// The bytes the child wrote on standard output,
    /// decoded as UTF-8 text.
    pub stdout: String,
    /// The bytes the child wrote on standard error,
    /// decoded as UTF-8 text.
    pub stderr: String,
}

/// What:
/// What one started command gave back.
/// Why:
/// A child ended early or that could not be started gives no result,
/// while a program that ran to its own exit status reports that status and its streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandRun =
///   | { kind: 'finished'; success: boolean; stdout: Uint8Array; stderr: Uint8Array }
///   | { kind: 'no-result' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommandRun {
    /// The child exited by itself;
    /// `success` is true only for exit status zero.
    Finished {
        /// Whether the child exited with status zero.
        success: bool,
        /// The bytes written on standard output.
        stdout: Vec<u8>,
        /// The bytes written on standard error.
        stderr: Vec<u8>,
    },
    /// No usable result:
    /// the program was missing,
    /// the start failed,
    /// the caller ended the child,
    /// or the child was killed by a signal.
    NoResult,
}

/// What:
///  The methods that read the outcome of one command run.
/// Why:
///  The worker and the tool-version checks ask a finished run for its text without matching its variants each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommandRun { successfulText(): CommandText | undefined }
/// ```
impl CommandRun {
    /// What:
    /// Returns the decoded streams only when the child exited successfully with UTF-8 output.
    /// Why:
    /// Most tool checks count only a successful command as a source of the version,
    /// and the Starship command runner drops a failed or non-UTF-8 command the same way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function successfulText(run: CommandRun): CommandText | undefined {
    ///   if (run.kind !== 'finished' || !run.success) return undefined;
    ///   const decoder = new TextDecoder('utf-8', { fatal: true });
    ///   try { return { stdout: decoder.decode(run.stdout), stderr: decoder.decode(run.stderr) }; }
    ///   catch { return undefined; }
    /// }
    /// ```
    pub fn successful_text(&self) -> Option<CommandText> {
        // What:
        // `match` selects the finished-and-successful arm;
        // `success: true` matches that arm only when the exit status was zero.
        // Why:
        // The other arms have no successful text to hand back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.kind !== 'finished' || !self.success) return undefined;
        // ```
        let (stdout_bytes, stderr_bytes) = match self {
            // What:
            // The pattern binds the borrowed byte lists of a successful finished child.
            // Why:
            // Both streams must be valid UTF-8 before the caller sees text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // run.stdout; run.stderr;
            // ```
            CommandRun::Finished {
                success: true,
                stdout,
                stderr,
            } => (stdout, stderr),
            // What:
            // Every failed or missing child yields no text.
            // Why:
            // A failing status and an ended child give no result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            _ => return None,
        };
        // What:
        // `.clone()` copies the owned byte list;
        // `String::from_utf8(...)` checks the bytes are UTF-8 and turns them into owned text.
        // Its sibling `String::from_utf8_lossy` would replace invalid bytes instead of failing.
        // Why:
        // Starship's command runner drops invalid UTF-8 output rather than showing replacement characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoder = new TextDecoder('utf-8', { fatal: true });
        // const stdoutText = decoder.decode(run.stdout);
        // ```
        let stdout_text: String = match String::from_utf8(stdout_bytes.clone()) {
            Ok(text) => text,
            Err(_) => return None,
        };
        // The same UTF-8 check for standard error.
        let stderr_text: String = match String::from_utf8(stderr_bytes.clone()) {
            Ok(text) => text,
            Err(_) => return None,
        };
        // What:
        // `CommandText { ... }` builds the owned answer, and `Some(...)` wraps it as present.
        // Why:
        // The caller receives both streams after the child's bytes are gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { stdout: stdoutText, stderr: stderrText };
        // ```
        return Some(CommandText {
            stdout: stdout_text,
            stderr: stderr_text,
        });
    }
}

/// What:
/// One running child whose caller may end it.
/// Why:
/// The process descriptor names the child even after the kernel could recycle its number,
/// and the process number is the fallback when a descriptor could not be opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ActiveChild = { pid: number; pidfd: number | undefined };
/// ```
#[cfg(unix)]
struct ActiveChild {
    /// The process number the operating system gave the child at its start.
    pid: Pid,
    /// The process descriptor opened for that child,
    /// when opening it succeeded.
    pidfd: Option<OwnedFd>,
}

/// What:
/// One running child whose caller may end it on Windows.
/// Why:
/// The process handle stays open from the child's start until it finishes,
/// so `end_all` can terminate exactly the process this runner started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ActiveChild = { processHandle: Handle };
/// ```
#[cfg(windows)]
struct ActiveChild {
    /// The handle opened for the child with the right to terminate it.
    process_handle: OwnedHandle,
}

/// What:
/// The child processes one prompt started and the snapshot of variables they see.
/// Why:
/// The worker hands this value to each tool reader,
/// so it can end every child at once when the prompt ends,
/// and every later start is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ToolCommands {
///   #environment: Map<string, string>;
///   #ended = false;
///   #nextChildNumber = 0;
///   #activeChildren = new Map<number, ActiveChild>();
/// }
/// ```
pub struct ToolCommands {
    /// The variables every child receives,
    /// copied from the prompt's machine view.
    environment: BTreeMap<OsString, OsString>,
    /// Set once the caller ends the prompt;
    /// no later child starts and no result returns.
    ended: AtomicBool,
    /// The next number given to a started child so its entry can be removed by identity.
    next_child_number: AtomicU64,
    /// The children currently running,
    /// keyed by their unique number.
    active_children: Mutex<BTreeMap<u64, ActiveChild>>,
}

/// What:
///  The methods that start a child,
///  track the running children and end them all.
/// Why:
///  A tool version is read by starting its program,
///  and every child must be endable when the prompt ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ToolCommands { run(...): CommandRun; endAll(): void }
/// ```
impl ToolCommands {
    /// What:
    /// Builds a runner whose children see exactly the machine view's variables.
    /// Why:
    /// No child inherits this process's real environment,
    /// so tests and prompts with a snapshot cannot reach a real toolchain or home.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromMachine(machine: MachineThePromptRunsOn): ToolCommands {
    ///   return new ToolCommands(new Map(machine.environment));
    /// }
    /// ```
    pub fn from_machine(machine: &MachineThePromptRunsOn) -> ToolCommands {
        // What:
        // `.clone()` copies the owned map of variable names and values.
        // Why:
        // The runner lives after the caller stops lending the machine view.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = new Map(machine.environment);
        // ```
        let environment: BTreeMap<OsString, OsString> = machine.environment.clone();
        // What:
        // `AtomicBool::new(false)` makes the shared ended flag,
        // `AtomicU64::new(FIRST_CHILD_NUMBER)` makes the shared child counter,
        // and `Mutex::new(BTreeMap::new())` makes the locked empty active list.
        // Why:
        // Each new runner starts with no children and with commands still allowed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new ToolCommands(environment, false, 0, new Map());
        // ```
        return ToolCommands {
            environment,
            ended: AtomicBool::new(false),
            next_child_number: AtomicU64::new(FIRST_CHILD_NUMBER),
            active_children: Mutex::new(BTreeMap::new()),
        };
    }

    /// What:
    /// Starts one program as a child,
    /// waits for it,
    /// and returns what it did.
    /// Why:
    /// Every tool source is one command whose output the reader parses,
    /// and the child stays reachable for `end_all` while it runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function run(program: string, args: string[], cwd: string, envAdditions: [string, string][]): CommandRun;
    /// ```
    pub fn run(
        &self,
        program: &Path,
        arguments: &[String],
        working_folder: &Path,
        environment_additions: &[(&str, &str)],
    ) -> CommandRun {
        // What:
        // `Ordering::SeqCst` is the strictest atomic memory order;
        // it keeps the ended check visible across threads at once.
        // Why:
        // The ending thread and the running thread must agree whether a result is still wanted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.ended) return { kind: 'no-result' };
        // ```
        if self.ended.load(Ordering::SeqCst) {
            return CommandRun::NoResult;
        }
        // What:
        // `find_program_on_path` answers the path the program names,
        // or `None` when no executable file with that name exists.
        // Why:
        // Starship resolves every program on the snapshot's `PATH` before starting it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const resolved = findProgramOnPath(program, workingFolder, environment);
        // if (resolved === undefined) return { kind: 'no-result' };
        // ```
        let Some(resolved_program) =
            find_program_on_path(program, working_folder, &self.environment)
        else {
            return CommandRun::NoResult;
        };
        // What:
        // `Command::new` describes a child running that resolved program,
        // `.args` adds its arguments,
        // `.current_dir` sets the folder it runs in,
        // `.env_clear` removes the inherited environment,
        // `.env` adds each snapshot variable,
        // and `.stdin(Stdio::null())` connects its input to the null device.
        // Why:
        // The child needs the snapshot's variables and no terminal input,
        // and its output must not reach the screen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = spawn(resolved, args, {
        //   cwd: workingFolder,
        //   env: Object.fromEntries(environment),
        //   stdio: ['ignore', 'pipe', 'pipe'],
        // });
        // ```
        let mut command: Command = Command::new(&resolved_program);
        command
            .args(arguments)
            .current_dir(working_folder)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // What:
        // `for` walks each variable of the snapshot, and `command.env` adds its borrowed name and value.
        // Why:
        // `env_clear` removed every variable, so these are the only ones the child sees.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, value] of environment) command.env[name] = value;
        // ```
        for (name, value) in &self.environment {
            command.env(name, value);
        }
        // What:
        // `for` walks each added variable, and `command.env` sets it after the snapshot.
        // Why:
        // Starship adds `RUSTUP_TOOLCHAIN` and `RUSTUP_AUTO_INSTALL` to rust commands,
        // and an addition must win over any snapshot value of the same name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, value] of envAdditions) command.env[name] = value;
        // ```
        for (name, value) in environment_additions {
            command.env(name, value);
        }
        // What:
        // `self.active_children.lock()` acquires the lock, and `.expect(...)` fails loudly if a
        // previous holder panicked while holding it.
        // Why:
        // The child is started and recorded while the lock is held,
        // so an ending thread cannot miss it between its spawn and its registration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const active = self.lockActiveChildren();
        // ```
        let mut active_children = self
            .active_children
            .lock()
            .expect("the active child list is never poisoned");
        // What:
        // The ended flag is checked again under the lock,
        // because another thread could have ended the prompt while this call waited for it.
        // Why:
        // A command must not start after the prompt has ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.ended) return { kind: 'no-result' };
        // ```
        if self.ended.load(Ordering::SeqCst) {
            return CommandRun::NoResult;
        }
        // What:
        // `command.spawn()` starts the child and returns its handle,
        // or the operating system's error when it could not start.
        // Why:
        // A missing or unexecutable program gives no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let child;
        // try { child = spawnSync(...); } catch { return { kind: 'no-result' }; }
        // ```
        let child = match command.spawn() {
            Ok(child) => child,
            Err(_) => return CommandRun::NoResult,
        };
        // What:
        // `child.id()` gives the process number as `u32`;
        // `i32::try_from(...)` converts it to the signed width `Pid::from_raw` takes,
        // and `.ok().and_then(Pid::from_raw)` builds the optional `Pid`.
        // Why:
        // The process number is the fallback name for a child whose descriptor could not be opened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = child.pid;
        // ```
        // What:
        // On Unix `child.id()` is converted to a `Pid`;
        // on Windows the child's process handle is opened instead.
        // Why:
        // The two platforms name a running child differently for `end_all`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = i32TryFrom(child.id);
        // ```
        #[cfg(unix)]
        let process_number: Option<Pid> = i32::try_from(child.id()).ok().and_then(Pid::from_raw);
        // What:
        // `pidfd_open` opens a descriptor naming that process,
        // and `.ok()` keeps it only when the kernel allows it.
        // Why:
        // Sending a signal through the descriptor cannot reach a different process that reused the number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pidfd = pid === undefined ? undefined : tryPidfdOpen(pid);
        // ```
        #[cfg(unix)]
        let process_descriptor: Option<OwnedFd> =
            process_number.and_then(|pid| return pidfd_open(pid, PidfdFlags::empty()).ok());
        // What:
        // `fetch_add` returns the previous value and adds one;
        // the previous value is this child's unique number.
        // Why:
        // Removing the child after it finishes needs an identity no other child shares.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const childNumber = self.nextChildNumber++;
        // ```
        let child_number: u64 = self.next_child_number.fetch_add(1, Ordering::SeqCst);
        // What:
        // `if let Some(pid)` records the running child by its number,
        // and `.insert` adds the `ActiveChild` record.
        // Why:
        // `end_all` can now find and end this child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pid !== undefined) {
        //   active.set(childNumber, { pid, pidfd: processDescriptor });
        // }
        // ```
        // What:
        // On Unix `if let Some(pid)` records the running child and its optional descriptor;
        // on Windows `OpenProcess` opens a terminate right for the child and records that handle.
        // Why:
        // `end_all` can then find and end this child on either platform.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pid !== undefined) active.set(childNumber, { pid, pidfd: processDescriptor });
        // ```
        #[cfg(unix)]
        if let Some(pid) = process_number {
            active_children.insert(
                child_number,
                ActiveChild {
                    pid,
                    pidfd: process_descriptor,
                },
            );
        }
        #[cfg(windows)]
        {
            // What:
            // `OpenProcess(PROCESS_TERMINATE, false, child.id())` asks for a handle that may terminate the child.
            // Why:
            // The `Child` value moves into the wait below, so its own handle cannot be used by `end_all`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const processHandle = tryOpenProcess(child.id());
            // ```
            let opened_process = unsafe { OpenProcess(PROCESS_TERMINATE, false, child.id()) };
            // `match` wraps a successful handle as an owned handle and skips a failed open.
            if let Ok(process_handle) = opened_process {
                // What:
                // `OwnedHandle::from_raw_handle` takes ownership of the raw Windows handle.
                // The `unsafe` is required because ownership moves to the value that will close it.
                // Why:
                // Dropping the record closes the handle without leaving it to leak.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const owned = new OwnedHandle(processHandle);
                // ```
                let owned_process: OwnedHandle =
                    unsafe { OwnedHandle::from_raw_handle(process_handle.0) };
                active_children.insert(
                    child_number,
                    ActiveChild {
                        process_handle: owned_process,
                    },
                );
            }
        }
        // What:
        // `drop(active_children)` releases the lock before waiting,
        // because the ending thread must be able to take it while this thread waits.
        // Why:
        // Holding the lock through `wait_with_output` would block `end_all`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // active.unlock();
        // ```
        drop(active_children);
        // What:
        // `child.wait_with_output()` waits for this child to exit and reads both pipes to their ends.
        // Why:
        // Waiting for the exit status is how this runner tells a finished command from a killed one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = await waitWithOutput(child);
        // ```
        let output_result = child.wait_with_output();
        // What:
        // `lock` takes the active list again, and `.remove(&child_number)` forgets this child.
        // Why:
        // A finished child must not be signalled by a later `end_all`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.activeChildren.delete(childNumber);
        // ```
        {
            let mut completed_children = self
                .active_children
                .lock()
                .expect("the active child list is never poisoned");
            completed_children.remove(&child_number);
        }
        // What:
        // `self.ended.load(...)` re-reads the ended flag,
        // and `output_result` is matched for the operating system's answer.
        // Why:
        // A child the caller ended, or one whose pipes could not be read, gives no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.ended || output === undefined) return { kind: 'no-result' };
        // ```
        if self.ended.load(Ordering::SeqCst) {
            return CommandRun::NoResult;
        }
        // What:
        // `match` extracts the finished output or returns no result when waiting failed.
        // Why:
        // A failed wait leaves no status to judge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!outputResult.ok) return { kind: 'no-result' };
        // const output = outputResult.value;
        // ```
        let output = match output_result {
            Ok(output) => output,
            Err(_) => return CommandRun::NoResult,
        };
        // What:
        // `.signal()` answers the signal number when a signal ended the child, or `None` for an exit.
        // Why:
        // A child ended by a signal is an ended child and gives no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (output.signal !== null) return { kind: 'no-result' };
        // ```
        // What:
        // On Unix `.signal()` reports a signal that ended the child;
        // on Windows there is no Unix signal to read from the status.
        // Why:
        // A child ended by a signal on Unix is an ended child and gives no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (process.platform !== 'win32' && output.signal !== null) return { kind: 'no-result' };
        // ```
        #[cfg(unix)]
        let ended_by_signal: bool = output.status.signal().is_some();
        #[cfg(not(unix))]
        let ended_by_signal: bool = false;
        if ended_by_signal {
            return CommandRun::NoResult;
        }
        // What:
        // `CommandRun::Finished { ... }` builds the finished result,
        // `.status.success()` says whether the exit status was zero,
        // and `.stdout` and `.stderr` move the captured byte lists into the answer.
        // Why:
        // The caller decides whether a successful status is needed or whether it must read a
        // failed command's exact stderr.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   kind: 'finished',
        //   success: output.status === 0,
        //   stdout: output.stdout,
        //   stderr: output.stderr,
        // };
        // ```
        return CommandRun::Finished {
            success: output.status.success(),
            stdout: output.stdout,
            stderr: output.stderr,
        };
    }

    /// What:
    /// Ends every child this runner started and refuses every later command.
    /// Why:
    /// The worker ends all of a prompt's work at once when a command starts or a new prompt appears,
    /// and nothing that work started may return a result after that.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function endAll(): void {
    ///   self.ended = true;
    ///   for (const child of self.activeChildren.values()) {
    ///     try { kill(child.pid, 'SIGKILL'); } catch {}
    ///   }
    /// }
    /// ```
    pub fn end_all(&self) {
        // What:
        // `.store(true, Ordering::SeqCst)` sets the shared ended flag for every thread to see.
        // Why:
        // No result from a child still waiting returns, and no new child starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // self.ended = true;
        // ```
        self.ended.store(true, Ordering::SeqCst);
        // What:
        // The lock borrows the active child list while every entry is signalled.
        // Why:
        // Ending is complete before this call returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const child of self.activeChildren.values()) signalKill(child);
        // ```
        let active_children = self
            .active_children
            .lock()
            .expect("the active child list is never poisoned");
        // What:
        // `for` walks each running child's record, and `kill_child` sends `SIGKILL` to it.
        // Why:
        // A child ends at once and its wait returns, so the worker's work is really over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const child of activeChildren) {
        //   try { process.kill(child.pid, 'SIGKILL'); } catch {}
        // }
        // ```
        for active_child in active_children.values() {
            kill_child(active_child);
        }
    }
}

/// What:
/// Sends `SIGKILL` to one active child through its process descriptor or its process number.
/// Why:
/// The descriptor is the safest name because it can never point at a reused process number,
/// and the number is used only when the descriptor could not be opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function killChild(child: ActiveChild): void {
///   try {
///     if (child.pidfd !== undefined) pidfdSendSignal(child.pidfd, 'SIGKILL');
///     else process.kill(child.pid, 'SIGKILL');
///   } catch {}
/// }
/// ```
#[cfg(unix)]
fn kill_child(active_child: &ActiveChild) {
    // What:
    // `if let Some(pidfd)` tests for the opened descriptor and borrows it.
    // Why:
    // `pidfd_send_signal` takes a borrowed descriptor and sends its signal to that exact process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (activeChild.pidfd !== undefined) {
    //   pidfdSendSignal(activeChild.pidfd, 'SIGKILL');
    // }
    // ```
    if let Some(pidfd) = &active_child.pidfd {
        // What:
        // `let _ = ...` discards whether the process was already gone;
        // a failed signal ends nothing that still needs ending.
        // Why:
        // The child may have exited just before the caller ended the prompt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { pidfdSendSignal(pidfd, 'SIGKILL'); } catch {}
        // ```
        let _ = pidfd_send_signal(pidfd, Signal::KILL);
        // This branch has sent its signal and need not send another.
        return;
    }
    // What:
    // `kill_process` sends the signal to the recorded process number.
    // Why:
    // When no descriptor could be opened, this is the remaining way to end the child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { process.kill(child.pid, 'SIGKILL'); } catch {}
    // ```
    let _ = kill_process(active_child.pid, Signal::KILL);
}

/// What:
/// Ends one active child on Windows through its open process handle.
/// Why:
/// Terminating through the handle reaches exactly the process this runner started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function killChild(child: ActiveChild): void {
///   try { terminateProcess(child.processHandle, 1); } catch {}
/// }
/// ```
#[cfg(windows)]
fn kill_child(active_child: &ActiveChild) {
    // What:
    // `HANDLE(...)` wraps the owned handle's raw pointer value for the Win32 call verify.
    // Why:
    // `TerminateProcess` takes that raw handle and an exit code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawHandle = child.processHandle.raw;
    // ```
    let raw_handle: HANDLE =
        HANDLE(active_child.process_handle.as_raw_handle() as *mut core::ffi::c_void);
    // `let _ = ...` discards whether the process had already ended.
    let _terminated: windows::core::Result<()> =
        unsafe { TerminateProcess(raw_handle, 1) };
}

/// What:
/// Finds one program the way a shell does from a working folder and a `PATH` value.
/// Why:
/// Starship resolves `rustc`,
/// `rustup`,
/// `python`,
/// `java` and the rest from the prompt's `PATH`,
/// and a test's snapshot must decide that search instead of this process's real path list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findProgramOnPath(
///   program: string,
///   workingFolder: string,
///   environment: Map<string, string>,
/// ): string | undefined {
///   const direct = resolve(workingFolder, program);
///   if (program.includes('/')) return isExecutableFile(direct) ? direct : undefined;
///   for (const entry of (environment.get('PATH') ?? '').split(':')) {
///     const folder = entry === '' ? workingFolder : resolve(workingFolder, entry);
///     const candidate = join(folder, program);
///     if (isExecutableFile(candidate)) return candidate;
///   }
///   return undefined;
/// }
/// ```
pub(crate) fn find_program_on_path(
    program: &Path,
    working_folder: &Path,
    environment: &BTreeMap<OsString, OsString>,
) -> Option<PathBuf> {
    // What:
    // `components().count()` counts the pieces of the given program path;
    // a count above one or an absolute path means the caller named a path, not a bare program name.
    // Why:
    // A path with a separator is checked as that path, and only a bare name is searched on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namesAPath = program.isAbsolute() || program.split('/').length > 1;
    // ```
    let path_component_count: usize = program.components().count();
    // `names_a_path` is true for an absolute path or one with a folder part.
    let names_a_path: bool = program.is_absolute() || path_component_count > 1;
    // What:
    // `if names_a_path` resolves the given path against the working folder when it is relative.
    // Why:
    // `$JAVA_HOME/bin/java` and a toolchain's `bin/rustc` are named directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (namesAPath) {
    //   const candidate = isAbsolute(program) ? program : join(workingFolder, program);
    //   return isExecutableFile(candidate) ? candidate : undefined;
    // }
    // ```
    if names_a_path {
        // What:
        // `if program.is_absolute()` borrows an absolute path as is,
        // and the `else` joins a relative one to the working folder.
        // Why:
        // A relative `JAVA_HOME` names a folder under the prompt's working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = isAbsolute(program) ? program : join(workingFolder, program);
        // ```
        let candidate: PathBuf = if program.is_absolute() {
            program.to_path_buf()
        } else {
            working_folder.join(program)
        };
        // A path is answerable only when it is an executable file.
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
        return None;
    }
    // What:
    // `environment.get(OsStr::new(PATH_VARIABLE_NAME))` finds the `PATH` variable in the snapshot.
    // `OsStr::new` borrows the constant name as the map's key type.
    // Why:
    // Without `PATH` no folder is named to search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathValue = environment.get('PATH');
    // if (pathValue === undefined) return undefined;
    // ```
    let path_value = environment.get(std::ffi::OsStr::new(PATH_VARIABLE_NAME))?;
    // What:
    // `std::env::split_paths` walks the platform's folder separator in the `OsStr`.
    // Why:
    // `PATH` is one text holding several folders separated by `:`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of pathValue.split(path.delimiter)) {
    // ```
    for path_entry in std::env::split_paths(path_value) {
        // What:
        // `path_entry.as_os_str().is_empty()` tests for an empty entry, which names the working folder.
        // Why:
        // A leading, trailing or doubled separator in `PATH` means the current folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = entry === '' ? workingFolder : entry;
        // ```
        let directory: PathBuf = if path_entry.as_os_str().is_empty() {
            working_folder.to_path_buf()
        } else if path_entry.is_absolute() {
            path_entry.clone()
        } else {
            working_folder.join(&path_entry)
        };
        // What:
        // `.join(program)` adds the bare program name to this path entry.
        // Why:
        // A `PATH` entry names a folder that may hold the program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(directory, program);
        // ```
        let candidate: PathBuf = directory.join(program);
        // An executable file with that name is the program the shell would start.
        if is_executable_file(&candidate) {
            return Some(candidate);
        }
    }
    return None;
}

/// What:
/// Says whether a path is a regular file with at least one execute bit set.
/// Why:
/// A folder or a non-executable data file on `PATH` is not a program the shell would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean {
///   try {
///     const stat = statSync(path);
///     return stat.isFile() && (stat.mode & 0o111) !== 0;
///   } catch {
///     return false;
///   }
/// }
/// ```
#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    // What:
    // `fs::metadata` follows symbolic links and returns `Result<Metadata, io::Error>`;
    // `match` keeps the metadata or returns false for a missing path.
    // Why:
    // A missing `PATH` entry is not an executable program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata;
    // try { metadata = statSync(path); } catch { return false; }
    // ```
    let metadata: std::fs::Metadata = match std::fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(_) => return false,
    };
    // A directory named like a program is not a program.
    if !metadata.is_file() {
        return false;
    }
    // What:
    // `.permissions().mode()` reads the Unix permission bits as `u32`,
    // `& EXECUTE_BITS` keeps only the execute bits,
    // and `!= 0` asks whether any is set.
    // Why:
    // The shell starts only a file that is marked executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (metadata.mode & 0o111) !== 0;
    // ```
    let mode: u32 = metadata.permissions().mode();
    return mode & EXECUTE_BITS != 0;
}

/// What:
/// Says whether a path is a regular file on Windows.
/// Why:
/// Windows has no Unix execute bits,
/// so a regular file named on `PATH` counts as a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean {
///   try { return statSync(path).isFile(); } catch { return false; }
/// }
/// ```
#[cfg(not(unix))]
fn is_executable_file(path: &Path) -> bool {
    // What:
    // `std::fs::metadata(path)` follows links and returns metadata or an error;
    // `.map(...)` answers whether it is a regular file, and `.unwrap_or(false)` treats an error as no file.
    // Why:
    // A missing folder entry or directory is not a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return statSync(path).isFile(); } catch { return false; }
    // ```
    return std::fs::metadata(path)
        .map(|metadata| return metadata.is_file())
        .unwrap_or(false);
}
