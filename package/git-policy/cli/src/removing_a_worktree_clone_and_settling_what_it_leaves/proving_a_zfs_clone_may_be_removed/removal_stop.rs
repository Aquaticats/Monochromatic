//! What:
//!  Why a removal stopped before its first delete:
//!  each check that refused,
//!  the objects it named,
//!  and the sentence a person reads.
//! Why:
//!  The design requires a refusal to name the mismatched dataset,
//!  snapshot or dependency,
//!  to keep the registration and the records,
//!  and to report the need for administrator lineage recovery before a retry:
//!  "Name the mismatched dataset,
//! snapshot or dependency,
//! keep the registration and removal record,
//! and report the need for administrator lineage recovery before retry.
//! Do not try a subset,
//! promote back automatically,
//! or invoke ordinary Git removal to clear the slot" (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//! "Removal and recovery",
//! step 2).
//!  One type carries every stop so the removal has one place to print from and one place to keep its
//!  promise that nothing was deleted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Stop = { kind: 'transferred-history'; snapshot; guid; createtxg } | ...;
//! throw new Error(stop.message());
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::planned_origin::OriginRefusal;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::removal_history::RemovalHistory;
use std::path::PathBuf;

/// What:
///  One refused bookmark:
///  the object the rule refused and the reason its tuple is not explained.
/// Why:
///  The decided rule refuses the whole removal and names each refused bookmark,
///  so a person can destroy the one the design leaves to them and retry
///  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
///  "Bookmarks on a clone being removed").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusedBookmark = { name; guid; createtxg; reason: 'no-live-snapshot' | 'origin-side' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefusedBookmark {
    /// The bookmark's full name,
    /// `<clone>#<bookmark>`.
    pub name: String,
    /// The GUID it carries from the snapshot it was made from.
    pub guid: DatasetGuid,
    /// That snapshot's creation transaction group.
    pub createtxg: u64,
    /// Why the rule refuses it.
    pub reason: BookmarkRefusalReason,
}

/// What:
///  Why one bookmark's tuple is not explained.
/// Why:
///  The two reasons have different ways forward:
///  a stamp from a snapshot that is already gone is a person's `zfs destroy`,
///  and one that matches the origin side is history this clone inherited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reason = 'no-live-or-planned-snapshot' | 'matches-the-origin-side';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BookmarkRefusalReason {
    /// Neither a live passing clone snapshot nor a recorded plan line carries its tuple.
    Unexplained,
    /// The origin-side inventory the add recorded carries its tuple.
    OriginSide,
}

impl BookmarkRefusalReason {
    /// The clause a message prints.
    pub fn clause(self) -> &'static str {
        return match self {
            BookmarkRefusalReason::Unexplained => {
                "no live snapshot of this clone and no recorded plan line carries its tuple, so this clone did not make it"
            }
            BookmarkRefusalReason::OriginSide => {
                "the origin-side inventory the add recorded carries its tuple, so it came from the history this clone inherited"
            }
        };
    }
}

/// What:
///  What a removal did to the clone before it stopped at a plan it could not write,
///  and whether a destruction plan stands there.
/// Why:
///  The plan's folder and the plan's publish are the last two steps of the half that unmounted the clone,
///  so a stop at either of them is reached with the clone out of its slot,
///  and the way a person has back to a mounted clone is the cancellation command where a plan stands
///  and the mount or one force where none does.
///  Two producers are other states and say so:
///  the head-gone path stands over a clone an earlier run destroyed,
///  and the plan's own read refuses before this run unmounts anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatThisRunDidToTheClone = 'the-clone-is-unmounted-and-its-plan-stands' | 'the-clone-is-unmounted-and-no-plan-stands' | 'the-clone-was-already-gone-and-its-plan-stands' | 'nothing-was-unmounted-and-its-plan-stands';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhatThisRunDidToTheClone {
    /// This run unmounted the clone from its slot,
    /// and a destruction plan stands at the clone's own name.
    TheCloneIsUnmountedAndItsPlanStands,
    /// This run unmounted the clone from its slot,
    /// and no destruction plan stands,
    /// because this entry refuses one that does.
    TheCloneIsUnmountedAndNoPlanStands,
    /// An earlier run destroyed the clone,
    /// and the destruction plan that says so stands.
    TheCloneWasAlreadyGoneAndItsPlanStands,
    /// This run unmounted nothing,
    /// because the plan's own read refused before the unmount was asked.
    NothingWasUnmountedAndItsPlanStands,
}

