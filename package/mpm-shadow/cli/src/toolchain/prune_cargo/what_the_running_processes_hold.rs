//! What:
//! The one read of this account's own processes that a cleanup pass makes,
//! and the one answer it gives about a version directory:
//! whether a process holds it, which keeps it.
//! Why:
//! A pass that deletes a version directory unlinks the files a running program is reading,
//! so a build in progress fails and a working tool is gone:
//! a real run met that state on 2026-11-13,
//! 38 processes of this account running programs the store no longer held
//! (issue 6381),
//! and the owner read the rule on 2026-11-29 as fact:
//! "a version a running process holds stays;
//! and a process that hides what it runs keeps a version unless that process started before the version existed,
//! a comparison of two times the machine records and no figure"
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! lines 8219 to 8225).
//! That reading is a rule of two halves,
//! and the second half is the one this file is mostly about.
//!
//! A process holds a version when anything it is using lies inside the version's directory:
//! the program it runs (`/proc/<pid>/exe`),
//! the folder it stands in (`/proc/<pid>/cwd`),
//! one of the files it holds open (`/proc/<pid>/fd`),
//! or one of the files it mapped (`/proc/<pid>/maps`).
//! Those four reads are made once for the whole pass,
//! before anything is deleted,
//! because a kernel answers no reverse question from a directory to the processes holding it,
//! and one read per deletion site would read the same table again for every candidate.
//! Only this account's processes are read:
//! another account's files are not this pass's to keep,
//! and its `/proc` entries are refused to this account by design.
//! A process that ended while the table was being read holds nothing any more, so it is skipped.
//!
//! A process that hides what it runs is the other half.
//! A program can stop every other reader of its `/proc` entries
//! (`PR_SET_DUMPABLE` 0 makes `/proc/<pid>/exe`, `cwd` and `fd` unreadable to the account that owns the process),
//! and such a process is exactly the one this rule must not lose.
//! Nothing describes what it holds,
//! so the two times the machine records decide it:
//! when that process started,
//! and when the version directory was born.
//! A version born after the process started may go,
//! which is the gap the owner accepted
//! (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 18 to 20:
//! "Age rule, gap accepted"),
//! and a version the process may have opened afterwards stays.
//! A version whose birth cannot be read stays as well,
//! and a process whose start cannot be read keeps every version it might hold,
//! because a record this run cannot read is not a process that started earlier.
//!
//! Both times are read from the kernel and turned into each other by the boot moment `/proc/stat` records
//! (`btime`):
//! the process's start is counted in clock ticks since the boot
//! (`/proc/<pid>/stat`, field 22),
//! and the version directory's birth is a time of the wall clock
//! (`statx(2)`'s `STATX_BTIME`).
//! The ticks one second holds are read from this process's own auxiliary vector
//! (`getauxval(3)`, `AT_CLKTCK`),
//! never typed as a number,
//! so the machine's own answer is what converts one into the other.
//! The comparison is made in whole seconds and keeps the version when the two fall in the same second:
//! a whole second is the coarsest of the three readings,
//! and a comparison of two truncated readings answers "earlier" only when the two times that were truncated
//! are in that order.
//! The boot moment carries the same truncation,
//! so the version's second has to begin at least one second after the process's,
//! which is the whole second the boot moment is counted in and not a chosen tolerance.
//!
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-the-running-processes-hold.ts
//! export type WhatTheRunningProcessesHold = {
//!   pathsAProcessHolds: string[];
//!   startsOfProcessesItCannotDescribe: (number | undefined)[];  // whole seconds since the boot
//!   bootMoment: number | undefined;                             // whole seconds of the wall clock
//! };
//! export function whatTheRunningProcessesHold(toolchainRoot: string): WhatTheRunningProcessesHold;
//! // whatTheRunningProcessesHold(root).keeps(join(root, 'cargo', 'fd-find', '10.2.0')) // boolean
//! ```

/// Imports the sorted collection the paths a process holds are gathered in,
/// so one read answers in one order whatever order the kernel lists a table in.
use std::collections::BTreeSet;
/// Imports `fs` from `std`, which reads the process table and the files of one process's record.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a process that ended apart from one that hides its record.
use std::io::ErrorKind;
/// Imports what this file uses from `std::path`:
/// the borrowed toolchain root and version directory a question names,
/// and the owned paths this read answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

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

/// Imports the read of one process's start that this crate already makes,
/// and its three answers.
/// Why:
/// One reader of `/proc/<pid>/stat` is one reader of the same record,
/// and this crate's reader already tells "no such process" from "the record could not be read",
/// which is the difference this rule turns on.
/// It is the reader a hidden sibling's owner is judged by
/// (`archive_staging/the_owner_of_a_hidden_sibling.rs:456`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startTimeOf, type StartTime } from '../archive-staging.ts';
/// ```
use super::super::archive_staging::{
    StartTime,
    start_time_of,
};

