//! What:
//!  Deterministic fake worker process for the captured workload cases.
//! Why:
//!  The fixtures record inert Node stand-in behavior;
//!  this native test helper mirrors the same commit,
//!  query,
//!  warning,
//!  hold and refusal results without starting Node or shell programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // inert Node stand-ins in disposable bin folders
//! ```

/// Import the fake configuration record from the fixture.
/// What:
///     `WorkloadConfig` lists the configured stand-in answers and failures.
/// Why:
///     The fake process behavior follows the captured case input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const config = JSON.parse(readFileSync(join(root, 'fake-config.json'), 'utf8'));
/// ```
use super::workload_editors_and_hooks_fixture::WorkloadConfig;

/// Import the outcome and captured invocation records.
/// What:
///     `ProcessOutcome` stores exit facts and streams,
///     and `ExpectedInvocation` is the normalized call shape.
/// Why:
///     The fake returns process outcomes and tests compare normalized invocations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { exitCode, signal, stdout, stderr, durationMs }
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// What:
/// `ExpectedInvocation` is one normalized process call,
/// `normalize_path` and `normalize_root` rewrite fixture paths to their placeholders.
/// Why:
/// the fake returns outcomes and the tests compare its recorded calls against the captured expectations.
use crate::concurrent_worker_test_support::{
    ExpectedInvocation,
    normalize_path,
    normalize_root,
};

/// Import the worker process trait and records.
/// What:
///     `ConcurrentWorkerProcess` is the boundary the workloads call,
///     `ProcessSpec` carries one command and `RunningWorkerProcess` is a started handle.
/// Why:
///     The fake replaces the shared supervisor in these controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WorkerProcess { start; readBytes; checkedOutput }
/// ```
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};

/// Import filesystem and path types.
/// What:
///     `std::fs` creates work record folders and files,
/// and `Path`/`PathBuf` name the disposable root.
/// Why:
///     Work record presence is observed through the real filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        Arc,
        Mutex,
        atomic::{
            AtomicBool,
            Ordering,
        },
    },
};
/// What:
/// `watch` is tokio's broadcast channel whose receivers wake when the exit flag changes.
/// Why:
/// the fake process publishes its exit notice through one sender so every waiter wakes without polling.
use tokio::sync::watch;

/// Import the captured stand-in command behavior.
/// What:
///     The child module answers real-Git queries and wrapper commits for the fake process.
/// Why:
///     Keeping command behavior separate keeps each source file within the size limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // inert Node stand-in command handling
/// ```
#[path = "workload_editors_and_hooks_test_fake_commands.rs"]
mod workload_editors_and_hooks_test_fake_commands;

/// What:
///  Length of one fake commit object id in hexadecimal characters.
/// Why:
///  The captured state uses a fixed forty-character prefix plus a counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'a'.repeat(36) + counter.toString(16).padStart(4, '0')
/// ```
/// What:
///  Mutable fake repository state shared by all invocations.
/// Why:
///  Each commit advances HEAD and records its token-to-commit mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { head: '1'.repeat(40), commits: {}, counter: 0 }
/// ```
struct FakeState {
    /// Current HEAD object id.
    head: String,
    /// Landed commits by attempt token.
    commits: BTreeMap<String, String>,
    /// Number of successful commits.
    counter: u32,
}

/// What:
///  A started fake process handle.
/// Why:
///  Held victims stay unsettled until killed,
///  and settled commands return their recorded outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { isSettled, outcome: Promise<ProcessOutcome>, killGroup }
/// ```
struct FakeRunning {
    /// Whether the process has settled.
    settled: Arc<AtomicBool>,
    /// Broadcasts the settled outcome or failure.
    sender: watch::Sender<Option<Result<ProcessOutcome, String>>>,
}

