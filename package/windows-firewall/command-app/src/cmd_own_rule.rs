//! What:
//!     Acting on one of the person's own stored answers after `wfwc rules` showed it:
//!     deleting it or changing its action or duration.
//! Why:
//!     A stored answer changes only after the person chose it and confirmed the change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function changeOrDeleteOwnRule(env: Environment, rule: Rule, answers: AnswerView[], yes: boolean): number
//! ```

/// What:
///     `crate::change_flow::{ ChangeKind, perform_confirmed_change }` runs the confirmed change.
/// Why:
///     Deleting or changing an own answer shares the permission window and outcome path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeKind, performConfirmedChange } from './change_flow.ts';
/// ```
use crate::change_flow::{
    ChangeKind,
    perform_confirmed_change,
};
/// What:
///     `crate::cmd_own_duration::change_duration` shows the duration choices and applies one.
/// Why:
///     Changing how long an answer lasts has its own choice,
///     confirmation and change in that small file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changeDuration } from './cmd_own_duration.ts';
/// ```
use crate::cmd_own_duration::change_duration;
/// What:
///     `crate::deletion_facts::{ other_incoming_allow_on_port, programs_with_own_decision,
///     readable_outbound_default }`,
///     and `crate::other_rule_decisions::{ other_folder_decisions, other_program_decision }`
///     find rules of Windows or another program still deciding,
///     count folder programs with their own decision and read Windows' outbound default.
/// Why:
///     An own program or folder deletion names the rule that still decides,
///     an own port deletion names the rule that still lets visitors in,
///     and a folder deletion counts programs keeping their own decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherFolderDecisions, otherIncomingAllowOnPort, otherProgramDecision, programsWithOwnDecision, readableOutboundDefault } from './deletion_facts.ts';
/// ```
use crate::deletion_facts::{
    other_incoming_allow_on_port,
    programs_with_own_decision,
    readable_outbound_default,
};
/// What:
///     `crate::environment::{ ConfirmedChange, Environment }` are the machine and change types.
/// Why:
///     The change is sent as structured data through the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConfirmedChange, Environment } from './environment.ts';
/// ```
use crate::environment::{
    ConfirmedChange,
    Environment,
};
/// What:
///     `crate::other_rule_decisions::{ other_folder_decisions, other_program_decision }` find deciding rules.
/// Why:
///     Deleting an own program or folder decision names a rule of Windows or another program that still decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherFolderDecisions, otherProgramDecision } from './other_rule_decisions.ts';
/// ```
use crate::other_rule_decisions::{
    other_folder_decisions,
    other_program_decision,
};
/// What:
///     `crate::output::{ ask_question, confirm_screen, show_screen }` print and ask through the environment.
/// Why:
///     Every choice and confirmation goes through the one asking path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askQuestion, confirmScreen, showScreen } from './output.ts';
/// ```
use crate::output::{
    ask_question,
    confirm_screen,
    show_screen,
};
/// What:
///     `crate::rule_shapes::action_flipped` returns the opposite of an allow or block action.
/// Why:
///     Changing an answer's action offers the opposite action in the confirmation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { actionFlipped } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::action_flipped;
/// What:
///     `crate::rule_shapes::rule_choice_from_rule` turns a stored answer into the screen
///     description of its action,
///     direction,
///     networks,
///     port and program.
/// Why:
///     The action confirmation names the old and new rule through these choices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceFromRule } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::rule_choice_from_rule;
/// What:
///     `wfwc_rule_core::screen::{ AnswerMeaning, Screen, delete_own_answer_confirmation_screen,
///     nothing_changed_screen, own_rule_change_screen, rule_action_screen,
///     rule_change_confirmation_screen }` are the answer meaning,
///     the Screen type and the screens for acting on,
///     changing and deleting one own answer.
/// Why:
///     Every word of changing or deleting one's own answer comes from the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, Screen, deleteOwnAnswerConfirmationScreen, nothingChangedScreen, ownRuleChangeScreen, ruleActionScreen, ruleChangeConfirmationScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    AnswerMeaning,
    Screen,
    delete_own_answer_confirmation_screen,
    nothing_changed_screen,
    own_rule_change_screen,
    rule_action_screen,
    rule_change_confirmation_screen,
};
/// What:
///     `wfwc_rule_core::screen::{ OwnAnswerDeletion, OwnRuleChange, RuleChangeConfirmation }`
///     are the deletion description,
///     the change choice screen data and the old-and-new confirmation data.
/// Why:
///     The delete confirmation,
///     the change menu and the action confirmation each take one of these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OwnAnswerDeletion, OwnRuleChange, RuleChangeConfirmation } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OwnAnswerDeletion,
    OwnRuleChange,
    RuleChangeConfirmation,
};
/// What:
///     `wfwc_rule_core::{ Action, Rule, Target }` are the allow or block action,
///     one stored answer and what it applies to.
/// Why:
///     Deleting and changing an own answer read its action and target,
///     and replacements are copies of the stored rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Rule, Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Rule,
    Target,
};
/// What:
///     `wfwc_service_messages::AnswerView` is one stored answer with its folder program count
///     and who decided it.
/// Why:
///     Deleting an own answer reads the other answers to count folder effects,
///     and the command receives the shown answers as these views.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::AnswerView;

