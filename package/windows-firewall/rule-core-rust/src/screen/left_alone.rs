//! What:
//!     Screens that say why the take-over left an older rule or folder alone.
//! Why:
//!     The person finds those rules by searching and can list all of them at once,
//!     always in words a person who never saw inside a firewall understands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function left_alone_folder_rows(folders: LeftAloneFolder[]): Line[];
//! export function left_alone_folders_screen(folders: LeftAloneFolder[]): Screen;
//! export function left_alone_screen(list: LeftAloneList): Screen;
//! ```

/// What:
///     `crate::left_alone::{ LEFT_ALONE_SEARCH_COMMAND, LeftAloneReason, person_reason }`
///     name the search phrase and write the person's sentence for each reason.
/// Why:
///     This screen place owns every word a person reads about a left-alone rule or folder.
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
///     `crate::screen::layout::Line` builds the screen lines and their wrapping.
/// Why:
///     Each reason line wraps under its own indent instead of scrolling off the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `crate::screen::stopped::command_line` builds a line that marks a command to type.
/// Why:
///     The summary and folder screens name the exact `wfwc rules left alone` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine } from './stopped.ts';
/// ```
use crate::screen::stopped::command_line;
/// What:
///     `crate::screen::text::{ format_plural, sanitize_external }` speak counts and escape external names.
/// Why:
///     Rule names and folder paths come from Windows records and must stay safe on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatPlural, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    format_plural,
    sanitize_external,
};
/// What:
///     `crate::screen::values::{ LeftAloneFolder, LeftAloneList }` are the values these screens show.
/// Why:
///     The command loop builds these plain values from the service's report reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftAloneFolder, LeftAloneList } from './values.ts';
/// ```
use crate::screen::values::{
    LeftAloneFolder,
    LeftAloneList,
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

/// The spaces before a reason line under a numbered choice row.
const REASON_INDENT: usize = 7;
/// The spaces before a folder path line in a left-alone section.
const FOLDER_PATH_INDENT: usize = 4;
/// The spaces before a reason line under a folder path.
const FOLDER_REASON_INDENT: usize = 6;
/// The spaces before a rule name line in the full left-alone list.
const ALL_RULE_NAME_INDENT: usize = 4;
/// The spaces before a rule program line in the full left-alone list.
const ALL_RULE_PROGRAM_INDENT: usize = 6;

/// What:
///     `left_alone_summary_lines` writes the two-line sentence at the end of `wfwc rules`
///     when the take-over left something alone.
/// Why:
///     A person sees how many there are and exactly what to type to find all of them at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneSummaryLines(count: number): Line[]
/// ```
pub(super) fn left_alone_summary_lines(count: usize) -> Vec<Line> {
    let counted: String = format_plural(count, "rule or folder", "rules or folders");
    let verb: &str = if count == 1 { "was" } else { "were" };
    let pronoun: &str = if count == 1 { "it" } else { "them" };
    let first: Line = Line::plain(&format!(
        "  {counted} from the older wfwc {verb} left alone."
    ));
    let lead: String = format!("  To see {pronoun}:  ");
    let second: Line = command_line(lead.as_str(), LEFT_ALONE_SEARCH_COMMAND, "");
    return Vec::from([first, second]);
}

/// What:
///     `left_alone_folder_rows` writes one heading line and one path-with-reason pair per folder.
/// Why:
///     Searching a folder path shows the folder with the same kind of reason line as a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneFolderRows(folders: LeftAloneFolder[]): Line[]
/// ```
pub(super) fn left_alone_folder_rows(folders: &[LeftAloneFolder]) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::from([Line::plain(
        "  Folders left alone by the older wfwc:",
    )]);
    for folder in folders {
        let path_text: String = sanitize_external(folder.path.as_str());
        lines.push(Line::empty());
        lines.push(Line::plain(&format!(
            "{}{path_text}",
            " ".repeat(FOLDER_PATH_INDENT)
        )));
        let reason_text: &'static str = person_reason(folder.reason);
        let reason_line: Line = Line::plain(&format!(
            "{}Left alone: {reason_text}",
            " ".repeat(FOLDER_REASON_INDENT)
        ))
        .with_continuation(FOLDER_REASON_INDENT);
        lines.push(reason_line);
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
    let mut lines: Vec<Line> = left_alone_folder_rows(folders);
    lines.push(Line::empty());
    lines.push(command_line(
        "  To see every rule and folder left alone:  ",
        LEFT_ALONE_SEARCH_COMMAND,
        "",
    ));
    return Screen::new(lines, None);
}

/// What:
///     `left_alone_screen` lists every rule and folder the take-over left alone.
/// Why:
///     One command shows all of them together with the sentence that says what happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneScreen(list: LeftAloneList): Screen
/// ```
pub fn left_alone_screen(list: &LeftAloneList) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    if !list.rules.is_empty() {
        lines.push(Line::plain("  Rules left alone by the older wfwc:"));
        for rule in &list.rules {
            let name: String = sanitize_external(rule.name.as_str());
            lines.push(Line::empty());
            lines.push(Line::plain(&format!(
                "{}{name}",
                " ".repeat(ALL_RULE_NAME_INDENT)
            )));
            if !rule.program.trim().is_empty() {
                let program: String = sanitize_external(rule.program.as_str());
                lines.push(Line::plain(&format!(
                    "{}{program}",
                    " ".repeat(ALL_RULE_PROGRAM_INDENT)
                )));
            }
            let reason_line: Line = Line::plain(&format!(
                "{}Left alone: {}",
                " ".repeat(ALL_RULE_PROGRAM_INDENT),
                person_reason(rule.reason)
            ))
            .with_continuation(ALL_RULE_PROGRAM_INDENT);
            lines.push(reason_line);
        }
        lines.push(Line::empty());
    }
    if !list.folders.is_empty() {
        for folder_line in left_alone_folder_rows(list.folders.as_slice()) {
            lines.push(folder_line);
        }
        lines.push(Line::empty());
    }
    if !list.rules.is_empty() {
        lines.push(command_line(
            "  To change or delete a rule:  ",
            "wfwc rules <words from its name>",
            "",
        ));
    }
    while matches!(lines.last(), Some(line) if line_is_empty(line)) {
        lines.pop();
    }
    return Screen::new(lines, None);
}

/// What:
///     `line_is_empty` says whether one screen line has no spans or text.
/// Why:
///     The full list drops trailing blank lines so its rendered text ends at its last word.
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
///     A rule the take-over left alone carries one short line that says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftAloneRuleLine(reason: LeftAloneReason): Line
/// ```
pub(super) fn left_alone_rule_line(reason: LeftAloneReason) -> Line {
    let text: String = format!(
        "{}Left alone: {}",
        " ".repeat(REASON_INDENT),
        person_reason(reason)
    );
    return Line::plain(text.as_str()).with_continuation(REASON_INDENT);
}
