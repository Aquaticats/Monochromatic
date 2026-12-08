//! What:
//! The one walk of this account's process table a cleanup pass makes,
//! and what each of its processes shows about the version directories it is using.
//! Why:
//! A kernel answers no question from a directory to the processes holding it,
//! so the truth costs a walk of `/proc`,
//! and that walk is paid once for the whole pass and not once per candidate.
//! A process holds a version when anything it is using lies inside the version's directory:
//! the program it runs (`/proc/<pid>/exe`),
//! the folder it stands in (`/proc/<pid>/cwd`),
//! one of the files it holds open (`/proc/<pid>/fd`),
//! or one of the files it mapped (`/proc/<pid>/maps`).
//! A process of another account is skipped:
//! its files are not this pass's to keep,
//! and its `/proc` entries are refused to this account by design.
//! A process that ended while it was being read holds nothing any more.
//! A process one of whose records was refused hides what it runs,
//! and is answered by its start alone,
//! which is the second half of the owner's rule,
//! stated in full in `what_the_running_processes_hold.rs`.
//! The kernel resolves every path a process's record names,
//! and the store's path is resolved once for the whole walk,
//! so the two are compared in one spelling;
//! a store this run cannot resolve keeps every version it would judge and says one line about it,
//! because a path nobody can place is no evidence that a process is not using it.
//! The processes this run could not read are said in one line as well,
//! naming how many of them there are and which of the two reasons each is,
//! because a copy kept for one of them in silence reads as a pass that found nothing to keep.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-walk-over-the-process-table.ts
//! export function whatTheRunningProcessesHold(toolchainRoot: string): WhatTheRunningProcessesHold;
//! type WhatAProcessShows = 'ended' | 'hides-what-it-runs' | { holds: string[] };
//! type WhatAReadShows = 'ended' | 'hidden' | { paths: string[] };
//! ```

/// Imports the directory this run reads as this account's process table,
/// which is `/proc` in a release build and the table a control named in a build made for controls.
/// Why:
/// The one read of the table and the start read below it have to take the same directory,
/// which the seam answers with one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theProcessTable } from '../the-process-table-this-run-reads.ts';
/// ```
use super::super::super::the_process_table_this_run_reads::the_process_table;

