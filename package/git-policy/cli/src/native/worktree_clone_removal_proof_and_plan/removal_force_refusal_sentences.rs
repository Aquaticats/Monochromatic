//! What:
//!  The sentences of the refusals a force count decides:
//!  a plan that cannot be read,
//!  a clone the wrapper cannot prove,
//!  a forced run whose plan cannot be read and whose clone is gone,
//!  a lock two forces could not delete,
//!  a lock this add did not write,
//!  and a bookmark that no live snapshot and no plan line explains.
//! Why:
//!  The owner's answers of 2026-11-28 made the force count decide five of this
//!  removal's refusals,
//!  and the record of the same day's bookmark rule adds the sixth:
//!  one force refuses at a bookmark nothing explains and two forces pass it.
//!  Each sentence has to say which count passes it,
//!  and which command a person runs,
//!  so they are written together rather than scattered among the stops no force
//!  changes
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "One force refuses at a bookmark nothing explains").
//!  `removal_stop_sentences.rs` asks this file first and prints its own arms for
//!  the stops a force does not reach.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sentence = forcedRefusalSentence(stop); // undefined for a stop no force decides
//! ```

use crate::worktree_clone_removal_proof_and_plan::removal_force::THE_FORCES_THAT_PASS_WHAT_A_PERSON_PUT_THERE;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::{
    RemovalStop,
    WhatThePlanCouldNotDo,
};

/// What:
///  The sentence one refusal prints when a force count decided it.
/// Why:
///  A stop this file does not know is a stop no force changes,
///  and the caller prints it from its own arms,
///  so `None` is how the two files divide the stops without a second list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = forcedRefusalSentence(stop) ?? theOtherFile(stop);
/// ```
pub(super) fn forced_refusal_sentence(stop: &RemovalStop) -> Option<String> {
    return match stop {
        // What: a plan whose own bytes refuse offers one force, and a folder this run could not make or a plan it could not publish offers none.
        // Why: one force goes past a plan it cannot read, and no force count passes this route's own write of one, so a sentence that
        //  offered a force there would send a person to the command they just ran (issue 6671).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ways = whatThePlanCouldNotDo === 'be read' ? offersOneForce(slot) : offersNoForce();
        // ```
        RemovalStop::PlanUnreadable {
            slot,
            path,
            refusal,
            what_the_plan_could_not_do,
        } => Some(match what_the_plan_could_not_do {
            WhatThePlanCouldNotDo::BeRead => format!(
                "{}\nWays forward: `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid <the last four decimal digits of the clone GUID the record holds>` is the command for a slot whose records must be settled, and it prints the plan it finds without acting on one it cannot read. One force is this route's way through a plan it cannot read: `git worktree remove --force {quoted_slot}` proves the clone by the record's GUID against the pool, destroys the clone and its snapshots from the pool's own list, and deletes the plan file with the removal's own records.",
                refusal.message(path.as_path()),
                quoted_slot = crate::shell_quote::shell_quote(slot.as_bytes())
            ),
            WhatThePlanCouldNotDo::HaveItsFolderMade | WhatThePlanCouldNotDo::BePublished => {
                format!(
                    "{}\nWays forward: this removal unmounted nothing and destroyed nothing, and no force count passes this stop: what refused is this route's own write of a plan, not a plan a force could go past. Read the folder's mode and owner and the space and permissions of the repository's common Git directory, then run the removal again. A person who runs it with one force or with two meets this same stop.",
                    refusal.message(path.as_path())
                )
            }
        }),
        RemovalStop::TheCloneCannotBeProved {
            slot,
            cause,
            recorded_guid,
            answered_guid,
        } => Some(format!(
            "the clone of the slot `{slot}` cannot be proved: {cause} Nothing was destroyed, and no plan was written. Two forces pass this refusal: `git worktree remove --force --force {quoted_slot}` destroys the dataset the slot's record names even when the pool's answer does not match the record, which is the record's GUID `{recorded_guid}` against the pool's `{}`. That destroys whatever now stands under that name, and nothing can prove afterwards which clone it was.",
            answered_guid.as_deref().unwrap_or("no answer"),
            quoted_slot = crate::shell_quote::shell_quote(slot.as_bytes())
        )),
        RemovalStop::ThePlanIsUnreadableAndTheCloneIsGone {
            slot,
            path,
            reason,
        } => Some(format!(
            "a force was given, but the destruction plan at {} could not be read and the clone the slot's record names does not answer the pool ({reason}), so nothing proves what an earlier run destroyed and a forced removal deletes nothing. Nothing was unmounted, nothing was destroyed, and the plan stands. Ways forward: `git monochromatic-git-policy-cli settle-worktree-clone-record {slot} --confirm-removal-of {slot} --confirm-clone-guid <the last four decimal digits of the clone GUID the record holds>` is the command for a slot whose records must be settled, and it prints the plan it finds; run the removal again once the pool answers for that name.",
            path.display()
        )),
        RemovalStop::TheLockCouldNotGo {
            path,
            said,
        } => Some(format!(
            "this removal carried two forces, which delete a person's lock, and the lock at {} could not be deleted ({said}). Nothing was unmounted, nothing was destroyed, and the lock still stands. Ways forward: read what the message names, remove the lock with `git worktree unlock <slot>` or by hand, and run the removal again.",
            path.display()
        )),
        RemovalStop::TheLocksWordsAreNotThisAdds {
            slot,
            cause,
        } => Some(format!(
            "the Git registration of the slot `{slot}` holds a lock this add cannot attribute to itself ({cause}), so a person's lock may stand there and this removal stops before it unmounts or destroys anything, with no force or one. The slot's claim file is the only record this run wrote, and stopping gives the slot back. Nothing was unmounted, nothing was destroyed, no intent was filed and no plan was written. Ways forward: run `git worktree unlock {quoted_slot}` to remove the lock and run the removal again, or run `git worktree remove --force --force {quoted_slot}`: two forces delete the lock file and then run this removal as it stands, which is Git's own gradation, `-f -f` among them.",
            quoted_slot = crate::shell_quote::shell_quote(slot.as_bytes())
        )),
        RemovalStop::BookmarksRefused {
            clone,
            refused,
        } => {
            // The spelling is built from the count the rule reads, so a sentence cannot name a count the code no
            //  longer keeps.
            let the_passing_flags: String =
                ["--force"; THE_FORCES_THAT_PASS_WHAT_A_PERSON_PUT_THERE].join(" ");
            let mut lines: Vec<String> = Vec::with_capacity(refused.len());
            for bookmark in refused {
                lines.push(format!(
                    "- `{}` (GUID `{}`, creation transaction group {}): {}",
                    bookmark.name,
                    bookmark.guid.file_name(),
                    bookmark.createtxg,
                    bookmark.reason.clause()
                ));
            }
            Some(format!(
                "the bookmark rule refused {} bookmark(s) of `{clone}`, and the removal stops before its first delete with every snapshot and bookmark still there. Nothing was destroyed, and the registration stands. The refused bookmarks are:\n{}\nWays forward: `git worktree remove {the_passing_flags} <slot>` is the spelling that passes this refusal, because a bookmark nothing explains is what another person put there, which one force refuses at and two forces pass: that removal destroys the clone and every bookmark it holds, and its report names each bookmark that went with the clone's head. A person who would keep one destroys it with `zfs destroy <clone>#<bookmark>` and runs the removal again; the removal never destroys a bookmark and never tries a subset.",
                refused.len(),
                lines.join("\n")
            ))
        }
        _ => None,
    };
}
