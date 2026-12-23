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
///     `matching_other_rules` returns every other rule whose name contains every typed word.
/// Why:
///     `wfwc rules file sharing` finds rules by their Windows display name;
///     words in any order all have to appear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchingOtherRules(rules: OtherRule[], words: string): OtherRule[] {
///   const needles = words.toLowerCase().split(/\s+/).filter(Boolean);
///   return rules.filter((r) => needles.every((n) => r.name.toLowerCase().includes(n)));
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
    // `Vec::new()` starts the matching rules list empty.
    let mut matches: Vec<OtherRule> = Vec::new();
    for rule in rules {
        let name: String = rule.name.to_lowercase();
        let mut all_present: bool = true;
        for needle in &needles {
            if !name.contains(needle.as_str()) {
                all_present = false;
                break;
            }
        }
        if all_present {
            matches.push(rule.clone());
        }
    }
    sort_other_rules(&mut matches);
    return matches;
}

/// What:
///     `sort_other_rules` orders rules by name,
///     with rules other programs made before Windows' own.
/// Why:
///     Two rules with the same name stay in one stable order,
///     and a person's own rules are listed before Windows' hundreds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sortOtherRules(rules: OtherRule[]): void
/// ```
fn sort_other_rules(rules: &mut [OtherRule]) {
    // What:     `rules.sort_by(...)` sorts the borrowed slice in place using the closure's ordering.
    //           `(bool, String, String)` is a tuple compared field by field:
    //           Windows-builtin flag, then lower-case name, then lower-case description.
    //           `.cmp(&right_key)` returns the ordering of the two tuples.
    // Why:      A stable sort keeps same-named rules in their original order,
    //           and the first tuple field puts other programs' rules before Windows' own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rules.sort((left, right) => compareTuples([isWindowsBuiltinOther(left), left.name.toLowerCase(), left.description.toLowerCase()], [isWindowsBuiltinOther(right), right.name.toLowerCase(), right.description.toLowerCase()]));
    // ```
    rules.sort_by(|left, right| {
        let left_key: (bool, String, String) = (
            is_windows_builtin_other(left),
            left.name.to_lowercase(),
            left.description.to_lowercase(),
        );
        let right_key: (bool, String, String) = (
            is_windows_builtin_other(right),
            right.name.to_lowercase(),
            right.description.to_lowercase(),
        );
        return left_key.cmp(&right_key);
    });
}

/// What:
///     `blocking_rule_for` finds an enabled outgoing block rule that still refuses one program.
/// Why:
///     Windows lets a block win over an allow,
///     so after an allow the command names a rule that still refuses the program.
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
        if !rule.enabled || rule.action != Action::Block || rule.direction != Direction::Outgoing {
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
