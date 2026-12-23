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
//! The owner decided on 2026-12-23 that the check follows readable evidence rather than program identity:
//! no program list,
//! name,
//! command name or class of program decides anything,
//! in either direction;
//! a process keeps a copy only when a readable record shows it uses the copy,
//! and a process that hides what it runs is evidence of nothing and keeps nothing,
//! whoever it is.
//! A version is kept when the program a process runs,
//! the folder it stands in,
//! a file it holds open,
//! or a file it mapped lies inside it,
//! or a held file lock is on a file inside it,
//! or the process's command line names a path in it.
//! Those records are read once for the whole pass,
//! before anything is deleted,
//! because a kernel answers no reverse question from a directory to the processes holding it.
//! Only this account's processes are read:
//! another account's files are not this pass's to keep,
//! and its `/proc` entries are refused to this account by design.
//! Safety for a program whose file is removed comes from the removal:
//! the store renames a copy aside before unlinking it,
//! and the kernel keeps an open or mapped file alive until its last user closes or unmaps it.
//!
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what-the-running-processes-hold.ts
//! export type WhatTheRunningProcessesHold = {
//!   pathsAProcessHolds: string[];
//!   heldLocks: HeldLock[];
//!   keepsEveryCopy: boolean;
//! };
//! export function whatTheRunningProcessesHold(toolchainRoot: string): WhatTheRunningProcessesHold;
//! // whatTheRunningProcessesHold(root).keeps(join(root, 'cargo', 'fd-find', '10.2.0')) // boolean
//! ```

/// The answer one read gives,
/// and the one question a version directory asks of it.
mod one_version_directories_answer;
/// The paths a process's command line names,
/// which is readable evidence even when the process hides its other records.
mod the_command_line_a_process_names;
/// The file locks the kernel reports as held,
/// and whether one is held on a file inside a version directory.
mod the_held_locks;
/// The path one line of a process's map table names,
/// and that path without the kernel's suffix for a file already unlinked.
mod the_path_a_map_line_names;
/// The store in the two spellings a path inside it can have,
/// which is what the kernel's resolved paths are compared against.
mod the_store_the_path_is_in;
/// The read of this account's own processes,
/// and what each process's readable records show about the version directories it is using.
mod the_walk_over_the_process_table;

/// Re-exports the answer a version directory is judged by.
pub(in crate::toolchain) use self::one_version_directories_answer::WhatTheRunningProcessesHold;
/// Re-exports the read of this account's processes,
/// which a pass makes once and hands to every deletion site.
pub(in crate::toolchain) use self::the_walk_over_the_process_table::what_the_running_processes_hold;
/// Re-exports the answer a control names instead of this machine's process table,
/// the answer of a scan that holds nothing,
/// and the guard that arms the answer,
/// which the controls of a version a running process holds drive a pass through.
#[cfg(test)]
pub(in crate::toolchain) use self::{
    one_version_directories_answer::a_scan_a_control_named,
    one_version_directories_answer::a_scan_that_holds_nothing,
    the_held_locks::a_lock_on,
    the_walk_over_the_process_table::read_the_table_as,
};
