//! What:
//!  Recording process and service stand-ins for the shared-file workload controls.
//! Why:
//!  Tests need the real workload flow,
//!  filesystem writes,
//!  ledger records and marker waits without a wrapper service or host Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recording worker process and service stand-ins
//! ```

/// Import the owned path type used by worktree and marker locations.
/// What:
///     `PathBuf` owns a filesystem path and is the owned sibling of `Path`.
/// Why:
///     The stand-in keeps the worktree path and marker directories after setup returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Import the process outcome record.
/// What:
///     `ProcessOutcome` stores exit code,
///     streams and duration of a settled child.
/// Why:
///     Finished attempts compare their exits and stderr with the captured oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './process-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// Import the worker process trait,
/// command record and running-process trait.
/// What:
///     `ConcurrentWorkerProcess` starts and checks commands,
///     `ProcessSpec` is one exact command,
///     `RunningWorkerProcess` represents a started child and `WorkerFuture` boxes async answers.
/// Why:
///     The workload reaches every child action through these existing typed boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkerProcess } from './worker-fixture.ts';
/// ```
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// Import the shared-file path constant.
/// What:
///     `SHARED_PATH` names the file whose bytes the stand-in records at each launch.
/// Why:
///     Tests prove the first and second agents captured their own prepared bytes in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = 'shared.txt';
/// ```
use crate::scenario_file_hunks::SHARED_PATH;
/// Import the service restart trait and its boxed future type.
/// What:
///     `SharedEditsService` is the workload's scenario-service boundary.
/// Why:
///     The recording service records restart order and can refuse a restart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await service.restart();
/// ```
use crate::workload_shared_edits::{
    SharedEditsService,
    SharedEditsServiceFuture,
};

/// Import filesystem helpers for reading the worktree and writing markers.
/// What:
///     `fs::read` reads the current prepared bytes,
///     `fs::write` writes the wrapper marker the real barrier waits for,
///     and `fs::create_dir_all` creates marker directories.
/// Why:
///     The stand-in follows the same marker protocol without a Node program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, writeFile, mkdir } from 'node:fs/promises';
/// ```
use std::fs;

/// Import shared synchronized state and mutex types.
/// What:
///     `Arc` shares the event log with running stand-ins,
///     and `Mutex` guards recorded start bytes and release observations.
/// Why:
///     The trait object owns its running handle past the start call while both write the same log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const events: string[] = [];
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///  The prepared marker file name the wrapper writes at the first preparation occurrence.
/// Why:
///  The workload's real marker wait polls this exact file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'service-prepared-1.reached'
/// ```
const PREPARED_REACHED_FILE: &str = "service-prepared-1.reached";

/// What:
///  The release file name the workload writes to release the first occurrence.
/// Why:
///  The stand-in checks whether that release existed when its attempt settled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'service-prepared-1.release'
/// ```
const PREPARED_RELEASE_FILE: &str = "service-prepared-1.release";

/// What:
///  The environment variable prefix that names the pause phase and directory.
/// Why:
///  The prepared barrier passes `service-prepared:pause:<directory>` in this variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'CLI_GIT_TEST_ONLY_PHASE_SIGNAL'
/// ```
const PHASE_SIGNAL_VARIABLE: &str = "CLI_GIT_TEST_ONLY_PHASE_SIGNAL";

/// What:
///  The prefix before the marker directory in the phase signal value.
/// Why:
///  The stand-in extracts the directory the real barrier created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'service-prepared:pause:'
/// ```
const PHASE_SIGNAL_PREFIX: &str = "service-prepared:pause:";

/// What:
///  Ordered event log shared by the process and service stand-ins.
/// Why:
///  One log proves the real workload restarts the service after the first settlement and before the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const events: string[] = [];
/// ```
pub(crate) struct RecordingEventLog {
    /// Events in call order.
    events: Mutex<Vec<String>>,
}

