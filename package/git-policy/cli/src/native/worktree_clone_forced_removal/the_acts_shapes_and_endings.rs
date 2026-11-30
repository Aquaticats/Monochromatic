//! What:
//!  The shapes the act's caller and its child both speak in,
//!  the weighing of the holders one fresh scan named,
//!  and the signal stage that ends the ones the command may end here.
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
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    ThePlanToReread,
    TheRestOfTheRemoval,
    WhereTheActWasMade,
};
use crate::worktree_clone_forced_removal::blocker_end::{
    Blocker,
    EndResult,
    SignalStage,
    TheRequestThatEndsHolders,
    TheRequestThisCannotServe,
    end_the_holders_the_request_names,
};
use crate::worktree_clone_forced_removal::caller_chain_walk::CallerChain;
use crate::worktree_clone_forced_removal::caller_property::CallerIdentity;
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::holder_endings::{
    HolderKind,
    ending_of,
    ends_blockers,
};
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::process_session_record::{
    ProcessRecord,
    ReadOutcome,
};
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    what_the_removal_has_changed,
};
use std::path::Path;

/// What:
///  One holder the act weighed,
///  with the record the protected set was compared against.
/// Why:
///  The pair the request names a task by and its session are read in one record,
///  and the protected set is a fact of that same record,
///  so the two decisions cannot describe two processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheActWeighed = { at; proved; protected };
/// ```
#[derive(Clone, Copy)]
pub(super) struct AHolderTheActWeighed<'a> {
    /// The scan's own line about the holder.
    pub(super) at: &'a str,
    /// The pair and kind the request names the task by.
    pub(super) proved: AHolderProvedEndable,
    /// Whether the command's protected set spares it.
    pub(super) protected: bool,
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
/// type TheActTheArmMakes = { slot; dataset; commonDir; datasetGuid; planPath; holders; reread; detached };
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = endHere(request, weighed, requester, sparesAUnit);
/// ```
pub(super) fn end_here(
    request: &TheActTheArmMakes<'_>,
    weighed: &[AHolderTheActWeighed<'_>],
    requester: &CallerIdentity,
    spares_a_unit: bool,
) -> Result<WhereTheActWasMade, AHolderItCannotEnd> {
    let _unit_spared: bool = spares_a_unit;
    let mut endable: Vec<AHolderProvedEndable> = Vec::with_capacity(weighed.len());
    for holder in weighed {
        if holder.protected {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and the holder at {} is the command's own session leader or one of its ancestors, so this command may not end it: nothing was ended.\n{}",
                    holder.at,
                    what_the_removal_has_changed(
                        request.slot,
                        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                    )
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
    let mut ended: Vec<String> = Vec::new();
    let mut left: Vec<String> = Vec::new();
    for (blocker, result) in &stage.endings {
        let at: &str = weighed
            .iter()
            .find(|holder| return holder.proved.pid == blocker.pid)
            .map(|holder| return holder.at)
            .unwrap_or("a namespace the scan named");
        match result {
            // What: a holder this removal ended, by the ask or by the kill.
            // Why:  a person reads which holder went and how it went, and that is the line the report prints.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ended.push(`two forces were given, so this removal ended the holder ${at} (${result.word()})`);
            // ```
            EndResult::ExitedAfterTheAsk | EndResult::Killed => ended.push(format!(
                "two forces were given, so this removal ended the holder {at} ({})",
                result.word()
            )),
            // What: a holder whose number named no process when the act pinned it, which means it left on its own.
            // Why:  a task that is no longer there holds nothing and is no failure of the act, and a person reads
            //       that it went rather than that the removal failed (the alpha.58 read's Finding 6).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ended.push(`two forces were given, and the holder ${at} had left on its own before the act pinned it (gone)`);
            // ```
            EndResult::Gone => ended.push(format!(
                "two forces were given, and the holder {at} had left on its own before the act pinned it ({})",
                result.word()
            )),
            // What: a holder the act could not end, which is a signal that was refused, a task that outlived the
            //       kill, or a proof that failed.
            // Why:  the sentence that stops the removal names every one of these, and the act ends none of them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // left.push(`the holder ${at} (${result.word()})`);
            // ```
            _other => left.push(format!("the holder {at} ({})", result.word())),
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

/// What:
///  One holder the account's own reads named,
///  with the record those reads took and the pair the request names it by.
/// Why:
///  The record is read once and answers two questions:
///  the pair the request names the task by,
///  and whether the command's own protected set spares it;
///  the read before the unmount takes the first,
///  and the act takes both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheReadCouldEnd = { at; record; proved };
/// ```
#[derive(Debug)]
pub(crate) struct AHolderTheReadCouldEnd<'a> {
    /// The scan's own line about the holder.
    pub(crate) at: &'a str,
    /// The record the read took of its task.
    pub(crate) record: ProcessRecord,
    /// The pair and kind the request names the task by.
    pub(crate) proved: AHolderProvedEndable,
}

/// What:
///  Read every holder the scan named and refuse the ones no read can prove endable:
///  a task whose number cannot be read from its folder,
///  a record the kernel will not answer,
///  and a kind the table does not end by ending its blockers.
/// Why:
///  This is the half of the weighing that needs no plan,
///  so the removal makes these refusals before it asks for the unmount,
///  while the worktree still stands at its slot,
///  and the act makes them again after the plan for a holder that appeared in between.
///  A holder whose task has gone holds nothing and owes no ending,
///  so it is left out of the answer rather than refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endable = theHoldersAReadCanEnd(holders, '/proc', readRecord, changed);   // throws AHolderItCannotEnd
/// ```
pub(crate) fn the_holders_a_read_can_end<'a, Read>(
    slot: &str,
    holders: &'a [AHolderTheScanNamed],
    records_root: &Path,
    read: &Read,
    changed: WhatTheRemovalHasChanged,
) -> Result<Vec<AHolderTheReadCouldEnd<'a>>, AHolderItCannotEnd>
where
    Read: Fn(i32) -> ReadOutcome,
{
    let mut endable: Vec<AHolderTheReadCouldEnd<'a>> = Vec::with_capacity(holders.len());
    for holder in holders {
        let Some(number) = holder
            .task
            .file_name()
            .and_then(|name| return name.to_str())
            .and_then(|text| return text.parse::<i32>().ok())
        else {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "the scan named a holder whose task this removal cannot read a number from ({}), so nothing was ended.\n{}",
                    holder.task.display(),
                    what_the_removal_has_changed(slot, changed)
                ),
            });
        };
        let record: ProcessRecord = match read(number) {
            ReadOutcome::Found(record) if !record.has_exited() => record,
            ReadOutcome::Found(_record) => continue,
            ReadOutcome::Gone => continue,
            ReadOutcome::Blind {
                errno,
                word,
            } => {
                return Err(AHolderItCannotEnd {
                    said: format!(
                        "the record of the holder's task {number} could not be read ({}: errno {errno}), so nothing was ended.\n{}",
                        word.word(),
                        what_the_removal_has_changed(slot, changed)
                    ),
                });
            }
        };
        let row = ending_of(if same_account(records_root, &holder.task) {
            HolderKind::SessionTask
        } else {
            HolderKind::OtherAccountTask
        })
        .map_err(|missing| {
            return AHolderItCannotEnd {
                said: format!("{missing}\n{}", what_the_removal_has_changed(slot, changed)),
            };
        })?;
        if !ends_blockers(row.ending) {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and the holder at {} is of kind {}, whose ending this build gives as {}: no signal was sent to any holder.\n{}",
                    holder.at,
                    row.kind.word(),
                    row.ending.word(),
                    what_the_removal_has_changed(slot, changed)
                ),
            });
        }
        endable.push(AHolderTheReadCouldEnd {
            at: holder.at.as_str(),
            proved: AHolderProvedEndable {
                kind: row.kind,
                pid: record.pid,
                started: record.started,
            },
            record,
        });
    }
    return Ok(endable);
}

