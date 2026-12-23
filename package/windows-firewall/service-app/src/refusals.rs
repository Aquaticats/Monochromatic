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
///     `crate::refusal_cause::classify_connection` decides whether a Windows rule or nothing allows stopped a refusal.
/// Why:
///     A rule of Windows or another program means no question is asked and the rule is stored on the row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifyConnection } from './refusal_cause.ts';
/// ```
use crate::refusal_cause::classify_connection;
/// What:
///     `crate::refusals_questions::{ question_allowed, question_is_quiet, stays_off_the_list, what_blocks }`
///     decide what is listed and what is asked.
/// Why:
///     The refusal recorder uses these pure rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { questionAllowed, questionIsQuiet, staysOffTheList, whatBlocks } from './refusals_questions';
/// ```
use crate::refusals_questions::{
    question_allowed,
    question_is_quiet,
    stays_off_the_list,
    what_blocks,
};
/// What:
///     `wfwc_rule_core::{ Expiry, Rule, Target, answers_for_file, remove_ended }` decide active answers and expiry.
/// Why:
///     A refusal is explained by an active answer that covers its program or port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, Rule, Target, answersForFile, removeEnded } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::remove_ended;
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
///     `wfwc_windows_access::{ BlockCause, ConnectionProtocol, RefusedConnection }`
///     are one refusal read from the event log,
///     its protocol and the cause of its block.
/// Why:
///     The service records each new refusal as a counted stopped entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockCause, ConnectionProtocol, RefusedConnection } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    BlockCause,
    ConnectionProtocol,
    RefusedConnection,
};

/// What:
///     `MAX_STOPPED_ENTRIES` bounds today’s stopped list rows.
/// Why:
///     A visitor knocking on many ports must not grow the list without limit.
///
/// In TS you’d write (pseudocode):
/// ```ts
/// const MAX_STOPPED_ENTRIES = 500;
/// ```
pub const MAX_STOPPED_ENTRIES: usize = 500;
/// What:
///     `MAX_STOPPED_PORTS` bounds how many distinct ports one incoming entry keeps.
/// Why:
///     `wfwc open` needs the ports,
///     while a visitor knocking on many ports must not grow the reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_STOPPED_PORTS = 16;
/// ```
pub const MAX_STOPPED_PORTS: usize = 16;

/// What:
///     `is_never_asked_about` says whether a refused program never opens a pop-up question,
///     asking the one classifier in `wfwc_rule_core`.
/// Why:
///     `svchost.exe` and `System` are Windows itself and never get a question,
///     while an ordinary file named System or system.exe still does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNeverAskedAbout(path: string): boolean
/// ```
pub(crate) fn is_never_asked_about(path: &str) -> bool {
    // `WindowsPath::new` wraps the refused path text for the shared classifier.
    let wrapped: wfwc_rule_core::WindowsPath = wfwc_rule_core::WindowsPath::new(path);
    // The classifier in rule core owns both names, so the service keeps no spelling of its own.
    return wfwc_rule_core::is_never_asked_about(&wrapped);
}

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
    // `String` owns the path spelling Windows writes on disk, keeping the known path when the file is gone.
    let program_text: String = wfwc_windows_access::disk_case_path(connection.program.as_str());
    return StoppedEntry {
        program: wfwc_rule_core::WindowsPath::new(program_text.as_str()),
        direction: connection.direction,
        port,
        protocol: protocol_from_connection(connection.protocol),
        ports: vec![port],
        ports_truncated: false,
        refused_count: 1,
        last_time: connection.time.clone(),
        remote_address: connection.remote_address.clone(),
        blocked_by_rule: None,
        nobody_answered: false,
    };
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
    core.prune_countdown_rule_ids();
    return core.data.rules.len() != before;
}

