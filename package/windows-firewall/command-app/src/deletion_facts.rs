//! What:
//!     Facts the command reads from other Windows rules and stored answers
//!     for deletion,
//!     opening and undo confirmations.
//! Why:
//!     The sentence shown before a change must name another rule that still lets visitors in
//!     or a program out,
//!     and count folder programs that keep their own decision.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function otherVisitorsRule(group: OtherRule[], deleting: OtherRule,
//!   choice: RuleChoice): string | null
//! export function otherProgramRules(group: OtherRule[], deleting: OtherRule,
//!   choice: RuleChoice): [string | null, boolean]
//! ```

/// What:
///     `crate::environment::{ Environment, FirewallReport }` read the PC firewall report.
/// Why:
///     Deletion screens say what Windows does when no rule speaks about a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, FirewallReport } from './environment.ts';
/// ```
use crate::environment::Environment;
/// What:
///     `crate::rule_shapes::rule_choice_from_other` turns another rule into a screen choice.
/// Why:
///     Home reach and network coverage compare the same choice fields the screen shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceFromOther } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::rule_choice_from_other;
/// What:
///     `crate::uninstall_plan::rule_is_wfwc_own` tells rules wfwc made from other rules.
/// Why:
///     An own port rule is already represented by the decision being deleted or undone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleIsWfwcOwn } from './uninstall_plan.ts';
/// ```
use crate::uninstall_plan::rule_is_wfwc_own;
/// What:
///     `wfwc_rule_core::screen::RuleChoice` is the plain rule choice value.
/// Why:
///     The other-rule matching helpers receive the same choice the deletion screen uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::RuleChoice;
/// What:
///     `wfwc_rule_core::{ Action, Direction, Networks, RuleChoice, Target, WindowsPath }` are the rule and answer values.
/// Why:
///     Matching other rules and folder programs uses the stored rule shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks, RuleChoice, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Networks,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, OtherRule }` are stored answers and Windows rules.
/// Why:
///     Counting folder programs reads stored answers,
///     and other-rule facts read Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    OtherRule,
};

/// What:
///     `covers_networks` says whether a candidate rule covers every network the deleted rule covered.
/// Why:
///     Another rule replaces only the visitors the deleted rule let in when it covers those networks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coversNetworks(candidate: Networks, deleted: Networks): boolean
/// ```
fn covers_networks(
    candidate: &Networks,
    deleted: &Networks,
) -> bool {
    if deleted.domain && !candidate.domain {
        return false;
    }
    if deleted.private && !candidate.private {
        return false;
    }
    if deleted.public && !candidate.public {
        return false;
    }
    return true;
}

/// What:
///     `home_still_reaches` says whether another rule still lets home visitors reach the same port.
/// Why:
///     Deleting the public File sharing rule says home still can reach port 445.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function homeStillReaches(group: OtherRule[], deleting: OtherRule, choice: RuleChoice): boolean
/// ```
pub(crate) fn home_still_reaches(
    group: &[OtherRule],
    deleting: &OtherRule,
    choice: &RuleChoice,
) -> bool {
    let port: Option<u16> = choice.local_port.or(choice.remote_port);
    let Some(target_port) = port else {
        return false;
    };
    for rule in group {
        if std::ptr::eq(rule, deleting) || !rule.enabled {
            continue;
        }
        let candidate: RuleChoice = rule_choice_from_other(rule);
        if candidate.action != Action::Allow {
            continue;
        }
        if candidate.direction != Direction::Incoming {
            continue;
        }
        if !candidate.networks.private {
            continue;
        }
        if candidate.local_port == Some(target_port) {
            return true;
        }
    }
    return false;
}

