//! What:
//!  Every sentence one `git worktree remove` of a slot a whole managed clone is bound to prints when it refuses:
//!  the record no reader may act on,
//!  the repair one unproved state names,
//!  the slot nothing proves,
//!  and the clone unmounted from its slot.
//!  The sentence for a worktree that is not proven clean lives beside this file,
//!  in `a_worktrees_cleanliness_sentence.rs`.
//! Why:
//!  Each sentence is read by the same command path,
//!  and they were written beside the decision that chooses them until that file crossed the linter's line bound,
//!  which is 300 lines here,
//!  so the words live in their own file and the decision names them.
//!  `SPEC.md`'s "Removal of a ZFS worktree clone" and the owner's answers of
//!  2026-11-26 and 2026-11-28 give each one its content.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sentence = unprovedSlotSentence('one', 'no record is filed ...', 'a-mount-no-record-names');
//! ```

use crate::making_and_mounting_a_worktree_clone::the_state_of_one_zfs_clone_slot::slot_state_classification::ProofStoppedBy;

/// What:
///  The way forward the unreadable record's sentence names,
///  as one sentence of its own.
/// Why:
///  The refusal names no command of this release that settles such a record,
///  so a copy is the only way past it,
///  and a control reads this text here rather than typing the words a second time,
///  which is how the control and the sentence cannot drift apart
///  (issue 6904).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAY_FORWARD = 'Restore it from a copy if that is not what you mean, then run the removal again.';
/// ```
pub(crate) const THE_WAY_FORWARD_FOR_A_RECORD_THAT_CANNOT_BE_READ: &str =
    "Restore it from a copy if that is not what you mean, then run the removal again.";

/// The sentence for a record no reader may act on.
/// Why:
///  A record that cannot be read may name this very slot,
///  so the refusal says what refused and what to repair before the removal runs again.
///  Its last sentence is the constant above,
///  so the words a control asserts are the words this prints.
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
        "`git worktree remove` is refused: a record is filed under the slot name `{slot}` and cannot be read ({reason}), so nothing proves this removal would not delete a managed clone's slot. Nothing was removed and Git did not run. No command of this release settles such a record. Deleting it makes the removal Git's own for a slot nothing then proves: with no record filed under the slot name and no mount at the slot, Git deletes the registration and the slot folder, and a clone bound to that slot is then reachable by nobody. {THE_WAY_FORWARD_FOR_A_RECORD_THAT_CANNOT_BE_READ}"
    );
}

/// What:
///  The repair one refusal of a slot nothing proves names,
///  in the words of the reading that stopped it.
/// Why:
///  The owner's answers of 2026-11-26 and 2026-11-28 give each of these readings its own way forward,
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
    // What: the slot as a shell reads one word back, spelled by the crate's one quoter.
    // Why:  every command below puts it inside a sentence a person pastes, so a name holding a space or a quote pastes as
    //       the one name it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(slot);
    // ```
    let quoted_slot: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(slot.as_bytes());
    // What: the same slot as the operand part of a `git worktree remove` or a `cancel-worktree-removal`.
    // Why:  Git reads a slot beginning with a dash as an option without the word that ends its options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operandSlot = operandAfterTheEndOfOptions(slot);
    // ```
    let operand_slot: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(slot.as_bytes());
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
            "The plan's file is named above. `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid <the last four decimal digits of the clone GUID the record holds>` settles nothing from a plan it cannot read, so it is no way through this. One force is this route's way through such a plan: `git worktree remove --force {operand_slot}` proves the clone by the record's GUID against the pool, destroys the clone and its snapshots from the pool's own list, and deletes the plan file with the removal's own records."
        ),
        ProofStoppedBy::ACloneAtTheStagingFolder => format!(
            "`git monochromatic-git-policy-cli cancel-worktree-removal {operand_slot}` puts the clone back at its slot from the staging folder, and `git worktree remove --force {operand_slot}` is this route's way through a clone standing there: it unmounts the clone and destroys it once the record's GUID proves it. Issue 6673 records that this release's handler does not finish that unmount."
        ),
        ProofStoppedBy::AnotherReading => {
            String::from("Read what the reason names, then run the removal again.")
        }
    };
}

