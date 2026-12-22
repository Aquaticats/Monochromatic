//! What:
//!     The service runtime loop that owns the COM apartment,
//!     state file and Windows rules.
//! Why:
//!     One thread owns every change and reconciliation,
//!     while pipe workers,
//!     the folder watcher and the refusal reader only send events to it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runRuntime(eventSender: Sender, eventReceiver: Receiver, ready: Sender | null): void
//! ```

/// What:
///     `std::sync::mpsc::{ Receiver, Sender }` are the one event queue ends.
/// Why:
///     Pipe workers,
///     watcher notices and refusal batches all wake one runtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Channel receiver and sender for runtime events.
/// ```
use std::sync::mpsc::{
    Receiver,
    Sender,
};
/// What:
///     `std::time::{ Duration, Instant }` bound the event loop wait and pop-up waiter deadlines.
/// Why:
///     The loop wakes periodically for expiry,
///     folder checks and periodic reconciliation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Wall-clock deadlines for waits and timeouts.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `wfwc_rule_core::{ Target, WindowsPath }` are the answer target and Windows path type.
/// Why:
///     Folder checks decide whether a scanned root serves a folder answer or a program watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_service_messages::{ Reply, ServiceStateView }` are reply values sent to waiting readers and clients.
/// Why:
///     Expired pop-up waits and queued undecided refusals answer through these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::Reply;
/// What:
///     `wfwc_windows_access::{ RefusedConnection, RefusedConnectionWatch, access, boot_id, firewall_rules, now_unix_seconds, refused_connections_recorded, set_refused_connections_recorded }`
///     read and change the Windows state through the crate's wrappers.
/// Why:
///     The runtime is the only place that touches COM and the firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    RefusedConnection,
    RefusedConnectionWatch,
    apply_firewall_changes,
    boot_id,
    firewall_rules,
    now_unix_seconds,
    refused_connections_recorded,
};

/// What:
///     `crate::core::ServiceCore` is the pure decision state the runtime drives.
/// Why:
///     Every event asks the core to decide and the runtime applies the resulting plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from '../core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::ServiceData` is the persisted state loaded when the state file is missing.
/// Why:
///     A first start begins with an empty versioned record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from '../data';
/// ```
use crate::data::ServiceData;
/// What:
///     `crate::reconcile::FirewallPlan` is the exact additions and removals for one change.
/// Why:
///     The runtime saves the wanted state before applying one plan and records it after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallPlan } from '../reconcile';
/// ```
use crate::reconcile::FirewallPlan;
/// What:
///     `crate::refusals::{ RefusalOutcome, remove_ended_rules }` remove ended answers and classify refusals.
/// Why:
///     Expired answers disappear and each refusal is counted or queued by the core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalOutcome, removeEndedRules } from '../refusals';
/// ```
use crate::refusals::remove_ended_rules;
/// What:
///     `crate::state_store::{ read_service_state, write_service_state }` load and save the owned state file.
/// Why:
///     The runtime owns the state file and writes it atomically before and after changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readServiceState, writeServiceState } from '../state_store';
/// ```
use crate::state_store::read_service_state;
/// What:
///     `crate::win::{ acl, eventlog, pipe, runtime_files, runtime_lookup, runtime_requests, watch::FolderWatcher }`
///     are the Windows boundary pieces this runtime drives.
/// Why:
///     The runtime separates filesystem observation,
///     request handling and failure reporting into sibling files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { acl, eventlog, pipe } from '.';
/// ```
use crate::win::{
    PipeJob,
    acl,
    eventlog,
    pipe,
    runtime_files,
    runtime_requests,
    watch::FolderWatcher,
};

