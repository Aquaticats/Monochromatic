//! What:
//!     Finds the rules of Windows or another program that still decide about a program,
//!     or about programs in a folder,
//!     when an own decision is deleted or undone.
//! Why:
//!     Deletion and undo screens name the rule that decides instead of claiming Windows' default,
//!     and these finders stay in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function otherProgramDecision(rules: OtherRule[], path: WindowsPath): OtherRuleDecision | null
//! export function otherFolderDecisions(answers: AnswerView[], rules: OtherRule[],
//!   folder: WindowsPath): OtherRuleProgramDecision[]
//! ```

/// What:
///     `crate::uninstall_plan::rule_is_wfwc_own` tells rules wfwc made from rules of Windows or other programs.
/// Why:
///     An own answer's Windows rules are the ones being removed and must not be named as still deciding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleIsWfwcOwn } from './uninstall_plan.ts';
/// ```
use crate::uninstall_plan::rule_is_wfwc_own;
/// What:
///     `wfwc_rule_core::screen::{ OtherRuleDecision, OtherRuleProgramDecision }` are the plain
///     deciding-rule values the screens take.
/// Why:
///     The finders return the same values the deletion and undo screens show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRuleDecision, OtherRuleProgramDecision } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OtherRuleDecision,
    OtherRuleProgramDecision,
};
/// What:
///     `wfwc_rule_core::{ Action, Direction, Target, WindowsPath }` are the rule action and direction,
///     target kind and case-insensitive Windows path.
/// Why:
///     The finders read enabled outgoing rules about one program or a program inside a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, OtherRule }` are one stored answer and one Windows rule.
/// Why:
///     A folder deletion skips programs with their own answer and reads rules of Windows for the rest.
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
///     `TCP` is the number Windows writes for this protocol in a rule.
/// Why:
///     A rule for TCP stops nearly everything a program does on the internet,
///     and a rule for another single protocol does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TCP = 6;
/// ```
const TCP: i32 = 6;
/// The number for every protocol,
/// which Windows also writes for a rule that names none.
const ANY_PROTOCOL: i32 = 256;

/// What:
///     `names_nothing` says whether a field of a rule leaves out nothing:
///     it is empty,
///     or the star Windows writes for "every".
/// Why:
///     Ports,
///     addresses and services of a rule all have these two ways to say it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesNothing(field: string): boolean
/// ```
fn names_nothing(field: &str) -> bool {
    let text: &str = field.trim();
    return text.is_empty() || text == "*";
}

/// What:
///     `decides_whether_its_program_gets_out` says whether a rule is about everything its program sends,
///     and not only about one port,
///     address,
///     service,
///     network adapter,
///     Store app or account.
/// Why:
///     "The rule X keeps the program off the internet" is only true for such a rule.
///     A rule for one port leaves every other way open,
///     and a person would rely on a protection that is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decidesWhetherItsProgramGetsOut(rule: OtherRule): boolean
/// ```
pub(crate) fn decides_whether_its_program_gets_out(rule: &OtherRule) -> bool {
    // `all` is true when the closure says yes to every one of these fields.
    let every_connection: bool = [
        rule.service_name.as_str(),
        rule.local_ports.as_str(),
        rule.remote_ports.as_str(),
        rule.local_addresses.as_str(),
        rule.remote_addresses.as_str(),
        rule.package_id.as_str(),
        rule.user_owner.as_str(),
        rule.user_authorized.as_str(),
    ]
    .iter()
    .all(|field| return names_nothing(field));
    let every_adapter: bool = rule.interfaces.is_empty()
        && (names_nothing(rule.interface_types.as_str())
            || rule.interface_types.eq_ignore_ascii_case("All"));
    return rule.enabled
        && rule.direction == Direction::Outgoing
        && (rule.protocol == TCP || rule.protocol == ANY_PROTOCOL)
        && every_connection
        && every_adapter;
}

/// What:
///     `other_program_decision` finds the rule of Windows or another program that decides about one program.
/// Why:
///     Deleting an own program decision and undoing one name the rule that still blocks or lets it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherProgramDecision(rules: OtherRule[], path: WindowsPath): OtherRuleDecision | null
/// ```
pub(crate) fn other_program_decision(
    rules: &[OtherRule],
    path: &WindowsPath,
) -> Option<OtherRuleDecision> {
    // `Option<String>` holds the first allowing rule until a blocking rule is found.
    let mut allow_name: Option<String> = None;
    // Each stored rule is checked for a decision about this program.
    for rule in rules {
        if !decides_whether_its_program_gets_out(rule) {
            continue;
        }
        // wfwc's own rules were already grouped under their program answer.
        if rule_is_wfwc_own(rule.grouping.as_str()) {
            continue;
        }
        // Rules for other programs or networks do not mention this path.
        if !rule.application_name.eq_ignore_ascii_case(path.as_str()) {
            continue;
        }
        // A blocking rule always wins over allowing ones.
        if rule.action == Action::Block {
            // `Some(...)` wraps the blocking rule because Windows lets a block win over an allow.
            return Some(OtherRuleDecision {
                rule_name: rule.name.clone(),
                action: Action::Block,
            });
        }
        // The first allowing rule stands unless a block is found.
        if allow_name.is_none() {
            allow_name = Some(rule.name.clone());
        }
    }
    // `?` returns `None` early when no allowing rule was found.
    let rule_name: String = allow_name?;
    // `Some(...)` wraps the allowing rule when no blocking rule was found.
    return Some(OtherRuleDecision {
        rule_name,
        action: Action::Allow,
    });
}

