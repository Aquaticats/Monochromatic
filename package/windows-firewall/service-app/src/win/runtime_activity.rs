//! What:
//!     Folder scans,
//!     refusal recording and the start-up recent-refusal read of the runtime.
//! Why:
//!     This work lives in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Runtime folder and refusal activity methods.
//! ```

/// What:
///     `std::time::Duration` bounds the initial refused-connection read window.
/// Why:
///     Recent refusals are read back only to the start of today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Duration for the refusal query window.
/// ```
use std::time::Duration;

/// What:
///     `crate::paths::watch_roots_for_rule` lists the roots one program rule watches.
/// Why:
///     A scanned root updates program present files only when a program rule watches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchRootsForRule } from '../paths';
/// ```
use crate::paths::{
    all_watch_roots,
    watch_roots_for_rule,
};
/// What:
///     `crate::refusals::RefusalOutcome` says whether a refusal was hidden,
///     known or queued.
/// Why:
///     The runtime wakes a waiting pop-up reader only when a new event was queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalOutcome } from '../refusals';
/// ```
use crate::refusals::RefusalOutcome;
/// What:
///     `crate::state_store::write_service_state` writes the one versioned state file atomically.
/// Why:
///     The runtime owns and saves the service state file after changes and ticks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeServiceState } from '../state_store';
/// ```
use crate::state_store::write_service_state;
/// What:
///     `crate::win::runtime_refusal_rules` refreshes cached rules and reads Windows' refusal context.
/// Why:
///     Refusals are decided against cached rules and the current outbound default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_refusal_rules from './runtime_refusal_rules';
/// ```
use crate::win::runtime_refusal_rules;
/// What:
///     `crate::win::eventlog::error` logs failures in reading the clock or reconciliation.
/// Why:
///     Operational failures are written plainly to the Windows event log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { error } from './eventlog';
/// ```
use crate::win::eventlog;
/// What:
///     `crate::win::runtime::Runtime` is the runtime state the activity methods update.
/// Why:
///     Folder,
///     refusal and notification methods live beside the runtime type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Runtime } from './runtime';
/// ```
use crate::win::runtime::Runtime;
/// What:
///     `crate::win::runtime_files` reads folder scans,
///     target observations and local dates.
/// Why:
///     The activity methods turn Windows observations into core updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtime_files from './runtime_files';
/// ```
use crate::win::runtime_files;
/// What:
///     `crate::win::watch` creates the folder watcher over current watch roots.
/// Why:
///     The runtime replaces the watcher when current rules change their roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as watch from './watch';
/// ```
use crate::win::watch;
/// What:
///     `wfwc_rule_core::{ PresentFile, Target, WindowsPath }` are the scanned file row,
///     answer target and path.
/// Why:
///     Folder scans compare present files and decide whether a root has a folder or program watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, Target, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    PresentFile,
    Target,
    WindowsPath,
};
/// What:
///     `crate::win::runtime::Runtime` is the runtime state these methods update.
/// Why:
///     The methods live beside the runtime type and use its public fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Runtime } from './runtime';
/// ```
/// What:
///     `wfwc_windows_access::{ RefusedConnection, now_unix_seconds, recent_refused_connections }`
///     read the current time and today's recent refusals.
/// Why:
///     Refusals are counted with the service clock and recent log entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusedConnection, nowUnixSeconds, recentRefusedConnections } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    RefusedConnection,
    now_unix_seconds,
    recent_refused_connections,
};

/// What:
///     `present_files_same` compares two present-file lists without depending on their order.
/// Why:
///     Replacing one folder's rows rotates their order in the global list,
///     so an unchanged folder must not look like a rule change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentFilesSame(left: PresentFile[], right: PresentFile[]): boolean
/// ```
pub(crate) fn present_files_same(
    left: &[PresentFile],
    right: &[PresentFile],
) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut left_rows: Vec<(&str, &str, &wfwc_rule_core::Signature)> = left
        .iter()
        .map(|file| {
            return (file.path.as_str(), file.real_path.as_str(), &file.signer);
        })
        .collect();
    let mut right_rows: Vec<(&str, &str, &wfwc_rule_core::Signature)> = right
        .iter()
        .map(|file| {
            return (file.path.as_str(), file.real_path.as_str(), &file.signer);
        })
        .collect();
    left_rows.sort_unstable();
    right_rows.sort_unstable();
    return left_rows == right_rows;
}

