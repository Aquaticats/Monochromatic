//! What:
//! The answer one read of this account's processes gives,
//! and the one question a version directory asks of it:
//! whether this pass keeps that directory.
//! Why:
//! A version a running process holds stays,
//! and a process that hides what it runs keeps a version unless that process started before the version existed
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! lines 8219 to 8225).
//! The first half is a question about the paths the walk gathered,
//! and the second is the comparison the owner allowed in place of a figure:
//! the process's start,
//! counted from the boot,
//! and the version directory's birth,
//! read by `statx(2)`,
//! are placed on one clock by the boot moment `/proc/stat` records.
//! Everything this run cannot read keeps the version,
//! because a record that was not read is not evidence of an earlier time.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // one-version-directories-answer.ts
//! export type WhatTheRunningProcessesHold = {
//!   pathsAProcessHolds: string[];
//!   startsOfTheProcessesThisRunCannotDescribe: (number | undefined)[];
//!   theBootMoment: number | undefined;
//! };
//! // theAnswer.keeps(join(root, 'cargo', 'fd-find', '10.2.0')) // boolean
//! ```

/// Imports the `statx(2)` call that reads a directory's birth,
/// with the flags it is given.
/// Why:
/// The birth time is the one fact about a version directory that no other read of it gives,
/// and `rustix` is the safe wrapper this crate already depends on.
/// `rustix`'s `fs` feature is the one that holds `statx`,
/// and the same call is the one `package/cargo-shadow/cli/src/control_group_machine_identity.rs` makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statxSync } from 'rustix/fs'; // stands for the Rust call; TS has no such module
/// ```
use rustix::fs::{
    AtFlags,
    StatxFlags,
    statx,
};
/// Imports what this file uses from `std::path`:
/// the borrowed version directory a question names,
/// and the owned paths the answer carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The whole second the boot moment of `/proc/stat` is counted in.
/// Why:
/// That file reports a whole second,
/// so a process's start turned into a wall-clock time is up to one second earlier than the moment it happened,
/// and the version's own second has to begin after that whole second for the order to be certain.
/// The figure is the resolution of one of the two records and not a tolerance this rule chose.
/// The control that places a stand-in process certainly after a copy's birth waits twice this whole second,
/// as `published_archive_tests.rs` states,
/// and this file hands the figure out as well as using it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN = 1;
/// ```
pub(in crate::toolchain) const THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN: i64 = 1;

/// What:
/// What the one read of this account's processes found,
/// in the two shapes one version directory's question is answered from.
/// Why:
/// The pass reads the table once and asks about each candidate afterwards,
/// so the answers travel together,
/// and the two halves of the owner's rule are both in what is held here:
/// the paths a process this run could describe is using,
/// and the starts of the processes it could not describe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheRunningProcessesHold = {
///   pathsAProcessHolds: string[];
///   startsOfTheProcessesThisRunCannotDescribe: (number | undefined)[];
///   theBootMoment: number | undefined;
/// };
/// ```
#[derive(Clone, Debug)]
pub(in crate::toolchain) struct WhatTheRunningProcessesHold {
    /// The paths of this account's processes that lie under the toolchain root,
    /// each of them something a process runs from,
    /// stands in or has open or mapped.
    pub(in crate::toolchain::prune_cargo) paths_a_process_holds: Vec<PathBuf>,
    /// The start of every process this run could not describe,
    /// in whole seconds since the boot,
    /// or nothing for one whose start could not be read either.
    pub(in crate::toolchain::prune_cargo) starts_of_the_processes_this_run_cannot_describe:
        Vec<Option<i64>>,
    /// The moment the machine booted,
    /// in whole seconds of the wall clock,
    /// or nothing when the machine's table could not be read.
    pub(in crate::toolchain::prune_cargo) the_boot_moment: Option<i64>,
    /// What every birth read answers,
    /// when a control has named it instead of the file system.
    #[cfg(test)]
    pub(in crate::toolchain::prune_cargo) the_birth_a_control_forced: Option<Option<i64>>,
}

