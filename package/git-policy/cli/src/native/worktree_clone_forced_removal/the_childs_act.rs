//! What:
//!  The child that takes the act out of the session of the command that asked:
//!  the fork,
//!  the session and the group it leads,
//!  the plan it rereads,
//!  the holders it ends,
//!  the rest of the removal it makes,
//!  and the receipt it files for a person who reads afterwards.
//! Why:
//!  The command cannot end its own session leader or one of its ancestors,
//!  and a process beneath either dies with it,
//!  so the child the project's fifth answer of 2026-11-28 describes
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The removal detaches itself before it ends its own session")
//!  is the only process that may end them and still reach the act's last step.
//!  The rest of the removal travels as `TheRestOfTheRemoval`,
//!  because the removal's own folder may not be named by this one,
//!  so the child makes the same order's remaining steps from a value the order handed it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = detach(handed, reread, (held) => makeTheChildsAnswer(request, dataset, held));
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::TheRestOfTheAct;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    ThePlanToReread,
    WhereTheActWasMade,
};
/// What:
///  The status every removal that did not finish answers with,
///  which the removal's command path hands a stop that went to a child.
/// Why:
///  The line below names the status this command ends with,
///  and the command answers the one this constant holds,
///  so a line that wrote the number out would be a second statement of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REFUSED_EXIT_CODE } from '.../subvolume_command';
/// ```
use crate::subvolume_command::REFUSED_EXIT_CODE;
use crate::worktree_clone_forced_removal::caller_chain_walk::CallerChain;
use crate::worktree_clone_forced_removal::caller_property::CallerIdentity;
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::forced_receipt::TheActsAnswer;
use crate::worktree_clone_forced_removal::forced_removal_words::RefusalWord;
use crate::worktree_clone_forced_removal::process_session_record::ReadOutcome;
use crate::worktree_clone_forced_removal::removal_progress_file::ProgressFile;
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::end_here;
use crate::worktree_clone_forced_removal::the_detached_child::{
    THE_OUTSIDE_DIRECTORY,
    TheHandedRequest,
    ThePlanToReread as TheChildsPlan,
    detach,
};
use crate::worktree_clone_forced_removal::the_line_the_child_says_its_session_in::TheDetachedChild;
use crate::worktree_clone_forced_removal::the_recorded_set_a_forced_act_may_end::RecordedAncestry;
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    what_the_removal_has_changed,
};
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
use crate::worktree_clone_mount_protocol::clone_mount_receipt::ReceiptOutcome;
use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Take the act out of this command's session and make it in a child of its own.
/// Why:
///  The command cannot end its own session leader or an ancestor,
///  and a process beneath either dies with it,
///  so the child the fifth answer describes is the only process that may end them
///  and still reach the act's last step.
///  The child rereads the plan the order wrote before it ends anything,
///  records itself as the requester,
///  and files the receipt a person reads once the terminal is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = detach(handed, reread, (held) => makeTheChildsAct(held));
/// ```
pub(super) fn detach_the_act<'a, Read>(
    request: &TheActTheArmMakes<'_>,
    weighed: &[AHolderTheActWeighed],
    read: &Read,
    chain: &CallerChain,
    requester: &CallerIdentity,
) -> Result<WhereTheActWasMade, AHolderItCannotEnd>
where
    Read: Fn(i32) -> ReadOutcome,
{
    let ancestry: RecordedAncestry = RecordedAncestry::of_the_caller(chain, read).map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "a holder is the command's own session leader or one of its ancestors, and the set the detached child may end could not be recorded, so nothing was ended: {refusal}\n{}",
                what_the_removal_has_changed(
                    request.slot,
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                )
            ),
        };
    })?;
    let dataset: DatasetGuid = the_guid(request)?;
    let window: TimeoutWindow = TimeoutWindow::of_the_constants().map_err(|refusal| {
        return AHolderItCannotEnd {
            said: refusal.to_string(),
        };
    })?;
    let progress: ProgressFile =
        ProgressFile::live(dataset, requester.nonce.clone(), window.heartbeat());
    let handed: TheHandedRequest<'_> = TheHandedRequest {
        ancestry: &ancestry,
        plan: TheChildsPlan {
            common_dir: request.common_dir,
            dataset,
        },
        trace: request.trace,
        progress: &progress,
        command: requester,
        outside: Path::new(THE_OUTSIDE_DIRECTORY),
        claim: &request.claim,
    };
    // What: the child is beneath none of the holders it was handed, so none of the command's own set protects them.
    // Why:  the protected set is the command's, and the child is the process the fifth answer makes the act's caller,
    //  so the weighing's answer travels to it unchanged and only the read that made it decides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const others = weighed;
    // ```
    let others: &[AHolderTheActWeighed] = weighed;
    let child: TheDetachedChild = detach(
        &handed,
        |place: &TheChildsPlan<'_>| {
            return (request.reread)(&ThePlanToReread {
                common_dir: place.common_dir,
                dataset_guid: place.dataset.value(),
            });
        },
        |held| return make_the_childs_answer(request, dataset, others, held),
    )
    .map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "a holder is the command's own session leader or one of its ancestors, and the child that may end it could not be started ({}: {}), so nothing was ended.\n{}",
                refusal.calling,
                refusal.said,
                what_the_removal_has_changed(
                    request.slot,
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                )
            ),
        };
    })?;
    let receipt: PathBuf = request.trace.receipt.to_path_buf();
    return Ok(WhereTheActWasMade::InAChildOfItsOwnSession {
        number: child.number,
        session: child.session,
        group: child.group,
        receipt: receipt.clone(),
        said: the_line_naming_a_child(request, &child, receipt.as_path()),
    });
}

