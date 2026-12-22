//! What:
//!  Deterministic recording stand-in for the trace worker process boundary.
//! Why:
//!  Trace staging order needs event assertions without spawning children or racing on sleeps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the fake git script plus event log from trace-replay.unit.test.ts
//! ```

/// Import the settled process outcome record.
/// What:
///     `ProcessOutcome` carries exit code,
///     streams and duration.
/// Why:
///     Each recorded add or commit settles with this production outcome type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessOutcome = { exitCode: number; signal?: string; stdout: string; stderr: string; durationMs: number };
/// ```
use git_policy_cli_e2e::concurrent_report_ledger_model::ProcessOutcome;
/// Import the worker process traits and future alias.
/// What:
///     `ConcurrentWorkerProcess` starts commands,
/// `RunningWorkerProcess` settles them,
/// `ProcessSpec` is the exact command and `WorkerFuture` is the boxed async result.
/// Why:
///     The recording stand-in plugs into `run_trace_operations` through the same traits as the live worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentWorkerProcess, ProcessSpec, RunningWorkerProcess } from './worker-process';
/// ```
use git_policy_cli_e2e::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// Import the shared atomic and lock containers.
/// What:
///     `Arc` shares state across tasks,
///     `Mutex` protects the event list and counters and `AtomicBool` reports settlement.
/// Why:
///     Spawned lanes mutate one recorder while the test reads its events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { events: [], activeAdds: 0, maxActiveAdds: 0 };
/// ```
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the asynchronous notification primitive.
/// What:
///     `Notify` stores or delivers a barrier signal between the add and commit tasks.
/// Why:
///     Deterministic barriers replace timing sleeps while proving commit/add overlap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gate = Promise.withResolvers<void>();
/// ```
use tokio::sync::Notify;

/// What:
///  The recorded add and commit event state.
/// Why:
///  Tests inspect event order,
///  peak active adds and lock refusal events without process logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { events: string[]; activeAdds: number; maxActiveAdds: number }
/// ```
#[derive(Default)]
pub(crate) struct RecordingState {
    /// Recorded event lines in occurrence order.
    pub(crate) events: Vec<String>,
    /// Adds currently holding the simulated index lock.
    pub(crate) active_adds: usize,
    /// Peak number of adds observed at once.
    pub(crate) max_active_adds: usize,
}

/// What:
///  The work a started recording process performs when settled.
/// Why:
///  Add and commit completions have different barriers and events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunningAction = { kind: 'add'; path: string; firstOfTwo: boolean; locked: boolean } | { kind: 'commit'; token: string; firstOfTwo: boolean };
/// ```
#[derive(Clone)]
enum RunningAction {
    /// An add command holding the simulated index lock.
    Add {
        /// Path being staged.
        path: String,
        /// Whether this is the first of the two test adds.
        first_of_two: bool,
        /// Whether a concurrent add already held the lock.
        locked: bool,
    },
    /// A wrapper commit command.
    Commit {
        /// Attempt token identifying the commit.
        token: String,
        /// Whether this is the first of the two test commits.
        first_of_two: bool,
    },
}

/// What:
///  One recorded running process handle.
/// Why:
///  Settlement records the command end,
///  updates overlap counters and returns the outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { isSettled: () => boolean; settle: async () => outcome; kill: async () => {} }
/// ```
struct RecordedRunning {
    /// Shared event and overlap state.
    state: Arc<Mutex<RecordingState>>,
    /// Whether settlement has completed.
    settled: Arc<AtomicBool>,
    /// Work done on settlement.
    action: RunningAction,
    /// Gate released by the first commit start for the second add.
    second_add_gate: Arc<Notify>,
    /// Gate released by the second commit start for the first commit.
    second_commit_gate: Arc<Notify>,
}

/// Implement the running process trait over the recorded action.
impl RunningWorkerProcess for RecordedRunning {
    /// What:
    ///  Report whether settlement has completed.
    /// Why:
    ///  The trait's callers may inspect settlement before waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.settled;
    /// ```
    fn is_settled(&self) -> bool {
        return self.settled.load(Ordering::SeqCst);
    }

