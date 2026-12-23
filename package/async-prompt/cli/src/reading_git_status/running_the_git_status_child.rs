//! What:
//! Starts the one `git status --porcelain=v2 --branch --show-stash` child in a folder,
//! lets its caller end it,
//! and parses its output only when it exits with status zero.
//! Why:
//! The owner chose running plain `git` for the Git status segment,
//! with optional locks off so the prompt writes no index lock.
//! A child that is ended before it finishes,
//! or that exits with any other status,
//! gives no result:
//! porcelain v2 has no completion marker,
//! so its bytes alone cannot prove it finished.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_git_status/running_the_git_status_child.ts
//! class RunningGitStatus {
//!   end(): void; // kills and reaps the child
//!   finish(): GitStatus | undefined; // reads output only on exit status 0
//! }
//! function startGitStatus(folder: string): RunningGitStatus; // throws on spawn failure
//! function startGitStatusWithEnvironment(folder: string, environment: Map<string, string>): RunningGitStatus;
//! function readGitStatus(folder: string): GitStatus | undefined;
//! function readGitStatusWithEnvironment(folder: string, environment: Map<string, string>): GitStatus | undefined;
//! ```

/// Import the standard input/output traits and error type.
/// What:
/// `std::io` holds `Read` (whose `read_to_string` drains a pipe into text) and `Error`/`Result` for failures.
/// Why:
/// Finishing the call reads the child's standard output and reports a start failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::io::Read;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Starting Git only needs to borrow the working folder for the child's current directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the sorted map of environment variables.
/// What:
/// `BTreeMap` is a map that owns its keys and keeps them sorted;
/// its siblings `HashMap` has no order and `Vec<(K, V)>` repeats keys.
/// Why:
/// A test supplies the child's own `HOME` and runtime folder by handing a complete map here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Map<string, string>` is in the language.
/// ```
use std::collections::BTreeMap;

/// Import the operating system's owned text type.
/// What:
/// `OsString` is owned text whose bytes need not be valid UTF-8;
/// its sibling `String` is always valid UTF-8.
/// Why:
/// Environment variable names and values are passed as the operating system gave them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// ```
use std::ffi::OsString;

/// Import the child process builder and handles.
/// What:
/// `Child` is the running process handle,
/// `Command` describes the program and arguments,
/// and `Stdio` selects what the child's three streams connect to.
/// Why:
/// This file starts `git`,
/// keeps its handle so the caller can end it,
/// and captures its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Import the parsed status record.
/// What:
/// `GitStatus` holds the branch headers,
/// stash count and entry counts the segment needs.
/// Why:
/// A finished successful child produces this value for the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitStatus } from './git_status_of_a_folder.ts';
/// ```
use crate::reading_git_status::git_status_of_a_folder::GitStatus;

/// Import the porcelain v2 parser.
/// What:
/// `parse_git_status_porcelain_v2` turns complete output text into a `GitStatus`.
/// Why:
/// The child runner calls it only after Git exits with status zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseGitStatusPorcelainV2 } from './parsing_porcelain_v2.ts';
/// ```
use crate::reading_git_status::parsing_porcelain_v2::parse_git_status_porcelain_v2;

/// The program name the design chose;
/// plain `git` finds whatever wrapper or Git is first on `PATH`.
const GIT_PROGRAM: &str = "git";

/// What:
///     `-c` is Git's global option that sets one setting for this command alone;
///     the next argument is the setting.
/// Why:
///     A setting given here wins over the same setting in the repository's own files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTING_OPTION = '-c';
/// ```
const SETTING_OPTION: &str = "-c";

/// What:
///     `core.fsmonitor=false` turns off the file monitor,
///     a program a repository's settings name and `git status` starts.
/// Why:
///     Entering a folder must never run a program that folder chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_FILE_MONITOR_SETTING = 'core.fsmonitor=false';
/// ```
const NO_FILE_MONITOR_SETTING: &str = "core.fsmonitor=false";