/// What:
///  The one line the command prints when the rest of its removal went on in a child of its own session:
///  what that child is,
///  what this command had already done,
///  what the child does,
///  the status the command ends with,
///  and where a person reads what the act came to.
/// Why:
///  A stranger has to tell this stop from a removal that changed nothing:
///  by this call the clone is already unmounted from its slot and its destruction plan already stands,
///  and a line saying the command "changed nothing else" was false of the slot and sent nobody to the
///  receipt (the alpha.58 read's Findings 6 and 10).
///  The status is named because this command ends while the removal is unfinished,
///  so the line carries the status every unfinished removal answers with,
///  read from `REFUSED_EXIT_CODE` rather than written out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(theLineNamingAChild(request, child, receipt));
/// ```
fn the_line_naming_a_child(
    request: &TheActTheArmMakes<'_>,
    child: &TheDetachedChild,
    receipt: &Path,
) -> String {
    return format!(
        "two forces were given, and a holder is this command's own session leader or one of its ancestors, so the rest of the removal of the slot `{slot}` ({dataset}) went on in a child of its own session (process {number}, session {session}, group {group}).\n\
         This command had already unmounted the clone from its slot and written the destruction plan, and that plan stands. The child ends those holders, makes the rest of the removal, and files its own answer in the receipts folder at {receipt}.\n\
         This command ends here with status {status} and says nothing further. While the plan stands, each command this repository forwards prints one line of that answer, and `git worktree remove {slot}` adopts the plan and finishes the removal.\n",
        slot = request.slot,
        dataset = request.dataset,
        number = child.number,
        session = child.session,
        group = child.group,
        receipt = receipt.display(),
        status = REFUSED_EXIT_CODE
    );
}

