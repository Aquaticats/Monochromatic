//! What:
//!  The sentences a forced removal prints:
//!  one for each half of the never-end set,
//!  one for a holder the act could not end,
//!  one for a locked holder,
//!  one for the holders a two-force removal reaches the forced act with,
//!  and the one a command prints when its own control-group line names no unit,
//!  and the one it prints when that line could not be read,
//!  and the line a person runs again,
//!  which two of them name.
//! Why:
//!  The design fixes each text whole,
//!  and a person reads the sentence rather than a word,
//!  so each is built here with its values filled and every path quoted as a
//!  shell word
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The refusal,
//!  and what it leaves").
//!  Each says what was and was not changed,
//!  read from `what_the_removal_has_changed`,
//!  because a person's next act depends on whether the clone is still mounted at its slot
//!  or has already left it with a plan standing.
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
//!  and the act's own caller asks it.
//!  The sentence about a line the removal could not read
//!  (`the_refusal_of_a_line_this_removal_cannot_read`) is here for the same reason:
//!  both placements of the removal ask it,
//!  and neither builds a sentence of its own.
//!  The other four answer no caller in this release:
//!  the two about a holding folder belong to the preflight,
//!  which no command reads,
//!  and so do `a_holder_that_would_not_end` and `a_locked_holder`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.error(callerHoldsInItsWorkingDirectory({ slot, pid, command, sparedBy, unit }));
//! ```

use crate::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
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
use crate::worktree_clone_forced_removal::the_requesters_unit::{
    NoGroupNamesThisCommand,
    NoUnitNamesThisCommand,
    OWN_CONTROL_GROUP_LINE,
};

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
///  The unit half's reason says that this command may not end the job that asked it,
///  and not that a removal never ends those tasks:
///  the child this command detaches does end them where a read shows one holding
///  the clone,
///  and a second-pass read of `0.6.1-alpha.60` found the sentence claiming a rule
///  the code does not keep
///  (its finding L6).
///  The above half names the third case beside the manager and the enclosing unit:
///  a group printed with a part that climbs out of the root of the command's own control-group namespace
///  is one that namespace does not hold at all,
///  and a person cannot tell it from the manager's own group by its text,
///  so the sentence says that rather than leaving them to look for a group above a unit that is below them.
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
            "that process is a task of the unit {}, which runs the removal, and this command may not end the job that asked it",
            quoted(unit)
        ),
        SparedBy::AboveTheRequesterUnit => format!(
            "that process is this account's own user manager, or a process of a control group above {}, or a process of a control group outside this command's own control-group namespace, and no force count ends it",
            quoted(unit)
        ),
        SparedBy::TheFirstProcess => String::from(
            "that process is the first process of the machine, and no force count ends it",
        ),
    };
}

/// What:
///  The line a person runs again to attempt the same removal,
///  for a slot spelled as one shell word.
/// Why:
///  A refusal is only useful if it names the very words to type,
///  and the person's command is the removal this refusal came from:
///  two forces are the count those refusals are reached at,
///  and no other does.
///  Two refusals print it:
///  the one for a holder the command may not end in place,
///  which `the_sentences_of_a_stop_before_the_plan.rs` builds,
///  and the one for a locked holder of the unit the command itself runs in
///  (`the_acts_shapes_and_endings.rs`,
///  `the_refusal_of_a_holder_a_half_spares`),
///  so the function stands here,
///  in the file both of them already use,
///  and the two say the line one way.
///  The slot is quoted here and nowhere earlier,
///  because this is where the words become a command a person types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `git worktree remove --force --force ${quoted(slot)}`;
/// ```
pub(super) fn the_line_to_run_again(slot: &str) -> String {
    return format!("git worktree remove --force --force {}", quoted(slot));
}

