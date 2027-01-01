//! What:
//!     Reading Windows event time text as Unix seconds.
//! Why:
//!     The service reports when a refusal happened as Windows' ISO 8601 text,
//!     and the stopped list speaks times such as `2 minutes ago`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function parseIso8601ToUnixSeconds(text: string): number | undefined
//! ```

/// What:
///     `SECONDS_PER_DAY` is how many seconds one calendar day holds.
/// Why:
///     Converting days since the Unix epoch to seconds multiplies by this named count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_DAY = 86400;
/// ```
const SECONDS_PER_DAY: i64 = 86_400;
/// What:
///     `SECONDS_PER_HOUR` is how many seconds one hour holds.
/// Why:
///     Time text splits hours,
///     minutes and seconds and each part converts through its unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_HOUR = 3600;
/// ```
const SECONDS_PER_HOUR: i64 = 3_600;
/// What:
///     `SECONDS_PER_MINUTE` is how many seconds one minute holds.
/// Why:
///     The minute field converts to seconds with this named count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_MINUTE = 60;
/// ```
const SECONDS_PER_MINUTE: i64 = 60;

/// What:
///     `parse_digits` reads an exact run of ASCII digits as a signed whole number.
/// Why:
///     Each date and time field has a fixed width and must be all digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseDigits(text: string): number | undefined { return /^\d+$/.test(text) ? Number(text) : undefined; }
/// ```
fn parse_digits(text: &str) -> Option<i64> {
    if text.is_empty() {
        return None;
    }
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return None;
        }
    }
    // `Some(parsed)` wraps the parsed whole number when it fits.
    return Some(text.parse::<i64>().unwrap_or(-1));
}

/// What:
///     `days_from_civil` turns a calendar date into whole days since 1970-01-01.
///     Its sibling is a month/day table,
///     which would need leap-year branches at every use.
/// Why:
///     Unix seconds come from whole days plus the day's seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function daysFromCivil(year: number, month: number, day: number): number
/// ```
fn days_from_civil(
    year_value: i64,
    month: i64,
    day: i64,
) -> i64 {
    // Shift January and February into the previous year so leap day is always the last day.
    let adjusted_year: i64 = if month <= 2 {
        year_value - 1
    } else {
        year_value
    };
    let era: i64 = adjusted_year.div_euclid(400);
    let year_of_era: i64 = adjusted_year - era * 400;
    let shifted_month: i64 = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year: i64 = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era: i64 = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    return era * 146_097 + day_of_era - 719_468;
}

/// What:
///     `parse_iso8601_to_unix_seconds` reads `YYYY-MM-DDTHH:MM:SS` with optional fractions and zone.
/// Why:
///     Windows event times look like `2026-12-22T18:15:00.1234567Z`,
///     and the screens need whole Unix seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseIso8601ToUnixSeconds(text: string): number | undefined
/// ```
pub fn parse_iso8601_to_unix_seconds(text: &str) -> Option<i64> {
    let trimmed: &str = text.trim();
    if trimmed.len() < 19 {
        return None;
    }
    let date: &str = &trimmed[0..10];
    let time: &str = &trimmed[11..19];
    if &trimmed[10..11] != "T" && &trimmed[10..11] != " " {
        return None;
    }
    let year: i64 = parse_digits(&date[0..4])?;
    let month: i64 = parse_digits(&date[5..7])?;
    let day: i64 = parse_digits(&date[8..10])?;
    let hour: i64 = parse_digits(&time[0..2])?;
    let minute: i64 = parse_digits(&time[3..5])?;
    let second: i64 = parse_digits(&time[6..8])?;
    if date.as_bytes()[4] != b'-' || date.as_bytes()[7] != b'-' {
        return None;
    }
    if time.as_bytes()[2] != b':' || time.as_bytes()[5] != b':' {
        return None;
    }
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) || !(0..=60).contains(&second) {
        return None;
    }
    let days: i64 = days_from_civil(year, month, day);
    let mut seconds: i64 =
        days * SECONDS_PER_DAY + hour * SECONDS_PER_HOUR + minute * SECONDS_PER_MINUTE + second;
    let remainder: &str = &trimmed[19..];
    // A zone offset after the seconds adjusts the result by that many seconds.
    let offset_index: Option<usize> = remainder.find(|character: char| {
        return character == '+' || character == '-';
    });
    if let Some(index) = offset_index {
        let zone: &str = &remainder[index..];
        if zone.len() < 6 {
            return None;
        }
        let sign: i64 = if zone.starts_with('-') { -1 } else { 1 };
        let offset_hours: i64 = parse_digits(&zone[1..3])?;
        let offset_minutes: i64 = parse_digits(&zone[4..6])?;
        seconds -= sign * (offset_hours * SECONDS_PER_HOUR + offset_minutes * SECONDS_PER_MINUTE);
    }
    // `Some(seconds)` wraps the computed Unix seconds.
    return Some(seconds);
}
