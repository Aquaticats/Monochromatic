//! Gate labels,
//! second-precise local stamps and systemd unit names.
//!
//! What:
//!  Validates a gate label,
//!  formats the local stamp a unit carries,
//!  and builds the unit and main-tip labels.
//! Why:
//!  The label names the unit,
//!  the log file and the image tag,
//!  and the captured fixtures freeze every accepted and refused form.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateLabelProblems, gateUnitName, localStamp, gateLabelOnMainTip } from './native-gate-unit-name.ts';
//! ```

/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     an unformattable stamp is reported through the same refusal type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the existing UTC calendar formatter.
///
/// What:
///     `journal_since` formats a Unix millisecond moment as `YYYY-MM-DD HH:MM:SS UTC`.
/// Why:
///     shifting the moment by the local offset and reusing this formatter avoids a second calendar implementation,
///     and its range refusal is still reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.prototype.getFullYear / getMonth / getDate / getHours / getMinutes / getSeconds
/// ```
use crate::installation_journal_since::journal_since;

/// Prefix of every gate unit name.
///
/// What:
///     `GATE_UNIT_NAME_PREFIX` is `gpc-gate`.
/// Why:
///     existing logs,
///     journal entries and searches keep naming the same runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateUnitNamePrefix = 'gpc-gate';
/// ```
pub const GATE_UNIT_NAME_PREFIX: &str = "gpc-gate";

/// A usable label example quoted by a refusal.
///
/// What:
///     `USABLE_LABEL_EXAMPLE` is `parallel-rounds-rebuilt-note`.
/// Why:
///     a person sees the shape rather than a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usableLabelExample = 'parallel-rounds-rebuilt-note';
/// ```
const USABLE_LABEL_EXAMPLE: &str = "parallel-rounds-rebuilt-note";

/// Characters a label keeps.
///
/// What:
///     `LABEL_CHARACTERS` is ASCII lowercase letters,
///     digits and hyphen;
///     its sibling a Unicode lowercase set would accept text systemd refuses.
/// Why:
///     a gate label is short kebab case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const labelCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789-';
/// ```
const LABEL_CHARACTERS: &str = "abcdefghijklmnopqrstuvwxyz0123456789-";

/// Minutes in one hour.
///
/// What:
///     `MINUTES_PER_HOUR` is 60.
/// Why:
///     the offset sign and four digits split minutes into hours and minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const minutesPerHour = 60;
/// ```
const MINUTES_PER_HOUR: i32 = 60;

/// Why a label cannot name a unit,
/// one line each.
///
/// What:
///     refuses an empty label or the first character outside lowercase letters,
///     digits and hyphens.
/// Why:
///     the launch refuses a bad label before systemd reports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateLabelProblems({ label }): readonly string[]
/// ```
pub fn gate_label_problems(label: &str) -> Vec<String> {
    if label.is_empty() {
        return vec![format!(
            "the label is empty, and it names the gate's systemd unit, its log file and the image tag of its tests; pass a short kebab-case slug such as {USABLE_LABEL_EXAMPLE}."
        )];
    }
    for character in label.chars() {
        if !LABEL_CHARACTERS.contains(character) {
            return vec![format!(
                "the label \"{label}\" must use only lowercase letters, digits and hyphens, because it names the systemd unit, the log file and the image tag; for example {USABLE_LABEL_EXAMPLE}."
            )];
        }
    }
    return Vec::new();
}

/// One moment as a second-precise ISO 8601 basic timestamp with its offset.
///
/// What:
///     shifts the Unix millisecond moment by the JavaScript-style timezone offset,
///     formats its local calendar and time through the shared UTC formatter,
///     and appends the offset sign and four digits.
/// Why:
///     the unit name and log name carry the moment the gate started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function localStamp({ moment }): string
/// ```
pub fn format_local_stamp(
    unix_milliseconds: i64,
    timezone_offset_minutes: i32,
) -> Result<String, NativeGateError> {
    let offset_milliseconds: i64 = i64::from(timezone_offset_minutes) * 60_000;
    let local_milliseconds: i64 = unix_milliseconds - offset_milliseconds;
    let utc_text: String = match journal_since(local_milliseconds) {
        Ok(text) => text,
        Err(error) => {
            return Err(NativeGateError::new(format!(
                "the moment could not be stamped: {}",
                error.message()
            )));
        }
    };
    let year: &str = &utc_text[0..4];
    let month: &str = &utc_text[5..7];
    let day: &str = &utc_text[8..10];
    let hour: &str = &utc_text[11..13];
    let minute: &str = &utc_text[14..16];
    let second: &str = &utc_text[17..19];
    let sign: char = if timezone_offset_minutes > 0 {
        '-'
    } else {
        '+'
    };
    let absolute_minutes: i32 = timezone_offset_minutes.abs();
    let offset_hours: i32 = absolute_minutes / MINUTES_PER_HOUR;
    let offset_remainder: i32 = absolute_minutes % MINUTES_PER_HOUR;
    return Ok(format!(
        "{year}{month}{day}T{hour}{minute}{second}{sign}{offset_hours:02}{offset_remainder:02}"
    ));
}

