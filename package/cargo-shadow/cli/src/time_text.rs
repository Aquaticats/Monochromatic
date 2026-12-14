//! What:
//! Reads and writes the timestamps the registry gives:
//! RFC 3339 text such as `2026-10-29T12:34:56.123456+00:00` to
//! milliseconds since 1970 and back.
//! Why:
//! The release-age and trust rules compare publish times with "now" and with each other.
//! The calendar is the published `jiff` crate the rust catalog names,
//! never hand-written civil-date arithmetic:
//! a catalog crate that removes owned code is the one to use.
//! The shapes accepted are the ones crates.io writes and the ones this crate read before:
//! `T`, `t` or a space between the date and the time,
//! an upper- or lower-case `z`,
//! or a `+HH:MM` / `-HH:MM` offset,
//! with a fraction of up to nine digits whose milliseconds are kept and the rest dropped.
//! The drop is a floor: a moment before 1970 keeps the earlier millisecond,
//! and so does a moment with more precision than a millisecond.
//! A date or time the calendar does not have,
//! text without an offset,
//! a seconds field of 60 (a leap second),
//! and a fraction of more than nine digits are `None`,
//! which callers treat as a missing time.
//! The last two are narrower than the hand-written reader,
//! which took a leap second as the next minute's start and dropped every fraction digit past the millisecond:
//! the published calendar has neither,
//! and no shape a producer here writes carries either
//! (the crates.io API's `created_at` writes six fraction digits and the sparse index none).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-text.ts
//! export const parseMillis = (text: string) => Date.parse(text);
//! export const formatIso = (ms: number) => new Date(ms).toISOString();
//! ```

/// What:
/// `pub const MS_PER_MINUTE: i64` is the number of milliseconds in one minute.
/// `i64` like every moment in this module (the siblings `u32` and `i32` cannot hold a count of milliseconds since 1970,
/// and `u64` cannot compare with a moment before it).
/// Why:
/// Callers turn a release age counted in minutes into milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MS_PER_MINUTE = 60_000;
/// ```
pub const MS_PER_MINUTE: i64 = 60_000;

/// What:
/// `const NANOS_PER_MILLISECOND: i32` is the number of nanoseconds in one millisecond, in the signed width a `jiff`
/// timestamp states its fraction in (the siblings `u32` and `i64` would need a cast at the division below).
/// Why:
/// The parser drops the part of a fraction below a millisecond, and this is the divisor that does it.
const NANOS_PER_MILLISECOND: i32 = 1_000_000;

/// What:
/// `const ISO_MILLIS_FORMAT: &str` is the `jiff` pattern for the stamp a message prints:
/// year, month, day, `T`, hour, minute, second, exactly three fractional digits and `Z`,
/// which is JavaScript's `toISOString` shape (`&str` because the pattern is never changed; `String` would own a copy
/// of the same fixed text).
/// Why:
/// The message naming when a young release matures must read the same whatever moment it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ISO_MILLIS_FORMAT = 'yyyy-MM-ddTHH:mm:ss.SSSZ';
/// ```
const ISO_MILLIS_FORMAT: &str = "%Y-%m-%dT%H:%M:%S.%3fZ";

/// What:
/// `const CUTOFF_FORMAT: &str` is the `jiff` pattern cargo's `--publish-time` takes:
/// the same stamp without the fraction.
/// Why:
/// `cargo -Zunstable-options generate-lockfile --publish-time` takes exactly that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CUTOFF_FORMAT = 'yyyy-MM-ddTHH:mm:ssZ';
/// ```
const CUTOFF_FORMAT: &str = "%Y-%m-%dT%H:%M:%SZ";

/// What:
/// `fn instant_of_millis(milliseconds: i64) -> jiff::Timestamp` is the instant a count of milliseconds from 1970
/// names, and a count outside the calendar the crate can name is clamped to its nearer end.
/// Why:
/// Both writers take a moment as a number and need the crate's instant to print it.
/// A count can be past the calendar (a cutoff derived from a nonsense release age), and a clamped end is still a date
/// the reader sees, where refusing would leave the message without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const instantOfMillis = (ms: number) => new Date(ms); // TS cannot leave the calendar's range at all
/// ```
fn instant_of_millis(milliseconds: i64) -> jiff::Timestamp {
    // What: `jiff::Timestamp::from_millisecond(...)` builds the instant for that count, and `.unwrap_or(...)` takes
    //       the instant when the count is inside the calendar or the fallback beside it when it is not
    //       (`Ok(value)` / `Err(reason)` are the two variants of `Result`, and `.unwrap_or` drops the reason).
    // Why: Keeping formatting total for every `i64` means no caller has to check a moment before printing it.
    // Gotcha: the clamp moves an unprintable moment to year -9999 or 9999, which is not the moment the caller asked
    //         for; no real release age leaves the calendar, so the move only shows a nonsense input as a date.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const instant = ms < 0 ? new Date(Math.max(ms, -8640000000000000)) : new Date(Math.min(ms, 8640000000000000));
    // ```
    let instant: jiff::Timestamp =
        jiff::Timestamp::from_millisecond(milliseconds).unwrap_or(if milliseconds < 0 {
            jiff::Timestamp::MIN
        } else {
            jiff::Timestamp::MAX
        });
    return instant;
}

