//! What:
//!  The programs that led to this command and the programs this command started,
//!  as the kernel records their parents.
//! Why:
//!  A command line that names a path in a worktree is what keeps the worktree for a program that hides its working folder.
//!  The shell,
//!  `timeout`,
//!  `unshare` or `sudo` that was given the path in order to start the removal names it for that reason,
//!  and so does a program the removal's own process started to do part of its work,
//!  so neither is a program working there.
//!  The parents are all this asks:
//!  no program's name or kind decides anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const leading = theProgramsThatLedTo(procRoot, process.pid);
//! isPartOfThisCommand(procRoot, leading, process.pid, candidate);
//! ```

/// Import the walk from one process to the first one.
/// What:
///     `walk_the_ancestors_of` follows the parent the kernel records,
/// one process at a time,
///     and refuses when a parent ended,
/// or its number passed to another process,
/// while it was read.
///     `AProcessRecordReader` is the value that reads one process record below a `proc` folder.
/// Why:
///     This file needs the same proof a forced removal asks of its caller's parents,
/// so it uses the same walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AProcessRecordReader, walkTheAncestorsOf } from '../removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/caller_chain_walk';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::{
    AProcessRecordReader,
    walk_the_ancestors_of,
};
/// Import the record of one process and the three answers its read gives.
/// What:
///     `ProcessRecord` holds a process's number,
/// parent and start time from `/proc/<pid>/stat`,
///     `ReadOutcome` is that record,
/// "gone" or "refused",
///     and `read_process_record` makes the read.
/// Why:
///     A process number alone can pass to another process,
/// so every comparison here is of number and start time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readProcessRecord, type ProcessRecord } from '../removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/process_session_record';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
/// Import the type of a path that is borrowed.
/// What:
///     `std` is Rust's standard library,
/// and `Path` is a file path read without owning its bytes
///     (its sibling `PathBuf` owns them).
/// Why:
///     The `proc` folder is only looked at here,
/// never kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::Path;

/// What:
///  The number of the first process of a process table.
/// Why:
///  The walk ends before it,
///  and it leads to every command whose chain of parents reaches it.
const THE_FIRST_PROCESS: i32 = 1;

/// What:
///  This command's own process and every program that led to it.
///  `Option<ProcessRecord>` is a record or `None` (nothing),
///  and `Vec` is a growable array.
/// Why:
///  The walk over the process table asks one question of each hidden program that names the worktree,
///  and the parents are read once for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThisCommand = { own?: ProcessRecord; leading: ProcessRecord[]; fromTheFirstProcess: boolean };
/// ```
pub(super) struct ThisCommand {
    /// This command's own record,
    /// or nothing when it could not be read.
    own: Option<ProcessRecord>,
    /// The programs that led here,
    /// nearest first,
    /// and none when any step of the walk could not be proved.
    leading: Vec<ProcessRecord>,
    /// Whether the chain ends at the first process of the table.
    from_the_first_process: bool,
}

/// What:
///  The record below `proc_root` of the process `pid`,
///  or `None` when it is gone or refused.
/// Why:
///  Both answers mean the same here:
///  nothing is proved about that number,
///  so nothing is discounted for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordOf(procRoot, pid) // ProcessRecord | undefined
/// ```
fn record_of(
    proc_root: &Path,
    pid: u32,
) -> Option<ProcessRecord> {
    // What: `i32::try_from` turns the unsigned number into the signed one the record reader takes, and `.ok()?`
    //       leaves with `None` when it does not fit.
    // Why:  the kernel's numbers fit, and a number that does not names no process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = pid;
    // ```
    let number: i32 = i32::try_from(pid).ok()?;
    // What: `match` on the three answers, keeping the record of the first one only.
    // Why:  a gone process and a refused read prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = readProcessRecord(procRoot, number); return read.kind === 'found' ? read.record : undefined;
    // ```
    return match read_process_record(proc_root, number) {
        ReadOutcome::Found(record) => Some(record),
        ReadOutcome::Gone => None,
        ReadOutcome::Blind {
            ..
        } => None,
    };
}

