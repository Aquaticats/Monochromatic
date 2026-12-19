//! What:
//! The answer one read of this account's processes gives,
//! the one question a version directory asks of it,
//! and the one line a run says about the processes it could not read.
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
//! A run that keeps a copy for a process it could not read says one line about it,
//! naming how many processes it could not read and which of the two reasons each is,
//! because a keep nobody is told about reads as a pass that found nothing to keep.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // one-version-directories-answer.ts
//! export type WhatTheRunningProcessesHold = {
//!   pathsAProcessHolds: string[];
//!   startsOfTheProcessesThisRunCannotDescribe: (number | undefined)[];
//!   theProcessesThisRunCannotRead: TheProcessesThisRunCannotRead;
//!   theBootMoment: number | undefined;
//! };
//! // theAnswer.keeps(join(root, 'cargo', 'fd-find', '10.2.0')) // boolean
//! ```

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
/// Why:
/// The one line this file says names the store,
/// and a folder whose name holds a newline or a control character would otherwise be printed as two lines or as
/// text a person cannot read back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shownInASentence } from '../../a-path-in-a-printed-line.ts';
/// ```
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Imports the Linux `statx(2)` call that reads a directory's birth,
/// with the flags it is given.
/// Why:
/// The birth time is the one fact about a version directory that no other read of it gives,
/// and `rustix` is the safe wrapper this crate already depends on.
/// `rustix`'s `fs` feature is the one that holds `statx` on Linux,
/// and the same call is the one `package/cargo-shadow/cli/src/control_group_machine_identity.rs` makes;
/// macOS takes its birth time from `std::fs::Metadata::created` below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statxSync } from 'rustix/fs'; // stands for the Rust call; TS has no such module
/// ```
#[cfg(target_os = "linux")]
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
/// The processes of this account this run could not read,
/// one number for each of the two reasons it could not.
/// Why:
/// The starts the comparison reads are held in a list that also carries one entry for a store this run cannot place,
/// one for an account number it cannot read and one for a process table it cannot list,
/// because each of those keeps every version as well;
/// none of the three is a process,
/// so the count a run's line names is taken here and nowhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheProcessesThisRunCannotRead = {
///   whoseStartThisRunCouldTell: number;
///   whoseStartThisRunCouldNotTell: number;
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub(in crate::toolchain) struct TheProcessesThisRunCannotRead {
    /// The processes whose own record this account may not read and whose start this run could tell,
    /// which is what a program that hid its own records leaves on a machine that still answers its `stat`.
    pub(in crate::toolchain) whose_start_this_run_could_tell: usize,
    /// The processes whose own record this account may not read and whose start this run could not tell,
    /// which is what a process table that hides a record leaves beside it.
    pub(in crate::toolchain) whose_start_this_run_could_not_tell: usize,
}

/// The methods of `TheProcessesThisRunCannotRead`.
impl TheProcessesThisRunCannotRead {
    /// What:
    /// No process of this account at all.
    /// Why:
    /// The walk begins with nothing counted,
    /// and the answers it gives before it reads any process count nothing either.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static none(): TheProcessesThisRunCannotRead { return { whoseStartThisRunCouldTell: 0, whoseStartThisRunCouldNotTell: 0 }; }
    /// ```
    pub(in crate::toolchain) const fn none() -> Self {
        return Self {
            whose_start_this_run_could_tell: 0,
            whose_start_this_run_could_not_tell: 0,
        };
    }

    /// What:
    /// How many processes this is,
    /// both reasons together.
    /// Why:
    /// The line a run says names one number for the processes and then the same number split by reason,
    /// so the whole and its parts cannot disagree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// count(): number { return this.whoseStartThisRunCouldTell + this.whoseStartThisRunCouldNotTell; }
    /// ```
    pub(in crate::toolchain) const fn count(&self) -> usize {
        return self.whose_start_this_run_could_tell + self.whose_start_this_run_could_not_tell;
    }

    /// What:
    /// Whether this run read every process of this account it looked at.
    /// Why:
    /// A run that did owes no line about a process,
    /// and a line about none of them would name nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isEmpty(): boolean { return this.count() === 0; }
    /// ```
    pub(in crate::toolchain) const fn is_empty(&self) -> bool {
        return self.count() == 0;
    }

