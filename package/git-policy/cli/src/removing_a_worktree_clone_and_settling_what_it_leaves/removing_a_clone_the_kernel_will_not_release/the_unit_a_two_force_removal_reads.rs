//! What:
//!  The two halves a two-force removal reads from the command's own control-group file:
//!  the unit that file names,
//!  the control group it prints,
//!  the refusals a command the service manager started answers,
//!  when the line names none,
//!  and the read that tells the manager's own children from a command a shell started.
//! Why:
//!  Decision 6 names the requester by its own unit,
//!  and the answers record keeps one guard of it under two forces:
//!  "a command whose control group names no unit when the service manager started it"
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "Three guards stay under two forces").
//!  The record's words narrow the design's sentence,
//!  which refuses every line whose last component names no unit,
//!  and the record wins where the two differ:
//!  a command inside the gate's container reads `0::/` as its whole control-group line,
//!  which names no unit and was started by no service manager,
//!  so refusing it would refuse every forced removal the gate's controls run.
//!  What such a command loses is the unit half of the never-end set and not its removal,
//!  and the control-group line's own manager is the only evidence of who started it:
//!  a command the manager started has the manager as its parent,
//!  whose command word the kernel prints.
//!  The set's other two halves are measured from the group the same line prints,
//!  so a command no manager started whose own group could not be read is refused
//!  as well:
//!  a removal that cannot read that group cannot tell what stands above the command,
//!  and the account's manager is a process no force count ends
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "Four Low findings of the forced removal:
//!  what the session takes after a gate read,
//!  with the owner's veto open").
//!  The file's two answers are read once into `TheCommandOwnLine`,
//!  so both placements of the removal ask the same two reads,
//!  and a control states them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = theCommandOwnLine();
//! const unit = theUnitsATwoForceRemovalKeeps(slot, line.unit, theManagerStartedThisCommand('/proc', getpid()), changed);
//! const own = theCommandsOwnGroupATwoForceRemovalKeeps(slot, line.ownGroup, unit === undefined, changed);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHolderItCannotEnd;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    the_refusal_of_a_line_this_removal_cannot_read,
    the_refusal_text,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::{
    NoGroupNamesThisCommand,
    NoUnitNamesThisCommand,
    THE_LINE_LIMIT,
    THE_UNIT_ENDINGS,
    TheRequestersUnit,
    read_the_command_own_cgroup_path,
    read_the_requesters_unit,
    the_path_the_line_prints,
};
use std::path::Path;

/// The command word the account's service manager prints.
/// Why:
///  A command the manager started has the manager as its parent,
///  and `systemd` is the name the manager's own process record carries,
///  so one constant says which parent proves the manager started a command.
pub(crate) const THE_SERVICE_MANAGERS_COMMAND: &str = "systemd";

/// What:
///  Whether the service manager started one command,
///  read from the command's own recorded parent.
/// Why:
///  A manager starts a unit's task as its child,
///  so the parent's command word is the one fact that tells a removal the manager
///  started from one a shell or a harness started,
///  and the record's guard is asked only of the first kind.
///  A command that has gone,
///  or whose parent cannot be read,
///  is not one this read can prove the manager started,
///  and the guard is not asked of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theManagerStartedThisCommand(procRoot, number): boolean;
/// ```
pub(crate) fn the_manager_started_this_command(
    proc_root: &Path,
    number: i32,
) -> bool {
    let ReadOutcome::Found(own) = read_process_record(proc_root, number) else {
        return false;
    };
    let ReadOutcome::Found(parent) = read_process_record(proc_root, own.parent) else {
        return false;
    };
    // What: the manager's own command word, which is the shape a unit's own task has.
    // Why:  a unit's main process is the manager's child, and the kernel prints the manager's own name for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parent.commandWord === 'systemd') return true;
    // ```
    if parent.command.text() == THE_SERVICE_MANAGERS_COMMAND {
        return true;
    }
    return the_parent_sits_in_a_unit_s_own_group(proc_root, own.parent);
}

