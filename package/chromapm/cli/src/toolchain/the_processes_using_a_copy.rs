//! What:
//! The running processes of this account that execute or map a Path,
//! read once from the account's process table for the removals an install makes.
//! Why:
//! Removing a managed tool copy that a running process executes or maps unlinks the file under it,
//! so a child started through `process.execPath` fails with ENOENT.
//! The owner wants the managed copies removed,
//! so this read only postpones a removal:
//! a copy whose path one of these processes names is kept now and a later install removes it once none does.
//! Only processes of this account are read:
//! another account's record is refused to this account by design.
//! A process whose record cannot be read is skipped and named in one line,
//! because a process table entry this run could not read is not evidence either way.
//! The table is `/proc` in a released build,
//! the folder `CHROMAPM_TEST_PROCESS_TABLE` names in a build made for controls,
//! and the folder a control of this crate's own arms for its thread in a unit test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-processes-using-a-copy.ts
//! export function processesUsingCopies(): ProcessesUsingCopies;
//! export function theLineAboutProcessesThisRunCannotRead(scan: ProcessesUsingCopies): string | undefined;
//! export class ProcessesUsingCopies {
//!   countHolding(copy: string): number;
//!   unreadablePids(): number[];
//!   tableProblem(): string | undefined;
//! }
//! ```

/// Imports the singular and plural noun pair a count is printed with.
use super::counted_nouns::counted;
/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Imports the account number this process runs as,
/// which is the number every entry of this account's process table carries.
/// Why:
/// Only this account's processes are this scan's to judge,
/// and the number comes from the operating system rather than from a typed or environment-held value.
use rustix::process::geteuid;
/// Imports the sorted collection the unreadable process numbers are gathered in,
/// so the line that names them does not depend on the order the kernel lists its table in.
use std::collections::BTreeSet;
/// Imports `fs` from `std`,
/// whose calls list the process table and read one process's two records.
use std::fs;
/// Imports `ErrorKind` from `std::io`,
/// which tells a process that ended apart from one this run could not read.
use std::io::ErrorKind;
/// Imports the owning user number of a table entry,
/// which decides which processes belong to this account.
use std::os::unix::fs::MetadataExt;
/// Imports what this file uses from `std::path`:
/// the borrowed copy a question names,
/// and the owned paths its answer holds.
use std::path::{
    Path,
    PathBuf,
};

/// The text the kernel appends to a path whose file has already been unlinked.
/// Why:
/// A process that mapped a file the copy no longer holds still names the copy's path with this suffix,
/// so the suffix is dropped before the two paths are compared.
const THE_DELETED_SUFFIX: &str = " (deleted)";

/// What:
/// The processes of this account this scan could read,
/// each with every path it executes or maps,
/// and the process numbers and table failure it could not read.
/// Why:
/// One read of the table answers the question for every copy an install would remove,
/// and the process paths stay so each copy is counted by the processes holding it rather than by its paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessesUsingCopies = { processes: string[][]; unreadablePids: number[]; tableProblem?: [string, string] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(in crate::toolchain) struct ProcessesUsingCopies {
    /// One entry per process this scan read,
    /// holding each path that process executes or maps.
    processes: Vec<Vec<PathBuf>>,
    /// The process numbers of this account whose record this run could not read,
    /// sorted.
    unreadable_pids: Vec<u32>,
    /// The process table's path and the file system's own words when the table could not be listed at all.
    table_problem: Option<(PathBuf, String)>,
}

/// The methods of `ProcessesUsingCopies`.
impl ProcessesUsingCopies {
    /// What:
    /// Reads this account's processes from the process table this run may read.
    /// Why:
    /// Every removal that can unlink a managed copy asks here once before it decides what goes,
    /// and a unit test names a table of its own so no control reads the workstation's processes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read(): ProcessesUsingCopies
    /// ```
    pub(in crate::toolchain) fn read() -> ProcessesUsingCopies {
        // What: the folder this run reads as the process table,
        // or nothing when this build and platform have no table to read.
        // Why:
        // A released build reads the folder the machine's kernel exposes, and a unit test reads only the folder
        // its own thread armed, never the workstation's `/proc`.
        let Some(table) = the_table_to_read() else {
            return ProcessesUsingCopies::default();
        };
        #[cfg(test)]
        super::the_calls_a_run_makes::one_process_table_read();
        return Self::from_table(&table);
    }