/// Methods for appending and reading recorded events.
impl RecordingEventLog {
    /// What:
    ///  Create an empty shared event log.
    /// Why:
    ///  Each test owns one log shared by its process and service stand-ins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RecordingEventLog();
    /// ```
    pub(crate) fn new() -> Arc<Self> {
        // What: Wrap the empty event list in a mutex and shared pointer.
        // Why: Both stand-ins and the test hold the same log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { events: [] };
        // ```
        return Arc::new(Self {
            events: Mutex::new(Vec::new()),
        });
    }

    /// What:
    ///  Append one event word.
    /// Why:
    ///  Event order is the sequence assertion of the flow tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// events.push(event);
    /// ```
    pub(crate) fn push(
        &self,
        event: &str,
    ) {
        // What: Lock the event list even after a prior panic.
        // Why: A test failure still needs the partial sequence for its diagnostic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // events.push(event);
        // ```
        let mut guard = match self.events.lock() {
            Ok(value) => value,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.push(event.to_owned());
    }

    /// What:
    ///  Copy the recorded event words in order.
    /// Why:
    ///  Tests compare the full sequence after the workload returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...events];
    /// ```
    pub(crate) fn snapshot(&self) -> Vec<String> {
        // What: Read the locked list and clone it for the assertion.
        // Why: The test must not hold the lock while printing differences.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...events];
        // ```
        let guard = match self.events.lock() {
            Ok(value) => value,
            Err(poisoned) => poisoned.into_inner(),
        };
        return guard.clone();
    }
}

/// What:
///  Mutable observations of the recording process stand-in.
/// Why:
///  Tests inspect the worktree bytes at each start and whether release files existed at settlement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const observed = { starts: [], releases: [] };
/// ```
struct RecordingState {
    /// Worktree bytes seen at each wrapper start.
    starts: Vec<Vec<u8>>,
    /// Release-file existence seen at each settlement.
    releases: Vec<bool>,
    /// Index of the next configured outcome.
    next_outcome: usize,
}

/// What:
///  Process stand-in that records starts,
///  writes prepared markers and returns configured exits.
/// Why:
///  The real workload starts attempts and reads Git head and tip without a live repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = { start(spec) { ... }, checkedOutput(spec) { ... } };
/// ```
pub(crate) struct RecordingWorkloadProcess {
    /// Worktree directory whose shared file is sampled at start.
    worktree: PathBuf,
    /// Branch tip text returned for the cat-file blob read.
    tip: String,
    /// Configured outcomes consumed by starts in order.
    outcomes: Vec<ProcessOutcome>,
    /// Optional refusal returned by every wrapper start.
    fail_start: Option<String>,
    /// Optional refusal returned by the tip read.
    fail_tip: Option<String>,
    /// Shared event log.
    log: Arc<RecordingEventLog>,
    /// Mutable start and release observations shared with running stand-ins.
    state: Arc<Mutex<RecordingState>>,
}

/// Methods for constructing and inspecting the recording process.
impl RecordingWorkloadProcess {
    /// What:
    ///  Build a process stand-in around one worktree,
    ///  tip text and configured outcome list.
    /// Why:
    ///  Each flow test controls exits,
    ///  tip bytes and refusals explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RecordingWorkloadProcess(worktree, tip, outcomes, log);
    /// ```
    pub(crate) fn new(
        worktree: PathBuf,
        tip: String,
        outcomes: Vec<ProcessOutcome>,
        log: Arc<RecordingEventLog>,
    ) -> Self {
        // What: Build the stand-in with empty observations and no refusals.
        // Why: Tests add only the refusal or outcome case they exercise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { worktree, tip, outcomes, log, starts: [] };
        // ```
        return Self {
            worktree,
            tip,
            outcomes,
            fail_start: None,
            fail_tip: None,
            log,
            state: Arc::new(Mutex::new(RecordingState {
                starts: Vec::new(),
                releases: Vec::new(),
                next_outcome: 0,
            })),
        };
    }

