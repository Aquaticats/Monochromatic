//! What:
//!     Preparing and merging stopped rows from recent Security event 5157 refusals.
//! Why:
//!     Slow checks run on a worker and the runtime thread only merges prepared rows quickly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export {}
//! ```

/// What:
///     `crate::core::ServiceCore` is the decision state these methods extend.
/// Why:
///     Prepared log rows attach to the same core the runtime uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::refusal_cause::classify_connection` names the rule or nothing-allow cause of a refusal.
/// Why:
///     A prepared row records a named blocking rule quickly on the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifyConnection } from './refusal_cause.ts';
/// ```
use crate::refusal_cause::classify_connection;
/// What:
///     `crate::refusals::{ MAX_STOPPED_ENTRIES, MAX_STOPPED_PORTS, stopped_entry_from_connection }` build one stopped row.
/// Why:
///     The prepared row has the same shape and list limits as a live refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_STOPPED_ENTRIES, MAX_STOPPED_PORTS, stoppedEntryFromConnection } from './refusals.ts';
/// ```
use crate::refusals::{
    MAX_STOPPED_ENTRIES,
    MAX_STOPPED_PORTS,
    stopped_entry_from_connection,
};
/// What:
///     `crate::refusals_questions::entry_is_explained` hides refusals an answer already covers.
/// Why:
///     Prepared log rows skip explained refusals without asking the runtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entryIsExplained } from './refusals_questions.ts';
/// ```
use crate::refusals_questions::entry_is_explained;
/// What:
///     `wfwc_service_messages::{ StoppedEntry, StoppingRule }` are the stopped row and its blocking rule.
/// Why:
///     The worker returns prepared rows the runtime merges into today's list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoppedEntry, StoppingRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    StoppedEntry,
    StoppingRule,
};
/// What:
///     `wfwc_windows_access::{ BlockCause, RefusedConnection }` are one refusal and its cause.
/// Why:
///     The slow checks classify each log refusal from these Windows values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockCause, RefusedConnection } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    BlockCause,
    RefusedConnection,
};

/// What:
///     The prepared-log-refusal methods of `ServiceCore`.
/// Why:
///     They live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on ServiceCore.
/// ```
impl ServiceCore {
    /// What:
    ///     `classify_log_refusal` builds and classifies one log refusal without asking about explained answers.
    /// Why:
    ///     Only this slow work runs in the worker;
    ///     the runtime checks current answers again before merging.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function classifyLogRefusal(connection: RefusedConnection, day: string, now: number, boot: number): StoppedEntry | undefined
    /// ```
    pub fn classify_log_refusal(
        &mut self,
        connection: &RefusedConnection,
        day: &str,
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> Option<StoppedEntry> {
        self.reset_day_if_needed(day);
        // `entry` is the row built from this log connection.
        let mut entry: StoppedEntry = stopped_entry_from_connection(connection);
        // `cause` names a Windows, other-program or policy rule that stopped this refusal.
        let cause: BlockCause = classify_connection(
            connection,
            &self.refusal.context,
            self.refusal.rules.as_slice(),
            self.refusal.names.as_slice(),
        );
        if let BlockCause::Rule {
            name,
            managed,
        } = &cause
        {
            entry.blocked_by_rule = Some(StoppingRule {
                name: name.clone(),
                managed: *managed,
            });
        }
        let _ = (now_unix_seconds, current_boot_id);
        return Some(entry);
    }

    /// What:
    ///     `accept_log_entry` checks one prepared row against current answers and merges it.
    /// Why:
    ///     An answer made while the worker ran must keep its program off the stopped list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function acceptLogEntry(day: string, entry: StoppedEntry, now: number, boot: number): boolean
    /// ```
    pub fn accept_log_entry(
        &mut self,
        day: &str,
        entry: StoppedEntry,
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> bool {
        if entry_is_explained(self, &entry, now_unix_seconds, current_boot_id)
            || self.is_refusal_from_before_an_allow(&entry, now_unix_seconds, current_boot_id, true)
        {
            // `false` says a current answer explains this refusal, so it is not added.
            return false;
        }
        self.merge_stopped_entry(day, entry);
        return true;
    }

    /// What:
    ///     `prepare_log_refusal` performs the slow checks for one log refusal without touching the stopped list.
    /// Why:
    ///     A worker can prepare many entries on a clone of the core while the runtime answers clients.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function prepareLogRefusal(connection: RefusedConnection, day: string, now: number, boot: number): StoppedEntry | undefined
    /// ```
    pub fn prepare_log_refusal(
        &mut self,
        connection: &RefusedConnection,
        day: &str,
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> Option<StoppedEntry> {
        self.reset_day_if_needed(day);
        // `entry` is the row built from this log connection.
        let mut entry: StoppedEntry = stopped_entry_from_connection(connection);
        if entry_is_explained(self, &entry, now_unix_seconds, current_boot_id)
            || self.is_refusal_from_before_an_allow(&entry, now_unix_seconds, current_boot_id, true)
        {
            // `None` hides a refusal that an answer already explains.
            return None;
        }
        // `cause` names a Windows, other-program or policy rule that stopped this refusal.
        let cause: BlockCause = classify_connection(
            connection,
            &self.refusal.context,
            self.refusal.rules.as_slice(),
            self.refusal.names.as_slice(),
        );
        if let BlockCause::Rule {
            name,
            managed,
        } = &cause
        {
            entry.blocked_by_rule = Some(StoppingRule {
                name: name.clone(),
                managed: *managed,
            });
        }
        // `Some(entry)` hands the prepared row to the fast merge.
        return Some(entry);
    }

    /// What:
    ///     `merge_stopped_entry` adds or counts one prepared stopped row quickly.
    /// Why:
    ///     The runtime thread merges worker-prepared rows without repeating slow checks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function mergeStoppedEntry(day: string, entry: StoppedEntry): boolean
    /// ```
    pub fn merge_stopped_entry(
        &mut self,
        day: &str,
        entry: StoppedEntry,
    ) {
        self.reset_day_if_needed(day);
        for existing in &mut self.data.stopped.entries {
            let same: bool = existing.program == entry.program
                && existing.direction == entry.direction
                && existing.protocol == entry.protocol
                && (entry.direction == wfwc_rule_core::Direction::Incoming
                    || existing.port == entry.port);
            if same {
                existing.refused_count = existing.refused_count.saturating_add(1);
                if entry.last_time >= existing.last_time {
                    existing.last_time = entry.last_time.clone();
                    existing.remote_address = entry.remote_address.clone();
                    existing.blocked_by_rule = entry.blocked_by_rule.clone();
                }
                if entry.direction == wfwc_rule_core::Direction::Incoming
                    && !existing.ports.contains(&entry.port)
                {
                    if existing.ports.len() < MAX_STOPPED_PORTS {
                        existing.ports.push(entry.port);
                    } else {
                        existing.ports_truncated = true;
                    }
                }
                return;
            }
        }
        if self.data.stopped.entries.len() < MAX_STOPPED_ENTRIES {
            self.data.stopped.entries.push(entry);
        } else {
            self.data.stopped.left_out_count = self.data.stopped.left_out_count.saturating_add(1);
        }
    }
}
