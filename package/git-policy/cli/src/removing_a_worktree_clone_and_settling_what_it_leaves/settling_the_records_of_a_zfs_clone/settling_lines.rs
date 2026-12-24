//! What:
//!  The lines the settling command prints:
//!  the slot and the record it confirmed,
//!  what each read answered,
//!  which read could not prove the clone's absence and why,
//!  the exact removals in order,
//!  the one sentence about what the wrapper can no longer prove,
//!  the report after a run of what went,
//!  what was left,
//!  and the origin snapshot no record names any more.
//! Why:
//!  A command that removes evidence owes the person everything it read before the removals are made
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The settling command",
//!  "What it asks the person to confirm").
//!  The confirmation is the two flags' values and never a prompt,
//!  so these lines are the report of what those values were checked against.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = evidenceLines(evidence).concat(removalLines(steps), [lastLine(slot)]);
//! ```

// What the removals did, and the two answers the order was chosen by.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RemovalsGone } from './settling-removals';
// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_removals::RemovalsGone;
// The order facts, which say why a snapshot was left.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TheOrderFacts } from './settling-steps';
// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_steps::TheOrderFacts;
// `shell_quote` writes bytes as one word a shell reads back unchanged.
//
// In TS you'd write (pseudocode):
// ```ts
// import { shellQuote } from 'fix-packages/quoting';
// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
// A borrowed file path.
//
// In TS you'd write (pseudocode):
// ```ts
// type Path = string;
// ```
use std::path::Path;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_absence::TheClonesPresence;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_record::TheRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_slot::{
    ThePointer,
    TheRegistration,
    TheSlot,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_steps::SettlingStep;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;

/// What:
///  Everything one run read,
///  which the lines print.
/// Why:
///  The lines are one list so a refusal and a completed run print the same evidence,
///  and a control asserts a sentence rather than three folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Evidence = { record; presence; slot; cleanup; plan };
/// ```
pub struct TheEvidence<'a> {
    /// The record the two flags confirmed.
    pub record: &'a TheRecord,
    /// The pool's answer about the recorded clone.
    pub presence: &'a TheClonesPresence,
    /// What stands at the slot.
    pub slot: &'a TheSlot,
    /// The origin cleanup record that stands,
    /// when one does.
    pub cleanup: Option<&'a OriginCleanupRecord>,
    /// The destruction plan that stands,
    /// when one does.
    pub plan: Option<&'a DestructionPlan>,
}

/// The line naming the slot and the record the two flags confirmed.
fn the_record_line(
    record: &TheRecord,
    slot: &TheSlot,
) -> String {
    let identity: String = match record.slot_identity {
        Some(identity) => identity.encode(),
        None => String::from("none recorded"),
    };
    return format!(
        "the binding record at `phase={}` names the slot `{}` (underlay identity `{identity}`), the clone `{}` (GUID `{}`, creation transaction group {}) and the origin snapshot `{}` (GUID `{}`, creation transaction group {}); both flags confirm this record, and no other slot's.",
        record.phase.word(),
        slot.path.display(),
        record.recorded.clone_dataset,
        record.recorded.clone_guid.file_name(),
        record.recorded.clone_createtxg,
        record.recorded.origin_snapshot,
        record.recorded.origin_snapshot_guid.file_name(),
        record.recorded.origin_snapshot_createtxg
    );
}

/// The line naming what stands at the slot,
/// and whether a checkout has begun.
fn the_slot_line(slot: &TheSlot) -> String {
    let pointer: String = match slot.pointer {
        ThePointer::Absent => String::from("no `.git` stands at the slot"),
        ThePointer::NamesThis => String::from("the slot's `.git` names this add's registration"),
        ThePointer::NamesAnother {
            ..
        } => String::from("the slot's `.git` names another registration"),
    };
    let registration: String = match slot.registration {
        TheRegistration::Gone => String::from(
            "and the registration the record names is gone, as a kill inside this command leaves it",
        ),
        TheRegistration::Stands {
            ..
        } => format!(
            "and the registration the record names stands with the identity the record holds and {} entries of its own",
            slot.registration_entries.len()
        ),
        TheRegistration::Differs {
            ..
        } => String::from("and the registration the record names stands with another identity"),
    };
    let entries: String = match slot.entries_beside_the_pointer.len() {
        0 => String::from(
            "the slot holds nothing beside `.git`, so no checkout has begun and the abandoned registration is this command's to remove",
        ),
        count => format!(
            "the slot holds {count} entr(ies) beside `.git`, so a checkout has begun and this command removes only the records and leaves the worktree"
        ),
    };
    return format!("no mount stands at the slot; {pointer}, {registration}; {entries}.");
}

