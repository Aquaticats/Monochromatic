//! What:
//!     The worker that reads today's recent Security 5157 refusals and the refusal context.
//! Why:
//!     Reading up to a thousand event log entries can take longer than the client wait,
//!     so it runs off the state thread while the service answers with what it knows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function spawnRecentRefusalSeed(sender: Sender<RuntimeEvent>, bootId: number): void
//! ```

/// What:
///     `Sender` sends the worker's finished reading to the runtime event queue.
/// Why:
///     The runtime thread merges the rows into its state after the slow read ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sender } from 'std::sync::mpsc';
/// ```
use std::sync::mpsc::Sender;
/// What:
///     `std::thread` starts the recent-refusal worker.
/// Why:
///     The state thread must not wait for the Security log query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Worker thread for slow event-log reading.
/// ```
use std::thread;
/// What:
///     `Duration` bounds the initial refusal read to the start of today.
/// Why:
///     Recent refusals are read back only to the start of today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Duration for the refusal query window.
/// ```
use std::time::Duration;

/// What:
///     `crate::core::ServiceCore` is cloned so the slow checks run off the state thread.
/// Why:
///     The worker classifies each log refusal without touching the live core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from '../core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::refusal_log_time::log_connections_before` filters refusals newer than the live watch start.
/// Why:
///     Each refusal is counted once,
///     either live or from the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { logConnectionsBefore } from '../refusal_log_time.ts';
/// ```
use crate::refusal_log_time::log_connections_before;
/// What:
///     `crate::win::runtime::RuntimeEvent` is the event the finished read is sent on.
/// Why:
///     The runtime thread owns the state and applies the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuntimeEvent } from './runtime.ts';
/// ```
use crate::win::runtime::RuntimeEvent;
/// What:
///     `crate::win::runtime_activity::{ RECENT_REFUSAL_LIMIT }` bounds how many events are read.
/// Why:
///     A busy machine can have many refused connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RECENT_REFUSAL_LIMIT } from './runtime_activity.ts';
/// ```
use crate::win::runtime_activity::RECENT_REFUSAL_LIMIT;
/// What:
///     `crate::win::runtime_files` gives the local day and its elapsed seconds.
/// Why:
///     The read covers today's refusals only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtimeFiles from './runtime_files.ts';
/// ```
use crate::win::runtime_files;
/// What:
///     `crate::win::runtime_refusal_rules::current_refusal_context` reads Windows' outbound and network state.
/// Why:
///     Seeded rows are recorded with the same Windows context as live refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { currentRefusalContext } from './runtime_refusal_rules.ts';
/// ```
use crate::win::runtime_refusal_rules::current_refusal_context;
/// What:
///     `now_unix_seconds` and `recent_refused_connections` read the clock and Security event 5157.
/// Why:
///     The worker reads the slow Windows values off the state thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nowUnixSeconds, recentRefusedConnections } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    now_unix_seconds,
    recent_refused_connections,
};

/// What:
///     `spawn_recent_refusal_seed` starts the worker that reads today's recent refusals.
/// Why:
///     The runtime answers clients while up to a thousand event log entries are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnRecentRefusalSeed(sender: Sender<RuntimeEvent>, bootId: number): void {
///   thread.spawn(() => sender.send(RuntimeEvent.RecentRefusalsLoaded(loadRecent())));
/// }
/// ```
pub(crate) fn spawn_recent_refusal_seed(
    sender: Sender<RuntimeEvent>,
    mut worker_core: ServiceCore,
    boot_id: u32,
    watch_started_unix: i64,
) {
    let _worker = thread::spawn(move || {
        let day: String = runtime_files::now_local_day();
        let context = current_refusal_context().ok();
        let within: Duration =
            Duration::from_secs(runtime_files::seconds_since_local_midnight().max(60));
        let recent = recent_refused_connections(within, RECENT_REFUSAL_LIMIT);
        // `now` is the moment the worker finished preparing rows for the main-thread recheck.
        let now: i64 = now_unix_seconds().unwrap_or(0);
        // `entries` is the prepared rows, or the event log failure text.
        let entries: Result<Vec<wfwc_service_messages::StoppedEntry>, String> = match recent {
            Ok(list) => {
                if let Some(value) = &context {
                    worker_core.refusal.context = value.clone();
                }
                let mut prepared: Vec<wfwc_service_messages::StoppedEntry> = Vec::new();
                let older = log_connections_before(list.as_slice(), watch_started_unix);
                if worker_core.data.stopped.day != day
                    || worker_core.data.stopped.entries.is_empty()
                {
                    for connection in &older {
                        if let Some(entry) =
                            worker_core.classify_log_refusal(connection, day.as_str(), now, boot_id)
                        {
                            prepared.push(entry);
                        }
                    }
                }
                Ok(prepared)
            }
            Err(error) => Err(error.to_string()),
        };
        let _ = sender.send(RuntimeEvent::RecentRefusalsLoaded {
            day,
            context,
            entries,
            now,
        });
    });
}

/// What:
///     The recent-refusal merge method of Runtime.
/// Why:
///     It lives beside the worker under the repository line limit.
impl crate::win::runtime::Runtime {
    /// What:
    ///     `record_recent_refusals` adds today's recent Security 5157 events at start.
    /// Why:
    ///     A refusal that happened before the service started still appears in today's list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordRecentRefusals(): void
    /// ```
    pub(crate) fn apply_recent_refusals(
        &mut self,
        day: String,
        context: Option<crate::refusal_cause::RefusalContext>,
        entries: Result<Vec<wfwc_service_messages::StoppedEntry>, String>,
        now: i64,
    ) -> Result<(), String> {
        // `prepared` keeps a failed read retryable on the next tick.
        let prepared = match entries {
            Ok(value) => {
                self.refusal_seed.finish(true);
                value
            }
            Err(error) => {
                self.refusal_seed.finish(false);
                // `Err` carries the event log failure text to trouble reporting.
                return Err(error);
            }
        };
        if let Some(value) = context {
            self.core.refusal.context = value;
        }
        for entry in prepared {
            let _ = self
                .core
                .accept_log_entry(day.as_str(), entry, now, self.boot_id);
        }
        self.dirty = true;
        return Ok(());
    }
}