/// What:
/// The folder the kernel keeps one entry per process in.
/// Why:
/// It is the only place a process is found from,
/// and the pass reads it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROCESS_TABLE = '/proc';
/// ```
const THE_PROCESS_TABLE: &str = "/proc";

/// What:
/// The entry the kernel keeps for the process that is reading,
/// whose owner is this account's user number.
/// Why:
/// A process of another account is not this pass's to keep,
/// and the account number has to come from somewhere the account itself controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_PROCESS = '/proc/self';
/// ```
const THIS_PROCESS: &str = "/proc/self";

/// What:
/// The table of the machine's own facts,
/// which names the moment this machine booted.
/// Why:
/// A process's start is counted from the boot and a version's birth is a wall-clock time,
/// so one of them has to meet the other at the boot moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MACHINES_TABLE = '/proc/stat';
/// ```
const THE_MACHINES_TABLE: &str = "/proc/stat";

/// What:
/// The word that begins the line of that table which holds the boot moment (`proc(5)`, "`/proc/stat`").
/// Why:
/// The table holds a line per fact and only one of them is the boot moment,
/// so the line is found by this word and not by its position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_BOOT_MOMENT_LINE = 'btime';
/// ```
const THE_BOOT_MOMENT_LINE: &str = "btime";

/// What:
/// The vector the kernel hands this process at its start,
/// which holds the machine's constants as it reports them (`getauxval(3)`).
/// Why:
/// The clock ticks one second holds are one of those constants,
/// and a typed number for it would be a figure this rule must not carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_AUXILIARY_VECTOR = '/proc/self/auxv';
/// ```
const THE_AUXILIARY_VECTOR: &str = "/proc/self/auxv";

/// What:
/// The key of that vector whose value is the clock ticks one second holds,
/// `AT_CLKTCK`, which `getauxval(3)` lists beside `AT_PAGESZ`.
/// Why:
/// It is the kernel's own name for the constant the field 22 of `/proc/<pid>/stat` is counted in,
/// and it is an identifier of the interface rather than a value of this rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AT_CLOCK_TICKS_PER_SECOND = 17; // getauxval(3): AT_CLKTCK
/// ```
const AT_CLOCK_TICKS_PER_SECOND: usize = 17;

/// What:
/// The whole second the boot moment of `/proc/stat` is counted in.
/// Why:
/// That file reports a whole second,
/// so a process's start turned into a wall-clock time is up to one second earlier than the moment it happened,
/// and the version's own second has to begin after that whole second for the order to be certain.
/// The figure is the resolution of one of the two records and not a tolerance this rule chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN = 1;
/// ```
const THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN: i64 = 1;

/// What:
/// The text the kernel appends to a path whose file has already been unlinked.
/// Why:
/// A program reading a file the version no longer holds still stands in its directory,
/// and the directory is what a removal takes,
/// so the suffix is dropped before a path is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_DELETED_SUFFIX = ' (deleted)';
/// ```
const THE_DELETED_SUFFIX: &str = " (deleted)";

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
    paths_a_process_holds: Vec<PathBuf>,
    /// The start of every process this run could not describe,
    /// in whole seconds since the boot,
    /// or nothing for one whose start could not be read either.
    starts_of_the_processes_this_run_cannot_describe: Vec<Option<i64>>,
    /// The moment the machine booted,
    /// in whole seconds of the wall clock,
    /// or nothing when the machine's table could not be read.
    the_boot_moment: Option<i64>,
    /// What every birth read answers,
    /// when a control has named it instead of the file system.
    #[cfg(test)]
    the_birth_a_control_forced: Option<Option<i64>>,
}

/// What:
/// One process's record, as the four reads of it answer.
/// Why:
/// Three answers are possible and only one of them holds anything:
/// the process ended while this run read it,
/// it hides what it runs,
/// or the paths of its record that lie under the toolchain root are known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatAProcessShows = 'ended' | 'hides-what-it-runs' | { holds: string[] };
/// ```
enum WhatAProcessShows {
    /// The process is gone, so nothing it held is held any more.
    Ended,
    /// One of its four records was refused,
    /// so this run cannot say what it is using.
    HidesWhatItRuns,
    /// The paths of its record that lie under the toolchain root.
    Holds(Vec<PathBuf>),
}

/// What:
/// One read of one process's record, as that one read answers.
/// Why:
/// The four reads of a process answer in the same three ways,
/// and the process's answer is the first of them that is not "these are the paths".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatAReadShows = 'ended' | 'hidden' | { paths: string[] };
/// ```
enum WhatAReadShows {
    /// The record is not there, so the process ended.
    Ended,
    /// The record is there and this run may not read it.
    Hidden,
    /// The paths of this record that lie under the toolchain root.
    Paths(Vec<PathBuf>),
}

