//! What:
//!  Every sentence the act that ends the holders in place files when it stops before the plan:
//!  the removal's own line for a task it could not weigh,
//!  the sentence that names the holders it could not end and what it ended before that,
//!  the sentence about a request the signal stage refused whole,
//!  the sentence that names the holder the command may not end and the line to run again,
//!  the kind of holder that sentence names,
//!  and the one value that puts the lines of the tasks it could not weigh before any of them,
//!  each of them carrying the state the removal is in,
//!  which the caller hands in,
//!  so none tells a person that nothing was changed while the same command deleted a lock,
//!  and the one that names the processes the act ended claims no ending of its own.
//! Why:
//!  A refused act answers one sentence where an act that goes on answers its lines,
//!  and a task the act could not weigh is no part of that refusal:
//!  it may be the process that still holds the clone,
//!  so its line travels in front of every sentence this act files when it stops,
//!  which is the shape the child's own act keeps for the same loss,
//!  `the_childs_act.rs:451-452`,
//!  and issue 6821.
//!  The words of the two refusing sentences are already the act's own:
//!  they are `the_refusal_sentences.rs`'s builders,
//!  so this file chooses no wording of its own:
//!  it decides where the lines of what was passed over stand,
//!  and nothing else.
//!  The sentences live beside the act rather than in it:
//!  the act's own file stands at the crate's code-line limit,
//!  and the next line it grows would push it over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stop = theStop(unweighed, theSentenceOfAnEndingThatDidNotFinish(...));   // AHolderItCannotEnd
//! ```

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHolderItCannotEnd;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::CallerChain;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::ProcessRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::APathHolderTheCommandsNamespaceHas;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    a_holder_that_would_not_end,
    the_line_to_run_again,
    the_plan_a_state_names,
    the_state_of_the_slot_and_the_records,
    what_the_removal_has_changed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusals_the_endings_make::the_points;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_the_act_weighs::ATaskTheActCouldNotWeigh;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::AHolderTheActWeighed;
use std::path::PathBuf;

/// What:
///  The act's stop,
///  with the lines of the tasks it could not weigh in front of the sentence that says why it stopped.
/// Why:
///  A task the act could not weigh may be the one that still holds the clone,
///  and nothing proves it holds nothing,
///  so its line is owed whichever way the act ends:
///  before the sentence of a holder it could not end,
///  before a request the stage refused whole,
///  and before the sentence about a holder the set spares.
///  The sentence is the act's own and this file only puts the lines in front of it,
///  which is why the two lists are joined here rather than worded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { said: [...unweighed, said].join('\n') };
/// ```
pub(crate) fn the_stop(
    unweighed: &[String],
    said: String,
) -> AHolderItCannotEnd {
    // What: the earlier line or nothing, so a stop with no task passed over answers the sentence alone.
    // Why:  a leading empty line would belong to no sentence and a person would read a gap they cannot explain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = unweighed.length === 0 ? '' : `${unweighed.join('\n')}\n`;
    // ```
    let before: String = if unweighed.is_empty() {
        String::new()
    } else {
        format!("{}\n", unweighed.join("\n"))
    };
    return AHolderItCannotEnd {
        said: format!("{before}{said}"),
    };
}

/// What:
///  The removal's own answer for one holder whose own files it could not read:
///  the process,
///  the namespace it was listed in,
///  the file the kernel refused and what the kernel answered.
/// Why:
///  A holder the path holder read showed to hold the clone,
///  whose record or control-group line this account may not read now,
///  is no holder the removal may end and no holder that ended either:
///  the act signals nothing to it and goes on,
///  and this value carries the facts its line needs,
///  in the shape the weighing of issue 6821 already answers for a task it could not weigh,
///  so one line serves both places instead of a second wording for one state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { pid: holder.proved.pid, namespace, at: at.display().toString(), answer };
/// ```
pub(super) fn the_task_the_act_could_not_weigh(
    namespace: &str,
    holder: &APathHolderTheCommandsNamespaceHas,
    at: PathBuf,
    answer: String,
) -> ATaskTheActCouldNotWeigh {
    return ATaskTheActCouldNotWeigh {
        pid: holder.proved.pid,
        namespace: String::from(namespace),
        at: at.display().to_string(),
        answer,
    };
}

