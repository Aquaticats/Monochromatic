//! What:
//!     Laying out numbered rows and aligned columns for stopped programs and program choices.
//! Why:
//!     Both lists share one alignment that pads by display columns,
//!     keeps paths whole and uses spoken counts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function stoppedRows(entries: StoppedEntry[], now: number): Line[]
//! export function choiceRowsWithStatus(choices: ProgramMatch[]): Line[]
//! ```

/// What:
///     `crate::screen::layout::{ Emphasis, Line, Span }` build rows with aligned spans.
/// Why:
///     Names carry name emphasis and paths stay unbreakable spans.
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
///     `crate::screen::text` measures columns and speaks counts and elapsed times.
/// Why:
///     Padding uses display width and every count or time in a row uses the shared speech rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayWidth, formatAgo, formatCount, parentText, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    format_ago,
    format_count,
    sanitize_external,
};
/// What:
///     `crate::screen::values::StoppedEntry` is one stopped-list value.
/// Why:
///     Stopped rows show each refused entry's program and last refusal time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoppedEntry } from './values.ts';
/// ```
use crate::screen::values::StoppedEntry;
/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     `stopped_rows` and `choice_rows_with_status` read the file name and full path
///     of each program from its `WindowsPath` in `ProgramMatch`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `crate::windows_programs::is_windows_itself` recognizes `System`,
///     the core of Windows reported without a path.
/// Why:
///     A row for Windows itself shows the note that says what it is instead of a product name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsItself } from '../windows_programs.ts';
/// ```
use crate::windows_programs::is_windows_itself;
/// What:
///     `crate::word_lookup_types::ProgramMatch` is one program file found by lookup.
/// Why:
///     Stopped and choice rows show a matched program's product name,
///     file name and path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from '../word_lookup_types.ts';
/// ```
use crate::word_lookup_types::ProgramMatch;

/// What:
///     `program_file_name` returns a program path's sanitized last part,
///     or the whole path when it has no part.
/// Why:
///     A change question always names the file and its full path,
///     and a malicious file name must not break the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFileName(path: WindowsPath): string
/// ```
pub(crate) fn program_file_name(path: &WindowsPath) -> String {
    // `file_name()` returns `Option<&str>`: the last part or nothing when the path has none.
    let last_part: Option<&str> = path.file_name();
    let raw: &str = match last_part {
        Some(name) => name,
        None => path.as_str(),
    };
    return sanitize_external(raw);
}

/// What:
///     `sanitized_path` returns a path's original text with control characters escaped.
/// Why:
///     Every path printed on a screen comes from another program's record and may hold hostile characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sanitizedPath(path: WindowsPath): string { return sanitizeExternal(path.asStr()); }
/// ```
pub(crate) fn sanitized_path(path: &WindowsPath) -> String {
    return sanitize_external(path.as_str());
}

/// What:
///     `waiting_program_display_name` writes the name a waiting program screen shows:
///     its file name first,
///     then the Windows services running inside it when Windows tells them,
///     or the product name when that adds something.
/// Why:
///     `svchost.exe` alone says nothing to a person,
///     and a refused list's shared-host wording is the fallback when Windows does not name its services.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitingProgramDisplayName(program: ProgramMatch, services: string[]): string {
///   const fileName = programFileName(program.path);
///   if (program.runsManyServices) {
///     const clean = services.filter((s) => s.trim() !== '');
///     if (clean.length === 0) return `${fileName} (a Windows service)`;
///     return `${fileName} (${clean.length === 1 ? 'Windows service' : 'Windows services'}: ${clean.join(', ')})`;
///   }
///   return programDisplayName(program);
/// }
/// ```
pub fn waiting_program_display_name(
    program: &ProgramMatch,
    services: &[String],
) -> String {
    let file_name: String = program_file_name(&program.path);
    if !program.runs_many_services {
        return program_display_name(program);
    }
    // `Vec::new()` starts an empty list of cleaned, distinct Windows service names.
    let mut names: Vec<String> = Vec::new();
    for service in services {
        let clean: String = sanitize_external(service);
        let trimmed: String = clean.trim().to_string();
        if trimmed.is_empty() {
            continue;
        }
        // `bool` says whether this cleaned service name was already kept.
        let mut known: bool = false;
        for existing in &names {
            if existing.eq_ignore_ascii_case(trimmed.as_str()) {
                known = true;
                break;
            }
        }
        if !known {
            names.push(trimmed);
        }
    }
    if names.is_empty() {
        // `format!` writes the same shared-host words the refused list shows when Windows does not say which service.
        return format!("{file_name} (a Windows service)");
    }
    let joined: String = names.join(", ");
    let word: &str = if names.len() == 1 {
        "Windows service"
    } else {
        "Windows services"
    };
    // `format!` puts the service names after the file name so the person learns which Windows service it is.
    return format!("{file_name} ({word}: {joined})");
}

