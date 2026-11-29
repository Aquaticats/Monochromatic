//! What:
//!  The one act a forced removal of a clone the wrapper could not prove does about the
//!  snapshot that clone was made from:
//!  after the clone's head goes,
//!  the snapshot the clone's own `origin` property named is destroyed,
//!  when no other clone depends on it.
//! Why:
//!  The owner answered on 2026-11-28 that two forces destroy that snapshot too
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "Two forces destroy the origin snapshot of a clone the wrapper could not prove"):
//!  after the clone's destroy,
//!  "the removal destroys the snapshot the clone's origin property named,
//!  when no other clone depends on it",
//!  knowing that "a snapshot is destroyed without proof that the wrapper made it"
//!  and that a clone a person made by hand from a snapshot of their own loses that
//!  snapshot for good.
//!  The name is the plan's,
//!  which the live proof read from the clone's own `origin` property before the destroy,
//!  and never the name the add's record holds,
//!  which is about another object when a name was reused.
//!  The act writes no origin cleanup record:
//!  that record is the add's own word about a snapshot it made,
//!  and this run has no such word,
//!  so a snapshot a dependant keeps and a request the pool refuses are named in the
//!  report and left for a person,
//!  and the removal still ends as a removal of the slot.
//!  The one count that stops the act before any request is the pool's own clone count,
//!  read after the clone went:
//!  a snapshot another clone is still made from reports it and is not asked for.
//!  A snapshot a person holds a reference on is not counted here and stands too,
//!  because the kernel refuses its destroy with `EBUSY` and the refusal is reported;
//!  and a snapshot another writer marked never reaches this act,
//!  because the removal's own deferred-origin check refuses that origin before its
//!  first snapshot request
//!  (`src/native/worktree_removal_deferred_origin_check/`).
//!  The one request names one snapshot and carries no `defer` key.
//!  **This commit holds the controls and not the act:**
//!  what stands below is the answer `main` gives,
//!  so the controls beside this file are proved red before the act is built
//!  (the commit that follows builds it).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const origin = theOriginOfACloneThePoolDidNotProve(input, plan);
//! console.log(origin.line);
//! ```

use crate::worktree_clone_removal_proof_and_plan::plan_record::DestructionPlan;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_inputs::RemovalCompletion;
use crate::worktree_clone_removal_proof_and_plan::removal_report::OriginCleanupDone;

/// What:
///  What this run did about the origin snapshot of a clone the pool did not prove.
/// Why:
///  The act the owner's answer asks for is not built in this commit:
///  what stands here is the answer `main` gives,
///  so the controls beside this file are red before the act exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const origin = theOriginOfACloneThePoolDidNotProve(input, plan);
/// ```
pub(crate) fn the_origin_of_a_clone_the_pool_did_not_prove(
    _input: &RemovalCompletion<'_>,
    _plan: &DestructionPlan,
) -> OriginCleanupDone {
    return OriginCleanupDone::NoRecord {
        said: String::from(
            "this run destroyed a clone the pool answered with another GUID than the add's record holds, so it did not attempt the origin cleanup: the snapshot this clone was made from is not the add's own, and nothing proves the add's snapshot belongs to it. Both snapshots stand on the checkout, and a person decides about them",
        ),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_origin_of_an_unproved_clone_tests.rs"]
mod tests;
