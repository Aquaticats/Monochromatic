//! What:
//!     One JSON line that says how a take-over command ended,
//!     its ending names and its reader.
//! Why:
//!     The service reports how it ended as structured data and the console reads that line instead of words in an error text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type TakeoverEnding = 'done' | 'declined' | 'rolled_back' | 'plan_changed' | 'failed' | 'rollback_failed';
//! export type TakeoverEndingDetails = { ending: TakeoverEnding; oldServiceWasRunning?: boolean };
//! export function formatTakeoverEndingLine(ending: TakeoverEnding): string
//! export function formatTakeoverEndingLineWithState(ending: TakeoverEnding, oldServiceWasRunning: boolean | undefined): string
//! export function parseTakeoverEndingDetails(text: string): TakeoverEndingDetails | undefined
//! export function parseTakeoverEndingLine(text: string): TakeoverEnding | undefined
//! ```

/// What:
///     `TakeoverFailureReason` is the structured why of a failed take-over step.
/// Why:
///     The ending line carries it from the service to the console without prose parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailureReason } from './takeover_failure_reason.ts';
/// ```
use crate::takeover_failure_reason::TakeoverFailureReason;
/// What:
///     `Deserialize, Serialize` name the ending values once for both the service line and the console reader.
/// Why:
///     The service writes and the console reads the same ending names without a second list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `TAKEOVER_ENDING_WHAT` is the `what` word of an ending line in the JSON progress output.
/// Why:
///     The line is a distinct kind of JSON line from phase and rule progress.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKEOVER_ENDING_WHAT = 'ending';
/// ```
pub const TAKEOVER_ENDING_WHAT: &str = "ending";

/// What:
///     `TakeoverEnding` is every way `wfwc-svc.exe takeover` can end.
///     Its sibling is the error text,
///     which mixes an ending with explanation and cannot be read reliably.
/// Why:
///     The raised part and the console agree on one name for each ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverEnding = 'done' | 'declined' | 'rolled_back' | 'plan_changed' | 'failed' | 'rollback_failed';
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TakeoverEnding {
    /// The new service is running and the take-over finished.
    Done,
    /// The person answered no;
    /// nothing changed.
    Declined,
    /// A rollback finished and the older service runs again.
    RolledBack,
    /// The plan no longer matched after confirmation;
    /// nothing changed.
    PlanChanged,
    /// The take-over failed and putting the older version back did not fail.
    Failed,
    /// The take-over failed and putting the older version back failed too.
    RollbackFailed,
}

/// What:
///     `TakeoverEndingDetails` is one parsed ending line with the old service's before state when sent.
/// Why:
///     A put-back succeeds only when the older version is as it was before the take-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverEndingDetails = { ending: TakeoverEnding; old_service_was_running: boolean | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TakeoverEndingDetails {
    /// The ending itself.
    pub ending: TakeoverEnding,
    /// Whether the old service ran before the take-over,
    /// when the service sent that fact with a rollback ending.
    pub old_service_was_running: Option<bool>,
    /// The structured why of a failed take-over step,
    /// when the service sent one.
    pub reason: Option<TakeoverFailureReason>,
    /// The structured why putting the older version back failed,
    /// when the service sent one.
    pub going_back_reason: Option<TakeoverFailureReason>,
    /// Whether the service program started in the put-back direction,
    /// when it sent that fact.
    pub putting_back: Option<bool>,
}

/// What:
///     `TakeoverEndingLine` is the JSON shape of one ending line.
///     Its sibling is the formatted text,
///     which must still be parsed back into one ending.
/// Why:
///     Serde reads and writes the fields with the ending names defined once in `TakeoverEnding`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverEndingLine = {
///   what: string; ending: TakeoverEnding; count: number; of: number;
///   old_service_was_running?: boolean;
/// };
/// ```
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TakeoverEndingLine {
    /// The fixed `what` word naming an ending line.
    what: String,
    /// The ending itself.
    ending: TakeoverEnding,
    /// One when something finished and zero when the ending changed nothing.
    #[serde(default)]
    count: usize,
    /// One total ending value.
    #[serde(default)]
    of: usize,
    /// Whether the old service ran before the take-over,
    /// sent only for a rollback ending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    old_service_was_running: Option<bool>,
    /// The structured why of a failed take-over step,
    /// sent only with a failed ending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reason: Option<TakeoverFailureReason>,
    /// The structured why putting the older version back failed,
    /// sent only with a failed ending that also failed to put back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    going_back_reason: Option<TakeoverFailureReason>,
    /// Whether the service program started in the put-back direction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    putting_back: Option<bool>,
}

/// What:
///     `format_takeover_ending_line` writes one ending as one JSON object line.
/// Why:
///     The service prints this line after every ending,
///     including failed endings that return an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatTakeoverEndingLine(ending: TakeoverEnding): string {
///   const count = ending === 'done' || ending === 'rolled_back' ? 1 : 0;
///   return JSON.stringify({ what: TAKEOVER_ENDING_WHAT, ending, count, of: 1 });
/// }
/// ```
pub fn format_takeover_ending_line(ending: TakeoverEnding) -> String {
    return format_takeover_ending_line_with_state(ending, None);
}

/// What:
///     `format_takeover_ending_line_with_state` writes one ending line and optionally the old service's state.
/// Why:
///     A rollback ending carries whether the old service was running before the take-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatTakeoverEndingLineWithState(ending: TakeoverEnding, oldServiceWasRunning: boolean | undefined): string {
///   const count = ending === 'done' || ending === 'rolled_back' ? 1 : 0;
///   const line = { what: TAKEOVER_ENDING_WHAT, ending, count, of: 1 };
///   if (oldServiceWasRunning !== undefined) line.old_service_was_running = oldServiceWasRunning;
///   return JSON.stringify(line);
/// }
/// ```
pub fn format_takeover_ending_line_with_state(
    ending: TakeoverEnding,
    old_service_was_running: Option<bool>,
) -> String {
    return format_takeover_ending_line_with_details(ending, old_service_was_running, None);
}

