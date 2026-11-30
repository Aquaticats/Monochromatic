//! What:
//!  The sentences a forced removal prints:
//!  one for each half of the processes a removal never ends,
//!  one for a holder the act could not end,
//!  one for a locked holder,
//!  one for the holders a two-force removal reaches the forced arm with while this build makes no ending,
//!  and the one a command prints when its own control-group line names no unit.
//! Why:
//!  The design fixes each text whole,
//!  and a person reads the sentence rather than a word,
//!  so each is built here with its values filled and every path quoted as a
//!  shell word
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The refusal,
//!  and what it leaves").
//!  Each says what was and was not changed,
//!  because a person's next act depends on whether the clone,
//!  its snapshots and the Git registration are as they were.
//!  A command's name is another program's text,
//!  and it is escaped here and nowhere earlier:
//!  the record keeps the kernel's own bytes,
//!  so the sentence that shows them is where they enter a line
//!  (`AGENTS.md` rule `SYB`,
//!  and `source_guard/every_sentence_that_names_a_process_shows_it_tests.rs`,
//!  which holds both of these sentences to it).
//!  The sentence about a command whose control-group line names no unit is
//!  built here too (`the_refusal_text`),
//!  because a sentence is a line a person reads and this module holds all of them;
//!  the read it names is `the_requesters_unit.rs`'s,
//!  and no command asks either one yet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.error(callerHoldsInItsWorkingDirectory({ slot, pid, command, sparedBy, unit }));
//! ```

use crate::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::worktree_clone_forced_removal::holder_endings::KindEvidence;
// What: the half of the never-end set that spared a holder, which each sentence's reason names.
// Why:  the halves are different next acts for a person, and a sentence that named the wrong one would send them to a
//       process the removal may end after all.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SparedBy } from './the_never_end_set.js';
// ```
use crate::worktree_clone_forced_removal::the_acts_journal_lines::quoted;
use crate::worktree_clone_forced_removal::the_never_end_set::SparedBy;
use crate::worktree_clone_forced_removal::the_requesters_unit::NoUnitNamesThisCommand;

/// What:
///  The process or unit a locked holder's sentence names.
/// Why:
///  A locked holder may be a task or a unit the account's own manager runs,
///  and the two are spelled differently in the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHolder = { kind: 'a process'; value: string } | { kind: 'the unit'; value: string };
/// ```
pub struct TheHolder<'a> {
    /// The noun the sentence uses for it.
    pub noun: &'a str,
    /// What names it,
    /// such as a process's number and command or a unit's name.
    pub named: &'a str,
}

/// What:
///  Why a locked holder was not stopped,
///  in the sentence's own words.
/// Why:
///  A locked namespace whose tasks are no unit of this account's own manager and
///  that holds no task the endability read proved endable,
///  and one whose own unit the manager would not stop,
///  are two different next acts for a person,
///  so each takes its own clause.
///  A locked namespace that is no such unit and does hold a proved task is no refusal at all:
///  the act ends those tasks and the copy goes with the namespace
///  (`holder_endings.rs`,
///  `HolderKind::LockedHolder`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhyNotStopped = { kind: 'no-task-the-act-may-end' } | { kind: 'the-stop-failed'; said: string };
/// ```
pub enum WhyNotStopped<'a> {
    /// It is no service unit of this account's own user manager,
    /// and the endability read proved no task of it that this act may end,
    /// so nothing frees the copy.
    NoTaskTheActMayEnd,
    /// It is that unit and the manager's stop failed,
    /// left its cgroup or came back,
    /// with what the read answered.
    TheStopFailed {
        /// What the manager or the wait answered.
        said: &'a str,
    },
}