/// What:
///  One holder per namespace the scan named,
///  with the pair the request names it by and whether the protected set spares it.
/// Why:
///  A holder whose task has gone holds nothing and owes no ending;
///  one whose record cannot be read is a blind read and refuses the whole act;
///  and one the table does not end by ending its blockers refuses before anything is sent.
///  The refusals are the ones the removal made before the unmount,
///  printed for the state the act meets, which is a clone already out of its slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const weighed = theHoldersTheScanNamed(request).map((holder) => ({ ...holder, protected: chain.spares(record) }));
/// ```
pub(super) fn weigh_the_holders<'a, Read>(
    request: &'a TheActTheArmMakes<'_>,
    read: &Read,
    chain: &CallerChain,
) -> Result<Vec<AHolderTheActWeighed<'a>>, AHolderItCannotEnd>
where
    Read: Fn(i32) -> ReadOutcome,
{
    let endable: Vec<AHolderTheReadCouldEnd<'a>> = the_holders_a_read_can_end(
        request.slot,
        request.holders,
        request.records_root,
        read,
        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
    )?;
    let mut weighed: Vec<AHolderTheActWeighed<'a>> = Vec::with_capacity(endable.len());
    for holder in endable {
        weighed.push(AHolderTheActWeighed {
            at: holder.at,
            proved: holder.proved,
            protected: the_command_may_not_end(chain, &holder.record),
        });
    }
    return Ok(weighed);
}

/// What:
///  Whether the command's own protected set names one holder,
///  so no process beneath the command may end it.
/// Why:
///  The set is the fifth answer's:
///  the command itself,
///  the command's session leader,
///  and every ancestor of the command,
///  and not every task of the session,
///  which is the older set a later round replaces with the requester's unit's tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spared = record.pid === chain.caller.pid || record.pid === chain.caller.session || chain.ancestors.some(a => a.pid === record.pid);
/// ```
pub(super) fn the_command_may_not_end(
    chain: &CallerChain,
    record: &ProcessRecord,
) -> bool {
    if record.pid == chain.caller.pid && record.started == chain.caller.started {
        return true;
    }
    if record.pid == chain.caller.session {
        return true;
    }
    return chain
        .ancestors
        .iter()
        .any(|ancestor| return ancestor.pid == record.pid && ancestor.started == record.started);
}

/// What:
///  One refusal of the signal stage as the act's own refusal,
///  with the state the removal is in when the stage answers.
/// Why:
///  The stage speaks in its own type and the act answers in one sentence a person reads,
///  so the stage's words travel whole and the clause about the clone's slot is added here,
///  where the act's own state is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = theRequestItCouldNotServe(slot, stageRefusal);
/// ```
fn the_request_it_could_not_serve(
    slot: &str,
    refusal: TheRequestThisCannotServe,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "{said}\n{changed}",
            said = refusal.said,
            changed = what_the_removal_has_changed(
                slot,
                WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
            )
        ),
    };
}

/// What:
///  Whether one holder's task runs as this account.
/// Why:
///  The account is the one fact a scan of this account may read about a task it did not start,
///  and it is what tells the table's same-account kind from another account's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = uidOf('/proc/self') === uidOf(holder.task);
/// ```
fn same_account(
    records_root: &Path,
    task: &Path,
) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let Ok(ours) = std::fs::metadata(records_root.join("self")) else {
        return false;
    };
    let Ok(theirs) = std::fs::metadata(task) else {
        return false;
    };
    return ours.uid() == theirs.uid();
}
