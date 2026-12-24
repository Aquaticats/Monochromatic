//! What:
//!  The true lifecycle of one scenario's resident commit service fixture.
//! Why:
//!  Each scenario owns one service process with a deterministic runtime directory,
//!  can freeze,
//!  resume,
//!  kill,
//!  restart or recover it,
//!  and reads everything every launched process wrote to standard error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { startScenarioService } from './service-fixture.ts';
//! ```

/// Import the service configuration,
/// timing and constants.
/// What:
///     `ScenarioServiceConfig` carries the supplied root,
/// wrapper binary,
/// Git path and complete environment.
/// Why:
///     The constructor computes deterministic paths and every later launch reuses those inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startScenarioService({ root, fault })
/// ```
use crate::concurrent_service_model::{
    ScenarioServiceConfig,
    ScenarioServiceTiming,
};

/// Import the connection probe used by launch.
/// What:
///     `listening` connects to a Unix socket path and reports absence,
/// acceptance or another error.
/// Why:
///     Bind and restart complete only once the launched service accepts a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!await listening(socket)) { ... }
/// ```
use crate::concurrent_service_connection::listening;

/// Import the launch helpers of the service module.
/// What:
///     `StartedService`,
/// `spawn_service`,
/// `service_socket_directory`,
/// `instance_of` and `scenario_runtime_directory` build the process and paths.
/// Why:
///     The lifecycle owns state and signals while launch owns argument and process construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnService, instanceOf } from './service-launch-fixture.ts';
/// import { scenarioRuntimeDirectory } from './service-fixture.ts';
/// ```
use crate::concurrent_service_launch::{
    StartedService,
    spawn_service,
};
/// What:
///  `instance_of` hashes a Git directory into the instance name the wrapper also computes,
///  `scenario_runtime_directory` names the short runtime folder under the scenario root,
///  `scenario_journal_directory` names its journal folder,
///  and `scenario_socket_directory` names the folder its socket sits in.
///  Its sibling `spawn_service` above starts the process that uses those paths.
/// Why:
///  `ScenarioService` below builds each scenario's runtime folder,
///  journal folder and socket directory from the scenario root with these helpers,
///  and derives the instance name from the repository's Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { instanceOf, scenarioJournalDirectory, scenarioRuntimeDirectory, scenarioSocketDirectory } from './concurrent-service-paths.ts';
/// ```
use crate::concurrent_service_paths::{
    instance_of,
    scenario_journal_directory,
    scenario_runtime_directory,
    scenario_socket_directory,
};
/// What:
///  `ProcessExit` is the exit notice of one launched service process:
///  a flag whether it ended and the broadcast that wakes waiters,
///  `ProcessLog` is one launched process's marker number and standard-error capture,
///  `RunningService` is one launch with its pid,
///  its pidfd pin and its exit notice,
///  `ServiceState` is the locked lifecycle state of one service:
///  instance,
///  socket,
///  current process,
///  log parts and the disposal flag,
///  and `send_signal_to` signals a running launch through its pidfd pin.
///  Its sibling `instance_of` above is the instance name a started service answers to.
/// Why:
///  `ScenarioService` below holds a `ServiceState` behind a lock,
///  and its bind,
///  dispose and drop paths read the `RunningService` and signal it through these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessExit, ProcessLog, RunningService, ServiceState } from './concurrent-service-state.ts';
/// ```
use crate::concurrent_service_state::{
    ProcessExit,
    ProcessLog,
    RunningService,
    ServiceState,
    send_signal_to,
};

/// Import the wrapper's socket path function.
/// What:
///     `socket_path` joins a runtime directory,
/// the socket folder constant and `<instance>.sock`.
/// Why:
///     The wrapper and fixture name every worktree's socket the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(socketDirectory, `${instance}.sock`)
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;

