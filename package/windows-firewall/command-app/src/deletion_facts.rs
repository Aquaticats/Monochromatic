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
///     Deleting an outgoing rule names the rule that still lets the program use the internet
///     or still keeps it off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherProgramRules(group: OtherRule[], deleting: OtherRule,
///   choice: RuleChoice): [string | null, string | null]
/// ```
pub(crate) fn other_program_rules(
    group: &[OtherRule],
    deleting: &OtherRule,
    choice: &RuleChoice,
) -> (Option<String>, Option<String>) {
    let Some(path) = &choice.program_path else {
        return (None, None);
    };
    let mut allows: Option<String> = None;
    let mut blocks: Option<String> = None;
    // `bool` remembers that the deleted rule was skipped, so its clone is not counted.
    let mut skipped_deleting: bool = false;
    for rule in group {
        // Pointer equality skips the exact deleted entry in the read list.
        if std::ptr::eq(rule, deleting) {
            skipped_deleting = true;
            continue;
        }
        // A copied list holds a clone with equal fields, skipped once before it is gone.
        if rule == deleting && !skipped_deleting {
            skipped_deleting = true;
            continue;
        }
        if !crate::other_rule_decisions::decides_whether_its_program_gets_out(rule) {
            continue;
        }
        if !rule.application_name.eq_ignore_ascii_case(path.as_str()) {
            continue;
        }
        if rule.action == Action::Allow {
            if allows.is_none() {
                allows = Some(rule.name.clone());
            }
        // `is_none` keeps the first blocking rule's name.
        } else if blocks.is_none() {
            blocks = Some(rule.name.clone());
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
///     `inner_folder_answers` lists the folder answers inside one folder with their actions and program counts.
/// Why:
///     A closer folder decision covers its programs instead of the outer folder decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function innerFolderAnswers(answers: AnswerView[], folder: WindowsPath):
///   { path: WindowsPath; action: Action; count: number }[]
/// ```
fn inner_folder_answers<'a>(
    answers: &'a [AnswerView],
    folder: &WindowsPath,
) -> Vec<(&'a WindowsPath, Action, usize)> {
    // `Vec::new()` starts the borrowed folder entries empty.
    let mut found: Vec<(&WindowsPath, Action, usize)> = Vec::new();
    // Each stored answer is checked for a folder answer inside the outer folder.
    for view in answers {
        // A folder target below the outer folder becomes one entry with its action and count.
        if let Target::Folder {
            path,
        } = &view.rule.target
            && path.is_in_folder(folder)
        {
            // `unwrap_or(0)` falls back to no programs when the service gave no count.
            let count: usize = usize::try_from(view.folder_program_count.unwrap_or(0)).unwrap_or(0);
            found.push((path, view.rule.action, count));
        }
    }
    return found;
}

/// What:
///     `is_in_any_inner_folder` says whether a path lies inside a decided folder below the outer one.
/// Why:
///     A decided folder inside another decided folder is counted under the outer one only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isInAnyInnerFolder(path: WindowsPath, inner: { path: WindowsPath }[]): boolean
/// ```
fn is_in_any_inner_folder(
    path: &WindowsPath,
    inner: &[(&WindowsPath, Action, usize)],
) -> bool {
    // Each inner folder is checked for holding the path.
    for (folder, _, _) in inner {
        // `is_in_folder` is true for a path inside the inner folder.
        if path.is_in_folder(folder) {
            return true;
        }
    }
    return false;
}

/// What:
///     `programs_with_own_decision_of_action` counts folder programs whose closer decision has the wanted action.
/// Why:
///     A closer allow keeps programs out of the blocked count while a closer block keeps them in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsWithOwnDecisionOfAction(answers: AnswerView[], folder: WindowsPath,
///   wanted: Action | null): number
/// ```
fn programs_with_own_decision_of_action(
    answers: &[AnswerView],
    folder: &WindowsPath,
    wanted: Option<Action>,
) -> usize {
    // `inner_folder_answers` finds closer folder answers that cover programs in this folder.
    let inner = inner_folder_answers(answers, folder);
    // `Vec::new()` starts the borrowed program paths empty.
    let mut programs: Vec<&WindowsPath> = Vec::new();
    // Each stored answer is checked for a program answer under the folder.
    for view in answers {
        // `match` keeps answers whose action equals the wanted one.
        let action_matches: bool = match wanted {
            Some(action) => view.rule.action == action,
            None => true,
        };
        if let Target::Program {
            path,
            ..
        } = &view.rule.target
            && path.is_in_folder(folder)
            && !is_in_any_inner_folder(path, inner.as_slice())
            && !programs.contains(&path)
            && action_matches
        {
            programs.push(path);
        }
    }
    // `usize` is the count type that indexing and `len()` use, not `u32`.
    let mut total: usize = programs.len();
    for (path, action, count) in &inner {
        // `match` keeps inner folders whose action equals the wanted one.
        let action_matches: bool = match wanted {
            Some(wanted_action) => *action == wanted_action,
            None => true,
        };
        // A decided folder inside another decided one is part of that one's number already.
        if !is_in_any_inner_folder(path, inner.as_slice()) && action_matches {
            total = total.saturating_add(*count);
        }
    }
    return total;
}

/// What:
///     `programs_with_own_decision` counts the programs in a folder that do not follow a decision about that folder:
///     those decided on by themselves,
///     and those in a folder inside it that has a decision of its own.
/// Why:
///     The closer decision counts,
///     so "None of them will be able to use the internet" would be untrue for exactly these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsWithOwnDecision(answers: AnswerView[], folder: WindowsPath): number {
///   const inner = folderAnswersInside(folder);
///   const topmost = inner.filter(a => !inner.some(b => isInFolder(a.path, b.path)));
///   const single = programAnswersInside(folder).filter(p => !inner.some(b => isInFolder(p, b.path)));
///   return sum(topmost.map(a => a.programCount)) + single.length;
/// }
/// ```
pub(crate) fn programs_with_own_decision(
    answers: &[AnswerView],
    folder: &WindowsPath,
) -> usize {
    return programs_with_own_decision_of_action(answers, folder, None);
}

/// What:
///     `programs_with_own_allow_decision` counts folder programs whose closer decision allows them.
/// Why:
///     Allowing another program in a blocked folder leaves those programs allowed instead of blocked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsWithOwnAllowDecision(answers: AnswerView[], folder: WindowsPath): number
/// ```
pub(crate) fn programs_with_own_allow_decision(
    answers: &[AnswerView],
    folder: &WindowsPath,
) -> usize {
    return programs_with_own_decision_of_action(answers, folder, Some(Action::Allow));
}

/// What:
///     `program_in_own_allow_decision` says whether a program already sits under a closer allow decision.
/// Why:
///     That program is already outside the blocked count and must not be subtracted a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programInOwnAllowDecision(answers: AnswerView[], folder: WindowsPath,
///   program: WindowsPath): boolean
/// ```
pub(crate) fn program_in_own_allow_decision(
    answers: &[AnswerView],
    folder: &WindowsPath,
    program: &WindowsPath,
) -> bool {
    // `inner_folder_answers` finds closer folder answers that cover programs in this folder.
    let inner = inner_folder_answers(answers, folder);
    // A program inside a closer folder follows the topmost allow or block folder answer.
    if is_in_any_inner_folder(program, inner.as_slice()) {
        // Each closer folder answer is checked for being the topmost one around the program.
        for (path, action, _) in &inner {
            // The topmost allowing folder answer covers the program.
            if *action == Action::Allow
                && program.is_in_folder(path)
                && !is_in_any_inner_folder(path, inner.as_slice())
            {
                return true;
            }
        }
        return false;
    }
    // A program outside closer folders follows its own program answer when that allows it.
    for view in answers {
        // An allowing program answer for this exact path covers it.
        if view.rule.action == Action::Allow
            && let Target::Program {
                path,
                ..
            } = &view.rule.target
            && path == program
        {
            return true;
        }
    }
    return false;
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
    // `match` turns an unreadable firewall report into no known default.
    return match env.firewall_report() {
        // A read report says whether Windows allows programs without a rule.
        Ok(report) => Some(report.outbound_allows_without_rule),
        // A read failure leaves the default unknown.
        Err(_) => None,
    };
}