/// What:
///     `RECENT_REFUSAL_LIMIT` bounds how many recent refusals are read at start.
/// Why:
///     A busy machine can have many events,
///     and the stopped list counts one row per program,
///     direction and port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECENT_REFUSAL_LIMIT = 1000;
/// ```
const RECENT_REFUSAL_LIMIT: usize = 1000;

/// The folder,
/// refusal,
/// waiter and notification methods of `Runtime`.
impl Runtime {
    /// What:
    ///     `apply_folder_scan_done` applies one finished worker scan to the core and reports rule changes.
    /// Why:
    ///     A missing folder keeps its rules,
    ///     while a found change updates program answers and folder contents.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyFolderScanDone(folder: WindowsPath, result: Result, signatureCache: SignatureCacheEntry[], now: number): boolean
    /// ```
    pub(crate) fn apply_folder_scan_done(
        &mut self,
        folder: &WindowsPath,
        result: Result<(Vec<PresentFile>, Vec<WindowsPath>), String>,
        signature_cache: Vec<crate::data::SignatureCacheEntry>,
        now: i64,
    ) -> bool {
        for entry in signature_cache {
            let known: bool = self.core.data.signature_cache.iter().any(|existing| {
                return existing.path == entry.path
                    && existing.size == entry.size
                    && existing.modified_seconds == entry.modified_seconds;
            });
            if !known {
                self.core.data.signature_cache.push(entry);
            }
        }
        let before: Vec<PresentFile> = self.core.data.present.clone();
        let (files, unreadable): (Vec<PresentFile>, Vec<WindowsPath>) = match result {
            Ok(value) => value,
            Err(error) => {
                let key: String = format!("folder:{}", folder.as_str());
                let message: String = format!("cannot check folder {}: {error}", folder.as_str());
                self.report_trouble(key.as_str(), Some(message.as_str()));
                self.core.note_folder_unavailable(folder, now);
                return false;
            }
        };
        let folder_key: String = format!("folder:{}", folder.as_str());
        if unreadable.is_empty() {
            self.report_trouble(folder_key.as_str(), None);
        } else {
            let parts: Vec<&str> = unreadable.iter().map(|part| return part.as_str()).collect();
            let message: String = format!(
                "cannot read parts of folder {}: {}; their known rules stay",
                folder.as_str(),
                parts.join(", ")
            );
            self.report_trouble(folder_key.as_str(), Some(message.as_str()));
        }
        let folder_answer: bool = self.core.data.rules.iter().any(|rule| {
            return matches!(&rule.target, Target::Folder { path } if path == folder);
        });
        let program_watch: bool = self.core.data.rules.iter().any(|rule| {
            return matches!(&rule.target, Target::Program { .. })
                && watch_roots_for_rule(rule).contains(folder);
        });
        if folder_answer {
            self.core
                .apply_folder_scan_parts(folder, files.as_slice(), unreadable.as_slice(), now);
        }
        if program_watch {
            self.core.apply_program_watch_scan_keeping(
                folder,
                files.as_slice(),
                unreadable.as_slice(),
                now,
            );
        }
        if !folder_answer && !program_watch {
            self.core.record_folder_checked(folder, now);
        }
        let changed: bool =
            !present_files_same(before.as_slice(), self.core.data.present.as_slice());
        if changed {
            self.dirty = true;
        }
        return changed;
    }