/// What:
///     `wider_folder_action` finds the folder answer that decides again when a program answer is forgotten.
/// Why:
///     Forgetting a covered program answer says whether its folder answer still blocks or allows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function widerFolderAction(answers: AnswerView[], path: WindowsPath): Action | undefined
/// ```
fn wider_folder_action(
    answers: &[AnswerView],
    path: &wfwc_rule_core::WindowsPath,
) -> Option<Action> {
    let mut best_path: Option<wfwc_rule_core::WindowsPath> = None;
    let mut best_action: Option<Action> = None;
    for view in answers {
        let folder: &wfwc_rule_core::WindowsPath = match &view.rule.target {
            Target::Folder {
                path: folder_path,
            } => folder_path,
            _ => continue,
        };
        if !path.is_in_folder(folder) {
            continue;
        }
        let longer: bool = match &best_path {
            Some(current) => folder.as_str().len() > current.as_str().len(),
            None => true,
        };
        if longer {
            best_path = Some(folder.clone());
            best_action = Some(view.rule.action);
        }
    }
    return best_action;
}

/// What:
///     `deletion_value` builds the own-answer deletion screen value for one stored rule.
/// Why:
///     Deleting a program,
///     folder or port answer explains what happens that each covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deletionValue(answers: AnswerView[], rule: Rule): OwnAnswerDeletion
/// ```
fn deletion_value(
    answers: &[AnswerView],
    rule: &Rule,
    outbound_allows_without_rule: Option<bool>,
    other_rules: &Result<Vec<wfwc_service_messages::OtherRule>, String>,
) -> OwnAnswerDeletion {
    // `match` picks the target kind and builds its deletion description.
    match &rule.target {
        Target::Program {
            path,
            ..
        } => {
            // `Option<Action>` holds the folder answer that decides when this program answer is forgotten.
            let wider: Option<Action> = wider_folder_action(answers, path);
            // `match` turns the rule read result into a deciding rule and a failed-read flag.
            let (deciding_rule, other_rules_read_failed) = match other_rules {
                Ok(rules) => {
                    // `other_program_decision` picks the rule of Windows or another program for this path.
                    let found = other_program_decision(rules.as_slice(), path);
                    // A block wins over a folder allow; a folder block still wins over another rule's allow.
                    let chosen = match found {
                        Some(decision) if decision.action == Action::Block => Some(decision),
                        Some(decision) if wider.is_none() => Some(decision),
                        _ => None,
                    };
                    (chosen, false)
                }
                Err(_) => (None, true),
            };
            return OwnAnswerDeletion::Program {
                path: path.clone(),
                programs_without_answer_may_use_internet: outbound_allows_without_rule,
                wider_folder_action: wider,
                deciding_rule,
                other_rules_read_failed,
            };
        }
        Target::Folder {
            path,
        } => {
            let mut count: usize = 0;
            for view in answers {
                if view.rule == *rule {
                    count = usize::try_from(view.folder_program_count.unwrap_or(0)).unwrap_or(0);
                }
            }
            // `match` lists deciding rules for uncovered programs or reports that reading failed.
            let (decisions, other_rules_read_failed) = match other_rules {
                Ok(rules) => (
                    other_folder_decisions(answers, rules.as_slice(), path),
                    false,
                ),
                Err(_) => (Vec::new(), true),
            };
            return OwnAnswerDeletion::Folder {
                path: path.clone(),
                program_count: count,
                programs_without_answer_may_use_internet: outbound_allows_without_rule,
                programs_with_own_decision: programs_with_own_decision(answers, path),
                other_rule_decisions: decisions,
                other_rules_read_failed,
            };
        }
        Target::Port {
            port,
            ..
        } => {
            let (other_rule_name, other_rules_read_failed) = match other_rules {
                Ok(rules) => (other_incoming_allow_on_port(rules, *port, true), false),
                Err(_) => (None, true),
            };
            return OwnAnswerDeletion::Port {
                port: *port,
                other_rule_name,
                other_rules_read_failed,
            };
        }
    }
}

