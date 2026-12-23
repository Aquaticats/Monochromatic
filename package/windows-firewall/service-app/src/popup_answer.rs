//! What:
//!     Reading and checking the one JSON answer line the pop-up writes,
//!     and turning it into the stored answer it asks for.
//! Why:
//!     The answer crosses a process boundary,
//!     so its size,
//!     shape and match with the question asked are checked like anything from outside.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PopupAnswer = { decision: 'allow' | 'block'; duration: DurationOption; scope: Scope; answered_by: AnsweredBy };
//! function parseAnswerLine(line: string): PopupAnswer // throws PopupAnswerError
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` turn the answer into JSON and build it back.
/// Why:
///     The line comes as JSON and tests round-trip the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse and JSON.stringify with these field names.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `serde_json::Value` checks the JSON object's exact keys before typed parsing.
/// Why:
///     Unknown fields inside a scope object must be refused too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value: unknown = JSON.parse(line);
/// ```
use serde_json::Value;

/// What:
///     `crate::popup_question::PopupProtocol` is the transport protocol shared with the question.
/// Why:
///     A port-scoped answer names TCP or UDP in the same JSON spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupProtocol } from './popup_question';
/// ```
use crate::popup_question::PopupProtocol;
/// What:
///     `wfwc_rule_core::{ Action, Expiry, Limit, PortLimit, PortProtocol, Rule, Target, WindowsPath }`
///     are the stored rule pieces a checked answer becomes.
/// Why:
///     The service applies the answer through one stored rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Limit, PortLimit, PortProtocol, Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Limit,
    PortLimit,
    PortProtocol,
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ RefusalProtocol, SeenTarget, UndecidedEvent }` are the question values.
/// Why:
///     The answer is checked against the exact question and becomes a seen target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalProtocol, SeenTarget, UndecidedEvent } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    RefusalProtocol,
    SeenTarget,
    UndecidedEvent,
};

/// What:
///     `MAX_POPUP_ANSWER_BYTES` bounds one answer line read from the window.
///     `usize` matches byte lengths;
///     its siblings `u32` and `u64` would need casts at slice comparisons.
/// Why:
///     The longest valid answer is under a few hundred bytes,
///     so four kibibytes holds every real answer and stops unbounded stdout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_POPUP_ANSWER_BYTES = 4096;
/// ```
pub const MAX_POPUP_ANSWER_BYTES: usize = 4096;

/// What:
///     `PopupDecision` is the button the answer came from:
///     allow or block.
/// Why:
///     The stored rule action follows directly from this field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopupDecision = 'allow' | 'block';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PopupDecision {
    /// Let the program through.
    Allow,
    /// Keep the program off.
    Block,
}

/// What:
///     `PopupDuration` is how long the answer lasts,
///     in the window's exact JSON spellings.
/// Why:
///     The stored expiry is built from this one field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopupDuration = '30-seconds' | '5-minutes' | '15-minutes' | '30-minutes' | '1-hour' | '12-hours' | 'until-restart' | 'forever';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PopupDuration {
    /// Thirty seconds.
    #[serde(rename = "30-seconds")]
    Seconds30,
    /// Five minutes.
    #[serde(rename = "5-minutes")]
    Minutes5,
    /// Fifteen minutes.
    #[serde(rename = "15-minutes")]
    Minutes15,
    /// Thirty minutes.
    #[serde(rename = "30-minutes")]
    Minutes30,
    /// One hour.
    #[serde(rename = "1-hour")]
    Hour1,
    /// Twelve hours.
    #[serde(rename = "12-hours")]
    Hours12,
    /// Until the PC restarts.
    #[serde(rename = "until-restart")]
    UntilRestart,
    /// Never ends by itself.
    #[serde(rename = "forever")]
    Forever,
}

/// What:
///     `PopupScope` says what the answer covers:
///     the program,
///     the program on one port or the program to one address.
/// Why:
///     The stored rule limit follows directly from this tagged object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scope = { kind: 'program' } | { kind: 'program-port'; port: number; protocol: 'tcp' | 'udp' } | { kind: 'program-address'; address: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum PopupScope {
    /// Covers the whole program.
    Program,
    /// Covers this program on one port.
    ProgramPort {
        /// The other-side port the person narrowed the answer to.
        port: u16,
        /// TCP or UDP for that port.
        protocol: PopupProtocol,
    },
    /// Covers this program to one address.
    ProgramAddress {
        /// The other-side address the person narrowed the answer to.
        address: String,
    },
}

