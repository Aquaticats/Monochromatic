//! What:
//!  One gate's label checks,
//!  its local timestamp and systemd unit name,
//!  and the worktree label stem.
//! Why:
//!  The unit name,
//!  log file and image tag all carry one short kebab-case label and second-precise stamp.
//!  Captured from `package/git-policy/cli/bin/native-gate-unit-name.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateLabelProblems, localStamp, gateUnitName, gateLabelStem, gateLabelOnMainTip } from './native-gate-unit-name.ts';
//! ```

/// Import the refusal type for a moment that cannot be converted.
use crate::gate_arguments_error::NativeVerificationError;
/// Import the C scalar types used by the local-time call.
use std::ffi::{
    c_char,
    c_int,
    c_long,
};
/// Import serde derives so fixture local parts read directly.
use serde::{
    Deserialize,
    Serialize,
};
/// Import the system clock.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Prefix of every gate unit name.
pub const GATE_UNIT_NAME_PREFIX: &str = "gpc-gate";
/// Label the refusal quotes as usable.
const USABLE_LABEL_EXAMPLE: &str = "parallel-rounds-rebuilt-note";
/// Minutes in one hour.
const MINUTES_PER_HOUR: i64 = 60;
/// Digits a two-part stamp component keeps.
const TWO_DIGITS: usize = 2;
/// Digits a year keeps.
const YEAR_DIGITS: usize = 4;

/// What:
///  The local calendar parts of one moment and its zone offset.
/// Why:
///  The stamp formatting is testable from explicit parts without reading a machine zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LocalParts = { year: number; month: number; day: number; hour: number; minute: number; second: number; offsetMinutes: number };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalParts {
    /// Four-digit local year.
    pub year: i64,
    /// Local month from one to twelve.
    pub month: u32,
    /// Local day of the month.
    pub day: u32,
    /// Local hour.
    pub hour: u32,
    /// Local minute.
    pub minute: u32,
    /// Local second.
    pub second: u32,
    /// Minutes west of UTC,
    /// as JavaScript's `getTimezoneOffset` reports them.
    #[serde(rename = "offsetMinutes")]
    pub offset_minutes_west: i32,
}

/// The C `struct tm` layout on this platform.
#[repr(C)]
struct CTimeParts {
    /// Seconds within the minute,
    /// zero to sixty (60 covers a leap second).
    seconds: c_int,
    /// Minutes within the hour,
    /// zero to fifty-nine.
    minutes: c_int,
    /// Hours since midnight,
    /// zero to twenty-three.
    hours: c_int,
    /// Day of the month,
    /// one to thirty-one.
    day_of_month: c_int,
    /// Month of the year,
    /// zero for January to eleven for December.
    month: c_int,
    /// Years since 1900,
    /// so 2026 is stored as 126.
    year_since_1900: c_int,
    /// Day of the week,
    /// zero for Sunday to six for Saturday.
    weekday: c_int,
    /// Day of the year,
    /// zero to 365.
    day_of_year: c_int,
    /// Nonzero while daylight saving time is in effect.
    daylight_saving: c_int,
    /// Seconds east of UTC the local zone stands at,
    /// which is the negative of JavaScript's `getTimezoneOffset` in minutes.
    offset_seconds_east: c_long,
    /// Pointer to the zone's short name,
    /// owned by the C library and read only here.
    zone_name: *const c_char,
}

// The C library functions that map an instant to local calendar parts.
unsafe extern "C" {
    /// What:
    ///  `tzset()` makes the C library re-read the process time zone from the `TZ` variable.
    /// Why:
    ///  a probe is started with a chosen `TZ`,
    ///  and the library reads it only when asked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.env.TZ;
    /// ```
    fn tzset();
    /// What:
    ///  `localtime_r(time, result)` fills `result` with the local calendar parts of one epoch second
    ///  and writes them back through the pointer.
    /// Why:
    ///  the local stamp the gate tests compare comes from the C library's own zone rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Date(seconds * 1000).toLocaleString();
    /// ```
    fn localtime_r(
        time: *const i64,
        result: *mut CTimeParts,
    ) -> *mut CTimeParts;
}

/// Why one label cannot name a unit,
/// empty when it can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateLabelProblems({ label }): readonly string[]
/// ```
pub fn gate_label_problems(label: &str) -> Vec<String> {
    if label.is_empty() {
        return vec![format!(
            "the label is empty, and it names the gate's systemd unit, its log file and the image tag of its tests; pass a short kebab-case slug such as {USABLE_LABEL_EXAMPLE}."
        )];
    }
    for character in label.chars() {
        let allowed: bool = character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '-';
        if !allowed {
            return vec![format!(
                "the label \"{label}\" must use only lowercase letters, digits and hyphens, because it names the systemd unit, the log file and the image tag; for example {USABLE_LABEL_EXAMPLE}."
            )];
        }
    }
    return Vec::new();
}