/// What:
///  The reason a sentence gives for a holder the removal never ends,
///  in the half's own words.
/// Why:
///  A task of the requester's own unit is a process the person can release by leaving the folder,
///  while the machine's first process and the manager that runs the unit are never ended by any count,
///  so the two read differently and the reason is built once here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(whyNoCountEndsIt(SparedBy.TheFirstProcess, 'run-1.scope'));
/// ```
pub fn why_no_count_ends_it(
    spared_by: SparedBy,
    unit: &str,
) -> String {
    return match spared_by {
        SparedBy::Caller | SparedBy::RequesterUnit => format!(
            "that process is a task of the unit {}, which runs the removal and whose tasks a removal never ends",
            quoted(unit)
        ),
        SparedBy::AboveTheRequesterUnit => format!(
            "that process is this account's own user manager, or a process of a control group above {}, and no force count ends it",
            quoted(unit)
        ),
        SparedBy::TheFirstProcess => String::from(
            "that process is the first process of the machine, and no force count ends it",
        ),
    };
}

/// What:
///  The sentence for a holder in the never-end set that holds the clone through its working directory.
/// Why:
///  It names the process and the reason the removal never ends it,
///  and then the one act that frees the folder.
///  The command's name is shown through the escape for the parenthesis the
///  sentence puts around it,
///  so no name a process chose closes that parenthesis,
///  starts a line or moves the cursor.
pub fn caller_holds_in_its_working_directory(
    slot: &str,
    pid: i32,
    command: &str,
    spared_by: SparedBy,
    unit: &str,
) -> String {
    // What: the command's name as this line may show it: one parenthesis wrapping, escaped.
    // Why:  the name is the one field of the sentence another program wrote,
    //  and the escape is the last step before the name reaches the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shownCommand = shownSoItCannotRewriteTheLine(command, TheWrappingAroundTheName.Parentheses);
    // ```
    let shown_command: String =
        shown_so_it_cannot_rewrite_the_line(command, TheWrappingAroundTheName::Parentheses);
    return format!(
        "the clone at {} is held by the processes a removal never ends, and a removal never ends it.\n\
         process {pid} ({shown_command}) holds it in its working directory, and {}.\n\
         Nothing was moved, unmounted or destroyed: the clone, its snapshots and the Git registration are as they were, and the folder is still mounted.\n\
         Leave the folder (end that job, or run the command from another shell) and run the removal again.\n",
        quoted(slot),
        why_no_count_ends_it(spared_by, unit)
    );
}

/// What:
///  The sentence for a mount namespace of the never-end set.
/// Why:
///  Leaving the folder does not release a namespace's copy,
///  which is the one thing a person would otherwise try first.
///  The command's name is shown through the escape for the parenthesis the
///  sentence puts around it,
///  so no name a process chose closes it,
///  starts a line or moves the cursor.
pub fn the_callers_namespace_holds(
    slot: &str,
    namespace: &str,
    mount_point: &str,
    mount_id: u64,
    pid: i32,
    command: &str,
    spared_by: SparedBy,
    unit: &str,
) -> String {
    // What: the command's name as this line may show it: one parenthesis wrapping, escaped.
    // Why:  the escape is the last step before the name reaches the person,
    //  so the parenthesis the sentence writes around it is the one that closes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shownCommand = shownSoItCannotRewriteTheLine(command, TheWrappingAroundTheName.Parentheses);
    // ```
    let shown_command: String =
        shown_so_it_cannot_rewrite_the_line(command, TheWrappingAroundTheName::Parentheses);
    return format!(
        "the clone at {} is held by the processes a removal never ends, and a removal never ends it.\n\
         mount namespace {namespace} keeps a copy at {} (mount {mount_id}), and process {pid} ({shown_command}) holds it there, where {}.\n\
         Leaving the folder does not release a namespace's copy: end that job or its unit, or run the removal from a unit that never entered the clone.\n\
         Nothing was moved, unmounted or destroyed: the clone, its snapshots and the Git registration are as they were.\n",
        quoted(slot),
        quoted(mount_point),
        why_no_count_ends_it(spared_by, unit)
    );
}