    /// What:
    ///  Configure a wrapper-start refusal.
    /// Why:
    ///  The workload must propagate a failed launch instead of producing expectations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.failStart = 'launch refused';
    /// ```
    pub(crate) fn refusing_start(
        mut self,
        message: &str,
    ) -> Self {
        // What: Store the launch error message.
        // Why: The workload's `?` must return this exact text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.failStart = message;
        // ```
        self.fail_start = Some(message.to_owned());
        return self;
    }

    /// What:
    ///  Configure a tip-read refusal.
    /// Why:
    ///  A failed real-Git query after both landings must propagate out of the workload.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.failTip = 'tip refused';
    /// ```
    pub(crate) fn refusing_tip(
        mut self,
        message: &str,
    ) -> Self {
        // What: Store the checked-output error message.
        // Why: The workload reads the tip after both attempts and must not hide the error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.failTip = message;
        // ```
        self.fail_tip = Some(message.to_owned());
        return self;
    }

    /// What:
    ///  Copy the worktree bytes sampled at each wrapper start.
    /// Why:
    ///  The test proves the first start saw the first edit and the second saw the second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...observed.starts];
    /// ```
    pub(crate) fn started_bytes(&self) -> Vec<Vec<u8>> {
        // What: Lock the observations and clone the start list.
        // Why: Assertions run after the workload settles.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...observed.starts];
        // ```
        let guard = match self.state.lock() {
            Ok(value) => value,
            Err(poisoned) => poisoned.into_inner(),
        };
        return guard.starts.clone();
    }

    /// What:
    ///  Copy whether each settlement saw its release file.
    /// Why:
    ///  The workload releases both attempts before awaiting their finished records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...observed.releases];
    /// ```
    pub(crate) fn release_seen(&self) -> Vec<bool> {
        // What: Lock the observations and clone the release flags.
        // Why: The test compares them with the expected number of finished attempts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...observed.releases];
        // ```
        let guard = match self.state.lock() {
            Ok(value) => value,
            Err(poisoned) => poisoned.into_inner(),
        };
        return guard.releases.clone();
    }
}

/// What:
///  A running stand-in that checks its release file when it settles.
/// Why:
///  The barrier's release write must happen before settlement,
///  as the TypeScript flow awaits release then finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { isSettled: () => false, outcome: Promise.resolve(configured), killGroup() {} }
/// ```
struct RecordingRunning {
    /// Shared event log.
    log: Arc<RecordingEventLog>,
    /// Shared observations.
    state: Arc<Mutex<RecordingState>>,
    /// Marker directory whose release file is checked at settlement.
    release_directory: Option<PathBuf>,
    /// Configured settled outcome.
    outcome: ProcessOutcome,
    /// Outcome index used in event names.
    index: usize,
}

/// Implementation of the running-process boundary for the recording stand-in.
impl RunningWorkerProcess for RecordingRunning {
    /// What:
    ///  Report that this configured stand-in has not settled before finish is awaited.
    /// Why:
    ///  Marker waits see the marker file,
    ///  so settlement only matters at the async finish call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isSettled: () => false
    /// ```
    fn is_settled(&self) -> bool {
        // What: Return false until settle is awaited.
        // Why: The prepared marker already exists, so the wait returns Marker without polling settlement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }

    /// What:
    ///  Check the release file and return the configured outcome.
    /// Why:
    ///  The flow must release an agent before it awaits that agent's finished record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(`settle-${index}`); return configuredOutcome;
    /// ```
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        // What: Clone the shared handles and configured values for the boxed async body.
        // Why: The future may outlive this borrow of the running stand-in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Promise.resolve(configuredOutcome);
        // ```
        let log: Arc<RecordingEventLog> = Arc::clone(&self.log);
        let state: Arc<Mutex<RecordingState>> = Arc::clone(&self.state);
        let release_directory: Option<PathBuf> = self.release_directory.clone();
        let outcome: ProcessOutcome = self.outcome.clone();
        let index: usize = self.index;
        // What: Build the boxed async settlement body.
        // Why: The trait returns a pinned future that records events and the release probe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return async () => { ... };
        // ```
        return Box::pin(async move {
            // What: Record that this attempt is settling.
            // Why: Event order verifies the first finishes before the service restart and second finish.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // log.push(`settle-${index}`);
            // ```
            log.push(format!("settle-{index}").as_str());
            // What: Probe whether the release file existed in the agent's marker directory.
            // Why: The flow must release the held commit before finishing it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const released = releaseDir ? exists(join(releaseDir, '...release')) : false;
            // ```
            let released: bool = match release_directory.as_ref() {
                Some(directory) => directory.join(PREPARED_RELEASE_FILE).exists(),
                None => false,
            };
            // What: Record the release observation under the shared lock.
            // Why: Tests read this list after the flow settles.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // observed.releases.push(released);
            // ```
            {
                let mut guard = match state.lock() {
                    Ok(value) => value,
                    Err(poisoned) => poisoned.into_inner(),
                };
                guard.releases.push(released);
            }
            // What: Return the configured process outcome.
            // Why: Finished attempts compare their exits and stderr with the fixture.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return outcome;
            // ```
            return Ok(outcome);
        });
    }

