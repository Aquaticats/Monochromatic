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
use crate::worktree_clone_forced_removal::caller_chain_walk::CallerChain;
use crate::worktree_clone_forced_removal::caller_property::CallerIdentity;
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::forced_receipt::TheActsAnswer;
use crate::worktree_clone_forced_removal::forced_removal_words::RefusalWord;
use crate::worktree_clone_forced_removal::process_session_record::ReadOutcome;
use crate::worktree_clone_forced_removal::removal_progress_file::ProgressFile;
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::TheActTheArmMakes;
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::{
    AHolderTheActWeighed,
    end_here,
};
use crate::worktree_clone_forced_removal::the_detached_child::{
    THE_OUTSIDE_DIRECTORY,
    TheHandedRequest,
    ThePlanToReread as TheChildsPlan,
    detach,
};
use crate::worktree_clone_forced_removal::the_line_the_child_says_its_session_in::TheDetachedChild;
use crate::worktree_clone_forced_removal::the_recorded_set_a_forced_act_may_end::RecordedAncestry;
use crate::worktree_clone_mount_protocol::clone_mount_receipt::ReceiptOutcome;
use crate::worktree_clone_mount_protocol::clone_mount_receipts_folder::ReceiptsFolder;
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
    weighed: &[AHolderTheActWeighed<'a>],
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
                "a holder is the command's own session leader or one of its ancestors, and the set the detached child may end could not be recorded, so nothing was ended: {refusal}"
            ),
        };
    })?;
    let dataset: DatasetGuid = the_guid(request.dataset_guid)?;
    let window: TimeoutWindow = TimeoutWindow::of_the_constants().map_err(|refusal| {
        return AHolderItCannotEnd {
            said: refusal.to_string(),
        };
    })?;
    let receipts: ReceiptsFolder = ReceiptsFolder::live();
    let progress: ProgressFile =
        ProgressFile::live(dataset, requester.nonce.clone(), window.heartbeat());
    let handed: TheHandedRequest<'_> = TheHandedRequest {
        ancestry: &ancestry,
        plan: TheChildsPlan {
            common_dir: request.common_dir,
            dataset,
        },
        receipts: &receipts,
        progress: &progress,
        command: requester,
        outside: Path::new(THE_OUTSIDE_DIRECTORY),
    };
    // What: the child is beneath none of the holders it was handed, so none of them is protected from it.
    // Why:  the protected set is the command's, and the child is the process the fifth answer makes the act's caller.
    let others: Vec<AHolderTheActWeighed<'_>> = weighed
        .iter()
        .map(|holder| {
            return AHolderTheActWeighed {
                at: holder.at,
                proved: holder.proved,
                protected: false,
            };
        })
        .collect();
    let child: TheDetachedChild = detach(
        &handed,
        |place: &TheChildsPlan<'_>| {
            return (request.reread)(&ThePlanToReread {
                common_dir: place.common_dir,
                dataset_guid: place.dataset.value(),
            });
        },
        |held| return make_the_childs_answer(request, dataset, &others, held),
    )
    .map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "a holder is the command's own session leader or one of its ancestors, and the child that may end it could not be started ({}: {}), so nothing was ended",
                refusal.calling, refusal.said
            ),
        };
    })?;
    let receipt: PathBuf = receipts.directory().join(receipts.entry_name(dataset));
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
///  The status is named because it is `0` for a removal that has not finished by this command.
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
         This command ends here with status 0 and says nothing further. While the plan stands, each command this repository forwards prints one line of that answer, and `git worktree remove {slot}` adopts the plan and finishes the removal.\n",
        slot = request.slot,
        dataset = request.dataset,
        number = child.number,
        session = child.session,
        group = child.group,
        receipt = receipt.display()
    );
}

/// What:
///  The child's own act,
///  and the answer it files for the request it reread.
/// Why:
///  The child is in neither the recorded session nor the recorded ancestry,
///  so the protected set no longer stops it,
///  and its own identity is the request's authority.
///  A step that refused files a failed answer rather than an empty one,
///  because the receipt's grammar refuses a failed answer that names no step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = makeTheChildsAnswer(request, held.requester);
/// ```
fn make_the_childs_answer(
    request: &TheActTheArmMakes<'_>,
    dataset: DatasetGuid,
    others: &[AHolderTheActWeighed<'_>],
    held: &crate::worktree_clone_forced_removal::the_detached_child::TheChildsRequest<'_, ()>,
) -> TheActsAnswer {
    let requester: CallerIdentity = held.requester.clone();
    // What: the plan the child reread from its file, which the act it makes is for.
    // Why:  the parent's copy of the plan is a memory the fork copied, and the file is what stands
    //  after the parent is gone, so the act names the plan it read rather than the one it inherited.
    let _the_plan_the_child_reread: &() = &held.plan;
    let _recorded: &RecordedAncestry = held.handed.ancestry;
    let made = end_here(request, others, &requester, true)
        .map(|_where| return request.rest.make_the_rest());
    // What: the child that makes the act is the detached one, so the protected set no longer stops it.
    // Why:  its own walk has none of the recorded processes above it, and the request it reread is the authority.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = endRecordedSet(...) && endHere(request, others, requester, true);
    // ```
    return match made {
        Ok(TheRestOfTheAct::Done) => TheActsAnswer {
            dataset,
            nonce: requester.nonce.clone(),
            outcome: ReceiptOutcome::Done,
            failed_step: None,
            errno: None,
        },
        // What: a step of the child that refused files a failed answer under the word the design gives an
        //       ending this build did not make, which is round 9's vocabulary to sharpen.
        // Why:  the receipt's grammar refuses a failed answer that names no step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { outcome: 'failed', failedStep: 'holder-unendable' };
        // ```
        Ok(TheRestOfTheAct::Stopped {
            said: _said,
        }) => TheActsAnswer {
            dataset,
            nonce: requester.nonce.clone(),
            outcome: ReceiptOutcome::Failed,
            failed_step: Some(RefusalWord::HolderUnendable),
            errno: None,
        },
        // What: a holder the child could not end files a failed answer under the same word.
        // Why:  the receipt's grammar refuses a failed answer that names no step, and the act's own
        //  vocabulary is round 9's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { outcome: 'failed', failedStep: 'holder-unendable' };
        // ```
        Err(_refusal) => TheActsAnswer {
            dataset,
            nonce: requester.nonce.clone(),
            outcome: ReceiptOutcome::Failed,
            failed_step: Some(RefusalWord::HolderUnendable),
            errno: None,
        },
    };
}

/// What:
///  One clone's canonical GUID,
///  or the answer that names the value the removal handed in.
/// Why:
///  The GUID is a number the plan proved,
///  and a value that is not one is a state no removal reaches,
///  so the refusal says which value was handed in rather than guessing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theGuid(value: number): DatasetGuid
/// ```
fn the_guid(value: u64) -> Result<DatasetGuid, AHolderItCannotEnd> {
    return DatasetGuid::parse(value.to_string().as_str()).map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "the clone's GUID could not be named for the act, so nothing was ended: {}",
                refusal.message()
            ),
        };
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_childs_act_tests.rs"]
mod tests;