    /// What:
    ///  Complete the command's action and return its process outcome.
    /// Why:
    ///  Barriers force the exact add and commit event order under test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await this.action.finish();
    /// ```
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        // What: Clone the shared state and action before building the future.
        // Why: The future may outlive the borrowed trait call while tasks run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = this.state; const action = this.action;
        // ```
        let state = Arc::clone(&self.state);
        let settled = Arc::clone(&self.settled);
        let action = self.action.clone();
        let second_add_gate = Arc::clone(&self.second_add_gate);
        let second_commit_gate = Arc::clone(&self.second_commit_gate);
        return Box::pin(async move {
            let outcome: ProcessOutcome = match action {
                RunningAction::Add {
                    path,
                    first_of_two,
                    locked,
                } => {
                    // What: Yield once for the first add so a missing staging lock can overlap.
                    // Why: The deterministic join polls the second lane after this yield.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (firstOfTwo) await new Promise((resolve) => setImmediate(resolve));
                    // ```
                    if first_of_two {
                        tokio::task::yield_now().await;
                    }
                    // What: Wait for the first commit start before ending the second add.
                    // Why: The event-order assertion requires a commit start before the last add ends.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (!firstOfTwo) await commitStarted.promise;
                    // ```
                    if !first_of_two {
                        second_add_gate.notified().await;
                    }
                    // What: Release the simulated add lock and record add end.
                    // Why: The test checks peak active adds and the event positions.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // state.activeAdds -= 1; state.events.push(`add-end:${path}`);
                    // ```
                    let mut guard = state.lock().expect("the recording state lock is healthy");
                    guard.active_adds = guard.active_adds.saturating_sub(1);
                    guard.events.push(format!("add-end:{path}"));
                    // What: Choose a lock refusal exit code when two adds overlapped.
                    // Why: The TypeScript fake Git ends a locked add with status 128.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const exitCode = locked ? 128 : 0;
                    // ```
                    let exit_code: f64 = if locked { 128.0 } else { 0.0 };
                    let stderr: String = if locked {
                        String::from(
                            "fatal: Unable to create '/repo/.git/index.lock': File exists.\n",
                        )
                    } else {
                        String::new()
                    };
                    ProcessOutcome {
                        exit_code,
                        signal: None,
                        stdout: String::new(),
                        stderr,
                        duration_ms: 0.0,
                    }
                }
                RunningAction::Commit {
                    token,
                    first_of_two,
                } => {
                    // What: Keep the first commit open until the second commit starts.
                    // Why: The last commit start must occur before the first commit end.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (firstOfTwo) await secondCommitStarted.promise;
                    // ```
                    if first_of_two {
                        second_commit_gate.notified().await;
                    }
                    // What: Record the commit end event.
                    // Why: Commit overlap and ordering are asserted over these events.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // state.events.push(`commit-end:${token}`);
                    // ```
                    let mut guard = state.lock().expect("the recording state lock is healthy");
                    guard.events.push(format!("commit-end:{token}"));
                    ProcessOutcome {
                        exit_code: 0.0,
                        signal: None,
                        stdout: String::new(),
                        stderr: String::new(),
                        duration_ms: 0.0,
                    }
                }
            };
            // What: Mark settlement after the action finished.
            // Why: Callers observing the handle then see the completed outcome.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // settled = true;
            // ```
            settled.store(true, Ordering::SeqCst);
            return Ok(outcome);
        });
    }

    /// What:
    ///  End the recorded process when a caller kills it.
    /// Why:
    ///  The trait requires a kill method even though these controls never kill.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async kill() {}
    /// ```
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async {
            return Ok(());
        });
    }
}

