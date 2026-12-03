//! What:
//!  The shapes the act's caller and its child both speak in,
//!  and the signal stage that ends the ones the command may end here,
//!  with the line a person reads and the `blocker-ended` line for each ending,
//!  the entry the account's journal keeps of that line,
//!  and a line for each task the weighing could not read (issue 6821).
//! Why:
//!  The act and the child that takes the protected set out of the command's session
//!  both weigh holders and both end them,
//!  and two files that used each other would be a loop the folder's file-order rule refuses.
//!  So the shared shapes and the endings live here,
//!  before both,
//!  and the child is the only one of the three that rereads the plan.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const weighed = weighTheHolders(request, read, chain);
//! const made = endHere(request, weighed, couldNotWeigh, requester, sparesAUnit);
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    WhereTheActWasMade,
};
use crate::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::worktree_clone_forced_removal::blocker_end::{
    Blocker,
    EndResult,
    SignalStage,
    TheRequestThatEndsHolders,
    TheRequestThisCannotServe,
    end_the_holders_the_request_names,
};
use crate::worktree_clone_forced_removal::caller_property::CallerIdentity;
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::holder_endings::HolderKind;
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::the_acts_journal_lines::{
    ABlockersEnd,
    TheActsJournal,
};
use crate::worktree_clone_forced_removal::the_journal_entry_of_one_ending::the_line_and_its_entry;
use crate::worktree_clone_forced_removal::the_never_end_set::SparedBy;
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    the_line_to_run_again,
    what_the_removal_has_changed,
    why_no_count_ends_it,
};
use crate::worktree_clone_forced_removal::the_stop_of_one_locked_unit::TheStopsTheActMakes;
use crate::worktree_clone_forced_removal::the_stops_the_act_makes::{
    StopsTheLockedUnits,
    TheStopsThroughTheAccountsManager,
};
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::HowItHolds;
use crate::worktree_clone_forced_removal::the_tasks_the_act_weighs::ATaskTheActCouldNotWeigh;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
/// What:
///  `Path` is a borrowed view of a path's own bytes
///  (its siblings are `PathBuf`,
///  which owns such a path and can grow,
///  and `&str`,
///  which must be UTF-8 text).
/// Why:
///  The sentence hands the slot to the delegation that quotes it,
///  and that delegation reads a path,
///  so the slot's own bytes reach the quoter through this borrowed view and are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string the runtime keeps as bytes; there is no owning/borrowing split.
/// ```
use std::path::Path;

/// What:
///  End the holders this command may end,
///  and answer the lines its report prints.
/// Why:
///  The request is served whole or not at all,
///  the pin of the requester is the authority of every signal,
///  and a holder that outlasted `SIGKILL` or could not be proved stops the act
///  with the word the design gives it rather than going on.
///  A holder the never-end set's own half holds refuses the whole act,
///  and the one half that is a route is the requester's own unit read by the
///  child the command detached:
///  the child sits in neither the recorded session nor the recorded ancestry,
///  so it may end the task the command could not.
///  Each ending leaves two lines:
///  the sentence a person reads,
///  which names the process by its number and its
///  command word,
///  the namespace it stood in and the read that showed it held
///  the clone,
///  and the `blocker-ended` line,
///  which the report prints or the child's lines file carries,
///  and which is also the one entry the account's journal keeps of that ending,
///  because the project made the journal the record of who a forced removal ended
///  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md:108-110`).
///  The line and the entry are built from one value,
///  so the two cannot disagree about who was ended.
///  A task the weighing could not read is one of those lines too,
///  and it comes first:
///  it says nothing was ended for it,
///  so a person reads what was passed over before what was done
///  (issue 6821).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = endHere(request, weighed, couldNotWeigh, requester, detached);   // the release's own stop
/// ```
pub(super) fn end_here(
    request: &TheActTheArmMakes<'_>,
    weighed: &[AHolderTheActWeighed],
    could_not_weigh: &[ATaskTheActCouldNotWeigh],
    requester: &CallerIdentity,
    detached: bool,
) -> Result<WhereTheActWasMade, AHolderItCannotEnd> {
    return end_here_with_stops(
        request,
        weighed,
        could_not_weigh,
        requester,
        detached,
        &TheStopsThroughTheAccountsManager,
    );
}

