//! What:
//!  A recording process stand-in and queued attempt launcher for client death workload controls.
//! Why:
//!  The workload code must run its real helpers,
//!  ledger updates and expectations without starting the wrapper or any real commit service client.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process-fixture stand-in with configured checked output and held starts
//! ```

/// Import the process outcome record.
/// What:
///     `ProcessOutcome` is the settled exit code,
///     signal,
///     streams and duration.
/// Why:
///     The fake running handle settles with this shared record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessOutcome = { exitCode: number; signal?: string; stdout: string; stderr: string; durationMs: number };
/// ```
use git_policy_cli_e2e::concurrent_report_ledger_model::ProcessOutcome;
/// Import the process boundary traits and command record.
/// What:
///     `ConcurrentWorkerProcess`,
/// `ProcessSpec`,
/// `RunningWorkerProcess` and `WorkerFuture` are the seam.
/// Why:
///     The workload receives the process as this trait and the fake implements it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WorkerProcess { start(spec); readBytes(spec); checkedOutput(spec); }
/// ```
use git_policy_cli_e2e::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// Import path and shared-state types.
/// What:
///     `PathBuf` names the branch reference file and `Arc`/`Mutex`/`Atomic` share fake state.
/// Why:
///     The fake keeps recorded invocations and outcomes thread-safe across concurrent finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { started: [], kills: 0 };
/// ```
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///  How a fake checked output call fails.
/// Why:
///  The rejected victim outcome case needs the exact nonzero-exit message text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { exitCode: number; stdout: string; stderr: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FakeLogFailure {
    /// Exit code of the failing read.
    pub exit_code: i32,
    /// Standard output text.
    pub stdout: String,
    /// Standard error text.
    pub stderr: String,
}

/// What:
///  Behavior configured for one fake process.
/// Why:
///  Workload controls vary the victim's landed line,
///  auto-settlement,
///  branch move side effect and optional read failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FakeBehavior = { logStdout: string; logFailure?: ...; headOutput: string; autoSettleVictim: boolean; branchMove?: [path, tip] };
/// ```
#[derive(Clone, Debug, Default)]
pub struct FakeBehavior {
    /// Standard output returned for a successful landed commit log query.
    pub log_stdout: String,
    /// Failure returned for the log query when present.
    pub log_failure: Option<FakeLogFailure>,
    /// Standard output returned for `rev-parse HEAD`.
    pub head_output: String,
    /// Whether a victim start stays unsettled until the workload kills it.
    pub hold_victim: bool,
    /// Branch reference file to rewrite and its new tip when the victim starts.
    pub branch_move: Option<(PathBuf, String)>,
    /// Whether gc-attempt labels exit with the pruned-before-landing message.
    pub pruned_attempts: bool,
    /// Optional refused start message for every attempt.
    pub start_failure: Option<String>,
}

/// What:
///  Mutable recorded facts of the fake process.
/// Why:
///  Tests inspect the started command specifications and kill calls after the workload returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { started: ProcessSpec[]; kills: number }
/// ```
struct FakeState {
    /// Configured behavior.
    behavior: FakeBehavior,
    /// Every started command specification in call order.
    started: Mutex<Vec<ProcessSpec>>,
    /// Number of kill calls delivered to fake running handles.
    kills: Arc<AtomicUsize>,
}

/// What:
///  Deterministic recording process stand-in.
/// Why:
///  Cloning shares one recorded state so the fixture keeps inspecting the same fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeProcess { constructor(public behavior) {} }
/// ```
#[derive(Clone)]
pub struct FakeProcess {
    /// Shared recorded state.
    state: Arc<FakeState>,
}

/// Methods for building and inspecting the fake process.
impl FakeProcess {
    /// What:
    ///  Build a fake process with one behavior.
    /// Why:
    ///  Each control configures only the facts its paths depend on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new FakeProcess(behavior)
    /// ```
    pub fn new(behavior: FakeBehavior) -> Self {
        return Self {
            state: Arc::new(FakeState {
                behavior,
                started: Mutex::new(Vec::new()),
                kills: Arc::new(AtomicUsize::new(0)),
            }),
        };
    }