    /// What:
    ///  Accept a kill request without changing the configured outcome.
    /// Why:
    ///  These successful-flow controls never kill an attempt.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// killGroup() {}
    /// ```
    fn kill(&self) -> WorkerFuture<'_, ()> {
        // What: Return an immediately successful boxed future.
        // Why: The trait requires the operation even though this stand-in is never killed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Promise.resolve();
        // ```
        return Box::pin(async {
            return Ok(());
        });
    }
}

/// What:
///  Implementation of the workload process boundary for the recording stand-in.
/// Why:
///  The real workload uses only start,
///  checked head query and checked tip read.
impl ConcurrentWorkerProcess for RecordingWorkloadProcess {
    /// What:
    ///  Start one wrapper commit and write its prepared marker file.
    /// Why:
    ///  The real prepared barrier waits for this marker after launch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start(spec) { writeMarker(spec.env); return running; }
    /// ```
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        // What: Keep a borrowed spec alive for the async body via the returned future lifetime.
        // Why: The trait ties the start future to the same borrow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Promise.resolve(running);
        // ```
        return Box::pin(async move {
            // What: Check the configured start refusal before recording anything.
            // Why: A refused launch must not write a marker or consume an outcome.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.failStart) throw new Error(this.failStart);
            // ```
            if let Some(message) = self.fail_start.as_deref() {
                self.log.push("start-refused");
                return Err(message.to_owned());
            }
            // What: Extract the marker directory from the phase signal environment.
            // Why: The real prepared barrier creates this directory and waits for the marker file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const signal = spec.env.CLI_GIT_TEST_ONLY_PHASE_SIGNAL;
            // const directory = signal.slice('service-prepared:pause:'.length);
            // ```
            let marker_directory: Option<PathBuf> = spec
                .env
                .get(PHASE_SIGNAL_VARIABLE)
                .and_then(|value| return value.strip_prefix(PHASE_SIGNAL_PREFIX))
                .map(PathBuf::from);
            // What: Write the first-occurrence reached marker into that directory.
            // Why: This releases the real marker wait in the workload.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await mkdir(directory, { recursive: true });
            // await writeFile(join(directory, 'service-prepared-1.reached'), '');
            // ```
            if let Some(directory) = marker_directory.as_ref() {
                if let Err(error) = fs::create_dir_all(directory) {
                    return Err(error.to_string());
                }
                if let Err(error) = fs::write(directory.join(PREPARED_REACHED_FILE), "") {
                    return Err(error.to_string());
                }
            }
            // What: Read the shared file's current worktree bytes before returning the handle.
            // Why: This proves which prepared content the attempt sees at launch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const captured = await readFile(join(worktree, SHARED_PATH));
            // ```
            let bytes: Vec<u8> = match fs::read(self.worktree.join(SHARED_PATH)) {
                Ok(value) => value,
                Err(error) => return Err(error.to_string()),
            };
            // What: Lock the observation state to record the start bytes and choose an outcome.
            // Why: Multiple starts are sequential here but the lock keeps the stand-in safe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const index = observed.starts.length;
            // observed.starts.push(bytes);
            // ```
            let (index, outcome): (usize, ProcessOutcome) = {
                let mut guard = match self.state.lock() {
                    Ok(value) => value,
                    Err(poisoned) => poisoned.into_inner(),
                };
                let chosen_index: usize = guard.starts.len();
                guard.starts.push(bytes);
                let chosen_outcome: ProcessOutcome = match self.outcomes.get(guard.next_outcome) {
                    Some(found) => found.clone(),
                    None => ProcessOutcome {
                        exit_code: 0.0,
                        signal: None,
                        stdout: String::new(),
                        stderr: String::new(),
                        duration_ms: 1.0,
                    },
                };
                guard.next_outcome += 1;
                (chosen_index, chosen_outcome)
            };
            // What: Record the start event under its zero-based attempt index.
            // Why: The event sequence identifies first and second launches.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // log.push(`start-${index}`);
            // ```
            self.log.push(format!("start-{index}").as_str());
            // What: Return a running stand-in owning shared copies of the log and observations.
            // Why: The workload awaits settlement later, after this start call returns.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { outcome, isSettled: () => false, killGroup() {} };
            // ```
            let shared_state: Arc<Mutex<RecordingState>> = Arc::clone(&self.state);
            let running: Box<dyn RunningWorkerProcess> = Box::new(RecordingRunning {
                log: Arc::clone(&self.log),
                state: shared_state,
                release_directory: marker_directory,
                outcome,
                index,
            });
            return Ok(running);
        });
    }

    /// What:
    ///  Refuse an unexpected binary read from the recording stand-in.
    /// Why:
    ///  These workloads only use start and checked standard output;
    ///  any binary read is a call defect.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unexpected readBytes');
    /// ```
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        // What: Keep the borrow for the boxed refusal future.
        // Why: The trait signature ties the future to the spec and self borrow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Promise.reject(new Error('unexpected'));
        // ```
        return Box::pin(async move {
            return Err(format!("unexpected read_bytes arguments: {:?}", spec.args));
        });
    }

    /// What:
    ///  Answer the head and tip checked-output reads.
    /// Why:
    ///  The launch helper reads `HEAD` and the workload reads the branch tip through this method.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// checkedOutput(spec) { if (rev-parse HEAD) return 'seed-commit\n'; if (cat-file blob) return tip; throw ...; }
    /// ```
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        // What: Keep the borrow for the boxed answer future.
        // Why: The trait signature ties the future to the input spec and self borrow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Promise.resolve(output);
        // ```
        return Box::pin(async move {
            // What: Match the two exact argument vectors the workloads issue.
            // Why: Any other checked read is a defect in the call and is refused clearly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (spec.args[0] === 'rev-parse') ...
            // ```
            let args: Vec<&str> = spec.args.iter().map(String::as_str).collect();
            if args.as_slice() == ["rev-parse", "HEAD"] {
                self.log.push("head");
                return Ok(String::from("seed-commit\n"));
            }
            if args.as_slice() == ["cat-file", "blob", "HEAD:shared.txt"] {
                if let Some(message) = self.fail_tip.as_deref() {
                    self.log.push("tip-refused");
                    return Err(message.to_owned());
                }
                self.log.push("tip");
                return Ok(self.tip.clone());
            }
            return Err(format!("unexpected checked output arguments: {args:?}"));
        });
    }
}