/// What:
///  The same act,
///  with the answers a locked holder's stop is built from stated by the caller.
/// Why:
///  A control may ask no service manager anything and a test build answers neither
///  of this session's two places,
///  so a control that shows what the act does with a locked unit states the stop's
///  own six answers,
///  and the release passes the ones its own manager answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = endHereWithStops(request, weighed, couldNotWeigh, requester, detached, stops);
/// ```
pub(super) fn end_here_with_stops(
    request: &TheActTheArmMakes<'_>,
    weighed: &[AHolderTheActWeighed],
    could_not_weigh: &[ATaskTheActCouldNotWeigh],
    requester: &CallerIdentity,
    detached: bool,
    stops: &dyn StopsTheLockedUnits,
) -> Result<WhereTheActWasMade, AHolderItCannotEnd> {
    // What: the lines of the tasks this act could not weigh, which its report prints whether or not it ends anything.
    // Why:  the removal goes on without them and signals nothing to them, so a person learns from this line that a
    //       task may still hold the clone (issue 6821, and the record that took that option).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unweighed = couldNotWeigh.map((task) => task.said());
    // ```
    let unweighed: Vec<String> = could_not_weigh
        .iter()
        .map(|task| return task.said())
        .collect();
    let mut endable: Vec<AHolderProvedEndable> = Vec::with_capacity(weighed.len());
    for holder in weighed {
        if let Some(half) = holder.spared {
            // What: the one half of the set the detached child may end is the unit that asked, and only there.
            // Why:  the command cannot end the job it prints into, so the child the fifth answer describes is what
            //  ends a task of the unit that asked; the manager, the first process and every group above the unit are
            //  refused by both reads, because no force count ends them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (holder.spared && !(detached && holder.spared === 'requester-unit')) throw refusal(holder);
            // ```
            if !(detached && half == SparedBy::RequesterUnit) {
                // What: the sentence of a holder a half of the never-end set spares, with the reason the half gives
                //       first and the state of the slot after it.
                // Why:  the reason was the format string's seventh argument while its sixth was the state's clause,
                //  so a person read the state where the reason belongs and the reason on a line of its own,
                //  and then a state that claimed nothing else changed of a clone already unmounted
                //  (the second-pass read of `0.6.1-alpha.59`, finding M2).
                //  The words are built by `the_refusal_of_a_holder_a_half_spares`, because the act that ends a path
                //  holder before the plan refuses the same holder with the same sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new AHolderItCannotEnd(refusalOfAHolderAHalfSpares(slot, holder, half, TheCloneLeftItsSlotAndAPlanStands));
                // ```
                return Err(AHolderItCannotEnd {
                    said: the_refusal_of_a_holder_a_half_spares(
                        request.slot,
                        holder,
                        half,
                        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
                    ),
                });
            }
        }
        if holder.protected && !detached {
            // What: the sentence of a holder this command may not end in place, with the state of the slot after it.
            // Why:  the session the command prints into and the processes above it are the child's to end and never
            //  the command's, and the words are built by `the_refusal_of_a_holder_the_command_may_not_end` for the
            //  same reason the half above is built where it is: the act before the plan refuses the same holder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new AHolderItCannotEnd(refusalOfAHolderTheCommandMayNotEnd(slot, holder, TheCloneLeftItsSlotAndAPlanStands));
            // ```
            return Err(AHolderItCannotEnd {
                said: the_refusal_of_a_holder_the_command_may_not_end(
                    request.slot,
                    holder,
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
                ),
            });
        }
        // What: a locked holder that is a service unit of this account's own manager is left to the stop below, which
        //       names that unit to the manager rather than signalling it.
        // Why:  the table gives that kind the manager's stop, and the signal stage refuses a request naming it whole,
        //  so a list that carried it would end no holder at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (holder.proved.kind === 'locked-unit-holder') continue;
        // ```
        if holder.proved.kind == HolderKind::LockedUnitHolder {
            continue;
        }
        endable.push(holder.proved);
    }
    // What: the units this removal stops through this account's own manager, and the tasks it ends where a stop did
    //       not end its unit.
    // Why:  the stop is an act, and every refusal this act can make from a read has now been made: a holder the
    //  never-end set spares and a holder the command may not end have each returned above, and this is the first
    //  moment the owner's order allows a stop
    //  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    //  "Refuse first (Recommended)").
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopped = stops.theStopTheLockedUnits({ slot: request.slot, weighed, journal: { dataset: request.dataset, nonce: requester.nonce }, requester: { pid: requester.pid, started: requester.started } });   // throws
    // ```
    let stopped: Vec<String> = stops.the_stop_the_locked_units(&TheStopsTheActMakes {
        slot: request.slot,
        weighed,
        journal: TheActsJournal {
            dataset: request.dataset,
            nonce: &requester.nonce,
        },
        requester: Blocker {
            pid: requester.pid,
            started: requester.started,
        },
    })?;
    if endable.is_empty() {
        return Ok(WhereTheActWasMade::InThisCommand {
            lines: the_unweighed_and_then_the_endings(unweighed, stopped),
        });
    }
    let window: TimeoutWindow = TimeoutWindow::of_the_constants().map_err(|refusal| {
        return AHolderItCannotEnd {
            said: refusal.to_string(),
        };
    })?;
    let stage: SignalStage = end_the_holders_the_request_names(
        &TheRequestThatEndsHolders {
            requester: Blocker {
                pid: requester.pid,
                started: requester.started,
            },
            holders: endable.as_slice(),
        },
        window,
        std::thread::sleep,
    )
    .map_err(|refusal| return the_request_it_could_not_serve(request.slot, refusal))?;
    // What: every ending the stage answered, collected before any of them is judged.
    // Why:  an act that ended one holder and stopped at another still owes the person the line of what it
    //       ended, and a return at the first ending that is no end drops that line with the local list
    //       (the alpha.58 read's Finding 6).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended: string[] = []; const left: string[] = [];
    // for (const [blocker, result] of stage.endings) { ... }
    // ```
    // What: the two repeated fields of the `blocker-ended` line, the clone and the request the act answers.
    // Why:  a line without its request could not be tied to what asked for it, and the request of record is the one
    //  the plan holds, which the act's own identity carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const journal = { dataset: request.dataset, nonce: requester.nonce };
    // ```
    let journal: TheActsJournal<'_> = TheActsJournal {
        dataset: request.dataset,
        nonce: &requester.nonce,
    };
    let mut ended: Vec<String> = Vec::new();
    let mut left: Vec<String> = Vec::new();
    for (blocker, result) in &stage.endings {
        let Some(holder) = weighed
            .iter()
            .find(|holder| return holder.proved.pid == blocker.pid)
        else {
            continue;
        };
        match result {
            // What: a holder this removal ended, by the ask, by the kill, or by having gone on its own.
            // Why:  a person reads which process went, what it was, where it stood and how it went, and the
            //  `blocker-ended` line keeps the same facts in the record's own fields; a holder that left on its own is no
            //  failure of the act.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ended.push(theLineOfOneEnding(holder, result));
            // ended.push(journal.blockerEnded({ ...holder, foundBy: holder.how, result }));
            // ```
            EndResult::ExitedAfterTheAsk | EndResult::Killed | EndResult::Gone => {
                ended.push(the_line_of_one_ending(holder, *result));
                // What: the one value every fact of this ending comes from.
                // Why:  the line the report prints and the entry the journal keeps are both built from it,
                //       so the two cannot name another process, another read or another end.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const one = { namespace: holder.namespace, mountId: holder.mounts[0]?.mountId, pid: holder.proved.pid, started: holder.proved.started, session: holder.session, foundBy: holder.how.word(), signals: theSignalsOf(result), result };
                // ```
                let one: ABlockersEnd<'_> = ABlockersEnd {
                    namespace: holder.namespace.as_str(),
                    mount_id: holder.mounts.first().map(|mount| return mount.mount_id),
                    pid: holder.proved.pid,
                    started: holder.proved.started,
                    session: holder.session,
                    found_by: holder.how.word(),
                    signals: the_signals_of(*result),
                    result: *result,
                };
                // What: the `blocker-ended` line of this ending, and the one journal entry that records it.
                // Why:  one call builds the line and files the entry, so this act cannot print the line and
                //       leave the project's record of who it ended with a hole in it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const line = theLineAndItsEntry(journal, one);
                // ```
                let line: String = the_line_and_its_entry(&journal, &one);
                ended.push(line);
            }
            // What: a holder the act could not end, which is a signal that was refused, a task that outlived the
            //       kill, or a proof that failed.
            // Why:  the sentence that stops the removal names every one of these, and the act ends none of them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // left.push(`the holder ${at} (${result.word()})`);
            // ```
            _other => left.push(format!(
                "process {} ({}) in mount namespace {} ({})",
                holder.proved.pid,
                shown_so_it_cannot_rewrite_the_line(
                    holder.command.as_str(),
                    TheWrappingAroundTheName::Parentheses,
                ),
                holder.namespace,
                result.word()
            )),
        }
    }
    if stage.caller_gone {
        return Err(AHolderItCannotEnd {
            said: the_act_that_could_not_end_every_holder(
                request,
                ended.as_slice(),
                left.as_slice(),
                true,
            ),
        });
    }
    if !left.is_empty() {
        return Err(AHolderItCannotEnd {
            said: the_act_that_could_not_end_every_holder(
                request,
                ended.as_slice(),
                left.as_slice(),
                false,
            ),
        });
    }
    // What: the lines of this act's stops in front of the lines of the holders it ended, after the tasks it could not
    //       weigh.
    // Why:  a person reads what was passed over, then what was stopped, then what was signalled, which is the order the
    //  removal acted in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { made: 'in-this-command', lines: [...unweighed, ...stopped, ...ended] };
    // ```
    let mut stops_and_endings: Vec<String> = stopped;
    stops_and_endings.extend(ended);
    return Ok(WhereTheActWasMade::InThisCommand {
        lines: the_unweighed_and_then_the_endings(unweighed, stops_and_endings),
    });
}