    /// What:
    ///  Return every started command specification recorded so far.
    /// Why:
    ///  Controls assert the actual foreign commit arguments and wrapper auxiliary calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...state.started];
    /// ```
    pub fn started_specs(&self) -> Vec<ProcessSpec> {
        let guard = self
            .state
            .started
            .lock()
            .unwrap_or_else(|poisoned| return poisoned.into_inner());
        return guard.clone();
    }

    /// What:
    ///  Return how many kill calls reached fake running processes.
    /// Why:
    ///  Controls verify a victim was killed once and settled attempts were not signalled.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return state.kills;
    /// ```
    pub fn kill_calls(&self) -> usize {
        return self.state.kills.load(Ordering::SeqCst);
    }
}

/// What:
///  One fake running process.
/// Why:
///  Started attempts decide whether to kill it and later settle through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { isSettled(); outcome; killGroup(); }
/// ```
struct FakeRunning {
    /// Whether this fake process settled.
    settled: Arc<AtomicBool>,
    /// Stored outcome once settled.
    outcome: Arc<Mutex<Option<ProcessOutcome>>>,
    /// Shared kill counter.
    kills: Arc<AtomicUsize>,
}

/// What:
///  Implementation of the running process boundary for the fake.
/// Why:
///  No signal reaches any real process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeRunning implements RunningProcess { ... }
/// ```
impl RunningWorkerProcess for FakeRunning {
    /// What:
    ///  Report whether the fake process settled.
    /// Why:
    ///  The landing kill and started attempt read settlement before signalling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return settled;
    /// ```
    fn is_settled(&self) -> bool {
        return self.settled.load(Ordering::SeqCst);
    }

    /// What:
    ///  Return the stored outcome or settle successfully with an empty zero outcome.
    /// Why:
    ///  Unkilled attempts succeed while killed attempts keep their signal outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return outcome ?? { exitCode: 0, stdout: '', stderr: '', durationMs: 0 };
    /// ```
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        let settled = Arc::clone(&self.settled);
        let outcome = Arc::clone(&self.outcome);
        return Box::pin(async move {
            let mut guard = outcome
                .lock()
                .unwrap_or_else(|poisoned| return poisoned.into_inner());
            if let Some(existing) = guard.as_ref() {
                return Ok(existing.clone());
            }
            let result = ProcessOutcome {
                exit_code: 0.0,
                signal: None,
                stdout: String::new(),
                stderr: String::new(),
                duration_ms: 0.0,
            };
            *guard = Some(result.clone());
            settled.store(true, Ordering::SeqCst);
            return Ok(result);
        });
    }

    /// What:
    ///  Mark the fake process killed and record its signal outcome.
    /// Why:
    ///  A victim's killed flag and exit expectation read this outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// killed = true; outcome = { exitCode: -1, signal: 'SIGKILL' };
    /// ```
    fn kill(&self) -> WorkerFuture<'_, ()> {
        let settled = Arc::clone(&self.settled);
        let outcome = Arc::clone(&self.outcome);
        let kills = Arc::clone(&self.kills);
        return Box::pin(async move {
            let _count = kills.fetch_add(1, Ordering::SeqCst);
            if !settled.swap(true, Ordering::SeqCst) {
                let mut guard = outcome
                    .lock()
                    .unwrap_or_else(|poisoned| return poisoned.into_inner());
                if guard.is_none() {
                    *guard = Some(ProcessOutcome {
                        exit_code: -1.0,
                        signal: Some(String::from("SIGKILL")),
                        stdout: String::new(),
                        stderr: String::new(),
                        duration_ms: 0.0,
                    });
                }
            }
            return Ok(());
        });
    }
}

/// What:
///  Build the formatted nonzero-exit message of a checked read.
/// Why:
///  The workload's landed lookup compares this text with the fixture rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${spec.command} ${spec.args.join(' ')} exited ${spec.exitCode}\n${spec.stderr}${spec.stdout}`
/// ```
fn failure_message(
    spec: &ProcessSpec,
    failure: &FakeLogFailure,
) -> String {
    // What: Join the command and its arguments as the checked runner prints them.
    // Why: The command path and argument words stay unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commandLine = `${spec.command} ${spec.args.join(' ')}`;
    // ```
    let command_line = format!("{} {}", spec.command.display(), spec.args.join(" "));
    // What: Return the exact exit code and stream text.
    // Why: The captured rejection message has no separator between stderr and stdout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${command_line} exited ${exitCode}\n${stderr}${stdout}`;
    // ```
    return format!(
        "{command_line} exited {}\n{}{}",
        failure.exit_code, failure.stderr, failure.stdout
    );
}