    /// What:
    /// The processes among the entries a pass could not read,
    /// given how many of those entries stand for no process at all.
    /// Why:
    /// The list holds one entry per thing the run could not read:
    /// the start of a process whose own record this account may not read,
    /// and one entry of nothing for a store this run cannot place,
    /// an account number it cannot read and a process table it cannot list.
    /// An entry that holds a start is one of those processes,
    /// and an entry of nothing is either one of them whose start this run could not tell
    /// or one of those three,
    /// so the three are counted once before the walk of the table and taken out of the entries of nothing.
    /// A caller that cannot say how many of them stand in the list keeps every version they hold either way;
    /// only the line about processes turns on this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static countedIn(entries: (number | undefined)[], entriesThatStandForNoProcess: number): TheProcessesThisRunCannotRead {
    ///   const couldTell = entries.filter((entry) => entry !== undefined).length;
    ///   return { whoseStartThisRunCouldTell: couldTell, whoseStartThisRunCouldNotTell: entries.length - couldTell - entriesThatStandForNoProcess };
    /// }
    /// ```
    pub(in crate::toolchain) fn counted_in(
        entries: &[Option<i64>],
        entries_that_stand_for_no_process: usize,
    ) -> Self {
        let whose_start_this_run_could_tell: usize = entries
            .iter()
            .filter(|entry| return entry.is_some())
            .count();
        return Self {
            whose_start_this_run_could_tell,
            whose_start_this_run_could_not_tell: entries.len()
                - whose_start_this_run_could_tell
                - entries_that_stand_for_no_process,
        };
    }
}

/// What:
/// What the one read of this account's processes found,
/// in the shapes one version directory's question is answered from
/// and the counts a run's line is made of.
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
///   theProcessesThisRunCannotRead: TheProcessesThisRunCannotRead;
///   theBootMoment: number | undefined;
/// };
/// ```
#[derive(Clone, Debug)]
pub(in crate::toolchain) struct WhatTheRunningProcessesHold {
    /// The paths of this account's processes that lie under the toolchain root,
    /// each of them something a process runs from,
    /// stands in or has open or mapped.
    pub(in crate::toolchain::prune_cargo) paths_a_process_holds: Vec<PathBuf>,
    /// One entry for everything this run could not read,
    /// which keeps every version it would judge:
    /// the start of a process it could not describe,
    /// in whole seconds since the boot,
    /// or nothing for one whose start could not be read either,
    /// and one entry of nothing for a store this run cannot place,
    /// for an account number it cannot read and for a process table it cannot list.
    pub(in crate::toolchain::prune_cargo) starts_of_the_processes_this_run_cannot_describe:
        Vec<Option<i64>>,
    /// The processes of this account this run could not read,
    /// counted by reason,
    /// which is what a run's line about them names and what no entry of the list above can tell.
    pub(in crate::toolchain::prune_cargo) the_processes_this_run_cannot_read:
        TheProcessesThisRunCannotRead,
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
        #[cfg(target_os = "linux")]
        {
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
        #[cfg(not(target_os = "linux"))]
        {
            // What: macOS reports a directory's creation time through `metadata().created()`.
            // Why: there is no `statx(2)` there, and a missing creation time keeps the version rather than guessing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stat = fs.statSync(directory); return stat.birthtimeMs / 1000;
            // ```
            let metadata = match std::fs::metadata(version_directory) {
                Ok(metadata) => metadata,
                Err(_) => return None,
            };
            let created = match metadata.created() {
                Ok(created) => created,
                Err(_) => return None,
            };
            let duration = match created.duration_since(std::time::UNIX_EPOCH) {
                Ok(duration) => duration,
                Err(_) => return None,
            };
            return Some(i64::try_from(duration.as_secs()).unwrap_or(i64::MAX));
        }
    }

    /// What:
    /// The answer one read of the table gives,
    /// built where the whole list of what it could not read is known.
    /// Why:
    /// The processes this run could not read are counted from that list
    /// and the number of its entries that stand for no process,
    /// so one place holding both is the one place that can build the answer;
    /// no birth is forced here,
    /// because a control that forces one builds its answer with `a_scan_a_control_named`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static of(paths, starts, entriesThatStandForNoProcess, bootMoment): WhatTheRunningProcessesHold
    /// ```
    pub(in crate::toolchain) fn of(
        paths_a_process_holds: Vec<PathBuf>,
        starts_of_the_processes_this_run_cannot_describe: Vec<Option<i64>>,
        entries_that_stand_for_no_process: usize,
        the_boot_moment: Option<i64>,
    ) -> Self {
        return Self {
            the_processes_this_run_cannot_read: TheProcessesThisRunCannotRead::counted_in(
                &starts_of_the_processes_this_run_cannot_describe,
                entries_that_stand_for_no_process,
            ),
            paths_a_process_holds,
            starts_of_the_processes_this_run_cannot_describe,
            the_boot_moment,
            #[cfg(test)]
            the_birth_a_control_forced: None,
        };
    }

    /// What:
    /// The answer of a pass whose process table could not be listed at all.
    /// Why:
    /// Such a pass holds no path and describes no process,
    /// and one entry of nothing keeps every version any process might hold,
    /// so a table this run cannot list is no evidence that a copy is free to delete.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static ofATableThisRunCannotList(starts, bootMoment): WhatTheRunningProcessesHold
    /// ```
    pub(in crate::toolchain) fn of_a_table_this_run_cannot_list(
        starts_of_the_processes_this_run_cannot_describe: Vec<Option<i64>>,
        the_boot_moment: Option<i64>,
    ) -> Self {
        return Self {
            paths_a_process_holds: Vec::new(),
            the_processes_this_run_cannot_read: TheProcessesThisRunCannotRead::none(),
            starts_of_the_processes_this_run_cannot_describe,
            the_boot_moment,
            #[cfg(test)]
            the_birth_a_control_forced: None,
        };
    }
}

