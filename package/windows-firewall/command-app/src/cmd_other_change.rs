//! What:
//!     Changing or deleting one rule of Windows or another program after `wfwc rules <words>` found it.
//! Why:
//!     Rules of Windows and other programs can be found,
//!     changed and deleted,
//!     naming whose rule it is before asking `y`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runOtherRule(env: Environment, name: string, other: OtherRule, choice: RuleChoice, group: OtherRule[], yes: boolean): number
//! ```

/// What:
///     `crate::change_flow::{ ChangeKind, perform_confirmed_change }` runs the confirmed change.
/// Why:
///     Deleting or changing an other rule shares the permission window and outcome path.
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
///     `crate::deletion_facts::{ home_still_reaches, other_program_rules, other_visitors_rule,
///     readable_outbound_default }` read other rules and Windows' outbound default.
/// Why:
///     Deleting a rule says when home still reaches it,
///     when another rule still lets visitors or the program through,
///     and what Windows does to programs with no rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homeStillReaches, otherProgramRules, otherVisitorsRule, readableOutboundDefault } from './deletion_facts.ts';
/// ```
use crate::deletion_facts::{
    home_still_reaches,
    other_program_rules,
    other_visitors_rule,
    readable_outbound_default,
};
/// What:
///     `crate::environment::{ ConfirmedChange, Environment }` are the change and machine types.
/// Why:
///     The confirmed change is sent as structured data.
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
///     `crate::output::{ ask_question, confirm_screen, show_screen }` print a screen,
///     read the chosen answer and ask `y` with the one confirmation rule.
/// Why:
///     Every choice and confirmation of an other rule goes through one asking path.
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
///     `crate::rule_shapes::{ action_flipped, other_rule_with_action, other_rule_with_networks,
///     other_rule_with_port, rule_choice_from_other }` build a replacement rule.
/// Why:
///     Each change replaces exactly the one property the person chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::{
    action_flipped,
    other_rule_with_action,
    other_rule_with_networks,
    other_rule_with_port,
    rule_choice_from_other,
};
/// What:
///     `wfwc_rule_core::screen::{ AnswerMeaning, AudienceChoice, OtherRuleChange, RuleChangeConfirmation,
///     RuleChoice, RuleDeletion, Screen, change_audience_screen, change_port_screen,
///     delete_rule_confirmation_screen, nothing_changed_screen, other_rule_change_screen,
///     rule_action_screen, rule_change_confirmation_screen }` are the answer meaning,
///     audience choices,
///     change and deletion data,
///     the Screen type and every screen for choosing,
///     changing and deleting another rule.
/// Why:
///     Every word of changing another rule comes from the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, AudienceChoice, OtherRuleChange, RuleChangeConfirmation, RuleChoice, RuleDeletion, Screen, changeAudienceScreen, changePortScreen, deleteRuleConfirmationScreen, nothingChangedScreen, otherRuleChangeScreen, ruleActionScreen, ruleChangeConfirmationScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    AnswerMeaning,
    AudienceChoice,
    OtherRuleChange,
    RuleChangeConfirmation,
    RuleChoice,
    RuleDeletion,
    Screen,
    change_audience_screen,
    change_port_screen,
    delete_rule_confirmation_screen,
    nothing_changed_screen,
    other_rule_change_screen,
    rule_action_screen,
    rule_change_confirmation_screen,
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
///     Delete and change send the exact rule the person saw,
///     and each change replaces only the one property the person chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;