/// What:
/// The one read of this account's processes a pass makes,
/// gathered for the question a version directory asks.
/// Why:
/// A kernel answers no question from a directory to the processes holding it,
/// so the table is walked once,
/// before anything is deleted,
/// and every deletion site asks this answer instead of reading the table again.
/// What the walk leaves open is the window between it and the deletions:
/// a process that opens a version after this read is not seen by it,
/// which is the same window the version listing leaves for a version that arrives late.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheRunningProcessesHold(toolchainRoot: string): WhatTheRunningProcessesHold
/// ```
pub(in crate::toolchain) fn what_the_running_processes_hold(
    toolchain_root: &Path
) -> WhatTheRunningProcessesHold {
    // What: the account number this read keeps its processes to, taken from this process's own entry.
    // Why: another account's process is not one this pass waits for, and its entries are refused to this account
    //  anyway; an account number that cannot be read is no answer at all, and is handled below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const account = thisAccountsNumber();
    // ```
    let account: Option<u32> = this_accounts_number();
    // What: the paths a described process holds, gathered as a sorted collection so the answer does not depend on
    //  the order the kernel lists its table in.
    // Why: two runs of the same pass over the same machine answer the same question with the same list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = new Set<string>();
    // ```
    let mut held: BTreeSet<PathBuf> = BTreeSet::new();
    // What: the starts of the processes this run cannot describe, one entry per such process.
    // Why: each of them is a time compared with a version's birth, and an entry of nothing is a process whose start
    //  could not be read either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const starts: (number | undefined)[] = [];
    // ```
    let mut starts: Vec<Option<i64>> = Vec::new();
    // What: the machine's own boot moment and the clock ticks one second holds, read once for the whole pass.
    // Why: every comparison below needs both, and two reads of either could fall on either side of a change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bootMoment = theBootMoment();
    // const ticksInASecond = ticksInASecond();
    // ```
    let boot_moment: Option<i64> = the_boot_moment();
    let ticks_in_a_second: Option<u64> = ticks_in_a_second();
    // What: no process of this account can be told from another without that number, so nothing may be concluded.
    // Why: reading every process as another account's would delete the version a process of this account holds,
    //  which is the loss this read exists to prevent; one entry of nothing keeps every version.
    if account.is_none() {
        starts.push(None);
    }
    // What: the entries of the process table, or the refusal of the folder itself.
    // Why: a table this run cannot list says nothing about any process, so every version a process might hold stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readDirSync(THE_PROCESS_TABLE); // throws
    // ```
    let entries = match fs::read_dir(THE_PROCESS_TABLE) {
        Ok(found) => found,
        Err(_) => {
            starts.push(None);
            return WhatTheRunningProcessesHold {
                paths_a_process_holds: Vec::new(),
                starts_of_the_processes_this_run_cannot_describe: starts,
                the_boot_moment: boot_moment,
                #[cfg(test)]
                the_birth_a_control_forced: None,
            };
        }
    };
    for entry in entries.flatten() {
        // What: the process number the entry's name is, which every other entry of the table is not.
        // Why: the table holds files of its own beside the numbers, and `uptime` is no process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = Number(entry.fileName()); if (!Number.isInteger(pid)) continue;
        // ```
        let pid: u32 = match entry.file_name().to_str().and_then(|name| {
            return name.parse::<u32>().ok();
        }) {
            Some(number) => number,
            None => continue,
        };
        // What: whether this entry belongs to the account this run works as.
        // Why: another account's process is skipped: its record is refused to this account by design,
        //  and it is no process of this account's to wait for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!belongsTo(entry.path(), account)) continue;
        // ```
        if !belongs_to_this_account(&entry.path(), account) {
            continue;
        }
        // What: the four reads of this process's record, as one answer.
        // Why: a described process hands over the paths it holds, and an undescribed one is judged by its start
        //  alone, so the two halves of the owner's rule are answered from the one walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shows = whatTheProcessShows(entry.path(), toolchainRoot);
        // ```
        match what_the_process_shows(&entry.path(), toolchain_root) {
            // What: the process ended while this run read it.
            // Why: the kernel closed its files with it, so nothing of its is held any more.
            WhatAProcessShows::Ended => continue,
            WhatAProcessShows::Holds(paths) => held.extend(paths),
            // What: a process one of whose records was refused, judged by its own start.
            // Why: it is the process this rule's second half is for, and a start the machine does not report leaves
            //  an entry of nothing, which keeps every version it might hold.
            WhatAProcessShows::HidesWhatItRuns => match start_time_of(pid) {
                // What: the moment the kernel reports for the process's start, in clock ticks since the boot.
                // Why: it is one of the two times the comparison is made of, and it is read once here for the whole
                //  pass.
                StartTime::At {
                    moment,
                } => starts.push(the_seconds_since_the_boot(moment, ticks_in_a_second)),
                // What: the process ended between the read of its record and the read of its start.
                // Why: nothing it held is held any more, which is the answer the arm above gives.
                StartTime::Gone => continue,
                // What: the record that names the start could not be read.
                // Why: an unreadable record is no earlier start, so every version this process might hold stays.
                StartTime::Unreadable => starts.push(None),
            },
        }
    }
    // What: one answer for the whole pass, which every deletion site asks.
    // Why: it is the read the owner's rule is made of, gathered where the table was read and nowhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pathsAProcessHolds: [...held], startsOfTheProcessesThisRunCannotDescribe: starts, theBootMoment: bootMoment };
    // ```
    let answer: WhatTheRunningProcessesHold = WhatTheRunningProcessesHold {
        paths_a_process_holds: held.into_iter().collect(),
        starts_of_the_processes_this_run_cannot_describe: starts,
        the_boot_moment: boot_moment,
        #[cfg(test)]
        the_birth_a_control_forced: None,
    };
    // What: what a control named instead of this machine's process table, when one is armed for this test thread.
    // Why: a process that hides its record, and a start on either side of a version's birth,
    //  are states no disposable fixture can make on a machine this run may not change,
    //  so a control names them through the answer the read gives.
    #[cfg(test)]
    if let Some(forced) = WhatTheRunningProcessesHold::what_a_control_forced() {
        return forced;
    }
    return answer;
}