    /// What:
    /// Reads the processes in the table at `table`.
    /// Why:
    /// One function reads the entries and one shape holds the answer,
    /// so the release path and a control's own table are judged by the same code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private static fromTable(table: string): ProcessesUsingCopies
    /// ```
    fn from_table(table: &Path) -> ProcessesUsingCopies {
        // What: the entries of the table, or the folder's refusal.
        // Why:
        // A table that cannot be listed says nothing about any process, so the scan answers with no process and names
        // the table it could not read.
        let entries = match fs::read_dir(table) {
            Ok(found) => found,
            Err(error) => {
                return ProcessesUsingCopies {
                    processes: Vec::new(),
                    unreadable_pids: Vec::new(),
                    table_problem: Some((table.to_path_buf(), error.to_string())),
                };
            }
        };
        // What: this process's account number, which every entry of this account's processes carries.
        // Why:
        // Another account's process is not one this scan waits for, and its record is refused to this account by
        // design.
        let account: u32 = geteuid().as_raw();
        // What: the processes this scan could read and the numbers it could not.
        // Why:
        // Both are filled by the one walk below and returned together, so no caller reads the table twice.
        let mut processes: Vec<Vec<PathBuf>> = Vec::new();
        let mut unreadable_pids: BTreeSet<u32> = BTreeSet::new();
        for entry in entries.flatten() {
            // What: the process number the entry's name is.
            // Why:
            // The table holds files of its own beside the numbers, and only the numeric entries are processes.
            let pid: u32 = match entry.file_name().to_str().and_then(|name| {
                return name.parse::<u32>().ok();
            }) {
                Some(number) => number,
                None => continue,
            };
            // What: whether the entry belongs to this account.
            // Why:
            // Another account's entry is skipped, and one whose owner cannot be read is no process of this account's.
            if !belongs_to_this_account(&entry.path(), account) {
                continue;
            }
            // What: the paths this process executes or maps, or why its record could not be read.
            // Why:
            // One process's whole record is read before any copy is counted against it,
            // so a process whose executable and map table name one copy is counted once.
            match what_the_process_names(&entry.path()) {
                WhatAProcessNames::Ended => continue,
                WhatAProcessNames::Unreadable => {
                    unreadable_pids.insert(pid);
                }
                WhatAProcessNames::Names {
                    paths,
                } => processes.push(paths),
            }
        }
        return ProcessesUsingCopies {
            processes,
            unreadable_pids: unreadable_pids.into_iter().collect(),
            table_problem: None,
        };
    }

    /// What:
    /// How many processes of this account execute or map `copy`,
    /// or a file or folder inside it.
    /// Why:
    /// A copy whose path one of them names is kept,
    /// and the line that keeps it names how many processes still use it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// countHolding(copy: string): number {
    ///   const resolved = realpathSync(copy)
    ///   return this.processes.filter((paths) => paths.some((path) => path === copy || path.startsWith(resolved + '/'))).length
    /// }
    /// ```
    pub(in crate::toolchain) fn count_holding(
        &self,
        copy: &Path,
    ) -> usize {
        // What: the copy's path in the form the kernel reports paths in, when the file system can resolve it.
        // Why:
        // A process's record reports the resolved path, and a scope reached through a symbolic link spells the copy
        // another way, so both spellings are compared.
        let resolved: Option<PathBuf> = fs::canonicalize(copy).ok();
        let mut count: usize = 0;
        for paths in &self.processes {
            let holds: bool = paths.iter().any(|path| {
                return path.starts_with(copy)
                    || resolved
                        .as_ref()
                        .is_some_and(|resolved_path| return path.starts_with(resolved_path));
            });
            if holds {
                count += 1;
            }
        }
        return count;
    }

    /// What:
    /// The process numbers of this account whose record this run could not read.
    /// Why:
    /// The line about them names which processes were skipped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unreadablePids(): number[] { return this.unreadablePids }
    /// ```
    pub(in crate::toolchain) fn unreadable_pids(&self) -> &[u32] {
        return &self.unreadable_pids;
    }

    /// What:
    /// The process table's path and the file system's own words when the table could not be listed.
    /// Why:
    /// The line about unreadable records names the table this run could not list,
    /// which is a different failure from one process's record being refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tableProblem(): [string, string] | undefined { return this.tableProblem }
    /// ```
    pub(in crate::toolchain) fn table_problem(&self) -> Option<(&Path, &str)> {
        return self
            .table_problem
            .as_ref()
            .map(|(path, why)| return (path.as_path(), why.as_str()));
    }
}

