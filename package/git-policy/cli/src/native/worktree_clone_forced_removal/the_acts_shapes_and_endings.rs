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
                    "two forces were given, and the holder at {} is the command's own session leader or one of its ancestors, so this command may not end it: nothing was ended",
                    holder.at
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
    if stage.caller_gone {
        return Err(AHolderItCannotEnd {
            said: format!(
                "the process that asked for the removal of {} went before the act ended its holders, so no further signal was sent and nothing else was changed",
                request.slot
            ),
        });
    }
    let mut lines: Vec<String> = Vec::new();
    for (blocker, result) in &stage.endings {
        let at: &str = weighed
            .iter()
            .find(|holder| return holder.proved.pid == blocker.pid)
            .map(|holder| return holder.at)
            .unwrap_or("a namespace the scan named");
        if *result != EndResult::ExitedAfterTheAsk && *result != EndResult::Killed {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and the holder {at} was not ended ({}): nothing further was sent and nothing else was changed",
                    result.word()
                ),
            });
        }
        lines.push(format!(
            "two forces were given, so this removal ended the holder {at} ({})",
            result.word()
        ));
    }
    return Ok(WhereTheActWasMade::InThisCommand {
        lines,
    });
}

/// What:
///  One holder per namespace the scan named,
///  with the pair the request names it by and whether the protected set spares it.
/// Why:
///  A holder whose task has gone holds nothing and owes no ending;
///  one whose record cannot be read is a blind read and refuses the whole act;
///  and one the table does not end by ending its blockers refuses before anything is sent.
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
    let mut weighed: Vec<AHolderTheActWeighed<'a>> = Vec::with_capacity(request.holders.len());
    for holder in request.holders {
        let Some(number) = holder
            .task
            .file_name()
            .and_then(|name| return name.to_str())
            .and_then(|text| return text.parse::<i32>().ok())
        else {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "the scan named a holder whose task this removal cannot read a number from ({}), so nothing was ended",
                    holder.task.display()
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
                        "the record of the holder's task {number} could not be read ({}: errno {errno}), so nothing was ended",
                        word.word()
                    ),
                });
            }
        };
        let row = ending_of(if same_account(request.records_root, &holder.task) {
            HolderKind::SessionTask
        } else {
            HolderKind::OtherAccountTask
        })
        .map_err(|missing| {
            return AHolderItCannotEnd {
                said: missing.to_string(),
            };
        })?;
        if !ends_blockers(row.ending) {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and the holder at {} is of kind {}, whose ending this build gives as {}: no signal was sent to any holder",
                    holder.at,
                    row.kind.word(),
                    row.ending.word()
                ),
            });
        }
        weighed.push(AHolderTheActWeighed {
            at: holder.at.as_str(),
            proved: AHolderProvedEndable {
                kind: row.kind,
                pid: record.pid,
                started: record.started,
            },
            protected: the_command_may_not_end(chain, &record),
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
///  Whether one holder's task runs as this account.
/// Why:
///  The account is the one fact a scan of this account may read about a task it did not start,
///  and it is what tells the table's same-account kind from another account's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = uidOf('/proc/self') === uidOf(holder.task);
/// ```
fn the_request_it_could_not_serve(refusal: TheRequestThisCannotServe) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: refusal.said,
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