/// The methods of `WhatTheRunningProcessesHold`.
impl WhatTheRunningProcessesHold {
    /// What:
    /// Whether this pass keeps the version directory at `version_directory` because a running process holds it or
    /// may.
    /// Why:
    /// A version a running process holds stays,
    /// and the two times decide the versions a process that hides what it runs may hold:
    /// the version goes only when that process certainly started before the version existed,
    /// which is the gap the owner accepted.
    /// Everything this run cannot read keeps the version
    /// (a process's start, the version's birth, the boot moment or the ticks of a second),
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
    pub(in crate::toolchain) fn keeps(&self, version_directory: &Path) -> bool {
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
        if self.starts_of_the_processes_this_run_cannot_describe.is_empty() {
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
    fn the_birth_of(&self, version_directory: &Path) -> Option<i64> {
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
/// The four reads of one process's record,
/// as the one answer a caller needs.
/// Why:
/// A process's executable, its working folder, its open files and its mapped files are the four ways a version
/// directory is used,
/// and a refusal of any of them means what the process holds cannot be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheProcessShows(process: string, toolchainRoot: string): WhatAProcessShows
/// ```
fn what_the_process_shows(
    process: &Path,
    toolchain_root: &Path,
) -> WhatAProcessShows {
    // What: the paths of the four records that lie under the toolchain root.
    // Why: a path outside that root cannot lie inside a version directory, so it is dropped here and the answer
    //  stays small whatever the machine is running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held: string[] = [];
    // ```
    let mut held: Vec<PathBuf> = Vec::new();
    // What: the program the process runs, which is one whole file of a version directory.
    // Why: a program a version installed is read while it runs, so the version it was started from must stay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exe = whatOneLinkShows(join(process, 'exe'), toolchainRoot);
    // if (exe === 'ended') return 'ended';
    // if (exe === 'hidden') return 'hides-what-it-runs';
    // held.push(...exe.paths);
    // ```
    match what_one_link_shows(&process.join("exe"), toolchain_root) {
        WhatAReadShows::Ended => return WhatAProcessShows::Ended,
        WhatAReadShows::Hidden => return WhatAProcessShows::HidesWhatItRuns,
        WhatAReadShows::Paths(paths) => held.extend(paths),
    }
    // What: the folder the process stands in.
    // Why: a build run from inside a version directory reads and writes there, so that version must stay.
    match what_one_link_shows(&process.join("cwd"), toolchain_root) {
        WhatAReadShows::Ended => return WhatAProcessShows::Ended,
        WhatAReadShows::Hidden => return WhatAProcessShows::HidesWhatItRuns,
        WhatAReadShows::Paths(paths) => held.extend(paths),
    }
    // What: the files the process holds open.
    // Why: a program that opened a file in a version directory and went on is reading it long after its start.
    match what_the_descriptors_show(&process.join("fd"), toolchain_root) {
        WhatAReadShows::Ended => return WhatAProcessShows::Ended,
        WhatAReadShows::Hidden => return WhatAProcessShows::HidesWhatItRuns,
        WhatAReadShows::Paths(paths) => held.extend(paths),
    }
    // What: the files the process mapped into its own memory.
    // Why: a library or a program mapped from a version directory is used without a descriptor naming it.
    match what_the_maps_show(&process.join("maps"), toolchain_root) {
        WhatAReadShows::Ended => return WhatAProcessShows::Ended,
        WhatAReadShows::Hidden => return WhatAProcessShows::HidesWhatItRuns,
        WhatAReadShows::Paths(paths) => held.extend(paths),
    }
    // What: the paths this process holds under the toolchain root, which is what a version directory is asked about.
    // Why: the caller gathers them with every other process's, and a version directory holding one of them stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { holds: held };
    // ```
    return WhatAProcessShows::Holds(held);
}

/// What:
/// One symbolic link of a process's record,
/// as the kernel answers it.
/// Why:
/// The three links of a record are read the same way,
/// and the two failures a caller must tell apart are "no such entry" and "not for this reader".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatOneLinkShows(link: string, toolchainRoot: string): WhatAReadShows
/// ```
fn what_one_link_shows(
    link: &Path,
    toolchain_root: &Path,
) -> WhatAReadShows {
    return match fs::read_link(link) {
        Ok(target) => match held_under(&target, toolchain_root) {
            Some(path) => WhatAReadShows::Paths(vec![path]),
            None => WhatAReadShows::Paths(Vec::new()),
        },
        // What: the entry is not there, which is the kernel's answer for a process that ended.
        // Why: a program's files went with it, so nothing of its is held any more.
        Err(error) if error.kind() == ErrorKind::NotFound => WhatAReadShows::Ended,
        // What: the entry is there and this account may not read it, which is what a hidden process leaves.
        // Why: a refused read is never "nothing held", so the caller judges the process by its start instead.
        Err(_) => WhatAReadShows::Hidden,
    };
}

/// What:
/// The files a process holds open,
/// as the kernel answers its descriptor table.
/// Why:
/// A program that opened a file in a version directory and went on is using it without standing there,
/// so its descriptor table is the only place that file shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheDescriptorsShow(table: string, toolchainRoot: string): WhatAReadShows
/// ```
fn what_the_descriptors_show(
    table: &Path,
    toolchain_root: &Path,
) -> WhatAReadShows {
    // What: the process's descriptors, one entry each.
    // Why: every entry is a symbolic link to the file it names, and the table is what lists them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const descriptors = readDirSync(table); // throws
    // ```
    let descriptors = match fs::read_dir(table) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return WhatAReadShows::Ended,
        Err(_) => return WhatAReadShows::Hidden,
    };
    // What: the paths the descriptors name that lie under the toolchain root.
    // Why: a file elsewhere cannot be inside a version directory of this root.
    let mut held: Vec<PathBuf> = Vec::new();
    for listed in descriptors {
        // What: one descriptor's own entry, which one read of the table gives.
        // Why: an entry this run cannot take is a table it cannot list, and the process is then judged by its start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const descriptor = listed;
        // ```
        let descriptor = match listed {
            Ok(one) => one,
            Err(_) => return WhatAReadShows::Hidden,
        };
        match what_one_link_shows(&descriptor.path(), toolchain_root) {
            // What: the descriptor closed between the listing and this read.
            // Why: it holds no file now, so it says nothing about what the process is using.
            WhatAReadShows::Ended => continue,
            WhatAReadShows::Hidden => return WhatAReadShows::Hidden,
            WhatAReadShows::Paths(paths) => held.extend(paths),
        }
    }
    // What: the paths those descriptors named, which is what this read answers with.
    // Why: a table every entry of which was read is evidence about the whole table, including a table of none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { paths: held };
    // ```
    return WhatAReadShows::Paths(held);
}

/// What:
/// The files a process has mapped,
/// as the kernel answers its map table.
/// Why:
/// A library a version installed is mapped without a descriptor naming it once its loader closed one,
/// and the mapped file is read from for as long as the program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheMapsShow(maps: string, toolchainRoot: string): WhatAReadShows
/// ```
fn what_the_maps_show(
    maps: &Path,
    toolchain_root: &Path,
) -> WhatAReadShows {
    // What: the map table as text, one line per mapped range.
    // Why: the kernel reports the path a range was mapped from at the end of each line,
    //  and no other call reports the mappings of a process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(maps, 'utf8'); // throws
    // ```
    let text: String = match fs::read_to_string(maps) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return WhatAReadShows::Ended,
        Err(_) => return WhatAReadShows::Hidden,
    };
    // What: the mapped paths that lie under the toolchain root.
    // Why: a mapping elsewhere cannot be inside a version directory of this root.
    let mut held: Vec<PathBuf> = Vec::new();
    for line in text.lines() {
        // What: the path this one line names, or nothing for a range nothing was mapped from.
        // Why: an anonymous range such as the program's own heap names no file, and nothing it says is a path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named = thePathAMappedLineNames(line);
        // ```
        let Some(named) = the_path_a_mapped_line_names(line) else {
            continue;
        };
        // What: that path without the kernel's suffix for an already unlinked file.
        // Why: a program that mapped a file a version no longer holds still stands on that version's directory.
        let without_deleted: &Path = without_the_deleted_suffix(named);
        if let Some(path) = held_under(without_deleted, toolchain_root) {
            held.push(path);
        }
    }
    // What: the paths those ranges were mapped from, which is what this read answers with.
    // Why: a table every line of which was read is evidence about the whole table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { paths: held };
    // ```
    return WhatAReadShows::Paths(held);
}

/// What:
/// The path one line of a process's map table names,
/// or nothing when the line names no file.
/// Why:
/// The kernel writes five fields and then the mapped path,
/// which is the rest of the line and may hold spaces of its own,
/// so the five fields are counted and the rest is taken whole.
/// The inode field is padded to a column (`/proc/self/maps`),
/// so the path begins after whitespace the fields do not account for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathAMappedLineNames(line: string): string | undefined {
///   const rest = line.split(' ').slice(5).join(' ').trim();
///   if (!rest.startsWith('/')) return undefined;
///   return rest;
/// }
/// ```
fn the_path_a_mapped_line_names(line: &str) -> Option<&Path> {
    // What: the text after the five fields of the line, which begins with the mapped path or with nothing.
    // Why: `splitn` keeps the sixth piece whole, so a path holding a space is not cut in two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = line.split(' ').slice(5).join(' ').trim();
    // ```
    let rest: &str = line.splitn(6, ' ').nth(5)?.trim();
    // What: whether that text is a path at all.
    // Why: a range nothing was mapped from names `[heap]` or nothing, and a path this tool cares about is absolute.
    if !rest.starts_with('/') {
        return None;
    }
    // What: the path itself, borrowed from the line this read took.
    // Why: the caller drops the kernel's suffix from it and asks whether it lies under the toolchain root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rest;
    // ```
    return Some(Path::new(rest));
}

/// What:
/// The path a record names,
/// without the text the kernel appends to a target whose file is already unlinked.
/// Why:
/// A program reading a file the version no longer holds still stands in the version's directory,
/// and the directory is what a removal takes,
/// so the suffix must not decide whether the path is inside it.
/// A target that is not text is used as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutTheDeletedSuffix = (target: string) => target.endsWith(' (deleted)') ? target.slice(0, -' (deleted)'.length) : target;
/// ```
fn without_the_deleted_suffix(target: &Path) -> &Path {
    let Some(text) = target.to_str() else {
        return target;
    };
    return match text.strip_suffix(THE_DELETED_SUFFIX) {
        Some(stripped) => Path::new(stripped),
        None => target,
    };
}

/// What:
/// The path one record names, when it lies under the toolchain root.
/// Why:
/// A path outside that root cannot lie inside a version directory,
/// so the answer one read carries stays small however much the machine runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldUnder(named: string, toolchainRoot: string): string | undefined {
///   return named.startsWith(toolchainRoot + '/') ? named : undefined;
/// }
/// ```
fn held_under(
    named: &Path,
    toolchain_root: &Path,
) -> Option<PathBuf> {
    if !named.starts_with(toolchain_root) {
        return None;
    }
    // What: the path as an owned value, because the answer outlives the read that named it.
    // Why: the pass asks about it at every deletion site, long after the link was read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return named;
    // ```
    return Some(named.to_path_buf());
}

/// What:
/// The user number of the account this run works as,
/// read from this process's own entry in the process table.
/// Why:
/// Only this account's processes are this pass's to keep,
/// and the number has to come from the machine rather than from a typed or environment-held value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisAccountsNumber(): number | undefined {
///   return statSync(THIS_PROCESS).uid;
/// }
/// ```
fn this_accounts_number() -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    let ours = fs::metadata(THIS_PROCESS).ok()?;
    // What: the owning user number of this process's own table entry, which is this account.
    // Why: every other process's entry carries its own owner, and the two are compared as numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ours.uid;
    // ```
    return Some(ours.uid());
}

/// What:
/// Whether one process table entry belongs to `account`.
/// Why:
/// A process of another account is not this pass's to keep:
/// its record is refused to this account by design,
/// and reading it as a process that may hold a version would keep every version of the machine.
/// An entry whose owner cannot be read is no process of this account's either,
/// and an account number this run could not read keeps every version by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function belongsToThisAccount(entry: string, account: number | undefined): boolean {
///   if (account === undefined) return false;
///   const theirs = statSync(entry, { throwIfNoEntry: false });
///   return theirs !== undefined && theirs.uid === account;
/// }
/// ```
fn belongs_to_this_account(
    entry: &Path,
    account: Option<u32>,
) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Some(ours) = account else {
        return false;
    };
    let theirs = match fs::metadata(entry) {
        Ok(found) => found,
        Err(_) => return false,
    };
    return theirs.uid() == ours;
}

