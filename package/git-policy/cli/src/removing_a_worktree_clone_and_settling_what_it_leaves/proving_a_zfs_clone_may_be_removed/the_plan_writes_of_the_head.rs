//! What:
//!  The plan writes one head destroy makes,
//!  what a refused one answers,
//!  and the stop that carries the refusal beside the stop an arm took.
//! Why:
//!  The head's word travels in the plan's header and nowhere else,
//!  so three writes of this step can refuse:
//!  the `requested` line before the destroy is asked,
//!  the `unknown` word of a name that answered another GUID or an absence the pool could not prove,
//!  and the word the proof ends on.
//!  A refused write at the `unknown` word stands beside a stop the arm takes for a fault of its own,
//!  and the arm's own sentence has to be read first,
//!  so the two values travel apart from the stop,
//!  and are joined where both are known
//!  (finding L1 of the second-pass read of `0.6.1-alpha.67`,
//!  of 2026-12-07).
//!  They sit beside the head destroy rather than inside it,
//!  which keeps that file to its own subject.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const failed = thePlanWrite(folder, plan);
//! const stop = failed.error ? theStopAndTheWrite(stop, failed, slot, state) : stop;
//! ```

/// Import the folder that publishes a plan whole,
///  which is the one writer a removal makes a plan through.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
/// Import the plan whose bytes a write publishes.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
/// Import every way a removal stops,
///  and what became of the clone when a write refused.
use super::removal_head_destroy::HeadDestroyed;
use super::removal_stop::{RemovalStop, WhatBecameOfTheClone};
/// Import the owned path buffer a plan's file is named by.
use std::path::PathBuf;

/// What:
///  One plan write the head destroy could not make stand,
///  and the file it refused.
/// Why:
///  A head the pool left standing is a stop the removal's own caller takes,
///  and the failed write has to travel to that caller beside the word,
///  or the only trace of it would be a plan file that says less than the pool does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePlanWriteThatFailed = { path; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ThePlanWriteThatFailed {
    /// The plan's file the write refused.
    pub path: PathBuf,
    /// Why the plan could not take the line,
    /// in the record's own words.
    pub said: String,
}

/// What:
///  One plan write into the folder that publishes it whole,
///  and the file and reason when it refused.
/// Why:
///  Three arms of this step publish a line and then take a stop of their own,
///  and each needs the refused write as a value rather than as a stop,
///  so the file's name and the refusal's words travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failed: { path; said } | undefined = request.folder.publish(request.plan) && refusalOf();
/// ```
pub(super) fn the_plan_write(
    folder: &PlanFolder,
    plan: &DestructionPlan,
) -> Result<(), ThePlanWriteThatFailed> {
    return match folder.publish(plan) {
        Ok(_written) => Ok(()),
        Err(refusal) => Err(ThePlanWriteThatFailed {
            path: folder.path().join(plan.facts.clone_guid.file_name()),
            said: refusal.message(folder.path()),
        }),
    };
}

/// What:
///  The stop a refused plan write makes,
///  in the state this step has reached.
/// Why:
///  Every producer of the stop names the same file and the same words,
///  and only the state of the clone differs,
///  so one constructor keeps the states from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = { kind: 'the-plan-could-not-hold-the-answer', slot, path: failed.path, said: failed.said, whatBecameOfTheClone };
/// ```
pub(super) fn the_plan_write_stop(
    slot: &str,
    failed: &ThePlanWriteThatFailed,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> RemovalStop {
    return RemovalStop::ThePlanCouldNotHoldTheAnswer {
        slot: Some(String::from(slot)),
        path: failed.path.clone(),
        said: failed.said.clone(),
        what_became_of_the_clone,
    };
}

/// What:
///  The plan write the head could not record,
///  as the stop the caller adds to the one its own word took.
/// Why:
///  A word the pool refused means the destroy was asked and the pool proved neither answer,
///  and the caller's sentence is the fault a person acts on first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = thePlanWriteStop(slot, failed, 'unproved');
/// ```
pub(super) fn the_plan_write_the_head_could_not_record(
    slot: &str,
    failed: &ThePlanWriteThatFailed,
) -> RemovalStop {
    return the_plan_write_stop(slot, failed, WhatBecameOfTheClone::Unproved);
}

/// What:
///  The stop of the head-present path,
///  with the plan write the head could not record beside it.
/// Why:
///  A head the pool left standing keeps the write's file and words,
///  and losing them would leave the path's stop saying less than the head does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = head.writeFailed ? { kind: 'the-stop-and-the-plan-write-that-failed', stop, planWrite } : stop;
/// ```
pub(super) fn the_stop_with_the_plan_write(
    stop: RemovalStop,
    head: &HeadDestroyed,
    slot: &str,
) -> RemovalStop {
    let Some(failed) = head.the_write_that_failed.as_ref() else {
        return stop;
    };
    return RemovalStop::TheStopAndThePlanWriteThatFailed {
        stop: Box::new(stop),
        plan_write: Box::new(the_plan_write_the_head_could_not_record(slot, failed)),
    };
}

/// What:
///  The stop one arm of this step takes,
///  with the plan write that failed beside it.
/// Why:
///  A write that refuses at the `unknown` word stands after a destroy the pool may have taken,
///  so losing the arm's own stop would hide the reused name or the unproved absence,
///  and dropping the refused write would leave a plan that says less than the pool does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = failed ? { kind: 'the-stop-and-the-plan-write-that-failed', stop, planWrite } : stop;
/// ```
pub(super) fn the_stop_and_the_write(
    stop: RemovalStop,
    folder: &PlanFolder,
    plan: &DestructionPlan,
    slot: &str,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> RemovalStop {
    return match the_plan_write(folder, plan).err() {
        Some(failed) => RemovalStop::TheStopAndThePlanWriteThatFailed {
            stop: Box::new(stop),
            plan_write: Box::new(the_plan_write_stop(slot, &failed, what_became_of_the_clone)),
        },
        None => stop,
    };
}

/// One plan write whose refusal is the removal's stop,
///  in the state this step has reached.
pub(crate) fn publish(
    folder: &PlanFolder,
    plan: &DestructionPlan,
    slot: &str,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> Result<(), RemovalStop> {
    return match the_plan_write(folder, plan) {
        Ok(()) => Ok(()),
        Err(failed) => Err(the_plan_write_stop(slot, &failed, what_became_of_the_clone)),
    };
}