/// Import the shared output capture type and snapshot limit.
/// What:
///     `Capture` holds standard error in anonymous files and `STEP_OUTPUT_LIMIT` bounds one snapshot.
/// Why:
///     The service log is assembled from the preserved captures of every launched process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// current.log += `--- service process ${pid} ---\n` + stderrText;
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::STEP_OUTPUT_LIMIT;

/// Import the pidfd pin and signal answers of the shared supervisor.
/// What:
///     `Pinned` holds a pidfd or says why none was made,
/// and `Delivered` says whether a signal was sent.
/// Why:
///     Every stall,
/// resume,
/// term and kill reaches only the process started for this service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(pid, 'SIGSTOP');
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::Delivered;

/// Import the signal numbers used by the lifecycle.
/// What:
///     `Signal` names `SIGSTOP`,
/// `SIGCONT`,
/// `SIGTERM` and `SIGKILL` with their OS numbers.
/// Why:
///     The pidfd signal call takes the raw number of the named signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.kill('SIGTERM');
/// ```
use rustix::process::Signal;

/// Import owned maps,
/// paths and shared references.
/// What:
///     `BTreeMap` holds the complete environment,
/// `PathBuf` owns paths,
/// and `Arc` shares process records.
/// Why:
///     The service keeps its inputs beyond the constructor and shares each exit state with its background wait task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const current = { child, log: '', ended, disposed: false };
/// ```
use std::collections::BTreeMap;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the service's runtime folder,
///  journal folder and socket path are owned `PathBuf` values built from the borrowed scenario root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, type Path } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Arc` is a reference-counted shared owner whose value is freed when the last handle is dropped.
///  Its sibling `Rc` shares ownership on one thread only,
///  and a plain value cannot be owned by two holders at once.
/// Why:
///  the current service instance is shared between the locked state and each reader,
///  so the background wait task and the reader methods name one `RunningService`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS objects are shared by reference already.
/// ```
use std::sync::Arc;

/// Import the interior mutability and atomic flag for shared lifecycle state.
/// What:
///     `Mutex` guards the current process and log parts,
/// and `AtomicBool` records whether a process ended.
/// Why:
///     Read methods take `&self` while bind,
/// restart and background waits update shared state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let disposed = false;
/// ```
use std::sync::{
    Mutex,
    MutexGuard,
};

/// Import the monotonic clock and duration type.
/// What:
///     `Instant` marks the deadline and `Duration` bounds waits (siblings `SystemTime` is a wall clock).
/// Why:
///     Startup and stop deadlines use monotonic elapsed time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now() + START_DEADLINE_MILLISECONDS
/// ```
use std::time::Instant;

/// What:
///  One scenario's commit service and every process it launched.
/// Why:
///  A scenario can freeze,
///  resume,
///  kill,
///  restart and recover its own service without touching another scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioService = { runtime: string; bind; pid; hasExited; log; stall; resume; kill; restart; restartAfterExit; ensureRunning };
/// ```
pub struct ScenarioService {
    /// Runtime directory the wrappers find the service in (`XDG_RUNTIME_DIR`).
    pub runtime: PathBuf,
    /// Scenario root whose journal directory is reused across restarts.
    root: PathBuf,
    /// Journal directory passed to every launch.
    journal: PathBuf,
    /// Directory the socket file is created in.
    socket_directory: PathBuf,
    /// Wrapper binary launched in service mode.
    wrapper_binary: PathBuf,
    /// Git path passed to the service as `--git`.
    git_path: PathBuf,
    /// Complete environment supplied by the caller.
    environment: BTreeMap<String, String>,
    /// Initial fault point armed on the bind launch,
    /// when present.
    fault: Option<String>,
    /// Deadlines and poll interval of the lifecycle.
    pub(crate) timing: ScenarioServiceTiming,
    /// Mutable current-process and log state.
    state: Mutex<ServiceState>,
}