/// What:
///  The child's own act,
///  the answer it files for the request it reread,
///  and the lines its own steps made.
/// Why:
///  The child is in neither the recorded session nor the recorded ancestry,
///  so the protected set no longer stops it,
///  and its own identity is the request's authority.
///  A step that refused files a failed answer rather than an empty one,
///  because the receipt's grammar refuses a failed answer that names no step,
///  and the sentence it refused with is one of the lines a person reads afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [answer, lines] = makeTheChildsAnswer(request, dataset, others, held);
/// ```
fn make_the_childs_answer(
    request: &TheActTheArmMakes<'_>,
    dataset: DatasetGuid,
    others: &[AHolderTheActWeighed],
    held: &crate::worktree_clone_forced_removal::the_detached_child::TheChildsRequest<'_, ()>,
) -> (TheActsAnswer, Vec<String>) {
    let requester: CallerIdentity = held.requester.clone();
    // What: the plan the child reread from its file, which the act it makes is for.
    // Why:  the parent's copy of the plan is a memory the fork copied, and the file is what stands
    //  after the parent is gone, so the act names the plan it read rather than the one it inherited.
    let _the_plan_the_child_reread: &() = &held.plan;
    let _recorded: &RecordedAncestry = held.handed.ancestry;
    // What: one line per holder the act ended, and the sentence of a step that stopped it.
    // Why:  the receipt's fixed fields have no room for them,
    //  and a person who reads only the receipt would learn nothing of what was ended or where the
    //  rest stopped (the alpha.58 read's finding 5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    let ended = match end_here(request, others, &requester, true) {
        Ok(WhereTheActWasMade::InThisCommand {
            lines: ended,
        }) => {
            lines.extend(ended);
            None
        }
        Ok(_other) => None,
        Err(refusal) => Some(refusal.said),
    };
    // What: a holder the child could not end files a failed answer and makes no rest of the removal.
    // Why:  the clone is not proved free of holders, so the steps after the act must not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (refusal) return [{ outcome: 'failed', failedStep: 'holder-unendable' }, lines];
    // ```
    if let Some(said) = ended {
        lines.push(said);
        return (
            TheActsAnswer {
                dataset,
                nonce: requester.nonce.clone(),
                outcome: ReceiptOutcome::Failed,
                failed_step: Some(RefusalWord::HolderUnendable),
                errno: None,
            },
            lines,
        );
    }
    // What: the rest of the removal, which the child makes after the act ended its holders.
    // Why:  the plan, its folder and the entry were read before the fork,
    //  so the child makes the same order's remaining steps from the same values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = request.rest.makeTheRest();
    // ```
    let rest: TheRestOfTheAct = request.rest.make_the_rest();
    return match rest {
        // What: an act and a rest that finished, which the receipt files as `done`.
        // Why:  a done answer is no news for the next command, and the lines say what it ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [{ outcome: 'done' }, lines];
        // ```
        TheRestOfTheAct::Done => (
            TheActsAnswer {
                dataset,
                nonce: requester.nonce.clone(),
                outcome: ReceiptOutcome::Done,
                failed_step: None,
                errno: None,
            },
            lines,
        ),
        // What: a step of the rest that refused files a failed answer under the word the design gives
        //       an ending this build did not make, and its own sentence goes among the lines.
        // Why:  the receipt's grammar refuses a failed answer that names no step,
        //  and the step's sentence is the only thing that says which step it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(rest.said);
        // return [{ outcome: 'failed', failedStep: 'holder-unendable' }, lines];
        // ```
        TheRestOfTheAct::Stopped {
            said,
        } => {
            lines.push(said);
            (
                TheActsAnswer {
                    dataset,
                    nonce: requester.nonce.clone(),
                    outcome: ReceiptOutcome::Failed,
                    failed_step: Some(RefusalWord::HolderUnendable),
                    errno: None,
                },
                lines,
            )
        }
    };
}

/// What:
///  One clone's canonical GUID,
///  or the answer that names the value the removal handed in.
/// Why:
///  The GUID is a number the plan proved,
///  and a value that is not one is a state no removal reaches,
///  so the refusal says which value was handed in rather than guessing one,
///  and it says what the removal had already changed,
///  which is the clone's own unmount and the plan that stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theGuid(request: TheActTheArmMakes): DatasetGuid
/// ```
fn the_guid(request: &TheActTheArmMakes<'_>) -> Result<DatasetGuid, AHolderItCannotEnd> {
    return DatasetGuid::parse(request.dataset_guid.to_string().as_str()).map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "the clone's GUID could not be named for the act, so nothing was ended: {}\n{}",
                refusal.message(),
                what_the_removal_has_changed(
                    request.slot,
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                )
            ),
        };
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_childs_act_tests.rs"]
mod tests;