/// What:
///  The clause one half of the never-end set adds to its refusal,
///  which names the job a person ends,
///  and the command that person runs again,
///  as one more line of the sentence,
///  or nothing for the halves no act of a person frees.
/// Why:
///  A refusal is only useful if it names the very words to type,
///  and the person's command is the removal this refusal came from.
///  It asks `the_line_to_run_again`,
///  so the two refusals print one line one way:
///  the one for a locked holder of the unit the command itself runs in,
///  and the one for the command's own shell.
///  The other three halves are ended by no count at all:
///  the command itself,
///  the manager and every group above the unit,
///  and the machine's first process,
///  so a person who ran the same line again would meet the same holder.
///  The sentence this clause belongs to stands beside the act,
///  in `the_acts_shapes_and_endings.rs`,
///  which is past the linter's code-line limit,
///  so the words stand here with the line they name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const again = half === 'requester-unit' ? `\nEnd the job named above, which is a task of that unit, and then run \`${theLineToRunAgain(slot)}\` again.\n` : '';
/// ```
pub(super) fn the_job_to_end_and_the_line_again(
    slot: &str,
    half: SparedBy,
) -> String {
    return match half {
        SparedBy::RequesterUnit => format!(
            "\nEnd the job named above, which is a task of that unit, and then run `{}` again.\n",
            the_line_to_run_again(slot)
        ),
        SparedBy::Caller | SparedBy::AboveTheRequesterUnit | SparedBy::TheFirstProcess => {
            String::new()
        }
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
///  How far the removal had got when it refused,
///  which decides what its sentence may say was already changed.
/// Why:
///  A refusal the account's own reads make before the unmount leaves the worktree mounted at its slot
///  with no plan,
///  and the same refusal made again by the act after the plan leaves the clone unmounted;
///  a sentence built for one state is false in the other,
///  and a person's next act depends on which state they are in.
///
///  A third state stands beside them:
///  a resumed removal meets a destruction plan an earlier run left,
///  so its sentences may say neither that no plan was written nor that the clone has left.
///  That state does not prove the clone is mounted either:
///  a removal that stopped after its own unmount leaves the same plan standing that a cancellation leaves while it
///  mounts the clone again,
///  and a forced removal of an unmounted clone reaches the first state with no plan at all,
///  so neither sentence claims a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheRemovalHasChanged = 'nothing-yet' | 'the-clone-left-its-slot-and-a-plan-stands' | { kind: 'the-clone-stands-at-its-slot'; anEarlierRunsPlanStands: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhatTheRemovalHasChanged {
    /// Nothing was unmounted,
    /// no plan was written and no process was ended,
    /// and whether the clone is mounted at its slot is what this clause leaves unread.
    NothingYet,
    /// The entry unmounted the clone from its slot and published its destruction plan,
    /// which stands,
    /// and nothing was destroyed.
    TheCloneLeftItsSlotAndAPlanStands,
    /// No process was ended and nothing was destroyed,
    /// this removal unmounted nothing,
    /// and this removal did not write a destruction plan:
    /// either one an earlier run left stands at the clone's plan file,
    /// or this removal has made the acts of force its sentence names above.
    /// The clause claims neither a mount nor a registration it did not read:
    /// a plan an earlier run left stands for a mounted clone and for an unmounted one,
    /// and the acts of force may have deleted a lock under the registration.
    TheCloneStandsAtItsSlot {
        /// Whether a destruction plan an earlier run left stands at the clone's plan file,
        /// which this removal did not rewrite.
        an_earlier_runs_plan_stands: bool,
    },
}

/// What:
///  The clause a refusal's sentence carries about what the removal had already changed,
///  and the way back from that state.
/// Why:
///  Every sentence on the removal's path says what is true at the moment it is printed,
///  and the way back from a clone already out of its slot is the cancellation command
///  and not another removal:
///  a sentence that said "nothing was changed" of an unmounted clone sent a person to a
///  state nothing had told them about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clause = whatTheRemovalHasChanged(slot, changed);
/// ```
pub(crate) fn what_the_removal_has_changed(
    slot: &str,
    changed: WhatTheRemovalHasChanged,
) -> String {
    return match changed {
        WhatTheRemovalHasChanged::NothingYet => format!(
            "Nothing was changed and nothing was ended: {state}, and no destruction plan was written.",
            state = the_state_of_the_slot_and_the_records(slot)
        ),
        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands => {
            // What: the slot as one shell word, quoted where the clause becomes a command and nowhere earlier, after
            //       the mark that ends `cancel-worktree-removal`'s options before it.
            // Why:  a slot may hold a space, a quote, a `$` or a `;`, so printed bare it reaches a shell as several
            //       words or as shell syntax, and one that begins with a dash reaches the command as an option rather
            //       than as its slot.
            // Gotcha: this folder may not take `crate::shell_quote` itself, because `rust/folder-uses-links` closes it
            //       against the folder that holds the quoter, so the clause asks the delegation the crate keeps
            //       beside it, which decides no spelling of its own.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const cancelSlot = shellQuote(Path.from(slot));
            // ```
            let cancel_slot: String =
                crate::stale_ref_lock_message::shell_quote(std::path::Path::new(slot));
            format!(
                "Nothing was destroyed, and the clone has left its slot: this command had already unmounted it from {slot} and written its destruction plan, and that plan stands. Ways forward: `git monochromatic-git-policy-cli cancel-worktree-removal -- {cancel_slot}` puts the clone back at its slot while the plan records nothing destroyed, and it restores none of the processes a removal's act ended.",
                slot = quoted(slot),
                cancel_slot = cancel_slot
            )
        }
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands,
        } => {
            format!(
                "Nothing was destroyed and nothing was ended: {state}, and {plan}.",
                state = the_state_of_a_slot_whose_acts_may_stand(slot),
                plan = the_plan_a_state_names(an_earlier_runs_plan_stands)
            )
        }
    };
}

