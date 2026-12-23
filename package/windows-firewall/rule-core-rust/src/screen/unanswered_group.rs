//! What:
//!     The compact rows and one-sentence heading for answers nobody gave in `wfwc rules`,
//!     plus the line that names how many more the cap keeps off the screen.
//! Why:
//!     The person's own decisions must come first and these answers must take less room,
//!     while every one still shows its full path so two equal file names stay apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function unansweredGroupLines(entries: RuleEntry[], now: number, startIndex: number,
//!   maxDigits: number, hidden: number): Line[];
//! ```

/// What:
///     `crate::rule::Expiry` is the stored end of an answer and `Target` its program,
///     folder or port target.
/// Why:
///     The group heading reads the expiry kind,
///     and each compact row reads the full path and any limit of its target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, Target } from '../rule.ts';
/// ```
use crate::rule::{
    Expiry,
    Target,
};
/// What:
///     `crate::screen::layout::{ Emphasis, Line, Span }`:
///     `Line` is one logical screen line,
///     `Span` one text run and `Emphasis` its style such as heading or name.
/// Why:
///     The group heading and every compact row are built from styled spans
///     so they wrap and colour like the rest of the rules list.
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
///     `crate::screen::rows::{ numbered_prefix, sanitized_path }` number rows and escape paths.
/// Why:
///     Compact rows share the list's number columns and keep hostile path text on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { numberedPrefix, sanitizedPath } from './rows.ts';
/// ```
use crate::screen::rows::{
    numbered_prefix,
    sanitized_path,
};
/// What:
///     `crate::screen::rule_rows::rule_limit_text` writes `only port 443` or `only to an address`.
/// Why:
///     An answer nobody gave can cover only one port or address,
///     and the compact row says so without a second line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleLimitText } from './rule_rows.ts';
/// ```
use crate::screen::rule_rows::rule_limit_text;
/// What:
///     `crate::screen::text::format_remaining` speaks how long a timed answer still lasts.
/// Why:
///     A timed answer nobody gave keeps its remaining time instead of a wrong restart claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatRemaining } from './text.ts';
/// ```
use crate::screen::text::format_remaining;
/// What:
///     `crate::screen::values::RuleEntry` is one prepared stored answer.
/// Why:
///     The group reads the rule and answered-by facts from each entry without touching service access.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleEntry } from './values.ts';
/// ```
use crate::screen::values::RuleEntry;

/// What:
///     `group_heading` returns the one sentence that says what the group is and when its answers end.
///     `&'static str` is a fixed borrowed string baked into the program;
///     its sibling `String` would allocate a copy for each screen,
///     which is not needed.
/// Why:
///     The restart wording stands once for the group instead of on every compact row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupHeading(entries: RuleEntry[]): string {
///   const allUntilRestart = entries.every(e => e.rule.expiry.kind === 'until_restart');
///   return allUntilRestart
///     ? "Nobody answered the pop-up about these, so they are blocked until the PC restarts:"
///     : "Nobody answered the pop-up about these, so they are blocked:";
/// }
/// ```
fn group_heading(entries: &[RuleEntry]) -> &'static str {
    // `bool` starts as all-restart and flips when one answer ends another way.
    let mut all_until_restart: bool = true;
    // `match` checks each borrowed expiry kind; only `UntilRestart` keeps the group's common sentence.
    for entry in entries {
        match &entry.rule.expiry {
            Expiry::UntilRestart {
                ..
            } => {}
            Expiry::At {
                ..
            }
            | Expiry::Forever => {
                all_until_restart = false;
                break;
            }
        }
    }
    // The all-restart sentence is this function's tail expression for the usual case.
    if all_until_restart {
        // A fixed borrowed sentence names both what the group is and that the restart ends it.
        return "Nobody answered the pop-up about these, so they are blocked until the PC restarts:";
    }
    // Mixed or lasting countdown answers get a sentence true for every row below.
    return "Nobody answered the pop-up about these, so they are blocked:";
}

/// What:
///     `row_target_text` writes the whole path of an unanswered program or folder,
///     or a port.
///     `String` owns the returned sanitized text;
///     its sibling `&str` could not carry the escaped copy `sanitized_path` makes.
/// Why:
///     Two programs can share a file name,
///     so each compact row shows its full path rather than only the file's last part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowTargetText(entry: RuleEntry): string {
///   if (entry.rule.target.kind === 'port') return `port ${entry.rule.target.port}`;
///   return sanitizeExternal(entry.rule.target.path);
/// }
/// ```
fn row_target_text(entry: &RuleEntry) -> String {
    // `match` reads the borrowed target kind without moving the stored rule.
    match &entry.rule.target {
        Target::Program {
            path,
            ..
        }
        | Target::Folder {
            path,
        } => return sanitized_path(path),
        Target::Port {
            port,
            ..
        } => return format!("port {port}"),
    }
}