/// What:
///  Recording stand-in for the scenario service restart.
/// Why:
///  The flow control proves one restart happens between the two settlements,
///  and that a service restart failure is propagated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = { async restart() { events.push('restart'); } };
/// ```
pub(crate) struct RecordingEditsService {
    /// Shared event log.
    log: Arc<RecordingEventLog>,
    /// Optional restart refusal message.
    failure: Option<String>,
    /// Optional second-agent marker directory probed when restart runs.
    second_release_directory: Option<PathBuf>,
    /// Whether the second release existed when restart ran.
    second_release_seen: Mutex<Option<bool>>,
}

/// Methods for building the recording service stand-in.
impl RecordingEditsService {
    /// What:
    ///  Create a recording service that either succeeds or returns one failure message.
    /// Why:
    ///  Tests choose the success flow or the propagated-restart-failure flow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RecordingEditsService(log, undefined);
    /// ```
    pub(crate) fn new(
        log: Arc<RecordingEventLog>,
        failure: Option<&str>,
    ) -> Self {
        // What: Store the shared log and optional failure text.
        // Why: The restart future reads both by value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { log, failure };
        // ```
        return Self {
            log,
            failure: failure.map(str::to_owned),
            second_release_directory: None,
            second_release_seen: Mutex::new(None),
        };
    }

