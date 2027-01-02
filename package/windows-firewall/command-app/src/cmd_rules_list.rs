//! What:
//!     Listing what the person decided:
//!     the stored answers with their targets,
//!     folder counts and remaining times,
//!     and acting on the chosen line.
//! Why:
//!     `wfwc rules` shows the person's own answers first and keeps that list for typed numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runRulesList(env: Environment, yes: boolean): number
//! ```

/// What:
///     `crate::cmd_own_rule::run_own_rule` deletes or changes one of the person's answers.
/// Why:
///     The list command only picks the line and hands it to that flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOwnRule } from './cmd_own_rule.ts';
/// ```
use crate::cmd_own_rule::run_own_rule;
/// What:
///     `crate::environment::{ Environment, ReadAnswer }` are the service and machine access.
/// Why:
///     The list reads the service through the environment trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    ReadAnswer,
};
/// What:
///     `crate::kept_reasons::{ left_alone_counts, read_takeover_kept }` count folders and rules apart and read kept reasons.
/// Why:
///     The sentence at the end of `wfwc rules` says how many the take-over left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { leftAloneCounts, readTakeoverKept } from './kept_reasons.ts';
/// ```
use crate::kept_reasons::{
    left_alone_counts,
    read_takeover_kept,
};
/// What:
///     `crate::output::{ ask_question, show_screen }` print a screen and read the chosen number.
/// Why:
///     The rules list asks for a number and prints the search hint after Enter.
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
///     A typed number after `wfwc rules` picks the line the person last saw,
///     so the shown order must be saved before asking.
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
///     `wfwc_rule_core::screen::{ AnswerMeaning, FolderSummary, Screen, change_failed_screen,
///     nothing_changed_screen, rules_list_screen, rules_list_screen_with_left_alone,
///     rules_search_hint_screen, service_not_answering_screen, service_not_running_screen, shown_rule_positions }`
///     are the answer meanings,
///     the folder summary,
///     the Screen type,
///     the list and notice screens and the display-order helper.
/// Why:
///     The rules screen and its hint and notices come from the one screen place,
///     and the command maps typed numbers through the same shown positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning, FolderSummary, Screen, changeFailedScreen, nothingChangedScreen, rulesListScreen, rulesListScreenWithLeftAlone, rulesSearchHintScreen, serviceNotAnsweringScreen, serviceNotRunningScreen, shownRulePositions } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    AnswerMeaning,
    FolderSummary,
    Screen,
    change_failed_screen,
    nothing_changed_screen,
    rules_list_screen,
    rules_list_screen_with_left_alone,
    rules_search_hint_screen,
    service_not_answering_screen,
    service_not_running_screen,
    service_still_working_screen,
    shown_rule_positions,
};
/// What:
///     `wfwc_rule_core::screen::{ RuleEntry, RulesList }` are one screen row and the whole list
///     value the screen builder receives.
/// Why:
///     `entry_from_answer` builds one `RuleEntry` and `build_rules_list` fills the `RulesList`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleEntry, RulesList } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    RuleEntry,
    RulesList,
};
/// What:
///     `wfwc_rule_core::{ Rule, Target, WindowsPath }` are one stored answer,
///     what it applies to (a program,
///     a folder or a port) and the case-insensitive Windows path.
/// Why:
///     The row builder matches the target kind to read the product name,
///     folder summary or waiting program,
///     rewrites a path to disk case,
///     and the shown-order helper collects stored rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, AnswersView, ServiceStateView }` are one stored answer
///     with its folder count and deciding person,
///     the whole answers list and the service state.
/// Why:
///     The answers list carries remaining lives and folder program counts,
///     and the service state says whether recording is on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, AnswersView, ServiceStateView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    ServiceStateView,
};

