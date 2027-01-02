//! What:
//!     Runs one program by its name from `PATH`,
//!     with a deadline and a trimmed standard output.
//! Why:
//!     Every Git read of `mvm scan-a-branch` has today's limit and shows the program's own words when it fails.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/spawn.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and working folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Every Git read starts with the caller's environment and folder rather than the server's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the helper that gives a started program the caller's environment and folder.
/// What:
///     `configure_command_for` clears the inherited environment and copies who asked's entries and folder.
///     Its sibling is `run_git`,
/// which starts Git and reads its answer.
/// Why:
///     A server runs Git with the caller's environment instead of its own.
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::configure_command_for;

/// Import the error kind that names a missing program,
/// and the trait that reads a stream to its end.
/// What:
///     `ErrorKind` is the standard library's name for a failure class and `ErrorKind::NotFound`
///     is its name for a program the operating system could not find.
///     `Read` is the trait whose `read_to_end` collects every byte a pipe gives.
///     Their siblings are `io::Error` (a failure value) and `BufRead` (reads lines).
/// Why:
///     A missing `git` gets today's own sentence,
///     and each pipe is read on its own thread so a full pipe never holds Git back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// // Node reports a missing program as an error with code 'ENOENT'.
/// ```
use std::io::{
    ErrorKind,
    Read,
};

/// Import the Unix extension that names the signal that ended a child.
/// What:
///     `ExitStatusExt::signal` answers the signal number when a signal ended a process.
///     Its sibling `ExitStatus::code` answers the exit status when it ended by itself.
/// Why:
///     Today's `spawn` names the signal when a signal ended Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's child_process exit event carries `signal` as a name such as 'SIGKILL'.
/// ```
use std::os::unix::process::ExitStatusExt;

/// Import the builder that starts Git and the pipe kinds.
/// What:
///     `Command` describes the program,
/// its arguments and its three streams,
///     `ExitStatus` is how a finished child ended,
///     and `Stdio` names how each stream is wired.
///     Their sibling `Child` is a still-running process.
/// Why:
///     Each read starts `git` by name from `PATH` with its own output pipes and no input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};

/// Import the thread spawner that reads each pipe while the main thread waits.
/// What:
///     `std::thread::spawn` starts a thread that runs one closure.
///     Its sibling `thread::scope` lends captured values instead of moving them.
/// Why:
///     Reading both pipes on their own threads keeps a large output from filling a pipe and blocking Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reads the pipes asynchronously, so no thread call is needed.
/// ```
use std::thread;

/// Import the clock and the pause between checks of the child.
/// What:
///     `Instant` measures elapsed time and `Duration` names a span of time.
///     Their siblings are `SystemTime` (wall-clock time) and `u64` (a bare count of units).
/// Why:
///     Each Git read has today's deadline in milliseconds and is stopped when it passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout(..., timeout).
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The program name every Git read starts,
/// looked up on `PATH`.
/// What:
///     `GIT_PROGRAM` is the word today's `spawn` gives the operating system.
///     Its sibling is an absolute path such as `/usr/bin/git`,
/// which skips the repository's wrapper.
/// Why:
///     The repository's `git` wrapper must see every read,
/// and only the name on `PATH` reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_PROGRAM = 'git';
/// ```
const GIT_PROGRAM: &str = "git";

/// What to tell a caller whose Git is missing.
/// What:
///     This is today's `GIT_REMEDY` sentence from `package/mvm/cli/src/branch-scan-what-a-branch-adds.ts`.
///     Its sibling is the missing-program sentence itself.
/// Why:
///     Today's missing-Git error ends with this advice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_REMEDY = 'install git and put it on PATH';
/// ```
const GIT_REMEDY: &str = "install git and put it on PATH";

/// The longest argument the error's command line shows in full.
/// What:
///     This is today's `SHOWN_ARGUMENT_CHARACTERS` value from `package/mvm/cli/src/spawn-errors.ts`.
///     Its sibling is the cut argument with its remaining count.
/// Why:
///     A long argument must not fill the refusal message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHOWN_ARGUMENT_CHARACTERS = 300;
/// ```
const SHOWN_ARGUMENT_CHARACTERS: usize = 300;

