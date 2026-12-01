//! What:
//!  The unit a two-force removal spares,
//!  the refusal a command the service manager started answers when its own line names none,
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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const unit = theUnitsATwoForceRemovalKeeps(slot, readTheRequestersUnit(), theManagerStartedThisCommand('/proc', getpid()));
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::AHolderItCannotEnd;
use crate::worktree_clone_forced_removal::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    the_refusal_text,
};
use crate::worktree_clone_forced_removal::the_requesters_unit::{
    NoUnitNamesThisCommand,
    THE_LINE_LIMIT,
    THE_UNIT_ENDINGS,
    TheRequestersUnit,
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
        crate::foundation::plain_file::read_plain_text_at(file.as_path(), THE_LINE_LIMIT)
    else {
        return false;
    };
    let Some(path) = the_path_the_line_prints(text.as_str()) else {
        return false;
    };
    let Some(component) = path
        .split('/')
        .filter(|part| return !part.is_empty())
        .next_back()
    else {
        return false;
    };
    return THE_UNIT_ENDINGS
        .iter()
        .any(|ending| return component.ends_with(ending));
}

/// What:
///  The unit a two-force removal spares,
///  nothing where its own line names none and no service manager started it,
///  or the sentence that stops it where the manager started it and its line names none.
/// Why:
///  The unit's tasks are the set the removal never ends,
///  and a command whose line names no unit has no set to take them from:
///  the answers record keeps that state a refusal only for a command the service manager
///  started,
///  because a container's own `0::/` line names no unit and yet is a command
///  the manager did not start.
///  A read that fails for another reason is the same state:
///  the set cannot be named,
///  and the manager's own child is refused by the sentence
///  round 3 wrote,
///  which names what the read found and the command that gives a
///  removal a unit of its own.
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

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_unit_a_two_force_removal_reads_tests.rs"]
mod tests;
