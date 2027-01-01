//! What:
//!  The sentence a person reads for one refusal.
//! Why:
//!  Each says what was found,
//!  that nothing was changed unless an earlier step changed something,
//!  and the step that repairs it,
//!  because a refused command changes no intent,
//!  no folder and no plan.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! console.error(refusal.message());
//! ```

use super::cancel_refusal::CancelRefusal;
use super::the_refusal_for_a_slot_pointer;

impl CancelRefusal {
    /// What:
    ///  The sentence a person reads for one refusal.
    /// Why:
    ///  Each says what was found,
    ///  that nothing was changed unless an earlier step changed something,
    ///  and the step that repairs it,
    ///  because a refused command changes no intent,
    ///  no folder and no plan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(refusal.message());
    /// ```
    pub fn message(&self) -> String {
        return match self {
            CancelRefusal::NotBeingRemoved {
                slot,
                found,
            } => format!(
                "the slot `{slot}` is not being removed: {found} No destruction plan, no staged-folder record and no local `unmount` request stands for it, so there is nothing to cancel. Nothing was read beyond those records and nothing was changed. Ways forward: a pending add is this state and not a removal, so run the add's own removal command for it; where the slot was a mistyped name, run the command with the slot you meant."
            ),
            CancelRefusal::ASlotOfAnotherRepository {
                slot,
                points_at,
                this_repository,
            } => {
                the_refusal_for_a_slot_pointer::other_registration(slot, points_at, this_repository)
            }
            CancelRefusal::ThePointerIsNotOneGitdirLine {
                slot,
                said,
            } => the_refusal_for_a_slot_pointer::damaged(slot, said),
            CancelRefusal::NoBinding {
                slot,
                reason,
            } => format!(
                "the removal of the slot `{slot}` cannot be reversed: the binding the add wrote for it could not be read ({reason}), so nothing proves which clone, origin or registration this command is about. Nothing was mounted and nothing was changed. Ways forward: an administrator's adoption is the step that repairs a damaged binding; a command never rebuilds or removes one."
            ),
            CancelRefusal::TheBindingIsNotThisSlots {
                slot,
                said,
            } => format!(
                "the removal of the slot `{slot}` cannot be reversed: its binding record {said}. Nothing was mounted and nothing was changed. Ways forward: an administrator's adoption is the step that repairs a damaged binding, and a command never rewrites one to match the slot it was given."
            ),
            CancelRefusal::TheRecordsDisagree {
                what,
                first,
                second,
            } => format!(
                "the removal cannot be reversed: two records disagree about what this clone is, and {what}: one says `{first}` and the other `{second}`. Nothing was mounted and nothing was changed, because a disagreement is never resolved in favour of either record. Ways forward: read the plan, the binding and the clone's property, and run `git monochromatic-git-policy-cli doctor`; where the records cannot be made to agree, an administrator recovers the lineage."
            ),
            CancelRefusal::ALiveRemoval {
                owner,
            } => format!(
                "the removal cannot be reversed while it runs: its claim names the process {owner}. Nothing was mounted and nothing was changed. Ways forward: wait for that removal to finish, or end it, and run the command again once its process is gone."
            ),
            CancelRefusal::TheClaimCouldNotBeTaken {
                said,
            } => format!(
                "the removal cannot be reversed: the clone's removal claim could not be taken ({said}). Nothing was mounted and nothing was changed. Ways forward: read the claim file the message names, and run the command again once the folder is usable."
            ),
            CancelRefusal::TheCloneDoesNotAnswer {
                dataset,
                reason,
            } => format!(
                "the removal cannot be reversed: the clone `{dataset}` does not answer the pool ({reason}). Nothing was mounted and nothing was changed. Ways forward: run the command again once the pool answers for that name."
            ),
            CancelRefusal::TheCloneIsNotTheRecordedOne {
                field,
                recorded,
                live,
            } => format!(
                "the removal cannot be reversed: the clone answers with {field} `{live}`, and the records say `{recorded}`, so the object standing there is not the one this removal proved. Nothing was mounted and nothing was changed. Ways forward: an administrator has to recover the lineage; a command never attaches a clone whose identity differs from the one its records prove."
            ),
            CancelRefusal::TheIntentIsNotALocalRequest {
                clone,
                said,
            } => format!(
                "the removal of `{clone}` cannot be reversed: the clone's own request property reads {said}, and the removal's request is not there. Nothing was mounted and nothing was changed. Ways forward: read the clone's property, run `git monochromatic-git-policy-cli doctor`, and run `git worktree remove` again to resume the removal, which writes its own request."
            ),
            CancelRefusal::TheInventoryIsUnreadable {
                clone,
                reason,
            } => format!(
                "the removal of `{clone}` cannot be reversed: its live snapshots could not be listed completely ({reason}), and a list this route could not read is a refusal rather than an empty history. Nothing was mounted and nothing was changed. Ways forward: run the command again once the pool answers; an outcome this route could not settle is never treated as destroyed or as intact."
            ),
            CancelRefusal::AnUnknownOutcome {
                snapshot,
                guid,
                said,
            } => format!(
                "cannot cancel the removal: the destruction plan records a snapshot whose outcome cannot be settled. `{snapshot}` (GUID `{guid}`) is marked as still being requested, and {said}, so its outcome is unknown. Nothing was mounted and nothing was changed. Ways forward: run `git worktree remove` again for this slot, which settles the plan before anything else, and read `git monochromatic-git-policy-cli doctor`; where that removal also refuses, an administrator recovers the lineage."
            ),
            CancelRefusal::ASnapshotNameIsReused {
                name,
                recorded_guid,
                live_guid,
            } => format!(
                "the removal cannot be reversed: the recorded snapshot name `{name}` now carries GUID `{live_guid}`, and the plan recorded GUID `{recorded_guid}`, so the name was reused for another object and the recorded outcome cannot be settled. Nothing was mounted and nothing was changed. Ways forward: compare the two identities with `zfs get -H -p -o value guid,createtxg <name>`; no wrapper command settles a reused name."
            ),
            CancelRefusal::AnOwedRemovalCannotBeCancelled {
                slot,
                clone,
                path,
            } => format!(
                "the removal of `{slot}` cannot be cancelled: `{clone}` is unmounted and its destruction is owed until no process holds a copy of its mount. The plan at {} records it, and a later command or the commit service destroys the clone once the last copy is gone.",
                path.display()
            ),
            CancelRefusal::TheHeadIsGone {
                slot,
                dataset,
                guid,
                said,
            } => format!(
                "cannot cancel the removal of the slot `{slot}`: its clone is gone. The dataset `{dataset}` (GUID `{guid}`) does not answer and {said}, so the head was destroyed. A cancelled removal cannot bring it back, and nothing was mounted or changed. Ways forward: run `git worktree remove` again for this slot, which settles the registration, the underlay and the origin cleanup; `git monochromatic-git-policy-cli doctor` lists what is still owed."
            ),
            CancelRefusal::TheStagingLookupFailed {
                slot,
                path,
                said,
            } => format!(
                "Cannot tell whether the slot `{slot}` is being removed. The staging record at {} could not be checked ({said}). No cancellation was attempted. Leave the staging files in place. Check access to the account cache and retry the cancellation.",
                path.display()
            ),
            CancelRefusal::ThePlanIsUnreadable {
                path,
                said,
            } => format!(
                "the removal cannot be reversed: the destruction plan at {} could not be read ({said}). Nothing was mounted and nothing was changed, because a plan this route cannot read may describe a destroy nobody can settle. Ways forward: read the plan's file and `git monochromatic-git-policy-cli doctor`; a plan is never removed on a read that failed.",
                path.display()
            ),
            CancelRefusal::ThePlanIsOfAnotherClone {
                path,
                plan_guid,
                recorded_guid,
            } => format!(
                "the removal cannot be reversed: the destruction plan at {} records the clone GUID `{plan_guid}` and the binding records `{recorded_guid}`, so the two records describe different clones. Nothing was mounted and nothing was changed. Ways forward: read both records and `git monochromatic-git-policy-cli doctor`; where they cannot be made to agree, an administrator recovers the lineage.",
                path.display()
            ),
            CancelRefusal::ThePlanCouldNotGo {
                path,
                said,
            } => format!(
                "the removal could not be reversed: the plan at {} witnesses nothing and could not be removed ({said}), so the removal's own records are kept as they stand and nothing further was done. Ways forward: fix what refused the unlink and run the command again; the plan is removed only after the clone and the plan are proved.",
                path.display()
            ),
            CancelRefusal::TheMountRequestCouldNotBeWritten {
                said,
            } => format!(
                "the removal cannot be reversed: the `mount` request could not be written on the clone, and its gate runs before any request ({said}). Nothing was mounted and nothing was changed. Ways forward: read the clone's own request property before any retry, as the writer's sentence says, and run the command again once the machine's ZFS compatibility answers."
            ),
            CancelRefusal::TheHandlerRefused {
                outcome,
                step,
                errno,
            } => format!(
                "the removal was not reversed: the handler answered `{outcome}` at the step `{step}` with errno {errno}. Every record is kept as it stands, the intent still asks for the mount, and a later trigger answers it. Ways forward: read the handler's journal with `journalctl -u reconcile-git-worktree-clone-mounts.service`, fix what the step names, and run the command again."
            ),
            CancelRefusal::NoAnswerAtTheDeadline {
                said,
            } => format!(
                "the removal was not reversed within the deadline: {said} The `mount` request still stands on the clone, so a later trigger may still answer it, and every record is kept as it stands. Ways forward: run `git monochromatic-git-policy-cli doctor` to read the state, and run the command again once the handler answers; a deadline is not a cancellation."
            ),
            CancelRefusal::TheStagedStateIsKept {
                step,
                said,
            } => format!(
                "The cancellation check found the clone at its slot with a mount request in effect. The staging cleanup could not finish ({step}: {said}). This error leaves the mount in place. It does not prove that every removal record is gone. Keep the staging folder and any records or claims. One way forward is to check the mount with `findmnt` and read `zfs: staging-claims:` and `zfs: staging-folder:` in `git monochromatic-git-policy-cli doctor`. If a claim is missing or the folder identity differs, repeating cancellation cannot establish that the folder is safe to remove."
            ),
            CancelRefusal::TheMountStateIsNotTheAnswers {
                said,
            } => format!(
                "the removal was not reversed: {said} Nothing further was done, because a mount this command cannot see is not one it treats as the answer's. Ways forward: check the clone's mount with `findmnt` in the namespace that holds it, and run the command again."
            ),
            CancelRefusal::TheSlotEntriesCouldNotBeSetAside {
                slot,
                said,
            } => format!(
                "the entries in the bare folder below the unmounted clone of `{slot}` were not moved, so the clone cannot be mounted there: {said} Nothing was moved and nothing was mounted. Ways forward: fix what refused the read or rename, then run `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` again; every file stays where it is until it can be moved in one rename on the same filesystem."
            ),
            CancelRefusal::TheSlotFolderIsInUse {
                slot,
                processes,
            } => format!(
                "nothing was moved in the bare folder below the unmounted clone of `{slot}`, because a process still works there: {processes} Nothing was moved and nothing was mounted. Ways forward: end those processes, then run `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` again."
            ),
            CancelRefusal::TheFilesWereMovedAside {
                said,
                folder,
            } => format!(
                "{said} The entries that lay in the bare slot folder were moved to {}, where every one of them is kept until you remove that folder. Ways forward: read the message above, then run `git monochromatic-git-policy-cli cancel-worktree-removal` again or `git monochromatic-git-policy-cli doctor`.",
                folder.display()
            ),
        };
    }
}
