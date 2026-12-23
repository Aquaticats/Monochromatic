//! What:
//!     Finding rules of Windows and other programs by typed words and listing them as choices.
//! Why:
//!     A person can find,
//!     change and delete any rule on this PC without the built-in firewall window.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runRulesSearch(env: Environment, words: string, yes: boolean): number
//! ```

/// What:
///     `crate::cmd_other_change::run_other_rule` changes or deletes one chosen other rule.
/// Why:
///     The search picks the line and hands the exact rule to the other-rule flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOtherRule } from './cmd_other_change.ts';
/// ```
use crate::cmd_other_change::run_other_rule;
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use crate::cmd_rules_list::show_own_rules;
/// What:
///     `crate::environment::Environment` is the service and machine access.
/// Why:
///     Searching reads the rules through the environment trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::Environment;
/// What:
///     `crate::other_rules::matching_other_rules` filters rules by words in their names.
/// Why:
///     The same words find rules regardless of order and letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { matchingOtherRules } from './other_rules.ts';
/// ```
use crate::other_rules::matching_other_rules;
/// What:
///     `crate::output::{ ask_question, show_screen }` print and ask through the environment.
/// Why:
///     The search asks for a number and leaves on Enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askQuestion, showScreen } from './output.ts';
/// ```
use crate::output::{
    ask_question,
    show_screen,
};
/// What:
///     `crate::rule_shapes::rule_choice_from_other` describes a found rule for the screen.
/// Why:
///     The choices and later screens share one description builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceFromOther } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::rule_choice_from_other;
/// What:
///     `crate::saved::{ RulesListKind, SavedRulesList }` is the list saved per person.
/// Why:
///     A typed number after `wfwc rules` picks the line the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RulesListKind, SavedRulesList } from './saved.ts';
/// ```
use crate::saved::{
    RulesListKind,
    SavedRulesList,
};
/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
use wfwc_rule_core::Target;
/// What:
///     `wfwc_rule_core::RuleChoice` describes one found rule for the screen.
/// Why:
///     Each choice carries the rule's action,
///     direction,
///     networks,
///     port and program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::RuleChoice;
/// What:
///     `wfwc_rule_core::screen::{ AnswerMeaning, RuleChoiceList, Screen, change_failed_screen,
///     nothing_changed_screen, other_rules_empty_screen, rule_choices_screen }` are the search screens.
/// Why:
///     Every word of finding a rule comes from the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, RuleChoiceList, Screen, ... } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    AnswerMeaning,
    RuleChoiceList,
    Screen,
    change_failed_screen,
    nothing_changed_screen,
    other_rules_empty_screen,
    rule_choices_screen,
};
/// What:
///     `wfwc_service_messages::OtherRule` is every property of a found rule.
/// Why:
///     Acting on a chosen line needs the exact rule the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    OtherRule,
};

/// What:
///     `same_name_group` returns every matching rule whose display name equals the first one ignoring case.
/// Why:
///     Two rules with one name are listed together so either can be chosen and told apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameNameGroup(matches: OtherRule[]): OtherRule[]
/// ```
fn same_name_group(matches: &[OtherRule]) -> Vec<OtherRule> {
    let Some(first) = matches.first() else {
        return Vec::new();
    };
    let name: String = first.name.to_lowercase();
    // `Vec::new()` starts the group of same-named rules empty.
    let mut group: Vec<OtherRule> = Vec::new();
    for rule in matches {
        if rule.name.to_lowercase() == name {
            group.push(rule.clone());
        }
    }
    return group;
}

/// What:
///     `run_rules_search` finds rules by words,
///     lists one name's rules as choices and acts on the chosen line.
/// Why:
///     Finding a rule reads every rule once,
///     and changing or deleting one asks first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRulesSearch(env: Environment, words: string, yes: boolean): number
/// ```
fn own_answer_matches(
    view: &AnswerView,
    lowered_words: &[String],
) -> bool {
    let text: String = match &view.rule.target {
        Target::Program {
            path,
            ..
        }
        | Target::Folder {
            path,
        } => path.as_str().to_lowercase(),
        Target::Port {
            port,
            ..
        } => format!("port {port}"),
    };
    return lowered_words
        .iter()
        .all(|word| return text.contains(word.as_str()));
}

/// What:
///     This item carries the names and behaviour this file uses.
/// Why:
///     This file keeps its documentation beside the code.
pub fn run_rules_search(
    env: &mut dyn Environment,
    words: &str,
    yes: bool,
) -> i32 {
    let lowered_words: Vec<String> = words
        .split_whitespace()
        .map(|word| return word.to_lowercase())
        .collect();
    if !lowered_words.is_empty() {
        let answers_answer = env.service_answers();
        if let crate::environment::ReadAnswer::Value(answers) = answers_answer {
            let matched: Vec<AnswerView> = answers
                .answers
                .iter()
                .filter(|view| return own_answer_matches(view, lowered_words.as_slice()))
                .cloned()
                .collect();
            if !matched.is_empty() {
                let recording: bool = match env.service_state() {
                    crate::environment::ReadAnswer::Value(state) => state.recording,
                    _ => true,
                };
                return show_own_rules(env, matched.as_slice(), recording, yes);
            }
        }
    }
    let rules_result: Result<Vec<OtherRule>, String> = env.all_other_rules();
    let rules: Vec<OtherRule> = match rules_result {
        Ok(list) => list,
        Err(message) => {
            let screen: Screen = change_failed_screen(message.as_str());
            show_screen(env, &screen);
            return 1;
        }
    };
    let matches: Vec<OtherRule> = matching_other_rules(rules.as_slice(), words);
    if matches.is_empty() {
        let screen: Screen = other_rules_empty_screen(words);
        show_screen(env, &screen);
        return 0;
    }
    let group: Vec<OtherRule> = same_name_group(matches.as_slice());
    let name: String = match group.first() {
        Some(rule) => rule.name.clone(),
        None => words.to_string(),
    };
    // `Vec::new()` starts the choice list empty.
    let mut choices: Vec<RuleChoice> = Vec::new();
    for rule in &group {
        choices.push(rule_choice_from_other(rule));
    }
    let saved: SavedRulesList = SavedRulesList {
        kind: RulesListKind::Other,
        own_rules: Vec::new(),
        other_rules: group.clone(),
    };
    env.save_rules_list(&saved);
    let list: RuleChoiceList = RuleChoiceList {
        name: name.clone(),
        choices: choices.clone(),
        left_alone_reasons: Vec::new(),
        folders_left_alone: Vec::new(),
    };
    let screen: Screen = rule_choices_screen(&list);
    let meaning: AnswerMeaning = ask_question(env, &screen);
    let AnswerMeaning::Choose {
        index,
    } = meaning
    else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let Some(other) = group.get(index - 1) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let Some(choice) = choices.get(index - 1) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    return run_other_rule(env, name.as_str(), other, choice, group.as_slice(), yes);
}