/// What:
///     `unnamed_waiting_program_text` writes the words for a waiting program whose name Windows does not tell.
/// Why:
///     Lists and screens say a program waits without a name instead of leaving the row without words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unnamedWaitingProgramText(): string { return 'a program Windows does not name'; }
/// ```
pub fn unnamed_waiting_program_text() -> String {
    return "a program Windows does not name".to_string();
}

/// What:
///     `program_display_name` writes the name a screen shows for a program:
///     its file name first,
///     then its product name in parentheses when that adds something.
/// Why:
///     A product name is written by the maker of the file and may say anything,
///     so the file name always comes first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programDisplayName(program: ProgramMatch): string
/// ```
pub(crate) fn program_display_name(program: &ProgramMatch) -> String {
    let file_name: String = program_file_name(&program.path);
    if program.runs_many_services {
        return format!("{file_name} (a Windows service)");
    }
    // `.as_deref()` lends the owned product name as `Option<&str>`, which does not move it.
    let product: Option<&str> = program.product_name.as_deref();
    let label: String = name_with_product(&file_name, product);
    if label != file_name {
        return label;
    }
    return file_name;
}

/// What:
///     `name_with_product` writes a file name and adds its product name in parentheses when that adds something.
/// Why:
///     A product name is written by the file's maker and never replaces the file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameWithProduct(fileName: string, product: string | undefined): string
/// ```
pub(crate) fn name_with_product(
    file_name: &str,
    product: Option<&str>,
) -> String {
    // What: `let Some(name) = product else { ... }` is Rust's "bind or return early" form;
    //       on `None` the block runs, on `Some(name)` the rest of the function does.
    // Why: A program without a product name shows just its file name.
    let Some(name) = product else {
        return file_name.to_string();
    };
    let clean: String = sanitize_external(name);
    let trimmed: &str = clean.trim();
    // `rsplit_once('.')` returns the text before the last dot and the dot; `Some((before, _))` keeps
    // the first part and ignores the second.
    let stem: &str = match file_name.rsplit_once('.') {
        Some((before, _)) => before,
        None => file_name,
    };
    // `eq_ignore_ascii_case` compares two strings without regard to ASCII letter case.
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case(stem)
        || trimmed.eq_ignore_ascii_case(file_name)
    {
        return file_name.to_string();
    }
    return format!("{file_name} ({trimmed})");
}

/// What:
///     `product_note` returns the product name text when it adds something to a file name.
/// Why:
///     The product name follows the file name on its own line in lists.
pub(crate) fn product_note(
    file_name: &str,
    product: Option<&str>,
) -> Option<String> {
    // What: `product?` returns `None` from this function when the product name is absent;
    //       `?` propagates the empty case in one operator.
    // Why: Only a present product name can add a note to a file name.
    let name = product?;
    let clean: String = sanitize_external(name);
    let trimmed: &str = clean.trim();
    let stem: &str = match file_name.rsplit_once('.') {
        Some((before, _)) => before,
        None => file_name,
    };
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case(stem)
        || trimmed.eq_ignore_ascii_case(file_name)
    {
        return None;
    }
    return Some(trimmed.to_string());
}

/// What:
///     `windows_itself_note` is the short line shown under System's name in lists.
///     `&'static str` is text built into the program,
///     where `String` would allocate a copy every time it is shown.
/// Why:
///     Somebody who never heard of System learns from this line that it is Windows itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsItselfNote(): string { return 'Windows itself, which shares files and looks for other PCs'; }
/// ```
pub(crate) fn windows_itself_note() -> &'static str {
    // The one wording is shared by the stopped list and the rules list.
    return "Windows itself, which shares files and looks for other PCs";
}