/// What:
///  The clause about the slot, the snapshots and the Git registration,
///  in the state where this removal has changed nothing yet.
/// Why:
///  Every refusal this state stands in is made before the removal answers a person's lock,
///  asks for the unmount or writes a plan,
///  so the clone, its snapshots and the registration are as they were
///  and nothing of the account's own records went.
///  What the clause may not say is that the clone is mounted:
///  a plan an earlier run left stands both for a cancellation that mounted the clone again and for a removal that
///  stopped after its own unmount
///  (`slot_state_classification.rs`,
///  `PendingRemoval`),
///  and a forced removal of an unmounted clone reaches this state with no plan at all,
///  so the mount is a fact neither entry reads
///  (the second-pass read of `0.6.1-alpha.63`'s finding L2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = `the clone, its snapshots and the Git registration are as they were, this removal has unmounted nothing at ${named} and read no mount there, and an earlier run's unmount may have left the clone unmounted, so look at what is mounted there before you work in the slot`;
/// ```
pub(super) fn the_state_of_the_slot_and_the_records(slot: &str) -> String {
    // What: the slot as the sentence quotes a path, the way every other clause of this file names it.
    // Why:  one slot is spelled one way wherever a sentence prints it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = quoted(slot);
    // ```
    let named: String = quoted(slot);
    // What: the clause itself.
    // Why:  both clauses of this state share it, and a second wording would let them disagree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the clone, its snapshots and the Git registration are as they were, ...`;
    // ```
    return format!(
        "the clone, its snapshots and the Git registration are as they were, this removal has unmounted nothing \
         at {named} and read no mount there, and an earlier run's unmount may have left the clone unmounted, so look \
         at what is mounted there before you work in the slot"
    );
}

/// What:
///  The same clause, in a state where this removal has already made acts of force.
/// Why:
///  Two forces delete the `locked` file under the Git registration before this state is read a second time
///  (`removal_forced_acts.rs`,
///  `delete_the_persons_lock`),
///  so the registration is not as it was,
///  and a clause that said it was claims less than the code does
///  (the second-pass read of `0.6.1-alpha.63`'s finding L3).
///  What the clause may claim is the part no act of force touches,
///  the clone and its snapshots,
///  and the changes are the ones the lines of those acts name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = `the clone and its snapshots stand as this removal found them, the lines of the acts of force this message carries name what this removal changed, this removal has unmounted nothing at ${named} and read no mount there, and an earlier run's unmount may have left the clone unmounted, so look at what is mounted there before you work in the slot`;
/// ```
pub(super) fn the_state_of_a_slot_whose_acts_may_stand(slot: &str) -> String {
    // What: the slot as the sibling clause quotes it.
    // Why:  the two clauses of this state name one slot one way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = quoted(slot);
    // ```
    let named: String = quoted(slot);
    // What: the clause, which names the lines that carry what force did instead of claiming the records are untouched.
    // Why:  an act of force may have deleted a lock or ended a process, and neither is restored by a later command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the clone and its snapshots stand as this removal found them, ...`;
    // ```
    return format!(
        "the clone and its snapshots stand as this removal found them, the lines of the acts of force this message \
         carries name what this removal changed, this removal has unmounted nothing at {named} and read no mount \
         there, and an earlier run's unmount may have left the clone unmounted, so look at what is mounted there \
         before you work in the slot"
    );
}