/// What:
///  The lines of the tasks the act could not weigh,
///  and then the lines of the endings it made.
/// Why:
///  A task the act could not weigh may be the one that still holds the clone,
///  so its line comes before what the act did,
///  and the two are one list because the report prints one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = [...unweighed, ...endings];
/// ```
fn the_unweighed_and_then_the_endings(
    unweighed: Vec<String>,
    endings: Vec<String>,
) -> Vec<String> {
    let mut lines: Vec<String> = unweighed;
    lines.extend(endings);
    return lines;
}

/// What:
///  The sentence a person reads about one holder this removal ended.
/// Why:
///  It names the process by its number and its command word,
///  the namespace it stood in,
///  where that namespace kept the clone,
///  the read that showed it held the clone,
///  and what became of it,
///  which is what the design says the record of an ending carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `two forces were given, so this removal ended process ${pid} (${command}) in mount namespace ${ns} ...`;
/// ```
pub(super) fn the_line_of_one_ending(
    holder: &AHolderTheActWeighed,
    result: EndResult,
) -> String {
    // What: the command word as a sentence may show it: one parenthesis wrapping, escaped.
    // Why:  the name is another program's text, and it lands in a line a person reads to find that program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = shownSoItCannotRewriteTheLine(holder.command, TheWrappingAroundTheName.Parentheses);
    // ```
    let shown_command: String = shown_so_it_cannot_rewrite_the_line(
        holder.command.as_str(),
        TheWrappingAroundTheName::Parentheses,
    );
    // What: the clause that says why this process was a holder of the clone.
    // Why:  a locked namespace's copy is freed by its tasks rather than by anything the task itself holds, and a
    //  sentence that said the task held it in a directory would be false of that row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = holder.how === 'locked-namespace' ? `...` : `which held the clone at ${points} through ${holder.how.said()}`;
    // ```
    let why: String = match holder.how {
        HowItHolds::LockedNamespace => format!(
            "because the kernel locked that namespace's copy of the clone at {}, so its tasks are what free it",
            the_points(holder)
        ),
        other => format!(
            "which held the clone at {} through {}",
            the_points(holder),
            other.said()
        ),
    };
    return format!(
        "two forces were given, so this removal ended process {} ({shown_command}) in mount namespace {}, {why} ({})",
        holder.proved.pid,
        holder.namespace,
        result.word()
    );
}