/// What:
///     `AnsweredBy` says who produced the answer:
///     a person,
///     the countdown,
///     or a click that needs Windows' permission window.
/// Why:
///     Only a person's answer is applied and undoable at once,
///     the countdown is applied without undo,
///     and the permission mark starts Windows' own window instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnsweredBy = 'person' | 'countdown' | 'needs_permission';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnsweredBy {
    /// A click Windows called HARDWARE.
    Person,
    /// The thirty-second countdown's end or closing the window.
    Countdown,
    /// A click that needs Windows' permission window.
    NeedsPermission,
}

/// What:
///     `PopupAnswer` is the complete answer line the window writes.
/// Why:
///     One value holds every field read from outside before any change begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopupAnswer = { decision: PopupDecision; duration: PopupDuration; scope: PopupScope; answered_by: AnsweredBy };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PopupAnswer {
    /// Allow or block.
    pub decision: PopupDecision,
    /// How long the answer lasts.
    pub duration: PopupDuration,
    /// What the answer covers.
    pub scope: PopupScope,
    /// Who produced the answer.
    pub answered_by: AnsweredBy,
}

/// What:
///     `answer_keys_are_exact` checks one object has only the allowed keys and all required ones.
/// Why:
///     Unknown fields from outside are refused before typed parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerKeysAreExact(object: object, required: string[]): boolean
/// ```
fn answer_keys_are_exact(
    object: &serde_json::Map<String, Value>,
    required: &[&str],
) -> bool {
    if object.len() != required.len() {
        return false;
    }
    for key in object.keys() {
        if !required.contains(&key.as_str()) {
            return false;
        }
    }
    return true;
}

/// What:
///     `scope_keys_are_exact` checks the tagged scope object's keys for its kind.
/// Why:
///     A scope object with an extra field or missing field is not a valid answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeKeysAreExact(scope: any): boolean
/// ```
fn scope_keys_are_exact(scope: &Value) -> bool {
    let Some(object) = scope.as_object() else {
        return false;
    };
    let Some(kind_value) = object.get("kind") else {
        return false;
    };
    let Some(kind) = kind_value.as_str() else {
        return false;
    };
    return match kind {
        "program" => answer_keys_are_exact(object, &["kind"]),
        "program-port" => answer_keys_are_exact(object, &["kind", "port", "protocol"]),
        "program-address" => answer_keys_are_exact(object, &["kind", "address"]),
        _ => false,
    };
}

/// What:
///     `parse_answer_line` checks one stdout answer line's size,
///     JSON shape and field values.
/// Why:
///     Nothing from outside is trusted until its form is exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseAnswerLine(line: string): PopupAnswer // throws string
/// ```
pub fn parse_answer_line(line: &str) -> Result<PopupAnswer, String> {
    let trimmed: &str = line.trim_end_matches(&['\r', '\n'][..]);
    if trimmed.len() > MAX_POPUP_ANSWER_BYTES {
        return Err("the answer line is larger than the size limit".to_string());
    }
    if trimmed.contains('\n') || trimmed.contains('\r') {
        return Err("the answer is more than one line".to_string());
    }
    if trimmed.is_empty() {
        return Err("the answer is empty".to_string());
    }
    let value: Value = match serde_json::from_str(trimmed) {
        Ok(value) => value,
        Err(error) => return Err(format!("invalid answer JSON: {error}")),
    };
    let Some(object) = value.as_object() else {
        return Err("the answer is not a JSON object".to_string());
    };
    if !answer_keys_are_exact(object, &["decision", "duration", "scope", "answered_by"]) {
        return Err("the answer has missing or unknown fields".to_string());
    }
    if !scope_keys_are_exact(&object["scope"]) {
        return Err("the answer scope has missing or unknown fields".to_string());
    }
    let answer: PopupAnswer = match serde_json::from_value(value) {
        Ok(answer) => answer,
        Err(error) => return Err(format!("invalid answer fields: {error}")),
    };
    if answer.answered_by == AnsweredBy::Countdown && answer.decision != PopupDecision::Block {
        return Err("the countdown only answers with block".to_string());
    }
    let scope_valid: bool = match &answer.scope {
        PopupScope::Program => true,
        PopupScope::ProgramPort {
            port,
            ..
        } => *port != 0,
        PopupScope::ProgramAddress {
            address,
        } => !address.is_empty(),
    };
    if !scope_valid {
        return Err("the answer scope has an empty port or address".to_string());
    }
    return Ok(answer);
}

/// What:
///     `protocol_matches` says whether the scope's protocol equals the refused protocol.
/// Why:
///     A port answer must name the exact protocol the question asked about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolMatches(popup: PopupProtocol, refused: RefusalProtocol): boolean
/// ```
fn protocol_matches(
    popup: PopupProtocol,
    refused: RefusalProtocol,
) -> bool {
    return matches!(
        (popup, refused),
        (PopupProtocol::Tcp, RefusalProtocol::Tcp) | (PopupProtocol::Udp, RefusalProtocol::Udp)
    );
}