/// What:
///  Whether one process sits directly in a control group a unit's own line names.
/// Why:
///  A command a unit's own shell started has that shell as its parent and no manager above it,
///  and the shell sits in the unit's own control group,
///  so the parent's line is the one fact that tells that shape from a harness's:
///  this machine's own Bash tool's group is `.../app.slice/claude-code-bash`,
///  which names no unit and must not be read as one.
///  A read that fails answers false,
///  which leaves the guard where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const last = thePathTheLinePrints(readText(`${procRoot}/${parent}/cgroup`)).split('/').filter(Boolean).at(-1);
/// return THE_UNIT_ENDINGS.some((ending) => last.endsWith(ending));
/// ```
fn the_parent_sits_in_a_unit_s_own_group(
    proc_root: &Path,
    parent: i32,
) -> bool {
    let file: std::path::PathBuf = proc_root.join(parent.to_string()).join("cgroup");
    let Ok(text) =
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at(file.as_path(), THE_LINE_LIMIT)
    else {
        return false;
    };
    let Some(path) = the_path_the_line_prints(text.as_str()) else {
        return false;
    };
    let mut found_component: Option<&str> = None;
    for part in path.split('/').rev() {
        if !part.is_empty() {
            found_component = Some(part);
            break;
        }
    }
    let Some(component) = found_component else {
        return false;
    };
    for ending in THE_UNIT_ENDINGS.iter() {
        if component.ends_with(ending) {
            return true;
        }
    }
    return false;
}

/// What:
///  The unit a two-force removal spares,
///  nothing where its own line names none and no service manager started it,
///  or the sentence that stops it where the manager started it and its line names none.
/// Why:
///  The unit's tasks are the set the removal never ends,
///  and a command whose line names no unit has no set to take them from:
///  the answers record keeps that state a refusal only for a command the service manager started,
///  because a container's own `0::/` line names no unit and yet is a command the manager did not start.
///  A read that fails for another reason is the same state:
///  the set cannot be named,
///  and the manager's own child is refused by the sentence round 3 wrote,
///  which names what the read found and the command that gives a removal a unit of its own.
///  The sentence says what the removal had changed when it refused,
///  which its caller states:
///  nothing at all before the unmount,
///  and a clone out of its slot with a plan standing after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unit = theUnitsATwoForceRemovalKeeps(slot, read, managerStarted, changed);   // undefined when no unit is named
/// ```
pub(crate) fn the_units_a_two_force_removal_keeps(
    slot: &str,
    read: Result<TheRequestersUnit, NoUnitNamesThisCommand>,
    the_manager_started_it: bool,
    changed: WhatTheRemovalHasChanged,
) -> Result<Option<TheRequestersUnit>, AHolderItCannotEnd> {
    let refusal: NoUnitNamesThisCommand = match read {
        Ok(unit) => return Ok(Some(unit)),
        Err(refusal) => refusal,
    };
    if the_manager_started_it {
        return Err(AHolderItCannotEnd {
            said: the_refusal_text(slot, &refusal, changed),
        });
    }
    return Ok(None);
}

/// What:
///  The two answers one read of the command's own control-group file gives:
///  the unit its line names,
///  and the control group the line prints.
/// Why:
///  Both halves of the never-end set are measured from one file,
///  so the two answers travel together,
///  and no caller can pair the unit of one read with the group of another;
///  and the removal asks them at two placements,
///  so a control states one value rather than reaching the kernel's own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCommandOwnLine = { unit: Result<TheRequestersUnit, NoUnitNamesThisCommand>; ownGroup: Result<string, NoGroupNamesThisCommand> };
/// ```
pub(crate) struct TheCommandOwnLine {
    /// The unit the line names,
    /// or why it names none.
    pub(crate) unit: Result<TheRequestersUnit, NoUnitNamesThisCommand>,
    /// The control group the line prints,
    /// or why it printed no path.
    pub(crate) own_group: Result<String, NoGroupNamesThisCommand>,
}