/// What:
///  The sentence one refusal of a removal prints where nothing proves what the slot holds:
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
///  The sentence one refusal prints where the pool did not answer whether a pending removal's clone is gone.
/// Why:
///  An unreadable pool or a failed read leaves the slot and its records standing,
///  and the refusal names the pool question rather than an unmounted clone,
///  because the clone may already be gone from the pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = anUnprovedClonesAbsenceSentence('one', 'the pool device is absent');
/// ```
pub(super) fn an_unproved_clones_absence_sentence(
    slot: &str,
    reason: &str,
) -> String {
    let operand_slot: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(slot.as_bytes());
    return format!(
        "`git worktree remove` is refused: the storage pool did not answer whether the clone bound to the slot `{slot}` still stands ({reason}), so nothing proves this removal would not lose a managed clone's slot. Nothing was removed and Git did not run. Ways forward: import or repair the pool if it is exported or not answering, then run `git worktree remove {operand_slot}` again."
    );
}

/// What:
///  The sentence one refusal prints where the slot's add set its clone aside and its checkout did not finish.
/// Why:
///  The slot holds a half-filled checkout that Git's own removal without force refuses,
///  and the add's binding still names the set-aside clone,
///  so the sentence names the add again,
///  which finishes the checkout,
///  and the one force that leaves the slot to Git while the set-aside copy stands for the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = aSetAsideClonesUnforcedRemovalSentence('one');
/// ```
pub(super) fn a_set_aside_clones_unforced_removal_sentence(slot: &str) -> String {
    let operand_slot: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(slot.as_bytes());
    return format!(
        "`git worktree remove` is refused: the slot `{slot}` holds the half-filled checkout of an add that set its clone aside, and the add's binding still names that clone. Nothing was removed and Git did not run. Ways forward: from the original checkout, run the same `git worktree add` again, which finishes the whole worktree at `{slot}`; or, if you mean to discard what the half-filled slot holds, run `git worktree remove --force {operand_slot}`, which drops the add's binding and leaves the set-aside clone and its records to the commit service. Here one force passes this refusal."
    );
}

/// What:
///  The sentence one unforced removal of a mounted clone prints when its worktree keeps files a worktree add
///  set aside because somebody wrote them during the fill.
/// Why:
///  The trash is ignored,
///  so real Git would delete the only copy without a word;
///  the refusal names the entries and real Git's own forced command,
///  as the typed removal of an ordinary worktree does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = writtenTrashFilesSentence('one', 'it holds files ...');
/// ```
pub(super) fn written_trash_files_sentence(
    slot: &str,
    reason: &str,
) -> String {
    // What: the slot quoted as a shell reads one word back.
    // Why:  the sentence prints a command a person copies, so a path with a space or a quote stays one operand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(slot);
    // ```
    let quoted_slot: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(slot.as_bytes());
    return format!(
        "monochromatic-git-policy-cli: the worktree at the slot `{slot}` cannot be removed: {reason}. Nothing was removed and Git did not run. If it must go anyway, `git worktree remove --force -- {quoted_slot}` runs as real Git runs it and deletes all of it."
    );
}

/// What:
///  The sentence one refusal prints where the clone bound to the slot is unmounted,
///  so nothing reads whether its worktree holds changes this removal would destroy.
/// Why:
///  Git reads a worktree's changes only where its folder exists,
///  and it removes the registration of a worktree whose folder is missing without asking for `--force`
///  (`builtin/worktree.c:1464` at Git `v2.56.1`),
///  because for Git the files went with that folder.
///  Here the files stand on the clone's dataset,
///  which this removal destroys,
///  so no reading at all is what a `git worktree remove` would meet with no force given,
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
    let operand_slot: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(slot.as_bytes());
    return format!(
        "`git worktree remove` is refused: the clone bound to the slot `{slot}` is unmounted from its slot, so nothing reads whether its worktree holds modified or untracked files. Nothing was removed and Git did not run. If a removal was interrupted, wait for it and its child processes to exit. From the original checkout, run `git monochromatic-git-policy-cli cancel-worktree-removal {operand_slot}` to request the mount back. This cannot restore destroyed snapshots. If the clone remains unmounted, run `git monochromatic-git-policy-cli doctor` to check its mount request. Once mounted, inspect your files before trying removal again. If you mean to discard all its files without checking, run `git worktree remove --force {operand_slot}`, which destroys the clone with whatever its dataset holds. Here one force passes this refusal."
    );
}
