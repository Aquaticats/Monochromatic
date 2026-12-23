//! What:
//!     Screens for `wfwc rules`:
//!     the person's rule list,
//!     an empty list,
//!     choosing between rules with one name,
//!     the delete confirmation and the hint after leaving the list.
//! Why:
//!     Rules are listed and changed through the same screens that write all other text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rulesListScreen(list: RulesList, now: number): Screen
//! export function ruleChoicesScreen(list: RuleChoiceList): Screen
//! ```

/// What:
///     `crate::rule::{ Action, Direction }` are the stored rule's action and traffic direction.
/// Why:
///     The rule choice description and deletion consequence depend on direction and action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Direction,
};
/// What:
///     `crate::screen::left_alone::{ left_alone_folder_rows, left_alone_folders_screen, left_alone_summary_lines }`
///     write the summary and folder sections about rules the take-over left alone.
/// Why:
///     Keeping those lines in one module lets `wfwc rules` and its search show the same sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { leftAloneFolderRows, leftAloneFoldersScreen, leftAloneSummaryLines } from './left_alone.ts';
/// ```
use crate::screen::left_alone::{
    left_alone_folder_section,
    left_alone_folders_screen,
    left_alone_summary_lines,
};
/// What:
///     `crate::screen::question::{ confirmation_question, rule_action_question, rule_choice_question }`
///     build the questions a rules screen ends with.
/// Why:
///     Choosing a rule,
///     choosing delete or change,
///     and confirming deletion all use the shared question values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmationQuestion, ruleActionQuestion, ruleChoiceQuestion } from './question.ts';
/// ```
use crate::screen::question::{
    confirmation_question,
    rule_action_question,
    rule_choice_question,
};
/// What:
///     `crate::screen::rows::max_index_digits` gives one number width for every visible row.
/// Why:
///     Own and unanswered rows share one column so a number reads clearly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maxIndexDigits } from './rows.ts';
/// ```
use crate::screen::rows::max_index_digits;
/// What:
///     `crate::screen::rule_choices::rule_choice_rows` and
///     `crate::screen::rule_rows::rule_rows` lay out the rows of the rules screens.
/// Why:
///     Every rules screen uses the same aligned row builders and description words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceRows } from './rule_choices.ts';
/// ```
use crate::screen::rule_choices::rule_choice_rows;
/// What:
///     `crate::screen::rule_order::{ hidden_unanswered_count, shown_rule_positions }` order the list
///     and count the hidden unanswered answers.
/// Why:
///     Own answers come first and the cap keeps the screen usable while naming the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hiddenUnansweredCount, shownRulePositions } from './rule_order.ts';
/// ```
use crate::screen::rule_order::{
    hidden_unanswered_count,
    shown_rule_positions,
};
/// What:
///     `crate::screen::rule_rows::rule_rows_from` lays out the person's own rule rows with one shared number width.
/// Why:
///     `wfwc rules` uses the aligned rule rows and keeps own numbers lining up with the unanswered group below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleRowsFrom } from './rule_rows.ts';
/// ```
use crate::screen::rule_rows::rule_rows_from;
/// What:
///     `crate::screen::stopped::{ command_line, notice_lines }` build command hints
///     and the first status notices.
/// Why:
///     Rules screens share the command weight and status warning block with stopped screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine, noticeLines } from './stopped.ts';
/// ```
use crate::screen::stopped::{
    command_line,
    notice_lines,
};
/// What:
///     `crate::screen::text::{ count_word, sanitize_external }` spell small counts
///     and make the search words safe.
/// Why:
///     The rule choice heading starts `Two rules` and echoes the typed words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { countWord, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    count_word,
    sanitize_external,
};
/// What:
///     `crate::screen::unanswered_group::unanswered_group_lines` writes the group sentence and compact rows.
/// Why:
///     Answers nobody gave sit together below the person's own decisions without repeating the restart phrase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unansweredGroupLines } from './unanswered_group.ts';
/// ```
use crate::screen::unanswered_group::unanswered_group_lines;
/// What:
///     `crate::screen::values` holds the rule list,
///     rule choice and deletion values.
/// Why:
///     These screens take prepared rule records rather than reading Windows or stored files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice, RuleChoiceList, RuleDeletion, RulesList } from './values.ts';
/// ```
use crate::screen::values::{
    RuleChoice,
    RuleChoiceList,
    RuleDeletion,
    RuleEntry,
    RulesList,
};
/// What:
///     `crate::screen::{ Emphasis, Line, Screen, Span }` are the screen structure and layout pieces.
/// Why:
///     Each rules screen is lines of emphasised spans plus an optional question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Emphasis, Line, Screen, Span } from './screen.ts';
/// ```
use crate::screen::{
    Emphasis,
    Line,
    Screen,
    Span,
};

