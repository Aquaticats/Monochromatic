//! What:
//!  The sentence each way of stopping prints to the person who ran the removal:
//!  what refused,
//!  that nothing was destroyed,
//!  and what changes before a retry.
//! Why:
//!  Every stop keeps the registration,
//!  the records and every snapshot,
//!  so one sentence says so,
//!  and a person reads the same words whether the stop came before the first delete
//!  or after one of the batch's requests,
//!  whose own sentence says which of the two states it left.
//!
//! The line about a forced act that stopped short is not here:
//! it is `the_failed_acts_receipt_sentence.rs`'s,
//! which sits beside this file,
//! so the two sets of words a person acts on stay one place,
//! and this file's own sentences never mention an act's receipt.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! stop.message();
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force_refusal_sentences::forced_refusal_sentence;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop_sentences_for_the_holders::{
    the_holder_the_handler_named,
    the_holders_sentence,
};
/// Import the two sentences a head destroy's own refusal prints,
///  which sit beside this file.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_head_destroy_stop_sentences::{
    the_destroy_still_met_a_holder_sentence,
    the_head_destroy_was_refused_sentence,
};
/// Import the eight lineage refusals,
///  which name the objects the proof compared and sit beside this file.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_lineage_refusal_sentences::lineage_refusal_sentence;
/// Import the two long sentences a stop after the unmount prints,
///  which sit beside this file so this one walks every stop and no more.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_sentences_of_a_plan_write_and_the_unmount::{
    the_arm_and_the_plan_write,
    the_plan_write_that_failed_sentence,
    the_unmount_clause,
};
/// Import the two sentences that name the settling command of a slot whose clone is gone,
///  which sit beside this file.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_settling_command_sentences::{
    the_settling_command_of_a_clone_already_gone,
    the_settling_command_where_the_absence_is_unproved,
};
/// Import the two sentences about who holds a slot's claim,
///  which sit beside this file.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_slot_claim_sentences::the_slot_claim_sentence;
/// The word the handler's own read answers with when it meets a holder,
/// which decides which sentence a failed unmount prints.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;