    /// What:
    ///     `rescan_all_folders` queues a notice check for every watched root.
    /// Why:
    ///     When the watcher reports an error or lost notices,
    ///     every folder is checked again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rescanAllFolders(): void
    /// ```
    pub(crate) fn rescan_all_folders(&mut self) {
        let roots: Vec<WindowsPath> = all_watch_roots(self.core.data.rules.as_slice());
        for root in roots {
            self.core.note_folder_notice(&root);
        }
    }
    /// What:
    ///     `handle_refusals` reads present signs,
    ///     records each refusal and wakes a waiting pop-up reader.
    /// Why:
    ///     Refusals are counted per program,
    ///     direction and port,
    ///     hidden when answered and queued when not.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handleRefusals(connections: RefusedConnection[]): void
    /// ```
    pub(crate) fn handle_refusals(
        &mut self,
        connections: Vec<RefusedConnection>,
    ) {
        let day: String = runtime_files::now_local_day();
        let now: i64 = match now_unix_seconds() {
            Ok(now) => now,
            Err(error) => {
                eventlog::error(&format!("cannot read the clock for refusals: {error}"));
                return;
            }
        };
        let mut present_changed: bool = false;
        let mut list_changed: bool = false;
        let unknown_origins: Vec<String> =
            runtime_refusal_rules::unknown_rule_origins(&self.core, connections.as_slice());
        let unseen: Vec<String> = unknown_origins
            .into_iter()
            .filter(|origin| {
                return !self
                    .checked_unknown_origins
                    .iter()
                    .any(|seen| return seen.eq_ignore_ascii_case(origin));
            })
            .collect();
        for origin in unseen {
            self.checked_unknown_origins.push(origin);
            if let Ok(existing) = wfwc_windows_access::firewall_rules() {
                // `refresh_known_rules` retries the registry once for a newly seen rule origin.
                let _ = runtime_refusal_rules::refresh_known_rules(&mut self.core, existing.as_slice());
            }
        }
        match runtime_refusal_rules::current_refusal_context() {
            Ok(context) => self.core.refusal_context = context,
            Err(error) => {
                let message: String = format!("cannot read the Windows firewall state: {error}");
                self.report_trouble("firewall-state", Some(message.as_str()));
            }
        }
        for connection in &connections {
            if let Some(present) =
                runtime_files::refusal_present_file(&mut self.core, connection.program.as_str())
                && self.core.update_present_file(present)
            {
                present_changed = true;
            }
            let outcome: RefusalOutcome =
                self.core
                    .record_refusal(connection, day.as_str(), now, self.boot_id);
            if outcome != RefusalOutcome::Explained {
                list_changed = true;
            }
        }
        if list_changed || present_changed {
            self.dirty = true;
        }
        if present_changed {
            match self.sync_rules() {
                Ok(()) => self.report_trouble("reconcile", None),
                Err(error) => self.report_trouble("reconcile", Some(error.as_str())),
            }
        }
        self.maybe_start_popup(now);
    }
    /// What:
    ///     `record_recent_refusals` adds today's recent Security 5157 events at start.
    /// Why:
    ///     A refusal that happened before the service started still appears in today's list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordRecentRefusals(): void
    /// ```
    pub(crate) fn record_recent_refusals(&mut self) -> Result<(), String> {
        let day: String = runtime_files::now_local_day();
        if self.core.data.stopped.day == day && !self.core.data.stopped.entries.is_empty() {
            return Ok(());
        }
        if let Ok(context) = runtime_refusal_rules::current_refusal_context() {
            self.core.refusal_context = context;
        }
        let within: Duration =
            Duration::from_secs(runtime_files::seconds_since_local_midnight().max(60));
        let recent = recent_refused_connections(within, RECENT_REFUSAL_LIMIT)
            .map_err(|error| return error.to_string())?;
        let now: i64 = now_unix_seconds().map_err(|error| return error.to_string())?;
        for connection in &recent {
            let _ = self
                .core
                .record_log_refusal(connection, day.as_str(), now, self.boot_id);
        }
        self.dirty = true;
        return Ok(());
    }

