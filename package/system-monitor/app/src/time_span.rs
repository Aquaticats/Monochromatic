//! What:
//!     Writes a number of seconds as a person says it,
//!     and reads it back.
//! Why:
//!     `3600` is what the settings file holds,
//!     and `1h` is what a person types.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const spanText = (seconds: number): string => '5m';
//! export const secondsIn = (text: string): number | undefined => ...;
//! ```

/// How many seconds a graph shows at first.
pub const FIRST_SPAN: u32 = 300;

/// The seconds of a minute.
const MINUTE: u32 = 60;

/// The seconds of an hour.
const HOUR: u32 = 3_600;

/// What:
///     A span in the largest units that fit:
///     `45 s`,
///     `5 min`,
///     `1 h 30 min`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spanText = (seconds: number): string => ...;
/// ```
pub fn span_text(seconds: u32) -> String {
    let mut parts: Vec<String> = Vec::new();
    for (count, unit) in [
        (seconds / HOUR, "h"),
        (seconds % HOUR / MINUTE, "min"),
        (seconds % MINUTE, "s"),
    ] {
        if count > 0 {
            parts.push(format!("{count} {unit}"));
        }
    }
    if parts.is_empty() {
        return "0 s".to_string();
    }
    return parts.join(" ");
}

/// What:
///     How long ago something was.
///     In a frozen view it is how long before the frozen moment,
///     because "now" goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ageText = ({ seconds, isFrozen }: Args): string => ...;
/// ```
pub fn age_text(
    seconds: u32,
    is_frozen: bool,
) -> String {
    return match (seconds, is_frozen) {
        (0, false) => "Now".to_string(),
        (0, true) => "When frozen".to_string(),
        (_, false) => format!("{} ago", span_text(seconds)),
        (_, true) => format!("{} before", span_text(seconds)),
    };
}

/// The shortest span:
/// with fewer seconds a line is two or three corners.
const SHORTEST: u32 = 10;

/// What:
///     The longest span,
///     a day.
/// Why:
///     Each reading takes four bytes,
///     so a day of 250 lines takes 86 MB.
const LONGEST: u32 = 24 * HOUR;

/// What a person reads when a span has no meaning.
const HOW_TO_WRITE: &str = "Write seconds like 300, or 5m or 1h.";

/// What:
///     The seconds in the letters of one unit,
///     or `None` for letters that are no unit.
///     No letters at all mean seconds.
fn seconds_of(unit: &str) -> Option<u32> {
    return match unit {
        "" | "s" | "sec" | "second" | "seconds" => Some(1),
        "m" | "min" | "minute" | "minutes" => Some(MINUTE),
        "h" | "hour" | "hours" => Some(HOUR),
        _ => None,
    };
}

/// What:
///     Refuses a span that is too short or too long,
///     with the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkSpan = (seconds: number): number => ...; // throws a sentence for the person
/// ```
pub fn check_span(seconds: u32) -> Result<u32, String> {
    if (SHORTEST..=LONGEST).contains(&seconds) {
        return Ok(seconds);
    }
    return Err(format!(
        "A time span is between {} and {}.",
        span_text(SHORTEST),
        span_text(LONGEST)
    ));
}

/// Whether a letter is one of 0 to 9.
fn is_a_digit(letter: char) -> bool {
    return letter.is_ascii_digit();
}

/// What:
///     Reads a span as a person writes it:
///     `300`,
///     `5m`,
///     `1h` or `1 h 30 min`.
///     The error is a sentence for the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parseSpan = (text: string): number => ...; // throws a sentence for the person
/// ```
pub fn parse_span(text: &str) -> Result<u32, String> {
    let written: String = text.trim().to_lowercase();
    if written.is_empty() {
        return Err(HOW_TO_WRITE.to_string());
    }
    let mut rest: &str = &written;
    let mut sum: u32 = 0;
    while !rest.is_empty() {
        // `trim_start_matches` cuts off every letter that a function says yes to, up to the first other one.
        let after: &str = rest.trim_start_matches(is_a_digit);
        let digits: &str = &rest[..rest.len() - after.len()];
        let unit_start: &str = after.trim_start();
        let following: &str = unit_start.trim_start_matches(char::is_alphabetic);
        let unit: &str = &unit_start[..unit_start.len() - following.len()];
        let (Ok(count), Some(seconds)) = (digits.parse::<u32>(), seconds_of(unit)) else {
            return Err(HOW_TO_WRITE.to_string());
        };
        // `checked_mul` and `checked_add` give `None` for a number that is too large for `u32`.
        let part: u32 = count.checked_mul(seconds).ok_or(HOW_TO_WRITE)?;
        sum = sum.checked_add(part).ok_or(HOW_TO_WRITE)?;
        rest = following.trim_start();
    }
    return check_span(sum);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "time_span_tests.rs"]
mod tests;
