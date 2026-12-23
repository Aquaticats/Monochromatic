//! What:
//!  Typed observations matching the captured scenario service lifecycle fixture.
//! Why:
//!  Serializing typed records compares every field and nested event with the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // observation record shapes of service_lifecycle_cases.json
//! ```

/// Import the serialization derive.
/// What:
///     `Serialize` writes each record with its JSON field names in declaration order.
/// Why:
///     The test converts each typed observation to a JSON value for fixture comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(record)
/// ```
use serde::Serialize;

/// Import the dynamic JSON value type for normalized helper events.
/// What:
///     `Value` holds one normalized helper event object (siblings typed structs and raw text).
/// Why:
///     Event records have nested arrays and optional faults compared directly with the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(line)
/// ```
use serde_json::Value;

/// What:
///  One named error in the observation record.
/// Why:
///  The TypeScript fixture captures error names and messages for missing pid and startup failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: 'Error', message: '...' }
/// ```
#[derive(Serialize)]
pub struct ErrorRecord {
    /// The error class name,
    /// always `Error` for the captured TypeScript cases.
    pub name: String,
    /// The error message with paths and process IDs normalized.
    pub message: String,
}

/// What:
///  The outcome of calling `pid` before any service was started.
/// Why:
///  The captured initial observation records the TypeScript rejection message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name: 'Error', message: 'the scenario has no running commit service' } }
/// ```
#[derive(Serialize)]
pub struct InitialPidObservation {
    /// Whether the pid call succeeded.
    pub ok: bool,
    /// The error raised when no service exists.
    pub error: ErrorRecord,
}

/// What:
///  Observations before any service process starts.
/// Why:
///  The service reports its runtime directory,
///  true exit state,
///  empty log and pid error before bind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { runtime, runtimeMatches, hasExited, log, pid }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitialObservation {
    /// The normalized runtime directory.
    pub runtime: String,
    /// Whether the runtime equals the independently computed deterministic path.
    pub runtime_matches: bool,
    /// Whether the service reports no running process.
    pub has_exited: bool,
    /// The accumulated log before any launch.
    pub log: String,
    /// The rejected pid call.
    pub pid: InitialPidObservation,
}

/// What:
///  Observations immediately after binding to one worktree's Git directory.
/// Why:
///  The fixture pins the instance name,
///  socket path,
///  pid token,
///  log and helper launch events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { instance, socket, pid, hasExited, log, listening, events }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BindObservation {
    /// The instance name of the bound Git directory.
    pub instance: String,
    /// The normalized Unix socket path.
    pub socket: String,
    /// The first process placeholder token.
    pub pid: String,
    /// Whether the process has exited.
    pub has_exited: bool,
    /// The log after bind.
    pub log: String,
    /// Whether the socket accepted a connection.
    pub listening: bool,
    /// The normalized helper events recorded so far.
    pub events: Vec<Value>,
}

/// What:
///  Whether an operation left pid,
///  log and event count unchanged.
/// Why:
///  `ensureRunning` on a live service and `restartAfterExit` after disposal must start nothing new.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { samePid, sameLog, sameEvents }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnchangedObservation {
    /// Whether the process number stayed the same.
    pub same_pid: bool,
    /// Whether the accumulated log stayed the same.
    pub same_log: bool,
    /// Whether the helper event count stayed the same.
    pub same_events: bool,
}

/// What:
///  Observations of a stalled or resumed service.
/// Why:
///  The kernel stops a stalled process while the listener still accepts a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { stopped, hasExited, listening }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StallObservation {
    /// Whether the process state is the stopped state.
    pub stopped: bool,
    /// Whether the process has exited.
    pub has_exited: bool,
    /// Whether a connection still succeeds to the listener.
    pub listening: bool,
}

/// What:
///  Observations after the service is killed with `SIGKILL`.
/// Why:
///  The dead process leaves its socket file while connections are refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { hasExited, listening, socketFileExists, pid, log, events }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KilledObservation {
    /// Whether the process has exited.
    pub has_exited: bool,
    /// Whether a connection still succeeds.
    pub listening: bool,
    /// Whether the dead service's socket file remains.
    pub socket_file_exists: bool,
    /// The dead process placeholder token.
    pub pid: String,
    /// The accumulated log.
    pub log: String,
    /// The normalized helper events.
    pub events: Vec<Value>,
}

