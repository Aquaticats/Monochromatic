//! What:
//!  The shapes the act's caller and its child both speak in,
//!  and the signal stage that ends the ones the command may end here,
//!  with the line a person reads and the journal line for each ending.
//! Why:
//!  The act and the child that takes the protected set out of the command's session
//!  both weigh holders and both end them,
//!  and two files that used each other would be a loop the folder's file-order rule refuses.
//!  So the shared shapes and the endings live here, before both,
//!  and the child is the only one of the three that rereads the plan.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const weighed = weighTheHolders(request, read, chain);
//! const made = endHere(request, weighed, requester, sparesAUnit);
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::TheClaimTheChildTakesOver;
use crate::foundation::the_holders_a_forced_removal_hands_over::TheForcedActsTrace;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    ThePlanToReread,
    TheRestOfTheRemoval,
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
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::the_acts_journal_lines::{
    ABlockersEnd,
    TheActsJournal,
};
use crate::worktree_clone_forced_removal::the_never_end_set::SparedBy;
use crate::worktree_clone_forced_removal::the_refusal_sentences::why_no_count_ends_it;
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
};
use std::path::Path;

/// What:
///  One holder the act weighed,
///  with every read that decides what happens to it.
/// Why:
///  The pair the request names a task by,
///  the read that showed it holds the clone,
///  the half of the never-end set that spared it,
///  and whether it is one of the processes the command may not end in place
///  are all facts of one read of one task,
///  so the two decisions cannot describe two processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheActWeighed = { at; namespace; mounts; proved; command; session; how; protected; spared; sparedByGroup };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AHolderTheActWeighed {
    /// The scan's own line about the namespace.
    pub(super) at: String,
    /// The mount namespace's kernel identity.
    pub(super) namespace: String,
    /// The mounts of the clone the namespace holds,
    /// which the act's line names.
    pub(super) mounts: Vec<AHeldMount>,
    /// The pair and kind the request names the task by.
    pub(super) proved: AHolderProvedEndable,
    /// The kernel's name for the process,
    /// which the line a person reads names beside its number.
    pub(super) command: String,
    /// The session the process belongs to,
    /// which the journal line carries.
    pub(super) session: i32,
    /// The read that showed this process holds the clone.
    pub(super) how: HowItHolds,
    /// Whether the command's own session or an ancestor of it names this process,
    /// which is the state the detach exists for.
    pub(super) protected: bool,
    /// The half of the never-end set that spared it,
    /// which is a refusal in the command's read and a route in the child's.
    pub(super) spared: Option<SparedBy>,
    /// The unit or control group a refusal names for the half that spared it,
    /// which is the set's own answer and not a caller's guess.
    pub(super) spared_by_group: String,
}

/// What:
///  Everything the arm needs to make the act once for one removal.
/// Why:
///  The order hands the plan and the clone,
///  the scan hands the holders,
///  and the arm's own read decides whether it acts here or in a child,
///  so one value carries the whole question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheActTheArmMakes = { slot; dataset; commonDir; datasetGuid; holders; reread; rest; recordsRoot; detached; blind; namespaces; claim; trace };
/// ```
pub(crate) struct TheActTheArmMakes<'a> {
    /// The slot the removal is about.
    pub(crate) slot: &'a str,
    /// The clone's dataset name.
    pub(crate) dataset: &'a str,
    /// The checkout whose plans folder holds the plan the child rereads.
    pub(crate) common_dir: &'a Path,
    /// The clone's GUID.
    pub(crate) dataset_guid: u64,
    /// One entry per holder namespace the scan found.
    pub(crate) holders: &'a [AHolderTheScanNamed],
    /// The removal's own reader of the plan the child rereads.
    pub(crate) reread: &'a dyn Fn(&ThePlanToReread<'_>) -> Result<(), String>,
    /// The rest of this removal, which the detached child makes.
    pub(crate) rest: &'a dyn TheRestOfTheRemoval,
    /// The tree the kernel's process records are read under.
    pub(crate) records_root: &'a Path,
    /// Whether this call is the detached child's own,
    /// which sits in neither the command's session nor its ancestry.
    pub(crate) detached: bool,
    /// The reads a scan could not make that say it did not read every namespace
    /// it meant to,
    /// one sentence each,
    /// which refuse the act before any signal.
    pub(crate) blind: &'a [String],
    /// The reads of a holder namespace's tasks,
    /// which a release answers from `/proc` and a control states.
    pub(crate) namespaces: &'a dyn AHolderNamespacesTasks,
    /// The claim the command holds on the slot,
    /// which the detached child takes over before it acts.
    pub(crate) claim: TheClaimTheChildTakesOver,
    /// The two files the child files its answer and its own lines in,
    /// and the request its answer names.
    pub(crate) trace: TheForcedActsTrace<'a>,
}