/// What:
///     `RECONCILE_INTERVAL_SECONDS` is how often the runtime compares its wanted rules with Windows.
/// Why:
///     Periodic reconciliation repairs rules Windows or another administrator changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECONCILE_INTERVAL_SECONDS = 60;
/// ```
const RECONCILE_INTERVAL_SECONDS: i64 = 60;
/// What:
///     `STOPPED_SAVE_INTERVAL_SECONDS` throttles saving refusal and stopped-list changes.
/// Why:
///     A hammering program must not make the service rewrite its state file for every event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOPPED_SAVE_INTERVAL_SECONDS = 5;
/// ```
const STOPPED_SAVE_INTERVAL_SECONDS: i64 = 5;
/// What:
///     `RuntimeEvent` is every wake-up the runtime loop handles.
/// Why:
///     One event type lets clients,
///     notices,
///     refusals and stop requests share one ordered loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuntimeEvent = { kind: 'pipe'; job: PipeJob } | { kind: 'folder_notice'; path: string }
///   | { kind: 'refusals'; connections: RefusedConnection[] } | { kind: 'refusal_watch_failed'; message: string }
///   | { kind: 'stop' };
/// ```
pub enum RuntimeEvent {
    /// One decoded pipe request with its reply sender.
    Pipe {
        /// The decoded request job waiting for its reply.
        job: Box<PipeJob>,
    },
    /// One folder change notice carrying a path hint.
    FolderNotice {
        /// The path hint Windows reported.
        path: String,
    },
    /// New refused connections read from Windows Security event 5157.
    Refusals {
        /// The refused connections read in one batch.
        connections: Vec<RefusedConnection>,
    },
    /// The refusal watch could not continue.
    RefusalWatchFailed {
        /// The plain failure text for the event log.
        message: String,
    },
    /// The service is stopping.
    Stop,
}

/// What:
///     `Waiter` is one pop-up reader waiting for an undecided refusal until a deadline.
/// Why:
///     A queued undecided event wakes one waiter,
///     and an expired wait gets a `None` reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Waiter = { deadline: number; reply: Sender<Reply> };
/// ```
pub struct Waiter {
    /// The instant after which this wait answers with no event.
    pub deadline: Instant,
    /// The sender for this waiter's one reply.
    pub reply: Sender<Reply>,
}

/// What:
///     `Runtime` holds the core,
///     state file path,
///     watcher,
///     waiters and periodic bookkeeping.
/// Why:
///     All service state lives on the one runtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Runtime { core: ServiceCore; statePath: string; sender: Sender; ... }
/// ```
pub struct Runtime {
    /// The pure decision state.
    pub core: ServiceCore,
    /// The one state file the service owns.
    pub state_path: std::path::PathBuf,
    /// The event sender watcher notices and pipe jobs use.
    pub sender: Sender<RuntimeEvent>,
    /// The Windows start number read at start.
    pub boot_id: u32,
    /// The active folder watcher over current watch roots,
    /// when one could start.
    pub watcher: Option<FolderWatcher>,
    /// The time of the last reconciliation attempt.
    pub last_reconcile_unix: i64,
    /// The time state was last written.
    pub last_save_unix: i64,
    /// Whether the persistent state changed since the last write.
    pub dirty: bool,
    /// Pop-up readers waiting for an undecided refusal.
    pub waiters: Vec<Waiter>,
}