/// What:
///     `answer_matches_question` says whether an answer answers the question that was asked.
/// Why:
///     An answer narrowed to another port or address does not decide this question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerMatchesQuestion(answer: PopupAnswer, event: UndecidedEvent): boolean
/// ```
pub fn answer_matches_question(
    answer: &PopupAnswer,
    event: &UndecidedEvent,
) -> bool {
    return match &answer.scope {
        PopupScope::Program => true,
        PopupScope::ProgramPort {
            port,
            protocol,
        } => *port == event.port && protocol_matches(*protocol, event.protocol),
        PopupScope::ProgramAddress {
            address,
        } => address.eq_ignore_ascii_case(event.remote_address.as_str()),
    };
}

/// What:
///     `expiry_for` turns the chosen duration into the stored expiry at `now`.
/// Why:
///     Durations become absolute times or the restart number in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expiryFor(duration: PopupDuration, now: number, boot: number): Expiry
/// ```
pub fn expiry_for(
    duration: PopupDuration,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> Expiry {
    return match duration {
        PopupDuration::Seconds30 => Expiry::At {
            unix_seconds: now_unix_seconds.saturating_add(30),
        },
        PopupDuration::Minutes5 => Expiry::At {
            unix_seconds: now_unix_seconds.saturating_add(300),
        },
        PopupDuration::Minutes15 => Expiry::At {
            unix_seconds: now_unix_seconds.saturating_add(900),
        },
        PopupDuration::Minutes30 => Expiry::At {
            unix_seconds: now_unix_seconds.saturating_add(1_800),
        },
        PopupDuration::Hour1 => Expiry::At {
            unix_seconds: now_unix_seconds.saturating_add(3_600),
        },
        PopupDuration::Hours12 => Expiry::At {
            unix_seconds: now_unix_seconds.saturating_add(43_200),
        },
        PopupDuration::UntilRestart => Expiry::UntilRestart {
            boot_id: current_boot_id,
        },
        PopupDuration::Forever => Expiry::Forever,
    };
}

/// What:
///     `rule_limit` turns the answer scope into the stored other-side limit.
/// Why:
///     The stored rule carries a program target with an optional port or address limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleLimit(scope: PopupScope, event: UndecidedEvent): Limit | null
/// ```
pub fn rule_limit(
    scope: &PopupScope,
    event: &UndecidedEvent,
) -> Option<Limit> {
    return match scope {
        PopupScope::Program => None,
        PopupScope::ProgramPort {
            ..
        } => {
            let protocol: PortProtocol = match event.protocol {
                RefusalProtocol::Tcp => PortProtocol::Tcp,
                RefusalProtocol::Udp => PortProtocol::Udp,
                RefusalProtocol::Other(_) => return None,
            };
            Some(Limit::Port {
                port: PortLimit {
                    port: event.port,
                    protocol,
                },
            })
        }
        PopupScope::ProgramAddress {
            ..
        } => Some(Limit::Address {
            address: event.remote_address.clone(),
        }),
    };
}

/// What:
///     `rule_for_answer` builds the stored rule one pop-up answer asks for.
/// Why:
///     The same rule id and target naming serves the person,
///     countdown and permission paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleForAnswer(answer: PopupAnswer, number: number, event: UndecidedEvent,
///   signer: string | null, now: number, boot: number): Rule
/// ```
pub fn rule_for_answer(
    answer: &PopupAnswer,
    number: u64,
    event: &UndecidedEvent,
    signer: Option<String>,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> Rule {
    let action: Action = match answer.decision {
        PopupDecision::Allow => Action::Allow,
        PopupDecision::Block => Action::Block,
    };
    let limit: Option<Limit> = rule_limit(&answer.scope, event);
    return Rule::new(
        format!("popup-{number}").as_str(),
        action,
        Target::Program {
            path: event.program.clone(),
            signer,
            limit,
        },
        expiry_for(answer.duration, now_unix_seconds, current_boot_id),
    );
}

/// What:
///     `seen_target_for_question` builds the person-saw fact for the asked file.
/// Why:
///     The change path rechecks exactly the file and signer the window showed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seenTargetForQuestion(event: UndecidedEvent, signer: string | null): SeenTarget
/// ```
pub fn seen_target_for_question(
    event: &UndecidedEvent,
    signer: Option<String>,
) -> SeenTarget {
    return SeenTarget::Program {
        path: WindowsPath::new(event.program.as_str()),
        signer,
    };
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the answer checks in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `popup_answer_tests.rs` beside `popup_answer.rs`.
/// ```
#[cfg(test)]
#[path = "popup_answer_tests.rs"]
mod tests;
