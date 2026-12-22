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
use std::time::{
    Duration,
    Instant,
};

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
///     `crate::win::runtime::{ Runtime, Waiter }` is the runtime state and one waiting pop-up reader.
/// Why:
///     Waiter expiry and event delivery update the runtime's waiter list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Runtime, Waiter } from './runtime';
/// ```
use crate::win::runtime::{
    Runtime,
    Waiter,
};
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
///     `wfwc_service_messages::Reply` is the reply value sent to an expired or woken waiter.
/// Why:
///     The waiter either receives a queued undecided event or a timeout reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::Reply;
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
    let mut left_rows: Vec<(&str, &str, Option<&str>)> = left
        .iter()
        .map(|file| {
            return (
                file.path.as_str(),
                file.real_path.as_str(),
                file.signer.as_deref(),
            );
        })
        .collect();
    let mut right_rows: Vec<(&str, &str, Option<&str>)> = right
        .iter()
        .map(|file| {
            return (
                file.path.as_str(),
                file.real_path.as_str(),
                file.signer.as_deref(),
            );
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
    ///     `scan_folder` scans one folder root once,
    ///     updates present files and reports whether rules may differ.
    /// Why:
    ///     A missing drive keeps its rules,
    ///     while a found change updates program answers and folder contents.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanFolder(folder: WindowsPath, now: number): boolean
    /// ```
    pub(crate) fn scan_folder(
        &mut self,
        folder: &WindowsPath,
        now: i64,
    ) -> bool {
        let before: Vec<PresentFile> = self.core.data.present.clone();
        let files: Vec<PresentFile> =
            match runtime_files::present_files_for_folder(&mut self.core, folder) {
                Ok(files) => files,
                Err(_) => {
                    self.core.note_folder_unavailable(folder, now);
                    return false;
                }
            };
        let folder_answer: bool = self.core.data.rules.iter().any(|rule| {
            return matches!(&rule.target, Target::Folder { path } if path == folder);
        });
        let program_watch: bool = self.core.data.rules.iter().any(|rule| {
            return matches!(&rule.target, Target::Program { .. })
                && watch_roots_for_rule(rule).contains(folder);
        });
        if folder_answer {
            self.core.apply_folder_scan(folder, files.as_slice(), now);
        }
        if program_watch {
            self.core
                .apply_program_watch_scan(folder, files.as_slice(), now);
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
        let mut queued: bool = false;
        for connection in &connections {
            if let Some(present) =
                runtime_files::refusal_present_file(&mut self.core, connection.program.as_str())
            {
                self.core.update_present_file(present);
                present_changed = true;
            }
            match self
                .core
                .record_refusal(connection, day.as_str(), now, self.boot_id)
            {
                RefusalOutcome::Queued => queued = true,
                RefusalOutcome::Explained | RefusalOutcome::Known => {}
            }
        }
        self.dirty = true;
        if queued {
            self.deliver_queued_undecided();
        }
        if present_changed && let Err(error) = self.sync_rules() {
            eventlog::error(&error);
        }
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
        let within: Duration =
            Duration::from_secs(runtime_files::seconds_since_local_midnight().max(60));
        let recent = recent_refused_connections(within, RECENT_REFUSAL_LIMIT)
            .map_err(|error| return error.to_string())?;
        let day: String = runtime_files::now_local_day();
        let now: i64 = now_unix_seconds().map_err(|error| return error.to_string())?;
        for connection in &recent {
            let _ = self
                .core
                .record_refusal(connection, day.as_str(), now, self.boot_id);
        }
        self.dirty = true;
        return Ok(());
    }
    /// What:
    ///     `expire_waiters` answers every pop-up wait whose deadline passed with no event.
    /// Why:
    ///     A waiting reader is not left hanging after its requested timeout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expireWaiters(): void
    /// ```
    pub(crate) fn expire_waiters(&mut self) {
        let now: Instant = Instant::now();
        let mut kept: Vec<Waiter> = Vec::new();
        for waiter in self.waiters.drain(..) {
            if waiter.deadline <= now {
                let _ = waiter.reply.send(Reply::Undecided {
                    event: None,
                });
            } else {
                kept.push(waiter);
            }
        }
        self.waiters = kept;
    }

    /// What:
    ///     `deliver_queued_undecided` gives the oldest queued event to the oldest live waiter.
    /// Why:
    ///     A new undecided refusal wakes a waiting pop-up reader at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deliverQueuedUndecided(): void
    /// ```
    pub(crate) fn deliver_queued_undecided(&mut self) {
        while !self.waiters.is_empty() {
            let Some(event) = self.core.take_undecided() else {
                return;
            };
            let waiter: Waiter = self.waiters.remove(0);
            if waiter
                .reply
                .send(Reply::Undecided {
                    event: Some(event.clone()),
                })
                .is_err()
            {
                self.core.undecided.insert(0, event);
            }
        }
    }
    /// What:
    ///     `ensure_watcher` replaces the folder watcher when current rules change their watch roots.
    /// Why:
    ///     The service watches only folders its rules need and retries failed roots later.
    ///
    /// In TS you'd write (pseudocode):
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
