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

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    DEFAULT_QUERY_CEILING,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::{
    Capture,
    STEP_OUTPUT_LIMIT,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::adopt;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::{
    ChildOutcome,
    outcome_of,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::{
    descendants_of,
    member_of,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_output_watched_on_the_runtime::output_watched_within_for_a_stop_awaiting;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::kill_members;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::StepBound;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::process::{
    Command,
    ExitStatus,
    Output,
    Stdio,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::Arc;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::time::{
    Duration,
    Instant,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use tokio::sync::watch;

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

/// What:
///  Convert a finished child status and its capture into the ledger outcome.
/// Why:
///  The ledger stores exit code,
///  optional signal name,
///  both streams and the rounded duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { exitCode: child.exitCode ?? -1, ...(signal ? { signal } : {}), stdout, stderr, durationMs: Math.round(now - start) };
/// ```
fn process_outcome(
    status: ExitStatus,
    capture: &Capture,
    started_at: Instant,
) -> ProcessOutcome {
    let captured = capture.snapshot(STEP_OUTPUT_LIMIT);
    let (exit_code, signal): (f64, Option<String>) = match outcome_of(status) {
        ChildOutcome::Exited(code) => (f64::from(code), None),
        ChildOutcome::Signaled(number) => (-1.0, Some(signal_name(number))),
    };
    let duration_ms: f64 = (started_at.elapsed().as_secs_f64() * 1000.0).round();
    return ProcessOutcome {
        exit_code,
        signal,
        stdout: String::from_utf8_lossy(&captured.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&captured.stderr).into_owned(),
        duration_ms,
    };
}

/// What:
///  Name one terminating signal as Node names it.
/// Why:
///  Captured outcomes and ledger checks compare the signal text,
///  while the kernel reports a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// signalCode // 'SIGKILL', 'SIGTERM', ...
/// ```
fn signal_name(signal: i32) -> String {
    let known: [(i32, &str); 22] = [
        (rustix::process::Signal::HUP.as_raw(), "SIGHUP"),
        (rustix::process::Signal::INT.as_raw(), "SIGINT"),
        (rustix::process::Signal::QUIT.as_raw(), "SIGQUIT"),
        (rustix::process::Signal::ILL.as_raw(), "SIGILL"),
        (rustix::process::Signal::TRAP.as_raw(), "SIGTRAP"),
        (rustix::process::Signal::ABORT.as_raw(), "SIGABRT"),
        (rustix::process::Signal::BUS.as_raw(), "SIGBUS"),
        (rustix::process::Signal::FPE.as_raw(), "SIGFPE"),
        (rustix::process::Signal::KILL.as_raw(), "SIGKILL"),
        (rustix::process::Signal::USR1.as_raw(), "SIGUSR1"),
        (rustix::process::Signal::SEGV.as_raw(), "SIGSEGV"),
        (rustix::process::Signal::USR2.as_raw(), "SIGUSR2"),
        (rustix::process::Signal::PIPE.as_raw(), "SIGPIPE"),
        (rustix::process::Signal::ALARM.as_raw(), "SIGALRM"),
        (rustix::process::Signal::TERM.as_raw(), "SIGTERM"),
        (rustix::process::Signal::CHILD.as_raw(), "SIGCHLD"),
        (rustix::process::Signal::CONT.as_raw(), "SIGCONT"),
        (rustix::process::Signal::STOP.as_raw(), "SIGSTOP"),
        (rustix::process::Signal::TSTP.as_raw(), "SIGTSTP"),
        (rustix::process::Signal::TTIN.as_raw(), "SIGTTIN"),
        (rustix::process::Signal::TTOU.as_raw(), "SIGTTOU"),
        (rustix::process::Signal::URG.as_raw(), "SIGURG"),
    ];
    for (number, name) in known {
        if signal == number {
            return String::from(name);
        }
    }
    return format!("SIG{signal}");
}

/// What:
///  One running process started by the shared supervisor.
/// Why:
///  Its output files keep all streams readable after exit,
///  and its pid lets a kill reach the process tree through the shared library.
struct SupervisedRunningProcess {
    /// Process number of the started child.
    pid: u32,
    /// Whether the wait task has stored an outcome.
    settled: Arc<AtomicBool>,
    /// Broadcasts the settled outcome to waiters.
    sender: watch::Sender<Option<Result<ProcessOutcome, String>>>,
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
    /// Start a command with output captured in anonymous files and wait on the runtime.
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            let capture: Capture = match Capture::new() {
                Ok(files) => files,
                Err(_) => return Err(format!("could not start {}", spec.command.display())),
            };
            let (standard_output, standard_error) = match capture.stdio() {
                Ok(streams) => streams,
                Err(_) => return Err(format!("could not start {}", spec.command.display())),
            };
            let mut command: Command = command_of(spec);
            command.stdout(standard_output).stderr(standard_error);
            let started_at: Instant = Instant::now();
            let child = match spawn_retrying_without_blocking(&mut command).await {
                Ok(started) => started,
                Err(_) => return Err(format!("could not start {}", spec.command.display())),
            };
            let pid: u32 = child.id();
            let mut owned = adopt(child);
            let (sender, _receiver) = watch::channel::<Option<Result<ProcessOutcome, String>>>(None);
            let settled: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            let task_sender = sender.clone();
            let task_settled = Arc::clone(&settled);
            tokio::spawn(async move {
                let outcome: Result<ProcessOutcome, String> = match owned.wait().await {
                    Ok(status) => Ok(process_outcome(status, &capture, started_at)),
                    Err(error) => Err(format!("could not wait for child {pid}: {error}")),
                };
                task_settled.store(true, Ordering::SeqCst);
                let _previous = task_sender.send_replace(Some(outcome));
            });
            let running = SupervisedRunningProcess {
                pid,
                settled,
                sender,
            };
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
///  Implementation of the trait for this type.
/// Why:
///  The methods answer the trait contract.
impl RunningWorkerProcess for SupervisedRunningProcess {
    /// Report whether the wait task has stored an outcome.
    fn is_settled(&self) -> bool {
        return self.settled.load(Ordering::SeqCst);
    }

    /// Wait for the stored outcome or for the channel to close.
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        return Box::pin(async move {
            let mut receiver = self.sender.subscribe();
            loop {
                let current = receiver.borrow_and_update().clone();
                if let Some(result) = current {
                    return result;
                }
                if receiver.changed().await.is_err() {
                    return Err(String::from("the process outcome channel closed"));
                }
            }
        });
    }

    /// Send SIGKILL to the child and every process below it through the shared library.
    fn kill(&self) -> WorkerFuture<'_, ()> {
        let pid: u32 = self.pid;
        return Box::pin(async move {
            if self.settled.load(Ordering::SeqCst) {
                return Ok(());
            }
            let Ok(raw_pid) = i32::try_from(pid) else {
                return Ok(());
            };
            let mut members = Vec::new();
            if let Some(root) = member_of(raw_pid) {
                members.push(root);
            }
            members.extend(descendants_of(raw_pid));
            let _delivered = kill_members(&members);
            return Ok(());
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