/// What:
///  The signals one ending answers.
/// Why:
///  The `blocker-ended` line's `signals` field says how the holder left,
///  on the ask or by the kill,
///  and a holder the kernel reported gone was sent none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signals = result === 'killed' ? ['TERM','KILL'] : result === 'gone' ? [] : ['TERM'];
/// ```
pub(super) fn the_signals_of(result: EndResult) -> &'static [&'static str] {
    return match result {
        EndResult::Killed => THE_ASK_AND_THE_KILL,
        EndResult::Gone => &[],
        EndResult::ExitedAfterTheAsk | EndResult::Survived | EndResult::Unproven => THE_ASK_ALONE,
    };
}

/// The signals one holder was sent,
/// in the order it was sent them.
pub(crate) const THE_ASK_ALONE: &[&str] = &["TERM"];

/// The signals one holder that ignored the ask was sent.
pub(crate) const THE_ASK_AND_THE_KILL: &[&str] = &["TERM", "KILL"];

/// What:
///  Where one holder namespace keeps the clone,
///  as that namespace spells it.
/// Why:
///  A sentence that named only the namespace's number would not say which
///  folder the clone stood in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const points = holder.mounts.map((m) => m.mountPoint).join(', ');
/// ```
pub(super) fn the_points(holder: &AHolderTheActWeighed) -> String {
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        points.push(mount.mount_point.display().to_string());
    }
    return points.join(", ");
}

