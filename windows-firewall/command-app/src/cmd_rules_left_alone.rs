//! What:
//!     `wfwc rules left alone` lists what this wfwc left as it was and acts on a chosen number.
//! Why:
//!     One phrase shows every unchanged kept rule and folder grouped by reason,
//!     and the numbered rules can be changed or deleted here like any other list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runLeftAloneSearch(env: Environment, yes: boolean): number
//! ```

/// What:
///     `crate::cmd_other_change::run_other_rule` changes or deletes one chosen other rule.
/// Why:
///     The left-alone list hands one numbered rule to the other-rule flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOtherRule } from './cmd_other_change.ts';
/// ```
use crate::cmd_other_change::run_other_rule;
/// What:
///     `crate::environment::Environment` is the service and machine access.
/// Why:
///     The list reads Windows rules and the trusted report through the environment trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment } from './environment.ts';
/// ```
use crate::environment::Environment;
/// What:
///     `crate::kept_reasons::{ current_kept_rules, left_alone_list, read_takeover_kept }`
///     match kept reasons and build the screen list.
/// Why:
///     Only unchanged current rules keep a reason and kept folders become screen values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { currentKeptRules, leftAloneList, readTakeoverKept } from './kept_reasons.ts';
/// ```
use crate::kept_reasons::{
    current_kept_rules,
    left_alone_list,
    read_takeover_kept,
};
/// What:
///     `crate::output::{ ask_question, show_screen }` print a screen and read the chosen number.
/// Why:
///     A numbered rule asks for its number and a folder-only list just prints,
///     both through the environment.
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
///     `crate::saved::{ RulesListKind, SavedRulesList }` are the kind of saved list and the list
///     itself saved per person.
/// Why:
///     A typed number picks the line the person last saw,
///     so the shown kept rules are saved before the number is asked.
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
///     `wfwc_rule_core::screen::{ AnswerMeaning, Screen, change_failed_screen,
///     left_alone_none_screen, left_alone_screen, left_alone_shown_indices,
///     nothing_changed_screen }` are the left-alone screens and outcomes.
/// Why:
///     Every word shown or chosen comes from the one screen place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, Screen, ... } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    AnswerMeaning,
    Screen,
    change_failed_screen,
    left_alone_none_screen,
    left_alone_screen,
    left_alone_shown_indices,
    nothing_changed_screen,
};
/// What:
///     `wfwc_service_messages::OtherRule` is every property of a found rule.
/// Why:
///     Acting on a numbered line needs the exact rule the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::OtherRule;

/// What:
///     `run_left_alone_search` lists every unchanged kept rule and folder,
///     saves the shown rules and acts on a chosen number.
/// Why:
///     `wfwc rules left alone` must say when nothing was left,
///     group reasons once and let a numbered rule be changed or deleted here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runLeftAloneSearch(env: Environment, yes: boolean): number
/// ```
pub fn run_left_alone_search(
    env: &mut dyn Environment,
    yes: bool,
) -> i32 {
    // What:     `Result<Vec<OtherRule>, String>` is either the owned Windows rule list or the
    //           error text; `match` reads the list or prints the failure screen.
    // Why:      Without the current rules the kept reasons cannot be checked,
    //           and the command ends with code 1 instead of listing nothing.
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
    let current_kept = current_kept_rules(rules.as_slice(), &kept);
    let list = left_alone_list(rules.as_slice(), &kept);
    if list.rules.is_empty() && list.folders.is_empty() {
        let screen: Screen = left_alone_none_screen();
        show_screen(env, &screen);
        return 0;
    }
    let shown: Vec<usize> = left_alone_shown_indices(&list);
    let screen: Screen = left_alone_screen(&list);
    if shown.is_empty() {
        show_screen(env, &screen);
        return 0;
    }
    // `Vec::new()` starts the saved other rules empty.
    let mut shown_others: Vec<OtherRule> = Vec::new();
    // What:     `shown` holds row indexes; `current_kept.get(*index)` looks up each one and
    //           returns `Option<(OtherRule, reason)>`.
    //           `if let Some((other, _)) = ...` binds the rule and ignores the reason (`_`).
    // Why:      The saved list must hold exactly the rules behind the rows the person saw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const index of shown) { const entry = currentKept[index]; if (entry) shownOthers.push(structuredClone(entry.other)); }
    // ```
    for index in &shown {
        if let Some((other, _)) = current_kept.get(*index) {
            shown_others.push(other.clone());
        }
    }
    let saved: SavedRulesList = SavedRulesList {
        kind: RulesListKind::Other,
        own_rules: Vec::new(),
        other_rules: shown_others,
    };
    env.save_rules_list(&saved);
    let meaning: AnswerMeaning = ask_question(env, &screen);
    let AnswerMeaning::Choose {
        index,
    } = meaning
    else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let Some(row_index) = shown.get(index - 1) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let Some((other, _)) = current_kept.get(*row_index) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    let Some(row) = list.rules.get(*row_index) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    return run_other_rule(env, "", other, &row.choice, rules.as_slice(), yes);
}
