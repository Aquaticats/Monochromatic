//! What:
//!  The real-Git read target and the minimal trait for running real Git commands.
//! Why:
//!  Git reads need one worktree,
//!  the real Git executable and its complete environment,
//!  and a typed runner lets tests and sibling modules supply the command boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RealGitTarget = Pick<ScenarioRepository, 'realEnv' | 'realGit' | 'worktree'>;
//! ```

/// Import the exact captured bytes newtype and the settled process outcome record.
/// What:
///     `CapturedBytes` keeps raw standard output bytes and `ProcessOutcome` keeps the exit code,
///     signal,
/// text streams and duration.
/// Why:
///     Tree reads preserve exact bytes while every command result uses the shared ledger model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CapturedBytes, ProcessOutcome } from './concurrent_report_ledger_model.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    CapturedBytes,
    ProcessOutcome,
};

/// Import the standard future trait for the async runner method.
/// What:
///     `Future` is the type returned by an async block without naming a concrete future.
/// Why:
///     The minimal runner trait returns an awaitable future without boxing every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<RealGitRun>
/// ```
use std::future::Future;

/// Import the complete environment map type.
/// What:
///     `BTreeMap<String, String>` owns every environment variable the real Git process receives.
/// Why:
///     A complete environment instead of inherited variables keeps fixture reads isolated and ordered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NodeJS.ProcessEnv
/// ```
use std::collections::BTreeMap;

/// Import the owned and borrowed path types.
/// What:
///     `PathBuf` owns target paths and `Path` borrows one working directory.
/// Why:
///     The target stores paths while command calls borrow them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the standard child process builder.
/// What:
///     `Command` describes the program,
/// arguments,
/// working directory and environment to start.
/// Why:
///     The shared runner receives a prepared standard-library command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(command, args, { cwd, env })
/// ```
use std::process::Command;

/// Import the monotonic clock used for the outcome duration.
/// What:
///     `Instant` measures elapsed time from a monotonic source.
/// Why:
///     The ledger `ProcessOutcome` records elapsed milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now()
/// ```
use std::time::Instant;

/// Import the shared watched-child runner and its output type.
/// What:
///     `output_of` starts one program through the shared library and returns its status and exact bytes.
/// Why:
///     Program control uses the shared runner only and never blocks a thread on `Command::output`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await outputOf(command);
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of;
/// Import the shared signal name table.
/// What:
///     `signal_name` turns a signal number into the name Node reports.
/// Why:
///     A child ended by a signal carries `SIGKILL`-style text in the outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signalName } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::naming_a_signal_from_its_number::signal_name::signal_name;
/// Import the Unix exit-status signal reader.
/// What:
///     `ExitStatusExt::signal` returns the signal number that ended a child.
/// Why:
///     The outcome reads the signal number from the finished status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // status.signal
/// ```
use std::os::unix::process::ExitStatusExt;

/// What:
///  The repository fields a real-Git read starts with.
/// Why:
///  Every query runs real Git by absolute path in one worktree with one complete environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RealGitTarget = { worktree: string; realGit: string; realEnv: NodeJS.ProcessEnv };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitReadTarget {
    /// What:
    ///  Directory real Git runs in unless a call names another working directory.
    /// Why:
    ///  Read commands resolve the repository from this worktree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worktree: string;
    /// ```
    pub worktree: PathBuf,
    /// What:
    ///  Absolute path of the real Git executable,
    ///  never a wrapper on `PATH`.
    /// Why:
    ///  Observation and fixture setup must bypass the wrapper under test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// realGit: string;
    /// ```
    pub real_git: PathBuf,
    /// What:
    ///  Complete environment of every real-Git command.
    /// Why:
    ///  Fixture repositories isolate their home and Git configuration through this map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// realEnv: NodeJS.ProcessEnv;
    /// ```
    pub real_env: BTreeMap<String, String>,
}

/// What:
///  One real-Git command's settled outcome and exact standard output bytes.
/// Why:
///  Text reads consume `outcome.stdout`,
///  blob reads consume `stdout_bytes`,
///  and exit-only queries consume `outcome`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { outcome: ProcessOutcome; stdoutBytes: Buffer }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RealGitRun {
    /// What:
    ///  Exit code,
    ///  optional signal,
    ///  decoded text streams and duration of the finished command.
    /// Why:
    ///  The shared ledger record keeps every result field compatible with TypeScript.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outcome: ProcessOutcome;
    /// ```
    pub outcome: ProcessOutcome,
    /// What:
    ///  Exact standard output bytes without text decoding.
    /// Why:
    ///  Blob reads must preserve NUL and invalid UTF-8 bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stdoutBytes: Buffer;
    /// ```
    pub stdout_bytes: CapturedBytes,
}

/// What:
///  The minimal boundary for running real Git commands.
/// Why:
///  Tests can supply a stand-in runner or inspect calls while production uses the shared watched runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RunningRealGit { run(target, args, cwd): Promise<RealGitRun> }
/// ```
pub trait RunningRealGit {
    /// What:
    ///  Start the target's real Git with these arguments in this working directory.
    /// Why:
    ///  Reads differ only in arguments and cwd,
    ///  so one method carries every query.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(target: RealGitTarget, args: string[], cwd: string): Promise<RealGitRun>
    /// ```
    fn run<'a>(
        &'a self,
        target: &'a GitReadTarget,
        args: &'a [String],
        cwd: &'a Path,
    ) -> impl Future<Output = Result<RealGitRun, String>> + Send + 'a;
}