/// What:
///  Both answers of this process's own control-group file,
///  read once.
/// Why:
///  One value says where the removal's two reads come from,
///  so a placement asks neither read on its own and a control states both.
///  The reads are the kernel's own texts,
///  and nothing here decides what they mean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = { unit: readTheRequestersUnit(), ownGroup: readTheCommandOwnCgroupPath() };
/// ```
pub(crate) fn the_command_own_line() -> TheCommandOwnLine {
    // What: `TheCommandOwnLine` is one value holding the two answers of the command's own file,
    //       each of which is itself a `Result` that may carry a refusal.
    // Why:  one call answers both halves, so a placement asks the kernel twice in one place and a control
    //  states one value in place of the machine's own file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { unit: readTheRequestersUnit(), ownGroup: readTheCommandOwnCgroupPath() };
    // ```
    return TheCommandOwnLine {
        unit: read_the_requesters_unit(),
        own_group: read_the_command_own_cgroup_path(),
    };
}

/// What:
///  The control group a two-force removal spares,
///  nothing where a unit was named and this read failed as well,
///  or the sentence that stops it,
///  where no unit was named and the group could not be read.
/// Why:
///  The own-group half spares the group the command's line prints,
///  and the above-the-unit half measures every other group against it,
///  so a set built with neither a unit nor an own group spares the manager and
///  every slice above the command by nothing at all;
///  the README promises a person that no force count ends those
///  (`README.md`,
///  "Commands",
///  the paragraph on `git worktree remove --force --force`),
///  and the answer under "Four Low findings of the forced removal" refuses the whole act instead.
///  A unit that was named is the half the above-the-unit test measures from,
///  and its own group holds every group below it,
///  so a failed own-group read beside a unit costs no half and stops nothing.
///  Both placements call this one function,
///  so the check is written once:
///  the arm before the unmount states `NothingYet`,
///  and the act after the plan states the clone has left its slot
///  and the plan stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const own = theCommandsOwnGroupATwoForceRemovalKeeps(slot, read, noUnitIsNamed, changed);   // throws AHolderItCannotEnd
/// ```
pub(crate) fn the_commands_own_group_a_two_force_removal_keeps(
    slot: &str,
    read: Result<String, NoGroupNamesThisCommand>,
    no_unit_is_named: bool,
    changed: WhatTheRemovalHasChanged,
) -> Result<Option<String>, AHolderItCannotEnd> {
    // What: the group the read answered, or the refusal it answered, taken apart once so the two questions below
    //       read one value.
    // Why:  a read that succeeded is the group the set spares and measures from, and nothing else in this function
    //  has anything to decide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = read;
    // if (!(answered instanceof Error)) return answered;
    // ```
    let refusal: NoGroupNamesThisCommand = match read {
        // What: the group itself, wrapped so the caller can tell "read" from "the read failed".
        // Why:  a group the line printed is the set's own-group half and needs no further question.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return group;
        // ```
        Ok(group) => return Ok(Some(group)),
        // What: the refusal, kept rather than discarded.
        // Why:  the sentence below is built from what the kernel answered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refusal = answered;
        // ```
        Err(refusal) => refusal,
    };
    // What: whether a unit was named, which is the one other fact that decides this question.
    // Why:  a unit's own group is the half the above-the-command test measures from, so a failed read beside one
    //  costs the set nothing and the removal goes on with no own group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!noUnitIsNamed) return undefined;
    // ```
    if !no_unit_is_named {
        return Ok(None);
    }
    // What: `Err(AHolderItCannotEnd { said })` is the failure variant of this function's `Result`, whose text is the
    //       sentence a person reads.
    // Why:  a command no manager started whose own group could not be read cannot tell what stands above it, and the
    //  account's manager is a process no force count ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Refusal(theRefusalOfALineThisRemovalCannotRead(slot, refusal, changed));
    // ```
    return Err(AHolderItCannotEnd {
        said: the_refusal_of_a_line_this_removal_cannot_read(slot, &refusal, changed),
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_unit_a_two_force_removal_reads_tests.rs"]
mod tests;
