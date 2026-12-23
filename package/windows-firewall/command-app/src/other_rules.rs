//! What:
//!     Finding rules of Windows and other programs by typed words,
//!     and finding a block rule that still refuses an allowed program.
//! Why:
//!     `wfwc rules <words>` searches every other rule on the PC,
//!     and an allow that a named block overrides must not claim success.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function matchingOtherRules(rules: OtherRule[], words: string): OtherRule[]
//! export function blockingRuleFor(rules: OtherRule[], program: ProgramMatch): OtherRule | null
//! ```

/// What:
///     `crate::rule_shapes::is_windows_builtin_other` says which rules Windows shipped.
/// Why:
///     A rule search sorts Windows' rules after other programs' rules by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsBuiltinOther } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::is_windows_builtin_other;
/// What:
///     `wfwc_rule_core::ProgramMatch` is one program file found by lookup.
/// Why:
///     A blocking rule is matched against the program's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::ProgramMatch;
/// What:
///     `wfwc_rule_core::{ Action, Direction }` are a rule's action and direction.
/// Why:
///     Only an enabled outgoing block rule can still refuse an allowed program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
};
/// What:
///     `wfwc_service_messages::OtherRule` is the serializable shape of one rule of Windows or
///     another program:
///     its name,
///     action,
///     direction,
///     networks,
///     ports and program path.
/// Why:
///     Search reads the name and description,
///     and blocking detection reads the action,
///     direction and program path from these plain properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;

/// What:
///     `compare_matched_other_rules` orders matched rules with name matches first,
///     then other programs' rules before Windows' own and by lower-case name and description.
/// Why:
///     A rule whose own name fits the words is listed before one found only by its program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareMatchedOtherRules(left: [OtherRule, boolean],
///   right: [OtherRule, boolean]): number
/// ```
fn compare_matched_other_rules(
    left: &(OtherRule, bool),
    right: &(OtherRule, bool),
) -> std::cmp::Ordering {
    // `left_key` puts name matches first, then other programs before Windows and lower-case names.
    let left_key: (bool, bool, String, String) = (
        !left.1,
        is_windows_builtin_other(&left.0),
        left.0.name.to_lowercase(),
        left.0.description.to_lowercase(),
    );
    // `right_key` uses the same keys for the other matched rule.
    let right_key: (bool, bool, String, String) = (
        !right.1,
        is_windows_builtin_other(&right.0),
        right.0.name.to_lowercase(),
        right.0.description.to_lowercase(),
    );
    return left_key.cmp(&right_key);
}

/// What:
///     `matching_other_rules` returns every other rule whose name or program path contains every typed word.
/// Why:
///     `wfwc rules file sharing` finds rules by their Windows display name
///     and `wfwc rules winprog` finds a rule of Windows by the program it is about;
///     words in any order all have to appear and name matches come first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchingOtherRules(rules: OtherRule[], words: string): OtherRule[] {
///   const needles = words.toLowerCase().split(/\s+/).filter(Boolean);
///   return rules
///     .map((r) => ({ r, byName: needles.every((n) => r.name.toLowerCase().includes(n)) }))
///     .filter(({ r, byName }) => byName || needles.every((n) => r.application_name.toLowerCase().includes(n)))
///     .sort((a, b) => Number(b.byName) - Number(a.byName) || compareNames(a.r, b.r))
///     .map(({ r }) => r);
/// }
/// ```
pub fn matching_other_rules(
    rules: &[OtherRule],
    words: &str,
) -> Vec<OtherRule> {
    // `Vec::new()` starts the needles list empty.
    let mut needles: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        needles.push(word.to_lowercase());
    }
    // Each entry pairs a matching rule with whether its own name fits every word.
    let mut matches: Vec<(OtherRule, bool)> = Vec::new();
    for rule in rules {
        let name: String = rule.name.to_lowercase();
        let program: String = rule.application_name.to_lowercase();
        let mut name_fits: bool = true;
        for needle in &needles {
            if !name.contains(needle.as_str()) {
                name_fits = false;
                break;
            }
        }
        let mut program_fits: bool = true;
        for needle in &needles {
            if !program.contains(needle.as_str()) {
                program_fits = false;
                break;
            }
        }
        if name_fits || program_fits {
            matches.push((rule.clone(), name_fits));
        }
    }
    // `sort_by` orders the borrowed pairs in place with the key function below.
    matches.sort_by(compare_matched_other_rules);
    // `Vec::new()` starts the returned rules list empty.
    let mut found: Vec<OtherRule> = Vec::new();
    for (rule, _) in matches {
        found.push(rule);
    }
    return found;
}

/// What:
///     `blocking_rule_for` finds an enabled outgoing block rule that still refuses one program.
/// Why:
///     Windows lets a block win over an allow,
///     so after an allow the command names a rule that still refuses the program.
///     A rule for one port or address does not refuse the program,
///     so it is not named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockingRuleFor(rules: OtherRule[], program: ProgramMatch): OtherRule | null {
///   return rules.find((r) => r.enabled && r.action === 'block' && r.direction === 'outgoing'
///     && r.application_name.toLowerCase() === program.path.toLowerCase()) ?? null;
/// }
/// ```
pub fn blocking_rule_for(
    rules: &[OtherRule],
    program: &ProgramMatch,
) -> Option<OtherRule> {
    for rule in rules {
        if rule.action != Action::Block
            || !crate::other_rule_decisions::decides_whether_its_program_gets_out(rule)
        {
            continue;
        }
        if rule
            .application_name
            .eq_ignore_ascii_case(program.path.as_str())
        {
            // `Some(rule.clone())` returns the exact blocking rule that wins over the allow.
            return Some(rule.clone());
        }
    }
    return None;
}

/// What:
///     `blocking_incoming_rule_on_port` finds an enabled incoming block rule that turns visitors on a port away.
/// Why:
///     `wfwc open <port>` says which rule it deletes before opening the port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockingIncomingRuleOnPort(rules: OtherRule[], port: number): OtherRule | null
/// ```
pub fn blocking_incoming_rule_on_port(
    rules: &[OtherRule],
    port: u16,
) -> Option<OtherRule> {
    let port_text: String = port.to_string();
    for rule in rules {
        if !rule.enabled || rule.action != Action::Block || rule.direction != Direction::Incoming {
            continue;
        }
        if rule.local_ports.trim() == port_text {
            // `Some(rule.clone())` returns the blocking rule that turns visitors away.
            return Some(rule.clone());
        }
    }
    return None;
}
