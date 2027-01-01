//! What:
//!     Taking refusals off today's list that happened before the person allowed what was refused.
//! Why:
//!     `wfwc` lists them under "because nothing allows them yet",
//!     which is untrue for a program allowed since.
//!     A refusal that happens after the allow stays listed,
//!     because then another rule of Windows still stops the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function forgetRefusalsFromBefore(allowed: Rule, now: number, boot: number): void
//! export function isRefusalFromBeforeAnAllow(entry: StoppedEntry, now: number, boot: number, fromLog: boolean): boolean
//! ```

/// What:
///     `crate::core::ServiceCore` holds today's refusals,
///     the stored decisions and the last change.
/// Why:
///     Both methods here compare the refusals with the decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::UndoAction` is what the last change did,
///     with the decision it added.
/// Why:
///     It names the allow a refusal may have crossed on its way here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoAction } from './data.ts';
/// ```
use crate::data::UndoAction;
/// What:
///     `decisions_about_running_program` finds the decisions that fit a program,
///     also when it sits behind a link.
/// Why:
///     A folder decision or a followed update has to count exactly as it does for the rules in Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decisionsAboutRunningProgram } from './decisions_about_a_running_program.ts';
/// ```
use crate::decisions_about_a_running_program::decisions_about_running_program;
/// What:
///     `outgoing_limit_covers` says whether a decision for one port or address fits a refusal,
///     and `port_protocol_matches` compares TCP and UDP.
/// Why:
///     Allowing a program for one port says nothing about its refusals on the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outgoingLimitCovers, portProtocolMatches } from './refusals_questions.ts';
/// ```
use crate::refusals_questions::{
    outgoing_limit_covers,
    port_protocol_matches,
};
/// What:
///     `Action` tells allows from blocks,
///     `Direction` tells going out from visitors,
///     and `Rule` and `Target` are one decision and what it is about.
/// Why:
///     Only an allow takes refusals off the list,
///     and one for a port is about visitors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Rule, Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Rule,
    Target,
};
/// What:
///     `wfwc_service_messages::StoppedEntry` is one line of today's list.
/// Why:
///     The methods here decide which of these lines stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoppedEntry } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::StoppedEntry;

/// What:
///     `LATE_REFUSAL_SECONDS` is how long after an allow a refusal may still be one from before it.
/// Why:
///     Windows reports a refusal 1005 to 1364 ms after it happened
///     (twelve tries on Windows Server 2025 on 2026-12-22),
///     and putting the new rule in place takes a moment as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LATE_REFUSAL_SECONDS = 5;
/// ```
pub(crate) const LATE_REFUSAL_SECONDS: i64 = 5;