/// What:
///     `format_takeover_ending_line_with_details` writes one ending line with its old-service state and reason.
/// Why:
///     The console needs the structured reason of a failed step to show why under what failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatTakeoverEndingLineWithDetails(ending: TakeoverEnding, oldServiceWasRunning: boolean | undefined, reason: TakeoverFailureReason | undefined): string
/// ```
pub fn format_takeover_ending_line_with_details(
    ending: TakeoverEnding,
    old_service_was_running: Option<bool>,
    reason: Option<TakeoverFailureReason>,
) -> String {
    return format_takeover_ending_line_with_reasons(ending, old_service_was_running, reason, None);
}

/// What:
///     `format_takeover_ending_line_with_reasons` writes one ending line with both failure reasons.
/// Why:
///     A failure screen tells the forward reason and a differing put-back reason apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatTakeoverEndingLineWithReasons(ending: TakeoverEnding, oldServiceWasRunning: boolean | undefined, reason: TakeoverFailureReason | undefined, goingBackReason: TakeoverFailureReason | undefined): string
/// ```
pub fn format_takeover_ending_line_with_reasons(
    ending: TakeoverEnding,
    old_service_was_running: Option<bool>,
    reason: Option<TakeoverFailureReason>,
    going_back_reason: Option<TakeoverFailureReason>,
) -> String {
    return format_takeover_ending_line_with_direction(
        ending,
        old_service_was_running,
        reason,
        going_back_reason,
        None,
    );
}

/// What:
///     `format_takeover_ending_line_with_direction` writes one ending line with the started direction.
/// Why:
///     The service program knows whether it started forward or toward putting the older version back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatTakeoverEndingLineWithDirection(ending: TakeoverEnding, oldServiceWasRunning: boolean | undefined, reason: TakeoverFailureReason | undefined, goingBackReason: TakeoverFailureReason | undefined, puttingBack: boolean | undefined): string
/// ```
pub fn format_takeover_ending_line_with_direction(
    ending: TakeoverEnding,
    old_service_was_running: Option<bool>,
    reason: Option<TakeoverFailureReason>,
    going_back_reason: Option<TakeoverFailureReason>,
    putting_back: Option<bool>,
) -> String {
    // `count` is one for endings that completed work and zero for endings that changed nothing.
    let count: usize = match ending {
        TakeoverEnding::Done | TakeoverEnding::RolledBack => 1,
        TakeoverEnding::Declined
        | TakeoverEnding::PlanChanged
        | TakeoverEnding::Failed
        | TakeoverEnding::RollbackFailed => 0,
    };
    // `TakeoverEndingLine` writes the same field names with the ending name from the enum.
    let line: TakeoverEndingLine = TakeoverEndingLine {
        what: TAKEOVER_ENDING_WHAT.to_string(),
        ending,
        count,
        of: 1,
        old_service_was_running,
        reason,
        going_back_reason,
        putting_back,
    };
    // Serializing plain fields and an enum cannot fail; an empty fallback would read as an unknown ending.
    return serde_json::to_string(&line).unwrap_or_default();
}

/// What:
///     `parse_takeover_ending_line` reads one ending line or returns `None` for another line.
/// Why:
///     A progress line and a broken line are not an ending;
///     no ending line means the program ended in an unknown way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTakeoverEndingLine(text: string): TakeoverEnding | undefined {
///   try {
///     const value = JSON.parse(text.trim());
///     if (value.what !== TAKEOVER_ENDING_WHAT) return undefined;
///     return parseEnding(value.ending);
///   } catch { return undefined; }
/// }
/// ```
pub fn parse_takeover_ending_line(text: &str) -> Option<TakeoverEnding> {
    let details: TakeoverEndingDetails = parse_takeover_ending_details(text)?;
    return Some(details.ending);
}

/// What:
///     `parse_takeover_ending_details` reads one ending line with its optional old-service state.
/// Why:
///     The command needs the before state to judge a put-back ending as success or failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTakeoverEndingDetails(text: string): TakeoverEndingDetails | undefined {
///   try {
///     const value = JSON.parse(text.trim());
///     if (value.what !== TAKEOVER_ENDING_WHAT) return undefined;
///     return { ending: value.ending, old_service_was_running: value.old_service_was_running };
///   } catch { return undefined; }
/// }
/// ```
pub fn parse_takeover_ending_details(text: &str) -> Option<TakeoverEndingDetails> {
    // `serde_json::from_str` reads the object shape or fails.
    let parsed: Result<TakeoverEndingLine, _> = serde_json::from_str(text.trim());
    let line: TakeoverEndingLine = match parsed {
        Ok(value) => value,
        Err(_) => {
            // `None` says this line is not an ending line.
            return None;
        }
    };
    if line.what != TAKEOVER_ENDING_WHAT {
        // `None` says another JSON progress line is not an ending.
        return None;
    }
    // `Some(...)` hands the ending and its optional before state to the command.
    return Some(TakeoverEndingDetails {
        ending: line.ending,
        old_service_was_running: line.old_service_was_running,
        reason: line.reason,
        going_back_reason: line.going_back_reason,
        putting_back: line.putting_back,
    });
}

/// What:
///     `mod tests` declares the sidecar ending line controls.
/// Why:
///     Formatting and reading every ending name is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_ending_tests.rs` beside `takeover_ending.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_ending_tests.rs"]
mod tests;
