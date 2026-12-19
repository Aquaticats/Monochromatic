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
/// `fn summarize_rows(text: &str) -> String` keeps the first line of SQLite's words and adds how many more lines
/// followed it.
/// Why:
/// `PRAGMA quick_check` returns its whole report as one SQLite row with one problem per line,
/// so joining every line would put every damaged row into one printed line,
/// while the reader needs the first problem and how many more rows SQLite printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summarizeRows = (text: string): string => {
///   const lines = text.split(/\r?\n/);
///   if (lines.length === 1) return lines[0];
///   return `${lines[0]} (and ${lines.length - 1} more ${lines.length === 2 ? 'row' : 'rows'})`;
/// };
/// ```
fn summarize_rows(text: &str) -> String {
    // `lines` walks the text's lines without collecting them into a list.
    let mut lines = text.lines();
    // `match` extracts the first line's present `Some(line)` value or takes the absent `None` branch for empty text.
    let first_row: &str = match lines.next() {
        Some(line) => line,
        None => {
            // `String::new()` makes an owned empty String, the owning sibling of the borrowed `&str`.
            return String::new();
        }
    };
    // `count` counts the remaining lines in the same single pass;
    // `usize` is the platform's address-width unsigned integer (the siblings are `u32`, `u64` and `i64`),
    // and it is the count type standard iterators return.
    let more_rows: usize = lines.count();
    if more_rows == 0 {
        // `to_string` copies the borrowed first row into the owned String this function returns.
        return first_row.to_string();
    }
    // `row_word` picks the singular noun only when SQLite printed one row after the first.
    let row_word: &str = if more_rows == 1 { "row" } else { "rows" };
    // `format!` builds one line naming the first row and how many more rows SQLite printed after it.
    return format!("{first_row} (and {more_rows} more {row_word})");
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