/// What:
///  The sentence about an ending the act could not finish,
///  with the state the removal is still in.
/// Why:
///  A holder that outlasted the kill,
///  one whose pin could not be proved,
///  and a requester that went mid-act are three causes a person meets with two different next acts,
///  and the lines of what the act already ended are the part no later command restores.
///  The reason line is the removal's own sentence for an ending it could not finish,
///  and the state is the one the removal is in,
///  which the caller states:
///  the clone still stands at its slot and the plan is the one that state names,
///  and this sentence names the processes the act ended where the state has force behind it,
///  so its clause claims no ending of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${aHolderThatWouldNotEnd(slot, reason, whatWasLeft)}\n${whatTheRemovalHasChangedBesideTheEndings(slot, changed)}`
/// ```
pub(super) fn the_sentence_of_an_ending_that_did_not_finish(
    slot: &str,
    left: &[String],
    made: &[String],
    the_requester_went: bool,
    changed: WhatTheRemovalHasChanged,
) -> String {
    // What: why no further signal was sent, in this act's own cause.
    // Why:  a requester that went and a holder that would not end send a person to two different next acts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = theRequesterWent ? '…' : `…${left.join('\n')}`;
    // ```
    let reason: String = if the_requester_went {
        String::from(
            "the process that asked for this removal went before the act had ended every holder, so no further signal was sent, and this line cannot say which of the holders it had already asked did end",
        )
    } else {
        format!(
            "{}: the act stops at a holder it could not end, and no further signal is sent",
            left.join("\n")
        )
    };
    // What: what this act ended before it stopped, as the lines that would have gone into the report.
    // Why:  a person who reads that the act stopped has to know what it already did, because no later command
    //       restores a process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const itEnded = made.length === 0 ? 'It ended no holder.' : `It ended:\n${made.join('\n')}`;
    // ```
    let it_ended: String = if made.is_empty() {
        String::from("It ended no holder.")
    } else {
        format!("It ended:\n{}", made.join("\n"))
    };
    return format!(
        "{}\n{}",
        a_holder_that_would_not_end(slot, reason.as_str(), it_ended.as_str()),
        what_the_removal_has_changed_beside_the_endings(slot, changed)
    );
}

/// What:
///  The sentence about one refusal the signal stage made,
///  with the state the removal is in,
///  which the caller states.
/// Why:
///  The stage refuses a request whole,
///  so nothing was sent and the sentence says why,
///  and a person's next act depends on what stands:
///  a lock the same command deleted is named above this sentence,
///  so the clause must not deny it,
///  and a plan an earlier run left is what this removal did not write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${said}\n${whatTheRemovalHasChanged(slot, changed)}`
/// ```
pub(super) fn the_sentence_before_the_plan(
    slot: &str,
    said: String,
    changed: WhatTheRemovalHasChanged,
) -> String {
    return format!("{}\n{}", said, what_the_removal_has_changed(slot, changed));
}

/// What:
///  Which of the four holders this command may not end one process is,
///  in the words a person reads.
/// Why:
///  The way out differs by kind:
///  a shell the command was started from is closed or left,
///  a process above it is moved or ended by its own job,
///  a job of the unit that asked is ended where a service manager can be asked,
///  and this command's own process is only ever moved.
///  A sentence that gave one way out for all four would send three of them to an act that changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheCommandMayNotEnd = 'this-command' | 'the-shell-it-was-started-from' | 'a-process-above-it' | 'a-task-of-the-unit-that-asked';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AHolderTheCommandMayNotEnd {
    /// The command's own process.
    ThisCommand,
    /// The leader of the session the command was started in.
    TheShellItWasStartedFrom,
    /// A process the command was started from,
    /// above it in the ancestry.
    AProcessAboveIt,
    /// A task of the unit the command's own control-group line names.
    ATaskOfTheUnitThatAsked,
}