/// The methods of `WhatTheRunningProcessesHold`.
impl WhatTheRunningProcessesHold {
    /// What:
    /// Whether this pass keeps the version directory at `version_directory`,
    /// because a running process holds it or may.
    /// Why:
    /// A version a running process holds stays,
    /// and the two times decide the versions a process that hides what it runs may hold:
    /// the version goes only when that process certainly started before the version existed,
    /// which is the gap the owner accepted.
    /// Everything this run cannot read keeps the version
    /// (a process's start,
    /// the version's birth,
    /// the boot moment or the ticks of a second),
    /// because a record that was not read is not evidence of an earlier time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// keeps(versionDirectory: string): boolean {
    ///   if (this.pathsAProcessHolds.some((held) => isInside(held, versionDirectory))) return true;
    ///   if (this.startsOfTheProcessesThisRunCannotDescribe.length === 0) return false;
    ///   const birth = theBirthOf(versionDirectory);
    ///   if (birth === undefined) return true;
    ///   for (const start of this.startsOfTheProcessesThisRunCannotDescribe) {
    ///     if (start === undefined || this.theBootMoment === undefined) return true;
    ///     const started = this.theBootMoment + start;
    ///     if (started + THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN <= birth) continue;
    ///     return true;
    ///   }
    ///   return false;
    /// }
    /// ```
    pub(in crate::toolchain) fn keeps(
        &self,
        version_directory: &Path,
    ) -> bool {
        for held in &self.paths_a_process_holds {
            // What: whether one path a process is using lies inside the version directory.
            // Why: a file, a folder or a mapping inside it is exactly what a removal unlinks under the program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (held.startsWith(versionDirectory + '/') || held === versionDirectory) return true;
            // ```
            if held.starts_with(version_directory) {
                return true;
            }
        }
        // What: no process of this pass hid what it runs, so the two times decide nothing here.
        // Why: the walk below would answer about no process at all.
        if self
            .starts_of_the_processes_this_run_cannot_describe
            .is_empty()
        {
            return false;
        }
        // What: the moment the version directory was born, or nothing when the file system does not report one.
        // Why: it is one of the two times, and a birth this run cannot read keeps the version:
        //  a version nobody can place in time is not one an older process is proved not to hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const birth = theBirthOf(versionDirectory);
        // ```
        let birth: Option<i64> = self.the_birth_of(version_directory);
        let Some(born) = birth else {
            return true;
        };
        for start in &self.starts_of_the_processes_this_run_cannot_describe {
            // What: a hidden process whose own start this run could not read.
            // Why: it might hold any version, and nothing places it before this one.
            let Some(seconds) = start else {
                return true;
            };
            // What: the moment this machine booted, which is what turns one reading into the other.
            // Why: without it a start counted from the boot cannot be compared with a wall-clock time, and the
            //  version stays.
            let Some(boot_moment) = self.the_boot_moment else {
                return true;
            };
            // What: the moment the hidden process started, as a wall-clock second.
            // Why: it is the one of the two times the machine records that the version's birth is compared with.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const started = this.theBootMoment + start;
            // ```
            let started: i64 = boot_moment + seconds;
            // What: whether the process certainly started before the version existed.
            // Why: a start that is in the version's own second, or after it, may have opened the version later,
            //  so the version stays; only a start whose whole second ends before the version's second begins is
            //  before the version, which is the gap the owner accepted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (started + THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN <= born) continue;
            // ```
            if started + THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN <= born {
                continue;
            }
            return true;
        }
        return false;
    }

