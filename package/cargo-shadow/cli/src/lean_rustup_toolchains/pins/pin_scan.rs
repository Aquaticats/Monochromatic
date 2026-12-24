//! What:
//! Keep the mount evidence from the same reads that protect dated toolchains.
//! Why:
//! One removed clone and one empty test folder stopped 369 pin checks in the same pass.
//! The first failed file only explained one of those folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PinScan = { result: Pins; blocked: Map<string, Map<string, number>> }
//! ```

/// What:
/// Keep the public pin set and the pass's diagnostic counts separate.
/// Why:
/// The retirement decision must still see every unreadable file.
/// Only the extra report groups them by folder and cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pins } from '../pins.ts'
/// import { Absence, WhyNotConfirmed } from '../../lean_mounts.ts'
/// ```
use super::Pins;
/// What:
/// `use crate::lean_identity::Deadline;` imports the run's deadline.
/// Why:
/// Every walk of the pin scan stops when the deadline passed and marks its evidence incomplete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from '../lean_identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// Read the typed mount observation that kept the pin.
use crate::lean_mounts::{
    Absence,
    WhyNotConfirmed,
};
/// Sort the report by folder and start with the empty pin set.
use std::collections::{
    BTreeMap,
    HashSet,
};
/// Own the path even after the reader leaves the folder.
use std::path::PathBuf;

/// What:
/// The maximum number of extra rows in a toolchain or tree report.
/// Why:
/// A pass can encounter hundreds of ledgers and the service saves this output in its journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROW_LIMIT = 8
/// ```
const ROW_LIMIT: usize = 8;