/// What:
///     `entry_from_answer` builds one rule row value from one stored answer and its facts.
/// Why:
///     The row needs a product name,
///     folder count and waiting program that the stored rule does not carry.
///     `answers` are all decisions,
///     because one about a program in a folder takes it out of the decision about the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryFromAnswer(env: Environment, answers: AnswerView[], view: AnswerView): RuleEntry
/// ```
pub(crate) fn entry_from_answer(
    env: &mut dyn Environment,
    answers: &[AnswerView],
    view: &AnswerView,
) -> RuleEntry {
    // `Rule` is a copy of the stored answer with its path spelled as Windows writes it on disk.
    let mut rule: Rule = view.rule.clone();
    match &mut rule.target {
        Target::Program {
            path,
            ..
        }
        | Target::Folder {
            path,
        } => {
            // `disk_case_path` spells a stored program or folder path as Windows writes it on disk.
            let disk_text: String = crate::path_case::disk_case_path(path.as_str());
            *path = WindowsPath::new(disk_text.as_str());
        }
        Target::Port {
            ..
        } => {}
    }
    // What:     `Option<String>` is either `Some(text)` or `None`;
    //           this match reads the product name only for a program target and uses `None`
    //           for every other target (`_` catches them all).
    // Why:      The screen shows the program's product name when Windows knows one,
    //           and nothing for a folder or port.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const productName: string | undefined = view.rule.target.kind === 'program' ? env.describeProgram(view.rule.target.path).productName : undefined;
    // ```
    let product_name: Option<String> = match &rule.target {
        Target::Program {
            path,
            ..
        } => env.describe_program(path).product_name,
        _ => None,
    };
    let folder_summary: Option<FolderSummary> = match &rule.target {
        Target::Folder {
            path,
        } => Some(FolderSummary {
            program_count: usize::try_from(view.folder_program_count.unwrap_or(0)).unwrap_or(0),
            with_own_decision: crate::deletion_facts::programs_with_own_decision(answers, path),
            new_today: usize::try_from(view.folder_new_today).unwrap_or(0),
        }),
        _ => None,
    };
    let visitors_program: Option<String> = match &rule.target {
        Target::Port {
            port,
            protocol,
        } => {
            // What:     `*port` and `*protocol` copy the fields out of the borrowed target
            //           because `waiting_program` takes them by value.
            //           `match` names a known waiting program and keeps an unnamed listener
            //           under the unnamed-waiting text.
            // Why:      The row tells which program is listening without inventing a name
            //           for a listener Windows cannot name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const waiting = env.waitingProgram(port, protocol);
            // if (waiting.kind === 'value' && waiting.value.kind === 'named') return waitingProgramDisplayName(waiting.value.program, waiting.value.services);
            // if (waiting.kind === 'value' && waiting.value.kind === 'unnamed') return unnamedWaitingProgramText();
            // return undefined;
            // ```
            match env.waiting_program(*port, *protocol) {
                ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Named {
                    program,
                    services,
                }) => Some(wfwc_rule_core::screen::waiting_program_display_name(
                    &program,
                    services.as_slice(),
                )),
                ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Unnamed) => {
                    Some(wfwc_rule_core::screen::unnamed_waiting_program_text())
                }
                _ => None,
            }
        }
        _ => None,
    };
    return RuleEntry {
        rule,
        product_name,
        folder_summary,
        visitors_program,
        update_followed: None,
        nobody_answered: view.decided_by == wfwc_service_messages::DecidedBy::Countdown,
    };
}

/// What:
///     `ordered_shown_views` picks the answers the screen shows in its order:
///     the person's own answers first,
///     then at most five answers nobody gave.
///     `Vec<AnswerView>` owns the reordered copies;
///     its sibling `&[AnswerView]` would borrow the service reply while the caller needs a new list.
/// Why:
///     The screen and a typed number use one order,
///     and hidden unanswered answers stay out of the saved list and the lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function orderedShownViews(views: AnswerView[]): AnswerView[] {
///   const flags = views.map(v => v.decided_by === 'countdown');
///   return shownRulePositions(flags).map(i => views[i]);
/// }
/// ```
fn ordered_shown_views(views: &[AnswerView]) -> Vec<AnswerView> {
    // `Vec::new()` starts the flags for each answer empty; `bool` matches the shared position helper.
    let mut unanswered_flags: Vec<bool> = Vec::new();
    for view in views {
        unanswered_flags.push(view.decided_by == wfwc_service_messages::DecidedBy::Countdown);
    }
    let positions: Vec<usize> = shown_rule_positions(unanswered_flags.as_slice());
    // `Vec::new()` starts the ordered copies empty; `AnswerView` owns each cloned view.
    let mut ordered: Vec<AnswerView> = Vec::new();
    for position in positions {
        // `views.get` borrows the answer at a shown position; `None` cannot happen from these flags.
        let Some(view) = views.get(position) else {
            continue;
        };
        ordered.push(view.clone());
    }
    return ordered;
}