/// What:
///     `program_product_note` returns the product note a program row shows under its path.
/// Why:
///     Shared hosts say a Windows service,
///     `System` says it is Windows itself,
///     and other programs show their product name when it adds something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programProductNote(program: ProgramMatch): string | undefined {
///   if (program.runsManyServices) return 'a Windows service';
///   if (isWindowsItself(program.path)) return windowsItselfNote();
///   return productNote(programFileName(program.path), program.productName);
/// }
/// ```
pub(crate) fn program_product_note(program: &ProgramMatch) -> Option<String> {
    if program.runs_many_services {
        // `.to_string()` copies the borrowed literal into owned text for the row line.
        return Some("a Windows service".to_string());
    }
    if is_windows_itself(&program.path) {
        // `.to_string()` copies the borrowed note into owned text for the row line.
        return Some(windows_itself_note().to_string());
    }
    let file_name: String = program_file_name(&program.path);
    return product_note(&file_name, program.product_name.as_deref());
}

/// What:
///     `numbered_prefix` writes four spaces,
///     a right-aligned one-based number and two spaces.
/// Why:
///     Every numbered list row starts in the same columns,
///     including lists that reach two-digit numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberedPrefix(index: number, maxDigits: number): string
/// {
///   return `    ${String(index).padStart(maxDigits)}  `;
/// }
/// ```
pub(crate) fn numbered_prefix(
    index: usize,
    max_digits: usize,
) -> String {
    let digits: String = index.to_string();
    let padding: usize = max_digits.saturating_sub(digits.len());
    let spaces: String = " ".repeat(padding);
    return format!("    {spaces}{digits}  ");
}

/// What:
///     `max_index_digits` counts the digits in the largest one-based row number.
/// Why:
///     The row prefix widens once a list reaches ten entries so every name starts in one column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maxIndexDigits(count: number): number { return Math.max(1, String(count).length); }
/// ```
pub(crate) fn max_index_digits(count: usize) -> usize {
    if count == 0 {
        return 1;
    }
    return count.to_string().len();
}

/// What:
///     `stopped_rows` builds the numbered name,
///     value and folder lines of one stopped-list group,
///     starting its numbering at `first_row_number`.
/// Why:
///     The `wfwc` screen shows each refused program's name and times first,
///     then its folder on the next line,
///     and two groups keep one continuous numbering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stoppedRows(entries: StoppedEntry[], now: number, firstRowNumber: number, maxDigits: number): Line[]
/// ```
pub(crate) fn stopped_rows(
    entries: &[StoppedEntry],
    now_unix_seconds: i64,
    first_row_number: usize,
    max_digits: usize,
) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    // What: `.iter().enumerate()` pairs each entry with its zero-based index;
    //       `first_row_number + zero_based` makes the displayed row number continuous across groups.
    // Why: Every stopped program gets a numbered row, a full path line and optional notes.
    let prefix_width: usize = 4 + max_digits + 2;
    for (zero_based, entry) in entries.iter().enumerate() {
        let row_number: usize = first_row_number + zero_based;
        let prefix: String = numbered_prefix(row_number, max_digits);
        let file_name: String = program_file_name(&entry.program.path);
        let mut summary: String = format_count(entry.program.refused_count);
        // What: `if let Some(last_time)` runs only when a refusal time was recorded;
        //       `.saturating_sub` subtracts the old time without going below zero.
        // Why: A stopped entry without a recorded time shows only its count.
        if let Some(last_time) = entry.last_refused_at_unix_seconds {
            let seconds_ago: i64 = now_unix_seconds.saturating_sub(last_time);
            let ago: String = format_ago(seconds_ago);
            summary.push_str(", ");
            summary.push_str(ago.as_str());
        }
        // `Vec::from([...])` builds the row's first spans from a fixed array;
        // `Span::styled(..., Emphasis::Name)` draws the file name with name emphasis.
        let first_spans: Vec<Span> = Vec::from([
            Span::plain(&prefix),
            Span::styled(&file_name, Emphasis::Name),
            Span::plain("  "),
            Span::unbreakable(&summary),
        ]);
        lines.push(Line::new(first_spans));
        let indent: String = " ".repeat(prefix_width);
        let path_spans: Vec<Span> = Vec::from([
            Span::plain(&indent),
            Span::unbreakable(entry.program.path.as_str()),
        ]);
        lines.push(Line::new(path_spans));
        if let Some(note) = program_product_note(&entry.program) {
            lines.push(Line::plain(&format!("{indent}{note}")));
        }
        if !entry.ports.is_empty() {
            // What: `Vec::new()` starts an empty owned list of port words.
            // Why: The ports are printed as a comma-separated list after the count of visitors.
            let mut parts: Vec<String> = Vec::new();
            for port in &entry.ports {
                // `port.to_string()` converts the number into owned text.
                parts.push(port.to_string());
            }
            // `.join(", ")` joins the owned words with a comma and space.
            let list: String = parts.join(", ");
            let suffix: &str = if entry.ports_truncated {
                " and more"
            } else {
                ""
            };
            let word: &str = if entry.ports.len() == 1 && !entry.ports_truncated {
                "port"
            } else {
                "ports"
            };
            let mut text: String = format!("{indent}on {word} {list}{suffix}");
            // `.first()` returns `Option<&u16>`; `Some(first)` copies the first port for the hint.
            if let Some(first) = entry.ports.first() {
                text.push_str(format!(", open it with wfwc open {first}").as_str());
            }
            lines.push(Line::plain(&text));
        }
        if let Some(rule_name) = &entry.blocked_by_rule {
            let clean_rule: String = sanitize_external(rule_name);
            if clean_rule.trim().is_empty() {
                lines.push(Line::plain(&format!(
                    "{indent}blocked by a rule Windows does not name"
                )));
            } else {
                lines.push(Line::plain(&format!("{indent}blocked by \"{clean_rule}\"")));
                if entry.blocked_by_managed_rule {
                    lines.push(Line::plain(&format!(
                        "{indent}Whoever manages this PC set that rule, so it cannot be changed here."
                    )));
                } else {
                    // What: `command` is the words a person types to find and change that rule.
                    // Why: The blocked line must tell the person what to type next.
                    let command: String = format!("wfwc rules {clean_rule}");
                    let hint_spans: Vec<Span> = Vec::from([
                        Span::plain(&format!("{indent}To change that rule:  ")),
                        Span::styled(&command, Emphasis::Command),
                    ]);
                    lines.push(Line::new(hint_spans));
                }
            }
        }
    }
    return lines;
}