/// What:
/// One process's record,
/// as this scan reads its executable and its map table.
/// Why:
/// A process that ended while this run read it holds nothing any more,
/// one whose record was refused is skipped and named,
/// and one whose record was read names the paths it executes or maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatAProcessNames = 'ended' | 'unreadable' | { paths: string[] };
/// ```
enum WhatAProcessNames {
    /// The process ended while this run read it,
    /// so nothing it held is held any more.
    Ended,
    /// One of its two records could not be read,
    /// so this run skipped the process.
    Unreadable,
    /// The paths of its executable and map table.
    Names {
        /// Every path the process executes or maps,
        /// with the kernel's suffix for an unlinked file removed.
        paths: Vec<PathBuf>,
    },
}

/// What:
/// The paths one process executes or maps,
/// read from its `exe` link and its `maps` table.
/// Why:
/// Those are the two ways a program keeps a managed copy in use while it runs:
/// the program it executes and the files it mapped into memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheProcessNames(process: string): WhatAProcessNames
/// ```
fn what_the_process_names(process: &Path) -> WhatAProcessNames {
    // What: the program this process executes, as the kernel reports its resolved path.
    // Why:
    // A running program holds the executable it was started from even when no descriptor names it.
    let executable: PathBuf = match fs::read_link(process.join("exe")) {
        Ok(target) => without_the_deleted_suffix(&target).to_path_buf(),
        // What: the entry is not there, which is the kernel's answer for a process that ended.
        // Why: nothing of a process that ended is held any more.
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return WhatAProcessNames::Ended;
        }
        // What: the entry is there and this account may not read it.
        // Why: a refused read is skipped and named rather than taken as evidence that nothing is held.
        Err(_) => return WhatAProcessNames::Unreadable,
    };
    // What: this process's map table as text.
    // Why:
    // A mapped library or program is in use without a descriptor naming it,
    // and the kernel reports each mapped path on its own line of this table.
    let maps: String = match fs::read_to_string(process.join("maps")) {
        Ok(text) => text,
        // What: the entry is not there, which is the kernel's answer for a process that ended.
        // Why: the process went between the two reads, so nothing of its is held any more.
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return WhatAProcessNames::Ended;
        }
        // What: the map table is there and this account may not read it.
        // Why: the process is skipped and named rather than judged on half its record.
        Err(_) => return WhatAProcessNames::Unreadable,
    };
    let mut paths: Vec<PathBuf> = vec![executable];
    for line in maps.lines() {
        // What: the path this line of the map table names, or nothing for a range nothing was mapped from.
        // Why:
        // An anonymous range such as the program's own heap names no file, and a path this scan cares about is
        // absolute.
        let Some(named) = the_path_a_mapped_line_names(line) else {
            continue;
        };
        paths.push(without_the_deleted_suffix(named).to_path_buf());
    }
    return WhatAProcessNames::Names {
        paths,
    };
}

/// What:
/// The path one line of a process's map table names,
/// or nothing when the line names no file.
/// Why:
/// The kernel writes five fields and then the mapped path,
/// which is the rest of the line and may hold spaces of its own,
/// so the five fields are counted and the rest is taken whole.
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
    let rest: &str = line.splitn(6, ' ').nth(5)?.trim();
    // What: whether that text is a path at all.
    // Why: a range nothing was mapped from names `[heap]` or nothing, and a path this tool cares about is absolute.
    if !rest.starts_with('/') {
        return None;
    }
    return Some(Path::new(rest));
}

/// What:
/// The path a record names,
/// without the text the kernel appends to a target whose file is already unlinked.
/// Why:
/// A process that mapped a file the copy no longer holds still names the copy's path with this suffix,
/// so the suffix must not decide whether the path lies inside the copy.
/// A target that is not text is used as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTheDeletedSuffix(target: string): string {
///   return target.endsWith(' (deleted)') ? target.slice(0, -' (deleted)'.length) : target
/// }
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
/// Whether one process table entry belongs to `account`.
/// Why:
/// A process of another account is not this scan's to judge,
/// and its record is refused to this account by design.
/// An entry whose owner cannot be read is no process of this account's either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function belongsToThisAccount(entry: string, account: number): boolean {
///   const stat = statSync(entry, { throwIfNoEntry: false })
///   return stat !== undefined && stat.uid === account
/// }
/// ```
fn belongs_to_this_account(
    entry: &Path,
    account: u32,
) -> bool {
    let theirs = match fs::metadata(entry) {
        Ok(found) => found,
        Err(_) => return false,
    };
    return theirs.uid() == account;
}