/// What:
///     `run_runtime` checks the data folder and program folder,
///     loads state,
///     reconciles and runs the loop.
/// Why:
///     Every service start or console run goes through the same checks and event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRuntime(eventSender: Sender, eventReceiver: Receiver, ready: Sender | null): void
/// ```
pub fn run_runtime(
    event_sender: Sender<RuntimeEvent>,
    event_receiver: Receiver<RuntimeEvent>,
    ready: Option<Sender<()>>,
) -> Result<(), String> {
    acl::ensure_data_folder()?;
    acl::check_data_folder()?;
    let exe: std::path::PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    acl::check_program_folder_safe(exe.as_path())?;
    let state_path: std::path::PathBuf = acl::state_file_path();
    acl::check_state_file(state_path.as_path())?;
    let data: ServiceData = if state_path.exists() {
        read_service_state(state_path.as_path())
            .map_err(|error| return format!("cannot read {}: {error}", state_path.display()))?
    } else {
        ServiceData::new()
    };
    let now: i64 = now_unix_seconds().map_err(|error| return error.to_string())?;
    let current_boot: u32 = boot_id().map_err(|error| return error.to_string())?;
    let recording: bool =
        refused_connections_recorded().map_err(|error| return error.to_string())?;
    let mut core: ServiceCore = ServiceCore::new(data);
    core.set_recording(recording);
    let day: String = runtime_files::now_local_day();
    core.reset_day_if_needed(&day);
    let mut runtime: Runtime = Runtime {
        core,
        state_path,
        sender: event_sender.clone(),
        boot_id: current_boot,
        watcher: None,
        last_reconcile_unix: now,
        last_save_unix: 0,
        dirty: true,
        waiters: Vec::new(),
    };
    runtime.ensure_watcher();
    runtime.sync_rules()?;
    runtime.save_state_now()?;
    runtime.record_recent_refusals()?;
    pipe::start_pipe_server(
        wfwc_service_messages::READ_PIPE_NAME,
        false,
        event_sender.clone(),
    );
    pipe::start_pipe_server(
        wfwc_service_messages::CHANGE_PIPE_NAME,
        true,
        event_sender.clone(),
    );
    start_refusal_reader(event_sender);
    if let Some(sender) = ready {
        let _ = sender.send(());
    }
    runtime.run_loop(event_receiver);
    return Ok(());
}

/// What:
///     `start_refusal_reader` runs the Security event 5157 subscription on its own thread and sends batches.
/// Why:
///     The runtime loop stays free while the watch waits for new refused connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startRefusalReader(sender: Sender): void
/// ```
fn start_refusal_reader(sender: Sender<RuntimeEvent>) {
    let _thread = std::thread::spawn(move || {
        let mut reported: bool = false;
        loop {
            let watch: RefusedConnectionWatch = match RefusedConnectionWatch::start() {
                Ok(watch) => watch,
                Err(error) => {
                    if !reported {
                        reported = true;
                        if sender
                            .send(RuntimeEvent::RefusalWatchFailed {
                                message: format!(
                                    "cannot watch the Security log for refused connections: {error}"
                                ),
                            })
                            .is_err()
                        {
                            return;
                        }
                    }
                    std::thread::sleep(Duration::from_secs(5));
                    continue;
                }
            };
            reported = false;
            loop {
                match watch.next_refused_connections(Duration::from_millis(500)) {
                    Ok(list) => {
                        if !list.is_empty()
                            && sender
                                .send(RuntimeEvent::Refusals {
                                    connections: list,
                                })
                                .is_err()
                        {
                            return;
                        }
                    }
                    Err(error) => {
                        let _ = sender.send(RuntimeEvent::RefusalWatchFailed {
                            message: format!("the Security log watch failed: {error}"),
                        });
                        break;
                    }
                }
            }
        }
    });
}