/// What:
///     `choice_rows_with_status` lists several matching programs with how often each was stopped.
/// Why:
///     Typing a name shared by several files shows each file's refusal count and full path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choiceRowsWithStatus(choices: ProgramMatch[]): Line[]
/// ```
pub(crate) fn choice_rows_with_status(choices: &[ProgramMatch]) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let max_digits: usize = max_index_digits(choices.len());
    let prefix_width: usize = 4 + max_digits + 2;
    for (zero_based, program) in choices.iter().enumerate() {
        let row_number: usize = zero_based + 1;
        let prefix: String = numbered_prefix(row_number, max_digits);
        let status: String = if program.refused_count == 0 {
            "never stopped".to_string()
        } else {
            let count_phrase: String = format_count(program.refused_count);
            format!("stopped {count_phrase}")
        };
        let line_text: String = format!("{prefix}{status}");
        lines.push(Line::plain(&line_text));
        let path_text: String = sanitized_path(&program.path);
        let indent: String = " ".repeat(prefix_width);
        let path_spans: Vec<Span> =
            Vec::from([Span::plain(&indent), Span::unbreakable(&path_text)]);
        lines.push(Line::new(path_spans));
    }
    return lines;
}

/// What:
///     `choice_rows_with_names` lists programs whose name only contains the typed word.
/// Why:
///     A suggestion row shows the program's name and full path so the person can pick one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choiceRowsWithNames(choices: ProgramMatch[]): Line[]
/// ```
pub(crate) fn choice_rows_with_names(choices: &[ProgramMatch]) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let max_digits: usize = max_index_digits(choices.len());
    let prefix_width: usize = 4 + max_digits + 2;
    for (zero_based, program) in choices.iter().enumerate() {
        let row_number: usize = zero_based + 1;
        let prefix: String = numbered_prefix(row_number, max_digits);
        let name: String = program_display_name(program);
        let spans: Vec<Span> =
            Vec::from([Span::plain(&prefix), Span::styled(&name, Emphasis::Name)]);
        lines.push(Line::new(spans));
        let path_text: String = sanitized_path(&program.path);
        let indent: String = " ".repeat(prefix_width);
        let path_spans: Vec<Span> =
            Vec::from([Span::plain(&indent), Span::unbreakable(&path_text)]);
        lines.push(Line::new(path_spans));
    }
    return lines;
}