/// What:
///  One refusal the signal stage answered,
///  in the sentence the act files.
/// Why:
///  The stage refuses a request whole,
///  so nothing was sent and the sentence says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = { said: stageRefusal.said };
/// ```
fn the_request_it_could_not_serve(
    slot: &str,
    refusal: TheRequestThisCannotServe,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "{}\n{}",
            refusal.said,
            what_the_removal_has_changed(
                slot,
                WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
            )
        ),
    };
}

/// What:
///  The sentence a person reads when one holder is spared by a half of the never-end set,
///  with the state the removal is in at the moment the sentence is printed.
/// Why:
///  Two acts of one removal refuse this holder:
///  the act after the plan,
///  where the clone has left its slot,
///  and the act that ends the path holders of the command's own namespace before the plan,
///  where it still stands mounted.
///  The words are one sentence and the state is the caller's,
///  so a person never reads a state the removal is not in.
///  The command word is another program's text,
///  and it enters the line through the escape for the parenthesis the sentence puts around it
///  (`AGENTS.md` rule `SYB`).
///  One half of the set owes a person the line to run again:
///  a locked holder of the unit the command itself runs in is freed by ending
///  that job,
///  and the owner's answer of 2026-12-02 has the refusal name it
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "A two-force removal stops and names its own shell").
///  The line is the one the refusal for the command's own shell prints,
///  built by the same function from the same slot,
///  so the two refusals say it one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(refusalOfAHolderAHalfSpares(slot, holder, half, changed));
/// ```
pub(super) fn the_refusal_of_a_holder_a_half_spares(
    slot: &str,
    holder: &AHolderTheActWeighed,
    half: SparedBy,
    changed: WhatTheRemovalHasChanged,
) -> String {
    return format!(
        "two forces were given, and process {} ({}) in mount namespace {} holds the clone at {} through {}, and {}: nothing was ended.\n{}{}",
        holder.proved.pid,
        shown_so_it_cannot_rewrite_the_line(
            holder.command.as_str(),
            TheWrappingAroundTheName::Parentheses,
        ),
        holder.namespace,
        the_points(holder),
        holder.how.said(),
        why_no_count_ends_it(half, holder.spared_by_group.as_str()),
        what_the_removal_has_changed(slot, changed),
        the_job_to_end_and_the_line_again(slot, half)
    );
}

