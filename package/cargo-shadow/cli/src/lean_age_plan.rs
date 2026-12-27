//! What:
//! The age rule:
//! a build unit goes,
//! fingerprint and outputs together,
//! once nothing read it for the bar,
//! which is the day the owner named plus the window in which the file system records at most one read.
//! Why:
//! The owner asked for it in so many words
//! ("remove a build unit whole (fingerprint and outputs together) once it was not built for a day",
//! `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`),
//! and then chose what the day reads:
//! "Turn on relatime for the dataset.",
//! so a read of a file is what the file system records,
//! and the unit's own access time is the time it was last used
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "Which time the cleanup's day reads").
//! The chosen floor is "the newer of the two":
//! the later of that access time and the file's status-change time,
//! so a copied tree's units count as fresh for a bar after the copy.
//! It removes nothing at all until the bar has passed since the file system was first seen recording reads,
//! because an access time written before that moment says nothing about what was read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type AgeStanding = 'ready' | { waiting: number } | 'never-recorded'
//! export function planByAge(units: ProfileUnits, now: number, recordedSince: number): Removals
//! ```

/// The three times of a file,
/// the day,
/// and the bar derived from it.
use crate::lean_policy::{
    DAY_SECONDS,
    UNIT_AGE_BAR_SECONDS,
};
/// The unit a rule judges,
/// and the two times that prove nothing read it.
use crate::lean_unit_reader::{
    LastUse,
    ProfileUnits,
    Unit,
};
/// The decision types.
use crate::lean_unit_removal::{
    Planner,
    Removals,
};

/// What:
/// `pub enum AgeStanding` says whether an access time can decide anything yet,
/// and when it cannot,
/// why not.
/// Why:
/// Two states keep every unit and each says a different thing to a person:
/// a mount that records no read at all,
/// and a file system whose reads this tool has watched for less than the bar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AgeStanding = { read: 'ready' } | { read: 'waiting'; secondsLeft: number } | { read: 'never-recorded' }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgeStanding {
    /// The bar has passed since access times were first seen recorded here.
    Ready,
    /// Reads are recorded here,
    /// but this tool has seen that for less than the bar.
    Waiting {
        /// How much of the bar is left before an old access time proves anything.
        seconds_left: i64,
    },
    /// The mount of the build folder records no access time at all.
    NeverRecorded,
}

/// What:
/// `pub struct AgeRule` is the age rule of one pass:
/// when this tool first saw the build folder's file system record access times,
/// or nothing when the mount records none.
/// Why:
/// The bar is a window on the whole folder rather than on one unit,
/// so the rule is made once per pass and asked of every profile directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AgeRule = { recordedSince: number | undefined }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct AgeRule {
    /// When this tool first saw the file system of the build folder record an access time,
    /// in seconds from the epoch.
    pub recorded_since: Option<i64>,
}

/// What:
/// `pub fn days(seconds: i64) -> String` writes a span of time in days to one decimal place.
/// Why:
/// A person reads an age in days,
/// and the bar is a day plus a day,
/// so a fraction is what tells one case from another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const days = (seconds: number): string => `${(seconds / 86400).toFixed(1)} days`;
/// ```
pub fn days(seconds: i64) -> String {
    let length: f64 = seconds as f64 / DAY_SECONDS as f64;
    return format!("{length:.1} days");
}

/// What:
/// `fn judging_names(use_file: &LastUse) -> (i64, String, i64, String)` is the later of the two times,
/// a word for which of the two it is,
/// the earlier time,
/// and a word for that one.
/// Why:
/// A removal line says which of the two times decided,
/// so a person can tell a unit read long ago from one whose metadata changed long ago,
/// and the two are kept apart by name rather than by value alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judgingNames = (u: LastUse) => u.accessed >= u.changed ? [u.accessed, 'access time', u.changed, 'status-change time'] : [u.changed, 'status-change time', u.accessed, 'access time'];
/// ```
fn judging_names(use_file: &LastUse) -> (i64, &'static str, i64, &'static str) {
    // What: `if use_file.accessed >= use_file.changed` picks the later of the two times a file carries.
    // Why: the rule weighs the later one, because either a read or a metadata change means the unit was touched here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (u.accessed >= u.changed) return [u.accessed, 'access time', u.changed, 'status-change time'];
    // return [u.changed, 'status-change time', u.accessed, 'access time'];
    // ```
    if use_file.accessed >= use_file.changed {
        return (
            use_file.accessed,
            "access time",
            use_file.changed,
            "status-change time",
        );
    }
    return (
        use_file.changed,
        "status-change time",
        use_file.accessed,
        "access time",
    );
}

