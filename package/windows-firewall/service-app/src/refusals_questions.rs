//! What:
//!     Whether an answer hides a refusal and whether a refusal may open a question.
//! Why:
//!     These pure rules live in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function entryIsExplained(...): boolean
//! ```

/// What:
///     `crate::core::ServiceCore` is the core state holding answers and present files.
/// Why:
///     Explanation and questions read active answers from the core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::decisions_about_a_running_program::decisions_about_running_program` finds the answers
///     about a program,
///     also when it sits behind a link.
/// Why:
///     A refusal names the program by its real path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decisionsAboutRunningProgram } from './decisions_about_a_running_program.ts';
/// ```
use crate::decisions_about_a_running_program::decisions_about_running_program;
/// What:
///     `wfwc_rule_core::{ Action, Limit, Target }` are the parts of a stored answer.
/// Why:
///     Only our own blocking answer covering the port or address hides a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Limit, Target } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Action,
    Limit,
    Target,
};
/// What:
///     `wfwc_service_messages::{ DecidedBy, RefusalProtocol, StoppedEntry }` are the refusal values
///     and who made an answer.
/// Why:
///     The rules compare stopped entries and protocols,
///     and a block that nobody decided is told apart from a person's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecidedBy, RefusalProtocol, StoppedEntry } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    DecidedBy,
    RefusalProtocol,
    StoppedEntry,
};

/// What:
///     `stays_off_the_list` says whether plain `wfwc` leaves this stopped row out.
///     It does for what a person has blocked,
///     and for visitors that knock without a port.
/// Why:
///     Somebody who blocked a program knows why it is stopped.
///     A block that came because nobody answered explains nothing to them,
///     so that program stays listed with a number to allow it.
///     A ping has no port,
///     so nothing in `wfwc` could let it in,
///     and a VPN sends one every few seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function staysOffTheList(core: ServiceCore, entry: StoppedEntry, now: number, boot: number): boolean
/// ```
pub(crate) fn stays_off_the_list(
    core: &ServiceCore,
    entry: &StoppedEntry,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> bool {
    let has_a_port: bool = matches!(entry.protocol, RefusalProtocol::Tcp | RefusalProtocol::Udp);
    if entry.direction == wfwc_rule_core::Direction::Incoming && !has_a_port {
        return true;
    }
    return what_blocks(core, entry, now_unix_seconds, current_boot_id) == Some(DecidedBy::Person);
}

/// What:
///     `what_blocks` says who blocked what this stopped row is about:
///     a person,
///     the end of a question nobody answered,
///     or `None` when no answer blocks it.
///     With both kinds the person's counts.
/// Why:
///     The list,
///     the question that is open and the note under a program each need another part of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatBlocks(core: ServiceCore, entry: StoppedEntry, now: number, boot: number): DecidedBy | undefined
/// ```
pub(crate) fn what_blocks(
    core: &ServiceCore,
    entry: &StoppedEntry,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> Option<DecidedBy> {
    let incoming: bool = entry.direction == wfwc_rule_core::Direction::Incoming;
    if incoming {
        for rule in &core.data.rules {
            // Only a person decides about a port; nobody is ever asked about one.
            if rule.action == Action::Block
                && rule.is_active(now_unix_seconds, current_boot_id)
                && let Target::Port {
                    port,
                    protocol,
                } = &rule.target
                && *port == entry.port
                && port_protocol_matches(*protocol, entry.protocol)
            {
                return Some(DecidedBy::Person);
            }
        }
    }
    let answers = decisions_about_running_program(
        core,
        core.data.rules.as_slice(),
        &entry.program,
        now_unix_seconds,
        current_boot_id,
    );
    let mut nobody_answered: bool = false;
    for rule in answers {
        let covers: bool = if incoming {
            incoming_program_block_covers(rule)
        } else {
            outgoing_limit_covers(rule, entry)
        };
        if rule.action != Action::Block || !covers {
            continue;
        }
        if core.data.countdown_rule_ids.contains(&rule.id) {
            nobody_answered = true;
        } else {
            return Some(DecidedBy::Person);
        }
    }
    // `then_some` gives the value for `true` and `None` for `false`.
    return nobody_answered.then_some(DecidedBy::Countdown);
}
/// What:
///     `incoming_program_block_covers` says whether a block answer also stops visitors to its program.
/// Why:
///     Only an unlimited block makes an incoming Windows rule;
///     limited blocks stay outgoing-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function incomingProgramBlockCovers(rule: Rule): boolean
/// ```
fn incoming_program_block_covers(rule: &wfwc_rule_core::Rule) -> bool {
    return match &rule.target {
        Target::Program {
            limit,
            ..
        } => limit.is_none(),
        Target::Folder {
            ..
        } => true,
        Target::Port {
            ..
        } => false,
    };
}

/// What:
///     `outgoing_limit_covers` says whether one block answer's limit covers a refusal's port or address.
/// Why:
///     A block limited to port 443 must not hide a refusal on port 80.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outgoingLimitCovers(rule: Rule, entry: StoppedEntry): boolean
/// ```
pub(crate) fn outgoing_limit_covers(
    rule: &wfwc_rule_core::Rule,
    entry: &StoppedEntry,
) -> bool {
    let Target::Program {
        limit,
        ..
    } = &rule.target
    else {
        return true;
    };
    let Some(narrowed) = limit else {
        return true;
    };
    return match narrowed {
        Limit::Port {
            port,
        } => port.port == entry.port && port_protocol_matches(port.protocol, entry.protocol),
        Limit::Address {
            address,
        } => address.eq_ignore_ascii_case(entry.remote_address.as_str()),
    };
}
/// What:
///     `question_allowed` says whether a refusal may open a question for the person.
/// Why:
///     Only an outgoing refusal with no answer covering this program,
///     port and address asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function questionAllowed(core: ServiceCore, entry: StoppedEntry, now: number, boot: number): boolean
/// ```
pub(crate) fn question_allowed(
    core: &ServiceCore,
    entry: &StoppedEntry,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> bool {
    if entry.direction != wfwc_rule_core::Direction::Outgoing {
        return false;
    }
    if !matches!(entry.protocol, RefusalProtocol::Tcp | RefusalProtocol::Udp) {
        return false;
    }
    let answers = decisions_about_running_program(
        core,
        core.data.rules.as_slice(),
        &entry.program,
        now_unix_seconds,
        current_boot_id,
    );
    for rule in answers {
        if outgoing_limit_covers(rule, entry) {
            return false;
        }
    }
    return true;
}
/// What:
///     `question_is_quiet` says whether the same program and destination recently failed to ask.
/// Why:
///     A failed window must not start an endless row for one hammering program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function questionIsQuiet(core: ServiceCore, event: UndecidedEvent, now: number): boolean
/// ```
pub(crate) fn question_is_quiet(
    core: &ServiceCore,
    event: &wfwc_service_messages::UndecidedEvent,
    now_unix_seconds: i64,
) -> bool {
    let wanted: crate::popup_types::QuestionKey = crate::popup_types::question_key(event);
    for quiet in &core.quiet_questions {
        if quiet.key == wanted && now_unix_seconds < quiet.until_unix_seconds {
            return true;
        }
    }
    return false;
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
pub(crate) fn port_protocol_matches(
    stored: wfwc_rule_core::PortProtocol,
    refused: RefusalProtocol,
) -> bool {
    return matches!(
        (stored, refused),
        (wfwc_rule_core::PortProtocol::Tcp, RefusalProtocol::Tcp)
            | (wfwc_rule_core::PortProtocol::Udp, RefusalProtocol::Udp)
    );
}
