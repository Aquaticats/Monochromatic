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
        };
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
        let mut lines: Vec<String> = Vec::new();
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