/// What:
///  Observations after one new service launch.
/// Why:
///  Restart variants and recovery record the new pid token,
///  listening state,
///  log and events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { pid, hasExited, listening, log, events }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchObservation {
    /// The newly launched process placeholder token.
    pub pid: String,
    /// Whether the process has exited.
    pub has_exited: bool,
    /// Whether the new process listens.
    pub listening: bool,
    /// The accumulated log.
    pub log: String,
    /// The normalized helper events.
    pub events: Vec<Value>,
}

/// What:
///  Observations after waiting for an external exit and restarting.
/// Why:
///  The new pid must differ from the externally killed one and the socket listens again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { pid, differsFromKilled, hasExited, listening, log, events }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestartAfterExitObservation {
    /// The new process placeholder token.
    pub pid: String,
    /// Whether the new process number differs from the killed one.
    pub differs_from_killed: bool,
    /// Whether the new process has exited.
    pub has_exited: bool,
    /// Whether the new process listens.
    pub listening: bool,
    /// The accumulated log.
    pub log: String,
    /// The normalized helper events.
    pub events: Vec<Value>,
}

/// What:
///  Observations after disposal stops the current service.
/// Why:
///  Disposal reports the process exited,
///  the socket refuses connections and the final log and events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { hasExited, listening, log, events }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisposedObservation {
    /// Whether the process has exited.
    pub has_exited: bool,
    /// Whether a connection still succeeds.
    pub listening: bool,
    /// The accumulated log.
    pub log: String,
    /// The normalized helper events including the stop event.
    pub events: Vec<Value>,
}

/// What:
///  The complete captured lifecycle observation sequence.
/// Why:
///  One serialized value compares every step's record against the TypeScript fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = { initial, bind, ensureRunningWhileRunning, ... };
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LifecycleObservation {
    /// Observations before bind.
    pub initial: InitialObservation,
    /// Observations after bind.
    pub bind: BindObservation,
    /// Whether ensureRunning changed anything while running.
    pub ensure_running_while_running: UnchangedObservation,
    /// Observations while frozen.
    pub stalled: StallObservation,
    /// Observations after resume.
    pub resumed: StallObservation,
    /// Observations after `kill`.
    pub killed: KilledObservation,
    /// Observations after a plain restart.
    pub restarted: LaunchObservation,
    /// Observations after restart with the `after-ref` fault.
    pub restarted_with_fault: LaunchObservation,
    /// Observations after restart without a fault again.
    pub restarted_without_fault: LaunchObservation,
    /// Observations after external exit and `restartAfterExit`.
    pub restart_after_exit: RestartAfterExitObservation,
    /// Observations after kill and `ensureRunning`.
    pub ensure_running_after_exit: LaunchObservation,
    /// Observations after disposal.
    pub disposed: DisposedObservation,
    /// Whether restartAfterExit after disposal changed anything.
    pub after_dispose_restart_after_exit: UnchangedObservation,
}

/// What:
///  The captured outcome of binding a helper that exits before listening.
/// Why:
///  The bind rejection includes the socket path and the accumulated startup log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name: 'Error', message: 'the commit service did not listen at ...' } }
/// ```
#[derive(Serialize)]
pub struct BindFailureObservation {
    /// Whether bind succeeded,
    /// false for the startup-failure case.
    pub ok: bool,
    /// The startup failure error record.
    pub error: ErrorRecord,
}

/// What:
///  Observations of the startup-failure case.
/// Why:
///  The fixture pins the startup rejection text,
///  exited state,
///  log and helper event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { runtime, bind, pid, hasExited, log, events }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupFailureObservation {
    /// The normalized runtime directory.
    pub runtime: String,
    /// The bind rejection.
    pub bind: BindFailureObservation,
    /// The failed process placeholder token.
    pub pid: String,
    /// Whether the failed process exited.
    pub has_exited: bool,
    /// The accumulated log with the refusal line.
    pub log: String,
    /// The normalized helper event list.
    pub events: Vec<Value>,
}

/// What:
///  Observations of a first process armed with an initial fault.
/// Why:
///  The initial fault must reach the bind launch and appear in its log and helper event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { runtime, pid, hasExited, listening, log, events, disposedHasExited }
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitialFaultObservation {
    /// The normalized runtime directory.
    pub runtime: String,
    /// The first process placeholder token.
    pub pid: String,
    /// Whether the process has exited while running.
    pub has_exited: bool,
    /// Whether the armed process listens.
    pub listening: bool,
    /// The log including the fault line.
    pub log: String,
    /// The normalized helper events with the armed fault.
    pub events: Vec<Value>,
    /// Whether disposal stopped the process.
    pub disposed_has_exited: bool,
}