/// What:
///     `confirm_answer_change` confirms and applies one replacement of the person's own rule.
/// Why:
///     Both action and duration changes use the same confirmation and structured request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmAnswerChange(env: Environment, seen: Rule, replacement: Rule, confirmation: RuleChangeConfirmation, yes: boolean): number
/// ```
fn confirm_answer_change(
    env: &mut dyn Environment,
    seen: &Rule,
    replacement: Rule,
    confirmation: RuleChangeConfirmation,
    yes: bool,
) -> i32 {
    let screen: Screen = rule_change_confirmation_screen(&confirmation);
    if !confirm_screen(env, &screen, yes) {
        return 1;
    }
    let change: ConfirmedChange = ConfirmedChange::ChangeAnswer {
        seen: seen.clone(),
        replacement: replacement.clone(),
    };
    return perform_confirmed_change(env, &change, ChangeKind::RuleChange, Some(&replacement));
}

/// What:
///     `change_action` asks and applies the opposite action for one stored rule.
/// Why:
///     Changing an answer's action needs the same `y` confirmation as every change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeAction(env: Environment, rule: Rule, yes: boolean): number
/// ```
fn change_action(
    env: &mut dyn Environment,
    rule: &Rule,
    yes: bool,
) -> i32 {
    let new_action: Action = action_flipped(rule.action);
    // `.clone()` copies the stored rule so the replacement can change one field
    // while the seen rule keeps the old action.
    let mut replacement: Rule = rule.clone();
    replacement.action = new_action;
    let confirmation: RuleChangeConfirmation = RuleChangeConfirmation {
        name: rule_name_text(rule),
        old: rule_choice_from_rule(rule),
        new: rule_choice_from_rule(&replacement),
    };
    return confirm_answer_change(env, rule, replacement, confirmation, yes);
}

/// What:
///     `rule_name_text` names a stored rule in a change confirmation.
/// Why:
///     A rule change confirmation starts with a quoted name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleNameText(rule: Rule): string
/// ```
fn rule_name_text(rule: &Rule) -> String {
    // `match` picks a readable name for each target kind.
    match &rule.target {
        Target::Program {
            path,
            ..
        } => {
            let name: Option<&str> = path.file_name();
            return match name {
                Some(text) => text.to_string(),
                None => path.as_str().to_string(),
            };
        }
        Target::Folder {
            path,
        } => return path.as_str().to_string(),
        Target::Port {
            port,
            ..
        } => return format!("port {port}"),
    }
}

/// What:
///     `run_own_rule` asks whether to delete or change one of the person's own answers and does it.
/// Why:
///     `wfwc rules` followed by a number and `d` or `c` ends here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runOwnRule(env: Environment, rule: Rule, answers: AnswerView[], yes: boolean): number
/// ```
pub fn run_own_rule(
    env: &mut dyn Environment,
    rule: &Rule,
    answers: &[AnswerView],
    yes: bool,
) -> i32 {
    // The action screen asks delete,
    // change or leaving the answer alone.
    let action_screen: Screen = rule_action_screen();
    let action: AnswerMeaning = ask_question(env, &action_screen);
    // What:     `match` over `AnswerMeaning` runs the delete or change arm;
    //           `_` catches every other answer, such as Enter, and leaves the rule alone.
    // Why:      Nothing changes unless the person chose delete or change explicitly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (action.kind) { case 'delete': ...; case 'change': ...; default: showScreen(env, nothingChangedScreen()); return 1; }
    // ```
    match action {
        AnswerMeaning::Delete => {
            let outbound_allows: Option<bool> = readable_outbound_default(env);
            let other_rules: Result<Vec<wfwc_service_messages::OtherRule>, String> =
                env.all_other_rules();
            let deletion: OwnAnswerDeletion =
                deletion_value(answers, rule, outbound_allows, &other_rules);
            let screen: Screen = delete_own_answer_confirmation_screen(&deletion);
            if !confirm_screen(env, &screen, yes) {
                return 1;
            }
            let change: ConfirmedChange = ConfirmedChange::DeleteAnswer {
                seen: rule.clone(),
            };
            return perform_confirmed_change(env, &change, ChangeKind::OwnAnswerDelete, Some(rule));
        }
        AnswerMeaning::Change => {
            let own_change: OwnRuleChange = OwnRuleChange {
                rule: rule.clone(),
            };
            let now: i64 = env.now_unix_seconds();
            let screen: Screen = own_rule_change_screen(&own_change, now);
            let meaning: AnswerMeaning = ask_question(env, &screen);
            let AnswerMeaning::Choose {
                index,
            } = meaning
            else {
                let left: Screen = nothing_changed_screen();
                show_screen(env, &left);
                return 1;
            };
            if index == 1 {
                return change_action(env, rule, yes);
            }
            if index == 2 {
                return change_duration(env, rule, yes);
            }
            let left: Screen = nothing_changed_screen();
            show_screen(env, &left);
            return 1;
        }
        _ => {
            let left: Screen = nothing_changed_screen();
            show_screen(env, &left);
            return 1;
        }
    }
}