/// The refusal recording,
/// pruning,
/// expiry and undecided queue operations of the core.
impl ServiceCore {
    /// What:
    ///     `reset_day_if_needed` empties the stopped list and the list of new programs
    ///     when the local date changes.
    /// Why:
    ///     Both lists cover today only.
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
            left_out_count: 0,
        };
        self.data.new_programs_today = Vec::new();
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
        return self.record_refusal_inner(
            connection,
            day,
            now_unix_seconds,
            current_boot_id,
            false,
        );
    }

    /// What:
    ///     `record_log_refusal` records a refusal read from the log before the service started,
    ///     counting it without asking a pop-up question.
    /// Why:
    ///     Refusals from before the start belong in today's list,
    ///     but the service must not ask about them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordLogRefusal(connection: RefusedConnection, day: string, now: number, boot: number): RefusalOutcome
    /// ```
    pub fn record_log_refusal(
        &mut self,
        connection: &RefusedConnection,
        day: &str,
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> RefusalOutcome {
        return self.record_refusal_inner(connection, day, now_unix_seconds, current_boot_id, true);
    }

    /// What:
    ///     `record_refusal_inner` counts one refusal and only asks a question for a live refusal.
    /// Why:
    ///     Log seeding and live events share counting,
    ///     hiding and newest-time rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordRefusalInner(connection, day, now, boot, fromLog): RefusalOutcome
    /// ```
    fn record_refusal_inner(
        &mut self,
        connection: &RefusedConnection,
        day: &str,
        now_unix_seconds: i64,
        current_boot_id: u32,
        from_log: bool,
    ) -> RefusalOutcome {
        self.reset_day_if_needed(day);
        let mut entry: StoppedEntry = stopped_entry_from_connection(connection);
        if stays_off_the_list(self, &entry, now_unix_seconds, current_boot_id)
            || self.is_refusal_from_before_an_allow(
                &entry,
                now_unix_seconds,
                current_boot_id,
                from_log,
            )
        {
            return RefusalOutcome::Explained;
        }
        // `classify_connection` names a Windows, other-program or policy rule that stopped this refusal.
        // After a question without an answer it was the rule of `wfwc` itself,
        // which the list says in its own words.
        let nobody_answered: bool =
            what_blocks(self, &entry, now_unix_seconds, current_boot_id).is_some();
        let cause: BlockCause = if nobody_answered {
            BlockCause::NothingAllows
        } else {
            classify_connection(
                connection,
                &self.refusal.context,
                self.refusal.rules.as_slice(),
                self.refusal.names.as_slice(),
            )
        };
        // `match` stores the blocking rule name and policy flag on the stopped row.
        match &cause {
            BlockCause::Rule {
                name,
                managed,
            } => {
                entry.blocked_by_rule = Some(wfwc_service_messages::StoppingRule {
                    name: name.clone(),
                    managed: *managed,
                });
            }
            BlockCause::NothingAllows => {}
        }
        let mut found: bool = false;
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
                found = true;
                break;
            }
        }
        if !found {
            if self.data.stopped.entries.len() < MAX_STOPPED_ENTRIES {
                self.data.stopped.entries.push(entry.clone());
            } else {
                self.data.stopped.left_out_count =
                    self.data.stopped.left_out_count.saturating_add(1);
            }
        }
        if from_log {
            return RefusalOutcome::Known;
        }
        if matches!(cause, BlockCause::Rule { .. }) {
            return RefusalOutcome::Known;
        }
        if !question_allowed(self, &entry, now_unix_seconds, current_boot_id) {
            return RefusalOutcome::Known;
        }
        let undecided: UndecidedEvent = UndecidedEvent {
            program: entry.program.clone(),
            direction: entry.direction,
            port: entry.port,
            protocol: entry.protocol,
            remote_address: entry.remote_address.clone(),
            local: wfwc_service_messages::ConnectionEnd {
                address: connection.local_address.clone(),
                port: connection.local_port,
            },
            time: entry.last_time.clone(),
        };
        if question_is_quiet(self, &undecided, now_unix_seconds) {
            return RefusalOutcome::Known;
        }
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
        if self.open_question.is_some() {
            return false;
        }
        if is_never_asked_about(event.program.as_str()) {
            return false;
        }
        self.data.last_question_number = self.data.last_question_number.saturating_add(1);
        self.open_question_number = self.data.last_question_number;
        self.open_question = Some(event);
        return true;
    }

    /// What:
    ///     `question` returns the open undecided refusal,
    ///     if one exists.
    /// Why:
    ///     The service itself will show one question at a time and nothing is queued behind it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// question(): UndecidedEvent | undefined
    /// ```
    pub fn question(&self) -> Option<&UndecidedEvent> {
        return self.open_question.as_ref();
    }

    /// What:
    ///     `close_question` clears the open question when it is answered or dismissed.
    /// Why:
    ///     While a question is open nothing else is asked;
    ///     closing it lets a later refusal ask.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// closeQuestion(): UndecidedEvent | undefined
    /// ```
    pub fn close_question(&mut self) -> Option<UndecidedEvent> {
        self.open_question_number = 0;
        self.pending_permission = None;
        return self.open_question.take();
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
            if !stays_off_the_list(self, entry, now_unix_seconds, current_boot_id) {
                kept_entries.push(entry.clone());
            }
        }
        self.data.stopped.entries = kept_entries;
        let explained_question: bool = match &self.open_question {
            Some(event) => {
                let entry: StoppedEntry = StoppedEntry {
                    program: event.program.clone(),
                    direction: event.direction,
                    port: event.port,
                    protocol: event.protocol,
                    ports: vec![event.port],
                    ports_truncated: false,
                    refused_count: 1,
                    last_time: event.time.clone(),
                    remote_address: event.remote_address.clone(),
                    blocked_by_rule: None,
                    nobody_answered: false,
                };
                // A block that nobody decided ends the question as well.
                what_blocks(self, &entry, now_unix_seconds, current_boot_id).is_some()
            }
            None => false,
        };
        if explained_question {
            self.open_question = None;
            self.open_question_number = 0;
            self.pending_permission = None;
        }
    }
}

/// What:
///     `mod tests` declares the sidecar test file `refusals_tests.rs` beside `refusals.rs`,
///     where the refusal and stopped-list controls live.
/// Why:
///     The refusal and stopped-list checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `refusals_tests.rs` beside `refusals.rs`.
/// ```
#[cfg(test)]
#[path = "refusals_tests.rs"]
mod tests;