/// What:
///  The clause one half of the never-end set adds to its refusal:
///  the act that frees the copy,
///  and the command a person runs again,
///  as one more line of the sentence,
///  or nothing for the halves no act of a person frees.
/// Why:
///  A refusal is only useful if it names the very words to type,
///  and the person's command is the removal this refusal came from.
///  The line is the one the refusal for the command's own shell prints
///  (`the_refusal_sentences.rs`,
///  `the_line_to_run_again`),
///  built from the same slot by the same function,
///  so the two refusals say it one way.
///  The other three halves are ended by no count at all:
///  the command itself,
///  the manager and every group above the unit,
///  and the machine's first process,
///  so a person who ran the same line again would meet the same holder,
///  and their sentences carry no line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const again = half === 'requester-unit' ? `\nEnd the job named above, which is a task of that unit, and then run \`${theLineToRunAgain(slot)}\` again.\n` : '';
/// ```
fn the_job_to_end_and_the_line_again(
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
///  The sentence a person reads when one holder is the command's own session leader
///  or one of its ancestors,
///  with the state the removal is in at the moment the sentence is printed.
/// Why:
///  Ending either would end the job that asked,
///  so the command may not,
///  and the child it detaches is the one that can;
///  the two acts that may meet such a holder print one sentence,
///  and the state clause is the caller's for the reason the half's sentence gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(refusalOfAHolderTheCommandMayNotEnd(slot, holder, changed));
/// ```
pub(super) fn the_refusal_of_a_holder_the_command_may_not_end(
    slot: &str,
    holder: &AHolderTheActWeighed,
    changed: WhatTheRemovalHasChanged,
) -> String {
    return format!(
        "two forces were given, and process {} ({}) in mount namespace {} holds the clone at {} through {}, and that process is this command's own session leader or one of its ancestors, so this command may not end it: nothing was ended.\n{}",
        holder.proved.pid,
        shown_so_it_cannot_rewrite_the_line(
            holder.command.as_str(),
            TheWrappingAroundTheName::Parentheses,
        ),
        holder.namespace,
        the_points(holder),
        holder.how.said(),
        what_the_removal_has_changed(slot, changed)
    );
}

/// What:
///  The sentence a person reads when the act ended some of the holders a scan named and not others.
/// Why:
///  A stranger has to tell three things apart from one line:
///  what this act ended,
///  what it did not end,
///  and the state the removal is in,
///  which is a clone already unmounted from its slot with its destruction plan written and nothing destroyed.
///  A sentence that said only "nothing else was changed" was false of the slot and named no holder it ended
///  (the alpha.58 read's Findings 6 and 10).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(theActThatCouldNotEndEveryHolder(request, ended, left, requesterWent));
/// ```
pub(super) fn the_act_that_could_not_end_every_holder(
    request: &TheActTheArmMakes<'_>,
    ended: &[String],
    left: &[String],
    the_requester_went: bool,
) -> String {
    // What: what this act ended, as the lines that would have gone into the report.
    // Why:  a person who reads that the act stopped has to know what it already did, because no later command
    //       restores a process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const itEnded = ended.length === 0 ? 'It ended no holder.' : `It ended:\n${ended.join('\n')}`;
    // ```
    let it_ended: String = if ended.is_empty() {
        String::from("It ended no holder.")
    } else {
        format!("It ended:\n{}", ended.join("\n"))
    };
    // What: why no further signal was sent, in this act's own cause.
    // Why:  a requester that went and a holder that would not end are two states a person meets with two
    //       different next acts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = theRequesterWent ? '...' : '...';
    // ```
    let why: &'static str = if the_requester_went {
        "The process that asked for this removal went before the act had ended every holder, so no further signal was sent; a holder the act had already asked may have ended, and this line cannot say which."
    } else {
        "The act stops at a holder it could not end, and no further signal is sent."
    };
    // What: the slot as one shell word, quoted where the text becomes a command and nowhere earlier.
    // Why:  a slot is a folder name a person typed and may hold a space, a quote, a `$`, a backtick or a line break,
    //       so two commands that print it bare tell the person to run something other than what the sentence says.
    // Gotcha: this folder asks the delegation the crate keeps beside the quoter, for the reason the line that names
    //       a child of this act gives: `rust/folder-uses-links` closes this folder against the quoter's own folder,
    //       and the delegation decides no spelling of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(Path.from(request.slot));
    // ```
    let quoted_slot: String = crate::stale_ref_lock_message::shell_quote(Path::new(request.slot));
    return format!(
        "two forces were given, and this removal of the slot `{slot}` ({dataset}) could not end every holder the holder scan named.\n\
         {why}\n\
         {it_ended}\n\
         It did not end:\n{left}\n\
         Nothing was destroyed: this command had already unmounted the clone from `{slot}` and written its destruction plan, and that plan stands. Every holder named as not ended still holds what it held.\n\
         Ways forward: read the holders named above, release each one, and run `git worktree remove -- {quoted_slot}` again, which adopts that plan and proves every name in it again before it destroys anything; `git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` puts the clone back at its slot while the plan records nothing destroyed, and it restores none of the processes this act ended.\n",
        left = left.join("\n"),
        slot = request.slot,
        dataset = request.dataset
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_acts_shapes_and_endings_tests.rs"]
mod tests;