/// What:
/// The line one run says when a process of this account could not be read,
/// and nothing when every process it looked at was read.
/// Why:
/// The scan skips such a process,
/// and a skip nobody is told about reads as a run that saw no process using a copy;
/// the line names each process number and the table when the table itself could not be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineAboutProcessesThisRunCannotRead(scan: ProcessesUsingCopies): string | undefined
/// ```
pub(in crate::toolchain) fn the_line_about_processes_this_run_cannot_read(
    scan: &ProcessesUsingCopies
) -> Option<String> {
    let mut reasons: Vec<String> = Vec::new();
    if !scan.unreadable_pids().is_empty() {
        let numbers: Vec<String> = scan
            .unreadable_pids()
            .iter()
            .map(|pid| return pid.to_string())
            .collect();
        reasons.push(format!(
            "could not read the process table record of {} ({}), so {} skipped when checking whether a managed \
             copy is still in use",
            counted(scan.unreadable_pids().len(), "process", "processes"),
            numbers.join(", "),
            if scan.unreadable_pids().len() == 1 {
                "it was"
            } else {
                "they were"
            }
        ));
    }
    if let Some((table, why)) = scan.table_problem() {
        reasons.push(format!(
            "could not list the process table {}: {why}",
            shown_in_a_sentence(table)
        ));
    }
    if reasons.is_empty() {
        return None;
    }
    return Some(format!(
        "{}; a later install checks again",
        reasons.join("; ")
    ));
}

/// What:
/// The words a kept copy's line uses for the processes still using it.
/// Why:
/// Every removal site says how many processes hold the copy,
/// and one wording keeps the count and its noun the same everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processesStillUsingIt(count: number): string {
///   return `${counted(count, 'running process', 'running processes')} still execute or map it`
/// }
/// ```
pub(in crate::toolchain) fn processes_still_using_it(count: usize) -> String {
    if count == 1 {
        return "1 running process still executes or maps it".to_string();
    }
    return format!(
        "{} still execute or map it",
        counted(count, "running process", "running processes")
    );
}

/// What:
/// The folder a released build reads as this account's process table,
/// the folder a build made for controls takes from its variable,
/// and the folder a unit test armed for its own thread.
/// Why:
/// The released build must read the machine's own table,
/// a control of the built program names one through the crate's existing seam,
/// and a unit test reads a folder it wrote itself so no control judges the workstation's processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTableToRead(): string | undefined
/// ```
fn the_table_to_read() -> Option<PathBuf> {
    #[cfg(test)]
    {
        // What: the table this test thread armed, or nothing when a control armed none.
        // Why: a unit test that leaves its thread unarmed must still read no process of the workstation.
        return THE_TABLE_THIS_TEST_THREAD_READS.with(|table| return table.borrow().clone());
    }
    #[cfg(not(test))]
    {
        #[cfg(target_os = "linux")]
        return Some(super::the_process_table_this_run_reads::the_process_table());
        #[cfg(not(target_os = "linux"))]
        return None;
    }
}

// What:
// The process table folder a unit test armed for the thread reading now.
// Why:
// A unit test writes a table of fake process entries in its own disposable folder,
// and each thread keeps its own answer so concurrent tests never judge another's table.
#[cfg(test)]
thread_local! {
    // The folder the current test thread reads as the process table.
    static THE_TABLE_THIS_TEST_THREAD_READS: std::cell::RefCell<Option<PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
/// Arms a process table folder for this test thread until the guard drops.
/// Why:
/// A test that drives an install cleanup writes its own table of processes,
/// and the cleanup reads that table instead of the workstation's.
#[cfg(test)]
pub(in crate::toolchain) fn read_the_process_table_as(
    table: &Path
) -> AProcessTableGuardForThisTestThread {
    THE_TABLE_THIS_TEST_THREAD_READS.with(|held| {
        *held.borrow_mut() = Some(table.to_path_buf());
    });
    return AProcessTableGuardForThisTestThread;
}

/// What:
/// Clears the process table folder this test thread armed.
/// Why:
/// The next test on this thread reads no table unless it arms one itself.
#[cfg(test)]
pub(in crate::toolchain) struct AProcessTableGuardForThisTestThread;

/// Clears the armed table when the guard leaves.
#[cfg(test)]
impl Drop for AProcessTableGuardForThisTestThread {
    /// Puts this thread's unarmed state back.
    fn drop(&mut self) {
        THE_TABLE_THIS_TEST_THREAD_READS.with(|held| {
            *held.borrow_mut() = None;
        });
    }
}
