//! What:
//!  The two sentences a slot's report is made of:
//!  what the readings saw,
//!  and the one thing that is safe to do next in each state.
//! Why:
//!  The design asks for the slot,
//!  the dataset and the next safe action instead of treating absent files as
//!  deleted tracked files or offering an ordinary add over them
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Unmounted,
//! pruned or moved worktrees"),
//!  and the add's own list of commands stays the authority for what resumes an unfinished add
//!  (`making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/add_state_commands.rs`).
//!  A person reads these sentences,
//!  so each names the state it found,
//!  what it means for their files,
//!  and every action that is safe from it.
//!  The actions name the commands and the property the design defines,
//!  and none of them guesses a pool answer:
//!  the state that needs the pool says so and sends the reader to the command
//!  that reads it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const action = nextSafeAction(state, record, readings);
//! const seen = evidence(readings);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::{
    SETTLING_COMMAND_WORDS,
    THE_REMOVALS_WORDS,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::SettleReason;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::DESIRED_STATE_PROPERTY;
use crate::making_and_mounting_a_worktree_clone::the_state_of_one_zfs_clone_slot::slot_state_classification::{
    ProofStoppedBy,
    SlotRouteState,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::{
    BindingReading,
    IntentFacts,
    SlotReadings,
};

/// The placeholder a report leaves where a person must copy a value the record holds.
// `shell_quote` writes bytes as one word a shell reads back unchanged.
//
// In TS you'd write (pseudocode):
// ```ts
// import { shellQuote } from 'fix-packages/quoting';
// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;

const GUIDE_DIGITS_PLACEHOLDER: &str = "<the last four decimal digits of cloneGuid=>";

/// The placeholder a mount request's nonce is written as.
const NONCE_PLACEHOLDER: &str = "<32 lowercase hex digits>";

/// The event handler logs its own decisions independently of the boot unit.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::the_words_of_a_receipt_wait::MOUNT_EVENT_JOURNAL;

/// The boot unit reports startup reconciliation.
const SWEEP_UNIT: &str = "reconcile-git-worktree-clone-mounts.service";

/// What:
///  The line that says whether the Git registration the record names stands.
/// Why:
///  A registration is what makes a worktree Git's,
///  and a clone whose registration is gone needs a reader's attention before a reattach,
///  so the report says which of the two it found rather than leaving it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = registration_sentence(readings.registrationStands);
/// ```
pub fn registration_sentence(registration_stands: Option<bool>) -> String {
    return match registration_stands {
        Some(true) => String::from(
            "The Git registration the record names still stands, so `git worktree` lists this worktree.",
        ),
        Some(false) => String::from(
            "The Git registration the record names is gone, so `git worktree` no longer lists this worktree.",
        ),
        None => String::from("The record names no Git registration yet."),
    };
}

/// What:
///  What one clone's intent says about the request standing on it.
/// Why:
///  An unmounted clone is a different situation when a mount is already asked
///  for than when nothing is,
///  and an intent no reader can parse is neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = intent_sentence(dataset, intent);
/// ```
fn intent_sentence(
    clone_dataset: &str,
    intent: &IntentFacts,
) -> String {
    return match intent {
        IntentFacts::Unasked => String::from(
            " No mount request was asked of the clone, because the record names no clone dataset yet.",
        ),
        IntentFacts::Absent => format!(
            " No mount request stands on the clone. To use the worktree again, write one on it (`zfs set {DESIRED_STATE_PROPERTY}=v1:{NONCE_PLACEHOLDER}:mount {clone_dataset}`) and let the handler's next sweep attach it; to be rid of it: {}.",
            THE_REMOVALS_WORDS
        ),
        IntentFacts::Mounting {
            nonce,
        } => format!(
            " A mount request under nonce `{nonce}` stands on the clone, and the clone is still unmounted. {MOUNT_EVENT_JOURNAL} For startup check `journalctl --boot --unit={SWEEP_UNIT}`. Do not add here and do not move the slot while it waits."
        ),
        IntentFacts::Unmounting {
            nonce,
        } => format!(
            " The clone's own intent keeps it unmounted under nonce `{nonce}`, so this is the state a person asked for. To use the worktree again, write a mount request back on the clone (`zfs set {DESIRED_STATE_PROPERTY}=v1:{NONCE_PLACEHOLDER}:mount {clone_dataset}`) and let the handler's next sweep attach it; to be rid of it: {}.",
            THE_REMOVALS_WORDS
        ),
        IntentFacts::Inherited {
            from,
        } => format!(
            " The clone's property is inherited from `{from}` and authorizes nothing, so no mount request stands. To use the worktree again, write a request on the clone itself (`zfs set {DESIRED_STATE_PROPERTY}=v1:{NONCE_PLACEHOLDER}:mount {clone_dataset}`) and let the handler's next sweep attach it; to be rid of it: {}.",
            THE_REMOVALS_WORDS
        ),
        IntentFacts::Unreadable {
            reason,
        } => format!(
            " The clone's mount intent cannot be read, so no request stands that a person can rely on: {reason} Write the intent again in the designed form on `{clone_dataset}`; to be rid of it: {}.",
            THE_REMOVALS_WORDS
        ),
    };
}

/// What:
///  The clause for an add the sending phase left unfinished.
/// Why:
///  The add's own list of commands is what resumes it,
///  and the record's `settleReason=` says which step of the fallback stopped,
///  so the report names the one command for the shape rather than its own invention.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resume = unfinished_add(dataset, slot, phase, settleReason);
/// ```
fn unfinished_add(
    clone_dataset: &str,
    slot: &str,
    settle_reason: Option<SettleReason>,
) -> String {
    let stopping: String = match settle_reason {
        Some(reason) => format!(" (settle reason `{}`)", reason.word()),
        None => String::new(),
    };
    // The dataset as one shell word, for the command a person may paste.
    let quoted_clone: String = shell_quote(clone_dataset.as_bytes());
    return format!(
        "do not run Git in this folder and do not add here: the add that made this slot did not finish at `phase=settling`{stopping}. Read the record and take the command its state names: run the add again at `{slot}` while its clone is proved gone and the registration stands, run `git worktree remove {slot}` while the clone still stands and the registration does; while the clone stands and the registration is gone, look at what the clone holds and, after confirming it may be lost, run `zfs destroy -r -- {quoted_clone}`; when the clone is proved gone and the registration is gone, or when the clone's absence cannot be proved, the settling command (`{SETTLING_COMMAND_WORDS} {slot} --confirm-removal-of {slot} --confirm-clone-guid {GUIDE_DIGITS_PLACEHOLDER}`) removes the records once you have confirmed the slot and the record's own clone GUID. The clone dataset is `{clone_dataset}`."
    );
}

/// What:
///  The one next safe action for one state,
///  said in terms of what a person may do to their files.
/// Why:
///  Each arm is the design's own answer for that state,
///  and an action that needs the pool says so rather than presenting a pool answer the reader does not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const action = next_safe_action(state, record, readings);
/// ```
pub fn next_safe_action(
    state: &SlotRouteState,
    readings: &SlotReadings,
) -> String {
    let record: Option<&BindingRecord> = match &readings.binding {
        BindingReading::Record(record) => Some(record),
        BindingReading::Absent
        | BindingReading::Unreadable {
            ..
        } => None,
    };
    return match state {
        SlotRouteState::NotAManagedClone => String::from(
            "nothing: no binding record is filed under this slot and nothing is mounted at it, so the wrapper's clone route holds nothing here; add, move or remove it as an ordinary worktree.",
        ),
        SlotRouteState::PendingAdd {
            phase,
            clone_dataset,
        } => {
            let settling: bool =
                phase == &crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase::Settling;
            let reason: Option<SettleReason> = match record {
                Some(found) => found.settle_reason,
                None => None,
            };
            if settling {
                let sentence: String =
                    unfinished_add(clone_dataset, readings.slot.as_str(), reason);
                return format!(
                    "{sentence} {}",
                    registration_sentence(readings.registration_stands)
                );
            }
            return format!(
                "do not run Git in this folder and do not add here: the add that made this slot is unfinished at `phase={}`. Run the add again at `{}`; it reads the record and carries on from the step the phase names, and the clone dataset is `{clone_dataset}`. {}",
                phase.word(),
                readings.slot,
                registration_sentence(readings.registration_stands)
            );
        }
        SlotRouteState::PendingRemoval {
            plan,
            ..
        } => format!(
            "do not run Git in this folder and do not add here: a removal's destruction plan at {} names this clone, so a removal is in flight or was killed. A `git worktree remove` of this slot runs the wrapper's own removal, which reads the plan, proves every name the plan records again, sends no request for a name the plan records as destroyed, carries the loss forward and ends the plan with the removal's own records; every spelling takes that path, `-f -f` among them, and an add here is refused while the plan stands. Read the plan's own file for the names it records as destroyed. {}",
            plan.display(),
            registration_sentence(readings.registration_stands)
        ),
        SlotRouteState::KnownUnmountedClone {
            clone_dataset,
        } => {
            let asked: String = intent_sentence(clone_dataset, &readings.intent);
            return format!(
                "the clone is unmounted, and nothing under the slot is a person's file: the checkout lives on `{clone_dataset}`, and no tracked file is deleted. Do not run Git in this folder until the clone is mounted again. {asked} {}",
                registration_sentence(readings.registration_stands)
            );
        }
        SlotRouteState::MountedManagedClone {
            clone_dataset,
        } => format!(
            "nothing: `{clone_dataset}` is mounted at its slot, so run Git in the worktree as usual. The slot is fixed and `git worktree move` is refused for it; to be rid of it: {}.",
            THE_REMOVALS_WORDS
        ),
        SlotRouteState::CannotProve {
            reason,
            stopped_by,
        } => match stopped_by {
            // The owner answered on 2026-11-28 that these two states refuse a removal without force, and each has its own
            //  way on (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
            ProofStoppedBy::ADestructionPlanThatCannotBeRead => format!(
                "nothing until the plan is read or gone past: {reason} Do not add here and do not run Git here. `git worktree remove --force {}` goes past it: it proves the clone by the record's GUID against the pool, destroys the clone and its snapshots from the pool's own list, and removes the plan file with its own records.",
                readings.slot
            ),
            ProofStoppedBy::ACloneAtTheStagingFolder => format!(
                "nothing until the clone is back at its slot or gone: {reason} Do not add here and do not run Git here. `git monochromatic-git-policy-cli cancel-worktree-removal {}` puts the clone back at its slot, and `git worktree remove --force {}` unmounts it where it stands and destroys it once the record's GUID proves the clone.",
                readings.slot, readings.slot
            ),
            _ => format!(
                "nothing until the reason is resolved: {reason} Do not add here, do not move or remove the slot, and do not write a mount request; read the record, the mount table or the folder the reason names, then run the command again."
            ),
        },
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "slot_state_next_actions_tests.rs"]
mod tests;
