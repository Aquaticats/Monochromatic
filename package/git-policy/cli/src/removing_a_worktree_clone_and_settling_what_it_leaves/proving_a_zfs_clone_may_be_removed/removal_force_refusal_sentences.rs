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

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::THE_FORCES_THAT_PASS_WHAT_A_PERSON_PUT_THERE;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::{
    RemovalStop,
    WhatThePlanCouldNotDo,
    WhatThisRunDidToTheClone,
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
            what_this_run_did_to_the_clone,
        } => Some(match what_the_plan_could_not_do {
            WhatThePlanCouldNotDo::BeRead => {
                // What: the slot as one shell word, spelled by the crate's one quoter through the delegation this
                //       folder already takes it through.
                // Why:  a slot may hold a space, a quote or a `;`, and a command that prints it bare reaches a program
                //       as several words or as shell syntax.
                // Gotcha: this folder may not take `monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command` itself, because `rust/folder-uses-links` closes
                //       it against the folder that holds the quoter, so the delegation decides no spelling of its own.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const quotedSlot = shellQuote(slot);
                // ```
                let quoted_slot: String = crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(
                    std::path::Path::new(slot.as_str()),
                );
                format!(
                    "{}\nWays forward: `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid <the last four decimal digits of the clone GUID the record holds>` is the command for a slot whose records must be settled, and it prints the plan it finds without acting on one it cannot read. One force is this route's way through a plan it cannot read: `git worktree remove --force -- {quoted_slot}` proves the clone by the record's GUID against the pool, destroys the clone and its snapshots from the pool's own list, and deletes the plan file with the removal's own records.",
                    refusal.message(path.as_path())
                )
            }
            WhatThePlanCouldNotDo::HaveItsFolderMade | WhatThePlanCouldNotDo::BePublished => {
                // What: the way forward of a plan this run could not write, which the state the clone is in decides.
                // Why:  the plan's folder and its publish are the last two steps of the half that unmounted the clone,
                //  so a stop of these two kinds is reached with the clone out of its slot and nothing destroyed,
                //  and a sentence that said the removal unmounted nothing sent a person to work in an underlay the
                //  next mount covers and to a run that a removal of an unmounted clone refuses in other words
                //  (the second-pass read of 0.6.1-alpha.63, its L1 and Case 1).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const ways = theWaysForwardAfterThePlanCouldNotBeWritten(slot, whatThisRunDidToTheClone);
                // ```
                format!(
                    "{}\n{}",
                    refusal.message(path.as_path()),
                    the_ways_forward_after_the_plan_could_not_be_written(
                        slot.as_str(),
                        *what_this_run_did_to_the_clone
                    )
                )
            }
        }),
        RemovalStop::TheCloneCannotBeProved {
            slot,
            cause,
            recorded_guid,
            answered_guid,
        } => {
            // What: the slot as one shell word, spelled by the crate's one quoter through the delegation beside it.
            // Why:  the command below prints it, and a slot that begins with a dash reaches Git as an option.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const quotedSlot = shellQuote(slot);
            // ```
            let quoted_slot: String = crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(
                std::path::Path::new(slot.as_str()),
            );
            Some(format!(
                "the clone of the slot `{slot}` cannot be proved: {cause} Nothing was destroyed, and no plan was written. Two forces pass this refusal: `git worktree remove --force --force -- {quoted_slot}` destroys the dataset the slot's record names even when the pool's answer does not match the record, which is the record's GUID `{recorded_guid}` against the pool's `{}`. That destroys whatever now stands under that name, and nothing can prove afterwards which clone it was.",
                answered_guid.as_deref().unwrap_or("no answer")
            ))
        }
        RemovalStop::ThePlanIsUnreadableAndTheCloneIsGone {
            slot,
            path,
            reason,
        } => {
            // What: the slot as one shell word, spelled by the crate's one quoter through the delegation beside it.
            // Why:  the settling command below prints it twice, and a slot may hold a space or a `;`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const quotedSlot = shellQuote(slot);
            // ```
            let quoted_slot: String = crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(
                std::path::Path::new(slot.as_str()),
            );
            Some(format!(
                "a force was given, but the destruction plan at {} could not be read and the clone the slot's record names does not answer the pool ({reason}), so nothing proves what an earlier run destroyed and a forced removal deletes nothing. Nothing was unmounted, nothing was destroyed, and the plan stands. Ways forward: `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid <the last four decimal digits of the clone GUID the record holds>` is the command for a slot whose records must be settled, and it prints the plan it finds; run the removal again once the pool answers for that name.",
                path.display()
            ))
        }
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
        } => {
            // What: the slot as one shell word, spelled by the crate's one quoter through the delegation beside it.
            // Why:  the two Git commands below print it, and Git reads a word that begins with a dash as an option.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const quotedSlot = shellQuote(slot);
            // ```
            let quoted_slot: String = crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(
                std::path::Path::new(slot.as_str()),
            );
            Some(format!(
                "the Git registration of the slot `{slot}` holds a lock this add cannot attribute to itself ({cause}), so a person's lock may stand there and this removal stops before it unmounts or destroys anything, with no force or one. The slot's claim file is the only record this run wrote, and stopping gives the slot back. Nothing was unmounted, nothing was destroyed, no intent was filed and no plan was written. Ways forward: run `git worktree unlock -- {quoted_slot}` to remove the lock and run the removal again, or run `git worktree remove --force --force -- {quoted_slot}`: two forces delete the lock file and then run this removal as it stands, which is Git's own gradation, `-f -f` among them."
            ))
        }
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

