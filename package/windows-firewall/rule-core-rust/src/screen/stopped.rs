//! What:
//!     Screens around plain `wfwc`,
//!     lookup words and the first status notices:
//!     stopped programs,
//!     nothing stopped,
//!     program choices and suggestions,
//!     and missing or mistyped words.
//! Why:
//!     These are the first screens a person meets when asking what was stopped or typing a name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function stoppedListScreen(list: StoppedList, now: number): Screen
//! export function programChoicesScreen(word: string, choices: ProgramMatch[]): Screen
//! ```

/// What:
///     `crate::screen::question::program_choice_question` builds the numbered-choice question.
/// Why:
///     Program choices and suggestions ask for a number with the same prompt and meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programChoiceQuestion } from './question.ts';
/// ```
use crate::screen::question::program_choice_question;
/// What:
///     `crate::screen::rows` lays out stopped and program-choice rows with aligned paths.
/// Why:
///     Every listed program uses the same numbering,
///     padding and full-path line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { choiceRowsWithNames, choiceRowsWithStatus, stoppedRows } from './rows.ts';
/// ```
use crate::screen::rows::{
    choice_rows_with_names,
    choice_rows_with_status,
    max_index_digits,
    stopped_rows,
};
/// What:
///     `crate::screen::text` speaks counts,
///     makes external words safe and names the Windows port range.
/// Why:
///     Choice headings use singular or plural nouns,
///     a typed word may contain control characters,
///     and the not-a-port screen uses the shared range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatPlural, sanitizeExternal, HIGHEST_PORT, LOWEST_PORT } from './text.ts';
/// ```
use crate::screen::text::{
    HIGHEST_PORT,
    LOWEST_PORT,
    format_plural,
    sanitize_external,
};
/// What:
///     `crate::screen::values::{ StatusNotices, StoppedList }` are the input values
///     for the status notices and the stopped list.
/// Why:
///     These screens show the stopped entries and warn when the service or refusal log is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StatusNotices, StoppedList } from './values.ts';
/// ```
use crate::screen::values::{
    StatusNotices,
    StoppedEntry,
    StoppedList,
};
/// What:
///     `crate::screen` re-exports screen construction values:
///     `Screen` is the finished screen,
///     `Line` one logical screen line,
///     `Span` one text run and `Emphasis` its style.
/// Why:
///     Every stopped-list and lookup screen here is built from lines of spans
///     and returned as one `Screen` with its optional question.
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
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     The missing-path and not-a-program screens show the path the person typed,
///     and the stopped list reads each program's path through its `WindowsPath`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `crate::word_lookup_types::ProgramMatch` is one program file found by the lookup.
/// Why:
///     Program choice and suggestion screens list matched programs and their refusal counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from '../word_lookup_types.ts';
/// ```
use crate::word_lookup_types::ProgramMatch;

/// What:
///     `command_line` builds a line with a plain lead,
///     one command to type,
///     and a plain tail.
/// Why:
///     Commands appear on many first lines and second lines,
///     and marking them as commands keeps their meaning when colour is added at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandLine(lead: string, command: string, tail: string): Line
/// ```
pub(crate) fn command_line(
    lead: &str,
    command: &str,
    tail: &str,
) -> Line {
    // What: `Vec::new()` starts an empty owned list of `Span` runs.
    // Why: The line is one plain lead, one command run and an optional plain tail.
    let mut spans: Vec<Span> = Vec::new();
    spans.push(Span::plain(lead));
    spans.push(Span::styled(command, Emphasis::Command));
    if !tail.is_empty() {
        spans.push(Span::plain(tail));
    }
    // `Line::new` wraps the runs as one logical screen line.
    return Line::new(spans);
}

/// What:
///     `service_notice_lines` writes the warning lines shown when the background service is not running.
/// Why:
///     A stopped list without the service would silently miss new programs,
///     so the first lines say so and name `wfwc setup`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceNoticeLines(): Line[]
/// ```
fn service_notice_lines() -> Vec<Line> {
    // What: `Vec::from([...])` makes an owned list from a fixed array;
    //       `Span::styled` carries the warning emphasis.
    // Why: Both warning lines carry the same warning style.
    let first_spans: Vec<Span> = Vec::from([Span::styled(
        "  The background part of wfwc is not running.",
        Emphasis::Warning,
    )]);
    let second_spans: Vec<Span> = Vec::from([Span::styled(
        "  New programs in your folders are not covered, and no questions appear.",
        Emphasis::Warning,
    )]);
    return Vec::from([
        Line::new(first_spans),
        Line::new(second_spans),
        Line::plain("  Type wfwc, it offers to repair this."),
    ]);
}

