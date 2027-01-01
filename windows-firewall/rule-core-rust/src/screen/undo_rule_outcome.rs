//! What:
//!     The sentences saying what will be so once undo puts a changed or deleted rule back,
//!     including how long a restored decision lasts and when another rule decides.
//! Why:
//!     Undo confirmation tells the person what its program or visitors can do again,
//!     and this sibling file keeps the undo screen module under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function restoredLastingClause(expiry: Expiry, now: number): string
//! export function otherRuleDecidesSentence(decisions: OtherRuleProgramDecision[]): string
//! export function ruleReturnSentence(rule: RuleChoice, after: UndoAfter, now: number): string
//! ```

/// What:
///     `crate::rule::Expiry` is the stored end a restored decision carries:
///     forever,
///     until the PC restarts or at one moment.
/// Why:
///     The restored rule sentence says how long a restored stored answer lasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry } from '../rule.ts';
/// ```
use crate::rule::Expiry;
/// What:
///     `crate::screen::rows::program_file_name` names a program file in a restored-rule sentence.
/// Why:
///     The outcome sentence names the program whose rule returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programFileName } from './rows.ts';
/// ```
use crate::screen::rows::program_file_name;
/// What:
///     `crate::screen::text::{ format_remaining, sanitize_external }` speak a remaining duration
///     and make outside rule names safe.
/// Why:
///     A restored decision says how long it holds and a rule of Windows names its rule safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatRemaining, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    format_remaining,
    sanitize_external,
};
/// What:
///     `crate::screen::values::{ OtherRuleProgramDecision, RuleChoice, UndoAfter }` are the rule
///     and outcome values these sentences read.
/// Why:
///     The sentence takes the restored rule,
///     the recorded outcome and any deciding rules of Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRuleProgramDecision, RuleChoice, UndoAfter } from './values.ts';
/// ```
use crate::screen::values::{
    OtherRuleProgramDecision,
    RuleChoice,
    UndoAfter,
};

/// What:
///     `restored_lasting_clause` says how long a restored stored decision or rule keeps its action.
/// Why:
///     After undo of a changed duration the person reads how long the restored decision holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoredLastingClause(expiry: Expiry, now: number): string
/// ```
pub(super) fn restored_lasting_clause(
    expiry: Expiry,
    now_unix_seconds: i64,
) -> String {
    // `match` picks the length wording for each stored end kind.
    match expiry {
        // `String::new()` is the empty owned text: forever adds no duration clause.
        Expiry::Forever => return String::new(),
        Expiry::UntilRestart {
            ..
        } => return " until the PC restarts".to_string(),
        Expiry::At {
            unix_seconds,
        } => {
            // `.saturating_sub` subtracts `now` without going below zero.
            let remaining: i64 = unix_seconds.saturating_sub(now_unix_seconds);
            return format!(" {}", format_remaining(remaining));
        }
    }
}

/// What:
///     `other_rule_decides_sentence` names each rule of Windows or another program that decides after undo.
/// Why:
///     A person reads which rule still blocks or lets a program use the internet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleDecidesSentence(decisions: OtherRuleProgramDecision[]): string
/// ```
pub(super) fn other_rule_decides_sentence(decisions: &[OtherRuleProgramDecision]) -> String {
    // `Vec::new()` starts the owned sentences empty.
    let mut sentences: Vec<String> = Vec::new();
    // Each deciding rule adds one sentence about its program.
    for decision in decisions {
        // `program_file_name` shows only the last part of the program path.
        let program: String = program_file_name(&decision.path);
        // `sanitize_external` strips control characters from the stored rule name.
        let safe_name: String = sanitize_external(&decision.rule_name);
        // An allowing rule says the program may use the internet again.
        if decision.action == crate::rule::Action::Allow {
            sentences.push(format!(
                "The rule \"{safe_name}\" lets {program} use the internet."
            ));
        } else {
            // A blocking rule says the program stays off the internet.
            sentences.push(format!(
                "The rule \"{safe_name}\" keeps {program} off the internet."
            ));
        }
    }
    // `.join(" ")` puts one space between sentences.
    return sentences.join(" ");
}