/// Imports the read of one process's start that this crate already makes,
/// and its three answers.
/// Why:
/// One reader of `/proc/<pid>/stat` is one reader of the same record,
/// and this crate's reader already tells "no such process" from "the record could not be read",
/// which is the difference the answered start turns on.
/// It is the reader a hidden sibling's owner is judged by
/// (`archive_staging/the_owner_of_a_hidden_sibling.rs:456`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startTimeOf, type StartTime } from '../archive-staging.ts';
/// ```
use super::super::super::archive_staging::{
    StartTime,
    start_time_of,
};
/// Imports the answer this walk gives,
/// which is where the paths it found, the starts it could not place
/// and the processes it could not read are held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheProcessesThisRunCannotRead, WhatTheRunningProcessesHold } from './one-version-directories-answer.ts';
/// ```
use super::one_version_directories_answer::{
    TheProcessesThisRunCannotRead,
    WhatTheRunningProcessesHold,
    the_line_about_the_processes_this_run_cannot_read,
};
/// Imports the facts this machine states about itself that the walk is made of:
/// the boot moment and the ticks a second holds,
/// which turn a process's start into the seconds the comparison reads,
/// and the user number of this account,
/// which is what keeps another account's processes out of the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theSecondsSinceTheBoot, thisAccountsNumber } from './the-machines-own-answers.ts';
/// ```
use super::the_machines_own_answers::{
    the_boot_moment,
    the_seconds_since_the_boot,
    this_accounts_number,
    ticks_in_a_second,
};
/// Imports the two questions one line of a map table is read by:
/// the path it names,
/// and that path without the kernel's suffix for a file already unlinked.
/// Why:
/// The map table is the only place a mapped library shows,
/// and the suffix the kernel appends must not decide whether a directory is inside the store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { thePathAMappedLineNames, withoutTheDeletedSuffix } from './the-path-a-map-line-names.ts';
/// ```
use super::the_path_a_map_line_names::{
    the_path_a_mapped_line_names,
    without_the_deleted_suffix,
};
/// Imports the store in its two spellings,
/// what this run could read about the kernel's form of it,
/// and the line said when that form cannot be read.
/// Why:
/// The kernel resolves every path a process's record names,
/// so the store's own path is resolved once here and every path below is compared against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type TheStoreThePathIsIn, type TheStoreResolved, theLineAboutAStoreThisRunCannotResolve, theStoreResolved } from './the-store-the-path-is-in.ts';
/// ```
use super::the_store_the_path_is_in::{
    TheStoreResolved,
    TheStoreThePathIsIn,
    the_line_about_a_store_this_run_cannot_resolve,
    the_store_resolved,
};
/// Imports the sorted collection the paths a process holds are gathered in,
/// so one answer does not depend on the order the kernel lists a table in.
use std::collections::BTreeSet;
/// Imports `fs` from `std`,
/// which lists the process table and reads the files of one process's record.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a process that ended apart from one that hides its record.
use std::io::ErrorKind;
/// Imports the owning user number of a table entry,
/// which no other read of `/proc` gives.
/// Why it is here rather than inside the function that asks it:
/// the repository's linter wants every import documented,
/// and an import at the top of a file is where a reader looks for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { uidOf } from './unix-metadata.ts'; // no 1:1 equivalent: TS has no file owner
/// ```
use std::os::unix::fs::MetadataExt;
/// Imports what this file uses from `std::path`:
/// the borrowed toolchain root and table entry a read names,
/// and the owned paths this walk answers with.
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
/// One process's record,
/// as the four reads of it answer.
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
    /// The process is gone,
    /// so nothing it held is held any more.
    Ended,
    /// One of its four records was refused,
    /// so this run cannot say what it is using.
    HidesWhatItRuns,
    /// The paths of its record that lie under the toolchain root.
    Holds {
        /// Every path of the process's record that lies under the toolchain root,
        /// each of them something the process runs from,
        /// stands in or has open or mapped.
        paths: Vec<PathBuf>,
    },
}

