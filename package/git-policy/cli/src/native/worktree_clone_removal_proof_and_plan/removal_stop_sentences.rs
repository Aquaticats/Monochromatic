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

use crate::worktree_clone_binding_record::binding_inventory::EntryKind;
use crate::worktree_clone_removal_proof_and_plan::removal_force_refusal_sentences::forced_refusal_sentence;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::{
    RemovalStop,
    WhatBecameOfTheClone,
};
use crate::worktree_clone_removal_proof_and_plan::removal_stop_sentences_for_the_holders::the_holders_sentence;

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
        return match self {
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
            } => match forced_act_since {
                // What: the sentence a second command reads while a forced removal's detached child still acts.
                // Why:  the wait is a forced act's and not another command's own removal, and a person who
                //  reads only the words about a command would go looking for a command that has already gone.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return forcedActInFlight(slot, pid, path, since);
                // ```
                Some(since) => format!(
                    "a forced act is in flight on the slot `{slot}` (process {pid}, claim file {}, since {since}), so this command took no claim, read no record and destroyed nothing. Nothing was destroyed by this run. Ways forward: wait for that act to finish, and read the receipt it files for how it came out; the next command that reads this slot says that receipt's line once the act has answered, and a claim whose process has gone is taken over by the next command under the claim's own rule.",
                    path.display()
                ),
                None => format!(
                    "another command holds the claim on the slot `{slot}` (process {pid}, claim file {}), so this removal took no claim, read no record and destroyed nothing. Nothing was destroyed by this run. Ways forward: wait for that command to end, or run the removal again once it has; a held slot is refused rather than queued, and a removal that was killed leaves a claim the next command takes over under the claim's own rule.",
                    path.display()
                ),
            },
            RemovalStop::TheClaimCannotBeTaken {
                slot,
                said,
            } => format!(
                "the claim on the slot `{slot}` cannot be taken ({said}), so this removal took no claim, read no record and destroyed nothing. Nothing was destroyed by this run. Ways forward: read what the message names, check whether a command of the wrapper is working on this slot, and run the removal again; a claim file is the object that decides who may work on the slot, so no automatic step removes one."
            ),
            RemovalStop::DoesNotAnswer {
                object,
                reason,
            } => format!(
                "the pool does not answer for `{object}` ({reason}), so the removal cannot prove its lineage and stops before its first delete. Nothing was destroyed, and the registration stands. Ways forward: run the removal again once the pool answers for that name."
            ),
            RemovalStop::IdentityDiffers {
                object,
                field,
                recorded,
                live,
            } => format!(
                "`{object}` answers with {field} `{live}` and the add recorded `{recorded}`, so this object is not the one the add made and the removal stops before its first delete. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; the wrapper never changes a recorded identity to match the pool."
            ),
            RemovalStop::OriginIsNotTheRecordedOne {
                clone,
                recorded,
                live,
            } => format!(
                "the clone `{clone}` answers with origin `{}`, and the add recorded `{recorded}`, so the clone inherited another history than the one this removal proved and stops before its first delete. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; the wrapper never updates the recorded lineage to match an external change.",
                live.as_deref().unwrap_or("none")
            ),
            RemovalStop::TransferredHistory {
                clone,
                snapshot,
                createtxg,
                clone_createtxg,
            } => format!(
                "the live snapshot `{snapshot}` of `{clone}` was created in transaction group {createtxg}, which is not above the clone's own {clone_createtxg}, so it is history this clone inherited rather than made. Destroying it would delete a snapshot the main checkout still depends on, which item 11 measured as a loss no promotion restores. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; the removal refuses a promoted or otherwise mismatched clone before its first delete."
            ),
            RemovalStop::OriginSideHit {
                kind,
                name,
                guid,
            } => format!(
                "the live {} `{name}` carries GUID `{}`, which the origin-side inventory the add recorded also holds, so it belongs to the history this clone inherited. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; a removal destroys only a clone's own snapshots.",
                match kind {
                    EntryKind::Snapshot => "snapshot",
                    EntryKind::Bookmark => "bookmark",
                },
                guid.file_name()
            ),
            RemovalStop::OriginInventoryUnreadable {
                slot,
                reason,
            } => format!(
                "the origin-side inventory the add recorded for the slot `{slot}` could not be read ({reason}), so nothing proves which history this clone inherited. Nothing was destroyed, and the registration stands. Ways forward: read the inventory beside the binding record and run the removal again; the removal never rebuilds or updates one."
            ),
            RemovalStop::OriginInventoryOfAnotherDataset {
                inventory_dataset,
                recorded_dataset,
            } => format!(
                "the origin-side inventory names the dataset `{inventory_dataset}` and the binding records `{recorded_dataset}` as the origin dataset, so the two records disagree about what this clone was cloned from. Nothing was destroyed, and the registration stands. Ways forward: an administrator has to recover the lineage; the removal changes neither record."
            ),
            RemovalStop::InventoryUnreadable {
                clone,
                reason,
            } => format!(
                "the snapshots and bookmarks of `{clone}` could not be listed completely ({reason}), and a list this route could not read is a refusal rather than a short history. Nothing was destroyed, and the registration stands. Ways forward: run the removal again once the pool answers."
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
                // What: the slot as the two parts of the sentence name it:
                //       the clause that says the clone is out of it, and the cancellation command that puts the clone
                //       back.
                // Why:  every reachable write names a slot, and the two line builders that stand before a destroy
                //       name none, so the sentence says the same thing without quoting a name it has not got.
                //  A quoted slot keeps a space, a quote or a `;` one word, and the mark ends the command's options so
                //       a slot that begins with a dash is read as a slot.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [theSlot, cancelled] = slot === undefined ? ['', 'cancel-worktree-removal -- <slot>'] : [` \`${slot}\``, `cancel-worktree-removal -- ${shellQuote(slot)}`];
                // ```
                let (the_slot, cancelled): (String, String) = match slot {
                    Some(named) => {
                        let quoted_slot: String = crate::stale_ref_lock_message::shell_quote(
                            std::path::Path::new(named.as_str()),
                        );
                        (
                            format!(" `{named}`"),
                            format!(
                                "`git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}`"
                            ),
                        )
                    }
                    None => (
                        String::new(),
                        String::from(
                            "`git monochromatic-git-policy-cli cancel-worktree-removal -- <slot>`",
                        ),
                    ),
                };
                // What: the sentence about the clone and the way back that its state allows, which the site of the
                //       refused write decided.
                // Why:  the writes stand before the destroy is asked, between a batch's answers and after the head's
                //  proof, so a sentence that said the clone stands was false where the pool had proved it gone and
                //  unproved where the destroy's effect was not read, and none of them said the clone had left its
                //  slot (finding L1 of the second-pass read of 0.6.1-alpha.67, of 2026-12-07).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [state, wayBack] = aboutTheCloneOf(whatBecameOfTheClone, cancelled);
                // ```
                let (the_state, the_way_back): (&str, String) = match what_became_of_the_clone {
                    WhatBecameOfTheClone::Destroyed => (
                        "The pool has proved the clone destroyed, so nothing of it stands.",
                        format!(
                            "run the removal again, which adopts the plan and finishes this removal's records without destroying anything twice; {cancelled} refuses a clone that is gone, because nothing puts one back."
                        ),
                    ),
                    WhatBecameOfTheClone::Unproved => (
                        "This removal asked the pool to destroy the clone and the pool has not proved whether it took it, so whether the clone stands is unproved.",
                        format!(
                            "run the removal again, which proves the clone's absence before it sends anything, or {cancelled}, which puts the clone back at its slot where the pool still answers it and refuses where the clone is gone."
                        ),
                    ),
                    WhatBecameOfTheClone::Standing => (
                        "The clone still stands on the pool.",
                        format!(
                            "{cancelled} puts the clone back at its slot while the plan records nothing destroyed, or run the removal again, which adopts the plan and finishes it."
                        ),
                    ),
                };
                format!(
                    "the destruction plan at {} could not hold what this removal had to record ({said}). This removal had already unmounted the clone from its slot{the_slot} before it wrote, so the slot's own folder holds no clone any more. {the_state} No further request was sent, and the intent and the plan are kept. Ways forward: repair what refused the write, then {the_way_back} Read the plan's file in the wrapper's plan folder and the clone's own snapshots too; a name the plan calls `planned` may already be gone, and a later attempt settles such a name by a fresh read before anything is sent for it.",
                    path.display()
                )
            }
            RemovalStop::TheStopAndThePlanWriteThatFailed {
                stop,
                plan_write,
            } => format!("{}\n{}", stop.message(), plan_write.message()),
            RemovalStop::TheCloneIsUnmountedBeforeThisStop {
                slot,
                then,
            } => {
                // What: the slot as one shell word, spelled by the crate's one quoter through the delegation
                //       beside it.
                // Why:  the cancellation command below names it, and a slot that begins with a dash reaches the
                //  program as an option.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const quotedSlot = shellQuote(slot);
                // ```
                let quoted_slot: String =
                    crate::stale_ref_lock_message::shell_quote(std::path::Path::new(slot.as_str()));
                format!(
                    "{}\nThis removal had already unmounted the clone from its slot `{slot}` before this stop, so the folder the slot names holds no clone any more. Ways forward: `git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` puts the clone back at its slot where the plan records no destroy, and refuses where one stands recorded, or run the removal again once what this stop names is repaired.",
                    then.message()
                )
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
                "the name `{name}` now holds a dataset with GUID `{live_guid}` and the plan recorded `{recorded_guid}`, so the recorded clone's absence is unproved and nothing is settled. Ways forward: `git monochromatic-git-policy-cli settle-worktree-clone-record` is the command for a slot whose clone cannot be proved gone; no removal settles a reused name."
            ),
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
            } => {
                // What: the slot as one shell word, spelled by the crate's one quoter through the delegation this
                //       folder already takes it through.
                // Why:  the settling command below prints it twice, and a slot may hold a space, a quote or a `;`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const quotedSlot = shellQuote(slot);
                // ```
                let quoted_slot: String =
                    crate::stale_ref_lock_message::shell_quote(std::path::Path::new(slot.as_str()));
                format!(
                    "the clone of the slot `{slot}` is proved gone, and the plan at {} says `head={head}`, so this run cannot have destroyed it. Nothing was changed. Ways forward: `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid <guid>` is the command for a clone destroyed outside its removal; a removal never settles a head it did not request.",
                    path.display()
                )
            }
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
            } => {
                // What: the slot as one shell word, spelled by the crate's one quoter through the delegation beside it.
                // Why:  the settling command the second way forward prints names it twice, and a slot may hold a `;`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const quotedSlot = shellQuote(slot);
                // ```
                let quoted_slot: String =
                    crate::stale_ref_lock_message::shell_quote(std::path::Path::new(slot.as_str()));
                format!(
                    "the destruction plan for the slot `{slot}` stands at {}, and the pool could not prove whether the clone it names is gone ({reason}), so this removal takes neither resume path and changes nothing. Nothing was unmounted, nothing was destroyed, no intent was filed and no plan was written. Ways forward: {} Read the plan's own file for the names it records as destroyed, and run the removal again once the pool answers; a removal never decides a path from a read that stopped.",
                    path.display(),
                    if head == "gone" {
                        format!(
                            "a plan whose head is `gone` is settled by the finish pass once the pool answers, and the settling command refuses it"
                        )
                    } else {
                        format!(
                            "run `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid <guid>` for a clone destroyed outside its removal, or run the removal again and it resumes the plan"
                        )
                    }
                )
            }
            RemovalStop::ThePlanContradictsThePool {
                head,
                clone,
            } => format!(
                "the plan says `head={head}` and the clone `{clone}` still answers on the pool, so the record and the pool disagree about whether a destroy happened. Nothing was destroyed. Ways forward: read the plan's file in the wrapper's plan folder and compare it with the pool; a removal never rewrites a recorded outcome to match what it finds."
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
            RemovalStop::UnmountFailed {
                step,
                said,
            } => format!(
                "the unmount step `{step}` did not prove the clone absent ({said}), so the removal stops before it records a destruction plan and before the forced act is asked. Nothing was destroyed, every snapshot and bookmark stands, and the clone either stays where the step left it or stands at its slot again. Ways forward: find what holds the clone, release it, and run the removal again. The commonest holder is a process of this command's own mount namespace whose working directory or open file is inside the clone, such as a shell standing in the slot: no read of this release names one, and no force count ends one, so leaving that folder or ending that job is what frees this unmount. Two forces end the holders a fresh all-namespace scan names in another mount namespace, and that act runs only after this step has proved the clone unmounted, so no force count reaches the holder that stopped this unmount."
            ),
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
            } => format!(
                "the head destroy of this clone did not take it (errno {}), and every name the pool still answers is:\n{}\nThe clone stands with what this run proved about it, and the plan records the request its head word names. Ways forward: release what holds the clone and run the removal again, which adopts the plan and destroys nothing twice.",
                match errno {
                    Some(held) => held.to_string(),
                    None => String::from("none"),
                },
                if names.is_empty() {
                    String::from("  no snapshot of this clone is left")
                } else {
                    names.join("\n")
                }
            ),
            RemovalStop::TheDestroyStillMetAHolder {
                clone,
                said,
                asks,
                waited_milliseconds,
            } => format!(
                "the destroy of the clone `{clone}` answered a holder each time this removal asked `holder-still-holds`: the pool said `{said}` to each of {asks} requests made within {waited_milliseconds} ms after the last holder left, and the clone still answers. The clone stands with what this run proved about it, and the plan records the request its head word names. Ways forward: run the wrapper's own holder scan to find what still holds the clone, release it, and run the removal again, which adopts the plan and destroys nothing twice; a mount's last reference can be released a moment after the task that held it goes, which is what the act's own bound is for."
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
                "{stop}, so the removal asked to put the clone back at its slot and could not: {said}. Nothing of the clone's own history was destroyed by a stop that came before a delete, and the plan keeps every line it had. Ways forward: read what refused, then run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` to finish putting the clone back, or run the removal again once the request can be answered."
            ),
            // The five stops a force count decides print from `removal_force_refusal_sentences.rs`, which `message` asks
            //  first; this arm keeps the match whole rather than pretending no such stop exists.
            other => other.message(),
        };
    }
}