/// What:
///     `refusal_notice_lines` writes the warning lines shown when Windows is not recording refusals.
/// Why:
///     An empty or old list must say that refusals are not recorded and name `wfwc setup`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalNoticeLines(): Line[]
/// ```
fn refusal_notice_lines(mention_wfwc: bool) -> Vec<Line> {
    let warning_spans: Vec<Span> = Vec::from([Span::styled(
        "  Windows is not recording what it stops, so this list may be empty or old.",
        Emphasis::Warning,
    )]);
    let mut lines: Vec<Line> = Vec::from([Line::new(warning_spans)]);
    // `if mention_wfwc` adds the repair hint only when the caller wants it.
    if mention_wfwc {
        lines.push(Line::plain("  Type wfwc, it offers to repair this."));
    }
    return lines;
}

/// What:
///     `notice_lines` collects the active status notices in the order they are shown.
/// Why:
///     A screen prefixes these lines before its own content when either warning applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeLines(notices: StatusNotices): Line[]
/// ```
pub(crate) fn notice_lines(
    notices: &StatusNotices,
    mention_wfwc: bool,
) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    // `!notices.service_running` negates the flag: the service is not running.
    if !notices.service_running {
        for line in service_notice_lines() {
            lines.push(line);
        }
    }
    if !notices.refusals_recorded {
        for line in refusal_notice_lines(mention_wfwc) {
            lines.push(line);
        }
    }
    return lines;
}

/// What:
///     `service_not_running_screen` shows the warning lines for a missing background service.
/// Why:
///     The accepted further screens state the service warning on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceNotRunningScreen(): Screen
/// ```
pub fn service_not_running_screen() -> Screen {
    return Screen::new(service_notice_lines(), None);
}

/// What:
///     `refusals_not_recorded_screen` shows the warning lines for Windows not recording refusals.
/// Why:
///     The accepted further screens state the refusal-log warning on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalsNotRecordedScreen(): Screen
/// ```
pub fn refusals_not_recorded_screen(mention_wfwc: bool) -> Screen {
    return Screen::new(refusal_notice_lines(mention_wfwc), None);
}

/// What:
///     `notices_screen` shows whichever status warning lines apply.
/// Why:
///     A caller can print the notice block before another screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticesScreen(notices: StatusNotices): Screen
/// ```
pub fn notices_screen(notices: &StatusNotices) -> Screen {
    return Screen::new(notice_lines(notices, true), None);
}

/// What:
///     `stopped_empty_lines` writes the lines used when nothing was stopped today.
/// Why:
///     Both the empty stopped list and the standalone empty screen share these two lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stoppedEmptyLines(): Line[]
/// ```
fn stopped_empty_lines() -> Vec<Line> {
    return Vec::from([
        Line::plain("  No program you did not decide on was stopped today."),
        command_line("  See what you have decided:  ", "wfwc rules", ""),
    ]);
}

/// What:
///     `stopped_empty_screen` says nothing was stopped today and points to `wfwc rules`.
/// Why:
///     The accepted further screen for an empty stopped list uses these exact words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stoppedEmptyScreen(): Screen
/// ```
pub fn stopped_empty_screen() -> Screen {
    return Screen::new(stopped_empty_lines(), None);
}