/// What:
///  What became of the clone when a plan write the removal made was refused:
///  destroyed,
///  unproved or standing.
/// Why:
///  The plan's writes stand at three points of the removal:
///  the `requested` line before the destroy is asked,
///  the lines a batch's answers settle,
///  and the head's own word after its proof.
///  A person's way back differs by whether the clone is gone,
///  may be gone,
///  or still answers the pool,
///  so the sentence is built from the state the site knows and never from a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatBecameOfTheClone = 'destroyed' | 'unproved' | 'standing';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhatBecameOfTheClone {
    /// The pool proved the clone gone after this removal asked for its destroy.
    Destroyed,
    /// This removal asked the pool to destroy the clone,
    /// and the pool has not proved whether it took it.
    Unproved,
    /// The clone still answers the pool.
    Standing,
}

/// What:
///  Which use of a destruction plan was refused.
/// Why:
///  One force goes past a plan whose own bytes refuse,
///  and no force count passes a folder this route could not make or a plan it could not publish:
///  those are this run's own writes,
///  so the sentence that names them must not offer a force that cannot help
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "One force").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatThePlanCouldNotDo = 'be read' | 'have its folder made' | 'be published';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhatThePlanCouldNotDo {
    /// The plan that stands for this clone was read and its bytes refused.
    BeRead,
    /// The folder this repository's plans are filed in could not be made.
    HaveItsFolderMade,
    /// The plan this run wrote could not be published at its own name.
    BePublished,
}