impl AHolderTheCommandMayNotEnd {
    /// What:
    ///  What kind of holder this is,
    ///  in the words the sentence uses.
    /// Why:
    ///  A person has to know which process to move and which job to end,
    ///  and a number alone does not say whether it is a shell,
    ///  a job above it,
    ///  or a job of the unit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const said = { 'this-command': "this command's own process", ... }[kind];
    /// ```
    pub(crate) fn said(self) -> &'static str {
        return match self {
            AHolderTheCommandMayNotEnd::ThisCommand => "this command's own process",
            AHolderTheCommandMayNotEnd::TheShellItWasStartedFrom => {
                "the shell this command was started from"
            }
            AHolderTheCommandMayNotEnd::AProcessAboveIt => {
                "a process this command was started from"
            }
            AHolderTheCommandMayNotEnd::ATaskOfTheUnitThatAsked => {
                "a job of the unit that asked for this removal"
            }
        };
    }

    /// What:
    ///  The one act that frees this kind of holder.
    /// Why:
    ///  The sentence's ways forward are the only part a person acts on,
    ///  and each kind is freed by a different act:
    ///  ending the wrong one leaves the clone held and the person out of ideas.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const way = { 'this-command': 'run it from a shell outside the worktree', ... }[kind];
    /// ```
    fn the_way_out(self) -> &'static str {
        return match self {
            AHolderTheCommandMayNotEnd::ThisCommand => {
                "this command cannot end itself, so run the same line from a shell whose own working directory is outside the worktree"
            }
            AHolderTheCommandMayNotEnd::TheShellItWasStartedFrom => {
                "this command cannot end the shell it was started from, so leave the worktree in that shell, or close it, and start the same line from a shell outside the worktree"
            }
            AHolderTheCommandMayNotEnd::AProcessAboveIt => {
                "this command cannot end a process it was started from, so move that process out of the worktree, or end its own job, and start the same line again"
            }
            AHolderTheCommandMayNotEnd::ATaskOfTheUnitThatAsked => {
                "this command cannot end a job of the unit that asked for it, so end that job or move it out of the worktree, and start the same line again"
            }
        };
    }
}

/// What:
///  Which of the kinds the command may not end one holder is,
///  or nothing when this command may end it.
/// Why:
///  The refusal's words and the way out both follow from the kind,
///  and the facts that decide it are two reads the act already made:
///  the walk from the command to the first process,
///  which names the command,
///  its session leader and every ancestor by number and start time,
///  and the never-end set's own half.
///  The three kinds the owner's answer of 2026-12-02 names are the session leader,
///  an ancestor and a task of the unit that asked;
///  the command's own process is the fourth,
///  because a process the wrapper was started in can stand in the clone too,
///  and no process ends itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kind = theKindTheCommandMayNotEnd(chain, record, spared);   // undefined: the command may end it
/// ```
pub(super) fn the_kind_the_command_may_not_end(
    chain: &CallerChain,
    record: &ProcessRecord,
    spared: Option<SparedBy>,
) -> Option<AHolderTheCommandMayNotEnd> {
    if record.pid == chain.caller.pid && record.started == chain.caller.started {
        return Some(AHolderTheCommandMayNotEnd::ThisCommand);
    }
    if record.pid == chain.caller.session {
        return Some(AHolderTheCommandMayNotEnd::TheShellItWasStartedFrom);
    }
    let mut is_an_ancestor: bool = false;
    for ancestor in &chain.ancestors {
        if ancestor.pid == record.pid && ancestor.started == record.started {
            is_an_ancestor = true;
            break;
        }
    }
    if is_an_ancestor {
        return Some(AHolderTheCommandMayNotEnd::AProcessAboveIt);
    }
    if spared == Some(SparedBy::RequesterUnit) {
        return Some(AHolderTheCommandMayNotEnd::ATaskOfTheUnitThatAsked);
    }
    return None;
}

/// What:
///  The sentence a person reads when a holder of the command's own namespace is one this command may not end,
///  with the state the removal is still in and the line to run again.
/// Why:
///  The owner's answer of 2026-12-02 makes this a refusal and not a hand-over:
///  the command names the holder and the line,
///  ends with the status of an unfinished removal,
///  and the person closes that shell or leaves the folder and runs the same line
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "A two-force removal stops and names its own shell").
///  The sentence names the process by its number and its command word,
///  the mount it holds the clone at,
///  the read that showed it holding,
///  and which of the four kinds it is in plain words,
///  so a person knows which process to move and which job to end.
///  The command word is another program's text,
///  and it enters the line through the escape for the parenthesis the sentence puts around it
///  (`AGENTS.md` rule `SYB`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(theRefusalOfAHolderTheCommandMayNotEndByName(slot, holder, kind, changed));
/// ```
pub(crate) fn the_refusal_of_a_holder_the_command_may_not_end_by_name(
    slot: &str,
    holder: &AHolderTheActWeighed,
    kind: AHolderTheCommandMayNotEnd,
    changed: WhatTheRemovalHasChanged,
) -> String {
    return format!(
        "two forces were given, and process {} ({}) holds the clone at {} through {}, and it is {}, so this command ended nothing.\n{}\nWays forward: {}; then run `{}` again.\n",
        holder.proved.pid,
        shown_so_it_cannot_rewrite_the_line(
            holder.command.as_str(),
            TheWrappingAroundTheName::Parentheses,
        ),
        the_points(holder),
        holder.how.said(),
        kind.said(),
        what_the_removal_has_changed(slot, changed),
        kind.the_way_out(),
        the_line_to_run_again(slot)
    );
}