/// What:
///     `stopped_list_screen` writes the stopped list with status notices before it
///     and the two command hints after it.
/// Why:
///     Plain `wfwc` shows what Windows stopped,
///     how often and when,
///     and where each program sits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stoppedListScreen(list: StoppedList, now: number): Screen
/// ```
pub fn stopped_list_screen(
    list: &StoppedList,
    now_unix_seconds: i64,
) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let notices: Vec<Line> = notice_lines(&list.notices, true);
    // `!notices.is_empty()` checks whether any notice line exists.
    if !notices.is_empty() {
        for notice_line in notices {
            lines.push(notice_line);
        }
        lines.push(Line::empty());
    }
    if list.entries.is_empty() {
        for empty_line in stopped_empty_lines() {
            lines.push(empty_line);
        }
        return Screen::new(lines, None);
    }
    let heading_spans: Vec<Span> = Vec::from([
        Span::plain("  "),
        Span::styled("Stopped today, because nothing allows them yet:", Emphasis::Heading),
    ]);
    let rule_heading_spans: Vec<Span> = Vec::from([
        Span::plain("  "),
        Span::styled("Stopped today, because a rule blocks them:", Emphasis::Heading),
    ]);
    // What: `total` and `max_digits` keep numbering continuous across both groups.
    // Why: Typed numbers refer to the whole shown list, not one group.
    let max_digits: usize = max_index_digits(list.entries.len());
    // `Vec::new()` starts the empty owned lists the two headings group entries into.
    let mut nothing_entries: Vec<StoppedEntry> = Vec::new();
    let mut rule_entries: Vec<StoppedEntry> = Vec::new();
    for entry in &list.entries {
        if entry.blocked_by_rule.is_some() {
            rule_entries.push(entry.clone());
        } else {
            nothing_entries.push(entry.clone());
        }
    }
    // `usize` carries the one-based row number the next group starts at.
    let mut next_row_number: usize = 1;
    if !nothing_entries.is_empty() {
        lines.push(Line::new(heading_spans));
        lines.push(Line::empty());
        for row_line in stopped_rows(
            nothing_entries.as_slice(),
            now_unix_seconds,
            next_row_number,
            max_digits,
        ) {
            lines.push(row_line);
        }
        next_row_number += nothing_entries.len();
        if !rule_entries.is_empty() {
            lines.push(Line::empty());
        }
    }
    if !rule_entries.is_empty() {
        lines.push(Line::new(rule_heading_spans));
        lines.push(Line::empty());
        for row_line in stopped_rows(
            rule_entries.as_slice(),
            now_unix_seconds,
            next_row_number,
            max_digits,
        ) {
            lines.push(row_line);
        }
    }
    if list.left_out_count > 0 {
        // What: `usize::try_from` converts the stored count into the index width `usize`,
        //       returning a `Result`; `.unwrap_or(usize::MAX)` falls back to the largest index.
        // Why: The count comes from a `u32` field and cannot fail on this platform.
        let more: String = format_plural(
            usize::try_from(list.left_out_count).unwrap_or(usize::MAX),
            "program",
            "programs",
        );
        let verb: &str = if list.left_out_count == 1 {
            "was"
        } else {
            "were"
        };
        lines.push(Line::plain(&format!(
            "  {more} {verb} left out because the list is full."
        )));
    }
    lines.push(Line::empty());
    lines.push(command_line(
        "  Let one use the internet:   ",
        "wfwc allow 1",
        "",
    ));
    lines.push(command_line(
        "  See what you have decided:  ",
        "wfwc rules",
        "",
    ));
    return Screen::new(lines, None);
}

/// What:
///     `program_choices_screen` lists several programs with the typed name and asks for a number.
/// Why:
///     When `cargo` names two files,
///     the person chooses the refused one or the running one by number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programChoicesScreen(word: string, choices: ProgramMatch[]): Screen
/// ```
pub fn program_choices_screen(
    word: &str,
    choices: &[ProgramMatch],
) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let count: usize = choices.len();
    let programs: String = format_plural(count, "program", "programs");
    let verb: &str = if count == 1 { "is" } else { "are" };
    let word_text: String = sanitize_external(word);
    let heading: String = format!("  {programs} {verb} called {word_text}:");
    lines.push(Line::plain(&heading));
    lines.push(Line::empty());
    for row_line in choice_rows_with_status(choices) {
        lines.push(row_line);
    }
    lines.push(Line::empty());
    // `Some(program_choice_question(count))` wraps the present variant of `Option` as the question;
    // `None` would mean the screen asks nothing.
    return Screen::new(lines, Some(program_choice_question(count)));
}

/// What:
///     `program_suggestions_screen` says no program has the name and lists programs whose name contains it.
/// Why:
///     Typing `vantage` offers `LenovoVantageService.exe` as a choice only and never guesses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programSuggestionsScreen(word: string, suggestions: ProgramMatch[]): Screen
/// ```
pub fn program_suggestions_screen(
    word: &str,
    suggestions: &[ProgramMatch],
) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let word_text: String = sanitize_external(word);
    let heading: String =
        format!("  No program is called {word_text}. These have it in their name:");
    lines.push(Line::plain(&heading));
    lines.push(Line::empty());
    for row_line in choice_rows_with_names(suggestions) {
        lines.push(row_line);
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(program_choice_question(suggestions.len())));
}