/// What:
/// The moment a process's own start was,
/// as whole seconds counted from the boot of this machine.
/// Why:
/// `/proc/<pid>/stat` counts that start in clock ticks since the boot,
/// and the ticks one second holds turn it into the seconds the version's birth is compared in.
/// A machine that does not report the ticks one second holds leaves nothing,
/// which keeps every version the process might hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSecondsSinceTheBoot(ticks: number, ticksInASecond: number | undefined): number | undefined {
///   if (ticksInASecond === undefined) return undefined;
///   return Math.floor(ticks / ticksInASecond);
/// }
/// ```
fn the_seconds_since_the_boot(
    ticks: u64,
    ticks_in_a_second: Option<u64>,
) -> Option<i64> {
    let per_second: u64 = ticks_in_a_second?;
    // What: the whole seconds since the boot, which is the reading the comparison is made in.
    // Why: the birth of a version is a whole second of the wall clock, so the truncation of both is the same kind of
    //  reading, and a truncated start is never later than the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Math.floor(ticks / perSecond);
    // ```
    let seconds: u64 = ticks / per_second;
    // What: those seconds as the signed number the comparison uses.
    // Why: the boot moment of the wall clock and a version's birth are signed values, and one arithmetic of them all
    //  is simpler than two.
    return i64::try_from(seconds).ok();
}