/// What:
///  What a clause says about the destruction plan,
///  which is the one fact that tells the third state's two shapes apart.
/// Why:
///  A resumed removal met a plan an earlier run wrote and left it as it was,
///  while a fresh one wrote none,
///  and a person's next act differs between an entry that resumes a plan and one that starts;
///  two clauses carry this state now,
///  so the one wording stands beside them rather than twice inside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = anEarlierRunsPlanStands ? 'the destruction plan an earlier run left stands, and this removal did not rewrite it' : 'no destruction plan was written';
/// ```
pub(super) fn the_plan_a_state_names(an_earlier_runs_plan_stands: bool) -> &'static str {
    return if an_earlier_runs_plan_stands {
        "the destruction plan an earlier run left stands, and this removal did not rewrite it"
    } else {
        "no destruction plan was written"
    };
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
    changed: WhatTheRemovalHasChanged,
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
    // Why:  it says what the read found, what the removal had already changed, and the command that gives this removal a unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the removal of ${quoted(slot)} was asked to end the holders, and this command's own control-group line names no service or scope unit to take the processes it never ends from: ${found}. ...`;
    // ```
    return format!(
        "the removal of {} was asked to end the holders, and this command's own control-group line names no unit to take the processes it never ends from: {found}.\n\
         {changed}\n\
         A forced removal spares every task of the unit its own control-group line names, so run it under `systemd-run --user --scope` from the shell that wants it, which names the removal's own scope, or run it from inside the unit whose tasks the removal must spare.\n",
        quoted(slot),
        changed = what_the_removal_has_changed(slot, changed)
    );
}

/// What:
///  The sentence a person reads,
///  when a two-force removal cannot read the control group its own command's line prints.
/// Why:
///  Every sentence on the removal's path says what is true at the moment it is printed,
///  and this refusal is made at both placements of the removal,
///  so the clause that says what the removal has changed is the caller's.
///  It names the file the kernel writes the process's own memberships in,
///  and what the kernel answered,
///  because that is what a person checks next,
///  and it says why the removal stops:
///  without that line nothing says which control groups stand above the command,
///  and the account's own service manager and every group above it are processes no force count ends.
///  The kernel's own text reaches the line through the escape for the backticks the sentence wraps it in,
///  so no byte of an error's text can start a line this program never wrote
///  (`AGENTS.md` rule `SYB`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(theRefusalOfALineThisRemovalCannotRead(slot, refusal, changed));
/// ```
pub(crate) fn the_refusal_of_a_line_this_removal_cannot_read(
    slot: &str,
    refusal: &NoGroupNamesThisCommand,
    changed: WhatTheRemovalHasChanged,
) -> String {
    // What: what the read found, in the sentence's own words for that cause.
    // Why:  a file the kernel refused is a read to make again,
    //  a file larger than the bound asks what wrote it,
    //  and a file with no unified line names another hierarchy's text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = refusal.kind === 'no-unified-line' ? '...' : `\`/proc/self/cgroup\` could not be read (${refusal.said})`;
    // ```
    let found: String = match refusal {
        NoGroupNamesThisCommand::TheLineCouldNotBeRead {
            said,
        } => {
            let shown: String = shown_so_it_cannot_rewrite_the_line(
                said.as_str(),
                TheWrappingAroundTheName::Backticks,
            );
            format!("`{OWN_CONTROL_GROUP_LINE}` could not be read ({shown})")
        }
        NoGroupNamesThisCommand::NoUnifiedLine => String::from(
            "`/proc/self/cgroup` held no line of the form `0::<path>`, which is the one line the unified hierarchy is printed in",
        ),
    };
    // What: the whole sentence a person reads, with the slot quoted as a shell word.
    // Why:  it says what the read found, why nothing above the command can be told apart, and what the removal had already changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the removal of ${quoted(slot)} was asked to end the holders, and this command's own control-group line could not be read: ${found}.\nWithout it ...\n${changed}\nThe line ...`;
    // ```
    return format!(
        "the removal of {} was asked to end the holders, and this command's own control-group line could not be read: {found}.\n\
         That line is the one fact that says which control groups stand above this command, and the account's own service manager and every group above it are processes no force count ends, so this removal cannot tell which of the holders it must never end.\n\
         {changed}\n\
         The line is the file the kernel prints this process's own control-group memberships in, and this removal can go on once that file can be read.\n",
        quoted(slot),
        changed = what_the_removal_has_changed(slot, changed)
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_refusal_sentences_tests.rs"]
mod tests;
