//! What:
//!  Every sentence one `git worktree remove` of a slot a whole managed clone is
//!  bound to prints when it refuses:
//!  the record no reader may act on,
//!  the repair one unproved state names,
//!  the slot nothing proves,
//!  the worktree Git itself refuses while the count is zero,
//!  and the clone unmounted from its slot.
//! Why:
//!  Each sentence is read by the same command path,
//!  and they were written beside the decision that chooses them until that file
//!  crossed the linter's line bound,
//!  which is 300 lines here,
//!  so the words live in their own file and the decision names them.
//!  `SPEC.md`'s "Removal of a ZFS worktree clone" and the owner's answers of
//!  2026-11-26 and 2026-11-28 give each one its content.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sentence = unprovedSlotSentence('one', 'no record is filed ...', 'a-mount-no-record-names');
//! ```

use crate::worktree_clone_slot_state::slot_state_classification::ProofStoppedBy;

/// The sentence for a record no reader may act on.
/// Why:
///  A record that cannot be read may name this very slot,
///  so the refusal says what refused and what to repair before the removal runs
///  again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = unreadableRecordSentence('one', 'one.binding: not a record');
/// ```
pub(super) fn unreadable_record_sentence(
    slot: &str,
    reason: &str,
) -> String {
    return format!(
        "`git worktree remove` is refused: a record is filed under the slot name `{slot}` and cannot be read ({reason}), so nothing proves this removal would not delete a managed clone's slot. Nothing was removed and Git did not run. No command of this release settles such a record. Deleting it makes the removal Git's own for a slot nothing then proves: with no record filed under the slot name and no mount at the slot, Git deletes the registration and the slot folder, and a clone bound to that slot is then reachable by nobody. Restore it from a copy if that is not what you mean, then run the removal again."
    );
}

/// What:
///  The repair one refusal of a slot nothing proves names,
///  in the words of the reading that stopped it.
/// Why:
///  The owner's answers of 2026-11-26 and 2026-11-28 give each of these readings
///  its own way forward,
///  and a person meets one sentence rather than a menu.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repair = repairOf('a-destruction-plan-that-cannot-be-read', 'one');
/// ```
pub(super) fn repair_of(
    slot: &str,
    stopped_by: ProofStoppedBy,
) -> String {
    return match stopped_by {
        ProofStoppedBy::AMountNoRecordNames => String::from(
            "If the mount at the slot belongs to a managed clone, restore that clone's binding record; if a person mounted it, unmount it; then run the removal again.",
        ),
        ProofStoppedBy::ARecordOfAnotherPath => String::from(
            "The record belongs to another slot, so a record filed under this slot's name must be corrected or settled before this slot can be removed; then run the removal again.",
        ),
        ProofStoppedBy::AMountThatCannotBeRead => String::from(
            "Read this process's mount table again, and the mount at the slot, so the slot's state can be proved; then run the removal again.",
        ),
        ProofStoppedBy::ADestructionPlanThatCannotBeRead => format!(
            "The plan's file is named above. `git monochromatic-git-policy-cli settle-worktree-clone-record {slot} --confirm-removal-of {slot} --confirm-clone-guid <the last four decimal digits of the clone GUID the record holds>` is the command for a slot whose records must be settled, and it prints the plan it finds without acting on one it cannot read. One force is this route's way through such a plan: `git worktree remove --force {slot}` proves the clone by the record's GUID against the pool, destroys the clone and its snapshots from the pool's own list, and deletes the plan file. Issue 6671 records that this release's forced start stops at the same plan instead."
        ),
        ProofStoppedBy::ACloneAtTheStagingFolder => format!(
            "`git monochromatic-git-policy-cli cancel-worktree-removal {slot}` puts the clone back at its slot from the staging folder, and `git worktree remove --force {slot}` is this route's way through a clone standing there: it unmounts the clone and destroys it once the record's GUID proves it. Issue 6673 records that this release's handler does not finish that unmount."
        ),
        ProofStoppedBy::AnotherReading => {
            String::from("Read what the reason names, then run the removal again.")
        }
    };
}

/// What:
///  The sentence one refusal of a removal prints where nothing proves what the
///  slot holds:
///  what could not be proved,
///  the repair that ends it,
///  and the promise that nothing was removed.
/// Why:
///  The owner's answer of 2026-11-26 refuses the removal in each of the three
///  cases and names what could not be proved,
///  and each case has its own repair,
///  so the sentence is written once from the classification's own words
///  (`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`;
///  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = unprovedSlotSentence('one', 'no record is filed ...', 'a-mount-no-record-names');
/// ```
pub(super) fn unproved_slot_sentence(
    slot: &str,
    reason: &str,
    stopped_by: ProofStoppedBy,
) -> String {
    let repair: String = repair_of(slot, stopped_by);
    return format!(
        "`git worktree remove` is refused: nothing proves what the slot `{slot}` holds ({reason}), so nothing proves this removal would not delete a managed clone's slot. Nothing was removed and Git did not run. {repair}"
    );
}

/// What:
///  The sentence one refusal prints where the clone bound to the slot is
///  unmounted,
///  so nothing reads whether its worktree holds changes this removal would
///  destroy.
/// Why:
///  Git reads a worktree's changes only where its folder exists,
///  and it removes the registration of a worktree whose folder is missing
///  without asking for `--force`
///  (`builtin/worktree.c:1464` at Git `v2.56.1`),
///  because for Git the files went with that folder.
///  Here the files stand on the clone's dataset,
///  which this removal destroys,
///  so no reading at all is what a `git worktree remove` would meet with no force
///  given,
///  and the refusal names that and the one force that passes it
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "An unforced removal of an unmounted clone refuses,
/// where no run of the removal read it while it was mounted").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = anUnmountedClonesSentence('one');
/// ```
pub(super) fn an_unmounted_clones_sentence(slot: &str) -> String {
    return format!(
        "`git worktree remove` is refused: the clone bound to the slot `{slot}` is unmounted from its slot, so nothing reads whether its worktree holds modified or untracked files, and this removal destroys the clone and every file in it. Nothing was removed and Git did not run. Ways forward: mount the clone at its slot and run the removal again, which then reads the worktree Git's own removal reads, or run `git worktree remove --force {slot}`, which destroys the clone with whatever its dataset holds: one force passes this refusal."
    );
}

/// What:
///  The sentence one refusal prints where the worktree at the slot holds
///  changes Git would not delete without a force.
/// Why:
///  Git's own removal runs its cleanliness proof only while the count is zero
///  (`builtin/worktree.c:1464` at Git `v2.56.1`),
///  and this route reaches the whole clone before Git does,
///  so without this reading a `git worktree remove` would destroy a clone with
///  files a person never committed.
///  The coordinator's pick of 2026-11-28,
///  with the owner's veto open,
///  is Git's own gradation:
///  no force refuses and names `--force`,
///  and one force passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = aDirtySlotsSentence('one', 'a.txt: modified');
/// ```
pub(super) fn a_dirty_slots_sentence(
    slot: &str,
    reason: &str,
) -> String {
    return format!(
        "`git worktree remove` is refused: the worktree at the slot `{slot}` holds modified or untracked files ({reason}), and this removal destroys the clone and every file in it. Nothing was removed and Git did not run. Ways forward: commit or discard the changes and run the removal again, or run `git worktree remove --force {slot}`, which is Git's own spelling for deleting a worktree holding changes: one force passes this refusal."
    );
}