    /// What:
    ///  Probe one second-agent marker directory when restart runs.
    /// Why:
    ///  The flow must restart the service before releasing the second agent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.probe = join(markerDir, 'second-prepared');
    /// ```
    pub(crate) fn probing_second_release(
        mut self,
        directory: PathBuf,
    ) -> Self {
        // What: Store the marker directory to probe during restart.
        // Why: The test compares the probe record with absence of the release file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.secondReleaseDir = directory;
        // ```
        self.second_release_directory = Some(directory);
        return self;
    }

    /// What:
    ///  Return whether the probed second release existed at restart.
    /// Why:
    ///  Absence proves the restart happened before the second release write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.secondReleaseSeenAtRestart
    /// ```
    pub(crate) fn second_release_seen(&self) -> Option<bool> {
        // What: Read the stored probe result under the lock.
        // Why: The test inspects it after the workload returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.secondReleaseSeen;
        // ```
        let guard = match self.second_release_seen.lock() {
            Ok(value) => value,
            Err(poisoned) => poisoned.into_inner(),
        };
        return *guard;
    }
}

/// Implementation of the workload service boundary for the recording stand-in.
impl SharedEditsService for RecordingEditsService {
    /// What:
    ///  Record `restart` and return the configured refusal or success.
    /// Why:
    ///  Event order shows whether the service restarted between the two settlements.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// events.push('restart');
    /// ```
    fn restart(&self) -> SharedEditsServiceFuture<'_> {
        // What: Clone the log and failure before the boxed async body.
        // Why: The future captures owned values while borrowing self for its lifetime.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (async () => { ... })();
        // ```
        let log: Arc<RecordingEventLog> = Arc::clone(&self.log);
        let failure: Option<String> = self.failure.clone();
        let probe_directory: Option<PathBuf> = self.second_release_directory.clone();
        let release_probe: Option<bool> = probe_directory
            .as_ref()
            .map(|directory| return directory.join(PREPARED_RELEASE_FILE).exists());
        {
            let mut guard = match self.second_release_seen.lock() {
                Ok(value) => value,
                Err(poisoned) => poisoned.into_inner(),
            };
            *guard = release_probe;
        }
        return Box::pin(async move {
            // What: Record the restart in the shared event log.
            // Why: The sequence assertion finds it after settle-0 and before settle-1.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // events.push('restart');
            // ```
            log.push("restart");
            // What: Return a configured restart refusal when present.
            // Why: A failed restart must prevent the second release and surface as a workload error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (failure) throw new Error(failure);
            // ```
            if let Some(message) = failure {
                return Err(message);
            }
            // What: Report success after recording the restart.
            // Why: The flow may continue to release the second agent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return Ok(());
        });
    }
}