/// The line naming what the pool answered,
/// and the evidence when it could not prove the absence.
fn the_pool_line(
    record: &TheRecord,
    presence: &TheClonesPresence,
) -> String {
    return match presence {
        TheClonesPresence::ProvedGone => format!(
            "the pool answers neither the recorded name `{}` nor its GUID `{}` under the pinned parent, so the clone's absence is proved.",
            record.recorded.clone_dataset,
            record.recorded.clone_guid.file_name()
        ),
        TheClonesPresence::Unprovable {
            evidence,
        } => format!(
            "the pool could not prove the recorded clone's absence, and that refusal is the reason this command exists: {evidence}"
        ),
        TheClonesPresence::Stands {
            name,
            guid,
        } => format!(
            "the clone `{name}` answers the pool with its recorded GUID `{}`, so it stands and nothing is settled.",
            guid.file_name()
        ),
        TheClonesPresence::TheNameHoldsAnother {
            name,
            guid,
        } => {
            format!(
                "the recorded name `{name}` answers the pool with GUID `{}`, which is not the recorded clone's, so the name was reused.",
                guid.file_name()
            )
        }
        TheClonesPresence::AnswersElsewhere {
            found,
        } => format!(
            "the recorded clone's GUID answers the pool at `{found}`, so the clone stands under another name."
        ),
    };
}

/// The line naming a standing origin cleanup record,
/// which this command compares and leaves.
fn the_cleanup_line(cleanup: Option<&OriginCleanupRecord>) -> String {
    let Some(record) = cleanup else {
        return String::from(
            "no origin cleanup record stands, so no origin snapshot is owed a cleanup this command would print.",
        );
    };
    return format!(
        "an origin cleanup record stands for `{}` (state `{}`, `{}`) and names the same objects as the binding; it is left standing, because the origin's cleanup is the origin look's business and no settling command removes or rewrites it.",
        record.origin_snapshot,
        record.state.word(),
        match record.block {
            Some(block) => block.detail(),
            None => String::from("no block recorded"),
        }
    );
}

/// The line naming a standing plan and the names it recorded as destroyed.
fn the_plan_line(standing: Option<&DestructionPlan>) -> String {
    let Some(plan) = standing else {
        return String::from(
            "no destruction plan stands for this clone, so no cancelled removal left a loss for this command to print.",
        );
    };
    let names: Vec<String> =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_standing_records::the_names_the_plan_lost(
            plan,
        );
    return format!(
        "a destruction plan stands for this clone with its head `{}` and records these names as destroyed, which are printed before the plan goes: {}.",
        plan.head.word(),
        names.join(", ")
    );
}

/// What:
///  The evidence lines,
///  in the order the reads were made.
/// Why:
///  The reads have one order and the lines follow it,
///  so a person reads what the command read before it removed anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = evidenceLines(evidence);
/// ```
pub fn evidence_lines(evidence: &TheEvidence<'_>) -> Vec<String> {
    return vec![
        the_record_line(evidence.record, evidence.slot),
        the_slot_line(evidence.slot),
        the_pool_line(evidence.record, evidence.presence),
        the_cleanup_line(evidence.cleanup),
        the_plan_line(evidence.plan),
    ];
}

/// What:
///  One line for each removal,
///  numbered in the order the run makes them.
/// Why:
///  The exact removals in order are what the person confirms,
///  and a numbered line per step is the order itself rather than a summary of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = removalLines(steps);
/// ```
pub fn removal_lines(steps: &[SettlingStep]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::with_capacity(steps.len() + 1);
    lines.push(String::from("this command removes, in this order:"));
    for (number, step) in steps.iter().enumerate() {
        lines.push(format!("  {}. {}", number + 1, step.words()));
    }
    return lines;
}

/// What:
///  What the slot becomes once the removals are made,
///  said plainly.
/// Why:
///  The project chose this command knowing its cost,
///  and the sentence names that cost to the person who confirms it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = lastLine('topic');
/// ```
pub fn last_line(slot: &str) -> String {
    return format!(
        "after these removals the wrapper can no longer prove which clone the slot `{slot}` held: the records that named it are gone, and only the pool's own history remembers it."
    );
}

