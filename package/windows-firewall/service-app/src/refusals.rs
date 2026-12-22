//! What:
//!     Recording refused connections into today's counted list,
//!     hidden when an answer already explains them,
//!     and queueing undecided refusals for the pop-up.
//! Why:
//!     A program that hammers costs one entry rather than memory,
//!     and only a refusal nobody decided on needs a question.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function recordRefusal(core: ServiceCore, connection: RefusedConnection, day: string, now: number, boot: number): RefusalOutcome
//! ```

/// What:
///     `crate::core::ServiceCore` is the service decision state this module updates.
/// Why:
///     Refusal handling changes the stored stopped list and transient undecided queue together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::StoppedState` is today's stored stopped list.
/// Why:
///     A date change starts a fresh stopped list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoppedState } from './data.ts';
/// ```
use crate::data::StoppedState;
/// What:
///     `wfwc_rule_core::{ Expiry, Rule, Target, answers_for_file, remove_ended }` decide active answers and expiry.
/// Why:
///     A refusal is explained by an active answer that covers its program or port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, Rule, Target, answersForFile, removeEnded } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Target,
    answers_for_file,
    remove_ended,
};
/// What:
///     `wfwc_service_messages::{ Direction, PortProtocol, RefusalProtocol, StoppedEntry, UndecidedEvent }`
///     are the message values the stopped list and pop-up queue hold.
/// Why:
///     Replies and undecided waits carry these exact values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction, PortProtocol, RefusalProtocol, StoppedEntry, UndecidedEvent } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    RefusalProtocol,
    StoppedEntry,
    UndecidedEvent,
};
/// What:
///     `wfwc_windows_access::{ ConnectionProtocol, RefusedConnection }` is one refusal read from the event log.
/// Why:
///     The service records each new refusal as a counted stopped entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectionProtocol, RefusedConnection } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    ConnectionProtocol,
    RefusedConnection,
};

/// What:
///     `RefusalOutcome` says what recording one refusal did.
///     Its sibling is a bare bool,
///     which would not distinguish a refusal hidden by an answer from a repeated one.
/// Why:
///     The runtime wakes a waiting pop-up only when a new undecided program was queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusalOutcome = 'explained' | 'known' | 'queued';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusalOutcome {
    /// An active answer already covers this refusal.
    Explained,
    /// The program was already listed or queued.
    Known,
    /// A new undecided refusal was queued for the pop-up.
    Queued,
}

/// What:
///     `protocol_from_connection` maps one event-log protocol to the message protocol value.
/// Why:
///     Stopped entries and undecided events use the serializable message value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolFromConnection(protocol: ConnectionProtocol): RefusalProtocol
/// ```
fn protocol_from_connection(protocol: ConnectionProtocol) -> RefusalProtocol {
    return match protocol {
        ConnectionProtocol::Tcp => RefusalProtocol::Tcp,
        ConnectionProtocol::Udp => RefusalProtocol::Udp,
        ConnectionProtocol::Other(number) => RefusalProtocol::Other(number),
    };
}

/// What:
///     `stopped_entry_from_connection` turns one refused connection into one counted row value.
/// Why:
///     The stopped list counts per program,
///     direction and port,
///     naming the destination port for outgoing traffic and this PC's port for incoming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stoppedEntryFromConnection(connection: RefusedConnection): StoppedEntry
/// ```
pub fn stopped_entry_from_connection(connection: &RefusedConnection) -> StoppedEntry {
    // `match` picks this PC's port for incoming and the other side's for outgoing.
    let port: u16 = match connection.direction {
        wfwc_rule_core::Direction::Outgoing => connection.remote_port,
        wfwc_rule_core::Direction::Incoming => connection.local_port,
    };
    return StoppedEntry {
        program: wfwc_rule_core::WindowsPath::new(connection.program.as_str()),
        direction: connection.direction,
        port,
        protocol: protocol_from_connection(connection.protocol),
        refused_count: 1,
        last_time: connection.time.clone(),
        remote_address: connection.remote_address.clone(),
    };
}