/// What:
///     `rule_return_sentence` says what will be so once a changed or deleted rule is put back,
///     and how long a restored stored answer lasts.
/// Why:
///     A changed or deleted rule of Windows or an own answer must tell the person
///     what its program or visitors will be able to do,
///     and for how long when it is not for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleReturnSentence(rule: RuleChoice, after: UndoAfter, now: number): string
/// ```
pub(super) fn rule_return_sentence(
    rule: &RuleChoice,
    after: &UndoAfter,
    now_unix_seconds: i64,
) -> String {
    // A rule of Windows that still blocks the restored allow decides instead of the restored rule.
    if let UndoAfter::OtherRuleDecides {
        decisions,
    } = after
        && !decisions.is_empty()
    {
        return other_rule_decides_sentence(decisions.as_slice());
    }
    // `match` adds the stored duration only when the record names one.
    let expiry: Option<Expiry> = match after {
        UndoAfter::EarlierDecision {
            action: _,
            expiry,
        } => *expiry,
        UndoAfter::NobodyDecided {
            ..
        }
        | UndoAfter::OtherRuleDecides {
            ..
        }
        | UndoAfter::PortVisitors {
            ..
        }
        | UndoAfter::NotRecorded => None,
    };
    // `match` says what the restored rule lets its program or visitors do.
    let outcome: String = match rule.direction {
        crate::rule::Direction::Incoming => {
            // `network_phrase` names the stored networks in one phrase.
            let networks: String = crate::screen::rule_choices::network_phrase(&rule.networks);
            // `or` picks the local port when stored, otherwise the remote one.
            let port: Option<u16> = rule.local_port.or(rule.remote_port);
            // A port rule says which port visitors can reach or are kept out on.
            match port {
                // `Some(...)` names the stored port in the sentence.
                Some(value) => {
                    // An allowing rule lets people on those networks reach the port again.
                    if rule.action == crate::rule::Action::Allow {
                        format!("People on {networks} can reach port {value} again")
                    } else {
                        // A blocking rule keeps them out on that port again.
                        format!("People on {networks} are kept out on port {value} again")
                    }
                }
                // A rule without a port applies to every port.
                None => "The rule applies again".to_string(),
            }
        }
        crate::rule::Direction::Outgoing => {
            // `match` takes the program name from the stored path when there is one.
            let name: String = match &rule.program_path {
                Some(path) => program_file_name(path),
                // A rule without a program path applies to every program.
                None => "The program".to_string(),
            };
            // An allowing rule lets the program use the internet again.
            if rule.action == crate::rule::Action::Allow {
                format!("{name} can use the internet again")
            } else {
                // A blocking rule stops the program again.
                format!("{name} is stopped again")
            }
        }
    };
    // `Option::Some` says how long the restored stored decision holds.
    let lasting: String = match expiry {
        // `restored_lasting_clause` turns the stored expiry into duration words.
        Some(end) => restored_lasting_clause(end, now_unix_seconds),
        // A rule of Windows or a rule without expiry lasts forever.
        None => String::new(),
    };
    return format!("{outcome}{lasting}.");
}

/// What:
///     `restored_rules_sentence` names every rule of Windows or another program that undo brings back,
///     with one rule and several told apart.
/// Why:
///     Undoing an allow that deleted blocking rules says both that those rules return
///     and what own decision applied before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoredRulesSentence(names: string[]): string
/// ```
pub(super) fn restored_rules_sentence(names: &[String]) -> String {
    // What: `Vec::new()` starts the empty owned list of quoted safe rule names.
    // Why: Each name is sanitized and quoted before the sentence joins them.
    let mut quoted: Vec<String> = Vec::new();
    for name in names {
        let safe: String = sanitize_external(name);
        quoted.push(format!("\"{safe}\""));
    }
    if quoted.len() == 1 {
        let only: &String = &quoted[0];
        return format!("The rule {only} comes back.");
    }
    // What: `head` borrows the names before the last one;
    //       `last` borrows the final name that follows the word "and".
    // Why: The sentence reads "A", "B" and "C" as English lists do.
    let head: String = quoted[..quoted.len() - 1].join(", ");
    let last: &String = &quoted[quoted.len() - 1];
    return format!("The rules {head} and {last} come back.");
}
