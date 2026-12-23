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
    display_width,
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
///     `crate::windows_path::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     A program's file name and full path come from its Windows path text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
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

/// The number of spaces between the widest stopped name and its value column.
const STOPPED_COLUMN_GAP: usize = 4;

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
    let Some(name) = product else {
        return file_name.to_string();
    };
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
        return file_name.to_string();
    }
    return format!("{file_name} ({trimmed})");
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
///     value and folder lines of the stopped list.
/// Why:
///     The `wfwc` screen shows each refused program's name and times first,
///     then its folder on the next line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stoppedRows(entries: StoppedEntry[], now: number): Line[]
/// ```
pub(crate) fn stopped_rows(
    entries: &[StoppedEntry],
    now_unix_seconds: i64,
) -> Vec<Line> {
    // An owned list starts empty; `Vec::new()` is its constructor.
    let mut lines: Vec<Line> = Vec::new();
    let max_digits: usize = max_index_digits(entries.len());
    let prefix_width: usize = 4 + max_digits + 2;
    let mut max_name_width: usize = 0;
    for entry in entries {
        let name: String = program_display_name(&entry.program);
        let name_width: usize = display_width(&name);
        if name_width > max_name_width {
            max_name_width = name_width;
        }
    }
    let value_column: usize = prefix_width + max_name_width + STOPPED_COLUMN_GAP;
    for (zero_based, entry) in entries.iter().enumerate() {
        let row_number: usize = zero_based + 1;
        let prefix: String = numbered_prefix(row_number, max_digits);
        let name: String = program_display_name(&entry.program);
        let mut value_parts: Vec<String> = Vec::new();
        let count_phrase: String = format_count(entry.program.refused_count);
        value_parts.push(count_phrase);
        if !entry.ports.is_empty() {
            let mut parts: Vec<String> = Vec::new();
            for port in &entry.ports {
                parts.push(port.to_string());
            }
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
            value_parts.push(format!("on {word} {list}{suffix}"));
            if let Some(first) = entry.ports.first() {
                value_parts.push(format!("open it with wfwc open {first}"));
            }
        }
        if let Some(rule_name) = &entry.blocked_by_rule {
            let clean_rule: String = sanitize_external(rule_name);
            value_parts.push(format!("blocked by \"{clean_rule}\""));
        }
        if entry.program.runs_many_services {
            value_parts.push("Windows does not say which one".to_string());
        } else {
            // `.as_deref()` lends the signer text without taking the owned field.
            let signer: Option<&str> = entry.program.signer.as_deref();
            if let Some(company) = signer
                && !company.trim().is_empty()
            {
                let company_text: String = sanitize_external(company);
                value_parts.push(format!("signed by {company_text}"));
            }
        }
        if let Some(last_time) = entry.last_refused_at_unix_seconds {
            let seconds_ago: i64 = now_unix_seconds.saturating_sub(last_time);
            let ago: String = format_ago(seconds_ago);
            if ago == "just now" {
                value_parts.push(ago);
            } else {
                value_parts.push(format!("last {ago}"));
            }
        }
        // `.join(", ")` puts a comma and space between each part.
        let value: String = value_parts.join(", ");
        let mut spans: Vec<Span> = Vec::new();
        spans.push(Span::plain(&prefix));
        spans.push(Span::styled(&name, Emphasis::Name));
        let used_width: usize = prefix_width + display_width(&name);
        let padding: usize = value_column.saturating_sub(used_width);
        if padding > 0 {
            let spaces: String = " ".repeat(padding);
            spans.push(Span::plain(&spaces));
        }
        let detail_span: usize = spans.len();
        spans.push(Span::plain(&value));
        lines.push(Line::new(spans).with_detail_hang(detail_span, value_column, prefix_width));
        let location: String = sanitized_path(&entry.program.path);
        let indent: String = " ".repeat(prefix_width);
        let path_spans: Vec<Span> = Vec::from([Span::plain(&indent), Span::unbreakable(&location)]);
        lines.push(Line::new(path_spans));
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