/// What:
///     `confirm_other_change` confirms and applies one replacement of another rule.
/// Why:
///     Every change of another rule asks `y` with its old and new effect named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmOtherChange(env: Environment, name: string, seen: OtherRule, replacement: OtherRule, old: RuleChoice, yes: boolean): number
/// ```
fn confirm_other_change(
    env: &mut dyn Environment,
    name: &str,
    seen: &OtherRule,
    replacement: OtherRule,
    old: RuleChoice,
    yes: bool,
) -> i32 {
    // What:     `.to_string()` copies the borrowed name into an owned `String`;
    //           `.clone()` duplicates the old choice so the confirmation owns both sides.
    //           `rule_choice_from_other(&replacement)` describes the new rule.
    // Why:      The confirmation holds owned values and names the old and new effect as choices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const confirmation: RuleChangeConfirmation = { name: name, old: structuredClone(old), new: ruleChoiceFromOther(replacement) };
    // ```
    let confirmation: RuleChangeConfirmation = RuleChangeConfirmation {
        name: name.to_string(),
        old: old.clone(),
        new: rule_choice_from_other(&replacement),
    };
    let screen: Screen = rule_change_confirmation_screen(&confirmation);
    if !confirm_screen(env, &screen, yes) {
        return 1;
    }
    // What:     `Box::new(replacement)` stores the replacement rule on the heap behind one owner
    //           pointer; its siblings are `Rc` and `Arc`, which share ownership.
    // Why:      The change enum stays small while each variant owns its full rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const change: ConfirmedChange = { kind: 'change-other-rule', seen: structuredClone(seen), replacement: replacement };
    // ```
    let change: ConfirmedChange = ConfirmedChange::ChangeOtherRule {
        seen: seen.clone(),
        replacement: Box::new(replacement),
    };
    return perform_confirmed_change(env, &change, ChangeKind::RuleChange, None);
}

/// What:
///     `change_other_action` asks and applies the opposite action for one other rule.
/// Why:
///     Changing a Windows rule's action asks first and names whose rule it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeOtherAction(env: Environment, name: string, other: OtherRule, choice: RuleChoice, yes: boolean): number
/// ```
fn change_other_action(
    env: &mut dyn Environment,
    name: &str,
    other: &OtherRule,
    choice: &RuleChoice,
    yes: bool,
) -> i32 {
    let replacement: OtherRule = other_rule_with_action(other, action_flipped(other.action));
    return confirm_other_change(env, name, other, replacement, choice.clone(), yes);
}

/// What:
///     `change_other_port` asks for a new port and applies it to one other rule.
/// Why:
///     Changing a rule's port takes any port in the Windows range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeOtherPort(env: Environment, name: string, other: OtherRule, choice: RuleChoice, yes: boolean): number
/// ```
fn change_other_port(
    env: &mut dyn Environment,
    name: &str,
    other: &OtherRule,
    choice: &RuleChoice,
    yes: bool,
) -> i32 {
    let screen: Screen = change_port_screen();
    let meaning: AnswerMeaning = ask_question(env, &screen);
    // What:     `let AnswerMeaning::NewPort { port } = meaning else { ... }` takes the typed port
    //           or runs the `else` branch and returns 1.
    // Why:      Leaving the question changes nothing,
    //           and the person sees the nothing-changed screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (meaning.kind !== 'new-port') { showScreen(env, nothingChangedScreen()); return 1; }
    // const port = meaning.port;
    // ```
    let AnswerMeaning::NewPort {
        port,
    } = meaning
    else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let replacement: OtherRule = other_rule_with_port(other, port);
    return confirm_other_change(env, name, other, replacement, choice.clone(), yes);
}

/// What:
///     `change_other_audience` shows the fixed audience choices and applies the chosen one.
/// Why:
///     Changing who a rule is for sets its networks and local-subnet limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeOtherAudience(env: Environment, name: string, other: OtherRule, choice: RuleChoice, yes: boolean): number
/// ```
fn change_other_audience(
    env: &mut dyn Environment,
    name: &str,
    other: &OtherRule,
    choice: &RuleChoice,
    yes: bool,
) -> i32 {
    let screen: Screen = change_audience_screen();
    let meaning: AnswerMeaning = ask_question(env, &screen);
    let AnswerMeaning::Choose {
        index,
    } = meaning
    else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    // `.get(index - 1)` returns the chosen audience or `None`;
    // `*audience` copies the borrowed choice out of the slice element.
    let Some(audience) = AudienceChoice::ALL.get(index - 1) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let networks: wfwc_rule_core::Networks = crate::rule_shapes::audience_networks(*audience);
    let mut replacement: OtherRule = other_rule_with_networks(other, networks);
    if *audience == AudienceChoice::HomeNetwork {
        replacement.remote_addresses = "LocalSubnet".to_string();
    } else {
        replacement.remote_addresses = "*".to_string();
    }
    return confirm_other_change(env, name, other, replacement, choice.clone(), yes);
}