/// What:
///  Implementation of the running process trait for the fake.
/// Why:
///  The workload reads settlement and awaits the outcome through this trait.
impl RunningWorkerProcess for FakeRunning {
    /// What:
    ///  Report whether the process settled.
    /// Why:
    ///  The push wait checks this on every poll.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// running.isSettled()
    /// ```
    fn is_settled(&self) -> bool {
        return self.settled.load(Ordering::SeqCst);
    }

    /// What:
    ///  Wait for the stored outcome.
    /// Why:
    ///  Attempt settlement reads exit code and streams here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await running.outcome
    /// ```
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

    /// What:
    ///  Kill a held process with `SIGKILL`.
    /// Why:
    ///  The kill baseline expects a killed victim whose grade is signal SIGKILL.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// running.killGroup()
    /// ```
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async move {
            if !self.settled.swap(true, Ordering::SeqCst) {
                let outcome: ProcessOutcome = ProcessOutcome {
                    exit_code: -1.0,
                    signal: Some(String::from("SIGKILL")),
                    stdout: String::new(),
                    stderr: String::new(),
                    duration_ms: 0.0,
                };
                let _previous = self.sender.send_replace(Some(Ok(outcome)));
            }
            return Ok(());
        });
    }
}

/// What:
///  Native stand-in process whose behavior comes from one captured workload case.
/// Why:
///  It records exact invocations and mirrors commit,
///  query,
///  work record and warning behavior without executing Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // inert Node stand-ins in disposable bin folders
/// ```
pub(crate) struct WorkloadFakeProcess {
    /// Disposable root containing `bin/realgit` and the repository.
    root: PathBuf,
    /// Branch whose push records the stand-in writes.
    branch: String,
    /// Captured stand-in configuration.
    config: WorkloadConfig,
    /// Mutable commit state.
    state: Mutex<FakeState>,
    /// Recorded command specifications in call order.
    invocations: Mutex<Vec<ProcessSpec>>,
}

/// What:
///  Construction and normalized recording for the fake process.
/// Why:
///  Tests build one fake per captured case and compare normalized invocations.
impl WorkloadFakeProcess {
    /// What:
    ///  Build a fake process with the initial HEAD and no commits.
    /// Why:
    ///  The captured state starts from HEAD `1111111111111111111111111111111111111111`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { head: '1'.repeat(40), commits: {}, counter: 0 }
    /// ```
    pub(crate) fn new(
        root: PathBuf,
        branch: &str,
        config: WorkloadConfig,
    ) -> Self {
        return Self {
            root,
            branch: branch.to_owned(),
            config,
            state: Mutex::new(FakeState {
                head: String::from("1111111111111111111111111111111111111111"),
                commits: BTreeMap::new(),
                counter: 0,
            }),
            invocations: Mutex::new(Vec::new()),
        };
    }

    /// What:
    ///  Record one process specification in call order.
    /// Why:
    ///  The fixture compares every Git and real-Git invocation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fs.appendFileSync(log, JSON.stringify(invocation) + '\n');
    /// ```
    fn record(
        &self,
        spec: &ProcessSpec,
    ) {
        let mut guard = self
            .invocations
            .lock()
            .expect("the invocation lock is healthy");
        guard.push(spec.clone());
    }

    /// What:
    ///  Return the normalized recorded invocations.
    /// Why:
    ///  The captured fixture replaces roots by `<root>` and sorts environment keys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// invocations.map((call) => ({ ...call, cwd: normalize(call.cwd), env: sorted(call.env) }))
    /// ```
    pub(crate) fn normalized_invocations(&self) -> Vec<ExpectedInvocation> {
        let guard = self
            .invocations
            .lock()
            .expect("the invocation lock is healthy");
        let mut normalized: Vec<ExpectedInvocation> = Vec::with_capacity(guard.len());
        for invocation in guard.iter() {
            let mut env: BTreeMap<String, String> = BTreeMap::new();
            for (name, value) in &invocation.env {
                env.insert(
                    name.clone(),
                    normalize_root(value.as_str(), self.root.as_path()),
                );
            }
            normalized.push(ExpectedInvocation {
                command: normalize_path(invocation.command.as_path(), self.root.as_path()),
                args: invocation.args.clone(),
                cwd: normalize_path(invocation.cwd.as_path(), self.root.as_path()),
                env,
            });
        }
        return normalized;
    }