/// What:
///     `no_match_screen` says nothing called the typed word is known and how to try again.
/// Why:
///     `wfwc allow blender` explains that nothing matched and names `wfwc` or the full path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noMatchScreen(word: string): Screen
/// ```
pub fn no_match_screen(word: &str) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let word_text: String = sanitize_external(word);
    let first: String =
        format!("  No program called {word_text} was stopped, is running, or is known to Windows.");
    lines.push(Line::plain(&first));
    let spans: Vec<Span> = Vec::from([Span::plain(
        "  Start it once so the window asks about it, or give its full path.",
    )]);
    lines.push(Line::new(spans));
    return Screen::new(lines, None);
}

/// What:
///     `number_not_in_list_screen` says a typed number was outside the list last shown.
/// Why:
///     A number means the line the person last saw,
///     so an out-of-range number names the last list length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberNotInListScreen(typed: string, listLength: number): Screen
/// ```
pub fn number_not_in_list_screen(
    typed: &str,
    list_length: usize,
) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let number_text: String = sanitize_external(typed);
    if list_length == 0 {
        let first: String =
            format!("  You have not seen a list yet, so there is no {number_text}.");
        lines.push(Line::plain(&first));
        lines.push(command_line("  See what was stopped:  ", "wfwc", ""));
        return Screen::new(lines, None);
    }
    let first: String = format!(
        "  There is no {number_text} in the list you saw last. It went from 1 to {list_length}."
    );
    lines.push(Line::plain(&first));
    lines.push(command_line("  See it again:  ", "wfwc", ""));
    return Screen::new(lines, None);
}

/// What:
///     `missing_path_screen` says nothing exists at a typed path and nothing changed.
/// Why:
///     A typed path means exactly that path,
///     and a missing path is reported without changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingPathScreen(path: WindowsPath): Screen
/// ```
pub fn missing_path_screen(path: &WindowsPath) -> Screen {
    let first_spans: Vec<Span> = Vec::from([
        Span::plain("  There is nothing at "),
        // `.as_str()` lends the path text without copying it;
        // `Span::unbreakable` marks that text as never wrapped.
        Span::unbreakable(path.as_str()),
    ]);
    let lines: Vec<Line> = Vec::from([
        Line::new(first_spans),
        Line::plain("  Nothing was changed."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `not_program_screen` says a typed file is not a program that can be allowed or blocked.
/// Why:
///     A `.txt` file at an existing path gets its own refusal and nothing changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notProgramScreen(path: WindowsPath): Screen
/// ```
pub fn not_program_screen(path: &WindowsPath) -> Screen {
    let first_spans: Vec<Span> = Vec::from([
        Span::plain("  "),
        Span::unbreakable(path.as_str()),
        Span::plain(" is not a program, so it cannot be allowed or blocked."),
    ]);
    let lines: Vec<Line> = Vec::from([
        Line::new(first_spans),
        Line::plain("  Nothing was changed."),
    ]);
    return Screen::new(lines, None);
}

/// What:
///     `unknown_command_screen` says a typed command does not exist and offers the closest one.
/// Why:
///     `wfwc alow 2` answers with the mistyped word and the suggested command,
///     which the person can type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unknownCommandScreen(typed: string, suggestion: string): Screen
/// ```
pub fn unknown_command_screen(
    typed: &str,
    suggestion: &str,
) -> Screen {
    let typed_text: String = sanitize_external(typed);
    // `&lead` borrows the owned `String` for `command_line`'s `&str` parameter.
    let lead: String = format!("  There is no \"{typed_text}\". Did you mean  ");
    let lines: Vec<Line> = Vec::from([command_line(&lead, suggestion, " ?")]);
    return Screen::new(lines, None);
}

/// What:
///     `not_a_port_screen` says a typed port number is outside the ports Windows can use.
/// Why:
///     `wfwc open 70000` explains that ports go from 1 to 65535 without changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notAPortScreen(typed: string): Screen
/// ```
pub fn not_a_port_screen(typed: &str) -> Screen {
    let typed_text: String = sanitize_external(typed);
    let sentence: String =
        format!("  {typed_text} is not a port. Ports go from {LOWEST_PORT} to {HIGHEST_PORT}.");
    let lines: Vec<Line> = Vec::from([Line::plain(&sentence)]);
    return Screen::new(lines, None);
}
