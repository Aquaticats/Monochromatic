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
use std::time::Duration;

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
///     `wfwc_windows_access::{ apply_firewall_changes, firewall_rules, now_unix_seconds }`
///     read and change the Windows firewall.
/// Why:
///     The runtime is the only place that touches COM and the firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    apply_firewall_changes,
    firewall_rules,
    now_unix_seconds,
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
///     `crate::folder_checks::FolderCheck` is one look at a watched folder.
/// Why:
///     The core says which one is next and the runtime starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderCheck } from '../folder_checks.ts';
/// ```
use crate::folder_checks::FolderCheck;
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
///     `crate::win::folder_looks::look_at_folder` does one look on the disk.
/// Why:
///     It runs on a thread that the runtime starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lookAtFolder } from './folder_looks.ts';
/// ```
use crate::win::folder_looks::look_at_folder;
/// What:
///     `crate::win::{ eventlog, runtime_files, runtime_requests }`
///     are the Windows boundary pieces this runtime drives.
/// Why:
///     The runtime separates filesystem observation,
///     request handling and failure reporting into sibling files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { eventlog } from '.';
/// ```
use crate::win::{
    eventlog,
    runtime_files,
    runtime_refusal_rules,
    runtime_requests,
};

/// What:
///     `crate::win::runtime_types::{ PendingChange, Runtime, RuntimeEvent }` are the runtime's event and state types.
/// Why:
///     The loop and its helper modules share these public types through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PendingChange, Runtime, RuntimeEvent } from './runtime_types';
/// ```
pub use crate::win::runtime_types::{
    ActivePopup,
    PendingChange,
    PendingPopupAnswer,
    PendingPopupStart,
    PermissionLauncher,
    Runtime,
    RuntimeEvent,
};

/// What:
///     `crate::win::runtime_start::run_runtime` builds the runtime and runs it.
/// Why:
///     Startup lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRuntime } from './runtime_start';
/// ```
pub use crate::win::runtime_start::run_runtime;

/// What:
///     `RECONCILE_INTERVAL_SECONDS` is how often the runtime compares its wanted rules with Windows.
/// Why:
///     The service reads the shared constant doctor names instead of keeping a second copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RECONCILE_INTERVAL_SECONDS } from 'wfwc-service-messages';
/// ```
pub(crate) use wfwc_service_messages::RECONCILE_INTERVAL_SECONDS;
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
    pub(crate) fn run_loop(
        &mut self,
        receiver: Receiver<RuntimeEvent>,
    ) {
        loop {
            let now: i64 = now_unix_seconds().unwrap_or(0);
            let wait_millis: u64 = crate::schedule::next_wake_millis(&self.wake_input(now));
            match receiver.recv_timeout(Duration::from_millis(wait_millis)) {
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
            RuntimeEvent::Wake => {}
            RuntimeEvent::Stop => {
                self.shutdown_popups();
                crate::win::pipe::signal_stop();
                return true;
            }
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
            } => {
                self.report_trouble("refusal-watch", None);
                self.handle_refusals(connections);
            }
            RuntimeEvent::RefusalWatchFailed {
                message,
            } => self.report_trouble("refusal-watch", Some(message.as_str())),
            RuntimeEvent::ChangeReady {
                change,
            } => runtime_requests::apply_ready_change(self, *change),
            RuntimeEvent::FolderCheckDone {
                check,
                result,
                signature_cache,
                now_unix_seconds,
            } => {
                self.scan_in_progress = false;
                if self.apply_folder_check_done(&check, result, signature_cache, now_unix_seconds) {
                    match self.sync_rules() {
                        Ok(()) => self.report_trouble("reconcile", None),
                        Err(error) => self.report_trouble("reconcile", Some(error.as_str())),
                    }
                    // Counted from the end of the change, because that is what takes the time.
                    self.core.rules_changed_at = wfwc_windows_access::now_unix_seconds().ok();
                }
            }
            RuntimeEvent::FolderWatchEnded {
                folders,
            } => {
                if let Some(watcher) = &mut self.watcher {
                    watcher.watch_ended(folders.as_slice());
                }
            }
            RuntimeEvent::PopupFinished {
                number,
                result,
            } => self.handle_popup_finished(number, result),
            RuntimeEvent::PermissionFinished {
                number,
                result,
            } => self.handle_permission_finished(number, result),
            RuntimeEvent::PopupFileChecked {
                number,
                result,
            } => self.handle_popup_file_checked(number, result),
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
                let message: String = format!("cannot read the clock: {error}");
                self.report_trouble("clock", Some(message.as_str()));
                return;
            }
        };
        let day: String = runtime_files::now_local_day();
        self.core.reset_day_if_needed(&day);
        if !self.refusals_seeded {
            match self.record_recent_refusals() {
                Ok(()) => {
                    self.refusals_seeded = true;
                    self.report_trouble("recent-refusals", None);
                }
                Err(error) => self.report_trouble("recent-refusals", Some(error.as_str())),
            }
        }
        let mut need_reconcile: bool = false;
        if remove_ended_rules(&mut self.core, now, self.boot_id) {
            self.dirty = true;
            need_reconcile = true;
        }
        if !self.scan_in_progress
            && let Some(check) = self.core.next_folder_to_check(now)
        {
            self.start_folder_check(check, now);
        }
        if let Some(watcher) = &mut self.watcher
            && watcher.has_missing()
        {
            watcher.watch_missing();
        }
        if need_reconcile
            || now.saturating_sub(self.last_reconcile_unix) >= RECONCILE_INTERVAL_SECONDS
        {
            self.last_reconcile_unix = now;
            if let Some(watcher) = &mut self.watcher {
                watcher.forget_replaced();
            }
            match self.sync_rules() {
                Ok(()) => self.report_trouble("reconcile", None),
                Err(error) => self.report_trouble("reconcile", Some(error.as_str())),
            }
        }
        self.check_popup_timers(now);
        self.maybe_start_popup(now);
        if self.dirty {
            let due: bool =
                now.saturating_sub(self.last_save_unix) >= STOPPED_SAVE_INTERVAL_SECONDS;
            if due && let Err(error) = self.save_state_now() {
                eventlog::error(&error);
            }
        }
    }

    /// What:
    ///     `start_folder_check` starts one look at a watched folder on a thread of its own.
    /// Why:
    ///     Reading folders and signatures is slow,
    ///     and the service keeps answering while it goes on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startFolderCheck(check: FolderCheck, now: number): void
    /// ```
    fn start_folder_check(
        &mut self,
        check: FolderCheck,
        now_unix_seconds: i64,
    ) {
        self.scan_in_progress = true;
        let mut worker_core: ServiceCore = self.core.clone();
        let sender: Sender<RuntimeEvent> = self.sender.clone();
        let _worker = std::thread::spawn(move || {
            let result = look_at_folder(&mut worker_core, &check);
            let signature_cache: Vec<crate::data::SignatureCacheEntry> =
                worker_core.data.signature_cache;
            let _ = sender.send(RuntimeEvent::FolderCheckDone {
                check,
                result,
                signature_cache,
                now_unix_seconds,
            });
        });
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
        // `refresh_known_rules` rebuilds the matcher cache from these local rules and the policy store.
        if let Err(error) =
            runtime_refusal_rules::refresh_known_rules(&mut self.core, existing.as_slice())
        {
            eventlog::error(&format!("cannot read the policy firewall rules: {error}"));
        }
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