/// What:
///     `allow_covers` says whether `decisions` allow what this line of the list was refused.
/// Why:
///     Only then does the line stop being true once a decision is made.
///     All decisions are asked at once,
///     because finding the places of a program goes through every program that is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowCovers(core: ServiceCore, decisions: Rule[], entry: StoppedEntry, now: number, boot: number): boolean
/// ```
fn allow_covers(
    core: &ServiceCore,
    decisions: &[Rule],
    entry: &StoppedEntry,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> bool {
    if entry.direction == Direction::Incoming {
        // Allowing a program lets it out; only an opened port lets visitors in.
        return decisions.iter().any(|rule| {
            let opened: bool = match &rule.target {
                Target::Port {
                    port,
                    protocol,
                } => *port == entry.port && port_protocol_matches(*protocol, entry.protocol),
                _ => false,
            };
            return opened
                && rule.action == Action::Allow
                && rule.is_active(now_unix_seconds, current_boot_id);
        });
    }
    let fitting: Vec<&Rule> = decisions_about_running_program(
        core,
        decisions,
        &entry.program,
        now_unix_seconds,
        current_boot_id,
    );
    for found in fitting {
        if found.action == Action::Allow && outgoing_limit_covers(found, entry) {
            return true;
        }
    }
    return false;
}

/// What:
///     `without_opened_port` takes an opened port off a line about visitors,
///     and returns `None` when no port is left on it.
/// Why:
///     One line lists all ports visitors were refused on,
///     so opening one of them must not hide the others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutOpenedPort(entry: StoppedEntry, allowed: Rule): StoppedEntry | undefined
/// ```
fn without_opened_port(
    entry: &StoppedEntry,
    allowed: &Rule,
) -> Option<StoppedEntry> {
    let Target::Port {
        port: opened,
        protocol,
    } = &allowed.target
    else {
        return Some(entry.clone());
    };
    if !port_protocol_matches(*protocol, entry.protocol) {
        return Some(entry.clone());
    }
    let mut left: StoppedEntry = entry.clone();
    left.ports.retain(|port| return port != opened);
    if left.port == *opened {
        // The line shows its first port, so another one takes the place of the opened one.
        left.port = *left.ports.first()?;
    }
    return Some(left);
}

/// The refusals of `ServiceCore` that an allow has overtaken.
impl ServiceCore {
    /// What:
    ///     `forget_refusals_from_before` takes off today's list what the decision just made allows.
    /// Why:
    ///     Everything on the list happened before that decision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetRefusalsFromBefore(allowed: Rule, now: number, boot: number): void
    /// ```
    pub(crate) fn forget_refusals_from_before(
        &mut self,
        allowed: &Rule,
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) {
        if allowed.action != Action::Allow {
            return;
        }
        let mut kept: Vec<StoppedEntry> = Vec::new();
        for entry in &self.data.stopped.entries {
            if entry.direction == Direction::Incoming {
                if let Some(left) = without_opened_port(entry, allowed) {
                    kept.push(left);
                }
                continue;
            }
            // The one new decision is lent as a list of one.
            let made: &[Rule] = std::slice::from_ref(allowed);
            if !allow_covers(self, made, entry, now_unix_seconds, current_boot_id) {
                kept.push(entry.clone());
            }
        }
        self.data.stopped.entries = kept;
    }

    /// What:
    ///     `is_refusal_from_before_an_allow` says whether a refusal that arrives now happened before an allow.
    /// Why:
    ///     Windows reports a refusal a moment late,
    ///     and at its start the service reads the refusals of the whole day again,
    ///     so a program allowed at noon would come back on the list with every restart.
    ///     From the log nobody can tell whether the refusal was before the allow,
    ///     so such a line is left out:
    ///     a program that is still stopped is refused again and listed then.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isRefusalFromBeforeAnAllow(entry: StoppedEntry, now: number, boot: number, fromLog: boolean): boolean
    /// ```
    pub(crate) fn is_refusal_from_before_an_allow(
        &self,
        entry: &StoppedEntry,
        now_unix_seconds: i64,
        current_boot_id: u32,
        from_log: bool,
    ) -> bool {
        if from_log {
            return allow_covers(
                self,
                self.data.rules.as_slice(),
                entry,
                now_unix_seconds,
                current_boot_id,
            );
        }
        let Some(last_change) = &self.data.undo else {
            return false;
        };
        let age: i64 = now_unix_seconds.saturating_sub(last_change.made_at_unix_seconds);
        if age > LATE_REFUSAL_SECONDS {
            return false;
        }
        // `match` finds the decision the last change added; the other changes added none.
        let added: &Rule = match &last_change.action {
            UndoAction::RulesEdit {
                added: Some(rule),
                ..
            } => rule,
            UndoAction::OpenPort {
                added: rule,
                ..
            }
            | UndoAction::AnswerWithRestoredOtherRules {
                added: rule,
                ..
            } => rule,
            _ => return false,
        };
        // `std::slice::from_ref` lends the one decision as a list of one, without copying it.
        return allow_covers(
            self,
            std::slice::from_ref(added),
            entry,
            now_unix_seconds,
            current_boot_id,
        );
    }
}

/// What:
///     `mod tests` declares the tests of this file.
/// Why:
///     They decide by the clock and by the kind of refusal,
///     which needs no Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `refusals_before_an_allow_tests.ts` beside `refusals_before_an_allow.ts`.
/// ```
#[cfg(test)]
#[path = "refusals_before_an_allow_tests.rs"]
mod tests;