/// Pad a number on the left to a fixed width.
fn padded(
    value: i64,
    width: usize,
) -> String {
    let text: String = value.to_string();
    if text.len() >= width {
        return text;
    }
    let mut padded_text: String = String::new();
    for _index in 0..(width - text.len()) {
        padded_text.push('0');
    }
    padded_text.push_str(text.as_str());
    return padded_text;
}

/// Format local parts as a second-precise basic timestamp with its offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function localStamp({ moment }): string
/// ```
pub fn local_stamp_from_parts(parts: &LocalParts) -> String {
    let sign: char = if parts.offset_minutes_west > 0 {
        '-'
    } else {
        '+'
    };
    let absolute: i64 = i64::from(parts.offset_minutes_west).abs();
    return format!(
        "{}{}{}T{}{}{}{sign}{}{}",
        padded(parts.year, YEAR_DIGITS),
        padded(i64::from(parts.month), TWO_DIGITS),
        padded(i64::from(parts.day), TWO_DIGITS),
        padded(i64::from(parts.hour), TWO_DIGITS),
        padded(i64::from(parts.minute), TWO_DIGITS),
        padded(i64::from(parts.second), TWO_DIGITS),
        padded(absolute / MINUTES_PER_HOUR, TWO_DIGITS),
        padded(absolute % MINUTES_PER_HOUR, TWO_DIGITS)
    );
}

/// Convert a system moment to epoch seconds,
/// flooring toward negative infinity.
fn epoch_seconds(moment: SystemTime) -> Option<i64> {
    match moment.duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            return i64::try_from(duration.as_secs()).ok();
        }
        Err(error) => {
            let duration = error.duration();
            let seconds: i64 = i64::try_from(duration.as_secs()).ok()?;
            if duration.subsec_nanos() == 0 {
                return Some(-seconds);
            }
            return Some(-seconds - 1);
        }
    }
}

/// The gate and the branch log use the same local calendar and check a failed conversion.
pub(crate) fn local_parts_at_epoch_second(seconds: i64) -> Option<LocalParts> {
    let mut parts = CTimeParts {
        seconds: 0,
        minutes: 0,
        hours: 0,
        day_of_month: 0,
        month: 0,
        year_since_1900: 0,
        weekday: 0,
        day_of_year: 0,
        daylight_saving: 0,
        offset_seconds_east: 0,
        zone_name: std::ptr::null(),
    };
    // SAFETY: `seconds` is a valid pointer for the call and `parts` is writable storage
    // that outlives it; `localtime_r` writes only into the supplied structure.
    let outcome: *mut CTimeParts = unsafe {
        tzset();
        localtime_r(&seconds, &mut parts)
    };
    if outcome.is_null() {
        return None;
    }
    let offset_minutes_west: i32 = i32::try_from(-(parts.offset_seconds_east / 60)).ok()?;
    return Some(LocalParts {
        year: i64::from(parts.year_since_1900) + 1900,
        month: u32::try_from(parts.month + 1).ok()?,
        day: u32::try_from(parts.day_of_month).ok()?,
        hour: u32::try_from(parts.hours).ok()?,
        minute: u32::try_from(parts.minutes).ok()?,
        second: u32::try_from(parts.seconds).ok()?,
        offset_minutes_west,
    });
}

/// Stamp one moment in this machine's time zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// localStamp({ moment });
/// ```
pub fn local_stamp(moment: SystemTime) -> Result<String, NativeVerificationError> {
    let parts: LocalParts = match epoch_seconds(moment).and_then(local_parts_at_epoch_second) {
        Some(found) => found,
        None => {
            return Err(NativeVerificationError::new(
                "the gate moment could not be read in this machine's local time zone.",
            ));
        }
    };
    return Ok(local_stamp_from_parts(&parts));
}

/// Stamp the current moment in this machine's time zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// localStamp({ moment: new Date() });
/// ```
pub fn local_stamp_now() -> Result<String, NativeVerificationError> {
    return local_stamp(SystemTime::now());
}

/// The systemd unit name of one gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateUnitName({ label, stamp }): string
/// ```
pub fn gate_unit_name(
    label: &str,
    stamp: &str,
) -> String {
    return format!("{GATE_UNIT_NAME_PREFIX}-{label}-{stamp}");
}

/// The worktree name without its leading `gate-`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateLabelStem({ worktree }): string
/// ```
pub fn gate_label_stem(worktree: &str) -> String {
    let mut last_non_empty: Option<&str> = None;
    for segment in worktree.split('/') {
        if !segment.is_empty() {
            last_non_empty = Some(segment);
        }
    }
    let name: &str = match last_non_empty {
        Some(found) => found,
        None => worktree,
    };
    return match name.strip_prefix("gate-") {
        Some(stripped) => stripped.to_string(),
        None => name.to_string(),
    };
}

/// The label of a gate moved to the tip of `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateLabelOnMainTip({ worktree, sha }): string
/// ```
pub fn gate_label_on_main_tip(
    worktree: &str,
    sha: &str,
) -> String {
    return format!("{}-on-{sha}", gate_label_stem(worktree));
}

/// Sidecar unit controls for the gate unit name.
#[cfg(test)]
#[path = "gate_arguments_unit_name_tests.rs"]
mod tests;