impl RemovalStop {
    /// What:
    ///  The sentence a person reads about one stop.
    /// Why:
    ///  Every one of them says what refused,
    ///  that nothing was destroyed,
    ///  and what changes before a retry,
    ///  because the removal keeps the registration and the records and leaves the clone alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stop.message();
    /// ```
    pub fn message(&self) -> String {
        // What: a stop that came after an act of force names that act first.
        // Why: the report a finished removal writes is the only other place it is said, and a stop is what the person gets instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = theWordsOfWhatForceDid(self); if (first !== undefined) return first;
        // ```
        if let Some(said) = super::a_stops_first_act::the_words_of_what_force_did(self) {
            return said;
        }
        // The refusals a force count decides print from their own file, so this one holds the stops that no force changes.
        if let Some(sentence) = forced_refusal_sentence(self) {
            return sentence;
        }
        // What: the lineage refusals, which stand before the removal's first delete, print from their own file too.
        // Why:  each of them names an object the proof compared, and they are the longest set of arms this walk would
        //  otherwise hold (the same eight the design's step 2 lists).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lineage = lineageRefusalSentence(self); if (lineage !== undefined) return lineage;
        // ```
        if let Some(sentence) = lineage_refusal_sentence(self) {
            return sentence;
        }
        return match self {
            RemovalStop::WorktreeKept(reason) => reason.clone(),
            RemovalStop::CompareCloneNotCleared {
                slot,
                reason,
            } => format!(
                "the comparison clone of the interrupted add at `{slot}` could not be cleared ({reason}), so this removal destroyed nothing and left the binding, registration, clone and comparison records as they stood. Ways forward: fix what the reason names, such as starting the root handler or releasing the holder of the comparison clone's mount, and run `git worktree remove -- {slot}` again; the removal clears the comparison clone before it unmounts or destroys anything else."
            ),
            RemovalStop::NoBinding {
                slot,
                reason,
            } => format!(
                "the binding the add wrote for the slot `{slot}` could not be read ({reason}), so nothing proves which clone, origin or registration this removal is about. Nothing was destroyed, and the registration stands. Ways forward: read the binding record filed under the slot's name in the wrapper's record folder, and run the removal again once it reads; a removal never repairs or removes one."
            ),
            RemovalStop::BindingIncomplete {
                slot,
                field,
            } => format!(
                "the binding the add wrote for the slot `{slot}` carries no `{field}`, so the removal cannot prove the clone's lineage. Nothing was destroyed, and the registration stands. Ways forward: read the binding record under the slot's name and run the removal again once it carries the field; a slot whose add never reached the clone has nothing for a removal to destroy."
            ),
            RemovalStop::TheSlotIsClaimed {
                slot,
                pid,
                path,
                forced_act_since,
            } => the_slot_claim_sentence(
                slot.as_str(),
                *pid,
                path.as_path(),
                forced_act_since.as_deref(),
            ),
            RemovalStop::TheClaimCannotBeTaken {
                slot,
                said,
            } => format!(
                "the claim on the slot `{slot}` cannot be taken ({said}), so this removal took no claim, read no record and destroyed nothing. Nothing was destroyed by this run. Ways forward: read what the message names, check whether a command of the wrapper is working on this slot, and run the removal again; a claim file is the object that decides who may work on the slot, so no automatic step removes one."
            ),
            RemovalStop::OriginCheckRefused {
                refusal,
                history,
            } => refusal.message(history),
            RemovalStop::TheSnapshotSetIsNotSendable {
                said,
                sent,
            } => format!(
                "this removal cannot submit its verified snapshots as one request: {said} No snapshot request was sent for that set, and {sent} request(s) this run already sent are recorded in the plan. The removal stops with the clone unmounted and the intent and the plan standing. Ways forward: read the plan's file in the wrapper's plan folder; the set is rebuilt from a fresh inventory before the next attempt, and a byte budget sized to the set is what removes this stop."
            ),
            RemovalStop::ThePlanCouldNotHoldTheAnswer {
                slot,
                path,
                said,
                what_became_of_the_clone,
            } => {
                // What: the whole sentence of a plan write that refused, built where the words of it sit together.
                // Why:  the state the site decided and the slot it names are what a person acts on, and the words of
                //  the three states would double this file's length (finding L1 of the second-pass read of
                //  `0.6.1-alpha.67`, of 2026-12-07).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return thePlanWriteThatFailedSentence(slot, path, said, whatBecameOfTheClone);
                // ```
                the_plan_write_that_failed_sentence(
                    slot.as_deref(),
                    path.as_path(),
                    said.as_str(),
                    *what_became_of_the_clone,
                )
            }
            RemovalStop::TheStopAndThePlanWriteThatFailed {
                stop,
                plan_write,
            } => the_arm_and_the_plan_write(stop.message().as_str(), plan_write.message().as_str()),
            RemovalStop::TheCloneIsUnmountedBeforeThisStop {
                slot,
                then,
            } => {
                // What: the stop's own sentence, then the clause that says the clone left its slot and the way back.
                // Why:  the clause stands where the removal knows the clone is unmounted, and the stop's own words
                //  are the first thing a person reads (finding L3 of the second-pass read of `0.6.1-alpha.67`).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return theUnmountClause(slot, then.message());
                // ```
                the_unmount_clause(slot.as_str(), then.message().as_str())
            }
            RemovalStop::APlanStands {
                slot,
                path,
            } => format!(
                "a removal's destruction plan for the slot `{slot}` stands at {}, and this entry writes a plan only when none stands. Nothing was destroyed, every snapshot and bookmark stands, and the registration stands. Ways forward: the removal that wrote this plan continues from it, and a resumed removal reads its lines so a snapshot it already recorded is proved rather than requested again.",
                path.display()
            ),
            RemovalStop::NoRunNonce {
                reason,
            } => format!(
                "this removal cannot make the nonce that ties its record to its own invocation ({reason}). Nothing was destroyed, every snapshot and bookmark stands, and the registration stands. Ways forward: run the removal again; if the machine's random source keeps failing, an administrator has to repair it before a removal can record anything."
            ),
            RemovalStop::NoOwnerIdentity {
                reason,
            } => format!(
                "this process's own birth identity could not be read ({reason}), so a record it wrote could not name the removal that wrote it. Nothing was destroyed, and the registration stands. Ways forward: run the removal again; a machine whose process table cannot be read cannot tell a running removal from an abandoned one."
            ),
            RemovalStop::ASnapshotIsNotTheRecordedOne {
                snapshot,
                recorded_guid,
                recorded_txg,
                live_txg,
                live_name,
            } => format!(
                "the plan recorded the snapshot `{snapshot}` with GUID `{recorded_guid}` in creation transaction group {recorded_txg}, and the live object carrying that GUID is `{live_name}` in group {live_txg}, so it is not the object this removal planned. Nothing was destroyed for that name, and the plan keeps every line it had. Ways forward: compare the two identities with `zfs get -H -p -o value guid,createtxg <name>`; no wrapper command settles this, because an outcome is never replaced with a guess."
            ),
            RemovalStop::TheCloneNameWasReused {
                name,
                recorded_guid,
                live_guid,
            } => format!(
                "the name `{name}` now holds a dataset with GUID `{live_guid}` and the plan recorded `{recorded_guid}`, so the recorded clone's absence is unproved and nothing is settled. Ways forward: inspect `{name}`, and run the removal again once nothing holds that name; no command of this wrapper settles a reused name."
            ),
            RemovalStop::TheRootScanStoppedADelete {
                report,
                cancellation,
            } => {
                if let Some(outcome) = cancellation {
                    return format!("{}\n{report}", outcome.message());
                }
                format!(
                    "The removal stopped before the next delete. {report}\nThe clone is unmounted. Check the plan for earlier losses. Release any remaining mounts and retry, or run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` to remount it."
                )
            }
            RemovalStop::HoldersSeeTheClone {
                ..
            }
            | RemovalStop::TheForcedActEndedTheHoldersFirst {
                ..
            } => the_holders_sentence(self),
            RemovalStop::TheForcedArmMadeNoEnding {
                said,
            } => String::from(said.as_str()),
            RemovalStop::TheActWentToAChildOfItsOwnSession {
                said,
            } => String::from(said.as_str()),
            RemovalStop::TheSnapshotsRemain {
                names,
            } => format!(
                "this run left snapshots of the clone that the plan does not record as destroyed, so the head destroy was not sent. The clone stands and the plan keeps every line and its answers. The names and their states are:\n{}\nWays forward: run the removal again, which proves each name by its GUID before it submits anything, and release any hold or dependent clone the pool named.",
                names.join("\n")
            ),
            RemovalStop::TheOriginCleanupCouldNotBeRecorded {
                path,
                said,
            } => format!(
                "the origin cleanup record at {} could not be written ({said}), so this removal refused before its first destroy. Nothing was destroyed and the clone stands unmounted with the plan and the intent kept. Ways forward: fix what refused the write and run the removal again; a removal that destroyed without this record would leave the checkout's origin snapshot with nothing that carries its cleanup.",
                path.display()
            ),
            RemovalStop::TheOriginCleanupsRecordCouldNotGoAfterTheDestroy {
                path,
                said,
            } => format!(
                "the origin cleanup record at {} could not be written by this removal's own attempt ({said}), and the clone was already destroyed when that attempt ran: this run destroyed the clone's own snapshots and its head, so nothing of the clone stands and the record it owed is the checkout's origin snapshot's cleanup. The plan keeps every line this run wrote, and the record stands as it stood. Ways forward: fix what refused the write and run the removal again, which adopts the plan and finishes the cleanup without destroying anything twice; the plan's own lines are the record of what this run destroyed.",
                path.display()
            ),
            RemovalStop::TheCloneIsTheSettlingCommands {
                slot,
                path,
                head,
            } => the_settling_command_of_a_clone_already_gone(
                slot.as_str(),
                path.as_path(),
                head.as_str(),
            ),
            RemovalStop::NoLiveIntent {
                clone,
            } => format!(
                "a destruction plan stands for `{clone}`, and the clone's own `unmount` property names no request this run may go on from, so nothing proves the unmount the plan claims. Nothing was destroyed. Ways forward: run `git worktree add` at the slot again if the worktree must come back, or read the plan's file in the wrapper's plan folder; a removal never removes the property a person wrote."
            ),
            RemovalStop::TheClonesAbsenceCouldNotBeProved {
                slot,
                path,
                head,
                reason,
            } => the_settling_command_where_the_absence_is_unproved(
                slot.as_str(),
                path.as_path(),
                head.as_str(),
                reason.as_str(),
            ),
            RemovalStop::ThePlanContradictsThePool {
                head,
                clone,
            } => format!(
                "the plan says `head={head}` and the clone `{clone}` still answers on the pool, so the record and the pool disagree about whether a destroy happened. Nothing was destroyed. Ways forward: read the plan's file in the wrapper's plan folder and compare it with the pool; a removal never rewrites a recorded outcome to match what it finds."
            ),
            RemovalStop::TheOwedPropertyCouldNotBeWritten(clone, said) => format!(
                "the clone `{clone}` stays unmounted with its worktree folder and Git entry still present, and the property that tells the boot sweep its destruction is owed could not be written ({said}). Its destruction plan is published with head `owed`. Nothing was destroyed. Ways forward: fix what the pool answered for that property, then run the removal again or wait for a later command or the commit service to finish the owed destruction."
            ),
            RemovalStop::TheSettleRefused {
                step,
                said,
            } => format!(
                "the clone is proved destroyed, and the settle stopped at `{step}` ({said}). The plan keeps the record of what was destroyed, and the origin cleanup record stands. Ways forward: read the plan's file in the wrapper's plan folder, fix what the step names, and run the removal again; it adopts the plan and finishes the settle without destroying anything twice."
            ),
            RemovalStop::TheRecordsCouldNotGo {
                path,
                said,
            } => format!(
                "the clone is proved destroyed and the settle finished, and the removal's own records could not go: {} ({said}). Nothing is destroyed again by a later run. Ways forward: remove what the message names once you have read it; the plan is the last witness and is removed only after the binding's files are proved gone.",
                path.display()
            ),
            // What: the handler still sees another mount before its first mount call.
            // Why: the receipt cannot tell us how many forces the caller supplied.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (step === RefusalWord.HolderHeld.word()) return theHolderTheHandlerNamed(said);
            // ```
            RemovalStop::UnmountFailed {
                step,
                said,
            } if step == RefusalWord::HolderHeld.word() => the_holder_the_handler_named(said),
            // The receipt wait can end before the handler unmounts the clone.
            // No process was identified by that observation.
            RemovalStop::UnmountFailed {
                step,
                said,
            } if step == "receipt" => format!(
                "The unmount step `{step}` did not confirm the result ({said}). This step made no destruction plan and destroyed nothing. A missing answer alone identifies no holder. Ways forward: inspect the slot's mount and the receipt from the original checkout. After a late unmount, use `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` to request a checked mount before inspecting the worktree. Use just the slot name under `.claude/worktrees`. Keep the clone and its snapshot until the mount and the files have been checked."
            ),
            RemovalStop::UnmountFailed {
                step,
                said,
            } if step == crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_checks::STAGING_FOLDER_STEP => format!(
                "The handler could not use the staging folder at step `{step}` ({said}). Removal stopped before writing a destruction plan. Check the handler's journal for the precise reason. The staging folder in the account's cache must have the same owner as the cache, be empty and have mode 0700. Leave any mount or existing files in place for diagnosis. A retry can clear the extra group bit on an empty private folder left by an older build. Run git worktree remove again after checking the folder."
            ),
            RemovalStop::UnmountFailed {
                step,
                said,
            } if step == "slot-identity" => format!(
                "the unmount step `{step}` did not prove the clone absent ({said}), so the removal stops before it records a destruction plan and before the forced act is asked. Nothing was destroyed, every snapshot and bookmark stands, and the clone either stays where the step left it or stands at its slot again. Ways forward: run the removal again, or run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` to request the mount back."
            ),
            RemovalStop::UnmountFailed {
                step,
                said,
            } => format!(
                "the unmount step `{step}` did not prove the clone absent ({said}), so the removal stops before it records a destruction plan and before the forced act is asked. Nothing was destroyed, every snapshot and bookmark stands, and the clone either stays where the step left it or stands at its slot again. Ways forward: find what holds the clone, release it, and run the removal again. The commonest holder is a process of this command's own mount namespace whose working directory or open file is inside the clone, such as a shell standing in the slot: no read of this release names one, and no force count ends one, so leaving that folder or ending that job is what frees this unmount. Two forces end the holders a fresh all-namespace scan names in another mount namespace, and that act runs only after this step has proved the clone unmounted, so no force count reaches the holder that stopped this unmount."
            ),
            RemovalStop::TheIntentValuesCouldNotBeNamed {
                said,
            } => format!(
                "{said}. Nothing was written on the clone: no caller property, no force property and no intent, so no handler was asked to unmount anything, and the clone stands at its slot with its registration, its plan and its records as they were. Ways forward: run the removal again from a command that stays alive for the whole unmount, because the handler proves the process the clone names is alive before each signal and each unmount, and a request whose caller cannot be named is one it could never prove."
            ),
            RemovalStop::TheStagingFolderCouldNotBeMade {
                said,
                ..
            } if said.starts_with("another removal still owns the staging folder") => String::from(said.as_str()),
            RemovalStop::TheStagingFolderCouldNotBeMade {
                step,
                said,
            } => format!(
                "the staging folder this removal's unmount binds, in this account's `.cache`, could not be made (`{step}`: {said}), so the removal stopped before it asked the handler to unmount anything. Nothing was destroyed, and the clone stands with its plan, its binding and its intent as they were. Ways forward: the wrapper makes that folder only after the `user-cache` pin check, so a home that cannot be read, a pin this release cannot read, a `.cache` whose mount is not the pinned dataset, and an entry in the folder's name that is not a folder this route may use each refuse here; fix what the step names and run the removal again."
            ),
            RemovalStop::TheRemovalCancelledItself {
                said,
            } => String::from(said.as_str()),
            RemovalStop::TheHeadDestroyWasRefused {
                errno,
                names,
            } => the_head_destroy_was_refused_sentence(*errno, names.as_slice()),
            RemovalStop::TheDestroyStillMetAHolder {
                clone,
                said,
                asks,
                waited_milliseconds,
                keepers,
            } => the_destroy_still_met_a_holder_sentence(
                clone.as_str(),
                said.as_str(),
                *asks,
                *waited_milliseconds,
                keepers.as_slice(),
            ),
            RemovalStop::TheReAskBoundHasNoValue {
                said,
            } => format!(
                "the forced arm of this build answered no bound on how long its destroy may be asked again ({said}), so the removal stopped before it sent one. Nothing was destroyed by this run, the plan keeps every line it had, and the clone stands. Ways forward: this is a build whose `T_release` was left unset, which no release does; install a release that sets it and run the removal again."
            ),
            RemovalStop::TheRemovalCouldNotCancelItself {
                stop,
                said,
            } => format!(
                "{stop}, so the removal could not take its own `unmount` request back by putting the clone at its slot: {said}. Nothing of the clone's own history was destroyed by a stop that came before a delete, and the plan keeps every line it had. The command that does it is `git monochromatic-git-policy-cli cancel-worktree-removal <slot>`. Ways forward: read what refused, run that command to finish taking the request back, or run the removal again once the request can be answered."
            ),
            // The five stops a force count decides print from `removal_force_refusal_sentences.rs`, which `message` asks
            //  first; this arm keeps the match whole rather than pretending no such stop exists.
            other => other.message(),
        };
    }
}