/// What:
///     `safe.bareRepository=explicit` makes Git use a bare repository only when it is named outright,
///     never because the working folder happens to hold one.
/// Why:
///     A clone can carry a bare repository inside it as ordinary files,
///     with settings that name programs to run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMED_BARE_REPOSITORIES_ONLY_SETTING = 'safe.bareRepository=explicit';
/// ```
const NAMED_BARE_REPOSITORIES_ONLY_SETTING: &str = "safe.bareRepository=explicit";

/// The global Git option that turns off the optional index lock and its write.
/// The planning record measured `git --no-optional-locks status ...` on 2026-12-20.
const NO_OPTIONAL_LOCKS_OPTION: &str = "--no-optional-locks";

/// The subcommand whose stable machine format the parser reads.
const STATUS_SUBCOMMAND: &str = "status";

/// The porcelain format version whose records the parser understands.
const PORCELAIN_VERSION_TWO_OPTION: &str = "--porcelain=v2";

/// The option that prints branch headers before the entries.
const SHOW_BRANCH_OPTION: &str = "--branch";

/// The option that prints one `# stash <N>` header when stashes exist.
const SHOW_STASH_OPTION: &str = "--show-stash";

/// What:
/// One `git status` child that has started and may still be running.
/// Why:
/// The worker keeps this handle so it can end the child when the prompt ends,
/// and reads its parsed result only when it exits with status zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RunningGitStatus {
///   private child: ChildProcess;
///   private finished = false;
/// }
/// ```
pub struct RunningGitStatus {
    /// What:
    /// The spawned `git` process handle,
    /// whose standard output pipe is taken when finishing.
    /// Why:
    /// Ending the child and waiting for its exit status both go through this handle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private child: ChildProcess;
    /// ```
    child: Child,

    /// What:
    /// Whether this call already ended or finished the child,
    /// so a later finish gives no result and no signal is sent twice.
    /// `bool` is the two-state truth value;
    /// its sibling `Option<()>` would add a wrapper for the same two states.
    /// Why:
    /// The design says a child that is ended before it finishes gives no result,
    /// and the drop guard must not signal a reaped process number again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private finished: boolean = false;
    /// ```
    finished: bool,
}

/// What:
/// Starts one `git status --porcelain=v2 --branch --show-stash` child in a folder.
/// Why:
/// The worker needs a handle it can end when the prompt ends,
/// with Git's optional locks off and its standard input closed.
/// The child stays in the caller's process group so the worker's group end reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startGitStatus(folder: string): RunningGitStatus {
///   const child = spawn('git', ['--no-optional-locks', 'status', '--porcelain=v2', '--branch', '--show-stash'], {
///     cwd: folder,
///     stdio: ['ignore', 'pipe', 'ignore'],
///   });
///   return new RunningGitStatus(child);
/// }
/// ```
pub fn start_git_status(folder: &Path) -> std::io::Result<RunningGitStatus> {
    // What:
    // `std::env::vars_os()` yields this process's variables as owned OS strings,
    // and `.collect()` puts them into the sorted map the helper takes.
    // Why:
    // The real prompt inherits the shell's environment unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map(Object.entries(process.env));
    // ```
    let environment: BTreeMap<OsString, OsString> = std::env::vars_os().collect();
    // What:
    // `return start_git_status_with_environment(...)` hands the folder and inherited map to the shared builder.
    // Why:
    // Both the real call and a test with a disposable home build the same command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return startGitStatusWithEnvironment(folder, environment);
    // ```
    return start_git_status_with_environment(folder, &environment);
}