// What: The number of deadline checks a control's pin scan lets pass before the deadline reads as past.
// Why: A scan cut midway through a fixture cannot be timed from outside the test, so a control states the step it cuts at.
#[cfg(test)]
thread_local! {
    /// How many deadline checks the next bounded pin scan answers as unpassed,
    /// when a control armed one.
    static PIN_SCAN_DEADLINE_CHECKS: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// What:
/// `arm_pin_scan_deadline_after_checks(checks: usize)` makes the next bounded pin scan read its deadline as passed after this many checks.
/// Why:
/// A pin scan long enough to pass a real deadline needs thousands of files,
/// and a check-count switch reaches the cut with a tiny fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armPinScanDeadlineAfterChecks(checks: number): void { pinScanDeadlineChecks = checks; }
/// ```
#[cfg(test)]
pub(crate) fn arm_pin_scan_deadline_after_checks(checks: usize) {
    PIN_SCAN_DEADLINE_CHECKS.with(|slot| {
        slot.set(Some(checks));
    });
}

/// What:
/// `disarm_pin_scan_deadline()` puts the pin scan's clock back to the run's deadline.
/// Why:
/// An armed clock reads as passed for the rest of the thread,
/// so a control that runs a second scan must disarm it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function disarmPinScanDeadline(): void { pinScanDeadlineChecks = undefined; }
/// ```
#[cfg(test)]
pub(crate) fn disarm_pin_scan_deadline() {
    PIN_SCAN_DEADLINE_CHECKS.with(|slot| {
        slot.set(None);
    });
}

/// What:
/// `pin_scan_deadline_passed_by_control() -> bool` says whether an armed control's check count has run out.
/// Why:
/// The test switch counts deadline checks rather than file reads so the cut does not depend on which files exist first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const passedByControl = (): boolean => { if (state === undefined) return false; if (state === 0) return true; state -= 1; return false; };
/// ```
#[cfg(test)]
fn pin_scan_deadline_passed_by_control() -> bool {
    return PIN_SCAN_DEADLINE_CHECKS.with(|slot| {
        let Some(remaining) = slot.get() else {
            return false;
        };
        if remaining == 0 {
            return true;
        }
        slot.set(Some(remaining - 1));
        return false;
    });
}

/// What:
/// Collect the raw paths before rendering a pin error.
/// Why:
/// A folder can contain spaces and colons.
/// A second lookup could give a different answer after a mount change.
/// Ordered keys keep the same rows visible regardless of ledger discovery order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PinScan = { result: Pins; blocked: Map<string, Map<string, number>> }
/// ```
pub(in crate::lean_rustup_toolchains) struct PinScan {
    /// The unchanged evidence for both retirement decisions.
    pub(super) result: Pins,
    /// The number of pin checks held for each pair of folder and cause.
    blocked: BTreeMap<(PathBuf, &'static str), usize>,
    /// The deadline the run gave this scan,
    /// or none for a caller with no bound.
    deadline: Option<Deadline>,
    /// Whether the deadline marker was already added to the pin set.
    pub(super) deadline_reported: bool,
    /// The state directory the records of what each workspace pinned are in,
    /// or nothing.
    /// `Option<PathBuf>` is an owned path or `None`.
    pub(super) state: Option<PathBuf>,
    /// Whether this pass may write and drop records,
    /// which a dry run may not.
    pub(super) writes_records: bool,
    /// The lines about workspaces that cannot be read.
    pub(super) notes: Vec<String>,
    /// The workspaces whose pins could not be written down,
    /// each with the reason.
    pub(super) unwritten: Vec<String>,
}

/// Keep one set of observations for all pin sources checked in this pass.
impl PinScan {
    /// What:
    /// Each pass starts with no pin and no unreadable folder.
    /// Why:
    /// A later pass must forget the report of an earlier failure when a mount returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const scan = { result: Pins.fromNames(new Set()), blocked: new Map() }
    /// ```
    pub(in crate::lean_rustup_toolchains) fn new() -> Self {
        return Self {
            result: Pins::from_names(&HashSet::new()),
            blocked: BTreeMap::new(),
            deadline: None,
            deadline_reported: false,
            state: None,
            writes_records: false,
            notes: Vec::new(),
            unwritten: Vec::new(),
        };
    }

    /// What:
    /// `bounded(deadline: Deadline)` starts a scan whose every walk asks this deadline.
    /// Why:
    /// A pass stops reading pin files at its bound and keeps every nightly on the evidence it did not finish.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const bounded = (deadline: Deadline): PinScan => ({ ...new(), deadline });
    /// ```
    pub(in crate::lean_rustup_toolchains) fn bounded(deadline: Deadline) -> Self {
        return Self {
            result: Pins::from_names(&HashSet::new()),
            blocked: BTreeMap::new(),
            deadline: Some(deadline),
            deadline_reported: false,
            state: None,
            writes_records: false,
            notes: Vec::new(),
            unwritten: Vec::new(),
        };
    }

    /// What:
    /// `out_of_time()` says whether this scan must stop and records why the pin evidence is incomplete.
    /// Why:
    /// A partial pin read may miss a nightly any checkout or workspace pins,
    /// so it keeps every dated nightly and retires no tree for a retired one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const outOfTime = (): boolean => { if (!deadline?.passed()) return false; if (!reported) { result.filesNotRead.push(deadlineReason); reported = true; } return true; };
    /// ```
    pub(super) fn out_of_time(&mut self) -> bool {
        let Some(deadline) = self.deadline else {
            return false;
        };
        #[cfg(test)]
        let passed_by_control: bool = pin_scan_deadline_passed_by_control();
        #[cfg(not(test))]
        let passed_by_control: bool = false;
        if !passed_by_control && !deadline.passed() {
            return false;
        }
        if !self.deadline_reported {
            self.deadline_reported = true;
            self.result.files_not_read.insert(
                0,
                String::from(
                    "the run's deadline passed while reading pin files and ledgers, so the pins and blocked folders are incomplete; the next run reads them",
                ),
            );
        }
        return true;
    }

    /// What:
    ///     `apart` is an empty scan with the deadline,
    ///     state directory and leave to write of this one.
    ///     `&self` lends this scan to read,
    ///     and `Self` is the type `PinScan`.
    /// Why:
    ///     A workspace is read into it,
    ///     and then kept or put aside.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// apart(): PinScan
    /// ```
    pub(super) fn apart(&self) -> Self {
        return Self {
            result: Pins::from_names(&HashSet::new()),
            blocked: BTreeMap::new(),
            deadline: self.deadline,
            deadline_reported: false,
            // `clone()` copies the path, so both scans own one.
            state: self.state.clone(),
            writes_records: self.writes_records,
            notes: Vec::new(),
            unwritten: Vec::new(),
        };
    }

    /// What:
    ///     `absorb` adds what another scan found to this one.
    ///     `&mut self` lends this scan to change,
    ///     and `own: Self` hands the other one over for good.
    /// Why:
    ///     A workspace read apart joins the pass through here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// absorb(own: PinScan): void
    /// ```
    pub(super) fn absorb(
        &mut self,
        own: Self,
    ) {
        for (name, files) in &own.result.sources {
            for file in files {
                self.result.add_from(name, file);
            }
        }
        let mut failures: Vec<String> = own.result.files_not_read;
        // The line about the deadline stays the first of the pass, which is the one a kept nightly shows.
        if own.deadline_reported && !self.deadline_reported {
            self.deadline_reported = true;
            // `remove(0)` takes the first line out of the list and `insert(0, ...)` puts it in front.
            let first: String = failures.remove(0);
            self.result.files_not_read.insert(0, first);
        }
        // `append` moves every element of the other list to the end of this one.
        self.result.files_not_read.append(&mut failures);
        for (row, count) in own.blocked {
            // `entry(...).or_default()` finds the row or starts it at zero, and `*` writes through to it.
            *self.blocked.entry(row).or_default() += count;
        }
        self.notes.extend(own.notes);
        self.unwritten.extend(own.unwritten);
    }

    /// Says that nothing failed to be read and no deadline cut the walk.
    pub(super) fn is_whole(&self) -> bool {
        return !self.deadline_reported && self.result.files_not_read.is_empty();
    }

    /// What:
    /// Record one failed check and return its original explanation.
    /// Why:
    /// A malformed file and an inaccessible mount both stop retirement.
    /// Only a mount observation supplies a folder to group here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (absence.kind === 'maybe-not-mounted') addOne(absence.folder, cause(absence.why))
    /// return whyNotConfirmed(absence) ?? ''
    /// ```
    pub(super) fn explain(
        &mut self,
        absence: &Absence,
    ) -> String {
        if let Absence::MaybeNotMounted {
            folder,
            why,
        } = absence
        {
            *self
                .blocked
                .entry((folder.clone(), cause(*why)))
                .or_default() += 1;
        }
        return absence.why_not_confirmed().unwrap_or_default();
    }

    /// What:
    /// Keep the full pin evidence and return a bounded report in path order.
    /// Why:
    /// Each line names the shared blocker once and quotes control characters in the path.
    /// A person should be able to fix two independent causes after a single pass.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lines = sortedGroups.slice(0, ROW_LIMIT).map(describe)
    /// if (sortedGroups.length > ROW_LIMIT) lines.push(remainingGroups(sortedGroups.length - ROW_LIMIT))
    /// return [scan.result, lines]
    /// ```
    pub(super) fn finish(self) -> (Pins, Vec<String>) {
        // The lines about workspaces come first, each naming its own.
        let mut lines: Vec<String> = self.notes;
        // `first()` answers `Some(first)` for a list that is not empty, and `if let` runs the block then.
        if let Some(first) = self.unwritten.first() {
            lines.push(format!(
                "  {} workspace(s) could not have their pins written down, so what one of them pins later may be retired and downloaded again (first: {first})",
                self.unwritten.len()
            ));
        }
        for ((folder, why), count) in self.blocked.iter().take(ROW_LIMIT) {
            let checks: &str = if *count == 1 { "check" } else { "checks" };
            lines.push(format!(
                "  {count} pin {checks} blocked by {why} {folder:?}"
            ));
        }
        if self.blocked.len() > ROW_LIMIT {
            let more: usize = self.blocked.len() - ROW_LIMIT;
            let entries: &str = if more == 1 { "entry" } else { "entries" };
            lines.push(format!("  {more} more folder {entries} omitted"));
        }
        return (self.result, lines);
    }
}

/// What:
/// Name the fact that kept each folder under consideration.
/// Why:
/// A previously seen mount and an empty test directory need different checks.
/// Keep the detailed remedy on the existing first failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cause = (why: WhyNotConfirmed): string => shortNames[why]
/// ```
fn cause(why: WhyNotConfirmed) -> &'static str {
    return match why {
        WhyNotConfirmed::ARegisterNamesIt => "declared mount",
        WhyNotConfirmed::APassSawItMounted => "remembered mount",
        WhyNotConfirmed::AFileSystemLeftSinceThePassStarted => "mount lost during this pass at",
        WhyNotConfirmed::AnAutomountPointNothingIsMountedOver => {
            "automount without a mounted filesystem at"
        }
        WhyNotConfirmed::TheFolderHoldsNothing => "empty folder",
        WhyNotConfirmed::ALinkLeadsNowhere => "unresolved link at",
        WhyNotConfirmed::TheFolderIsNotThere => "unconfirmed folder",
        WhyNotConfirmed::TheMountTableCouldNotBeRead => "unreadable mount table for",
        WhyNotConfirmed::TheRecordCouldNotBeRead => "unreadable mount record for",
    };
}

/// Test every label and the display limit alongside a failure unrelated to a mount.
#[cfg(test)]
#[path = "pin_scan_tests.rs"]
mod pin_scan_tests;