/// What:
///  The deterministic recording process for two adds and their commits.
/// Why:
///  It enforces one simulated index lock and gates add/commit completion on deterministic barriers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fakeGit = { start(spec) { ... }, checkedOutput(spec) { ... } };
/// ```
pub(crate) struct StagingOrderProcess {
    /// Shared event and overlap state.
    state: Arc<Mutex<RecordingState>>,
    /// First staged path of the two operations.
    first_add_path: String,
    /// Second staged path of the two operations.
    second_add_path: String,
    /// Commit token of the first operation.
    first_commit_token: String,
    /// Commit token of the second operation.
    second_commit_token: String,
    /// Gate released by the first commit start for the second add.
    second_add_gate: Arc<Notify>,
    /// Gate released by the second commit start for the first commit.
    second_commit_gate: Arc<Notify>,
}

/// Methods of the deterministic recording process.
impl StagingOrderProcess {
    /// What:
    ///  Create a stand-in for two add operations with named paths and commit tokens.
    /// Why:
    ///  The stand-in recognizes only the exact commands of the trace control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new FakeGit({ firstAdd, secondAdd, firstToken, secondToken });
    /// ```
    pub(crate) fn for_operations(
        first_add_path: &str,
        second_add_path: &str,
        first_commit_token: &str,
        second_commit_token: &str,
    ) -> Self {
        return Self {
            state: Arc::new(Mutex::new(RecordingState::default())),
            first_add_path: first_add_path.to_owned(),
            second_add_path: second_add_path.to_owned(),
            first_commit_token: first_commit_token.to_owned(),
            second_commit_token: second_commit_token.to_owned(),
            second_add_gate: Arc::new(Notify::new()),
            second_commit_gate: Arc::new(Notify::new()),
        };
    }

    /// What:
    ///  Copy the recorded event lines in occurrence order.
    /// Why:
    ///  The test asserts ordering,
    ///  lock refusal absence and event counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...log];
    /// ```
    pub(crate) fn events(&self) -> Vec<String> {
        let guard = self
            .state
            .lock()
            .expect("the recording state lock is healthy");
        return guard.events.clone();
    }

    /// What:
    ///  Read the peak number of simultaneous adds.
    /// Why:
    ///  The test requires staging serialization to keep this value at one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return peakActiveAdds;
    /// ```
    pub(crate) fn max_active_adds(&self) -> usize {
        let guard = self
            .state
            .lock()
            .expect("the recording state lock is healthy");
        return guard.max_active_adds;
    }

    /// What:
    ///  Find the first add path of the two staged arguments.
    /// Why:
    ///  The stand-in records and locks the exact path each add selects.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const path = args[args.indexOf('--') + 1];
    /// ```
    fn staged_path(arguments: &[String]) -> Result<String, String> {
        let mut saw_separator: bool = false;
        for argument in arguments.iter().skip(1) {
            if argument == "--" {
                saw_separator = true;
                continue;
            }
            if saw_separator {
                return Ok(argument.clone());
            }
        }
        return Err(String::from("the add command has no path after --"));
    }
}