/// What:
///     `rules_empty_lines` writes the lines used when the person has stored no rules yet.
/// Why:
///     Both the empty rules list and the standalone empty screen share these two lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesEmptyLines(): Line[]
/// ```
fn rules_empty_lines() -> Vec<Line> {
    return Vec::from([
        Line::plain("  You have not decided anything yet."),
        command_line("  See what was stopped:  ", "wfwc", ""),
    ]);
}

/// What:
///     `rules_empty_screen` says the person has not decided anything yet and points to `wfwc`.
/// Why:
///     The accepted further screen for an empty rules list uses these exact words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesEmptyScreen(): Screen
/// ```
pub fn rules_empty_screen() -> Screen {
    return Screen::new(rules_empty_lines(), None);
}

/// What:
///     `rules_list_screen` lists the person's stored rules with aligned rows and asks for a number.
/// Why:
///     `wfwc rules` shows what the person decided,
///     how long each answer lasts and any followed update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesListScreen(list: RulesList, now: number): Screen
/// ```
pub fn rules_list_screen(
    list: &RulesList,
    now_unix_seconds: i64,
) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let notices: Vec<Line> = notice_lines(&list.notices, true);
    if !notices.is_empty() {
        for notice_line in notices {
            lines.push(notice_line);
        }
        lines.push(Line::empty());
    }
    if list.entries.is_empty() {
        for empty_line in rules_empty_lines() {
            lines.push(empty_line);
        }
        if list.left_alone_count > 0 {
            lines.push(Line::empty());
            for summary_line in left_alone_summary_lines(list.left_alone_count) {
                lines.push(summary_line);
            }
        }
        return Screen::new(lines, None);
    }
    // `Vec::new()` starts the answered-by flags empty; `bool` says whether nobody answered one answer.
    let mut unanswered_flags: Vec<bool> = Vec::new();
    for entry in &list.entries {
        unanswered_flags.push(entry.nobody_answered);
    }
    let shown_positions: Vec<usize> = shown_rule_positions(unanswered_flags.as_slice());
    let hidden: usize = hidden_unanswered_count(unanswered_flags.as_slice());
    // Collect shown entries in display order; `Vec::new()` starts both groups empty.
    let mut own_entries: Vec<RuleEntry> = Vec::new();
    let mut unanswered_entries: Vec<RuleEntry> = Vec::new();
    for position in &shown_positions {
        // `*position` copies the zero-based index out of the borrow for the slice lookup.
        let entry: &RuleEntry = &list.entries[*position];
        if entry.nobody_answered {
            unanswered_entries.push(entry.clone());
            continue;
        }
        own_entries.push(entry.clone());
    }
    let total_shown: usize = shown_positions.len();
    let max_digits: usize = max_index_digits(total_shown);
    if !own_entries.is_empty() {
        let heading_spans: Vec<Span> = Vec::from([
            Span::plain("  "),
            Span::styled("What you decided:", Emphasis::Heading),
        ]);
        lines.push(Line::new(heading_spans));
        lines.push(Line::empty());
        for row_line in rule_rows_from(&own_entries, now_unix_seconds, true, 1, max_digits) {
            lines.push(row_line);
        }
    }
    if !unanswered_entries.is_empty() {
        if !own_entries.is_empty() {
            lines.push(Line::empty());
        }
        let first_unanswered: usize = own_entries.len() + 1;
        for group_line in unanswered_group_lines(
            unanswered_entries.as_slice(),
            now_unix_seconds,
            first_unanswered,
            max_digits,
            hidden,
        ) {
            lines.push(group_line);
        }
    }
    lines.push(Line::empty());
    if hidden > 0 {
        lines.push(command_line(
            "  To find one of them:  ",
            "wfwc rules <words from its path>",
            "",
        ));
    } else {
        lines.push(command_line(
            "  To find one in the list:  ",
            "wfwc rules <words from its path>",
            "",
        ));
    }
    if list.left_alone_count > 0 {
        lines.push(Line::empty());
        for summary_line in left_alone_summary_lines(list.left_alone_count) {
            lines.push(summary_line);
        }
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(rule_choice_question(total_shown)));
}