/// What:
///  The sentence for a holder the act could not end,
///  or a namespace its reach refused.
/// Why:
///  The reason line,
///  what was ended before the refusal and what was left must each be there,
///  or a person cannot tell what the removal already changed.
pub fn a_holder_that_would_not_end(
    slot: &str,
    reason: &str,
    what_was_left: &str,
) -> String {
    return format!(
        "the removal of {} was asked to end the holders and could not.\n\
         {reason}\n\
         {what_was_left}\n\
         Nothing was destroyed after that point.\n",
        quoted(slot)
    );
}

/// What:
///  The sentence for a locked holder the removal would not stop.
/// Why:
///  It says the kernel locked every mount the namespace received,
///  why neither way reaches the copy,
///  and what the person's next act is:
///  the tasks of that namespace are not this act's to end,
///  or the unit of theirs the manager would not stop.
pub fn a_locked_holder(
    slot: &str,
    holder: &TheHolder<'_>,
    namespace: &str,
    mount_point: &str,
    mount_id: u64,
    why: &WhyNotStopped<'_>,
) -> String {
    let reason: String = match why {
        WhyNotStopped::NoTaskTheActMayEnd => String::from(
            "it is no service unit of this account's own user manager, and the endability read proved no task of it that this act may end, so the tasks of that namespace, which are the one thing that frees the copy, are not this removal's to end",
        ),
        WhyNotStopped::TheStopFailed {
            said,
        } => {
            format!(
                "it is that unit and the manager's stop failed, or left its cgroup, or the unit restarted: {said}"
            )
        }
    };
    let remedy: String = match why {
        WhyNotStopped::TheStopFailed {
            ..
        } => {
            format!(
                "stop it with `systemctl --user stop {}` and run the removal again.\n",
                quoted(holder.named)
            )
        }
        WhyNotStopped::NoTaskTheActMayEnd => String::from(
            "end the sandbox or the container that holds the copy, which is the process or unit named above, and run the removal again.\n",
        ),
    };
    return format!(
        "the removal of {} was refused before anything was ended, because one of the holders has a user namespace of its own.\n\
         holder {} {} in mount namespace {namespace} keeps a copy at {} (mount {mount_id}).\n\
         That namespace is owned by a user namespace other than this machine's first one, so the kernel locked every mount it received: this removal cannot unmount the copy, and moving it is refused too.\n\
         {reason}.\n\
         Nothing was moved, unmounted or destroyed: the clone, its snapshots, the Git registration and that holder are as they were.\n\
         {remedy}",
        quoted(slot),
        holder.noun,
        quoted(holder.named),
        quoted(mount_point)
    );
}

/// What:
///  The sentence for the holders a two-force removal handed the forced arm,
///  while this build makes no ending.
/// Why:
///  Two forces are the count that ends holders,
///  so a person who gave them must not read a sentence that says the removal ends no holder whatever force it carried.
///  The sentence names the kind each holder was named by and the arm that kind still owes,
///  because a person's next step differs:
///  a same-account task is this act's own owed arm,
///  and another account's is a different one.
///  It says that nothing was ended and nothing was destroyed,
///  which is what this build can say about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(theHoldersNoEndingWasMadeFor(slot, dataset, named));
/// ```
pub(super) fn the_holders_no_ending_was_made_for(
    slot: &str,
    dataset: &str,
    named: &[(String, KindEvidence)],
) -> String {
    let mut lines: Vec<String> = Vec::with_capacity(named.len());
    for (at, row) in named {
        lines.push(format!(
            "- {at}: a holder of kind {}, whose ending this build's table gives as {}, and what that ending still owes is: {}",
            row.kind.word(),
            row.ending.word(),
            row.owed_arm
        ));
    }
    return format!(
        "the removal of {} carried two forces, so it asked the forced arm to end the holders a fresh all-namespace scan saw, and this build makes no ending:\n{}\nNothing was ended and nothing was destroyed: every holder, the clone {}, its snapshots, its bookmarks and the Git registration are as they were, and the plan keeps every line it had.\nWays forward: end what holds the clone yourself and run the removal again. The act that ends a holder of each kind is what the rounds still owed build, and `SPEC.md`'s forced-arm section says which arm each kind owes.\n",
        quoted(slot),
        lines.join("\n"),
        quoted(dataset)
    );
}