/// What:
///  The sentence about a read the arm could not make before it weighed a holder,
///  with the state the removal is still in.
/// Why:
///  The pin of the command and the walk to the first process are what tell a holder this command may not end
///  from one it may,
///  so a removal whose own record or parent the kernel will not answer weighs nothing and ends nothing.
///  The sentence names the cause in the read's own words,
///  and the state is the one the caller states:
///  the worktree stands at its slot,
///  the plan is either the one this removal did not write or one an earlier run left,
///  and a lock the same command deleted is named above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${aHolderCouldNotBeWeighed(slot, why)}\n${whatTheRemovalHasChanged(slot, changed)}`
/// ```
pub(super) fn a_holder_could_not_be_weighed(
    slot: &str,
    why: &str,
    changed: WhatTheRemovalHasChanged,
) -> String {
    return format!(
        "two forces were given, and no holder of this removal could be weighed, because {why}, so nothing was ended.\n{}",
        what_the_removal_has_changed(slot, changed)
    );
}

/// What:
///  The clause about what the removal had already changed,
///  for the one sentence that names the processes it ended itself.
/// Why:
///  The clause of a clone still at its slot says nothing was changed and nothing was ended,
///  which is true of a refusal made before any signal
///  and false of the sentence that prints the lines of the holders it ended above the clause.
///  So that sentence asks for a claim it can check:
///  nothing was destroyed,
///  and the sentence itself is what says which processes went.
///  Both states of a clone still at its slot answer that one claim,
///  because a two-force removal that lost no lock stands in the state before any act of force
///  and makes its endings after that state was read:
///  the state and the endings are one message,
///  so the state's own "nothing was changed" would deny them.
///  The two disagree on one fact only,
///  the destruction plan an earlier run may have left,
///  and the clause names it.
///  The clause about the slot and the records is the sibling clause's own
///  (`the_refusal_sentences.rs`,
///  `the_state_of_the_slot_and_the_records`),
///  because neither state reads whether the clone is mounted
///  and a person's lock two forces deleted is named above this sentence.
///  A state whose clone never stands at its slot keeps the clause it had,
///  because no sentence after an ending reaches that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clause = whatTheRemovalHasChangedBesideTheEndings(slot, changed);
/// ```
pub(crate) fn what_the_removal_has_changed_beside_the_endings(
    slot: &str,
    changed: WhatTheRemovalHasChanged,
) -> String {
    // What: whether a destruction plan an earlier run left stands, which is the one fact the two states of a clone
    //       still at its slot disagree on here.
    // Why:  an ended process is a change no later command restores, so this clause claims only what it checked,
    //  nothing destroyed; a state whose clone has left its slot keeps the clause it had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const earlierPlanStands = changed.kind === 'the-clone-stands-at-its-slot' && changed.anEarlierRunsPlanStands;
    // if (changed.kind === 'the-clone-left-its-slot-and-a-plan-stands') return whatTheRemovalHasChanged(slot, changed);
    // ```
    let an_earlier_runs_plan_stands: bool = match changed {
        WhatTheRemovalHasChanged::NothingYet => false,
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands,
        } => an_earlier_runs_plan_stands,
        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands => {
            return what_the_removal_has_changed(slot, changed);
        }
    };
    // What: the clause about the slot and the records, in the shape the state it was handed answers.
    // Why:  a removal that made no act of force left the registration as it was, and one that may have deleted a lock
    //       under it says so rather than claiming it back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = theStateOfTheSlotAndTheRecords(slot, changed.kind !== 'nothing-yet');
    // ```
    return format!(
        "Nothing was destroyed: {state}, and {plan}.",
        state = the_state_of_the_slot_and_the_records(
            slot,
            !matches!(changed, WhatTheRemovalHasChanged::NothingYet)
        ),
        plan = the_plan_a_state_names(an_earlier_runs_plan_stands)
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_sentences_of_a_stop_before_the_plan_tests.rs"]
mod tests;
