//! What:
//!     Comparing a Security event's ISO 8601 time with the moment the live refusal watch began.
//! Why:
//!     A refusal after the watch began is counted live,
//!     so the log must not count it a second time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function isoTimeToUnixSeconds(text: string): number | undefined
//! export function logConnectionsBefore(connections: RefusedConnection[], watchStartUnix: number): RefusedConnection[]
//! ```

/// What:
///     `wfwc_windows_access::RefusedConnection` is one refusal read from Security event 5157.
/// Why:
///     Only log rows older than the live watch are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusedConnection } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::RefusedConnection;

/// What:
///     `iso_time_to_unix_seconds` reads Windows' UTC ISO 8601 event time as Unix seconds.
/// Why:
///     The cutoff comparison needs one numeric time from both sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isoTimeToUnixSeconds(text: string): number | undefined
/// ```
pub fn iso_time_to_unix_seconds(text: &str) -> Option<i64> {
    // `trimmed` has no surrounding spaces and must end with Z.
    let trimmed: &str = text.trim();
    // `plain` is the time text without its trailing Z.
    let plain: &str = trimmed.strip_suffix('Z')?;
    // `date_part` is YYYY-MM-DD and `time_part` starts with HH:MM:SS.
    let mut parts = plain.split(['T', ' ']);
    let date_part: &str = parts.next()?;
    let time_part: &str = parts.next()?;
    // `date_fields` are year, month and day.
    let date_fields: Vec<&str> = date_part.split('-').collect();
    if date_fields.len() != 3 {
        return None;
    }
    let year: i64 = date_fields[0].parse().ok()?;
    let month: i64 = date_fields[1].parse().ok()?;
    let day: i64 = date_fields[2].parse().ok()?;
    // `time_fields` are hour, minute and seconds with optional fraction.
    let time_fields: Vec<&str> = time_part.split(':').collect();
    if time_fields.len() != 3 {
        return None;
    }
    let hour: i64 = time_fields[0].parse().ok()?;
    let minute: i64 = time_fields[1].parse().ok()?;
    let second_text: &str = time_fields[2].split('.').next().unwrap_or("");
    let second: i64 = second_text.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    return Some(days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second);
}

/// What:
///     `days_from_civil` counts days since 1970-01-01 for a Gregorian date.
/// Why:
///     The cutoff compares Unix seconds,
///     which are days times 86400 plus the time of day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function daysFromCivil(year: number, month: number, day: number): number
/// ```
fn days_from_civil(
    year: i64,
    month: i64,
    day: i64,
) -> i64 {
    // `adjusted_year` shifts January and February into the previous year.
    let adjusted_year: i64 = year - if month <= 2 { 1 } else { 0 };
    // `era` groups 400-year cycles.
    let era: i64 = if adjusted_year >= 0 {
        adjusted_year
    } else {
        adjusted_year - 399
    } / 400;
    // `year_of_era` is the year inside its era.
    let year_of_era: i64 = adjusted_year - era * 400;
    // `month_part` moves March to month zero.
    let month_part: i64 = if month > 2 { month - 3 } else { month + 9 };
    // `day_of_year` is the day inside the shifted year.
    let day_of_year: i64 = (153 * month_part + 2) / 5 + day - 1;
    // `day_of_era` counts days inside the era with leap years.
    let day_of_era: i64 = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    return era * 146_097 + day_of_era - 719_468;
}

/// What:
///     `log_connections_before` keeps only refusals older than the live watch started.
/// Why:
///     Each refusal is counted once:
///     old ones from the log and newer ones only by the live watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logConnectionsBefore(connections: RefusedConnection[], watchStartUnix: number): RefusedConnection[]
/// ```
pub fn log_connections_before(
    connections: &[RefusedConnection],
    watch_start_unix: i64,
) -> Vec<RefusedConnection> {
    let mut older: Vec<RefusedConnection> = Vec::new();
    for connection in connections {
        // `event_unix` is the event time in Unix seconds when readable.
        let Some(event_unix) = iso_time_to_unix_seconds(connection.time.as_str()) else {
            continue;
        };
        if event_unix < watch_start_unix {
            older.push(connection.clone());
        }
    }
    return older;
}

/// What:
///     `mod tests` declares the cutoff controls.
/// Why:
///     The time comparison is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `refusal_log_time_tests.rs` beside `refusal_log_time.rs`.
/// ```
#[cfg(test)]
#[path = "refusal_log_time_tests.rs"]
mod tests;