/// What:
/// The moment this machine booted,
/// in whole seconds of the wall clock,
/// as `/proc/stat` reports it (`btime`).
/// Why:
/// It is what turns a process's start, counted from the boot, into a time the wall clock gives,
/// and a machine whose table does not report it keeps every version a hidden process might hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theBootMoment(): number | undefined {
///   const line = readFileSync(THE_MACHINES_TABLE, 'utf8').split('\n').find((one) => one.startsWith('btime '));
///   return line === undefined ? undefined : Number(line.split(' ')[1]);
/// }
/// ```
fn the_boot_moment() -> Option<i64> {
    let text: String = fs::read_to_string(THE_MACHINES_TABLE).ok()?;
    for line in text.lines() {
        // What: the words of one line, of which the first is the fact and the second its value.
        // Why: the table holds a different number of words per line, so the two are taken by name and position
        //  within the one line that names the boot moment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = line.split(/\s+/);
        // if (words[0] !== THE_BOOT_MOMENT_LINE) continue;
        // return Number(words[1]);
        // ```
        let mut words = line.split_whitespace();
        if words.next() != Some(THE_BOOT_MOMENT_LINE) {
            continue;
        }
        return words.next()?.parse().ok();
    }
    return None;
}

/// What:
/// The clock ticks one second holds,
/// as this process's own auxiliary vector reports them (`getauxval(3)`, `AT_CLKTCK`).
/// Why:
/// It is the unit `/proc/<pid>/stat` counts a start in,
/// and the kernel's own answer is what the comparison is made with instead of a typed number.
/// A vector this run cannot read, or one that names no such key, answers nothing,
/// which keeps every version a hidden process might hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ticksInASecond(): number | undefined {
///   const words = bytesToNativeWords(readFileSync(THE_AUXILIARY_VECTOR)); // pairs of key and value
///   for (let index = 0; index < words.length; index += 2) {
///     if (words[index] === AT_CLOCK_TICKS_PER_SECOND) return words[index + 1];
///   }
///   return undefined;
/// }
/// ```
fn ticks_in_a_second() -> Option<u64> {
    // What: the vector as the bytes the kernel wrote, which is a run of machine words in pairs.
    // Why: each pair is one key and its value, and the vector is binary rather than text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readFileSync(THE_AUXILIARY_VECTOR); // throws
    // ```
    let bytes: Vec<u8> = fs::read(THE_AUXILIARY_VECTOR).ok()?;
    // What: how many bytes one machine word of that vector takes, which is the width of every key and value in it.
    // Why: the pairs are counted in words, and a word is the machine's own width rather than a number this file
    //  carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const width = 8; // the width of a machine word, read from the platform
    // ```
    let width: usize = std::mem::size_of::<usize>();
    // What: one pair of the vector at a time.
    // Why: `chunks_exact` answers only whole pairs, so a vector that was cut short names no key this read trusts.
    for pair in bytes.chunks_exact(width * 2) {
        // What: the key of this pair, which names what its value is.
        // Why: the vector's order is the kernel's to choose, so the key is what finds the clock ticks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = word(pair.slice(0, width));
        // ```
        let key: usize = a_word(&pair[..width]);
        if key != AT_CLOCK_TICKS_PER_SECOND {
            continue;
        }
        // What: the value of that pair, which is the clock ticks one second holds.
        // Why: it is the machine's own answer for the unit a process's start is counted in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = word(pair.slice(width));
        // ```
        let value: usize = a_word(&pair[width..]);
        // What: that value as the number the arithmetic uses, or nothing when the kernel reported none.
        // Why: a zero would divide every start by nothing, and a machine that reports no ticks is one whose starts
        //  this run cannot read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value === 0 ? undefined : value;
        // ```
        return u64::try_from(value).ok().filter(|ticks| return *ticks != 0);
    }
    return None;
}

