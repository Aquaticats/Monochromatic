//! What:
//! The one walk of this account's process table a cleanup pass makes,
//! and the readable evidence each process gives that it is using a version directory.
//! Why:
//! A kernel answers no question from a directory to the processes holding it,
//! so the truth costs a walk of `/proc`,
//! and that walk is paid once for the whole pass and not once per candidate.
//! A process keeps a version only when a readable record shows it uses the copy:
//! the program it runs (`/proc/<pid>/exe`),
//! the folder it stands in (`/proc/<pid>/cwd`),
//! one of the files it holds open (`/proc/<pid>/fd`),
//! one of the files it mapped (`/proc/<pid>/maps`),
//! or a path its command line names (`/proc/<pid>/cmdline`).
//! A lock the kernel reports on a file in the copy is evidence too.
//! A process that hides what it runs is evidence of nothing and keeps nothing,
//! whoever the process is:
//! a refused record is skipped and the other readable records are still read,
//! including the command line the kernel keeps answering.
//! A process of another account is skipped:
//! its files are not this pass's to keep,
//! and its `/proc` entries are refused to this account by design.
//! A process that ended while it was being read holds nothing any more.
//! The kernel resolves every path a process's record names,
//! and the store's path is resolved once for the whole walk,
//! so the two are compared in one spelling;
//! a store this run cannot resolve keeps every version it would judge and says one line about it,
//! because a path nobody can place is no evidence that a process is not using it.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-walk-over-the-process-table.ts
//! export function whatTheRunningProcessesHold(toolchainRoot: string): WhatTheRunningProcessesHold;
//! ```

/// Imports the directory this run reads as this account's process table,
/// which is `/proc` in a release build and the table a control named in a build made for controls.
/// Why:
/// The one read of the table takes the directory from one seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theProcessTable } from '../the-process-table-this-run-reads.ts';
/// ```
use super::super::super::the_process_table_this_run_reads::the_process_table;
/// Imports the answer this walk gives,
/// which is where the paths and locks it found are held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WhatTheRunningProcessesHold } from './one-version-directories-answer.ts';
/// ```
use super::one_version_directories_answer::WhatTheRunningProcessesHold;
/// Imports the paths a process's command line names,
/// which is readable evidence even when the process hides its other records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { thePathsTheCommandLineNames } from './the-command-line-a-process-names.ts';
/// ```
use super::the_command_line_a_process_names::the_paths_the_command_line_names;
/// Imports the held locks the kernel reports,
/// which keep a copy when one is held on a file inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theHeldLocks } from './the-held-locks.ts';
/// ```
use super::the_held_locks::the_held_locks;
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
/// Imports the sorted collection the paths a process names are gathered in,
/// so one answer does not depend on the order the kernel lists a table in.
use std::collections::BTreeSet;
/// Imports `fs` from `std`,
/// which lists the process table and reads the files of one process's record.
use std::fs;
/// Imports the owning user number of a table entry,
/// which no other read of `/proc` gives.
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
/// The one read of this account's processes and the held lock table a pass makes,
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
    // What: the answer a control named instead of this machine's tables, when one is armed.
    // Why: a control of the rule names the evidence directly and never depends on this machine's processes.
    #[cfg(test)]
    if let Some(forced) = what_a_control_named() {
        return forced;
    }
    // What: the account number this read keeps its processes to, taken from this process's own entry.
    // Why: another account's process is not one this pass waits for, and its entries are refused by design;
    //  an account number that cannot be read is no answer at all, and is handled below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const account = thisAccountsNumber();
    // ```
    let account: Option<u32> = this_accounts_number();
    // What: the paths a process named, gathered as a sorted collection so the answer does not depend on
    //  the order the kernel lists its table in.
    // Why: two runs of the same pass over the same machine answer the same question with the same list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = new Set<string>();
    // ```
    let mut held: BTreeSet<PathBuf> = BTreeSet::new();
    // What: whether this run could not read something global about the machine,
    //  which keeps every version rather than delete on no evidence at all.
    // Why: a store this run cannot place, an account number it cannot read and a process table it cannot list
    //  are failures to read the machine, not a process hiding its record.
    let mut keeps_every_copy: bool = false;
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
            keeps_every_copy = true;
            TheStoreThePathIsIn {
                as_the_account_spells_it: toolchain_root.to_path_buf(),
                as_the_kernel_reports_it: toolchain_root.to_path_buf(),
            }
        }
    };
    // What: no process of this account can be told from another without that number, so nothing may be concluded.
    // Why: reading every process as another account's would delete versions a process of this account holds.
    if account.is_none() {
        keeps_every_copy = true;
    }
    // What: the directory this run reads as the process table, which a control of the built program names for its run.
    // Why: one read takes that directory from one seam.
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
            keeps_every_copy = true;
            return WhatTheRunningProcessesHold::of_with(
                held.into_iter().collect(),
                the_held_locks(),
                keeps_every_copy,
            );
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
        let name = entry.file_name();
        let is_a_process_number: bool = match name.to_str() {
            Some(text) => text.parse::<u32>().is_ok(),
            None => false,
        };
        if !is_a_process_number {
            continue;
        }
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
        // What: the paths this process's readable records name inside the store.
        // Why: a refused record and a record of a process that ended give nothing here,
        //  and every other readable record still gives its evidence.
        let paths: Vec<PathBuf> = the_paths_a_process_names(&entry.path(), &store);
        held.extend(paths);
    }
    return WhatTheRunningProcessesHold::of_with(
        held.into_iter().collect(),
        the_held_locks(),
        keeps_every_copy,
    );
}