    /// What:
    /// The moment the version directory at `version_directory` was born,
    /// in whole seconds of the wall clock,
    /// or nothing when the file system does not report it.
    /// Why:
    /// It is the second of the two times the owner's answer compares,
    /// and the birth is the one of them that belongs to the version rather than to a process.
    /// The `statx(2)` mask says whether the file system reports a birth at all:
    /// a file system that does not would otherwise answer with the zero of a field it never filled.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theBirthOf(directory: string): number | undefined {
    ///   const facts = statx({ path: directory, mask: 'BTIME' });
    ///   if (!facts.mask.has('BTIME')) return undefined;
    ///   return facts.birthTimeSeconds;
    /// }
    /// ```
    fn the_birth_of(
        &self,
        version_directory: &Path,
    ) -> Option<i64> {
        #[cfg(test)]
        {
            // What: the birth a control named, when one armed one.
            // Why: a version directory whose birth the file system does not report is a state no disposable fixture
            //  can make on this machine, so a control names the answer this read gives.
            if let Some(forced) = self.the_birth_a_control_forced {
                return forced;
            }
        }
        // What: the facts `statx(2)` reports for the directory, asked for its birth alone.
        // Why: the birth is one field of that record and no other call reports it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = statx(CWD, directory, [], BTIME); // throws
        // ```
        let found = match statx(
            rustix::fs::CWD,
            version_directory,
            AtFlags::empty(),
            StatxFlags::BTIME,
        ) {
            Ok(facts) => facts,
            Err(_) => return None,
        };
        // What: whether the file system filled the birth field, which its mask says.
        // Why: a file system without birth times answers the rest of the record and leaves this field at zero.
        if found.stx_mask & StatxFlags::BTIME.bits() == 0 {
            return None;
        }
        // What: the birth's whole seconds, which is the reading the comparison is made in.
        // Why: the ticks a process's start is counted in are coarser than a nanosecond, so the seconds of both are
        //  what can be compared without a figure.
        return Some(found.stx_btime.tv_sec);
    }
}

/// What:
/// One answer for a whole pass,
/// built by a control that names the processes instead of reading this machine's table.
/// Why:
/// No disposable fixture can hide a process's record or place its start on either side of a version's birth,
/// so a control hands the pass the answer such a state would give and holds the pass to its rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScanAControlNamed(paths: string[], starts: (number | undefined)[], bootMoment: number | undefined, birth: number | undefined): WhatTheRunningProcessesHold
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn a_scan_a_control_named(
    paths_a_process_holds: Vec<PathBuf>,
    starts_of_the_processes_this_run_cannot_describe: Vec<Option<i64>>,
    the_boot_moment: Option<i64>,
    the_birth_a_control_forced: Option<Option<i64>>,
) -> WhatTheRunningProcessesHold {
    // What: the answer a control named, in the shape the read gives it.
    // Why: the pass asks this value the same questions it asks a read of the real table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pathsAProcessHolds: paths, startsOfTheProcessesThisRunCannotDescribe: starts, theBootMoment: bootMoment, theBirthAControlForced: birth };
    // ```
    return WhatTheRunningProcessesHold {
        paths_a_process_holds,
        starts_of_the_processes_this_run_cannot_describe,
        the_boot_moment,
        the_birth_a_control_forced,
    };
}

/// What:
/// The answer of a scan in which this account holds nothing a pass could keep
/// and no process of it hides what it runs.
/// Why:
/// A case that drives a pass would otherwise judge it by whichever processes this account happens to be running,
/// and one process that hides its record keeps every copy born in or after its own start.
/// Naming this answer is what turns such a case's verdict on the case's own state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aScanThatHoldsNothing(): WhatTheRunningProcessesHold
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn a_scan_that_holds_nothing() -> WhatTheRunningProcessesHold {
    // What: no path at all, so no copy is held by anything a process is using.
    // Why: the first half of the rule then keeps nothing.
    let paths_a_process_holds: Vec<PathBuf> = Vec::new();
    // What: no start at all, so no copy is kept for want of a comparison.
    // Why: the second half of the rule then keeps nothing either, and no birth is read for a copy.
    let starts_of_the_processes_this_run_cannot_describe: Vec<Option<i64>> = Vec::new();
    // What: `None` for the boot moment and `None` for the forced birth, so neither is read and no birth is forced.
    // Why: with no start to compare, the boot moment decides nothing, and a case that judges a real copy must read
    //  that copy's own birth if it ever asks about one.
    return a_scan_a_control_named(
        paths_a_process_holds,
        starts_of_the_processes_this_run_cannot_describe,
        None,
        None,
    );
}