/// What:
/// `pub fn parse_rfc3339_millis(text: &str) -> Option<i64>` reads a timestamp as milliseconds since 1970,
/// and `None` says the text is not one (`&str` borrows the text; the returned count is a plain number).
/// Why:
/// Both crates.io shapes (`2026-10-29T12:00:00Z` from the sparse index and `2026-10-29T12:00:00.123456+00:00` from
/// the API) are covered,
/// anything else is `None`,
/// and a caller treats that as a missing time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseRfc3339Millis(text: string): number | undefined {
///   const ms = Date.parse(text);
///   return Number.isNaN(ms) ? undefined : ms;
/// }
/// ```
pub fn parse_rfc3339_millis(text: &str) -> Option<i64> {
    // What: `text.parse::<jiff::Timestamp>()` reads the text as an instant, and `.ok()` turns its `Result` into an
    //       `Option`, so text the crate refuses becomes `None`; the `?` returns that absence to the caller.
    // Why: The published parser already knows every accepted shape and every date the calendar lacks, so this module
    //      checks none of them by hand.
    // Gotcha: the crate refuses a seconds field of 60, where the hand-written reader took it as the next minute's
    //         start, and it stops reading a fraction after nine digits, where the hand-written reader took any length
    //         and dropped every digit past the millisecond; the calendar has no leap second, and no shape a producer
    //         here writes carries either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const instant = new Date(text);
    // if (Number.isNaN(instant.getTime())) return undefined;
    // ```
    let instant: jiff::Timestamp = text.parse().ok()?;
    // What: `instant.as_second()` is the whole second of the instant, and `instant.subsec_nanosecond()` the rest with
    //       the same sign; dividing that rest by a millisecond with `div_euclid` rounds toward negative infinity.
    // Why: The crate's own `as_millisecond` truncates a sub-millisecond rest toward zero, which would move a moment
    //      before 1970 forward by one millisecond; a floor keeps the earlier millisecond on both sides of the epoch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Math.trunc(instant.getTime() / 1000);
    // const nanos = instant.getTime() % 1000 * 1_000_000;
    // return seconds * 1000 + Math.floor(nanos / 1_000_000);
    // ```
    let seconds: i64 = instant.as_second();
    let nanoseconds: i32 = instant.subsec_nanosecond();
    return Some(seconds * 1_000 + i64::from(nanoseconds.div_euclid(NANOS_PER_MILLISECOND)));
}

/// What:
/// `pub fn format_iso_millis(millis: i64) -> String` writes a moment as `YYYY-MM-DDTHH:MM:SS.mmmZ`,
/// in UTC,
/// like JavaScript's `toISOString` (`String` because the caller keeps and prints the text).
/// Why:
/// Messages name the moment a young release matures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const formatIsoMillis = (ms: number) => new Date(ms).toISOString();
/// ```
pub fn format_iso_millis(millis: i64) -> String {
    // What: `.strftime(ISO_MILLIS_FORMAT)` lays the instant out by the pattern and `.to_string()` turns that view into
    //       the owned text the caller keeps.
    // Why: One pattern constant keeps every printed message in the same shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return instantOfMillis(ms).toISOString();
    // ```
    return instant_of_millis(millis)
        .strftime(ISO_MILLIS_FORMAT)
        .to_string();
}

/// What:
/// `pub fn publish_time_cutoff(now_millis: i64, minutes: u64) -> String` is cargo's `--publish-time` value:
/// now minus the release age,
/// written `YYYY-MM-DDTHH:MM:SSZ`.
/// Why:
/// `cargo -Zunstable-options generate-lockfile --publish-time` takes exactly that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const publishTimeCutoff = ({ now, minutes }) => `${new Date(now - minutes * 60_000).toISOString().slice(0, 19)}Z`;
/// ```
pub fn publish_time_cutoff(
    now_millis: i64,
    minutes: u64,
) -> String {
    // What: `now_millis - (minutes as i64) * MS_PER_MINUTE` is the moment one release age before now, with the age's
    //       `u64` cast to a signed count because the result can stand before 1970.
    // Why: The cutoff is the moment a release must be older than, so it is the age taken off the current time once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cutoff = now - minutes * MS_PER_MINUTE;
    // ```
    let cutoff: i64 = now_millis - (minutes as i64) * MS_PER_MINUTE;
    // What: the cutoff instant laid out by the pattern cargo takes, as the owned text the caller passes on.
    // Why: The command needs seconds, with no fraction and no offset of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return instantOfMillis(cutoff).toISOString().slice(0, 19) + 'Z';
    // ```
    return instant_of_millis(cutoff)
        .strftime(CUTOFF_FORMAT)
        .to_string();
}

/// What:
/// `#[cfg(test)] mod time_text_tests;` declares the tests in `src/time_text_tests.rs`;
/// the attribute compiles it only for test builds (a TS test file that production code never imports).
/// Why:
/// Its header says:
/// "The unit tests of the timestamp reading and writing."
/// so the behavior of `time_text` is pinned where a change shows up as a red test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // time_text_tests.test.ts, run by the test runner only
/// ```
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "time_text_tests.rs"]
mod time_text_tests;
