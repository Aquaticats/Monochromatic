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
///     `crate::folder_checks::{ FolderCheck, FolderFindings }` are one look at a watched folder and its result.
/// Why:
///     The result comes back from another thread and goes into the state here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderCheck, FolderFindings } from '../folder_checks.ts';
/// ```
use crate::folder_checks::{
    FolderCheck,
    FolderFindings,
};
/// What:
///     `crate::paths::{ WatchedFolder, watched_folders }` list the folders that the decisions need watched.
/// Why:
///     A new decision can need another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchedFolder, watchedFolders } from '../paths.ts';
/// ```
use crate::paths::{
    WatchedFolder,
    watched_folders,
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
///     `wfwc_rule_core::{ PresentFile, WindowsPath }` are a program that is there and a path.
/// Why:
///     The programs before and after a look are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    PresentFile,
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
    ///     `apply_folder_check_done` puts the findings of one look into the state
    ///     and says whether other programs are there now.
    /// Why:
    ///     Only then the Windows rules have to change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyFolderCheckDone(check: FolderCheck, result: FolderFindings | Error, signatureCache: SignatureCacheEntry[], now: number): boolean
    /// ```
    pub(crate) fn apply_folder_check_done(
        &mut self,
        check: &FolderCheck,
        result: Result<FolderFindings, String>,
        signature_cache: Vec<crate::data::SignatureCacheEntry>,
        now: i64,
    ) -> bool {
        let folder: &WindowsPath = &check.root;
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
        let findings: FolderFindings = match result {
            Ok(findings) => findings,
            Err(error) => {
                let key: String = format!("folder:{}", folder.as_str());
                let message: String = format!("cannot check folder {}: {error}", folder.as_str());
                self.report_trouble(key.as_str(), Some(message.as_str()));
                self.core.note_folder_unavailable(folder, now);
                return false;
            }
        };
        // A look at some places says nothing about the rest of the folder.
        if check.is_full() {
            self.report_unreadable_parts(folder, findings.unreadable.as_slice());
        }
        self.core.apply_folder_check(check, &findings, now);
        let changed: bool =
            !present_files_same(before.as_slice(), self.core.data.present.as_slice());
        if changed {
            self.dirty = true;
        }
        return changed;
    }

    /// What:
    ///     `report_unreadable_parts` writes into the event log which parts of a folder could not be read,
    ///     once,
    ///     and once more when all of it can be read again.
    /// Why:
    ///     New programs in these parts get no rule,
    ///     and only an administrator can change that.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportUnreadableParts(folder: WindowsPath, unreadable: WindowsPath[]): void
    /// ```
    fn report_unreadable_parts(
        &mut self,
        folder: &WindowsPath,
        unreadable: &[WindowsPath],
    ) {
        let key: String = format!("folder:{}", folder.as_str());
        if unreadable.is_empty() {
            self.report_trouble(key.as_str(), None);
            return;
        }
        let parts: Vec<&str> = unreadable.iter().map(|part| return part.as_str()).collect();
        let message: String = format!(
            "cannot read parts of folder {}: {}; their known rules stay",
            folder.as_str(),
            parts.join(", ")
        );
        self.report_trouble(key.as_str(), Some(message.as_str()));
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
        // `refresh_before_refusals` refreshes rules for an unseen origin and reads the firewall state.
        let trouble: Option<String> = self.refresh_before_refusals(connections.as_slice());
        if let Some(message) = trouble {
            self.report_trouble("firewall-state", Some(message.as_str()));
        }
        for connection in &connections {
            self.core
                .note_refused_program(&WindowsPath::new(connection.program.as_str()));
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
        self.refresh_refusal_context();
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
        let folders: Vec<WatchedFolder> = watched_folders(self.core.data.rules.as_slice());
        let watched_before: &[WatchedFolder] = match &self.watcher {
            Some(watcher) => watcher.folders(),
            None => &[],
        };
        if self.watcher.is_some() && watched_before == folders.as_slice() {
            return;
        }
        // Nobody saw what changed in a folder before its watch began.
        let watched_newly: Vec<WindowsPath> = folders
            .iter()
            .filter(|folder| return !watched_before.contains(folder))
            .map(|folder| return folder.path.clone())
            .collect();
        match watch::create_folder_watcher(folders, self.sender.clone()) {
            // The new watcher works already when this drops the old one, so no change slips through.
            Ok(watcher) => self.watcher = Some(watcher),
            Err(error) => eventlog::error(&error),
        }
        self.core.note_unseen_changes(watched_newly.as_slice());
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
                next_folder = self.core.next_full_check().map(|(_, due_at)| return due_at);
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