/// What:
///  The lines a completed run prints:
///  the evidence,
///  the removals,
///  what went or what was left,
///  and the cost the person confirmed.
/// Why:
///  One list keeps the order the design states,
///  so a person reads what was read before what was removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = doneLines(evidence, gone, steps, checkoutBegun, lockWritten);
/// ```
pub(super) fn done_lines(
    TheDoneFacts {
        evidence,
        gone,
        checkout_begun,
        lock_written,
        registration_gone,
        snapshot_left,
        slot_path,
    }: TheDoneFacts<'_>,
    steps: &[SettlingStep],
    slot: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = evidence_lines(evidence);
    if lock_written {
        lines.push(String::from(
            "the registration's managed lock was gone or cut short, so it was written again with this add's sentence before the recipe removed it.",
        ));
    }
    lines.extend(removal_lines(steps));
    lines.push(what_went(
        gone,
        checkout_begun,
        registration_gone,
        slot_path,
        slot,
    ));
    // `if let Some(x)` runs when there is a value.
    if let Some(line) = snapshot_left {
        lines.push(line);
    }
    lines.push(last_line(slot));
    return lines;
}

/// The line naming what the removals left standing.
fn what_went(
    gone: &RemovalsGone,
    checkout_begun: bool,
    registration_gone: bool,
    slot_path: &Path,
    slot: &str,
) -> String {
    if checkout_begun && registration_gone {
        return format!(
            "the records are gone, and the registration was already gone, so Git lists no worktree there: the folder {} and the files in it stay for a person.",
            slot_path.display()
        );
    }
    if checkout_begun {
        return format!(
            "the records are gone and the registration and the slot stay, because a checkout had begun there: run `git worktree remove {slot}`, and `--force` if Git refuses it because the worktree holds files it did not index."
        );
    }
    let registration: &str = match gone.registration_removed {
        true => "the registration and its lock are gone",
        false => "the registration was already gone",
    };
    if !slot_path.exists() {
        return format!("{registration}, no folder stands at the slot, and the records are gone.");
    }
    return format!(
        "{registration}, the records are gone, and the slot folder stays for a person: it is the underlay the worktree's files were written into, and nothing of it is this command's to remove."
    );
}

/// What:
///  The values the done lines print,
///  together so the line order and the values cannot drift apart.
/// Why:
///  A refusal prints nothing and a completed run prints everything,
///  so the two sets of values travel as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoneFacts = { evidence; gone; checkoutBegun; lockWritten };
/// ```
pub(super) struct TheDoneFacts<'a> {
    /// What the reads answered.
    pub(super) evidence: &'a TheEvidence<'a>,
    /// What the removals did.
    pub(super) gone: &'a RemovalsGone,
    /// Whether a checkout had begun.
    pub(super) checkout_begun: bool,
    /// Whether the lost lock was written again.
    pub(super) lock_written: bool,
    /// Whether the registration was gone when the run read it.
    pub(super) registration_gone: bool,
    /// The line about an origin snapshot this run left,
    /// where it left one.
    pub(super) snapshot_left: Option<String>,
    /// The folder at the slot.
    pub(super) slot_path: &'a Path,
}

/// What:
///     The line about an origin snapshot that outlives the records,
///     or nothing (`None`) where this run ends it or a cleanup record carries it.
/// Why:
///     The records are the only memory of the snapshot,
///     and it is what holds the room,
///     so the run
///     that drops them says its name and the command that frees it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theSnapshotLeftLine(snapshot, presence, facts, cleanupStands);
/// ```
pub(super) fn the_snapshot_left_line(
    snapshot: &str,
    presence: &TheClonesPresence,
    facts: TheOrderFacts,
    cleanup_stands: bool,
) -> Option<String> {
    if facts.origin_snapshot_goes || cleanup_stands {
        return None;
    }
    // Why the run may not end it, in the order the checks are made.
    let why: &str = if *presence != TheClonesPresence::ProvedGone {
        "the pool could not prove the clone gone"
    } else {
        "a folder stands at the slot, so the worktree is not gone by the commit service's check"
    };
    return Some(format!(
        "the origin snapshot `{snapshot}` stays, because {why}. It holds room until it is destroyed, and no record names it after this run: `zfs destroy -- {}`.",
        shell_quote(snapshot.as_bytes())
    ));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_lines_tests.rs"]
mod tests;
