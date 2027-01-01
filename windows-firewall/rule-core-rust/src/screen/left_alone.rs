//! What:
//!     Screens that say why this wfwc left an older rule or folder as it was.
//! Why:
//!     The person finds those rules by searching and can list all of them at once,
//!     always seeing what each rule does,
//!     grouped by reason,
//!     in words a person who never saw inside a firewall understands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function leftAloneSummaryLines(count: number): Line[];
//! export function leftAloneFolderRows(folders: LeftAloneFolder[]): Line[];
//! export function leftAloneFoldersScreen(folders: LeftAloneFolder[]): Screen;
//! export function leftAloneShownIndices(list: LeftAloneList): number[];
//! export function leftAloneScreen(list: LeftAloneList): Screen;
//! export function leftAloneNoneScreen(): Screen;
//! ```

/// What:
///     `crate::left_alone::{ LEFT_ALONE_SEARCH_COMMAND, LeftAloneReason, person_reason }`
///     name the search phrase and write the cause sentence for each reason.
/// Why:
///     This screen place owns every word a person reads about a rule or folder left as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LEFT_ALONE_SEARCH_COMMAND, LeftAloneReason, personReason } from '../left_alone.ts';
/// ```
use crate::left_alone::{
    LEFT_ALONE_SEARCH_COMMAND,
    LeftAloneReason,
    person_reason,
};
/// What:
///     `crate::screen::Screen` is the lines and optional question this builder returns.
/// Why:
///     Every builder in the screen place returns one Screen value without printing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from '../screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::{ Emphasis, Line, Span }` build heading and row lines before wrapping.
/// Why:
///     Reason headings and compact rule rows use the same emphasised spans as every other screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Emphasis, Line, Span } from './layout.ts';
/// ```
use crate::screen::layout::{
    Emphasis,
    Line,
    Span,
};
/// What:
///     `crate::screen::question::rule_choice_question` builds the number question at the end.
/// Why:
///     The left-alone list has numbered rules that can be changed or deleted like any other list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceQuestion } from './question.ts';
/// ```
use crate::screen::question::rule_choice_question;
/// What:
///     `crate::screen::rows::{ max_index_digits, numbered_prefix }` align compact rule numbers.
/// Why:
///     Compact rows share the same number column as the rules list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maxIndexDigits, numberedPrefix } from './rows.ts';
/// ```
use crate::screen::rows::{
    max_index_digits,
    numbered_prefix,
};
/// What:
///     `crate::screen::rule_choices::{ rule_choice_description, rule_choice_detail }`
///     write what a rule does and the full path of its program.
/// Why:
///     A rule is shown as everywhere else in wfwc,
///     never by the older program's inside name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceDescription, ruleChoiceDetail } from './rule_choices.ts';
/// ```
use crate::screen::rule_choices::{
    rule_choice_description,
    rule_choice_detail,
};
/// What:
///     `crate::screen::stopped::command_line` builds a line that marks a command to type.
/// Why:
///     Hints and folder commands show the exact command with the folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine } from './stopped.ts';
/// ```
use crate::screen::stopped::command_line;
/// What:
///     `crate::screen::text::{ display_width, format_plural, sanitize_external }` measure columns,
///     speak counts and escape external names.
/// Why:
///     Rule paths and folder paths come from Windows records and must stay safe on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayWidth, formatPlural, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    display_width,
    format_plural,
    sanitize_external,
};
/// What:
///     `crate::screen::values::{ LeftAloneFolder, LeftAloneList, LeftAloneRuleRow, RuleChoice }`
///     are the values these screens show.
/// Why:
///     The command loop builds these plain values from the service's report reply and current rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftAloneFolder, LeftAloneList, LeftAloneRuleRow, RuleChoice } from './values.ts';
/// ```
use crate::screen::values::{
    LeftAloneFolder,
    LeftAloneList,
    LeftAloneRuleRow,
    RuleChoice,
};

