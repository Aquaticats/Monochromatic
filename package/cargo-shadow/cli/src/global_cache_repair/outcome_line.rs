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
/// `fn one_line(text: &str) -> String` turns every line break in SQLite's words into a space.
/// Why:
/// `PRAGMA quick_check` reports a damaged database in several lines,
/// and the shadow prints a deletion or refusal as exactly one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneLine = (text: string): string => text.replace(/[\r\n]/g, ' ');
/// ```
fn one_line(text: &str) -> String {
    return text.replace(['\n', '\r'], " ");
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
                "cargo-shadow: removed damaged Cargo last-use database {}: SQLite said: {}",
                database_path.display(),
                one_line(reason)
            ));
        }
        GlobalCacheOutcome::Busy {
            database_path,
            reason,
        } => {
            return Some(format!(
                "{WARNING_LEAD}left Cargo last-use database {} in place: SQLite said: {}",
                database_path.display(),
                one_line(reason)
            ));
        }
        GlobalCacheOutcome::DamagedWithoutLock {
            database_path,
            reason,
        } => {
            return Some(format!(
                "{WARNING_LEAD}left damaged Cargo last-use database {} in place: Cargo's lock was not taken ({})",
                database_path.display(),
                one_line(reason)
            ));
        }
        GlobalCacheOutcome::Failed {
            database_path,
            reason,
        } => {
            return Some(format!(
                "{WARNING_LEAD}left Cargo last-use database {} in place: {}",
                database_path.display(),
                one_line(reason)
            ));
        }
    }
}