/// What:
/// The paths inside the store that one process's readable records name.
/// Why:
/// A version directory is used through a program,
/// a working folder,
/// open descriptors,
/// mappings and a command line,
/// and a refused or missing record of one of them says nothing about the readable ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePathsAProcessNames(process: string, store: TheStoreThePathIsIn): string[]
/// ```
fn the_paths_a_process_names(
    process: &Path,
    store: &TheStoreThePathIsIn,
) -> Vec<PathBuf> {
    // What: the paths inside the store that the readable records name.
    // Why: every readable record of this process contributes its own evidence.
    let mut held: Vec<PathBuf> = Vec::new();
    for record in ["exe", "cwd"] {
        // What: what one symbolic link of the process names inside the store.
        // Why: the program the process runs and the folder it stands in are each one such link.
        if let Some(path) = one_link_path_names(&process.join(record), store) {
            held.push(path);
        }
    }
    held.extend(paths_the_descriptors_name(&process.join("fd"), store));
    held.extend(paths_the_maps_name(&process.join("maps"), store));
    held.extend(the_paths_the_command_line_names(process, store));
    return held;
}

/// What:
/// The path one symbolic link of a process's record names,
/// when it lies inside the store.
/// Why:
/// `exe`,
/// `cwd` and every descriptor are links,
/// and each is read the same way:
/// a refused or missing link names no path and keeps nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathOneLinkNames(link: string, store: TheStoreThePathIsIn): string | undefined
/// ```
fn one_link_path_names(
    link: &Path,
    store: &TheStoreThePathIsIn,
) -> Option<PathBuf> {
    // What: the link's target, or nothing when the link is gone or this run may not read it.
    // Why: a refused record is no evidence about what the process is using.
    let target: PathBuf = fs::read_link(link).ok()?;
    return a_path_in_the_store(&target, store);
}

/// What:
/// The paths inside the store that one path names,
/// in the spelling this account uses,
/// or nothing when it lies outside the store.
/// Why:
/// The deletion sites name version directories in the account's spelling,
/// and a path in the kernel's spelling is translated before it is answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aPathInTheStore(named: string, store: TheStoreThePathIsIn): string | undefined {
///   if (named.startsWith(store.asTheKernelReportsIt)) return store.aPathOfThisStore(named);
///   if (named.startsWith(store.asTheAccountSpellsIt)) return named;
///   return undefined;
/// }
/// ```
fn a_path_in_the_store(
    named: &Path,
    store: &TheStoreThePathIsIn,
) -> Option<PathBuf> {
    if named.starts_with(&store.as_the_kernel_reports_it) {
        return store.a_path_of_this_store(named);
    }
    if named.starts_with(&store.as_the_account_spells_it) {
        return Some(named.to_path_buf());
    }
    return None;
}