/// The spaces before a reason line under a numbered choice row.
const REASON_INDENT: usize = 7;
/// The spaces before a folder path line in a left-alone section.
const FOLDER_PATH_INDENT: usize = 4;
/// The spaces before a reason or command line under a folder path.
const FOLDER_REASON_INDENT: usize = 6;
/// The spaces between the widest compact description and its path detail.
const COMPACT_DESCRIPTION_GAP: usize = 6;
/// How many rules the left-alone list shows before counting the rest,
/// the same room the rules list gives the unanswered group.
const MAX_RULES_SHOWN: usize = 5;
/// How many folders the left-alone list shows before counting the rest.
const MAX_FOLDERS_SHOWN: usize = 5;

/// What:
///     `left_alone_none_screen` says this wfwc left no older rule or folder as it was.
/// Why:
///     Typing `wfwc rules left alone` when nothing stayed must not say that no rule matches those words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneNoneScreen(): Screen {
///   return screen([plain('  This wfwc left no rule or folder as it was.'), blank,
///     commandLine('  See what you have decided:  ', 'wfwc rules', '')], undefined);
/// }
/// ```
pub fn left_alone_none_screen() -> Screen {
    // `Vec::from([...])` builds the owned line list from a fixed array;
    // `None` is the absent variant of `Option`: this screen asks no question.
    let lines: Vec<Line> = Vec::from([
        Line::plain("  This wfwc left no rule or folder as it was."),
        Line::empty(),
        command_line("  See what you have decided:  ", "wfwc rules", ""),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `left_alone_summary_lines` writes the two-line sentence at the end of `wfwc rules`
///     when this wfwc left something as it was.
/// Why:
///     A person sees how many there are and exactly what to type to find all of them at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneSummaryLines(count: number): Line[] {
///   const counted = formatPlural(count, 'rule or folder', 'rules or folders');
///   const tail = count === 1 ? 'it was' : 'they were';
///   return [plain(`  This wfwc left ${counted} from the older wfwc as ${tail}.`),
///     commandLine(`  To see ${count === 1 ? 'it' : 'them'}:  `, 'wfwc rules left alone', '')];
/// }
/// ```
pub(super) fn left_alone_summary_lines(count: usize) -> Vec<Line> {
    // `format_plural` returns the spoken count; `&str` borrows the chosen verb word.
    let counted: String = format_plural(count, "rule or folder", "rules or folders");
    let tail: &str = if count == 1 { "it was" } else { "they were" };
    let pronoun: &str = if count == 1 { "it" } else { "them" };
    let first: Line = Line::plain(&format!(
        "  This wfwc left {counted} from the older wfwc as {tail}."
    ));
    let lead: String = format!("  To see {pronoun}:  ");
    // `.as_str()` lends the owned lead text as `&str` for `command_line`.
    let second: Line = command_line(lead.as_str(), LEFT_ALONE_SEARCH_COMMAND, "");
    // `Vec::from([first, second])` turns the two built lines into an owned list.
    return Vec::from([first, second]);
}

/// What:
///     `left_alone_counted_phrase` joins the folder and rule counts with the right nouns.
/// Why:
///     The command's `wfwc rules` screen keeps folders and rules apart and names each count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneCountedPhrase(folders: number, rules: number): string {
///   const parts: string[] = [];
///   if (folders > 0) parts.push(formatPlural(folders, 'folder', 'folders'));
///   if (rules > 0) parts.push(formatPlural(rules, 'rule', 'rules'));
///   return parts.join(' and ');
/// }
/// ```
pub(super) fn left_alone_counted_phrase(
    folders: usize,
    rules: usize,
) -> String {
    // `Vec::new()` starts the present noun phrases empty.
    let mut parts: Vec<String> = Vec::new();
    if folders > 0 {
        parts.push(format_plural(folders, "folder", "folders"));
    }
    if rules > 0 {
        parts.push(format_plural(rules, "rule", "rules"));
    }
    return parts.join(" and ");
}

/// What:
///     `left_alone_summary_lines_split` writes the two-line `wfwc rules` summary with folders and rules apart.
/// Why:
///     A person who had folder rules left alone sees their own count,
///     never only one combined number that hides those folders among rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneSummaryLinesSplit(folders: number, rules: number): Line[] {
///   const counted = leftAloneCountedPhrase(folders, rules);
///   const total = folders + rules;
///   const tail = total === 1 ? 'it was' : 'they were';
///   return [plain(`  This wfwc left ${counted} from the older wfwc as ${tail}.`),
///     commandLine(`  To see ${total === 1 ? 'it' : 'them'}:  `, 'wfwc rules left alone', '')];
/// }
/// ```
pub(super) fn left_alone_summary_lines_split(
    folders: usize,
    rules: usize,
) -> Vec<Line> {
    let counted: String = left_alone_counted_phrase(folders, rules);
    let total: usize = folders.saturating_add(rules);
    let tail: &str = if total == 1 { "it was" } else { "they were" };
    let pronoun: &str = if total == 1 { "it" } else { "them" };
    let first: Line = Line::plain(&format!(
        "  This wfwc left {counted} from the older wfwc as {tail}."
    ));
    let lead: String = format!("  To see {pronoun}:  ");
    // `.as_str()` lends the owned lead text as `&str` for `command_line`.
    let second: Line = command_line(lead.as_str(), LEFT_ALONE_SEARCH_COMMAND, "");
    return Vec::from([first, second]);
}

/// What:
///     `folder_command_line` builds one command line that names the folder's full path.
/// Why:
///     The older wfwc left the folder rule as it was,
///     so the person decides this folder with `wfwc allow` or `wfwc block` and its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderCommandLine(lead: string, command: string, pathText: string): Line {
///   return commandLine(lead, `${command} "${pathText}"`, '').withContinuation(6);
/// }
/// ```
fn folder_command_line(
    lead: &str,
    command: &str,
    path_text: &str,
) -> Line {
    let whole: String = format!("{command} \"{path_text}\"");
    return command_line(lead, whole.as_str(), "").with_continuation(FOLDER_REASON_INDENT);
}

/// What:
///     `left_alone_folder_rows` writes one path,
///     its cause sentence and its two folder commands for each folder.
/// Why:
///     Searching a folder path shows the folder with the same cause and the exact commands to decide it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneFolderRows(folders: LeftAloneFolder[]): Line[] {
///   return folders.flatMap((folder, i) => {
///     const path = sanitizeExternal(folder.path.text);
///     return [...(i ? [blank()] : []), plain(`    ${path}`), plain(`      ${personReason(folder.reason)}`),
///       folderCommandLine('      To allow it:  ', 'wfwc allow', path),
///       folderCommandLine('      To block it:  ', 'wfwc block', path)];
///   });
/// }
/// ```
pub(super) fn left_alone_folder_rows(folders: &[LeftAloneFolder]) -> Vec<Line> {
    // What: `Vec::new()` starts an empty owned list of `Line`;
    //       `&[LeftAloneFolder]` is a borrowed slice of the folder rows.
    // Why: Each folder adds its path, cause sentence and two decided commands.
    let mut lines: Vec<Line> = Vec::new();
    // `.iter().enumerate()` pairs each folder with its zero-based index;
    // `zero_based > 0` inserts a blank line before every folder after the first.
    for (zero_based, folder) in folders.iter().enumerate() {
        if zero_based > 0 {
            lines.push(Line::empty());
        }
        // `.as_str()` lends the path text; `sanitize_external` copies it into owned safe text.
        let path_text: String = sanitize_external(folder.path.as_str());
        lines.push(Line::plain(&format!(
            "{}{path_text}",
            // `.repeat` builds the indent `String` of the constant column count.
            " ".repeat(FOLDER_PATH_INDENT)
        )));
        lines.push(Line::plain(&format!(
            "{}{}.",
            " ".repeat(FOLDER_REASON_INDENT),
            person_reason(folder.reason)
        )));
        lines.push(folder_command_line(
            "      To allow it:  ",
            "wfwc allow",
            path_text.as_str(),
        ));
        lines.push(folder_command_line(
            "      To block it:  ",
            "wfwc block",
            path_text.as_str(),
        ));
    }
    return lines;
}

/// What:
///     `left_alone_folder_section` writes the folder heading,
///     its blank line and one row group per folder.
/// Why:
///     The search choices and the full left-alone screen name the folder heading the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneFolderSection(folders: LeftAloneFolder[]): Line[] {
///   return [headingLine('Folders this wfwc left as they were:'), blank(), ...leftAloneFolderRows(folders)];
/// }
/// ```
pub(super) fn left_alone_folder_section(folders: &[LeftAloneFolder]) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::from([
        heading_line("Folders this wfwc left as they were:"),
        Line::empty(),
    ]);
    for folder_line in left_alone_folder_rows(folders) {
        lines.push(folder_line);
    }
    return lines;
}

/// What:
///     `left_alone_folders_screen` shows matching folders when no matching Windows rule exists.
/// Why:
///     Searching a folder path still finds the folder and says why it stayed,
///     even when no old Windows rule has that text in its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneFoldersScreen(folders: LeftAloneFolder[]): Screen
/// ```
pub(super) fn left_alone_folders_screen(folders: &[LeftAloneFolder]) -> Screen {
    let mut lines: Vec<Line> = left_alone_folder_section(folders);
    lines.push(Line::empty());
    lines.push(command_line(
        "  To see every rule and folder this wfwc left as it was:  ",
        LEFT_ALONE_SEARCH_COMMAND,
        "",
    ));
    return Screen::new(lines, None);
}

/// What:
///     `grouped_rule_indices` groups row positions by reason in first-seen reason order.
/// Why:
///     Each reason is said once as the heading of all rules it is true for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupedRuleIndices(list: LeftAloneList): [LeftAloneReason, number[]][] {
///   const groups: [LeftAloneReason, number[]][] = [];
///   list.rules.forEach((row, i) => {
///     const group = groups.find(([reason]) => reason === row.reason);
///     if (group) group[1].push(i); else groups.push([row.reason, [i]]);
///   });
///   return groups;
/// }
/// ```
fn grouped_rule_indices(list: &LeftAloneList) -> Vec<(LeftAloneReason, Vec<usize>)> {
    // What: `Vec::new()` starts the empty owned list of `(reason, indices)` groups;
    //       the type shows a tuple of one reason enum and one owned list of positions.
    // Why: Rules with the same reason are shown under one heading in first-seen order.
    let mut groups: Vec<(LeftAloneReason, Vec<usize>)> = Vec::new();
    for (zero_based, row) in list.rules.iter().enumerate() {
        // `Option<usize>` is either the group's position or `None` when none matched yet.
        let mut found_group: Option<usize> = None;
        for (group_at, (reason, _)) in groups.iter().enumerate() {
            // `*reason` copies the enum out of the borrowed group; `LeftAloneReason` is `Copy`.
            if *reason == row.reason {
                found_group = Some(group_at);
                break;
            }
        }
        // `match found_group` adds the index to the existing group or starts a new one;
        // `Vec::from([zero_based])` builds the one-element owned index list.
        match found_group {
            Some(group_at) => groups[group_at].1.push(zero_based),
            None => groups.push((row.reason, Vec::from([zero_based]))),
        }
    }
    return groups;
}

/// What:
///     `left_alone_shown_indices` returns the row positions shown in display order before the cap.
/// Why:
///     The screen and a typed number use one order,
///     and hidden rules stay out of the saved list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneShownIndices(list: LeftAloneList): number[] {
///   const shown: number[] = [];
///   for (const [, indices] of groupedRuleIndices(list)) {
///     for (const index of indices) if (shown.length < 5) shown.push(index);
///   }
///   return shown;
/// }
/// ```
pub fn left_alone_shown_indices(list: &LeftAloneList) -> Vec<usize> {
    // `Vec::new()` starts the empty owned list of shown positions.
    let mut shown: Vec<usize> = Vec::new();
    for (_, indices) in grouped_rule_indices(list) {
        for index in indices {
            if shown.len() < MAX_RULES_SHOWN {
                shown.push(index);
            }
        }
    }
    return shown;
}

/// What:
///     `compact_rule_line` writes one numbered rule row with what it does and its full path.
/// Why:
///     A grouped rule row needs its number for changing or deleting,
///     and its description and path like every other rule list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compactRuleLine(choice: RuleChoice, number: number, maxDigits: number,
///   detailColumn: number): Line {
///   const prefix = numberedPrefix(number, maxDigits);
///   const description = ruleChoiceDescription(choice);
///   const detail = ruleChoiceDetail(choice);
///   const pad = detailColumn - (4 + maxDigits + 2 + displayWidth(description));
///   return plain(`${prefix}${description}${' '.repeat(Math.max(0, pad))}${detail}`);
/// }
/// ```
fn compact_rule_line(
    choice: &RuleChoice,
    row_number: usize,
    max_digits: usize,
    detail_column: usize,
) -> Line {
    let prefix: String = numbered_prefix(row_number, max_digits);
    let description: String = rule_choice_description(choice);
    let detail: String = rule_choice_detail(choice);
    let prefix_width: usize = 4 + max_digits + 2;
    let description_end: usize = prefix_width + display_width(description.as_str());
    let padding: usize = detail_column.saturating_sub(description_end);
    let spaces: String = " ".repeat(padding);
    return Line::plain(&format!("{prefix}{description}{spaces}{detail}"));
}

/// What:
///     `heading_line` styles one section or reason heading.
/// Why:
///     Reason headings stand out like the unanswered group heading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headingLine(text: string): Line {
///   return line([plain('  '), styled(text, 'heading')]);
/// }
/// ```
fn heading_line(text: &str) -> Line {
    let spans: Vec<Span> = Vec::from([Span::plain("  "), Span::styled(text, Emphasis::Heading)]);
    return Line::new(spans);
}

/// What:
///     `more_rules_line` says how many rules the cap kept off the list.
/// Why:
///     Nothing is hidden without saying how much was hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moreRulesLine(hidden: number): Line {
///   return plain(hidden === 1 ? '  1 more rule is left as it was.'
///     : `  ${hidden} more rules are left as they were.`);
/// }
/// ```
fn more_rules_line(hidden: usize) -> Line {
    if hidden == 1 {
        return Line::plain("  1 more rule is left as it was.");
    }
    return Line::plain(&format!("  {hidden} more rules are left as they were."));
}

/// What:
///     `more_folders_line` says how many folders the cap kept off the list.
/// Why:
///     Nothing is hidden without saying how much was hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moreFoldersLine(hidden: number): Line {
///   return plain(hidden === 1 ? '  1 more folder is left as it was.'
///     : `  ${hidden} more folders are left as they were.`);
/// }
/// ```
fn more_folders_line(hidden: usize) -> Line {
    if hidden == 1 {
        return Line::plain("  1 more folder is left as it was.");
    }
    return Line::plain(&format!("  {hidden} more folders are left as they were."));
}

/// What:
///     `left_alone_screen` lists every rule and folder this wfwc left as it was,
///     grouped by reason with counts and numbered rules,
///     and asks for a number when any rule is shown.
/// Why:
///     One command shows all of them together while keeping the question in sight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneScreen(list: LeftAloneList): Screen
/// ```
pub fn left_alone_screen(list: &LeftAloneList) -> Screen {
    // What: `Vec::new()` starts an empty owned list of `Line`.
    // Why: The left-alone report grows its heading, rows and summary line in order.
    let mut lines: Vec<Line> = Vec::new();
    let groups: Vec<(LeftAloneReason, Vec<usize>)> = grouped_rule_indices(list);
    let shown: Vec<usize> = left_alone_shown_indices(list);
    let mut hidden_folders: usize = 0;
    if !list.rules.is_empty() {
        lines.push(heading_line("Rules this wfwc left as they were:"));
        lines.push(Line::empty());
        let mut max_description: usize = 0;
        for index in &shown {
            let description: String = rule_choice_description(&list.rules[*index].choice);
            let width: usize = display_width(description.as_str());
            if width > max_description {
                max_description = width;
            }
        }
        let max_digits: usize = max_index_digits(shown.len());
        let detail_column: usize = 4 + max_digits + 2 + max_description + COMPACT_DESCRIPTION_GAP;
        let mut shown_cursor: usize = 0;
        let mut row_number: usize = 0;
        for (reason, indices) in &groups {
            let count_text: String = format_plural(indices.len(), "rule", "rules");
            let heading_text: String = format!("{} ({count_text})", person_reason(*reason));
            lines.push(heading_line(heading_text.as_str()));
            for index in indices {
                let is_shown: bool = match shown.get(shown_cursor) {
                    Some(value) => *value == *index,
                    None => false,
                };
                if !is_shown {
                    continue;
                }
                row_number += 1;
                let row: &LeftAloneRuleRow = &list.rules[*index];
                lines.push(compact_rule_line(
                    &row.choice,
                    row_number,
                    max_digits,
                    detail_column,
                ));
                shown_cursor += 1;
            }
            lines.push(Line::empty());
        }
        // `.saturating_sub` subtracts the shown count without going below zero;
        // `.min` caps the shown folders at the limit.
        let hidden_rules: usize = list.rules.len().saturating_sub(shown.len());
        if hidden_rules > 0 {
            lines.push(more_rules_line(hidden_rules));
            lines.push(Line::empty());
        }
    }
    if !list.folders.is_empty() {
        let shown_folders: usize = list.folders.len().min(MAX_FOLDERS_SHOWN);
        hidden_folders = list.folders.len().saturating_sub(shown_folders);
        for folder_line in left_alone_folder_section(&list.folders[..shown_folders]) {
            lines.push(folder_line);
        }
        lines.push(Line::empty());
        if hidden_folders > 0 {
            lines.push(more_folders_line(hidden_folders));
            lines.push(Line::empty());
        }
    }
    if (!shown.is_empty() && list.rules.len() > shown.len()) || hidden_folders > 0 {
        lines.push(command_line(
            "  To find one of them:  ",
            "wfwc rules <words from its path>",
            "",
        ));
        lines.push(Line::empty());
    }
    // What: `while matches!(lines.last(), Some(line) if line_is_empty(line))` runs while the last
    //       line exists and is blank; `lines.pop()` removes that last owned line.
    // Why: The full list drops trailing blank lines before its question.
    while matches!(lines.last(), Some(line) if line_is_empty(line)) {
        lines.pop();
    }
    if shown.is_empty() {
        return Screen::new(lines, None);
    }
    lines.push(Line::empty());
    // What: `Some(rule_choice_question(shown.len()))` wraps the numbered question as the present
    //       `Option` variant; `None` would mean the screen asks nothing.
    // Why: Shown rules can be changed or deleted by their number.
    return Screen::new(lines, Some(rule_choice_question(shown.len())));
}

/// What:
///     `line_is_empty` says whether one screen line has no spans or text.
/// Why:
///     The full list drops trailing blank lines before the question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineIsEmpty(line: Line): boolean { return line.spans.length === 0; }
/// ```
fn line_is_empty(line: &Line) -> bool {
    return line.spans.is_empty();
}

/// What:
///     `left_alone_rule_line` marks one reason line under a numbered rule choice.
/// Why:
///     A rule this wfwc left as it was carries one short line that says why and what to do here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneRuleLine(reason: LeftAloneReason): Line
/// ```
pub(super) fn left_alone_rule_line(reason: LeftAloneReason) -> Line {
    let phrase: &str = person_reason(reason);
    // `split_at_checked(1)` cuts after the first letter and gives `None` when there is none.
    // The phrase goes on inside this line, so its first letter is small here.
    let words: String = match phrase.split_at_checked(1) {
        Some((first, rest)) => format!("{}{rest}", first.to_lowercase()),
        None => String::new(),
    };
    let text: String = format!("{}Left alone: {words}.", " ".repeat(REASON_INDENT));
    return Line::plain(text.as_str()).with_continuation(REASON_INDENT);
}