/// What:
///  Every way a removal stops.
/// Why:
///  A stop before the first delete keeps the registration,
///  the records and every snapshot;
///  a stop after one of the batch's requests keeps the plan's own record of what that request did,
///  and its message says which of the two states it left.
///  Each arm names what a person has to change before a retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Stop = { kind: ... };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RemovalStop {
    /// A worktree check under the claim kept the clone before any unmount.
    WorktreeKept(String),
    /// The comparison clone of a proof could not be cleared before the removal changed anything.
    CompareCloneNotCleared {
        /// The slot whose comparison clone stands.
        slot: String,
        /// Why the comparison clone could not be cleared.
        reason: String,
    },
    /// The add's binding record for this slot could not be read.
    NoBinding {
        /// The slot the record is filed under.
        slot: String,
        /// What the read answered.
        reason: String,
    },
    /// Another command holds the slot's per-slot claim.
    TheSlotIsClaimed {
        /// The slot whose claim another command holds.
        slot: String,
        /// The owning process's id.
        pid: i64,
        /// The claim file that names the owner.
        path: PathBuf,
        /// What:
        ///  The moment the owner took the claim over as a forced removal's detached child,
        ///  and nothing when the owner is a command's own removal.
        /// Why:
        ///  A second command on the slot is told that a forced act is in flight and since when,
        ///  which is a different wait from another command's own removal.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// forcedActSince?: string;
        /// ```
        forced_act_since: Option<String>,
    },
    /// The per-slot claim could not be taken.
    TheClaimCannotBeTaken {
        /// The slot whose claim could not be taken.
        slot: String,
        /// What refused,
        /// in its own words.
        said: String,
    },
    /// The binding record lacks a field a removal needs.
    BindingIncomplete {
        /// The slot the record is filed under.
        slot: String,
        /// The field the removal needs.
        field: &'static str,
    },
    /// A dataset or snapshot the proof reads does not answer the pool.
    DoesNotAnswer {
        /// The object the read named.
        object: String,
        /// What the read answered.
        reason: String,
    },
    /// A recorded identity disagrees with the live one.
    IdentityDiffers {
        /// The object the comparison is about.
        object: String,
        /// The field that differs.
        field: &'static str,
        /// What the add recorded.
        recorded: String,
        /// What the pool answers now.
        live: String,
    },
    /// The clone's live origin is not the origin snapshot the add recorded.
    OriginIsNotTheRecordedOne {
        /// The clone.
        clone: String,
        /// The origin snapshot the add recorded.
        recorded: String,
        /// The clone's live origin,
        /// or nothing when it has none.
        live: Option<String>,
    },
    /// One live snapshot of the clone is not the clone's own:
    /// it was made at or before the clone itself.
    TransferredHistory {
        /// The clone.
        clone: String,
        /// The snapshot.
        snapshot: String,
        /// Its creation transaction group.
        createtxg: u64,
        /// The clone's own.
        clone_createtxg: u64,
    },
    /// One live object of the clone carries a tuple the origin-side inventory recorded.
    OriginSideHit {
        /// Whether the object is a snapshot or a bookmark.
        kind: EntryKind,
        /// Its full name.
        name: String,
        /// The GUID it carries.
        guid: DatasetGuid,
    },
    /// The origin-side inventory the add recorded could not be read.
    OriginInventoryUnreadable {
        /// The slot the inventory is filed under.
        slot: String,
        /// What the read answered.
        reason: String,
    },
    /// The origin-side inventory names another dataset than the binding does.
    OriginInventoryOfAnotherDataset {
        /// The dataset the inventory inventoried.
        inventory_dataset: String,
        /// The origin dataset the binding records.
        recorded_dataset: String,
    },
    /// The clone's snapshots and bookmarks could not be listed completely.
    InventoryUnreadable {
        /// The clone.
        clone: String,
        /// What the read answered.
        reason: String,
    },
    /// The decided bookmark rule refused one or more bookmarks:
    /// a bookmark no live snapshot of the clone and no line of a standing plan carries,
    /// which one force refuses at and two forces pass.
    BookmarksRefused {
        /// The clone.
        clone: String,
        /// Every bookmark the rule refused,
        /// each named.
        refused: Vec<RefusedBookmark>,
    },
    /// The origin is marked for deferred destroy,
    /// or a check could not judge the clone or its origin,
    /// at the look or at one of the two checks.
    OriginCheckRefused {
        /// Step 15's own refusal,
        /// with its cause,
        /// its counts and its message.
        refusal: Box<OriginRefusal>,
        /// What the plan already records as lost,
        /// which its sentence says,
        /// and nothing on a first removal.
        history: RemovalHistory,
    },
    /// The verified snapshot set is not a request this route will send.
    TheSnapshotSetIsNotSendable {
        /// What the split or the request builder refused,
        /// in its own words.
        said: String,
        /// How many requests this run had already sent,
        /// whose answers the plan records.
        sent: usize,
    },
    /// The plan could not hold an answer the kernel gave,
    /// so it now says less than the pool does.
    ThePlanCouldNotHoldTheAnswer {
        /// What:
        ///  The slot whose clone this removal unmounted before it wrote the plan,
        ///  which the way back its sentence names quotes.
        /// Why:
        ///  Every site that can reach this stop names it,
        ///  and the two builders that append a line to a plan before a destroy is asked carry no slot,
        ///  so the sentence says what it can rather than a name it has not got.
        slot: Option<String>,
        /// The plan's file.
        path: PathBuf,
        /// Why the line could not be written,
        /// in the record's own words.
        said: String,
        /// What this removal had done to the clone when the write refused,
        /// which decides the way back its sentence names.
        what_became_of_the_clone: WhatBecameOfTheClone,
    },
    /// What:
    ///  The stop an arm of the removal was already returning,
    ///  with the sentence of a plan write that failed as a second one.
    /// Why:
    ///  A plan write refused at the `unknown` word of a head destroy,
    ///  or at the word a refused head records,
    ///  stands beside a stop the arm takes for a fault of its own:
    ///  the reused name,
    ///  the pool's unproved absence,
    ///  the refused destroy or the holder it met.
    ///  Returning the plan's refusal in the arm's place would hide the fault a person has to act on,
    ///  and dropping the plan's refusal would leave them a record that says less than the pool does,
    ///  so both sentences stand and the arm's own comes first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Stop = { kind: 'the-stop-and-the-plan-write-that-failed'; stop; planWrite };
    /// ```
    TheStopAndThePlanWriteThatFailed {
        /// The stop the arm took,
        /// whose own sentence a person reads first.
        stop: Box<RemovalStop>,
        /// The plan write that failed after it,
        /// whose sentence follows.
        plan_write: Box<RemovalStop>,
    },
    /// What:
    ///  A stop a removal takes after it has unmounted its clone,
    ///  which adds the sentence that says so and names the way back.
    /// Why:
    ///  The proof of the add's registration,
    ///  the plan's own facts,
    ///  the recorded names' settlement and the two clocks stand after the unmount,
    ///  and their sentences say what refused and that nothing was destroyed
    ///  without saying that the clone left its slot,
    ///  so a person looks for work in an underlay the next mount covers,
    ///  and does not read the command that puts the clone back
    ///  (finding L3 of the second-pass read of `0.6.1-alpha.67`,
    ///  of 2026-12-07).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Stop = { kind: 'the-clone-is-unmounted-before-this-stop'; slot; then };
    /// ```
    TheCloneIsUnmountedBeforeThisStop {
        /// The slot the clone was unmounted from.
        slot: String,
        /// The stop itself,
        /// whose own sentence is read first.
        then: Box<RemovalStop>,
    },
    /// A destruction plan for this clone already stands,
    /// and a resumed removal is what continues it.
    APlanStands {
        /// The slot the plan belongs to.
        slot: String,
        /// The plan's file.
        path: PathBuf,
    },
    /// The destruction plan could not be read,
    /// or this run could not write its own,
    /// and this removal carried no force to go past the file that stands.
    PlanUnreadable {
        /// The slot the plan belongs to.
        slot: String,
        /// The plan's file,
        /// or the folder the run could not make.
        path: PathBuf,
        /// Why it was not read,
        /// or why this run's own plan could not be written.
        refusal: super::plan_refusal::PlanRefusal,
        /// What the plan was wanted for,
        /// which decides whether a force is a way through.
        what_the_plan_could_not_do: WhatThePlanCouldNotDo,
        /// What this run did to the clone before this stop,
        /// which the sentence of a plan this run could not write names,
        /// because a person's way back differs by whether the clone left its slot and by whether a plan stands.
        what_this_run_did_to_the_clone: WhatThisRunDidToTheClone,
    },
    /// The clone the add recorded cannot be proved,
    /// and this removal carried less than two forces.
    TheCloneCannotBeProved {
        /// The slot whose clone it is.
        slot: String,
        /// What the proof refused,
        /// in its own words with the identities it compared.
        cause: String,
        /// The GUID the add's record held.
        recorded_guid: String,
        /// The GUID the pool answered,
        /// when it answered one.
        answered_guid: Option<String>,
    },
    /// A forced removal went past a plan it could not read,
    /// and the clone that plan's record names does not answer the pool.
    ThePlanIsUnreadableAndTheCloneIsGone {
        /// The slot whose plan it is.
        slot: String,
        /// The plan's file.
        path: PathBuf,
        /// What the pool answered for the record's clone dataset.
        reason: String,
    },
    /// The lock this add did not write could not be deleted,
    /// which two forces ask for and the removal stops on when it fails.
    TheLockCouldNotGo {
        /// The lock's file.
        path: PathBuf,
        /// Why the unlink failed.
        said: String,
    },
    /// The removal's own run nonce could not be made.
    NoRunNonce {
        /// What the random source answered.
        reason: String,
    },
    /// This process's own birth identity could not be read,
    /// so the plan cannot name its writer.
    NoOwnerIdentity {
        /// What the read answered.
        reason: String,
    },
    /// A live snapshot carries a recorded GUID in another creation transaction group,
    /// so it is not the object this plan recorded.
    ASnapshotIsNotTheRecordedOne {
        /// The snapshot's recorded name.
        snapshot: String,
        /// The recorded GUID.
        recorded_guid: String,
        /// The recorded creation transaction group.
        recorded_txg: u64,
        /// The live one.
        live_txg: u64,
        /// The live snapshot's full name,
        /// which differs from the recorded one when a snapshot was renamed.
        live_name: String,
    },
    /// The recorded clone's name now holds another object.
    TheCloneNameWasReused {
        /// The recorded name.
        name: String,
        /// The recorded GUID.
        recorded_guid: String,
        /// The live one.
        live_guid: String,
    },
    /// The root service's matching evidence is missing or names a private copy.
    TheRootScanStoppedADelete {
        /// What was known before this unmount,
        /// independent of the caller's view.
        report: String,
        /// The attempt to remount,
        /// when the command supplied that step.
        cancellation: Option<Box<RemovalStop>>,
    },
    /// All-namespace holders the fresh scan named stand between the removal and its destroy,
    /// and this removal carried less than two forces.
    HoldersSeeTheClone {
        /// The slot the removal is removing,
        /// which the sentence names with the way back.
        slot: String,
        /// Each namespace and the mounts it holds,
        /// in the scan's own words.
        holders: Vec<String>,
        /// How many reads the scan could not complete.
        incomplete: usize,
    },
    /// Two forces handed the holders a fresh scan named to the forced arm,
    /// and the arm made no ending,
    /// with its own sentence about every holder,
    /// its kind,
    /// and what that kind owes.
    TheForcedArmMadeNoEnding {
        /// The sentence the forced arm answered,
        /// which names every holder it met.
        said: String,
    },

    /// The fresh scan before a destroy sees the clone held again,
    /// after the act this removal asked once.
    TheForcedActEndedTheHoldersFirst {
        /// The slot the removal is removing,
        /// which the sentence names with the way back.
        slot: String,
        /// Each namespace and the mounts it holds,
        /// in the scan's own words.
        holders: Vec<String>,
        /// How many reads the scan could not complete.
        incomplete: usize,
    },

    /// The act went to a child of its own session,
    /// or may have:
    /// the child did not say which session it started.
    /// Either way the child holds the slot's claim or may yet take it,
    /// so the order leaves the claim as it stands and this command's return rewrites nothing.
    TheActWentToAChildOfItsOwnSession {
        /// The line a person reads:
        /// the child,
        /// what this command had done,
        /// where the record of what the child ended is,
        /// and the status this command ends with.
        said: String,
    },

    TheSnapshotsRemain {
        /// Every name whose current state is not `destroyed`,
        /// with that state.
        names: Vec<String>,
    },
    /// The origin cleanup record could not be written,
    /// so the removal refused before its first destroy.
    TheOriginCleanupCouldNotBeRecorded {
        /// The record's file.
        path: PathBuf,
        /// Why it could not be written,
        /// in the record's own words.
        said: String,
    },
    /// The clone is proved gone,
    /// and its plan's head word says no destroy of this run's may have sent it,
    /// so the settling command is the route.
    TheCloneIsTheSettlingCommands {
        /// The slot whose clone is gone.
        slot: String,
        /// The plan that stands.
        path: PathBuf,
        /// The plan's head word.
        head: String,
    },
    /// A standing plan has no live unmount intent,
    /// so nothing proves the unmount it claims.
    NoLiveIntent {
        /// The clone,
        /// with what the property held instead.
        clone: String,
    },
    /// A plan's head word contradicts the clone the pool answers.
    ThePlanContradictsThePool {
        /// The plan's head word.
        head: String,
        /// The clone that answered.
        clone: String,
    },
    /// The registration's lock holds words this add cannot attribute to itself,
    /// so a person's lock may stand on it and the removal refuses before its first write.
    TheLocksWordsAreNotThisAdds {
        /// The slot the lock stands on.
        slot: String,
        /// What the lock holds,
        /// or why its read refused it.
        cause: String,
    },
    /// The pool could not prove whether the clone a standing plan names is gone,
    /// so the plan's own resume path cannot be chosen.
    TheClonesAbsenceCouldNotBeProved {
        /// The slot the plan belongs to.
        slot: String,
        /// The plan's file.
        path: PathBuf,
        /// The plan's head word.
        head: String,
        /// What the read answered.
        reason: String,
    },
    /// The clone dataset whose property refused,
    /// and what the write answered.
    TheOwedPropertyCouldNotBeWritten(String, String),
    /// The registration settle refused.
    TheSettleRefused {
        /// The step that refused.
        step: String,
        /// What it answered.
        said: String,
    },
    /// The removal's records could not be removed after a proved destruction.
    TheRecordsCouldNotGo {
        /// The file that refused.
        path: PathBuf,
        /// Why.
        said: String,
    },
    /// The unmount request was refused,
    /// retained a mount,
    /// or did not answer.
    UnmountFailed {
        /// The step that refused.
        step: String,
        /// What it answered.
        said: String,
    },
    /// The caller property this removal's intent travels with,
    /// and the force property it travels with,
    /// could not be named,
    /// so the removal wrote no intent and asked for nothing.
    TheIntentValuesCouldNotBeNamed {
        /// The whole sentence,
        /// naming what could not be read and the state the clone is left in.
        said: String,
    },
    /// The folder the handler binds could not be made,
    /// so this removal stopped before it asked for an unmount.
    TheStagingFolderCouldNotBeMade {
        /// The step that refused:
        /// the account's home,
        /// the pin,
        /// or the folder itself.
        step: String,
        /// What it answered.
        said: String,
    },
    /// A holder stopped the removal,
    /// its answer put the clone back at its slot,
    /// and the removal's report is the answer's own.
    TheRemovalCancelledItself {
        /// The report the answer wrote,
        /// one line per name.
        said: String,
    },
    /// The head destroy did not take the clone,
    /// and the answer was not a holder the removal cancels itself for.
    TheHeadDestroyWasRefused {
        /// The kernel's errno,
        /// when it kept one.
        errno: Option<u32>,
        /// Every name the pool still answers,
        /// with its state in the plan.
        names: Vec<String>,
    },
    /// What:
    ///  The destroy was asked again after the last holder left,
    ///  every one of those asks answered a holder,
    ///  and the act's own bound passed with the clone still there.
    /// Why:
    ///  The pool's word is what a person has to act on,
    ///  and the count of asks and the time they took are what says the bound
    ///  was spent and not that one refusal was read as the last.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Stop = { kind: 'destroy-still-met-a-holder'; clone; said; asks; waitedMilliseconds };
    /// ```
    TheDestroyStillMetAHolder {
        /// The clone whose destroy every ask refused.
        clone: String,
        /// The pool's own words for its last refusal.
        said: String,
        /// How many times the destroy was asked.
        asks: u32,
        /// How long the asking took,
        /// measured by the act and never estimated.
        waited_milliseconds: u128,
    },
    /// The forced arm answered no bound for the destroy's re-ask,
    /// so this build cannot say how long the act may keep asking.
    TheReAskBoundHasNoValue {
        /// What the arm answered,
        /// which names the constant the build left unset.
        said: String,
    },
    /// A holder stopped the removal and the answer could not put the clone back.
    TheRemovalCouldNotCancelItself {
        /// Where the removal stopped.
        stop: &'static str,
        /// What the answer said.
        said: String,
    },
    /// The origin cleanup record could not be written by the attempt that runs
    /// after the clone's own history and its head are destroyed.
    TheOriginCleanupsRecordCouldNotGoAfterTheDestroy {
        /// The file the record would stand at.
        path: PathBuf,
        /// What refused the write,
        /// in the refusal's own words.
        said: String,
    },
    /// What force did before this removal stopped,
    /// in the order it did it,
    /// and the stop it then took.
    /// A run that destroyed a clone without a proof prints the line naming both GUIDs here when it stops,
    /// because the report that prints it is written only by a removal that finishes.
    TheActsOfForceBeforeTheStop {
        /// The lines the report would have printed,
        /// in order.
        lines: Vec<String>,
        /// The stop the removal then took.
        then: Box<RemovalStop>,
    },
}