/// What:
///     `build_rules_list` turns the shown service replies into the screen list value.
/// Why:
///     The screen builder receives one plain list value in the same order the typed number uses.
///     After a search `views` are only the decisions that match.
///     A folder still counts the programs in it that have their own,
///     because their paths contain the path of the folder and match the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildRulesList(env: Environment, views: AnswerView[], recording: boolean): RulesList
/// ```
fn build_rules_list(
    env: &mut dyn Environment,
    views: &[AnswerView],
    recording: bool,
    left_alone: usize,
) -> RulesList {
    // `Vec::new()` starts the rule row list empty.
    let mut entries: Vec<RuleEntry> = Vec::new();
    for view in views {
        entries.push(entry_from_answer(env, views, view));
    }
    let notices: wfwc_rule_core::screen::StatusNotices = wfwc_rule_core::screen::StatusNotices {
        service_running: true,
        refusals_recorded: recording,
    };
    // `RulesList { ... }` wraps the rows and notices for the screen builder.
    return RulesList {
        entries,
        notices,
        left_alone_count: left_alone,
    };
}

/// What:
///     `rules_in_shown_order` collects the stored rules of the shown views in display order.
/// Why:
///     The saved list holds exactly the rules whose numbers the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesInShownOrder(views: AnswerView[]): Rule[]
/// ```
fn rules_in_shown_order(views: &[AnswerView]) -> Vec<Rule> {
    // `Vec::new()` starts the ordered stored rules empty.
    let mut rules: Vec<Rule> = Vec::new();
    for view in views {
        rules.push(view.rule.clone());
    }
    return rules;
}

/// What:
///     `show_own_rules` shows the given answers,
///     saves their shown order and acts on the chosen line.
/// Why:
///     Both `wfwc rules` and a search that finds answered and unanswered rules ask the same number question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showOwnRules(env: Environment, views: AnswerView[], recording: boolean, yes: boolean): number
/// ```
pub(crate) fn show_own_rules(
    env: &mut dyn Environment,
    views: &[AnswerView],
    recording: bool,
    yes: bool,
) -> i32 {
    let displayed: Vec<AnswerView> = ordered_shown_views(views);
    // The screen groups and caps the full reply itself, so it can report how many stayed hidden.
    let list: RulesList = build_rules_list(env, views, recording, 0);
    let rules: Vec<Rule> = rules_in_shown_order(displayed.as_slice());
    // `Vec::new()` builds the empty other-rules list; `.clone()` duplicates the owned rules
    // so the saved list and the local list do not share one vector.
    let saved: SavedRulesList = SavedRulesList {
        kind: RulesListKind::Own,
        own_rules: rules.clone(),
        other_rules: Vec::new(),
    };
    env.save_rules_list(&saved);
    let screen: Screen = rules_list_screen(&list, env.now_unix_seconds());
    let meaning: AnswerMeaning = ask_question(env, &screen);
    // `let AnswerMeaning::Choose { index } = meaning else { ... }` takes the typed number
    // or prints the search hint and returns 0 when the person pressed Enter.
    let AnswerMeaning::Choose {
        index,
    } = meaning
    else {
        let left: Screen = rules_search_hint_screen();
        show_screen(env, &left);
        return 0;
    };
    // `displayed` is the shown order the typed number points into.
    let Some(chosen) = displayed.get(index - 1) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    return run_own_rule(env, &chosen.rule, views, yes);
}

