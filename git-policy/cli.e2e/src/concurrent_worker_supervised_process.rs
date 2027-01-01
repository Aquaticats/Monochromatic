//! What:
//!  The production process boundary built on the shared supervisor.
//! Why:
//!  Starting,
//!  bounded query capture,
//!  settlement and process-tree signals all use the repository's process library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const process = { start: startProcess, readBytes: runBytes, checkedOutput: runChecked };
//! ```

/// The scenario owns every running worker group,
/// including those awaiting a hook or an editor.
use crate::concurrent_process::{
    CommandSpec,
    ProcessOutcome,
    RunningProcess,
    start_process,
};
/// The worker interface also allows recorded attempts in deterministic tests.
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    DEFAULT_QUERY_CEILING,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// Short queries still use the shared supervisor with a progress deadline.
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_output_watched_on_the_runtime::output_watched_within_for_a_stop_awaiting;
/// What:
///  `Cadence` is how often a watch looks at the child and how long it waits before the first notice,
///  `WatchTerms` is the whole set of watch limits and notice words,
///  and `StepBound` is the bound of one watched step:
///  `EndAt` a deadline,
///  `LeaveRunning` a bounded watch that leaves the child alive,
///  or `Unbounded`.
///  Its sibling `output_watched_within_for_a_stop_awaiting` above is the watched run these terms configure.
/// Why:
///  the short worker query below builds its watch from `WatchTerms` with
///  `Cadence::standard` and bounds it with `StepBound::EndAt` at the query ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const terms = { limitMs, cadence, notices, ... };
/// await spawnWatchedOnTheRuntime(command, { terms, bound: { kind: 'end-at', ms } });
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
/// What:
///  `WatchTerms` is the whole set of watch limits,
///  cadence and notice words one watched run uses.
///  Its sibling `Cadence` above is the pause cadence inside those terms.
/// Why:
///  the short worker query below builds one term set and one `EndAt` bound from them,
///  so it ends at the shared query ceiling instead of watching forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const terms = { limitMs, cadence, notices, ... };
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
/// What:
///  `StepBound` is the bound of one watched step:
///  `EndAt` ends the child at a deadline,
///  `LeaveRunning` stops watching after a bound and leaves the child alive,
///  and `Unbounded` places no bound.
///  Its sibling `WatchTerms` above is the limits a watch starts with.
/// Why:
///  the short worker query below passes `EndAt` with the query ceiling,
///  so a stuck query is ended rather than watched for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'end-at', ms: ceiling }
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::StepBound;
/// Only a bounded query constructs a command here.
use std::process::{
    Command,
    Output,
    Stdio,
};
/// The worker provides a time bound for each repository query.
use std::time::Duration;

/// What:
///  The production process boundary built on the shared supervisor.
/// Why:
///  Scenario code starts real programs and queries through one concrete type,
///  while tests may substitute the recording trait implementation.
#[derive(Clone, Debug)]
pub struct SupervisedWorkerProcess {
    /// Ceiling of a one-shot query.
    query_ceiling: Duration,
}

/// What:
///  Implementation of the trait for this type.
/// Why:
///  The methods answer the trait contract.
impl Default for SupervisedWorkerProcess {
    /// Build the production process boundary with the fixture query ceiling.
    fn default() -> Self {
        return Self {
            query_ceiling: DEFAULT_QUERY_CEILING,
        };
    }
}

/// What:
///  Implementation of the trait for this type.
/// Why:
///  The methods answer the trait contract.
impl SupervisedWorkerProcess {
    /// What:
    ///  Build the production process boundary with the default fixture ceiling.
    /// Why:
    ///  Scenario code names one constructor rather than repeating the default bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SupervisedWorkerProcess();
    /// ```
    pub fn new() -> Self {
        return Self::default();
    }

    /// What:
    ///  Build the production process boundary with an explicit query ceiling.
    /// Why:
    ///  A control can shorten the bound when it exercises a refused or stopped query.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SupervisedWorkerProcess(ceiling);
    /// ```
    pub fn with_query_ceiling(query_ceiling: Duration) -> Self {
        return Self {
            query_ceiling,
        };
    }
}