/// The pause between two checks of whether Git has finished.
/// What:
///     Ten milliseconds is short enough to stop a read near its deadline and long enough not to burn a processor.
///     Its siblings are the deadline values,
/// which count seconds of work.
/// Why:
///     The standard library has no wait with a deadline,
/// so the child is asked again after this pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's child_process takes `timeout` and kills the child itself.
/// ```
const POLL_MILLISECONDS: u64 = 10;

/// What:
///     `GitReadError` holds why one Git read did not answer.
/// Why:
///     The branch reads report its message and the tree read also needs its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // CommandFailedError with exitCode and message, ExecutableNotFoundError, CommandTimedOutError
/// ```
pub(crate) struct GitReadError {
    /// What:
    ///     `exit_code` is Git's own exit status when it exited by itself,
    /// or nothing when it was missing,
    /// timed out or ended by a signal.
    ///     Its sibling is the signal that ended it.
    /// Why:
    ///     The tree read treats status {@link NO_MATCH_STATUS} as no match rather than a failure.
    pub(crate) exit_code: Option<i32>,
    /// What:
    ///     `message` owns today's refusal text,
    ///     naming the command line and Git's own words.
    ///     Its sibling is the borrowed `&str`.
    /// Why:
    ///     The caller prints this message after `mvm: `.
    pub(crate) message: String,
}

/// What:
///     `fn run_git_answer(who: &WhoAsked, args: &[String], deadline_ms: u64) -> Result<String, String>`
///     runs one Git read and answers its trimmed standard output or its refusal message.
/// Why:
///     The three branch reads each need only the message of a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function spawn({ args, command: 'git', deadlineMs }): Promise<string>
/// ```
pub(crate) fn run_git_answer(
    who: &WhoAsked,
    args: &[String],
    deadline_ms: u64,
) -> Result<String, String> {
    return match run_git(who, args, deadline_ms) {
        Ok(answer) => Ok(answer),
        Err(error) => Err(error.message),
    };
}

