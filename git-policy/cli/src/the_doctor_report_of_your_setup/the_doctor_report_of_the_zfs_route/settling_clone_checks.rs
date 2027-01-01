//! What:
//!  The line for each clone that is still settling although a pass of the commit service had time to finish it:
//!  how long,
//!  why it is still there,
//!  the room that would come free and what a person can do.
//! Why:
//!  Two clones stood in settling for days on 2026-12-23 and held 18 GB,
//!  and nobody was told
//!  (issue 7259).
//!  The check takes its facts as a value,
//!  so the wording and the decision are tested without a pool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = checkSettlingClones(facts); // one finding per overdue clone, else one pass
//! ```

/// One line of the report,
/// and the three answers it can give.
use super::check_outcome::{
    Check,
    CheckReport,
    finding,
    pass,
    unknown,
};
/// Import the longest wait for one bulk step.
/// What:
///     A `Duration`,
///     a length of time.
/// Why:
///     One part of how long a pass of the service may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OBJECT_STEP_CEILING } from './longest-waits';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OBJECT_STEP_CEILING;
/// Import how long the service's claim on a queued item lasts unrenewed.
/// What:
///     A `Duration`.
/// Why:
///     A pass whose service ended is taken over only after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLAIM_LEASE } from './claim-time';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE;
/// Import how long a pass waits for a clone to be mounted.
/// What:
///     A `Duration`.
/// Why:
///     The proof mounts the gone clone before it compares it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MOUNT_WAIT } from './add-mount';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::MOUNT_WAIT;
/// Import the standard library's length of time.
/// What:
///     `Duration` is seconds and nanoseconds together,
///     not a bare number.
/// Why:
///     A clone's age is compared with the waits without units getting mixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has plain milliseconds.
/// ```
use std::time::Duration;

/// Seconds in one minute,
/// for writing an age as a person reads it.
const SECONDS_PER_MINUTE: u64 = 60;

/// Minutes in one hour.
const MINUTES_PER_HOUR: u64 = 60;

/// Hours in one day.
const HOURS_PER_DAY: u64 = 24;

/// What:
///  One clone whose binding record says it is settling.
///  `Result<u64, String>` is either a count of bytes or the words for why there is none;
///  `u64` is a whole number that is never negative,
///  wide enough for a drive's bytes where `u32` ends at four gigabytes.
///  `Option<String>` is a string or nothing.
/// Why:
///  Each field is one thing the line says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettlingClone = { slot; clone; reason; settledFor; why; whatToDo?; originSnapshot; originRoom; cloneRoom };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettlingCloneFacts {
    /// The slot the record is filed under.
    pub slot: String,
    /// The clone dataset the record names.
    pub clone: String,
    /// The settle reason word the record keeps.
    pub reason: String,
    /// How long ago the record was last written.
    pub settled_for: Duration,
    /// Why the clone is still there.
    pub why: String,
    /// What a person can do,
    /// or nothing where there is nothing to say.
    pub what_to_do: Option<String>,
    /// The snapshot the clone was made from.
    pub origin_snapshot: String,
    /// ZFS's `used` of that snapshot.
    pub origin_room: Result<u64, String>,
    /// ZFS's `used` of the clone,
    /// its own snapshots included.
    pub clone_room: Result<u64, String>,
}

/// What:
///  Every settling clone of one repository,
///  and each record that could not be read.
///  `Vec<T>` is a growable list this value owns.
/// Why:
///  A record nobody could read must not read as "nothing is settling".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettlingClones = { clones: SettlingClone[]; unread: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SettlingClonesFacts {
    /// The settling clones,
    /// in slot order.
    pub clones: Vec<SettlingCloneFacts>,
    /// Why a record,
    /// or the folder of records,
    /// could not be read.
    pub unread: Vec<String>,
}

/// What:
///  The longest one pass of the commit service takes to reach and settle a clone,
///  as the sum of three of the service's own waits.
/// Why:
///  The service has no interval:
///  a pass runs as the upkeep after a landed commit.
///  A service that ended mid-pass leaves the item claimed for `CLAIM_LEASE`,
///  the pass's bulk Git step may take `OBJECT_STEP_CEILING`,
///  and it then waits `MOUNT_WAIT` for the clone's mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPassTakes = () => CLAIM_LEASE + OBJECT_STEP_CEILING + MOUNT_WAIT;
/// ```
pub(crate) fn the_longest_a_pass_takes() -> Duration {
    // `saturating_add` adds two lengths of time and stops at the largest instead of overflowing.
    return CLAIM_LEASE
        .saturating_add(OBJECT_STEP_CEILING)
        .saturating_add(MOUNT_WAIT);
}

/// What:
///  A length of time as days,
///  hours,
///  minutes and,
///  where there are any,
///  seconds.
/// Why:
///  "3 d 2 h 5 min" is read at a glance where a count of seconds is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ageInWords(seconds: number): string
/// ```
fn age_in_words(age: Duration) -> String {
    // `.as_secs()` answers the whole seconds; `/` drops the remainder and `%` keeps it.
    let minutes: u64 = age.as_secs() / SECONDS_PER_MINUTE;
    let hours: u64 = minutes / MINUTES_PER_HOUR;
    let seconds: u64 = age.as_secs() % SECONDS_PER_MINUTE;
    // `format!` builds the text with each number in its place.
    // The limit holds half a minute, so dropped seconds would print another limit than the one compared.
    let odd_seconds: String = if seconds == 0 {
        String::new()
    } else {
        format!(" {seconds} s")
    };
    if hours == 0 {
        // Under an hour, the days and hours would only be zeros.
        return format!("{minutes} min{odd_seconds}");
    }
    return format!(
        "{} d {} h {} min{odd_seconds}",
        hours / HOURS_PER_DAY,
        hours % HOURS_PER_DAY,
        minutes % MINUTES_PER_HOUR
    );
}

