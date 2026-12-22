//! What:
//!  A disposable command harness that implements the repository command runner trait
//!  with the shared program watch library.
//! Why:
//!  Repository setup tests start real Git and key generation commands in
//!  disposable directories,
//!  and the runner module of the concurrent suite is supplied separately.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runProcess from './process-fixture.ts' backed by the suite's process runner
//! ```

/// Import the exact command record and runner trait from the production module.
/// What:
///     `RepositoryCommand` carries program,
///     arguments,
///     directory and complete environment;
///     `RepositoryCommandRunner` is the async boundary.
/// Why:
///     The harness runs the same command type production setup builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommandSpec } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_command::{
    RepositoryCommand,
    RepositoryCommandRunner,
};

/// Import the shared process outcome record.
/// What:
///     `ProcessOutcome` holds exit code,
///     optional signal,
///     output,
///     error and duration.
/// Why:
///     Every result from the harness uses the common report record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_report_ledger_model::ProcessOutcome;

/// Import the shared library's bounded one-shot child runner.
/// What:
///     `output_of_within_bound` starts the child with anonymous output files,
///     waits under a ceiling and returns its status and captured bytes.
/// Why:
///     Program control uses the shared program watch library',
///     not raw blocking process calls without a ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runProcess(spec);
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// Import the async future and pinned pointer types.
/// What:
///     `Future` is a value that resolves later and `Pin` fixes its heap storage.
/// Why:
///     The production runner trait returns a pinned future.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunPromise = Promise<ProcessOutcome>;
/// ```
use std::future::Future;

/// Import the pinned box pointer type.
/// What:
///     `Pin<Box<T>>` owns a heap value that cannot move while polled,
///     with `Box` and `Rc` as siblings.
/// Why:
///     The trait method returns one pinned boxed future.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pinned<T> = T;
/// ```
use std::pin::Pin;

/// Import the standard process command and null input configuration.
/// What:
///     `Command` builds the exact child and `Stdio` attaches its streams.
/// Why:
///     The harness invokes a supplied program with cleared environment and null input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// Import the Unix exit-status signal reader.
/// What:
///     `ExitStatusExt` adds `signal` to the standard exit status.
/// Why:
///     A child ended by a signal reports `-1` and the signal name like Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.signalCode
/// ```
use std::os::unix::process::ExitStatusExt;

/// Import the duration and monotonic clock types.
/// What:
///     `Duration` is the ceiling type and `Instant` measures elapsed duration.
/// Why:
///     Each outcome records rounded milliseconds and the bound is explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now()
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Wait ceiling for one fixture command.
/// Why:
///  Nextest's suite slow timeout is sixty seconds and fixture commands answer in
///  milliseconds,
///  so thirty seconds bounds a hung child before the suite watchdog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIXTURE_COMMAND_CEILING = 30_000;
/// ```
const FIXTURE_COMMAND_CEILING: Duration = Duration::from_secs(30);

/// What:
///  Return the Node signal name for a raw Unix signal number.
/// Why:
///  `ProcessOutcome.signal` uses names such as `SIGKILL` in captured records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// os.constants.signals[number] // 'SIGKILL'
/// ```
fn signal_name(number: i32) -> String {
    // What: map the named signals a fixture child can plausibly receive.
    // Why:  a terminated child reports its terminating signal as a Node name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = { SIGKILL: 9, SIGTERM: 15, ... };
    // ```
    use rustix::process::Signal;
    let entries: [(Signal, &str); 12] = [
        (Signal::HUP, "SIGHUP"),
        (Signal::INT, "SIGINT"),
        (Signal::QUIT, "SIGQUIT"),
        (Signal::ABORT, "SIGABRT"),
        (Signal::KILL, "SIGKILL"),
        (Signal::SEGV, "SIGSEGV"),
        (Signal::PIPE, "SIGPIPE"),
        (Signal::ALARM, "SIGALRM"),
        (Signal::TERM, "SIGTERM"),
        (Signal::CHILD, "SIGCHLD"),
        (Signal::CONT, "SIGCONT"),
        (Signal::STOP, "SIGSTOP"),
    ];
    if let Some(named) = Signal::from_named_raw(number) {
        for (candidate, name) in entries {
            if named == candidate {
                return name.to_owned();
            }
        }
    }
    return format!("SIG{number}");
}

/// What:
///  One disposable command harness with no state of its own.
/// Why:
///  Tests pass this value as the command runner and each call owns its child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const harness = {};
/// ```
#[derive(Clone, Copy, Debug)]
pub struct DisposableCommandHarness;

impl RepositoryCommandRunner for DisposableCommandHarness {
    /// What:
    ///  Run one exact command in a disposable fixture and return its settled outcome.
    /// Why:
    ///  Setup tests need real child execution through the production boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const outcome = await runProcess(spec);
    /// ```
    fn run<'a>(
        &'a self,
        command: &'a RepositoryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ProcessOutcome, String>> + Send + 'a>> {
        return Box::pin(async move {
            // What: build the child with exact program,
            //       arguments,
            //       working directory and complete cleared-then-filled environment.
            // Why:  no inherited host variable may leak into a disposable fixture.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // spawn(spec.command, spec.args, { cwd: spec.cwd, env: spec.env, stdio: ['ignore', 'pipe', 'pipe'] });
            // ```
            let mut child: Command = Command::new(&command.program);
            child
                .args(&command.args)
                .current_dir(&command.cwd)
                .stdin(Stdio::null())
                .env_clear();
            for (name, value) in &command.env {
                child.env(name, value);
            }
            // What: start the monotonic clock before the shared library starts the child.
            // Why:  duration measures the whole command like the TypeScript fixture.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const startedAt = performance.now();
            // ```
            let started: Instant = Instant::now();
            // What: run the child to settlement through the shared program watch library.
            // Why:  every test command carries the shared bound and captured output files.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const output = outputOfWithinBound(command, ceiling);
            // ```
            let output = output_of_within_bound(&mut child, FIXTURE_COMMAND_CEILING)
                .map_err(|error| {
                    return format!("could not start {}\n{error}", command.program.display());
                })?;
            // What: convert the exit status into the shared outcome exit code and signal.
            // Why:  a signal-ending child uses exit code -1 and a signal name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // exitCode: child.exitCode ?? -1, ...(child.signalCode === null ? {} : { signal: child.signalCode })
            // ```
            let exit_code: f64 = match output.status.code() {
                Some(code) => f64::from(code),
                None => -1.0,
            };
            let signal: Option<String> = output
                .status
                .signal()
                .map(|number| return signal_name(number));
            // What: decode captured streams as replacement-tolerant UTF-8 text.
            // Why:  Node's stream consumers decode text with the same replacement rule.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // stdout = await consumeText(child.stdout)
            // stderr = await consumeText(child.stderr)
            // ```
            let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
            let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
            // What: round elapsed milliseconds to the nearest whole number.
            // Why:  TypeScript `Math.round(performance.now() - startedAt)` stores an integer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // durationMs: Math.round(performance.now() - startedAt)
            // ```
            let duration_ms: f64 = (started.elapsed().as_secs_f64() * 1000.0).round();
            return Ok(ProcessOutcome {
                exit_code,
                signal,
                stdout,
                stderr,
                duration_ms,
            });
        });
    }
}