/// What:
/// `pub fn removal_note(unit: &Unit, use_file: &LastUse, now: i64) -> String` is what a pass says about one unit it removes by age:
/// the file that proves nothing read it,
/// which of its two times decided,
/// how old that time read,
/// and what would have kept the unit.
/// Why:
/// "User-facing diagnostics:
/// name the affected input and calls plainly" (`AGENTS.md`):
/// a person reading the journal needs the unit,
/// the file,
/// the deciding time,
/// the age,
/// and the way that would have saved it,
/// not a rule number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removalNote = (unit: Unit, u: LastUse, now: number): string => ...
/// ```
pub fn removal_note(
    unit: &Unit,
    use_file: &LastUse,
    now: i64,
) -> String {
    let (later, later_name, earlier, earlier_name) = judging_names(use_file);
    return format!(
        "nothing read {} for {}: its {later_name} reads {} old and its {earlier_name} {} old, so the {later_name} decided against the bar of {}; a read inside the bar, or a metadata change inside it, would have kept unit {}",
        use_file.path.display(),
        days(now.saturating_sub(later)),
        days(now.saturating_sub(later)),
        days(now.saturating_sub(earlier)),
        days(UNIT_AGE_BAR_SECONDS),
        unit.label
    );
}

/// The age rule as a planner over one profile directory.
impl Planner for AgeRule {
    /// Decides which units nothing read for longer than the bar.
    fn plan(
        &self,
        found: &ProfileUnits,
        now: i64,
    ) -> Removals {
        let mut removals: Removals = Removals::default();
        let Some(since) = self.recorded_since else {
            // What: a mount that records no read keeps every unit and counts them as withheld.
            // Why: an access time older than the bar proves nothing there,
            // and removing on it would remove units a build used a minute ago.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // removals.without_a_use_file = found.units.filter((u) => u.lastUse === undefined).length;
            // removals.withheld = found.units.length - removals.without_a_use_file;
            // return removals;
            // ```
            let mut unreadable: usize = 0;
            for unit in &found.units {
                if unit.last_use.is_none() {
                    unreadable += 1;
                }
            }
            removals.without_a_use_file = unreadable;
            removals.withheld = found.units.len().saturating_sub(unreadable);
            return removals;
        };
        if now.saturating_sub(since) < UNIT_AGE_BAR_SECONDS {
            // What: the bar has not passed since reads were first seen recorded, so nothing is judged yet.
            // Why: every access time on the folder is from before that moment and says nothing about what was read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // removals.withheld = found.units.length;
            // return removals;
            // ```
            removals.withheld = found.units.len();
            removals.next_due = Some(since.saturating_add(UNIT_AGE_BAR_SECONDS));
            return removals;
        }
        let mut next_due: Option<i64> = None;
        for unit in &found.units {
            let Some(use_file) = &unit.last_use else {
                removals.without_a_use_file += 1;
                removals.kept_notes.push(format!(
                    "kept unit {}: the unit holds no file a build reads when it reuses the unit, so nothing records that a build used it and its age cannot be judged",
                    unit.label
                ));
                continue;
            };
            let (later, _name, _earlier, _earlier_name) = judging_names(use_file);
            if now.saturating_sub(later) > UNIT_AGE_BAR_SECONDS {
                removals.units.push(unit.clone());
                removals.unit_notes.push(removal_note(unit, use_file, now));
            } else {
                let due: i64 = later
                    .saturating_add(UNIT_AGE_BAR_SECONDS)
                    .saturating_add(1);
                next_due = Some(match next_due {
                    Some(found) => found.min(due),
                    None => due,
                });
            }
        }
        removals.next_due = next_due;
        removals.reason = format!(
            "nothing read it for longer than the bar of {} ({} the owner named plus {} that the file system may hide a read behind)",
            days(UNIT_AGE_BAR_SECONDS),
            days(DAY_SECONDS),
            days(UNIT_AGE_BAR_SECONDS - DAY_SECONDS)
        );
        return removals;
    }
}

/// The tests of the age rule.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so the module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_age_plan_tests.rs"]
mod lean_age_plan_tests;
