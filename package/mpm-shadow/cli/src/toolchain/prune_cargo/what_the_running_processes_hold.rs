//! What:
//! The one read of this account's own processes that a cleanup pass makes,
//! and the one answer it gives about a version directory:
//! whether a process holds it,
//! which keeps it.
//! Why:
//! A pass that deletes a version directory unlinks the files a running program is reading,
//! so a build in progress fails and a working tool is gone.
//! Issue 6381 records that loss,
//! reproduced by script on a disposable home and store,
//! and beside it a sighting of 2026-11-13:
//! 38 processes of this account running wrapper programs the store no longer held.
//! The owner read the rule on 2026-11-29 as fact:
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
//! A process that ended while the table was being read holds nothing any more,
//! so it is skipped.
//!
//! A process that hides what it runs is the other half.
//! A program can stop every other reader of its `/proc` entries
//! (`PR_SET_DUMPABLE` 0 makes `/proc/<pid>/exe`,
//! `cwd` and `fd` unreadable to the account that owns the process),
//! and such a process is exactly the one this rule must not lose.
//! Nothing describes what it holds,
//! so the two times the machine records decide it:
//! when that process started,
//! and when the version directory was born.
//! A version born after the process started may go,
//! which is the gap the owner accepted
//! (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 18 to 20:
//! "Age rule,
//! gap accepted"),
//! and a version the process may have opened afterwards stays.
//! A version whose birth cannot be read stays as well,
//! and a process whose start cannot be read keeps every version it might hold,
//! because a record this run cannot read is not a process that started earlier.
//!
//! Both times are read from the kernel and turned into each other by the boot moment `/proc/stat` records
//! (`btime`):
//! the process's start is counted in clock ticks since the boot
//! (`/proc/<pid>/stat`,
//! field 22),
//! and the version directory's birth is a time of the wall clock
//! (`statx(2)`'s `STATX_BTIME`).
//! The ticks one second holds are read from this process's own auxiliary vector
//! (`getauxval(3)`,
//! `AT_CLKTCK`),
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

/// The answer one read gives,
/// and the one question a version directory asks of it.
mod one_version_directories_answer;
/// The facts this machine states about itself,
/// which the comparison of two times is made of.
mod the_machines_own_answers;
/// The path one line of a process's map table names,
/// and that path without the kernel's suffix for a file already unlinked.
mod the_path_a_map_line_names;
/// The store in the two spellings a path inside it can have,
/// which is what the kernel's resolved paths are compared against.
mod the_store_the_path_is_in;
/// The read of this account's own processes,
/// and what each process shows about the version directories it is using.
mod the_walk_over_the_process_table;

/// Re-exports the answer a version directory is judged by.
pub(in crate::toolchain) use self::one_version_directories_answer::WhatTheRunningProcessesHold;
/// Re-exports the read of this account's processes,
/// which a pass makes once and hands to every deletion site.
pub(in crate::toolchain) use self::the_walk_over_the_process_table::what_the_running_processes_hold;
/// Re-exports the answer a control names instead of this machine's process table,
/// the answer of a scan that holds nothing,
/// the whole second the comparison's two readings are truncated to,
/// the machine's own boot moment,
/// and the guard that arms the answer,
/// which the controls of a version a running process holds drive a pass through.
#[cfg(test)]
pub(in crate::toolchain) use self::{
    one_version_directories_answer::THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN,
    one_version_directories_answer::a_scan_a_control_named,
    one_version_directories_answer::a_scan_that_holds_nothing,
    the_machines_own_answers::the_boot_moment,
    the_walk_over_the_process_table::read_the_table_as,
};
