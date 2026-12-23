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
///     `crate::cmd_rules_left_alone::run_left_alone_search` runs the `left alone` phrase.
/// Why:
///     The all-at-once list has its own numbered action flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runLeftAloneSearch } from './cmd_rules_left_alone.ts';
/// ```
use crate::cmd_rules_left_alone::run_left_alone_search;
/// What:
///     `crate::cmd_rules_list::show_own_rules` shows matched own answers.
/// Why:
///     The search asks their number question through the list flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { showOwnRules } from './cmd_rules_list.ts';
/// ```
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
///     `crate::kept_reasons::{ folders_matching_words, is_left_alone_search, kept_reason_for, read_takeover_kept }`
///     match kept reasons and find kept folders by words.
/// Why:
///     The search shows why a rule stayed and finds folders left as they were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { foldersMatchingWords, isLeftAloneSearch, keptReasonFor, leftAloneList, readTakeoverKept } from './kept_reasons.ts';
/// ```
use crate::kept_reasons::{
    folders_matching_words,
    is_left_alone_search,
    kept_reason_for,
    read_takeover_kept,
};
/// What:
///     `crate::other_rules::matching_other_rules` filters rules by words in their names or program paths.
/// Why:
///     The same words find rules regardless of order and letter case,
///     with rules named by the words listed before those about a matching program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { matchingOtherRules } from './other_rules.ts';
/// ```
use crate::other_rules::matching_other_rules;
/// What:
///     `crate::output::{ ask_question, show_screen }` print a screen and read the chosen number.
/// Why:
///     The search asks for a number and prints its failure and nothing-changed screens
///     through the environment.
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
///     `crate::saved::{ RulesListKind, SavedRulesList }` are the kind of saved list and the list
///     itself saved per person.
/// Why:
///     A typed number after `wfwc rules` picks the line the person saw,
///     so the found rules are saved before the number is asked.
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
///     `wfwc_rule_core::Target` is what a stored answer applies to:
///     a program path,
///     a folder path or a port with its protocol.
/// Why:
///     The search matches typed words against the program or folder path or the port text of own answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Target;
/// What:
///     `wfwc_rule_core::screen::RuleChoice` describes one found rule for the screen.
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
///     `wfwc_service_messages::{ AnswerView, OtherRule }` are one stored answer with its facts
///     and every property of a found Windows or other-program rule.
/// Why:
///     The search matches own answers by their targets,
///     and acting on a chosen line needs the exact other rule the person saw.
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
///     `own_answer_matches` says whether one stored answer's target text contains every typed word.
/// Why:
///     `wfwc rules <words>` finds the person's own answers,
///     matching program or folder paths and port numbers without case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownAnswerMatches(view: AnswerView, loweredWords: string[]): boolean
/// ```
fn own_answer_matches(
    view: &AnswerView,
    lowered_words: &[String],
) -> bool {
    // What:     `match` over the target reads a shared `path` field from either the Program or
    //           Folder variant (`|` joins two patterns in one arm), or builds `port <n>` for a Port.
    //           `.to_lowercase()` copies the borrowed text into a new lower-case `String`.
    // Why:      One search phrase matches all three target kinds, and case does not matter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string;
    // if (target.kind === 'program' || target.kind === 'folder') text = target.path.toLowerCase();
    // else text = `port ${target.port}`;
    // ```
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
    for word in lowered_words {
        if !text.contains(word.as_str()) {
            return false;
        }
    }
    return true;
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
pub fn run_rules_search(
    env: &mut dyn Environment,
    words: &str,
    yes: bool,
) -> i32 {
    // The exact all-at-once phrase wins before any name search.
    if is_left_alone_search(words) {
        return run_left_alone_search(env, yes);
    }
    // What:     `.split_whitespace()` walks the words without allocating,
    //           `.to_lowercase()` copies each one into an owned lower-case `String`,
    //           and `Vec::new()` starts the owned list they go into.
    // Why:      Both own answers and Windows rules are matched without letter case,
    //           and all typed words must appear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loweredWords: string[] = words.split(/\s+/).map(word => word.toLowerCase());
    // ```
    let mut lowered_words: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        lowered_words.push(word.to_lowercase());
    }
    if !lowered_words.is_empty() {
        let answers_answer = env.service_answers();
        // `if let ... = ...` reads the answers only when the service gave a value;
        // a refusal or silence simply falls through to the other-rule search.
        if let crate::environment::ReadAnswer::Value(answers) = answers_answer {
            let mut matched: Vec<AnswerView> = Vec::new();
            for view in &answers.answers {
                if own_answer_matches(view, lowered_words.as_slice()) {
                    matched.push(view.clone());
                }
            }
            if !matched.is_empty() {
                // `_ => true` treats a refused or missing service state as recording on,
                // because the answer list already loaded and its screen needs a setting.
                let recording: bool = match env.service_state() {
                    crate::environment::ReadAnswer::Value(state) => state.recording,
                    _ => true,
                };
                return show_own_rules(env, matched.as_slice(), recording, yes);
            }
        }
    }
    // What:     `Result<Vec<OtherRule>, String>` is either the owned rule list in `Ok(list)`
    //           or the read error in `Err(message)`.
    // Why:      A failure to read Windows rules is shown on the change-failed screen
    //           and ends the search with code 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rules: OtherRule[];
    // try { rules = env.allOtherRules(); } catch (message) { showScreen(env, changeFailedScreen(message)); return 1; }
    // ```
    let rules_result: Result<Vec<OtherRule>, String> = env.all_other_rules();
    let rules: Vec<OtherRule> = match rules_result {
        Ok(list) => list,
        Err(message) => {
            let screen: Screen = change_failed_screen(message.as_str());
            show_screen(env, &screen);
            return 1;
        }
    };
    let kept = read_takeover_kept(env);
    let matches: Vec<OtherRule> = matching_other_rules(rules.as_slice(), words);
    let folders_left_alone = folders_matching_words(kept.folders.as_slice(), words);
    if matches.is_empty() && folders_left_alone.is_empty() {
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
    // `Vec::new()` starts the one reason per choice list empty.
    let mut reasons: Vec<Option<wfwc_rule_core::left_alone::LeftAloneReason>> = Vec::new();
    // A kept old rule has an inside name, which the heading must not show.
    let mut any_kept_reason: bool = false;
    for rule in &group {
        choices.push(rule_choice_from_other(rule));
        let reason = kept_reason_for(rule, &kept);
        if reason.is_some() {
            any_kept_reason = true;
        }
        reasons.push(reason);
    }
    let heading_name: String = if any_kept_reason {
        String::new()
    } else {
        name.clone()
    };
    let saved: SavedRulesList = SavedRulesList {
        kind: RulesListKind::Other,
        own_rules: Vec::new(),
        other_rules: group.clone(),
    };
    env.save_rules_list(&saved);
    let reasons_for_name: Vec<Option<wfwc_rule_core::left_alone::LeftAloneReason>> =
        reasons.clone();
    let list: RuleChoiceList = RuleChoiceList {
        name: heading_name,
        choices: choices.clone(),
        left_alone_reasons: reasons,
        folders_left_alone,
    };
    let screen: Screen = rule_choices_screen(&list);
    if group.is_empty() {
        show_screen(env, &screen);
        return 0;
    }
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
    // A kept old rule's confirmation also hides its inside name.
    let chosen_name: &str = match reasons_for_name.get(index - 1) {
        Some(Some(_)) => "",
        _ => name.as_str(),
    };
    return run_other_rule(env, chosen_name, other, choice, group.as_slice(), yes);
}