/// What:
/// One machine word of the auxiliary vector,
/// read from the bytes at its place.
/// Why:
/// The vector is the kernel's own binary run of words,
/// and this is the one place a word of it is turned into a number.
/// The vector is written in the machine's own byte order,
/// which is what `from_ne_bytes` reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWord(bytes: Uint8Array): number {
///   const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
///   return view.getBigUint64(0); // little-endian, and native for this machine
/// }
/// ```
fn a_word(bytes: &[u8]) -> usize {
    // What: the room one machine word takes, which is what the caller handed over.
    // Why: `copy_from_slice` needs the two to be the same length, and the caller sliced one word exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const room = new Uint8Array(8);
    // ```
    let mut room: [u8; std::mem::size_of::<usize>()] = [0; std::mem::size_of::<usize>()];
    room.copy_from_slice(bytes);
    // What: those bytes read as the machine's own integer, which is what the kernel wrote there.
    // Why: the vector is not text, and the word's meaning is its value in this machine's byte order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(view.getBigUint64(0));
    // ```
    return usize::from_ne_bytes(room);
}

// What:
// One answer for a whole pass,
// built by a control that names the processes instead of reading this machine's table.
// Why:
// No disposable fixture can hide a process's record or place its start on either side of a version's birth,
// so a control hands the pass the answer such a state would give and holds the pass to its rule.
//
// In TS you'd write (pseudocode):
// ```ts
// function aScanAControlNamed(paths: string[], starts: (number | undefined)[], bootMoment: number | undefined, birth: number | undefined): WhatTheRunningProcessesHold
// ```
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