/// Bytes in one mebibyte.
const BYTES_PER_MIB: u64 = 1024 * 1024;

/// Mebibytes in one gibibyte.
const MIB_PER_GIB: u64 = 1024;

/// Parts of one unit that the one decimal counts.
const TENTHS: u64 = 10;

/// What:
///  A count of bytes in GiB,
///  or in MiB below one GiB,
///  rounded to one decimal.
/// Why:
///  "9.2 GiB" is read at a glance where "9876543210 bytes" is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sizeInWords = (bytes: number) => `${(bytes / unit).toFixed(1)} ${name}`;
/// ```
pub(crate) fn size_in_words(bytes: u64) -> String {
    // The pair is the unit's size and its name.
    let (unit, name): (u64, &str) = if bytes >= BYTES_PER_MIB * MIB_PER_GIB {
        (BYTES_PER_MIB * MIB_PER_GIB, "GiB")
    } else {
        (BYTES_PER_MIB, "MiB")
    };
    // Whole tenths of the unit, half a tenth rounding up; `saturating_*` stops at the largest number.
    let tenths: u64 = bytes.saturating_mul(TENTHS).saturating_add(unit / 2) / unit;
    return format!("{}.{} {name}", tenths / TENTHS, tenths % TENTHS);
}

/// What:
///  A size with its exact count in brackets.
/// Why:
///  A small count rounds to nothing,
///  and the exact one can be compared with what `zfs list -p` prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sizeWithBytes = (bytes: number) => `${sizeInWords(bytes)} (${bytes} bytes)`;
/// ```
fn size_with_bytes(bytes: u64) -> String {
    return format!("{} ({bytes} bytes)", size_in_words(bytes));
}

/// What:
///  The sentence about the room that would come free.
///  `match (a, b)` looks at both answers at once.
/// Why:
///  The line says each count ZFS gave,
///  their sum where both are known,
///  and why a count is missing where the pool could not be asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function roomInWords(clone: SettlingClone): string
/// ```
fn room_in_words(facts: &SettlingCloneFacts) -> String {
    let origin: &str = facts.origin_snapshot.as_str();
    return match (&facts.origin_room, &facts.clone_room) {
        // `Ok` holds a count that was read.
        (Ok(origin_bytes), Ok(clone_bytes)) => format!(
            "by ZFS's `used`, the origin snapshot `{origin}` holds {} and the clone with its own snapshots {}, so settling it frees about {}",
            size_with_bytes(*origin_bytes),
            size_with_bytes(*clone_bytes),
            size_in_words(origin_bytes.saturating_add(*clone_bytes))
        ),
        // `Err` holds the words for why there is no count.
        (Ok(origin_bytes), Err(why)) => format!(
            "by ZFS's `used`, the origin snapshot `{origin}` holds {}; the clone's own room could not be asked of the pool ({why})",
            size_with_bytes(*origin_bytes)
        ),
        (Err(why), Ok(clone_bytes)) => format!(
            "the room of the origin snapshot `{origin}` could not be asked of the pool ({why}); by ZFS's `used`, the clone with its own snapshots holds {}",
            size_with_bytes(*clone_bytes)
        ),
        (Err(why), Err(_clone_why)) => format!(
            "the room of the origin snapshot `{origin}` and of the clone could not be asked of the pool ({why})"
        ),
    };
}

/// What:
///  One finding per clone that has been settling longer than a pass takes,
///  one unknown per record that could not be read,
///  and one pass where there is neither.
///  `&SettlingClonesFacts` lends the facts without handing them over.
/// Why:
///  A clone that just began is the service's ordinary work and is not a finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkSettlingClones(facts: SettlingClones): CheckReport[]
/// ```
pub(crate) fn check_settling_clones(facts: &SettlingClonesFacts) -> Vec<CheckReport> {
    let pass_takes: Duration = the_longest_a_pass_takes();
    // `mut` lets the list grow.
    let mut reports: Vec<CheckReport> = Vec::new();
    for why in &facts.unread {
        reports.push(CheckReport::new(
            Check::SettlingClones,
            unknown(format!(
                "whether a clone has been settling longer than a pass takes is unproved: {why}"
            )),
        ));
    }
    for clone in &facts.clones {
        // Young enough for a pass still to be at it.
        // Whole seconds on both sides, because whole seconds are what the line prints.
        if clone.settled_for.as_secs() <= pass_takes.as_secs() {
            continue;
        }
        // What:     `match` on an `Option`: `Some` holds words, `None` holds nothing.
        // Why:      A line without advice ends at the room.
        let what_to_do: String = match &clone.what_to_do {
            Some(words) => format!(" What to do: {words}."),
            None => String::new(),
        };
        reports.push(CheckReport::new(
            Check::SettlingClones,
            finding(
                "overdue",
                format!(
                    "the clone `{}` of the slot `{}` has been settling for {}, longer than a pass of the commit service takes ({}); the record's settle reason is `{}`. Why it is still there: {}. Room: {}.{what_to_do}",
                    clone.clone,
                    clone.slot,
                    age_in_words(clone.settled_for),
                    age_in_words(pass_takes),
                    clone.reason,
                    clone.why.trim_end_matches('.'),
                    room_in_words(clone)
                ),
            ),
        ));
    }
    if reports.is_empty() {
        reports.push(CheckReport::new(
            Check::SettlingClones,
            pass(format!(
                "no clone of this repository has been settling longer than a pass of the commit service takes ({})",
                age_in_words(pass_takes)
            )),
        ));
    }
    return reports;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_clone_checks_tests.rs"]
mod tests;