/// What:
/// The one line a run says when it could not read a process of this account,
/// and nothing at all when it read every process it looked at.
/// Why:
/// A run that keeps a copy for a process it could not read says so,
/// because a keep nobody is told about reads as a pass that found nothing to keep;
/// the sentence a run that found nothing to delete prints lists four reasons and none of them is this one,
/// so a person reading it is told something false about why nothing was deleted.
/// The line names the store,
/// how many processes this run could not read,
/// which of the two reasons each of them is,
/// and what a person can do,
/// and it goes to standard error through the notice writer,
/// so the report on standard output keeps its lines.
/// It is said whether or not the store holds a copy this run would judge,
/// because the processes are read before this run knows what it would delete,
/// and it says what stays unjudged rather than claiming that a copy stayed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayTheLineAboutTheProcessesThisRunCannotRead(store: string, processes: TheProcessesThisRunCannotRead): void
/// ```
pub(super) fn say_the_line_about_the_processes_this_run_cannot_read(
    toolchain_root: &Path,
    processes: &TheProcessesThisRunCannotRead,
) {
    // What: nothing at all for a run that read every process of this account it looked at.
    // Why: a line about no process would name a state this run is not in,
    //  and a run that read them all owes no word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (processes.isEmpty()) return;
    // ```
    if processes.is_empty() {
        return;
    }
    // What: the two reasons, each as its own clause, and only the ones this run met.
    // Why: a line about a reason no process of this run was in names a state the reader's machine is not in,
    //  and a reason whose count is zero would say nothing about this run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reasons: string[] = [];
    // ```
    let mut reasons: Vec<String> = Vec::new();
    if processes.whose_start_this_run_could_tell > 0 {
        reasons.push(format!(
            "for {} of them this run could tell when it started, and every copy born before or in the whole second \
             such a process started in stays",
            processes.whose_start_this_run_could_tell
        ));
    }
    if processes.whose_start_this_run_could_not_tell > 0 {
        reasons.push(format!(
            "for {} of them this run could not tell when it started, so every copy such a process might hold stays",
            processes.whose_start_this_run_could_not_tell
        ));
    }
    // What: one line naming the store, the count, each reason, and the three ways a person can answer them.
    // Why: the count is the processes alone and not the entries of the list that carries a store, an account number
    //  and a process table,
    //  and the three remedies are the ones a reader can act on:
    //  wait for the next pass,
    //  let the process end or stop hiding its records,
    //  or change how the process table is mounted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // say(`chromapm: this run could not read ${processes.count()} of this account's processes, ...`);
    // ```
    crate::notices::say(&format!(
        "chromapm: this run could not read {} of this account's processes, so it cannot tell which copies under {} \
         they are using: {}. A copy left unjudged is judged again by the next pass, which deletes it once no process \
         holds it and no other rule keeps it. A process that hides what it runs holds the copies it may be using until \
         it ends, or until it stops hiding what it runs; a start record this run cannot read comes from how the \
         process table is mounted, which this machine's owner decides.",
        processes.count(),
        shown_in_a_sentence(toolchain_root),
        reasons.join("; ")
    ));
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
/// function aScanAControlNamed(paths: string[], starts: (number | undefined)[], withAStartThisRunCouldTell: number, withNoStartThisRunCouldNotTell: number, bootMoment: number | undefined, birth: number | undefined): WhatTheRunningProcessesHold
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn a_scan_a_control_named(
    paths_a_process_holds: Vec<PathBuf>,
    starts_of_the_processes_this_run_cannot_describe: Vec<Option<i64>>,
    with_a_start_this_run_could_tell: usize,
    with_no_start_this_run_could_not_tell: usize,
    the_boot_moment: Option<i64>,
    the_birth_a_control_forced: Option<Option<i64>>,
) -> WhatTheRunningProcessesHold {
    // What: the answer a control named, in the shape the read gives it.
    // Why: the pass asks this value the same questions it asks a read of the real table,
    //  and a line about the processes a control names comes from the counts it states beside them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pathsAProcessHolds: paths, startsOfTheProcessesThisRunCannotDescribe: starts, theProcessesThisRunCannotRead: { whoseStartThisRunCouldTell: a, whoseStartThisRunCouldNotTell: b }, theBootMoment: bootMoment, theBirthAControlForced: birth };
    // ```
    return WhatTheRunningProcessesHold {
        paths_a_process_holds,
        starts_of_the_processes_this_run_cannot_describe,
        the_processes_this_run_cannot_read: TheProcessesThisRunCannotRead {
            whose_start_this_run_could_tell: with_a_start_this_run_could_tell,
            whose_start_this_run_could_not_tell: with_no_start_this_run_could_not_tell,
        },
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
        0,
        0,
        None,
        None,
    );
}