/// Methods that create and drive one scenario service.
impl ScenarioService {
    /// What:
    ///  Build the service record and its deterministic paths without starting a process.
    /// Why:
    ///  The TypeScript fixture resolves its runtime directory at once and starts nothing until `bind`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const runtime = scenarioRuntimeDirectory(root);
    /// const service = { runtime, bind, pid, hasExited, log, stall, resume, kill, restart, restartAfterExit, ensureRunning };
    /// ```
    pub fn start(config: ScenarioServiceConfig) -> Self {
        let runtime: PathBuf = scenario_runtime_directory(&config.root);
        let journal: PathBuf = scenario_journal_directory(&config.root);
        let socket_directory: PathBuf = scenario_socket_directory(&runtime);
        return Self {
            runtime,
            root: config.root,
            journal,
            socket_directory,
            wrapper_binary: config.wrapper_binary,
            git_path: config.git_path,
            environment: config.environment,
            fault: config.fault,
            timing: config.timing,
            state: Mutex::new(ServiceState {
                instance: String::new(),
                socket: None,
                current: None,
                log_parts: Vec::new(),
                disposed: false,
            }),
        };
    }

    /// What:
    ///  Lock the lifecycle state even if an earlier panic poisoned the mutex.
    /// Why:
    ///  Lifecycle controls should still report their own state instead of failing on a lock poison.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// current.served;
    /// ```
    pub(crate) fn lock_state(&self) -> MutexGuard<'_, ServiceState> {
        // What: `Mutex::lock()` returns `Ok(guard)` or `Err(PoisonError)`, and `into_inner` recovers the guard.
        // Why:  The state is plain data whose last write remains usable after a panic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return state;
        // ```
        return match self.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
    }

    /// What:
    ///  A copy of the current running record,
    ///  when one was launched.
    /// Why:
    ///  Methods hold the state lock only long enough to clone the shared process record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return current.child;
    /// ```
    pub(crate) fn current_service(&self) -> Option<Arc<RunningService>> {
        let state: MutexGuard<'_, ServiceState> = self.lock_state();
        return state.current.clone();
    }

    /// What:
    ///  Start the service of the worktree whose own Git directory is given and wait until it listens.
    /// Why:
    ///  The scenario's wrappers connect to the one instance this worktree serves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await service.bind({ gitDir });
    /// ```
    ///
    /// # Errors
    ///  Returns the launch error when the socket directory cannot be made,
    ///  the process cannot start,
    ///  the connection probe fails,
    ///  the process exits before listening,
    ///  or the start deadline passes.
    pub async fn bind(
        &self,
        git_dir: &Path,
    ) -> Result<(), String> {
        let instance: String = instance_of(git_dir);
        let socket: PathBuf = socket_path(&self.runtime, instance.as_str());
        {
            let mut state: MutexGuard<'_, ServiceState> = self.lock_state();
            state.instance = instance;
            state.socket = Some(socket);
        }
        let initial_fault: Option<String> = self.fault.clone();
        return self.launch(initial_fault.as_deref()).await;
    }

    /// What:
    ///  Launch one process,
    ///  record its log part and wait until its socket accepts a connection.
    /// Why:
    ///  Bind,
    ///  restart and recovery all need the same spawn,
    ///  marker,
    ///  listener poll and startup failure handling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const started = spawnService({ socket, journal, instance, fault });
    /// current.log += `--- service process ${started.pid} ---\n`;
    /// while (!await listening(socket)) { if (deadline || hasExited) throw ...; }
    /// ```
    ///
    /// # Errors
    ///  Returns the startup failure with the socket path and accumulated log,
    ///  or frames a probe error.
    async fn launch(
        &self,
        armed_fault: Option<&str>,
    ) -> Result<(), String> {
        if let Err(error) = std::fs::create_dir_all(&self.socket_directory) {
            return Err(format!(
                "cannot make the socket directory {}: {error}",
                self.socket_directory.display()
            ));
        }
        let (instance, socket): (String, PathBuf) = {
            let state: MutexGuard<'_, ServiceState> = self.lock_state();
            let chosen: PathBuf = state.socket.clone().unwrap_or_default();
            (state.instance.clone(), chosen)
        };
        let started: StartedService = spawn_service(
            &ScenarioServiceConfig {
                root: self.root.clone(),
                wrapper_binary: self.wrapper_binary.clone(),
                git_path: self.git_path.clone(),
                environment: self.environment.clone(),
                fault: self.fault.clone(),
                timing: self.timing,
            },
            socket.as_path(),
            self.journal.as_path(),
            instance.as_str(),
            armed_fault,
        )
        .await?;
        let log: Arc<ProcessLog> = Arc::new(ProcessLog {
            pid: started.pid,
            capture: started.capture,
        });
        let exit: Arc<ProcessExit> = Arc::new(ProcessExit::new());
        let running: Arc<RunningService> = Arc::new(RunningService {
            pid: started.pid,
            pin: started.pin,
            exit: Arc::clone(&exit),
        });
        {
            let mut state: MutexGuard<'_, ServiceState> = self.lock_state();
            state.log_parts.push(Arc::clone(&log));
            state.current = Some(Arc::clone(&running));
        }
        let mut child = started.child;
        let wait_exit: Arc<ProcessExit> = Arc::clone(&exit);
        // What: `tokio::spawn` starts the background future that awaits and reaps the child through its pidfd.
        // Why:  The caller keeps reading state and waiting for listening without blocking a thread on the child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // current.ended = once(started, 'exit');
        // ```
        tokio::spawn(async move {
            let _waited: std::io::Result<std::process::ExitStatus> = child.wait().await;
            wait_exit.finish();
        });
        let deadline: Instant = Instant::now() + self.timing.start_deadline;
        loop {
            match listening(socket.as_path()).await {
                Ok(true) => return Ok(()),
                Ok(false) => {}
                Err(message) => return Err(message),
            }
            if Instant::now() >= deadline || self.has_exited() {
                let log_text: String = self.log();
                return Err(format!(
                    "the commit service did not listen at {}: {log_text}",
                    socket.display()
                ));
            }
            // What: `tokio::time::sleep(duration).await` pauses this task for the configured poll interval.
            // Why:  The TypeScript fixture polls the socket at a fixed pause instead of spinning.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await sleep(POLL_MILLISECONDS);
            // ```
            tokio::time::sleep(self.timing.poll_interval).await;
        }
    }

    /// What:
    ///  Process ID of the current service process.
    /// Why:
    ///  Scenarios send external signals to this service and record it in expectations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.pid()
    /// ```
    ///
    /// # Errors
    ///  Returns an error when no service process was started.
    pub fn pid(&self) -> Result<u32, String> {
        return match self.current_service() {
            Some(running) => Ok(running.pid),
            None => Err("the scenario has no running commit service".to_owned()),
        };
    }

    /// What:
    ///  Whether the current service process has ended or none was started.
    /// Why:
    ///  Scenarios branch on a fault-killed service and decide when recovery must launch one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.hasExited()
    /// ```
    pub fn has_exited(&self) -> bool {
        return match self.current_service() {
            Some(running) => running.exit.is_ended(),
            None => true,
        };
    }

    /// What:
    ///  Everything every launched service process wrote to its standard error,
    ///  oldest first.
    /// Why:
    ///  Fault expectations read `test fault at <point>` and startup failures carry the log in their error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.log()
    /// ```
    pub fn log(&self) -> String {
        let parts: Vec<Arc<ProcessLog>> = {
            let state: MutexGuard<'_, ServiceState> = self.lock_state();
            state.log_parts.clone()
        };
        let mut text: String = String::new();
        for part in parts {
            text.push_str(&format!("--- service process {} ---\n", part.pid));
            let captured = part.capture.snapshot(STEP_OUTPUT_LIMIT);
            // What: `String::from_utf8_lossy` decodes the captured bytes and `push_str` appends the borrowed text.
            // Why:  Standard error may hold any bytes and the TypeScript log is a UTF-8 string with replacement characters.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // text += decodedStderr;
            // ```
            text.push_str(&String::from_utf8_lossy(captured.stderr.as_slice()));
        }
        return text;
    }

    /// What:
    ///  Stop the current service and start a fresh one,
    ///  optionally armed with a fault.
    /// Why:
    ///  A restart leaves the dead socket file in place and the new process takes it over.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await service.restart(fault)
    /// ```
    ///
    /// # Errors
    ///  Returns the stop or launch error.
    pub async fn restart(
        &self,
        fault: Option<&str>,
    ) -> Result<(), String> {
        self.stop().await?;
        return self.launch(fault).await;
    }

    /// What:
    ///  Wait until the current service ends,
    ///  then restart it after a short outage unless disposed.
    /// Why:
    ///  Fault scenarios arm a service that ends itself and let the manager's restart follow its exit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await service.restartAfterExit()
    /// ```
    ///
    /// # Errors
    ///  Returns the launch error when the service restarts.
    pub async fn restart_after_exit(&self) -> Result<(), String> {
        let current: Option<Arc<RunningService>> = self.current_service();
        if let Some(running) = current {
            running.exit.wait_until_ended().await;
        }
        let disposed: bool = {
            let state: MutexGuard<'_, ServiceState> = self.lock_state();
            state.disposed
        };
        if !disposed {
            return self.launch(None).await;
        }
        return Ok(());
    }

    /// What:
    ///  Restart the service when it has ended,
    ///  so later observation finds one for after-commit work.
    /// Why:
    ///  A scenario that killed the service leaves it to observation,
    ///  which needs a running instance.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await service.ensureRunning()
    /// ```
    ///
    /// # Errors
    ///  Returns the launch error when a stopped service is started again.
    pub async fn ensure_running(&self) -> Result<(), String> {
        if self.has_exited() {
            return self.launch(None).await;
        }
        return Ok(());
    }

    /// What:
    ///  Mark the scenario disposed and stop the current service.
    /// Why:
    ///  The TypeScript async disposable ends the service and prevents `restartAfterExit` from launching another.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await service[Symbol.asyncDispose]()
    /// ```
    ///
    /// # Errors
    ///  Returns the stop error.
    pub async fn dispose(&self) -> Result<(), String> {
        {
            let mut state: MutexGuard<'_, ServiceState> = self.lock_state();
            state.disposed = true;
        }
        return self.stop().await;
    }
}

/// What:
///  Stop a service that a caller dropped without disposing and still holds an ended notice.
/// Why:
///  A failed control must not leave its disposable helper process running behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await service[Symbol.asyncDispose]();
/// ```
impl Drop for ScenarioService {
    /// What:
    ///  `drop` takes the current running instance out of the locked state and,
    ///  when it has not ended yet,
    ///  sends it `SIGKILL` through its pidfd.
    /// Why:
    ///  a caller that dropped a service without disposing it must not leave the
    ///  disposable helper process running behind it.
    fn drop(&mut self) {
        let current: Option<Arc<RunningService>> = {
            let state: MutexGuard<'_, ServiceState> = self.lock_state();
            state.current.clone()
        };
        if let Some(running) = current
            && !running.exit.is_ended()
        {
            let _delivered: Delivered = send_signal_to(&running, Signal::KILL.as_raw());
        }
    }
}

/// What:
///  Build a scenario service from one configuration record.
/// Why:
///  Callers coming from the TypeScript `startScenarioService` helper can name the same free function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startScenarioService({ root, fault });
/// ```
pub fn start_scenario_service(config: ScenarioServiceConfig) -> ScenarioService {
    return ScenarioService::start(config);
}