/// What:
///     `program_has_own_decision` says whether a program inside a folder already has a closer own answer.
/// Why:
///     A rule of Windows named for the folder deletion decides only about programs without their own decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programHasOwnDecision(answers: AnswerView[], folder: WindowsPath,
///   program: WindowsPath): boolean
/// ```
fn program_has_own_decision(
    answers: &[AnswerView],
    folder: &WindowsPath,
    program: &WindowsPath,
) -> bool {
    // Each stored answer can decide about the program directly or through a folder.
    for view in answers {
        // Only program and folder targets give an own decision.
        match &view.rule.target {
            Target::Program {
                path,
                ..
            } => {
                // A program answer for this exact path covers it.
                if path == program {
                    return true;
                }
            }
            Target::Folder {
                path,
            } => {
                // A closer folder inside the deleted folder covers the program.
                if path.is_in_folder(folder) && program.is_in_folder(path) {
                    return true;
                }
            }
            Target::Port {
                ..
            } => {}
        }
    }
    return false;
}

/// What:
///     `compare_decisions_by_path` orders two folder-program decisions by their program path.
/// Why:
///     The folder deletion sentence names deciding rules in one stable path order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareDecisionsByPath(left: OtherRuleProgramDecision,
///   right: OtherRuleProgramDecision): number
/// ```
fn compare_decisions_by_path(
    left: &OtherRuleProgramDecision,
    right: &OtherRuleProgramDecision,
) -> std::cmp::Ordering {
    return left.path.cmp(&right.path);
}

/// What:
///     `other_folder_decisions` lists the rules of Windows or another program deciding about uncovered folder programs.
/// Why:
///     Deleting an own folder decision names each rule still deciding about a program in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherFolderDecisions(answers: AnswerView[], rules: OtherRule[],
///   folder: WindowsPath): OtherRuleProgramDecision[]
/// ```
pub(crate) fn other_folder_decisions(
    answers: &[AnswerView],
    rules: &[OtherRule],
    folder: &WindowsPath,
) -> Vec<OtherRuleProgramDecision> {
    // `Vec::new()` starts the borrowed decisions list empty.
    let mut decisions: Vec<OtherRuleProgramDecision> = Vec::new();
    // Each stored rule is checked for a program inside the folder.
    for rule in rules {
        if !decides_whether_its_program_gets_out(rule) {
            continue;
        }
        // wfwc's own rules were already grouped under their program answer.
        if rule_is_wfwc_own(rule.grouping.as_str()) {
            continue;
        }
        // A rule without a program path decides about every program and is skipped here.
        if rule.application_name.trim().is_empty() {
            continue;
        }
        // Reading the path in the same spelling Windows uses lets it be compared by folder.
        let program: WindowsPath = WindowsPath::new(rule.application_name.as_str());
        // A rule for a program outside the folder does not decide inside it.
        if !program.is_in_folder(folder) {
            continue;
        }
        // A program with its own answer or closer folder answer is not covered by this deletion.
        if program_has_own_decision(answers, folder, &program) {
            continue;
        }
        // `bool` remembers whether this program already has a listed decision.
        let mut found: bool = false;
        // Each listed decision is checked for the same program path.
        for decision in &mut decisions {
            // Another program's decision is left alone.
            if decision.path != program {
                continue;
            }
            found = true;
            // A blocking rule replaces the allowing rule on the same program.
            if decision.action == Action::Allow && rule.action == Action::Block {
                decision.rule_name = rule.name.clone();
                decision.action = Action::Block;
            }
            break;
        }
        // A program not seen yet gets its first deciding rule appended.
        if !found {
            decisions.push(OtherRuleProgramDecision {
                path: program,
                rule_name: rule.name.clone(),
                action: rule.action,
            });
        }
    }
    // `.sort_by(...)` puts the decisions into one path order.
    decisions.sort_by(compare_decisions_by_path);
    return decisions;
}