/// The setup,
/// reconciliation,
/// watcher,
/// folder scan and loop methods of `Runtime`.
impl Runtime {
    /// What:
    ///     `run_loop` handles events until stop,
    ///     runs periodic work and flushes state before returning.
    /// Why:
    ///     One loop processes every wake-up in order and keeps the runtime thread responsive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runLoop(receiver: Receiver): void
    /// ```
    fn run_loop(
        &mut self,
        receiver: Receiver<RuntimeEvent>,
    ) {
        loop {
            match receiver.recv_timeout(Duration::from_millis(1000)) {
                Ok(event) => {
                    if self.handle_event(event) {
                        break;
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
            self.tick();
        }
        if let Err(error) = self.save_state_now() {
            eventlog::error(&error);
        }
    }

    /// What:
    ///     `handle_event` dispatches one event and reports whether the loop should stop.
    /// Why:
    ///     Each event becomes one core change and its Windows follow-up on the runtime thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handleEvent(event: RuntimeEvent): boolean
    /// ```
    fn handle_event(
        &mut self,
        event: RuntimeEvent,
    ) -> bool {
        match event {
            RuntimeEvent::Stop => return true,
            RuntimeEvent::Pipe {
                job,
            } => runtime_requests::handle_pipe_job(self, *job),
            RuntimeEvent::FolderNotice {
                path,
            } => {
                self.core.note_folder_notice(&WindowsPath::new(&path));
            }
            RuntimeEvent::Refusals {
                connections,
            } => self.handle_refusals(connections),
            RuntimeEvent::RefusalWatchFailed {
                message,
            } => eventlog::error(&message),
        }
        return false;
    }

    /// What:
    ///     `tick` expires answers and waits,
    ///     scans one due folder,
    ///     reconciles periodically and saves state.
    /// Why:
    ///     The service notices ended answers,
    ///     changed folders and Windows drift without a client request.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tick(): void
    /// ```
    fn tick(&mut self) {
        let now: i64 = match now_unix_seconds() {
            Ok(now) => now,
            Err(error) => {
                eventlog::error(&format!("cannot read the clock: {error}"));
                return;
            }
        };
        let day: String = runtime_files::now_local_day();
        self.core.reset_day_if_needed(&day);
        let mut need_reconcile: bool = false;
        if remove_ended_rules(&mut self.core, now, self.boot_id) {
            self.dirty = true;
            need_reconcile = true;
        }
        if let Some(folder) = self.core.next_folder_to_check(now)
            && self.scan_folder(&folder, now)
        {
            need_reconcile = true;
        }
        if need_reconcile
            || now.saturating_sub(self.last_reconcile_unix) >= RECONCILE_INTERVAL_SECONDS
        {
            self.last_reconcile_unix = now;
            if let Err(error) = self.sync_rules() {
                eventlog::error(&error);
            }
        }
        self.expire_waiters();
        if self.dirty {
            let due: bool =
                now.saturating_sub(self.last_save_unix) >= STOPPED_SAVE_INTERVAL_SECONDS;
            if due && let Err(error) = self.save_state_now() {
                eventlog::error(&error);
            }
        }
    }

    /// What:
    ///     `sync_rules` compares wanted rules with Windows and applies the one plan for the difference.
    /// Why:
    ///     Start,
    ///     every answer change and the periodic check repair drift through one path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// syncRules(): void
    /// ```
    pub fn sync_rules(&mut self) -> Result<(), String> {
        let now: i64 = now_unix_seconds().map_err(|error| return error.to_string())?;
        let existing = firewall_rules().map_err(|error| {
            return format!("cannot read the Windows firewall rules: {error}");
        })?;
        let plan: FirewallPlan = self.core.reconcile_plan(&existing, now, self.boot_id);
        if plan.additions.is_empty() && plan.removals.is_empty() {
            let before: ServiceData = self.core.data.clone();
            self.core.finish_plan(&plan);
            if self.core.data != before {
                self.dirty = true;
                self.save_state_now()?;
            }
            self.ensure_watcher();
            return Ok(());
        }
        return self.apply_firewall_plan(&plan);
    }

    /// What:
    ///     `apply_firewall_plan` saves wanted rules,
    ///     applies the plan,
    ///     records the result and rearms the watcher.
    /// Why:
    ///     Saving the union of owned names before Windows changes lets a restart repair any partial change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyFirewallPlan(plan: FirewallPlan): void
    /// ```
    pub fn apply_firewall_plan(
        &mut self,
        plan: &FirewallPlan,
    ) -> Result<(), String> {
        self.core.prepare_plan(plan);
        self.dirty = true;
        self.save_state_now()?;
        if let Err(error) = apply_firewall_changes(&plan.additions, &plan.removals) {
            return Err(format!("Windows refused the firewall change: {error}"));
        }
        self.core.finish_plan(plan);
        self.dirty = true;
        self.save_state_now()?;
        self.ensure_watcher();
        return Ok(());
    }
}
