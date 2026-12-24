//! What:
//! Reads and writes the timestamps the registry gives:
//! RFC 3339 text such as `2026-10-29T12:34:56.123456+00:00` to milliseconds since 1970 and back.
//! Why:
//! The release-age and trust rules compare publish times with "now" and with each other.
//! Jiff handles the calendar.
//! The wire format requires seconds and either Z or a full numeric offset.
//! Fractions are floored to milliseconds,
//! including before the epoch.
//! An input leap second rolls into the next minute just as it did in the previous reader.
//! Invalid dates and missing offsets remain unreadable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-text.ts
//! export const parseMillis = (text: string) => Date.parse(text);
//! export const formatIso = (ms: number) => new Date(ms).toISOString();
//! ```

/// What:
/// `pub use monochromatic_old_leftover_removal::time_stamps::{format_iso_millis, parse_rfc3339_millis};` names the reader and the writer of a timestamp,
/// which live in the package both cleaning programs use.
/// Why:
/// The registry code of this crate and the Podman program read the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { formatIsoMillis, parseRfc3339Millis } from 'old-leftover-removal';
/// ```
pub use monochromatic_old_leftover_removal::time_stamps::{
    format_iso_millis,
    parse_rfc3339_millis,
};

/// What:
/// `use monochromatic_old_leftover_removal::time_stamps::instant_of_millis;` imports the instant a count of milliseconds names.
/// Why:
/// The cutoff writer prints it in the shape cargo takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { instantOfMillis } from 'old-leftover-removal';
/// ```
use monochromatic_old_leftover_removal::time_stamps::instant_of_millis;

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