/// What:
///  End the holders this command may end,
///  and answer the lines its report prints.
/// Why:
///  The request is served whole or not at all,
///  the pin of the requester is the authority of every signal,
///  and a holder that outlasted `SIGKILL` or could not be proved stops the act
///  with the word the design gives it rather than going on.
///  A holder the never-end set spared refuses the whole act,
///  and the one half that is a route is the requester's own unit read by the
///  child the command detached:
///  the child sits in neither the recorded session nor the recorded ancestry,
///  so it may end the task the command could not.
///  Each ending leaves two lines:
///  the sentence a person reads, which names the process by its number and its
///  command word, the namespace it stood in and the read that showed it held
///  the clone,
///  and the journal's own `blocker-ended` line, which the design makes the
///  record of who a forced removal ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = endHere(request, weighed, requester, detached);
/// ```
pub(super) fn end_here(
    request: &TheActTheArmMakes<'_>,
    weighed: &[AHolderTheActWeighed],
    requester: &CallerIdentity,
    detached: bool,
) -> Result<WhereTheActWasMade, AHolderItCannotEnd> {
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
                return Err(AHolderItCannotEnd {
                    said: format!(
                        "two forces were given, and process {} ({}) in mount namespace {} holds the clone at {} through {}, and {}: nothing was ended and nothing else was changed",
                        holder.proved.pid,
                        shown_so_it_cannot_rewrite_the_line(
                            holder.command.as_str(),
                            TheWrappingAroundTheName::Parentheses,
                        ),
                        holder.namespace,
                        the_points(holder),
                        holder.how.said(),
                        why_no_count_ends_it(half, holder.spared_by_group.as_str())
                    ),
                });
            }
        }
        if holder.protected && !detached {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and process {} ({}) in mount namespace {} holds the clone at {} through {}, and that process is this command's own session leader or one of its ancestors, so this command may not end it: nothing was ended",
                    holder.proved.pid,
                    shown_so_it_cannot_rewrite_the_line(
                        holder.command.as_str(),
                        TheWrappingAroundTheName::Parentheses,
                    ),
                    holder.namespace,
                    the_points(holder),
                    holder.how.said()
                ),
            });
        }
        endable.push(holder.proved);
    }
    if endable.is_empty() {
        return Ok(WhereTheActWasMade::InThisCommand {
            lines: Vec::new(),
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
    .map_err(|refusal| return the_request_it_could_not_serve(refusal))?;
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
    // What: the journal's two repeated fields, the clone and the request the act answers.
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
            // Why:  a person reads which process went, what it was, where it stood and how it went, and the journal
            //  keeps the same facts in the record's own fields; a holder that left on its own is no failure of the act.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ended.push(theLineOfOneEnding(holder, result));
            // ended.push(journal.blockerEnded({ ...holder, foundBy: holder.how, result }));
            // ```
            EndResult::ExitedAfterTheAsk | EndResult::Killed | EndResult::Gone => {
                ended.push(the_line_of_one_ending(holder, *result));
                ended.push(journal.a_blocker_ended(&ABlockersEnd {
                    namespace: holder.namespace.as_str(),
                    mount_id: holder.mounts.first().map(|mount| return mount.mount_id),
                    pid: holder.proved.pid,
                    started: holder.proved.started,
                    session: holder.session,
                    found_by: holder.how.word(),
                    signals: the_signals_of(*result),
                    result: *result,
                }));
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
    return Ok(WhereTheActWasMade::InThisCommand {
        lines: ended,
    });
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
fn the_line_of_one_ending(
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
///  The journal's `signals` field is what says whether the holder left on the
///  ask or had to be killed,
///  and a holder the kernel reported gone was sent none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signals = result === 'killed' ? ['TERM','KILL'] : result === 'gone' ? [] : ['TERM'];
/// ```
fn the_signals_of(result: EndResult) -> &'static [&'static str] {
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
fn the_points(holder: &AHolderTheActWeighed) -> String {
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
fn the_request_it_could_not_serve(refusal: TheRequestThisCannotServe) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: refusal.said,
    };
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
    return format!(
        "two forces were given, and this removal of the slot `{slot}` ({dataset}) could not end every holder the holder scan named.\n\
         {why}\n\
         {it_ended}\n\
         It did not end:\n{left}\n\
         Nothing was destroyed: this command had already unmounted the clone from `{slot}` and written its destruction plan, and that plan stands. Every holder named as not ended still holds what it held.\n\
         Ways forward: read the holders named above, release each one, and run `git worktree remove {slot}` again, which adopts that plan and proves every name in it again before it destroys anything; `git monochromatic-git-policy-cli cancel-worktree-removal {slot}` puts the clone back at its slot while the plan records nothing destroyed, and it restores none of the processes this act ended.\n",
        left = left.join("\n"),
        slot = request.slot,
        dataset = request.dataset
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_acts_shapes_and_endings_tests.rs"]
mod tests;