/// What:
///     `row_detail_text` writes the one-line detail of a compact unanswered row when one is needed.
/// Why:
///     The common answer ends only with the PC restart and its limit,
///     while a timed answer keeps its remaining time and a lasting one says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowDetailText(entry: RuleEntry, now: number): string {
///   const parts: string[] = [];
///   if (entry.rule.target.limit) parts.push(ruleLimitText(entry.rule.target.limit));
///   if (entry.rule.expiry.kind === 'at') parts.push(formatRemaining(entry.rule.expiry.at - now));
///   if (entry.rule.expiry.kind === 'forever') parts.push('until you change it');
///   return parts.join(', ');
/// }
/// ```
fn row_detail_text(
    entry: &RuleEntry,
    now_unix_seconds: i64,
) -> String {
    // `Vec::new()` starts the detail pieces empty; `String` owns each shared wording.
    let mut parts: Vec<String> = Vec::new();
    // `match` reads a program target and adds its port or address limit when it has one.
    match &entry.rule.target {
        Target::Program {
            limit: Some(limit),
            ..
        } => parts.push(rule_limit_text(limit)),
        Target::Program {
            limit: None,
            ..
        }
        | Target::Folder {
            ..
        }
        | Target::Port {
            ..
        } => {}
    }
    // `match` reads the expiry kind without copying its time.
    match &entry.rule.expiry {
        Expiry::UntilRestart {
            ..
        } => {}
        Expiry::At {
            unix_seconds,
        } => {
            // `.saturating_sub` keeps a past time at zero instead of wrapping.
            let remaining: i64 = unix_seconds.saturating_sub(now_unix_seconds);
            parts.push(format_remaining(remaining));
        }
        Expiry::Forever => parts.push("until you change it".to_string()),
    }
    // `.join(", ")` writes the pieces on one line separated by commas.
    return parts.join(", ");
}

/// What:
///     `unanswered_rows` lays out the compact numbered rows of the unanswered group.
/// Why:
///     Each row spends one line on the number and full path,
///     which is less room than an own answer's name,
///     path,
///     signer and duration lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unansweredRows(entries: RuleEntry[], now: number, startIndex: number,
///   maxDigits: number): Line[] {
///   return entries.map((entry, i) => {
///     const row = [{ kind: 'plain', text: numberedPrefix(startIndex + i, maxDigits) },
///       { kind: 'unbreakable', text: rowTargetText(entry) }];
///     const detail = rowDetailText(entry, now);
///     if (detail) row.push({ kind: 'plain', text: '  ' }, { kind: 'plain', text: detail });
///     return row;
///   });
/// }
/// ```
fn unanswered_rows(
    entries: &[RuleEntry],
    now_unix_seconds: i64,
    start_index: usize,
    max_digits: usize,
) -> Vec<Line> {
    // `Vec::new()` starts the row lines empty; `Line` is the one screen-line type.
    let mut lines: Vec<Line> = Vec::new();
    // Each entry gets the one-based number that follows the own answers.
    for (zero_based, entry) in entries.iter().enumerate() {
        let row_number: usize = start_index + zero_based;
        let prefix: String = numbered_prefix(row_number, max_digits);
        let target: String = row_target_text(entry);
        // `Vec::new()` starts the row spans empty; `Span` is the shared styled text piece.
        let mut spans: Vec<Span> = Vec::new();
        spans.push(Span::plain(prefix.as_str()));
        spans.push(Span::unbreakable(target.as_str()));
        let detail: String = row_detail_text(entry, now_unix_seconds);
        if !detail.trim().is_empty() {
            spans.push(Span::plain("  "));
            spans.push(Span::plain(detail.as_str()));
        }
        // Continuation always starts under the path, after the number column.
        let path_column: usize = 4 + max_digits + 2;
        lines.push(Line::new(spans).with_continuation(path_column));
    }
    // The finished row list is this function's tail expression.
    return lines;
}

/// What:
///     `more_line` writes how many unanswered answers the cap kept off the screen.
/// Why:
///     The screen must never hide that more exist,
///     and it names their count in the same speech as folder and program counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moreLine(hidden: number): Line {
///   const words = hidden === 1 ? 'older one is' : 'older ones are';
///   return Line.plain(`  ${hidden} ${words} blocked the same way.`);
/// }
/// ```
fn more_line(hidden: usize) -> Line {
    // The newest ones stand above this line, so the ones left out are the older ones.
    let words: &str = if hidden == 1 {
        "older one is"
    } else {
        "older ones are"
    };
    // `format!` puts the count in front of the words that fit it.
    let text: String = format!("  {hidden} {words} blocked the same way.");
    return Line::plain(text.as_str());
}

/// What:
///     `unanswered_group_lines` writes the group sentence,
///     the compact rows and the more-line when the cap hid any.
/// Why:
///     `rules_list_screen` places this group below the own answers without owning its wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unansweredGroupLines(entries: RuleEntry[], now: number, startIndex: number,
///   maxDigits: number, hidden: number): Line[] {
///   const lines = [headingLine(groupHeading(entries)), Line.empty(), ...unansweredRows(...)];
///   if (hidden > 0) lines.push(moreLine(hidden));
///   return lines;
/// }
/// ```
pub(crate) fn unanswered_group_lines(
    entries: &[RuleEntry],
    now_unix_seconds: i64,
    start_index: usize,
    max_digits: usize,
    hidden: usize,
) -> Vec<Line> {
    // `Vec::new()` starts the group lines empty; `Line` holds styled spans before wrapping.
    let mut lines: Vec<Line> = Vec::new();
    let heading: &'static str = group_heading(entries);
    // `Vec::from` builds the heading spans: the indent then the emphasised sentence.
    let heading_spans: Vec<Span> =
        Vec::from([Span::plain("  "), Span::styled(heading, Emphasis::Heading)]);
    lines.push(Line::new(heading_spans));
    lines.push(Line::empty());
    for row_line in unanswered_rows(entries, now_unix_seconds, start_index, max_digits) {
        lines.push(row_line);
    }
    if hidden > 0 {
        lines.push(more_line(hidden));
    }
    return lines;
}