/// What:
/// The paths the descriptors of a process name inside the store.
/// Why:
/// A program that opened a file in a version directory and went on is using it without standing there,
/// so its descriptor table is the only place that file shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsTheDescriptorsName(table: string, store: TheStoreThePathIsIn): string[] {
///   let descriptors = [];
///   try { descriptors = readdirSync(table); } catch { return []; }
///   return descriptors.flatMap((name) => { const target = tryReadlink(join(table, name)); return target ? asStorePath(target) : []; });
/// }
/// ```
fn paths_the_descriptors_name(
    table: &Path,
    store: &TheStoreThePathIsIn,
) -> Vec<PathBuf> {
    // What: the paths of this process's descriptors that lie inside the store.
    // Why: every descriptor is a symbolic link to the file it names.
    let mut held: Vec<PathBuf> = Vec::new();
    // What: the process's descriptors, or nothing when the folder is gone or refused.
    // Why: a refused or missing descriptor table is no evidence and keeps nothing.
    let descriptors = match fs::read_dir(table) {
        Ok(found) => found,
        Err(_) => return held,
    };
    for listed in descriptors.flatten() {
        if let Some(path) = one_link_path_names(&listed.path(), store) {
            held.push(path);
        }
    }
    return held;
}

/// What:
/// The paths the map table of a process names inside the store.
/// Why:
/// A library a version installed is mapped without a descriptor naming it once its loader closed one,
/// and the mapped file is read from for as long as the program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsTheMapsName(maps: string, store: TheStoreThePathIsIn): string[] {
///   let text = '';
///   try { text = readFileSync(maps, 'utf8'); } catch { return []; }
///   return text.split('\n').flatMap((line) => {
///     const named = thePathAMappedLineNames(line);
///     if (named === undefined) return [];
///     const path = asStorePath(withoutTheDeletedSuffix(named));
///     return path === undefined ? [] : [path];
///   });
/// }
/// ```
fn paths_the_maps_name(
    maps: &Path,
    store: &TheStoreThePathIsIn,
) -> Vec<PathBuf> {
    // What: the paths mapped from inside the store.
    // Why: every mapped range may name a file that is read while the program runs.
    let mut held: Vec<PathBuf> = Vec::new();
    // What: the map table as text, or nothing when it is gone or refused.
    // Why: a refused or missing map table is no evidence and keeps nothing.
    let text: String = match fs::read_to_string(maps) {
        Ok(found) => found,
        Err(_) => return held,
    };
    for line in text.lines() {
        // What: the path this one line names, or nothing for a range nothing was mapped from.
        // Why: an anonymous range names no file, and nothing it says is a path.
        let Some(named) = the_path_a_mapped_line_names(line) else {
            continue;
        };
        // What: that path without the kernel's suffix for an already unlinked file.
        // Why: a program that mapped a file a version no longer holds still stands on that version's directory.
        let without_deleted: &Path = without_the_deleted_suffix(named);
        if let Some(path) = a_path_in_the_store(without_deleted, store) {
            held.push(path);
        }
    }
    return held;
}

/// What:
/// Whether one process table entry belongs to `account`.
/// Why:
/// A process of another account is not this pass's to keep:
/// its record is refused to this account by design,
/// and reading it as a process that may hold a version would keep every version of the machine.
/// An entry whose owner cannot be read is no process of this account's either.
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

/// What:
/// The user number of this account,
/// read from this process's own `/proc/self` entry.
/// Why:
/// The kernel's table reports each process's owner,
/// and this process's own entry is the one number this account may always read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisAccountsNumber(): number | undefined {
///   const own = statSync('/proc/self');
///   return own.uid;
/// }
/// ```
fn this_accounts_number() -> Option<u32> {
    // What: this process's own `/proc/self` metadata, or nothing when it cannot be read.
    // Why: without the account number no process entry can be told from another account's.
    let own = fs::metadata("/proc/self").ok()?;
    return Some(own.uid());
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
/// A test that names the evidence a pass uses must put the real table's answer back even when an assertion fails.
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
/// A control names the evidence directly so its verdict cannot depend on this machine's processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatAControlNamed(): WhatTheRunningProcessesHold | undefined { return theForcedScan; }
/// ```
#[cfg(test)]
fn what_a_control_named() -> Option<WhatTheRunningProcessesHold> {
    return THE_FORCED_SCAN.with(|held| return held.borrow().clone());
}