/// Implement the worker process boundary over the recording state.
impl ConcurrentWorkerProcess for StagingOrderProcess {
    /// What:
    ///  Start one recorded add or commit command.
    /// Why:
    ///  Starts record events and return handles whose settlement obeys the barriers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start(spec) { ... return runningHandle; }
    /// ```
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        // What: Clone the shared state,
        //  names and gates before building the future.
        // Why: The returned future must not borrow the short-lived spec or process reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = this.state; const args = spec.args;
        // ```
        let state = Arc::clone(&self.state);
        let first_add_path: String = self.first_add_path.clone();
        let second_add_path: String = self.second_add_path.clone();
        let first_commit_token: String = self.first_commit_token.clone();
        let second_commit_token: String = self.second_commit_token.clone();
        let second_add_gate = Arc::clone(&self.second_add_gate);
        let second_commit_gate = Arc::clone(&self.second_commit_gate);
        let arguments: Vec<String> = spec.args.clone();
        let token: String = spec.env.get("E2E_TOKEN").cloned().unwrap_or_default();
        return Box::pin(async move {
            let command: &str = match arguments.first() {
                Some(word) => word.as_str(),
                None => return Err(String::from("the recorded start command is empty")),
            };
            if command == "add" {
                let path: String = match Self::staged_path(arguments.as_slice()) {
                    Ok(value) => value,
                    Err(error) => return Err(error),
                };
                let first_of_two: bool = if path == first_add_path {
                    true
                } else if path == second_add_path {
                    false
                } else {
                    return Err(format!("unexpected recorded add path {path}"));
                };
                // What: Record the add start and test the simulated index lock.
                // Why: The test observes peak overlap and any add-locked event here.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // state.events.push(`add-start:${path}`);
                // const locked = state.activeAdds > 0;
                // if (locked) state.events.push(`add-locked:${path}`);
                // state.activeAdds += 1; state.maxActiveAdds = Math.max(...);
                // ```
                let locked: bool;
                {
                    let mut guard = state.lock().expect("the recording state lock is healthy");
                    guard.events.push(format!("add-start:{path}"));
                    locked = guard.active_adds > 0;
                    if locked {
                        guard.events.push(format!("add-locked:{path}"));
                    }
                    guard.active_adds += 1;
                    if guard.active_adds > guard.max_active_adds {
                        guard.max_active_adds = guard.active_adds;
                    }
                }
                let running: Box<dyn RunningWorkerProcess> = Box::new(RecordedRunning {
                    state,
                    settled: Arc::new(AtomicBool::new(false)),
                    action: RunningAction::Add {
                        path,
                        first_of_two,
                        locked,
                    },
                    second_add_gate,
                    second_commit_gate,
                });
                return Ok(running);
            }
            if command == "commit" {
                let first_of_two: bool = if token == first_commit_token {
                    true
                } else if token == second_commit_token {
                    false
                } else {
                    return Err(format!("unexpected recorded commit token {token}"));
                };
                // What: Record the commit start and release its deterministic barrier.
                // Why: The first commit releases the second add and the second commit releases the first commit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // state.events.push(`commit-start:${token}`);
                // if (firstOfTwo) secondAddGate.resolve(); else secondCommitGate.resolve();
                // ```
                {
                    let mut guard = state.lock().expect("the recording state lock is healthy");
                    guard.events.push(format!("commit-start:{token}"));
                }
                if first_of_two {
                    second_add_gate.notify_one();
                } else {
                    second_commit_gate.notify_one();
                }
                let running: Box<dyn RunningWorkerProcess> = Box::new(RecordedRunning {
                    state,
                    settled: Arc::new(AtomicBool::new(false)),
                    action: RunningAction::Commit {
                        token,
                        first_of_two,
                    },
                    second_add_gate,
                    second_commit_gate,
                });
                return Ok(running);
            }
            return Err(format!("unexpected recorded start subcommand {command}"));
        });
    }

    /// What:
    ///  Refuse the byte-read query the trace operations do not call.
    /// Why:
    ///  An unexpected read would otherwise silently return empty data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('the trace control called readBytes');
    /// ```
    fn read_bytes<'a>(
        &'a self,
        _spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async {
            return Err(String::from("the trace control called read_bytes"));
        });
    }

    /// What:
    ///  Answer the HEAD lookup used by explicit attempt launch.
    /// Why:
    ///  `start_attempt` reads `git rev-parse HEAD` before building each commit command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (args[0] === 'rev-parse') return 'f'.repeat(40) + '\n';
    /// ```
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        let arguments: Vec<String> = spec.args.clone();
        return Box::pin(async move {
            let is_head: bool = arguments.first().map(String::as_str) == Some("rev-parse")
                && arguments.get(1).map(String::as_str) == Some("HEAD");
            if !is_head {
                return Err(format!(
                    "unexpected recorded checked output command: {arguments:?}"
                ));
            }
            return Ok(String::from("0123456789abcdef0123456789abcdef01234567\n"));
        });
    }
}