    /// What:
    ///  Tell whether a specification runs the fake real-Git program.
    /// Why:
    ///  Real-Git queries and wrapper commits follow different stand-in branches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path.basename(process.argv[1]) === 'realgit'
    /// ```
    fn is_real_git(
        &self,
        spec: &ProcessSpec,
    ) -> bool {
        return spec.command == self.root.join("bin").join("realgit");
    }

    /// What:
    ///  Build one settled or held running handle.
    /// Why:
    ///  Both command classes return the same handle type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { settled: true, outcome: Promise.resolve(outcome) }
    /// ```
    fn settled_handle(
        &self,
        outcome: ProcessOutcome,
    ) -> Box<dyn RunningWorkerProcess> {
        let (sender, _receiver) = watch::channel(Some(Ok(outcome)));
        return Box::new(FakeRunning {
            settled: Arc::new(AtomicBool::new(true)),
            sender,
        }) as Box<dyn RunningWorkerProcess>;
    }

    /// What:
    ///  Build an unsettled handle that settles only when killed.
    /// Why:
    ///  The kill baseline waits for a push record while its victim stays alive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (true) Atomics.wait(cell, 0, 0, 1000);
    /// ```
    fn held_handle(&self) -> Box<dyn RunningWorkerProcess> {
        let (sender, _receiver) = watch::channel(None);
        return Box::new(FakeRunning {
            settled: Arc::new(AtomicBool::new(false)),
            sender,
        }) as Box<dyn RunningWorkerProcess>;
    }
}

/// What:
///  Implementation of the worker process trait for the fake.
/// Why:
///  The workloads reach real Git and wrapper Git through this one boundary.
impl ConcurrentWorkerProcess for WorkloadFakeProcess {
    /// What:
    ///  Start a real-Git query or wrapper command.
    /// Why:
    ///  Real-Git runs return a settled outcome,
    ///  held wrapper commits stay unsettled until killed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startProcess(spec)
    /// ```
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            if !self.is_real_git(spec)
                && spec.command.as_os_str() == "git"
                && self.config.missing_git == Some(true)
            {
                return Err(String::from("could not start git"));
            }
            self.record(spec);
            if self.is_real_git(spec) {
                let outcome: ProcessOutcome = self.real_git_outcome(spec);
                return Ok(self.settled_handle(outcome));
            }
            let (outcome, hold): (ProcessOutcome, bool) = self.wrapper_outcome_or_hold(spec);
            if hold {
                return Ok(self.held_handle());
            }
            return Ok(self.settled_handle(outcome));
        });
    }

    /// What:
    ///  Refuse a byte read.
    /// Why:
    ///  These explicit-path workloads never call the byte read path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unexpected readBytes')
    /// ```
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        self.record(spec);
        return Box::pin(async {
            return Err(String::from("unexpected read_bytes"));
        });
    }

    /// What:
    ///  Answer one checked real-Git output query.
    /// Why:
    ///  Attempt launch reads HEAD through this method and a failed query carries the command text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runChecked(spec)
    /// ```
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        return Box::pin(async move {
            self.record(spec);
            let outcome: ProcessOutcome = self.real_git_outcome(spec);
            if outcome.exit_code != 0.0 {
                return Err(format!(
                    "{} {} exited {}\n{}{}",
                    spec.command.display(),
                    spec.args.join(" "),
                    outcome.exit_code as i32,
                    outcome.stderr,
                    outcome.stdout
                ));
            }
            return Ok(outcome.stdout);
        });
    }
}