// What:
// The one answer a test thread armed in place of the process table's read.
// Why:
// Tests in one binary may run at the same time,
// so each thread gets its own answer and no test changes another's.
//
// In TS you'd write (pseudocode):
// ```ts
// const theForcedScan: WhatTheRunningProcessesHold | undefined = undefined;
// ```
#[cfg(test)]
thread_local! {
    // The answer of the thread reading now, when a control armed one.
    static THE_FORCED_SCAN: std::cell::RefCell<Option<WhatTheRunningProcessesHold>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
/// Puts this test thread under a scan of the control's naming until the guard drops.
/// Why:
/// A test that names the processes a pass cannot describe
/// must put the real table's answer back even when an assertion fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheTableAs(scan: WhatTheRunningProcessesHold): { [Symbol.dispose](): void };
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn read_the_table_as(scan: WhatTheRunningProcessesHold) -> ForcedScanGuard {
    THE_FORCED_SCAN.with(|held| {
        *held.borrow_mut() = Some(scan);
    });
    return ForcedScanGuard;
}

/// What:
/// Clears the armed answer of this test thread.
/// Why:
/// The next test on this thread reads the machine's own table again.
#[cfg(test)]
pub(in crate::toolchain) struct ForcedScanGuard;

/// Clears the armed answer when the guard leaves.
#[cfg(test)]
impl Drop for ForcedScanGuard {
    /// Puts this thread's real read back.
    fn drop(&mut self) {
        THE_FORCED_SCAN.with(|held| {
            *held.borrow_mut() = None;
        });
    }
}

/// The methods a control uses to arm what the read answers.
#[cfg(test)]
impl WhatTheRunningProcessesHold {
    /// What:
    /// The answer a control armed for this test thread, in place of the kernel's own.
    /// Why:
    /// A control of the comparison names the processes it cannot describe,
    /// which no fixture on this machine can make.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// whatAControlForced(): WhatTheRunningProcessesHold | undefined { return theForcedScan; }
    /// ```
    fn what_a_control_forced() -> Option<WhatTheRunningProcessesHold> {
        return THE_FORCED_SCAN.with(|held| return held.borrow().clone());
    }
}