/// What:
///     `entry_is_explained` says whether an active stored answer already covers one stopped row.
/// Why:
///     Refusals that an answer already explains are not listed and not asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryIsExplained(core: ServiceCore, entry: StoppedEntry, now: number, boot: number): boolean
/// ```
fn entry_is_explained(
    core: &ServiceCore,
    entry: &StoppedEntry,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> bool {
    match entry.direction {
        wfwc_rule_core::Direction::Outgoing => {
            let signer: Option<String> = core.signer_for_present(&entry.program);
            let answers = answers_for_file(
                core.data.rules.as_slice(),
                &entry.program,
                signer.as_deref(),
                now_unix_seconds,
                current_boot_id,
            );
            return !answers.is_empty();
        }
        wfwc_rule_core::Direction::Incoming => {
            for rule in &core.data.rules {
                if !rule.is_active(now_unix_seconds, current_boot_id) {
                    continue;
                }
                if let Target::Port {
                    port,
                    protocol,
                } = &rule.target
                    && *port == entry.port
                    && port_protocol_matches(*protocol, entry.protocol)
                {
                    return true;
                }
            }
            return false;
        }
    }
}

/// What:
///     `port_protocol_matches` compares a stored port protocol with a refused protocol.
/// Why:
///     An incoming port answer explains only a refusal on the same protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portProtocolMatches(stored: PortProtocol, refused: RefusalProtocol): boolean
/// ```
fn port_protocol_matches(
    stored: wfwc_rule_core::PortProtocol,
    refused: RefusalProtocol,
) -> bool {
    return matches!(
        (stored, refused),
        (wfwc_rule_core::PortProtocol::Tcp, RefusalProtocol::Tcp)
            | (wfwc_rule_core::PortProtocol::Udp, RefusalProtocol::Udp)
    );
}

/// What:
///     `remove_ended_rules` deletes stored answers whose time passed or whose restart is another boot.
/// Why:
///     Answers that ended stop existing in the list also while the PC slept and after a restart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeEndedRules(core: ServiceCore, now: number, boot: number): boolean
/// ```
pub fn remove_ended_rules(
    core: &mut ServiceCore,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> bool {
    let before: usize = core.data.rules.len();
    remove_ended(&mut core.data.rules, now_unix_seconds, current_boot_id);
    return core.data.rules.len() != before;
}

/// The refusal recording,
/// pruning,
/// expiry and undecided queue operations of the core.
impl ServiceCore {
    /// What:
    ///     `reset_day_if_needed` empties the stopped list when the local date changes.
    /// Why:
    ///     The stopped list covers today only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resetDayIfNeeded(day: string): void
    /// ```
    pub fn reset_day_if_needed(
        &mut self,
        day: &str,
    ) {
        if self.data.stopped.day == day {
            return;
        }
        self.data.stopped = StoppedState {
            day: day.to_string(),
            entries: Vec::new(),
        };
    }

    /// What:
    ///     `record_refusal` records one refused connection,
    ///     hiding it when an answer explains it and queueing a new undecided one.
    /// Why:
    ///     The service turns each event 5157 into today's counted list and the pop-up's question.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordRefusal(connection: RefusedConnection, day: string, now: number, boot: number): RefusalOutcome
    /// ```
    pub fn record_refusal(
        &mut self,
        connection: &RefusedConnection,
        day: &str,
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> RefusalOutcome {
        self.reset_day_if_needed(day);
        let entry: StoppedEntry = stopped_entry_from_connection(connection);
        if entry_is_explained(self, &entry, now_unix_seconds, current_boot_id) {
            return RefusalOutcome::Explained;
        }
        let mut found: bool = false;
        for existing in &mut self.data.stopped.entries {
            let same: bool = existing.program == entry.program
                && existing.direction == entry.direction
                && existing.port == entry.port;
            if same {
                existing.refused_count = existing.refused_count.saturating_add(1);
                existing.last_time = entry.last_time.clone();
                existing.remote_address = entry.remote_address.clone();
                existing.protocol = entry.protocol;
                found = true;
                break;
            }
        }
        if !found {
            self.data.stopped.entries.push(entry.clone());
        }
        let undecided: UndecidedEvent = UndecidedEvent {
            program: entry.program.clone(),
            direction: entry.direction,
            port: entry.port,
            protocol: entry.protocol,
            remote_address: entry.remote_address.clone(),
            time: entry.last_time.clone(),
        };
        if self.queue_undecided(undecided) {
            return RefusalOutcome::Queued;
        }
        return RefusalOutcome::Known;
    }

    /// What:
    ///     `queue_undecided` adds one undecided event once per program,
    ///     direction and port.
    /// Why:
    ///     A hammering program stays one queued question,
    ///     not unbounded memory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// queueUndecided(event: UndecidedEvent): boolean
    /// ```
    pub fn queue_undecided(
        &mut self,
        event: UndecidedEvent,
    ) -> bool {
        for existing in &self.undecided {
            let same: bool = existing.program == event.program
                && existing.direction == event.direction
                && existing.port == event.port;
            if same {
                return false;
            }
        }
        self.undecided.push(event);
        return true;
    }

    /// What:
    ///     `take_undecided` removes and returns the oldest queued undecided refusal.
    /// Why:
    ///     A waiting pop-up reader receives one question at a time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeUndecided(): UndecidedEvent | undefined
    /// ```
    pub fn take_undecided(&mut self) -> Option<UndecidedEvent> {
        if self.undecided.is_empty() {
            return None;
        }
        // `remove(0)` shifts the queue and returns the oldest event.
        return Some(self.undecided.remove(0));
    }

    /// What:
    ///     `prune_explained` removes stopped rows and queued events an active answer now explains.
    /// Why:
    ///     Adding an answer makes matching refusals no longer listed or asked about.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pruneExplained(now: number, boot: number): void
    /// ```
    pub fn prune_explained(
        &mut self,
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) {
        let mut kept_entries: Vec<StoppedEntry> = Vec::new();
        for entry in &self.data.stopped.entries {
            if !entry_is_explained(self, entry, now_unix_seconds, current_boot_id) {
                kept_entries.push(entry.clone());
            }
        }
        self.data.stopped.entries = kept_entries;
        let mut kept_undecided: Vec<UndecidedEvent> = Vec::new();
        for event in &self.undecided {
            let entry: StoppedEntry = StoppedEntry {
                program: event.program.clone(),
                direction: event.direction,
                port: event.port,
                protocol: event.protocol,
                refused_count: 1,
                last_time: event.time.clone(),
                remote_address: event.remote_address.clone(),
            };
            if !entry_is_explained(self, &entry, now_unix_seconds, current_boot_id) {
                kept_undecided.push(event.clone());
            }
        }
        self.undecided = kept_undecided;
    }
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the refusal and stopped-list controls in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `refusals_tests.rs` beside `refusals.rs`.
/// ```
#[cfg(test)]
#[path = "refusals_tests.rs"]
mod tests;