/// What:
///  `the_ways_forward_after_the_plan_could_not_be_written(slot, whatThisRunDid)` is the whole way-forward
///  paragraph of a stop at a plan this run could not write:
///  the clause about the clone,
///  the reason no force count passes it,
///  the repair the folder needs,
///  the way on the slot's own state allows,
///  and the warning that a run made before the repair meets the same stop.
/// Why:
///  The plan's folder and the plan's publish are the last two steps of the half that unmounted the clone,
///  so a person must read that the clone is out of its slot and that nothing was destroyed,
///  and the way back differs by the state the slot is in:
///  the cancellation command where a destruction plan stands,
///  the mount or one force where none does,
///  and another removal where an earlier run already took the clone away.
///  A sentence that named one of those where another holds sends a person to a command
///  that refuses them
///  (the second-pass read of 0.6.1-alpha.63;
///  its L1 and Case 1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ways = `Ways forward: ${aboutTheClone} No force count passes this stop: ... then ${theWayOn} ...`;
/// ```
fn the_ways_forward_after_the_plan_could_not_be_written(
    slot: &str,
    what_this_run_did: WhatThisRunDidToTheClone,
) -> String {
    // What: the slot as one shell word, quoted where the clause becomes a command, and after the mark that ends
    //       each command's options.
    // Why:  a slot may hold a space, a quote, a `$` or a `;`, and one that begins with a dash reaches a program as an
    //  option rather than as its slot.
    // Gotcha: this folder may not take `monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command` itself, because `rust/folder-uses-links` closes it
    //  against the folder that holds the quoter, so the clause asks the delegation the crate keeps beside it, which
    //  decides no spelling of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(Path.from(slot));
    // ```
    let quoted_slot: String =
        crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(std::path::Path::new(slot));
    // What: the clause a person reads first, which says what this run did to the clone.
    // Why:  the four states differ in it, and a person who reads that nothing was unmounted after the clone left its
    //  slot works in an underlay the next mount covers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aboutTheClone = aboutTheCloneOf(whatThisRunDid);
    // ```
    let about_the_clone: &str = match what_this_run_did {
        WhatThisRunDidToTheClone::TheCloneIsUnmountedAndItsPlanStands => {
            "this removal unmounted the clone from its slot before it tried to write its plan, and nothing was destroyed, so everything the clone holds is kept and the destruction plan stands."
        }
        WhatThisRunDidToTheClone::TheCloneIsUnmountedAndNoPlanStands => {
            "this removal unmounted the clone from its slot before it tried to write its plan, and nothing was destroyed, so everything the clone holds is kept and no destruction plan stands."
        }
        WhatThisRunDidToTheClone::TheCloneWasAlreadyGoneAndItsPlanStands => {
            "an earlier run took the clone away and its destruction plan stands, so this removal unmounted nothing because there was nothing left to unmount, and nothing was destroyed."
        }
        WhatThisRunDidToTheClone::NothingWasUnmountedAndItsPlanStands => {
            "this removal unmounted nothing and destroyed nothing, because the plan's own read refused before the unmount was asked, and the destruction plan that stands is the one an earlier run left."
        }
    };
    // What: the command or the two commands a slot in this state allows, as one clause.
    // Why:  a removal of an unmounted clone refuses without a force and names the mount or one force, a slot whose plan
    //  stands is a pending removal whose way back is the cancellation command, and a clone an earlier run destroyed is
    //  settled by a removal that reads that plan. The way on is built from this state, so no sentence names a command
    //  whose own read refuses the state it stands in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theWayOn = whatThisRunDid === 'the-clone-is-unmounted-and-no-plan-stands' ? `mount it again, or \`git worktree remove --force -- ${quotedSlot}\`` : `\`cancel-worktree-removal -- ${quotedSlot}\``;
    // ```
    let the_way_on: String = match what_this_run_did {
        WhatThisRunDidToTheClone::TheCloneIsUnmountedAndItsPlanStands => format!(
            "`git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` puts the clone back at its slot while the plan records nothing destroyed and restores none of the processes a removal's act ended, or run the removal again, which adopts that plan and finishes it."
        ),
        WhatThisRunDidToTheClone::TheCloneIsUnmountedAndNoPlanStands => format!(
            "mount the clone at its slot again and run the removal again, which then reads the worktree Git's own removal reads, or run `git worktree remove --force -- {quoted_slot}`, which destroys the clone with whatever its dataset holds because nothing read whether its worktree holds changes: one force passes this refusal."
        ),
        WhatThisRunDidToTheClone::TheCloneWasAlreadyGoneAndItsPlanStands => {
            // What: `String::from` builds an owned `String` (the growable, heap-held text, whose sibling is the borrowed
            //       `&str` this arm could otherwise answer) by copying the literal's bytes into it.
            // Why:  the other three arms build their text with `format!`, which answers a `String`, so this arm has to
            //       answer one too; the literal itself lives in the executable and does not own anything.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'run the removal again, which settles the registration, the underlay and the origin cleanup from that plan.';
            // ```
            String::from(
                "run the removal again, which settles the registration, the underlay and the origin cleanup from that plan.",
            )
        }
        WhatThisRunDidToTheClone::NothingWasUnmountedAndItsPlanStands => format!(
            "`git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` puts the clone back at its slot while the plan records nothing destroyed, or run the removal again once the write can stand, which adopts that plan and finishes it."
        ),
    };
    return format!(
        "Ways forward: {about_the_clone} No force count passes this stop: what refused is this route's own write of a plan, not a plan a force could go past. Read the folder's mode and owner and the space and permissions of the repository's common Git directory, so the write can stand, then {the_way_on} A removal run again before the write can stand meets this same stop, with one force or with two."
    );
}