/// What:
///     `fn run_git(who: &WhoAsked, args: &[String], deadline_ms: u64) -> Result<String, GitReadError>`
///     starts Git by its name from who asked's PATH,
/// stops it at the deadline and keeps its trimmed standard output.
/// Why:
///     Today's `spawn` gives Git these same limits and turns a failed run into a refusal that shows Git's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGit(args: string[], deadlineMs: number): Promise<string>
/// ```
pub(crate) fn run_git(
    who: &WhoAsked,
    args: &[String],
    deadline_ms: u64,
) -> Result<String, GitReadError> {
    // What: the command line as the refusal shows it, with long arguments shortened.
    // Why:  Git's own error message names the command that failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commandLine = renderCommandLine({ args, command: 'git' });
    // ```
    let command_line: String = render_command_line(args);
    let mut command: Command = Command::new(GIT_PROGRAM);
    command.args(args);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    configure_command_for(who, &mut command);
    let mut child = match command.spawn() {
        Ok(started) => started,
        Err(error) => {
            if error.kind() == ErrorKind::NotFound {
                return Err(GitReadError {
                    exit_code: None,
                    message: format!(
                        "The executable `{GIT_PROGRAM}` was not found in any directory of PATH, so nothing ran.\n{GIT_REMEDY}"
                    ),
                });
            }
            return Err(GitReadError {
                exit_code: None,
                message: error.to_string(),
            });
        }
    };
    // What: `.map(|pipe| ...)` starts one reader thread when the pipe is present.
    // Why:  both pipes are drained while the main thread waits for Git.
    let stdout_reader: Option<thread::JoinHandle<Vec<u8>>> = child.stdout.take().map(|pipe| {
        return thread::spawn(move || {
            return read_all_bytes(pipe);
        });
    });
    let stderr_reader: Option<thread::JoinHandle<Vec<u8>>> = child.stderr.take().map(|pipe| {
        return thread::spawn(move || {
            return read_all_bytes(pipe);
        });
    });
    let started: Instant = Instant::now();
    let mut exit_status: Option<ExitStatus> = None;
    let mut timed_out: bool = false;
    let mut wait_failure: Option<String> = None;
    loop {
        match child.try_wait() {
            Ok(Some(finished)) => {
                exit_status = Some(finished);
                break;
            }
            Ok(None) => {
                if started.elapsed() >= Duration::from_millis(deadline_ms) {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                thread::sleep(Duration::from_millis(POLL_MILLISECONDS));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                wait_failure = Some(error.to_string());
                break;
            }
        }
    }
    let stdout_bytes: Vec<u8> = match stdout_reader {
        Some(reader) => reader.join().unwrap_or_default(),
        None => Vec::new(),
    };
    let stderr_bytes: Vec<u8> = match stderr_reader {
        Some(reader) => reader.join().unwrap_or_default(),
        None => Vec::new(),
    };
    if timed_out {
        return Err(GitReadError {
            exit_code: None,
            message: format!(
                "Command did not finish within {deadline_ms} ms and was stopped: {command_line}"
            ),
        });
    }
    if let Some(message) = wait_failure {
        return Err(GitReadError {
            exit_code: None,
            message,
        });
    }
    // What: the child's exit status, which the loop stored on its normal end.
    // Why:  the status decides whether Git answered or the read is a refusal.
    let finished: ExitStatus = match exit_status {
        Some(status) => status,
        None => {
            return Err(GitReadError {
                exit_code: None,
                message: String::from("Git ended without an exit status"),
            });
        }
    };
    let stdout: String = String::from_utf8_lossy(stdout_bytes.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(stderr_bytes.as_slice()).into_owned();
    if !finished.success() {
        let exit_code: Option<i32> = finished.code();
        let first_line: String = match exit_code {
            Some(code) => format!("Command exited with status {code}: {command_line}"),
            None => format!(
                "Command was ended by {}: {command_line}",
                signal_name(finished.signal())
            ),
        };
        let own_words: &str = stderr.trim();
        let message: String = if own_words.is_empty() {
            first_line
        } else {
            format!("{first_line}\n{own_words}")
        };
        return Err(GitReadError {
            exit_code,
            message,
        });
    }
    // What: `.trim()` drops whitespace around Git's output, as today's `spawn` does.
    // Why:  a trailing newline must not count as an extra line of the branch.
    return Ok(stdout.trim().to_owned());
}

/// What:
///     `fn read_all_bytes(mut stream: impl Read) -> Vec<u8>` reads every byte a pipe writes.
/// Why:
///     The reader thread drains the pipe while the main thread waits for Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAllBytes(stream: NodeJS.ReadableStream): Buffer
/// ```
fn read_all_bytes(mut stream: impl Read) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    return bytes;
}

/// What:
///     `fn signal_name(signal: Option<i32>) -> String` names the signal that ended Git,
/// or says "a signal" when the number is unknown.
/// Why:
///     Today's `CommandFailedError` names a signal as Node does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signalName(signal: number | undefined): string
/// ```
fn signal_name(signal: Option<i32>) -> String {
    let Some(number) = signal else {
        return String::from("a signal");
    };
    let name: &str = match number {
        1 => "SIGHUP",
        2 => "SIGINT",
        3 => "SIGQUIT",
        6 => "SIGABRT",
        9 => "SIGKILL",
        11 => "SIGSEGV",
        13 => "SIGPIPE",
        14 => "SIGALRM",
        15 => "SIGTERM",
        _ => "a signal",
    };
    return String::from(name);
}

/// What:
///     `fn render_command_line(args: &[String]) -> String` joins the program name and its arguments,
/// shortening each argument longer than {@link SHOWN_ARGUMENT_CHARACTERS}.
/// Why:
///     Today's refusal names the command line and cuts a long argument with how much it left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderCommandLine({ args, command }): string
/// ```
fn render_command_line(args: &[String]) -> String {
    let mut words: Vec<String> = Vec::with_capacity(args.len() + 1);
    words.push(String::from(GIT_PROGRAM));
    for argument in args {
        let characters: usize = argument.chars().count();
        if characters <= SHOWN_ARGUMENT_CHARACTERS {
            words.push(argument.clone());
            continue;
        }
        // What: the first {@link SHOWN_ARGUMENT_CHARACTERS} characters, cut at a whole character.
        // Why:  today's message shows this much and counts what it left out.
        let shown: String = argument.chars().take(SHOWN_ARGUMENT_CHARACTERS).collect();
        let left_out: usize = characters - SHOWN_ARGUMENT_CHARACTERS;
        words.push(format!("{shown}...({left_out} more characters)"));
    }
    return words.join(" ");
}