/// What:
///  The sentence a `--force` removal prints,
///  when its own control-group line names no unit.
/// Why:
///  A person reads this instead of a removal,
///  so it names what the read found,
///  says nothing was changed,
///  and names the one command that gives the removal a unit of its own.
///  The kernel's own text reaches the line through the escape for the backticks the sentence wraps it in,
///  so no byte of a name or a path can start a line this program never wrote
///  (`AGENTS.md` rule `SYB`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(theRefusalText(slot, refusal));
/// ```
pub fn the_refusal_text(
    slot: &str,
    refusal: &NoUnitNamesThisCommand,
) -> String {
    // What: the kernel's own text of this refusal, escaped for the backticks the sentence wraps it in.
    // Why:  the name or path another program's kernel state holds is the one field of this sentence
    //  this program did not write, and the escape is the last step before it reaches a person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = shownSoItCannotRewriteTheLine(refusal.theTextTheKernelWrote(), TheWrappingAroundTheName.Backticks);
    // ```
    let shown: String = shown_so_it_cannot_rewrite_the_line(
        refusal.the_text_the_kernel_wrote(),
        TheWrappingAroundTheName::Backticks,
    );
    // What: what the read found, in the sentence's own words for that cause.
    // Why:  a person's next act differs: a file that could not be read is a read to make again,
    //  a slice asks for a scope of the person's own, and a replaced file asks who wrote it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found: string;
    // switch (refusal.kind) { ... }
    // ```
    let found: String = match refusal {
        NoUnitNamesThisCommand::TheLineCouldNotBeRead {
            said,
        } => {
            format!("`/proc/self/cgroup` could not be read ({said})")
        }
        NoUnitNamesThisCommand::NoUnifiedLine => String::from(
            "`/proc/self/cgroup` held no line of the form `0::<path>`, which is the one line the unified hierarchy is printed in",
        ),
        NoUnitNamesThisCommand::NoComponent {
            ..
        } => {
            format!("its unified line `{shown}` names no component at all")
        }
        NoUnitNamesThisCommand::LastComponentIsNoUnit {
            ..
        } => {
            format!(
                "the last component of its unified line, `{shown}`, is no `.service` or `.scope` unit: a slice, a socket, a mount and a bare control-group directory each end otherwise"
            )
        }
        NoUnitNamesThisCommand::TheTasksCouldNotBeRead {
            said,
            ..
        } => {
            format!(
                "the tasks of the unit `{shown}` could not be read from that unit's own control group ({said})"
            )
        }
        NoUnitNamesThisCommand::TheTasksAreNotTheKernels {
            ..
        } => {
            format!(
                "the file the kernel lists the tasks of `{shown}` in held something that is no list of process numbers"
            )
        }
    };
    // What: the whole sentence a person reads, with the slot quoted as a shell word.
    // Why:  it says what the read found, that nothing changed, and the command that gives this removal a unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the removal of ${quoted(slot)} was asked to end the holders, and this command's own control-group line names no service or scope unit to take the processes it never ends from: ${found}. ...`;
    // ```
    return format!(
        "the removal of {} was asked to end the holders, and this command's own control-group line names no unit to take the processes it never ends from: {found}.\n\
         Nothing was changed and nothing was ended: the clone, its snapshots and the Git registration are as they were.\n\
         A forced removal spares every task of the unit its own control-group line names, so run it under `systemd-run --user --scope` from the shell that wants it, which names the removal's own scope, or run it from inside the unit whose tasks the removal must spare.\n",
        quoted(slot)
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_refusal_sentences_tests.rs"]
mod tests;