/// What:
/// Starts one `git status` child with the given complete environment.
/// Why:
/// Tests give a throwaway repository its own `HOME` and `XDG_RUNTIME_DIR` and remove the session bus variable,
/// without changing this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startGitStatusWithEnvironment(folder: string, environment: Map<string, string>): RunningGitStatus {
///   const child = spawn('git', [...options], { cwd: folder, env: Object.fromEntries(environment), stdio: ['ignore', 'pipe', 'ignore'] });
///   return new RunningGitStatus(child);
/// }
/// ```
pub fn start_git_status_with_environment(
    folder: &Path,
    environment: &BTreeMap<OsString, OsString>,
) -> std::io::Result<RunningGitStatus> {
    // What:
    // `Command::new("git")` names the program; it borrows the literal and runs nothing yet.
    // Why:
    // The brief requires plain `git` on `PATH`, never an absolute path to a Git binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand('git');
    // ```
    let mut command: Command = Command::new(GIT_PROGRAM);
    // What:
    // `.args([...])` adds the global option and the status options in order;
    // `&str` elements are borrowed into the command description.
    // Why:
    // Git reads `--no-optional-locks` before the subcommand,
    // and the three status options select the stable records the parser reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['-c', 'core.fsmonitor=false', '-c', 'safe.bareRepository=explicit', '--no-optional-locks', 'status', '--porcelain=v2', '--branch', '--show-stash']);
    // ```
    // The two settings keep a repository's own files from choosing a program to run.
    command
        .arg(SETTING_OPTION)
        .arg(NO_FILE_MONITOR_SETTING)
        .arg(SETTING_OPTION)
        .arg(NAMED_BARE_REPOSITORIES_ONLY_SETTING)
        .arg(NO_OPTIONAL_LOCKS_OPTION)
        .arg(STATUS_SUBCOMMAND)
        .arg(PORCELAIN_VERSION_TWO_OPTION)
        .arg(SHOW_BRANCH_OPTION)
        .arg(SHOW_STASH_OPTION);
    // What:
    // `.current_dir(folder)` lends the working folder for the child's process to start in.
    // Why:
    // Git discovers the repository from the folder the prompt shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.cwd(folder);
    // ```
    command.current_dir(folder);
    // What:
    // `.stdin(Stdio::null())` connects standard input to the null device.
    // Why:
    // A prompt child must never read from the terminal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdioInput('ignore');
    // ```
    command.stdin(Stdio::null());
    // What:
    // `.stdout(Stdio::piped())` opens a pipe the parent drains in `finish`.
    // Why:
    // The parser needs every byte Git prints,
    // and a pipe avoids deadlock because `finish` reads it to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdioOutput('pipe');
    // ```
    command.stdout(Stdio::piped());
    // What:
    // `.stderr(Stdio::null())` sends Git's error text to the null device.
    // Why:
    // A failing status gives no result,
    // and prompt child errors must never reach the terminal or fill an unread pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdioError('ignore');
    // ```
    command.stderr(Stdio::null());
    // What:
    // `.env_clear()` removes every inherited variable and `.envs(environment)` adds the given borrowed pairs.
    // Why:
    // The child sees exactly the map the caller supplied, with no ambient variable leaking in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env = Object.fromEntries(environment);
    // ```
    command.env_clear();
    command.envs(environment);
    // What:
    // `.spawn()` starts the child without waiting and returns its handle or a failure;
    // the `?` after it returns the failure from this function early or hands out the `Ok` handle.
    // `Result` is Rust's success-or-failure wrapper; its failure variant is `Err`.
    // Why:
    // The prompt wants to show its known-at-once segments while Git runs,
    // and a missing program or folder must reach the caller as a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = command.spawn(); // throws when spawning fails
    // ```
    let child: Child = command.spawn()?;
    // What:
    // A struct literal wraps the child and marks it running as this function's value.
    // Why:
    // The caller can end or finish the same child through the handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new RunningGitStatus(child);
    // ```
    return Ok(RunningGitStatus {
        child,
        finished: false,
    });
}