/// What:
///  Implementation of the worker process boundary for the fake.
/// Why:
///  Workload helpers run their real capture,
///  start and lookup logic against recorded answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeProcess implements WorkerProcess { ... }
/// ```
impl ConcurrentWorkerProcess for FakeProcess {
    /// What:
    ///  Record one start,
    ///  apply configured side effects and return a running fake.
    /// Why:
    ///  The landing wait observes a moved branch while the victim start stays unsettled unless configured otherwise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// state.started.push(spec); return new FakeRunning(...);
    /// ```
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        let state = Arc::clone(&self.state);
        let spec_owned = spec.clone();
        return Box::pin(async move {
            {
                let mut started = state
                    .started
                    .lock()
                    .unwrap_or_else(|poisoned| return poisoned.into_inner());
                started.push(spec_owned.clone());
            }
            if let Some(message) = state.behavior.start_failure.as_ref() {
                return Err(message.clone());
            }
            let token = spec_owned
                .env
                .get("E2E_TOKEN")
                .cloned()
                .unwrap_or_default();
            let is_victim = token.as_str() == "E2E-TOKEN-victim";
            if is_victim
                && let Some((branch_ref, tip)) = state.behavior.branch_move.as_ref()
            {
                std::fs::write(branch_ref, tip).map_err(|error| return error.to_string())?;
            }
            let held = is_victim && state.behavior.hold_victim;
            let label = token.strip_prefix("E2E-TOKEN-").unwrap_or(token.as_str());
            let pruned = state.behavior.pruned_attempts
                && (label == "held" || label.starts_with('w'));
            let settled = Arc::new(AtomicBool::new(!held));
            let initial = if held {
                None
            } else if pruned {
                Some(ProcessOutcome {
                    exit_code: 1.0,
                    signal: None,
                    stdout: String::new(),
                    stderr: String::from(
                        "prepared objects were removed from the repository while the commit was being made, so it was not made.\n",
                    ),
                    duration_ms: 0.0,
                })
            } else {
                Some(ProcessOutcome {
                    exit_code: 0.0,
                    signal: None,
                    stdout: String::new(),
                    stderr: String::new(),
                    duration_ms: 0.0,
                })
            };
            let outcome = Arc::new(Mutex::new(initial));
            let running = FakeRunning {
                settled,
                outcome,
                kills: Arc::clone(&state.kills),
            };
            return Ok(Box::new(running) as Box<dyn RunningWorkerProcess>);
        });
    }

    /// What:
    ///  Reject a byte query the workload never makes.
    /// Why:
    ///  No client death workload path reads raw bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unsupported');
    /// ```
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async move {
            return Err(format!(
                "the fake process has no bytes for {} {}",
                spec.command.display(),
                spec.args.join(" ")
            ));
        });
    }

    /// What:
    ///  Answer `rev-parse HEAD` and landed commit log queries.
    /// Why:
    ///  Attempt launch and victim outcome read exactly those commands.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (args === ['rev-parse', 'HEAD']) return headOutput;
    /// if (args[0] === 'log') return logStdout; else throw failure;
    /// ```
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        let state = Arc::clone(&self.state);
        let spec_owned = spec.clone();
        return Box::pin(async move {
            {
                let mut started = state
                    .started
                    .lock()
                    .unwrap_or_else(|poisoned| return poisoned.into_inner());
                started.push(spec_owned.clone());
            }
            if spec_owned.args.as_slice() == ["rev-parse", "HEAD"] {
                return Ok(state.behavior.head_output.clone());
            }
            if spec_owned.args.first().map(String::as_str) == Some("log") {
                if let Some(failure) = state.behavior.log_failure.as_ref() {
                    return Err(failure_message(&spec_owned, failure));
                }
                return Ok(state.behavior.log_stdout.clone());
            }
            return Err(format!(
                "the fake process has no checked output for {} {}",
                spec_owned.command.display(),
                spec_owned.args.join(" ")
            ));
        });
    }
}