/// The JavaScript-style timezone offset of the current local moment.
///
/// What:
///     reads the wrapper's public local ISO stamp and converts its sign and hour,
///     minute offset into JavaScript's positive-west minutes.
/// Why:
///     the command needs the zone offset at its own moment without adding a time-zone dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date().getTimezoneOffset()
/// ```
pub fn local_offset_minutes_now() -> i32 {
    let text: String =
        git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::now_with_offset();
    if text.len() < 6 {
        return 0;
    }
    let offset_text: &str = &text[text.len() - 6..];
    let sign: char = offset_text.chars().next().unwrap_or('+');
    let hours_text: &str = &offset_text[1..3];
    let minutes_text: &str = &offset_text[4..6];
    let hours: i32 = hours_text.parse::<i32>().unwrap_or(0);
    let minutes: i32 = minutes_text.parse::<i32>().unwrap_or(0);
    let east_minutes: i32 = hours * MINUTES_PER_HOUR + minutes;
    if sign == '-' {
        return east_minutes;
    }
    return -east_minutes;
}

/// One local moment's Unix milliseconds and JavaScript-style offset.
///
/// What:
///     `LocalMoment` owns the two numbers a stamp needs;
///     its sibling a bare `SystemTime` would lose the zone offset.
/// Why:
///     start unit and main tip name a stamp from the moment the command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { moment: Date }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalMoment {
    /// Milliseconds since the Unix epoch.
    pub unix_milliseconds: i64,
    /// Minutes west of UTC,
    /// as JavaScript's `getTimezoneOffset` reports them.
    pub timezone_offset_minutes: i32,
}

/// The current local moment.
///
/// What:
///     reads the system clock in milliseconds and the local zone offset.
/// Why:
///     a launch stamps its unit name with now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { moment: new Date() }
/// ```
pub fn local_moment_now() -> LocalMoment {
    let unix_milliseconds: i64 =
        match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(duration) => i64::try_from(duration.as_millis()).unwrap_or(i64::MAX),
            Err(_error) => 0,
        };
    return LocalMoment {
        unix_milliseconds,
        timezone_offset_minutes: local_offset_minutes_now(),
    };
}

/// The stamp of one local moment.
///
/// What:
///     calls `format_local_stamp` with the moment's two numbers.
/// Why:
///     start unit builds its unit name from this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// localStamp({ moment });
/// ```
pub fn local_stamp(moment: LocalMoment) -> Result<String, NativeGateError> {
    return format_local_stamp(moment.unix_milliseconds, moment.timezone_offset_minutes);
}

/// The name of one gate's systemd unit.
///
/// What:
///     joins the prefix,
///     the label and the stamp with hyphens.
/// Why:
///     the unit,
///     log file and image tag share this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateUnitName({ label, stamp }): string
/// ```
pub fn gate_unit_name(
    label: &str,
    stamp: &str,
) -> String {
    return format!("{GATE_UNIT_NAME_PREFIX}-{label}-{stamp}");
}

/// The worktree-name part of a main-tip label.
///
/// What:
///     takes the last non-empty slash segment and drops one leading `gate-`.
/// Why:
///     the label already says what the unit is without repeating `gate-`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateLabelStem({ worktree }): string
/// ```
pub fn gate_label_stem(worktree: &str) -> String {
    let name: &str = match worktree
        .split('/')
        .filter(|segment| return !segment.is_empty())
        .next_back()
    {
        Some(found) => found,
        None => worktree,
    };
    return match name.strip_prefix("gate-") {
        Some(stem) => stem.to_string(),
        None => name.to_string(),
    };
}

/// The label of a gate started at the tip of main.
///
/// What:
///     joins the worktree stem and `-on-<sha>`.
/// Why:
///     a log names the tree and commit it tested after main moves on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateLabelOnMainTip({ worktree, sha }): string
/// ```
pub fn gate_label_on_main_tip(
    worktree: &str,
    sha: &str,
) -> String {
    return format!("{}-on-{sha}", gate_label_stem(worktree));
}