/// What:
///     `other_visitors_rule` names another enabled rule that still lets the same visitors in on the port.
/// Why:
///     The deletion sentence names that rule instead of saying visitors can no longer reach the port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherVisitorsRule(group: OtherRule[], deleting: OtherRule, choice: RuleChoice): string | null
/// ```
pub(crate) fn other_visitors_rule(
    group: &[OtherRule],
    deleting: &OtherRule,
    choice: &RuleChoice,
) -> Option<String> {
    let port: u16 = choice.local_port.or(choice.remote_port)?;
    let port_text: String = port.to_string();
    for rule in group {
        if std::ptr::eq(rule, deleting) || !rule.enabled {
            continue;
        }
        if rule.action != Action::Allow || rule.direction != Direction::Incoming {
            continue;
        }
        if rule.local_ports.trim() != port_text {
            continue;
        }
        if !covers_networks(&rule.networks, &choice.networks) {
            continue;
        }
        return Some(rule.name.clone());
    }
    return None;
}

/// What:
///     `other_program_rules` finds another rule that lets the program out and one that blocks it.
/// Why:
///     Deleting an outgoing rule says when another rule still lets the program use the internet
///     or still keeps it off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherProgramRules(group: OtherRule[], deleting: OtherRule,
///   choice: RuleChoice): [string | null, boolean]
/// ```
pub(crate) fn other_program_rules(
    group: &[OtherRule],
    deleting: &OtherRule,
    choice: &RuleChoice,
) -> (Option<String>, bool) {
    let Some(path) = &choice.program_path else {
        return (None, false);
    };
    let mut allows: Option<String> = None;
    let mut blocks: bool = false;
    for rule in group {
        if std::ptr::eq(rule, deleting) || !rule.enabled || rule.direction != Direction::Outgoing {
            continue;
        }
        if !rule.application_name.eq_ignore_ascii_case(path.as_str()) {
            continue;
        }
        if rule.action == Action::Allow {
            if allows.is_none() {
                allows = Some(rule.name.clone());
            }
        } else {
            blocks = true;
        }
    }
    return (allows, blocks);
}

/// What:
///     `other_incoming_allow_on_port` names an enabled incoming allow rule that lets visitors in on a port.
/// Why:
///     Opening,
///     deleting an own port decision and undoing it say when another rule still lets visitors in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherIncomingAllowOnPort(rules: OtherRule[], port: number,
///   skipOwn: boolean): string | null
/// ```
pub(crate) fn other_incoming_allow_on_port(
    rules: &[OtherRule],
    port: u16,
    skip_own: bool,
) -> Option<String> {
    let port_text: String = port.to_string();
    for rule in rules {
        if !rule.enabled {
            continue;
        }
        if skip_own && rule_is_wfwc_own(rule.grouping.as_str()) {
            continue;
        }
        if rule.action != Action::Allow || rule.direction != Direction::Incoming {
            continue;
        }
        if rule.local_ports.trim() != port_text {
            continue;
        }
        return Some(rule.name.clone());
    }
    return None;
}

/// What:
///     `programs_with_own_decision` counts distinct programs in a folder that have their own stored decision.
/// Why:
///     Folder confirmations and deletion say how many programs keep what the person decided about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsWithOwnDecision(answers: AnswerView[], folder: WindowsPath): number
/// ```
pub(crate) fn programs_with_own_decision(
    answers: &[AnswerView],
    folder: &WindowsPath,
) -> usize {
    let mut paths: Vec<WindowsPath> = Vec::new();
    for view in answers {
        let Target::Program {
            path,
            ..
        } = &view.rule.target
        else {
            continue;
        };
        if !path.is_in_folder(folder) {
            continue;
        }
        if !paths.contains(path) {
            paths.push(path.clone());
        }
    }
    return paths.len();
}

/// What:
///     `readable_outbound_default` reads whether Windows lets programs out without a rule.
/// Why:
///     When the firewall report cannot be read the screen says only what is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readableOutboundDefault(env: Environment): boolean | null
/// ```
pub(crate) fn readable_outbound_default(env: &mut dyn Environment) -> Option<bool> {
    return match env.firewall_report() {
        Ok(report) => Some(report.outbound_allows_without_rule),
        Err(_) => None,
    };
}