/// What:
///  Build the standard-library command from a typed specification.
/// Why:
///  No shell parses any argument and the child receives exactly the supplied environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(spec.command, spec.args, { cwd: spec.cwd, env: spec.env });
/// ```
fn command_of(spec: &ProcessSpec) -> Command {
    let mut command: Command = Command::new(&spec.command);
    command.args(&spec.args);
    command.current_dir(&spec.cwd);
    command.env_clear();
    for (name, value) in &spec.env {
        command.env(name, value);
    }
    command.stdin(Stdio::null());
    return command;
}

/// Run a one-shot query through the shared watched supervisor with a ceiling.
async fn run_query(
    command: &mut Command,
    ceiling: Duration,
) -> Result<Output, String> {
    let terms = WatchTerms {
        limit: ceiling,
        cadence: Cadence::standard(),
        notices: Box::new(std::io::sink()),
        on_a_landing: false,
        connected_window: ceiling,
        window_variable: "CONCURRENT_WORKER_QUERY_CEILING",
        message_prefix: "git-policy concurrent worker",
    };
    let result: std::io::Result<Output> = output_watched_within_for_a_stop_awaiting(
        command,
        "a concurrent worker query",
        "concurrent-worker-query",
        terms,
        true,
        StepBound::EndAt(ceiling),
        false,
        None,
        None,
    )
    .await;
    return match result {
        Ok(output) => Ok(output),
        Err(error) => Err(error.to_string()),
    };
}

/// What:
///  Implementation of the trait for this type.
/// Why:
///  The methods answer the trait contract.
impl ConcurrentWorkerProcess for SupervisedWorkerProcess {
    /// Register the group with the scenario before handing back the worker handle.
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            let running = start_process(CommandSpec {
                command: spec.command.clone(),
                args: spec.args.clone(),
                cwd: spec.cwd.clone(),
                env: spec.env.clone(),
                input: None,
            })?;
            return Ok(Box::new(running) as Box<dyn RunningWorkerProcess>);
        });
    }

    /// Run a command and return its exact standard output bytes,
    /// rejecting a non-zero exit.
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async move {
            let mut command: Command = command_of(spec);
            let output: Output = run_query(&mut command, self.query_ceiling).await?;
            if !output.status.success() {
                let label: String = match output.status.code() {
                    Some(code) => code.to_string(),
                    None => String::from("null"),
                };
                return Err(format!(
                    "{} {} exited {}\n{}",
                    spec.command.display(),
                    spec.args.join(" "),
                    label,
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
            return Ok(output.stdout);
        });
    }

    /// Run a command that must exit zero and return its standard output text.
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        return Box::pin(async move {
            let mut command: Command = command_of(spec);
            let output: Output = run_query(&mut command, self.query_ceiling).await?;
            if !output.status.success() {
                let code: i32 = output.status.code().unwrap_or(-1);
                return Err(format!(
                    "{} {} exited {}\n{}{}",
                    spec.command.display(),
                    spec.args.join(" "),
                    code,
                    String::from_utf8_lossy(&output.stderr),
                    String::from_utf8_lossy(&output.stdout)
                ));
            }
            return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
        });
    }
}

/// What:
///  Let a commit attempt borrow the same process that scenario cancellation knows about.
/// Why:
///  Otherwise a timeout can leave a worker waiting for a service or editor after its scenario ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worker = { pid, isSettled, settle: () => outcome, kill: killGroup };
/// ```
impl RunningWorkerProcess for RunningProcess {
    /// The connection probe reads this client's sockets while it is still running.
    fn process_id(&self) -> Option<u32> {
        return Some(self.pid());
    }

    /// The outcome can be observed by multiple callers.
    fn is_settled(&self) -> bool {
        return RunningProcess::is_settled(self);
    }

    /// A signalled worker returns its recorded exit and signal just like any other command.
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        return Box::pin(async move {
            return Ok(self.outcome().await);
        });
    }

    /// A late cancellation never signals a group whose worker has already settled.
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async move {
            if self.is_settled() {
                return Ok(());
            }
            return self.kill_group();
        });
    }
}

/// What:
///  Controls for the shared-supervisor process boundary.
/// Why:
///  Real Git queries and start refusals are tested beside the implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_worker_supervised_process_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_worker_supervised_process_tests.rs"]
mod tests;
