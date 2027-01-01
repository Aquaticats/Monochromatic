//! What:
//! Builds the one line the check prints for a removal or a non-lock refusal.
//! Why:
//! A healthy or missing database and a held Cargo lock print nothing,
//! and every printed outcome has exactly one line in the shadow's own message style.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair/outcome-line.ts
//! export function outcomeLine(outcome: GlobalCacheOutcome): string | undefined;
//! ```

/// What:
/// `use super::GlobalCacheOutcome;` imports the outcome type this module formats.
/// Why:
/// Each printed line is built from one outcome variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GlobalCacheOutcome } from './global-cache-repair.ts';
/// ```
use super::GlobalCacheOutcome;
/// What:
/// `use crate::constants::WARNING_LEAD;` imports the one text every warning of this crate begins with.
/// Why:
/// A refusal line prints a warning,
/// and the crate's guard requires every warning to take the same lead from one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WARNING_LEAD } from './constants.ts';
/// ```
use crate::constants::WARNING_LEAD;

/// What:
/// `fn is_sqlite_heading(line: &str) -> bool` says whether one line of SQLite's words is a database heading such as
/// `*** in database main ***`.
/// Why:
/// A heading names the database and describes no damage,
/// so neither the named row nor the count may include it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSqliteHeading = (line: string): boolean => {
///   const trimmed = line.trim();
///   return trimmed.startsWith('***') && trimmed.endsWith('***');
/// };
/// ```
fn is_sqlite_heading(line: &str) -> bool {
    // `trim` removes surrounding whitespace so a heading with a carriage return or spaces still matches.
    let trimmed: &str = line.trim();
    // `&&` requires both the opening and closing `***` markers a SQLite heading carries.
    return trimmed.starts_with("***") && trimmed.ends_with("***");
}

/// What:
/// `fn summarize_rows(text: &str) -> String` keeps the first damage row in SQLite's words and adds how many more
/// damage rows followed it.
/// Why:
/// `PRAGMA quick_check` returns its whole report as one SQLite row with one problem per line,
/// so joining every line would put every damaged row into one printed line,
/// while the reader needs the first damage and how many more damage rows SQLite printed;
/// a report with only a heading falls back to that heading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summarizeRows = (text: string): string => {
///   const prefix = text.startsWith('quick_check returned: ') ? 'quick_check returned: ' : '';
///   const body = text.slice(prefix.length);
///   const lines = body.split(/\r?\n/);
///   const damageRows = lines.filter((line) => !isSqliteHeading(line));
///   const chosen = damageRows[0] ?? lines[0] ?? '';
///   const more = Math.max(0, damageRows.length - 1);
///   const summary = more === 0 ? chosen : `${chosen} (and ${more} more ${more === 1 ? 'row' : 'rows'})`;
///   return `${prefix}${summary}`;
/// };
/// ```
fn summarize_rows(text: &str) -> String {
    // `match` strips the `quick_check returned: ` label from SQLite's first line so a heading after it is still
    // recognized, and keeps the prefix to put back in front of the chosen row.
    let (prefix, body): (&str, &str) = match text.strip_prefix("quick_check returned: ") {
        Some(rest) => ("quick_check returned: ", rest),
        None => ("", text),
    };
    // `first_line` keeps the report's first line as a fallback for a report that holds only headings.
    let mut first_line: Option<&str> = None;
    // `first_damage_row` holds the first non-heading line once one appears.
    let mut first_damage_row: Option<&str> = None;
    // `usize` is the platform's address-width unsigned integer (the siblings are `u32`, `u64` and `i64`),
    // and it is the count type standard iterators return.
    let mut more_damage_rows: usize = 0;
    // `for` walks the report once, collecting neither a list nor a stack of rows.
    for line in body.lines() {
        if first_line.is_none() {
            // `Some` wraps the present first line, whose sibling `None` means no line was seen yet.
            first_line = Some(line);
        }
        if is_sqlite_heading(line) {
            continue;
        }
        if first_damage_row.is_none() {
            // `Some` wraps the first damage row as the present value.
            first_damage_row = Some(line);
        } else {
            more_damage_rows += 1;
        }
    }
    // `match` takes the first damage row, falling back to the first heading when no damage row exists.
    let chosen_row: &str = match first_damage_row {
        Some(line) => line,
        None => match first_line {
            Some(line) => line,
            None => {
                // `String::new()` makes an owned empty String, the owning sibling of the borrowed `&str`.
                return String::new();
            }
        },
    };
    if more_damage_rows == 0 {
        // `to_string` copies the borrowed chosen row into the owned String this function returns.
        return format!("{prefix}{chosen_row}");
    }
    // `row_word` picks the singular noun only when SQLite printed one damage row after the first.
    let row_word: &str = if more_damage_rows == 1 { "row" } else { "rows" };
    // `format!` builds one line naming the first damage row and how many more damage rows SQLite printed after it.
    return format!("{prefix}{chosen_row} (and {more_damage_rows} more {row_word})");
}

/// What:
/// `pub fn outcome_line(outcome: &GlobalCacheOutcome) -> Option<String>` builds the one line a deletion or non-lock
/// refusal prints.
/// Why:
/// A healthy or missing database and a held Cargo lock print nothing,
/// and every printed outcome has exactly one line in the shadow's own message style.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outcomeLine(outcome: GlobalCacheOutcome): string | undefined { ... }
/// ```
pub fn outcome_line(outcome: &GlobalCacheOutcome) -> Option<String> {
    // `match` picks the outcome arm and binds its fields.
    match outcome {
        GlobalCacheOutcome::Missing {
            ..
        }
        | GlobalCacheOutcome::Healthy {
            ..
        }
        | GlobalCacheOutcome::Locked {
            ..
        }
        | GlobalCacheOutcome::RecoveryPending {
            ..
        } => {
            return None;
        }
        GlobalCacheOutcome::Removed {
            database_path,
            reason,
        } => {
            // `format!` builds the one line from the path and SQLite's words,
            // and `Some` wraps it as the present value.
            return Some(format!(
                "cargo-shadow: removed damaged Cargo last-use database {}: SQLite said: {}; Cargo makes a fresh database on its next save",
                database_path.display(),
                summarize_rows(reason)
            ));
        }
        GlobalCacheOutcome::Busy {
            database_path,
            reason,
        } => {
            return Some(format!(
                "{WARNING_LEAD}left Cargo last-use database {} in place: SQLite said: {}",
                database_path.display(),
                summarize_rows(reason)
            ));
        }
        GlobalCacheOutcome::DamagedWithoutLock {
            database_path,
            reason,
        } => {
            return Some(format!(
                "{WARNING_LEAD}left damaged Cargo last-use database {} in place: Cargo's lock was not taken ({})",
                database_path.display(),
                summarize_rows(reason)
            ));
        }
        GlobalCacheOutcome::Failed {
            database_path,
            reason,
        } => {
            return Some(format!(
                "{WARNING_LEAD}left Cargo last-use database {} in place: {}",
                database_path.display(),
                summarize_rows(reason)
            ));
        }
    }
}