    /// What:
    ///     `ensure_watcher` replaces the folder watcher when current rules change their watch roots.
    /// Why:
    ///     The service watches only folders its rules need and retries failed roots later.
    ///
    /// In TS you’d write (pseudocode):
    /// ```ts
    /// ensureWatcher(): void
    /// ```
    pub fn ensure_watcher(&mut self) {
        let roots: Vec<String> = all_watch_roots(self.core.data.rules.as_slice())
            .into_iter()
            .map(|root| return root.as_str().to_string())
            .collect();
        if let Some(watcher) = &self.watcher
            && watcher.roots() == roots.as_slice()
        {
            return;
        }
        match watch::create_folder_watcher(roots.as_slice(), self.sender.clone()) {
            Ok(watcher) => self.watcher = Some(watcher),
            Err(error) => eventlog::error(&error),
        }
    }
    /// What:
    ///     `save_state_now` writes the owned state atomically and applies the system-and-admin file ACL.
    /// Why:
    ///     The state file stays readable and writable only by the system account and administrators.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// saveStateNow(): void
    /// ```
    pub fn save_state_now(&mut self) -> Result<(), String> {
        write_service_state(self.state_path.as_path(), &self.core.data).map_err(|error| {
            return format!("cannot save {}: {error}", self.state_path.display());
        })?;
        self.last_save_unix = now_unix_seconds().unwrap_or(0);
        self.dirty = false;
        return Ok(());
    }
}

/// The wake schedule calculation of `Runtime`.
impl Runtime {
    /// What:
    ///     `wake_input` collects every next deadline into one schedule input.
    /// Why:
    ///     The loop waits for real deadlines instead of waking every second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wakeInput(now: number): WakeInput
    /// ```
    pub(crate) fn wake_input(
        &self,
        now: i64,
    ) -> crate::schedule::WakeInput {
        let mut next_folder: Option<i64> = None;
        if !self.scan_in_progress {
            if !self.core.notice_checks.is_empty() {
                next_folder = Some(now);
            } else {
                let roots = crate::paths::all_watch_roots(self.core.data.rules.as_slice());
                for root in roots {
                    let checked = crate::folders::check_time_for(
                        self.core.data.last_folder_checks.as_slice(),
                        &root,
                    );
                    let due: i64 = match checked {
                        Some(at) => at.saturating_add(crate::data::FULL_FOLDER_CHECK_SECONDS),
                        None => now,
                    };
                    next_folder = Some(match next_folder {
                        Some(old) => old.min(due),
                        None => due,
                    });
                }
            }
        }
        let next_reconcile: i64 = if self.last_reconcile_unix == 0 {
            now
        } else {
            self.last_reconcile_unix
                .saturating_add(crate::win::runtime::RECONCILE_INTERVAL_SECONDS)
        };
        let mut next_expiry: Option<i64> = None;
        let mut has_ending_answer: bool = false;
        for rule in &self.core.data.rules {
            match rule.expiry {
                wfwc_rule_core::Expiry::At {
                    unix_seconds,
                } => {
                    has_ending_answer = true;
                    next_expiry = Some(match next_expiry {
                        Some(old) => old.min(unix_seconds),
                        None => unix_seconds,
                    });
                }
                wfwc_rule_core::Expiry::UntilRestart {
                    ..
                } => {
                    has_ending_answer = true;
                }
                wfwc_rule_core::Expiry::Forever => {}
            }
        }
        let missing_rearm: bool = match &self.watcher {
            Some(watcher) => watcher.has_missing(),
            None => false,
        };
        return crate::schedule::WakeInput {
            now,
            dirty: self.dirty,
            last_save: self.last_save_unix,
            next_folder,
            next_reconcile: Some(next_reconcile),
            next_expiry,
            missing_rearm,
            scan_in_progress: self.scan_in_progress,
            seed_pending: !self.refusals_seeded,
            has_ending_answer,
            popup_watch: self.active_popup.is_some()
                || self.permission_launcher.is_some()
                || self.core.pending_permission.is_some(),
        };
    }
}

/// The trouble logging method of `Runtime`.
impl Runtime {
    /// What:
    ///     `report_trouble` logs one trouble when it begins and once when it ends.
    /// Why:
    ///     Repeated failures must not fill the event log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportTrouble(key: string, trouble: string | null): void
    /// ```
    pub(crate) fn report_trouble(
        &mut self,
        key: &str,
        trouble: Option<&str>,
    ) {
        let actions = self.troubles.observe(key, trouble);
        for action in actions {
            match action {
                crate::trouble::TroubleAction::Began(text) => eventlog::error(&text),
                crate::trouble::TroubleAction::Ended(ended_key) => {
                    eventlog::notice(&format!("{ended_key} recovered"))
                }
            }
        }
    }
}