/// What:
/// One read of one process's record,
/// as that one read answers.
/// Why:
/// The four reads of a process answer in the same three ways,
/// and the process's answer is the first of them that is not "these are the paths".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatAReadShows = 'ended' | 'hidden' | { paths: string[] };
/// ```
enum WhatAReadShows {
    /// The record is not there,
    /// so the process ended.
    Ended,
    /// The record is there and this run may not read it.
    Hidden,
    /// The paths of this record that lie under the toolchain root.
    Paths {
        /// The paths this one record names that lie under the toolchain root,
        /// which is none of them for a record that names nothing there.
        paths: Vec<PathBuf>,
    },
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
    // What: the starts of everything this run cannot read, one entry per such thing, and the processes among them
    //  counted by reason.
    // Why: each entry is a time compared with a version's birth, and an entry of nothing is either a process whose
    //  start could not be read or a store, an account number or a table this run could not read at all;
    //  the count is taken apart from those entries because a line names processes and none of those three is one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const starts: (number | undefined)[] = [];
    // let processes: TheProcessesThisRunCannotRead = TheProcessesThisRunCannotRead.none();
    // ```
    let mut starts: Vec<Option<i64>> = Vec::new();
    let mut processes: TheProcessesThisRunCannotRead = TheProcessesThisRunCannotRead::none();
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
    // What: the store in the two spellings a path inside it can have,
    //  with the kernel's resolved form read once here and not once per path below.
    // Why: the kernel resolves every path a process's record names, so a store read from the scope unresolved
    //  would match nothing on a machine whose data home is reached through a symbolic link;
    //  a store this run cannot place keeps every version it would judge, which is the safe answer, and says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const store = theStoreThePathIsIn(toolchainRoot);
    // ```
    let store: TheStoreThePathIsIn = match the_store_resolved(toolchain_root) {
        TheStoreResolved::At {
            resolved,
        } => TheStoreThePathIsIn {
            as_the_account_spells_it: toolchain_root.to_path_buf(),
            as_the_kernel_reports_it: resolved,
        },
        TheStoreResolved::NotThere => TheStoreThePathIsIn {
            as_the_account_spells_it: toolchain_root.to_path_buf(),
            as_the_kernel_reports_it: toolchain_root.to_path_buf(),
        },
        TheStoreResolved::Unreadable {
            why,
        } => {
            // What: the line about the store this run cannot place, said before anything is judged.
            // Why: every version under it stays below, and a keep nobody is told about reads as a pass that found
            //  nothing to keep.
            crate::notices::say(&the_line_about_a_store_this_run_cannot_resolve(
                toolchain_root,
                &why,
            ));
            // What: one entry of nothing, which stands for no process at all.
            // Why: a store this run cannot place keeps every version it would judge, and a store is no process of
            //  this account, so the line about processes counts nothing here.
            starts.push(None);
            TheStoreThePathIsIn {
                as_the_account_spells_it: toolchain_root.to_path_buf(),
                as_the_kernel_reports_it: toolchain_root.to_path_buf(),
            }
        }
    };
    // What: no process of this account can be told from another without that number, so nothing may be concluded.
    // Why: reading every process as another account's would delete the version a process of this account holds,
    //  which is the loss this read exists to prevent; one entry of nothing keeps every version,
    //  and an account number is no process, so the line about processes counts nothing here.
    if account.is_none() {
        starts.push(None);
    }
    // What: the directory this run reads as the process table, which a control of the built program names for its run.
    // Why: the start read of a process that hides what it runs opens a path below the same directory, so the two
    //  cannot name different tables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = theProcessTable();
    // ```
    let table: PathBuf = the_process_table();
    // What: the entries of that table, or the refusal of the folder itself.
    // Why: a table this run cannot list says nothing about any process, so every version a process might hold stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readDirSync(table); // throws
    // ```
    let entries = match fs::read_dir(&table) {
        Ok(found) => found,
        Err(_) => {
            // What: one entry of nothing, which stands for no process at all.
            // Why: a table this run cannot list keeps every version any process might hold, and the table is no
            //  process, so the line about processes counts nothing here.
            starts.push(None);
            return WhatTheRunningProcessesHold {
                paths_a_process_holds: Vec::new(),
                starts_of_the_processes_this_run_cannot_describe: starts,
                the_processes_this_run_cannot_read: processes,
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
        match what_the_process_shows(&entry.path(), &store) {
            // What: the process ended while this run read it.
            // Why: the kernel closed its files with it, so nothing of its is held any more.
            WhatAProcessShows::Ended => continue,
            WhatAProcessShows::Holds {
                paths,
            } => held.extend(paths),
            // What: a process one of whose records was refused, judged by its own start.
            // Why: it is the process this rule's second half is for, and a start the machine does not report leaves
            //  an entry of nothing, which keeps every version it might hold.
            WhatAProcessShows::HidesWhatItRuns => match start_time_of(pid) {
                // What: the moment the kernel reports for the process's start, in clock ticks since the boot.
                // Why: it is one of the two times the comparison is made of, and it is read once here for the whole
                //  pass.
                StartTime::At {
                    moment,
                } => {
                    // What: that moment as the whole seconds since the boot the comparison reads, or nothing when this
                    //  machine does not report the ticks a second holds.
                    // Why: a machine that reports neither leaves this process with no time either, which keeps every
                    //  copy it might hold, and the line about processes then counts it under that reason.
                    match the_seconds_since_the_boot(moment, ticks_in_a_second) {
                        Some(seconds) => {
                            starts.push(Some(seconds));
                            processes.whose_start_this_run_could_tell += 1;
                        }
                        None => {
                            starts.push(None);
                            processes.whose_start_this_run_could_not_tell += 1;
                        }
                    }
                }
                // What: the process ended between the read of its record and the read of its start.
                // Why: nothing it held is held any more, which is the answer the arm above gives.
                StartTime::Gone => continue,
                // What: the record that names the start could not be read.
                // Why: an unreadable record is no earlier start, so every version this process might hold stays.
                StartTime::Unreadable => {
                    starts.push(None);
                    processes.whose_start_this_run_could_not_tell += 1;
                }
            },
        }
    }
    // What: one answer for the whole pass, which every deletion site asks.
    // Why: it is the read the owner's rule is made of, gathered where the table was read and nowhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pathsAProcessHolds: [...held], startsOfTheProcessesThisRunCannotDescribe: starts, theProcessesThisRunCannotRead: processes, theBootMoment: bootMoment };
    // ```
    let answer: WhatTheRunningProcessesHold = WhatTheRunningProcessesHold {
        paths_a_process_holds: held.into_iter().collect(),
        starts_of_the_processes_this_run_cannot_describe: starts,
        the_processes_this_run_cannot_read: processes,
        the_boot_moment: boot_moment,
        #[cfg(test)]
        the_birth_a_control_forced: None,
    };
    // What: what a control named instead of this machine's process table, when one is armed for this test thread.
    // Why: a process that hides its record, and a start on either side of a version's birth,
    //  are states no disposable fixture can make on a machine this run may not change,
    //  so a control names them through the answer the read gives,
    //  and the line below is about this machine's own processes and so is not said for a control's answer.
    #[cfg(test)]
    if let Some(forced) = what_a_control_named() {
        return forced;
    }
    // What: one line on standard error about the processes this run could not read, and nothing when it read them all.
    // Why: a copy kept for such a process is kept in silence otherwise, and the sentence a run that found nothing to
    //  delete prints names four reasons and none of them is this one, so a person would be told something false about
    //  why nothing was deleted; the line changes no decision, and it is said here because the walk is the one read of
    //  the table, made by a dry run and a real run alike, before either deletes anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theLineAboutTheProcessesThisRunCannotRead(toolchainRoot, answer.theProcessesThisRunCannotRead);
    // if (line !== undefined) say(line);
    // ```
    if let Some(line) = the_line_about_the_processes_this_run_cannot_read(
        toolchain_root,
        &answer.the_processes_this_run_cannot_read,
    ) {
        crate::notices::say(&line);
    }
    return answer;
}

/// What:
/// The four reads of one process's record,
/// as the one answer a caller needs.
/// Why:
/// A version directory is used four ways:
/// by the program a process runs,
/// by the folder it stands in,
/// by a file it holds open,
/// and by a file it mapped.
/// and a refusal of any of them means what the process holds cannot be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheProcessShows(process: string, store: TheStoreThePathIsIn): WhatAProcessShows
/// ```
fn what_the_process_shows(
    process: &Path,
    store: &TheStoreThePathIsIn,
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
    // const exe = whatOneLinkShows(join(process, 'exe'), store.asTheKernelReportsIt);
    // if (exe === 'ended') return 'ended';
    // if (exe === 'hidden') return 'hides-what-it-runs';
    // held.push(...exe.paths);
    // ```
    match what_one_link_shows(&process.join("exe"), &store.as_the_kernel_reports_it) {
        WhatAReadShows::Ended => return WhatAProcessShows::Ended,
        WhatAReadShows::Hidden => return WhatAProcessShows::HidesWhatItRuns,
        WhatAReadShows::Paths {
            paths,
        } => held.extend(paths),
    }
    // What: the folder the process stands in.
    // Why: a build run from inside a version directory reads and writes there, so that version must stay.
    match what_one_link_shows(&process.join("cwd"), &store.as_the_kernel_reports_it) {
        WhatAReadShows::Ended => return WhatAProcessShows::Ended,
        WhatAReadShows::Hidden => return WhatAProcessShows::HidesWhatItRuns,
        WhatAReadShows::Paths {
            paths,
        } => held.extend(paths),
    }
    // What: the files the process holds open.
    // Why: a program that opened a file in a version directory and went on is reading it long after its start.
    match what_the_descriptors_show(&process.join("fd"), &store.as_the_kernel_reports_it) {
        WhatAReadShows::Ended => return WhatAProcessShows::Ended,
        WhatAReadShows::Hidden => return WhatAProcessShows::HidesWhatItRuns,
        WhatAReadShows::Paths {
            paths,
        } => held.extend(paths),
    }
    // What: the files the process mapped into its own memory.
    // Why: a library or a program mapped from a version directory is used without a descriptor naming it.
    match what_the_maps_show(&process.join("maps"), &store.as_the_kernel_reports_it) {
        WhatAReadShows::Ended => return WhatAProcessShows::Ended,
        WhatAReadShows::Hidden => return WhatAProcessShows::HidesWhatItRuns,
        WhatAReadShows::Paths {
            paths,
        } => held.extend(paths),
    }
    // What: those paths in the spelling this account's scope uses for the store.
    // Why: the one comparison above is made in the spelling the kernel reports, and every deletion site below asks
    //  about a version directory built from the scope's own store path,
    //  so a path left in the kernel's spelling would match none of them and the version would be deleted under its
    //  program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inTheScopesSpelling = held.map((path) => store.aPathOfThisStore(path)).filter((path) => path !== undefined);
    // return { holds: inTheScopesSpelling };
    // ```
    let mut in_the_scopes_spelling: Vec<PathBuf> = Vec::new();
    for path in held {
        // What: that one path spelled the way the scope spells the store, when it lies inside the store at all.
        // Why: the comparison above already answered that it does, and this keeps the answer honest if it did not.
        if let Some(named) = store.a_path_of_this_store(&path) {
            in_the_scopes_spelling.push(named);
        }
    }
    // What: the paths this process holds under the toolchain root, which is what a version directory is asked about.
    // Why: the caller gathers them with every other process's, and a version directory holding one of them stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { holds: inTheScopesSpelling };
    // ```
    return WhatAProcessShows::Holds {
        paths: in_the_scopes_spelling,
    };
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
            Some(path) => WhatAReadShows::Paths {
                paths: vec![path],
            },
            None => WhatAReadShows::Paths {
                paths: Vec::new(),
            },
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
            WhatAReadShows::Paths {
                paths,
            } => held.extend(paths),
        }
    }
    // What: the paths those descriptors named, which is what this read answers with.
    // Why: a table every entry of which was read is evidence about the whole table, including a table of none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { paths: held };
    // ```
    return WhatAReadShows::Paths {
        paths: held,
    };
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
    return WhatAReadShows::Paths {
        paths: held,
    };
}

/// What:
/// The path one record names,
/// when it lies under the toolchain root.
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
    let Some(ours) = account else {
        return false;
    };
    let theirs = match fs::metadata(entry) {
        Ok(found) => found,
        Err(_) => return false,
    };
    return theirs.uid() == ours;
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
pub(in crate::toolchain) fn read_the_table_as(
    scan: WhatTheRunningProcessesHold
) -> ForcedScanGuard {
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

/// What:
/// The answer a control armed for this test thread,
/// in place of this machine's own read.
/// Why:
/// A control of the comparison names the processes it cannot describe,
/// which no fixture on this machine can make,
/// and the walk gives that answer instead of the table's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAControlNamed(): WhatTheRunningProcessesHold | undefined { return theForcedScan; }
/// ```
#[cfg(test)]
fn what_a_control_named() -> Option<WhatTheRunningProcessesHold> {
    return THE_FORCED_SCAN.with(|held| return held.borrow().clone());
}