/// What:
///  Every ancestor of `start`,
///  nearest first,
///  or nothing when a step could not be proved.
/// Why:
///  A parent that ended,
///  or whose number passed to another process,
///  leaves no ancestor known,
///  and an unknown ancestor keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ancestorsOf(procRoot, start) // ProcessRecord[], empty on any refusal
/// ```
fn ancestors_of(
    proc_root: &Path,
    start: &ProcessRecord,
) -> Vec<ProcessRecord> {
    // What: `&AProcessRecordReader { .. }` lends the walk a value that reads below `proc_root`, and
    //       `.unwrap_or_default()` turns a refusal into the empty list.
    // Why:  every refusal means the same: no ancestor is proved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return walkTheAncestorsOf(reader, start); } catch { return []; }
    // ```
    return walk_the_ancestors_of(
        &AProcessRecordReader {
            records_root: proc_root,
        },
        start,
        None,
    )
    .unwrap_or_default();
}

/// What:
///  The programs that led to the command whose number is `own`.
/// Why:
///  They named the worktree to have it removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theProgramsThatLedTo(procRoot, process.pid)
/// ```
pub(super) fn the_programs_that_led_to(
    proc_root: &Path,
    own: u32,
) -> ThisCommand {
    // What: `let Some(..) = .. else` takes the record out, or returns early when there is none.
    // Why:  a command that cannot read its own record proves no parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!record) return { leading: [], fromTheFirstProcess: false };
    // ```
    let Some(record) = record_of(proc_root, own) else {
        return ThisCommand {
            own: None,
            leading: Vec::new(),
            from_the_first_process: false,
        };
    };
    // The `&` lends the record to the walk.
    let leading: Vec<ProcessRecord> = ancestors_of(proc_root, &record);
    // What: `.last()` is the farthest ancestor if any, `.unwrap_or(&record)` falls back to this command.
    // Why:  the walk stops before the first process, so its place is read from the last record's parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const top = leading.at(-1) ?? record;
    // ```
    let top: &ProcessRecord = leading.last().unwrap_or(&record);
    let from_the_first_process: bool = top.parent == THE_FIRST_PROCESS;
    return ThisCommand {
        own: Some(record),
        leading,
        from_the_first_process,
    };
}

/// What:
///  Whether `candidate`,
///  a record read before its command line was,
///  led to this command or was started by it.
/// Why:
///  Number and start time together name one process,
///  so a number that passed to another process matches neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isPartOfThisCommand(procRoot, thisCommand, candidate)
/// ```
fn is_part_of_this_command(
    proc_root: &Path,
    command: &ThisCommand,
    candidate: &ProcessRecord,
) -> bool {
    if command.from_the_first_process && candidate.pid == THE_FIRST_PROCESS {
        return true;
    }
    for one in command.leading.iter() {
        if one.pid == candidate.pid && one.started == candidate.started {
            return true;
        }
    }
    // What: `.as_ref()` borrows what the `Option` holds instead of taking it out.
    // Why:  without this command's own record nothing is proved to be started by it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = command.own; if (!own) return false;
    // ```
    let Some(own) = command.own.as_ref() else {
        return false;
    };
    for one in ancestors_of(proc_root, candidate) {
        if one.pid == own.pid && one.started == own.started {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether the process `pid` names what `names_it` finds only as a part of this command.
///  `impl Fn() -> bool` is a function passed in:
///  it reads the process's command line again.
/// Why:
///  The record is read before that read and again after it,
///  so the words discounted are words of the very process whose parents were followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesItAsPartOfThisCommand(procRoot, command, pid, () => commandLineNamesPathIn(entry, root))
/// ```
pub(super) fn names_it_as_part_of_this_command(
    proc_root: &Path,
    command: &ThisCommand,
    pid: u32,
    names_it: impl Fn() -> bool,
) -> bool {
    let Some(before) = record_of(proc_root, pid) else {
        return false;
    };
    // Both `&` arguments are lent to the question and stay here.
    if !names_it() || !is_part_of_this_command(proc_root, command, &before) {
        return false;
    }
    // What: `Some(after) = ..` again, and the two start times are compared.
    // Why:  a number that passed to another process between the reads proves nothing about that process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return recordOf(procRoot, pid)?.started === before.started;
    // ```
    let Some(after) = record_of(proc_root, pid) else {
        return false;
    };
    return after.started == before.started;
}

/// Controls of the parents stay out of the release executable.
#[cfg(test)]
#[path = "worktree_process_inside_parents_and_children_of_this_command_tests.rs"]
mod tests;