/// What:
///     `delete_other_rule` confirms and deletes one other rule.
/// Why:
///     Deleting a rule of Windows says it may come back with an update and names whose rule it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteOtherRule(env: Environment, other: OtherRule, choice: RuleChoice, home: boolean, yes: boolean): number
/// ```
fn delete_other_rule(
    env: &mut dyn Environment,
    _name: &str,
    other: &OtherRule,
    choice: RuleChoice,
    group: &[OtherRule],
    yes: bool,
) -> i32 {
    let home: bool = home_still_reaches(group, other, &choice);
    // `Option<String>` is the other visitors rule's name when one still lets visitors in,
    // or `None` when none does.
    let visitors: Option<String> = other_visitors_rule(group, other, &choice);
    // `let (allows, blocks) = ...` unpacks the allowing and blocking rule names the helper returns.
    let (allows, blocks) = other_program_rules(group, other, &choice);
    let deletion: RuleDeletion = RuleDeletion {
        rule: choice.clone(),
        home_still_reaches: home,
        other_visitors_rule: visitors,
        other_allows_program: allows,
        other_blocks_program: blocks,
        windows_allows_programs_out: readable_outbound_default(env),
    };
    let screen: Screen = delete_rule_confirmation_screen(&deletion);
    if !confirm_screen(env, &screen, yes) {
        return 1;
    }
    let change: ConfirmedChange = ConfirmedChange::DeleteOtherRule {
        seen: other.clone(),
    };
    return perform_confirmed_change(env, &change, ChangeKind::RuleDelete, None);
}

/// What:
///     `run_other_rule` asks whether to delete or change one found rule and does it.
/// Why:
///     `wfwc rules <words>` followed by a number and `d` or `c` ends here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runOtherRule(env: Environment, name: string, other: OtherRule, choice: RuleChoice, group: OtherRule[], yes: boolean): number
/// ```
pub fn run_other_rule(
    env: &mut dyn Environment,
    name: &str,
    other: &OtherRule,
    choice: &RuleChoice,
    group: &[OtherRule],
    yes: bool,
) -> i32 {
    let action_screen: Screen = rule_action_screen();
    let action: AnswerMeaning = ask_question(env, &action_screen);
    // `match` picks delete, change or leaving the rule alone.
    match action {
        AnswerMeaning::Delete => {
            return delete_other_rule(env, name, other, choice.clone(), group, yes);
        }
        AnswerMeaning::Change => {
            let change: OtherRuleChange = OtherRuleChange {
                name: name.to_string(),
                rule: choice.clone(),
            };
            let screen: Screen = other_rule_change_screen(&change);
            let meaning: AnswerMeaning = ask_question(env, &screen);
            let AnswerMeaning::Choose {
                index,
            } = meaning
            else {
                let left: Screen = nothing_changed_screen();
                show_screen(env, &left);
                return 1;
            };
            let has_port: bool = choice.local_port.is_some() || choice.remote_port.is_some();
            if index == 1 {
                return change_other_action(env, name, other, choice, yes);
            }
            if has_port && index == 2 {
                return change_other_port(env, name, other, choice, yes);
            }
            return change_other_audience(env, name, other, choice, yes);
        }
        _ => {
            let left: Screen = nothing_changed_screen();
            show_screen(env, &left);
            return 1;
        }
    }
}