/// What:
///     `rule_choices_screen` shows every rule matching some words and asks for a number.
/// Why:
///     Two rules with one name are told apart before either is changed or deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleChoicesScreen(list: RuleChoiceList): Screen
/// ```
pub fn rule_choices_screen(list: &RuleChoiceList) -> Screen {
    if list.choices.is_empty() && !list.folders_left_alone.is_empty() {
        return left_alone_folders_screen(&list.folders_left_alone);
    }
    let mut lines: Vec<Line> = Vec::new();
    let count: usize = list.choices.len();
    let count_text: String = count_word(count);
    let noun: &str = if count == 1 { "rule" } else { "rules" };
    let verb: &str = if count == 1 { "is" } else { "are" };
    let rule_name: String = sanitize_external(&list.name);
    // An inside name is hidden, so the heading starts with no quoted name.
    let first_sentence: String = if list.name.trim().is_empty() {
        format!("  {count_text} {noun} {verb} listed below.")
    } else {
        format!("  {count_text} {noun} {verb} named \"{rule_name}\".")
    };
    let mut windows_count: usize = 0;
    for choice in &list.choices {
        if choice.came_with_windows {
            windows_count += 1;
        }
    }
    let second_sentence: Option<String> = if windows_count == 0 {
        None
    } else if windows_count == count {
        if count == 1 {
            Some("It came with Windows.".to_string())
        } else if count == 2 {
            Some("Both came with Windows.".to_string())
        } else {
            Some("All came with Windows.".to_string())
        }
    } else {
        Some("Some came with Windows.".to_string())
    };
    let heading: String = match second_sentence {
        Some(sentence) => format!("{first_sentence} {sentence}"),
        None => first_sentence,
    };
    lines.push(Line::plain(&heading));
    lines.push(Line::empty());
    for row_line in rule_choice_rows(&list.choices, &list.left_alone_reasons) {
        lines.push(row_line);
    }
    if !list.folders_left_alone.is_empty() {
        lines.push(Line::empty());
        for folder_line in left_alone_folder_section(&list.folders_left_alone) {
            lines.push(folder_line);
        }
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(rule_choice_question(count)));
}

/// What:
///     `rule_action_screen` asks whether the chosen rule is deleted or changed.
/// Why:
///     After a number picks one rule,
///     the screen shows only the `d`,
///     `c` or Enter question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleActionScreen(): Screen
/// ```
pub fn rule_action_screen() -> Screen {
    let lines: Vec<Line> = Vec::new();
    return Screen::new(lines, Some(rule_action_question()));
}

/// What:
///     `people_network_phrase` names the people a visitors rule covers,
///     such as `public networks` or `your home network`.
/// Why:
///     Deleting a port rule says which people can no longer reach the port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function peopleNetworkPhrase(rule: RuleChoice): string
/// ```
fn people_network_phrase(rule: &RuleChoice) -> String {
    if rule.networks.public && !rule.networks.private && !rule.networks.domain {
        return "public networks".to_string();
    }
    if rule.networks.private && !rule.networks.public && !rule.networks.domain {
        return "your home network".to_string();
    }
    if rule.networks.private && rule.networks.public && rule.networks.domain {
        return "any network".to_string();
    }
    return crate::screen::rule_choices::network_phrase(&rule.networks);
}

/// What:
///     `deletion_consequence_text` writes what changes when one existing rule is deleted.
/// Why:
///     Deleting a public port rule says public networks lose the port while home keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deletionConsequenceText(deletion: RuleDeletion): string
/// ```
fn deletion_consequence_text(deletion: &RuleDeletion) -> String {
    let rule: &RuleChoice = &deletion.rule;
    // `match` handles incoming visitors rules and outgoing program rules separately.
    match rule.direction {
        Direction::Incoming => {
            let port_choice: Option<u16> = rule.local_port.or(rule.remote_port);
            let Some(port_number) = port_choice else {
                return "The rule no longer applies.".to_string();
            };
            let people: String = people_network_phrase(rule);
            if rule.action == Action::Allow {
                let base: String = format!(
                    "This removes the rule that let people on {people} reach port {port_number}."
                );
                if deletion.home_still_reaches {
                    return format!("{base} Home still can.");
                }
                return format!("{base} Then Windows decides.");
            }
            return format!(
                "This removes the rule that kept out people on {people} on port {port_number}. Then Windows decides."
            );
        }
        Direction::Outgoing => {
            let name: String = match &rule.program_path {
                Some(path) => crate::screen::rows::program_file_name(path),
                None => "That program".to_string(),
            };
            if rule.action == Action::Allow {
                return format!(
                    "This removes the rule that let {name} use the internet. Then Windows decides."
                );
            }
            return format!(
                "This removes the rule that kept {name} off the internet. Then Windows decides."
            );
        }
    }
}

/// What:
///     `delete_rule_confirmation_screen` explains a deletion and asks for `y` or Enter.
/// Why:
///     Deleting one of two same-named rules is confirmed after the person chose delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteRuleConfirmationScreen(deletion: RuleDeletion): Screen
/// ```
pub fn delete_rule_confirmation_screen(deletion: &RuleDeletion) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::empty());
    let consequence: String = deletion_consequence_text(deletion);
    lines.push(Line::plain(&format!("  {consequence}")));
    if deletion.rule.came_with_windows {
        lines.push(Line::plain(
            "  This rule came with Windows. An update of Windows may bring it back.",
        ));
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

/// What:
///     `rules_search_hint_screen` tells the person how to search any other rule on this PC.
/// Why:
///     After the rules list question is left with Enter,
///     this line names `wfwc rules <words>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesSearchHintScreen(): Screen
/// ```
pub fn rules_search_hint_screen() -> Screen {
    let lines: Vec<Line> = Vec::from([command_line(
        "  To find any other rule on this PC:  ",
        "wfwc rules file sharing",
        "",
    )]);
    return Screen::new(lines, None);
}