/// What:
/// The methods that end or finish one started Git status child.
/// Why:
/// Both methods keep the child's output meaning tied to its exit status and mark it handled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RunningGitStatus {
///   end(): void;
///   finish(): GitStatus | undefined;
/// }
/// ```
impl RunningGitStatus {
    /// What:
    /// Ends the child before it finishes and reaps it.
    /// Why:
    /// The worker ends the status call when the prompt ends or a command starts,
    /// and a later `finish` must then give no result.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// end(): void {
    ///   if (this.finished) return;
    ///   this.finished = true;
    ///   this.child.kill('SIGKILL');
    ///   this.child.wait();
    /// }
    /// ```
    pub fn end(&mut self) -> std::io::Result<()> {
        // An already finished call has no child left to signal.
        if self.finished {
            return Ok(());
        }
        // Mark it finished before the signals so a second call cannot signal a reused number.
        self.finished = true;
        // What:
        // `.kill()` sends SIGKILL to the one process this handle started on Unix.
        // Why:
        // Ending the child promptly is safe because its output is discarded unless it exits zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.child.kill('SIGKILL');
        // ```
        let kill_result: std::io::Result<()> = self.child.kill();
        // What:
        // `.wait()` waits for the child and reaps its process entry.
        // Why:
        // A killed child must be reaped so no zombie stays in the prompt's process table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.child.wait();
        // ```
        let wait_result: std::io::Result<std::process::ExitStatus> = self.child.wait();
        // Report the kill failure first; the child is still waited on so it is not left a zombie.
        match kill_result {
            Ok(()) => {}
            Err(error) => return Err(error),
        }
        // Report a wait failure when the child was signalled but could not be reaped.
        match wait_result {
            Ok(_) => return Ok(()),
            Err(error) => return Err(error),
        }
    }

    /// What:
    /// Waits for the child,
    /// reads its output and parses it only if Git exited zero.
    /// Why:
    /// The design says a child ended before it finishes has no result,
    /// so a signal or a failing status returns nothing even if bytes arrived.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): GitStatus | undefined {
    ///   if (this.finished) return undefined;
    ///   this.finished = true;
    ///   const text = readAll(this.child.stdout);
    ///   const status = this.child.wait();
    ///   if (status !== 0) return undefined;
    ///   try { return parseGitStatusPorcelainV2(text); } catch { return undefined; }
    /// }
    /// ```
    pub fn finish(&mut self) -> Option<GitStatus> {
        // A call already ended or finished gives no result.
        if self.finished {
            return None;
        }
        // Mark it finished so dropping the handle does not signal a reaped process.
        self.finished = true;
        // What:
        // `String::new()` makes an empty owned UTF-8 buffer for Git's standard output;
        // its sibling `Vec<u8>` would take bytes the parser would have to convert.
        // Why:
        // `read_to_string` appends the bytes of the pipe into this buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text = '';
        // ```
        let mut text: String = String::new();
        // What:
        // `take()` moves the pipe handle out of the child so reading borrows only the pipe;
        // the matched `Some` is the `Some` constructor that says a pipe is present.
        // Why:
        // The child was started with a piped standard output,
        // so the present case is the ordinary path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stdout = this.child.stdout;
        // ```
        let read_result: std::io::Result<usize> = match self.child.stdout.take() {
            // What: `Some(mut stdout)` binds the owned pipe and lets `read_to_string` drain it.
            // Why: Reading to end unblocks a child writing more than the pipe buffer holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // text = stdout.readToEnd();
            // ```
            Some(mut stdout) => stdout.read_to_string(&mut text),
            // What: `None` means no pipe was attached, which this function never starts.
            // Why: Treating it as an empty read lets the wait still reap the child and yields no status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // text = '';
            // ```
            None => Ok(0),
        };
        // Wait after draining output so a large answer cannot deadlock the child.
        // What:
        // `.wait()` returns the exit status the design uses to judge completion.
        // Why:
        // Only exit status zero proves Git finished printing a complete status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ending = this.child.wait();
        // ```
        let wait_result: std::io::Result<std::process::ExitStatus> = self.child.wait();
        // A failed read gives no result.
        if read_result.is_err() {
            return None;
        }
        // What:
        // `match wait_result` extracts the exit status from its `Result` wrapper.
        // Why:
        // Without a wait result there is no status to judge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!ending.ok) return undefined;
        // ```
        let exit_status: std::process::ExitStatus = match wait_result {
            // What: `Ok(status)` is the present exit status value.
            // Why: The next check asks whether it is a successful normal exit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const status = ending;
            // ```
            Ok(status) => status,
            // What: `Err(_)` means waiting for the child failed.
            // Why: No exit status means no proven complete result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            Err(_) => return None,
        };
        // What:
        // `.success()` answers true only for a normal exit with code zero.
        // Why:
        // A signal or any nonzero exit is not a complete Git answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!exitStatus.success) return undefined;
        // ```
        if !exit_status.success() {
            return None;
        }
        // What:
        // `match parse_git_status_porcelain_v2(&text)` extracts the parsed status;
        // `&text` lends the output text to the parser.
        // Why:
        // A malformed line is an unexpected answer and must give no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return parseGitStatusPorcelainV2(text); } catch { return undefined; }
        // ```
        return match parse_git_status_porcelain_v2(&text) {
            // What: `Ok(status)` is the parsed record on success.
            // Why: This is the value the segment uses.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return status;
            // ```
            Ok(status) => Some(status),
            // What: `Err(_)` is a malformed porcelain line.
            // Why: No result is better than a partial or wrong status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            Err(_) => None,
        };
    }
}