/// What:
///     `run_rules_list` shows the person's stored answers and handles the chosen line.
/// Why:
///     `wfwc rules` with no words lists only what the person decided,
///     without reading Windows' rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRulesList(env: Environment, yes: boolean): number
/// ```
pub fn run_rules_list(
    env: &mut dyn Environment,
    yes: bool,
) -> i32 {
    let state_answer: ReadAnswer<ServiceStateView> = env.service_state();
    // What:     `ReadAnswer<T>` is the service's three-way reply; `Value` carries the state,
    //           `Refused(reason)` a refusal and `NoAnswer` silence.
    // Why:      A refusal names its reason and silence gets the not-running screen;
    //           both stop the list with code 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stateAnswer = env.serviceState();
    // if (stateAnswer.kind === 'refused') { showScreen(env, changeFailedScreen(stateAnswer.reason)); return 1; }
    // if (stateAnswer.kind === 'no-answer') { showScreen(env, serviceNotRunningScreen()); return 1; }
    // const state: ServiceStateView = stateAnswer.value;
    // ```
    let state: ServiceStateView = match state_answer {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(reason) => {
            let screen: Screen = change_failed_screen(reason.as_str());
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::StillWorking => {
            let screen: Screen = service_still_working_screen();
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_running_screen();
            show_screen(env, &screen);
            return 1;
        }
    };
    let answers_answer: ReadAnswer<AnswersView> = env.service_answers();
    let answers: AnswersView = match answers_answer {
        ReadAnswer::Value(value) => value,
        ReadAnswer::Refused(reason) => {
            let screen: Screen = change_failed_screen(reason.as_str());
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::StillWorking => {
            let screen: Screen = service_still_working_screen();
            show_screen(env, &screen);
            return 1;
        }
        ReadAnswer::NoAnswer => {
            let screen: Screen = service_not_answering_screen();
            show_screen(env, &screen);
            return 1;
        }
    };
    let now: i64 = if answers.now_unix_seconds != 0 {
        answers.now_unix_seconds
    } else {
        env.now_unix_seconds()
    };
    let kept = read_takeover_kept(env);
    // What:     `unwrap_or_default()` takes the Windows rule list on success and otherwise
    //           builds the empty default list, dropping the error text.
    // Why:      Counting kept reasons should not fail the rules list when Windows rules
    //           cannot be read; only the left-alone count is lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current: OtherRule[] = kept.rules.length === 0 ? [] : (env.allOtherRules() ?? []);
    // ```
    let current = if kept.rules.is_empty() {
        Vec::new()
    } else {
        env.all_other_rules().unwrap_or_default()
    };
    let (folders_left, rules_left): (usize, usize) = left_alone_counts(current.as_slice(), &kept);
    let left_alone: usize = folders_left.saturating_add(rules_left);
    if answers.answers.is_empty() {
        // The answer list is empty, so the saved list and the shown list are both empty
        // apart from the kept count and all-good notices.
        let saved: SavedRulesList = SavedRulesList {
            kind: RulesListKind::Own,
            own_rules: Vec::new(),
            other_rules: Vec::new(),
        };
        env.save_rules_list(&saved);
        let empty_list: RulesList = RulesList {
            entries: Vec::new(),
            notices: wfwc_rule_core::screen::StatusNotices::all_good(),
            left_alone_count: left_alone,
        };
        let screen: Screen =
            rules_list_screen_with_left_alone(&empty_list, now, folders_left, rules_left);
        show_screen(env, &screen);
        return 0;
    }
    let displayed: Vec<AnswerView> = ordered_shown_views(answers.answers.as_slice());
    let ordered: Vec<Rule> = rules_in_shown_order(displayed.as_slice());
    let saved: SavedRulesList = SavedRulesList {
        kind: RulesListKind::Own,
        own_rules: ordered.clone(),
        other_rules: Vec::new(),
    };
    env.save_rules_list(&saved);
    // The screen gets every reply in stored order so its group can say how many it hid.
    let list: RulesList =
        build_rules_list(env, answers.answers.as_slice(), state.recording, left_alone);
    let screen: Screen = rules_list_screen_with_left_alone(&list, now, folders_left, rules_left);
    let meaning: AnswerMeaning = ask_question(env, &screen);
    let AnswerMeaning::Choose {
        index,
    } = meaning
    else {
        let hint: Screen = rules_search_hint_screen();
        show_screen(env, &hint);
        return 0;
    };
    let Some(rule) = ordered.get(index - 1) else {
        let left: Screen = nothing_changed_screen();
        show_screen(env, &left);
        return 1;
    };
    return run_own_rule(env, rule, answers.answers.as_slice(), yes);
}