impl RemovalStop {
    /// What:
    ///  The stop with the sentence that says this removal had already unmounted the clone,
    ///  where the stop is one of the five whose own words say nothing of the slot,
    ///  and the stop itself everywhere else.
    /// Why:
    ///  The five are raised both before the unmount and after it,
    ///  so the clause cannot stand in their own sentences:
    ///  it is added where the removal knows the clone left its slot,
    ///  and a stop raised before the unmount keeps the words it had.
    ///  A stop already carrying the clause is left as it stands,
    ///  so two callers that wrap one stop do not say it twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const afterTheUnmount = (stop, slot) =>
    ///   [DoesNotAnswer, IdentityDiffers, NoRunNonce, NoOwnerIdentity, ASnapshotIsNotTheRecordedOne]
    ///     .includes(stop.kind) ? { kind: 'the-clone-is-unmounted-before-this-stop', slot, then: stop } : stop;
    /// ```
    pub(super) fn after_the_unmount(
        self,
        slot: &str,
    ) -> RemovalStop {
        // What: whether this stop is one of the five whose sentence says what refused and nothing of the slot.
        // Why:  `matches!` reads the kind without moving the value, so the stop can be carried inside the wrapper
        //  that answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const withoutTheSlot = ['DoesNotAnswer', 'IdentityDiffers', 'NoRunNonce', 'NoOwnerIdentity', 'ASnapshotIsNotTheRecordedOne'].includes(stop.kind);
        // ```
        let without_the_slot: bool = matches!(
            &self,
            RemovalStop::DoesNotAnswer { .. }
                | RemovalStop::IdentityDiffers { .. }
                | RemovalStop::NoRunNonce { .. }
                | RemovalStop::NoOwnerIdentity { .. }
                | RemovalStop::ASnapshotIsNotTheRecordedOne { .. }
        );
        if !without_the_slot {
            return self;
        }
        return RemovalStop::TheCloneIsUnmountedBeforeThisStop {
            slot: String::from(slot),
            then: Box::new(self),
        };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_stop_tests.rs"]
mod tests;