/// What:
/// The drop guard that ends and reaps a child its caller forgot to finish.
/// Why:
/// Dropping the handle must not leave a prompt child running or a zombie behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no direct TS equivalent; a finalizer kills and waits for the child
/// ```
impl Drop for RunningGitStatus {
    /// What:
    /// Ends and reaps a child the caller dropped without finishing.
    /// Why:
    /// A forgotten handle must not leave a Git child running or a zombie behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // no direct TS equivalent; a finalizer kills and waits for the child
    /// ```
    fn drop(&mut self) {
        // A finished handle already reaped its child.
        if self.finished {
            return;
        }
        // Mark it before signalling so nothing signals it twice.
        self.finished = true;
        // What:
        // `if let Err(_error) = ... {}` runs the kill and discards any error;
        // `_error` names the ignored failure to keep the error type visible.
        // Why:
        // Drop cannot report a cleanup failure, and a child that already exited needs no kill.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { this.child.kill('SIGKILL'); } catch {}
        // ```
        if let Err(_error) = self.child.kill() {}
        // Wait even when the kill failed so an exited child is still reaped.
        if let Err(_error) = self.child.wait() {}
    }
}

/// What:
/// Runs one status call to completion and gives its parsed values,
/// or nothing when it could not start or did not exit zero.
/// Why:
/// Tests and callers that need only the finished value do not have to hold a handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readGitStatus(folder: string): GitStatus | undefined {
///   try {
///     const running = startGitStatus(folder);
///     return running.finish();
///   } catch { return undefined; }
/// }
/// ```
pub fn read_git_status(folder: &Path) -> Option<GitStatus> {
    // `vars_os` gives this process's variables as owned OS strings.
    let environment: BTreeMap<OsString, OsString> = std::env::vars_os().collect();
    // The inherited environment is handed to the shared runner.
    return read_git_status_with_environment(folder, &environment);
}

/// What:
/// Runs one status call with the given complete environment and gives its parsed values,
/// or nothing when it could not start or did not exit zero.
/// Why:
/// Tests run the real child against a disposable home and runtime folder without changing this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readGitStatusWithEnvironment(folder: string, environment: Map<string, string>): GitStatus | undefined {
///   try {
///     const running = startGitStatusWithEnvironment(folder, environment);
///     return running.finish();
///   } catch { return undefined; }
/// }
/// ```
pub fn read_git_status_with_environment(
    folder: &Path,
    environment: &BTreeMap<OsString, OsString>,
) -> Option<GitStatus> {
    // What:
    // `match` extracts the started handle or returns `None` when spawning failed.
    // Why:
    // A folder without a usable `git` on `PATH` gives no status for this prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let running;
    // try { running = startGitStatusWithEnvironment(folder, environment); } catch { return undefined; }
    // ```
    let mut running: RunningGitStatus = match start_git_status_with_environment(folder, environment)
    {
        // What: `Ok(handle)` is the started child handle.
        // Why: The next line finishes that same child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // running = started;
        // ```
        Ok(handle) => handle,
        // What: `Err(_)` is a spawn or current-directory failure.
        // Why: No child started, so there is no result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        Err(_) => return None,
    };
    // Finishing reads the output, waits and parses only on a zero exit.
    return running.finish();
}