/// What:
///  The production runner backed by the shared watched-child library.
/// Why:
///  Every captured command result comes from one process-control path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchedRealGitRunner implements RunningRealGit {}
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct WatchedRealGitRunner;

/// What:
///  Run the runner's command with the shared library.
/// Why:
///  The trait implementation stays a thin forwarder to one async function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWatchedRealGit(target, args, cwd);
/// ```
impl RunningRealGit for WatchedRealGitRunner {
    /// What:
    ///  Forward the call to `run_watched_real_git`.
    /// Why:
    ///  The implementation needs an explicit future for the trait signature.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async run(target, args, cwd) { return await runWatchedRealGit(target, args, cwd); }
    /// ```
    fn run<'a>(
        &'a self,
        target: &'a GitReadTarget,
        args: &'a [String],
        cwd: &'a Path,
    ) -> impl Future<Output = Result<RealGitRun, String>> + Send + 'a {
        return async move {
            return run_watched_real_git(target, args, cwd).await;
        };
    }
}

/// What:
///  Run real Git through the shared watched runner and build the captured result.
/// Why:
///  The wrapper's process outcome and exact bytes both come from one start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// const output = await outputOf(command);
/// return { outcome, stdoutBytes: output.stdout };
/// ```
async fn run_watched_real_git(
    target: &GitReadTarget,
    args: &[String],
    cwd: &Path,
) -> Result<RealGitRun, String> {
    let program_text: String = target.real_git.to_string_lossy().into_owned();
    let mut command: Command = Command::new(&target.real_git);
    let _ = command.args(args);
    let _ = command.current_dir(cwd);
    let _ = command.env_clear();
    let _ = command.envs(&target.real_env);
    let started_at: Instant = Instant::now();
    let output: std::process::Output = match output_of(&mut command).await {
        Ok(finished) => finished,
        Err(error) => {
            let not_found: bool = error.kind() == std::io::ErrorKind::NotFound;
            let refused: bool = error.kind() == std::io::ErrorKind::PermissionDenied;
            if not_found || refused {
                return Err(format!("could not start {program_text}"));
            }
            return Err(format!(
                "{program_text} {} could not be awaited: {error}",
                args.join(" ")
            ));
        }
    };
    let duration_ms: f64 = (started_at.elapsed().as_secs_f64() * 1000.0).round();
    let exit_code: f64 = match output.status.code() {
        Some(code) => f64::from(code),
        None => -1.0,
    };
    let signal: Option<String> = output
        .status
        .signal()
        .and_then(signal_name)
        .map(String::from);
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let stdout_bytes: CapturedBytes = CapturedBytes(output.stdout);
    return Ok(RealGitRun {
        outcome: ProcessOutcome {
            exit_code,
            signal,
            stdout,
            stderr,
            duration_ms,
        },
        stdout_bytes,
    });
}

/// What:
///  Run one command and require exit code zero to return its decoded standard output.
/// Why:
///  The TypeScript `realGit` and `runChecked` helpers share this rejection text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runChecked(spec);
/// ```
pub(crate) async fn checked_stdout<R>(
    runner: &R,
    target: &GitReadTarget,
    args: &[String],
    cwd: &Path,
) -> Result<String, String>
where
    R: RunningRealGit + ?Sized,
{
    let run: RealGitRun = runner.run(target, args, cwd).await?;
    if run.outcome.exit_code != 0.0 {
        let command_line: String = format!("{} {}", target.real_git.display(), args.join(" "));
        return Err(format!(
            "{command_line} exited {}\n{}{}",
            exit_code_text(run.outcome.exit_code),
            run.outcome.stderr,
            run.outcome.stdout
        ));
    }
    return Ok(run.outcome.stdout);
}

/// What:
///  Run one command and require exit code zero to return its exact standard output bytes.
/// Why:
///  The TypeScript `runBytes` helper keeps binary output and reports only standard error on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = await runBytes(spec);
/// ```
pub(crate) async fn checked_bytes<R>(
    runner: &R,
    target: &GitReadTarget,
    args: &[String],
    cwd: &Path,
) -> Result<CapturedBytes, String>
where
    R: RunningRealGit + ?Sized,
{
    let run: RealGitRun = runner.run(target, args, cwd).await?;
    if run.outcome.exit_code != 0.0 {
        let command_line: String = format!("{} {}", target.real_git.display(), args.join(" "));
        return Err(format!(
            "{command_line} exited {}\n{}",
            exit_code_text(run.outcome.exit_code),
            run.outcome.stderr
        ));
    }
    return Ok(run.stdout_bytes);
}

/// What:
///  Run one command and return its outcome without requiring a zero exit.
/// Why:
///  Ancestry and three-way merge branches turn the exit code into a normal result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runProcess(spec);
/// ```
pub(crate) async fn process_outcome<R>(
    runner: &R,
    target: &GitReadTarget,
    args: &[String],
    cwd: &Path,
) -> Result<ProcessOutcome, String>
where
    R: RunningRealGit + ?Sized,
{
    let run: RealGitRun = runner.run(target, args, cwd).await?;
    return Ok(run.outcome);
}

/// What:
///  Spell a captured exit code as the TypeScript template string does.
/// Why:
///  Error text from `runChecked` and `runBytes` carries the numeric exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(exitCode)
/// ```
fn exit_code_text(exit_code: f64) -> String {
    if exit_code.fract() == 0.0 {
        return format!("{}", exit_code as i64);
    }
    return format!("{exit_code}");
}
