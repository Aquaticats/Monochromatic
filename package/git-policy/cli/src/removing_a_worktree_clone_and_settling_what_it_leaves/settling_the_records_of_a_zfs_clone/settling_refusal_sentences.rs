//! What:
//!  The sentence a person reads for each way the settling command stops,
//!  naming what it read,
//!  what it kept,
//!  and the one command that goes on.
//! Why:
//!  The command removes evidence,
//!  so each stop's sentence says what stopped the run and the way forward
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The settling command" and "What it refuses,
//! changing nothing").
//!  The command is non-interactive:
//!  a stop is a sentence and an exit status,
//!  never a question.
//!  The stops themselves are one type in the file beside this one,
//!  and their words are here,
//!  so a reader meets every sentence a person can be shown in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! throw new Error(stop.sentence());
//! ```

use super::{
    SettlingStop,
    TheAbsenceBesideThePlan,
    ThePlanNobodyCouldRead,
};

// `shell_quote` writes bytes as one word a shell reads back unchanged, so a printed command can be pasted.
//
// In TS you'd write (pseudocode):
// ```ts
// import { shellQuote } from 'fix-packages/quoting';
// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_words::{
    CONFIRM_GUID_FLAG,
    CONFIRM_REMOVAL_FLAG,
    the_usage_line,
};

/// What:
///  The words a stop prints about a destruction plan that names this clone and cannot be read.
/// Why:
///  A refusal about such a plan sends a person to this command,
///  so this command's own stop names the plan's file and what the plan's reader
///  said rather than only what the pool answered
///  (issue 6675).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clause = thePlanNobodyCouldRead(plan); // 'the destruction plan at … cannot be read (…)'
/// ```
fn the_plan_nobody_could_read(plan: &ThePlanNobodyCouldRead) -> String {
    return format!(
        "the destruction plan at {} names this clone and cannot be read ({})",
        plan.path.display(),
        plan.said
    );
}

/// What:
///  The sentence for the stop a plan nobody can read is,
///  which says which file,
///  why it cannot be read,
///  that nothing was settled,
///  and what a person does in each of the two absences the pool can answer.
/// Why:
///  One force and two forces refuse this plan when the pool answers for no clone of the record,
///  so the release has no route and the sentence must say so and say what a person does then;
///  a listing the pool refused proves nothing of the sort
///  (issue 6675).
fn the_plan_nobody_could_read_stop_sentence(
    path: &std::path::Path,
    said: &str,
    absence: TheAbsenceBesideThePlan,
) -> String {
    return match absence {
        TheAbsenceBesideThePlan::Gone => format!(
            "the destruction plan {} names this clone and cannot be read ({said}), so nothing was settled. Nothing was changed. That file may hold the only record of what an earlier run destroyed, and no command of this wrapper settles from a plan it cannot read. A forced removal deletes such a plan unread, but it proves the clone by the record's GUID against the pool first, and the pool answers neither the recorded name nor its GUID here, so one force and two forces refuse this same plan and this command is that refusal: this release has no route through this state. What a person does then: keep the plan's file and read it, because it may be the only record of what the destruction took; nothing of this wrapper removes it while no clone answers for the record, and whether it may go is a person's decision rather than a command's, and the slot keeps refusing the next add while it stands.",
            path.display()
        ),
        TheAbsenceBesideThePlan::Unprovable => format!(
            "the destruction plan {} names this clone and cannot be read ({said}), so nothing was settled. Nothing was changed. That file may hold the only record of what an earlier run destroyed, and no command of this wrapper settles from a plan it cannot read. The pool could not prove the recorded clone's absence either, so this run cannot say whether a forced removal would find a clone to prove beside this plan. Ways forward: read the pool's own answer for the clone's name and the plan's file, which are the two reads that failed; keep the plan's file, which may be the only record of what the destruction took.",
            path.display()
        ),
    };
}

/// What:
///     The sentence for a clone that still stands where Git no longer lists its worktree.
///     `Option<&Path>` is "a borrowed path,
///     or nothing" (TS:
///     `string | undefined`).
/// Why:
///     `git worktree remove` answers "is not a working tree" here,
///     so the sentence names the steps
///     that do work and puts looking at the clone first,
///     because what is in it may exist nowhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStandingCloneOfAGoneWorktree(clone, guid, origin, folder, plan): string
/// ```
fn the_standing_clone_of_a_gone_worktree(
    clone: &str,
    guid: &str,
    origin: &str,
    folder: Option<&std::path::Path>,
    plan: Option<&ThePlanNobodyCouldRead>,
) -> String {
    // The folder at the slot, where one stands, has to go before the snapshot may.
    let folder_first: String = match folder {
        Some(path) => format!(
            " The folder {} still stands: the origin snapshot goes only once no folder is at the slot, so remove it too before that run (`rmdir -- {}` while it is empty).",
            path.display(),
            shell_quote(path.as_os_str().as_encoded_bytes())
        ),
        None => String::new(),
    };
    // A plan nobody can read stops this command even after the clone is gone.
    let the_plan_first: String = match plan {
        Some(nobody) => format!(
            " Before that, {}, and this command stops at it even once the clone is gone: read it, keep a copy, and move it out of that folder.",
            the_plan_nobody_could_read(nobody)
        ),
        None => String::new(),
    };
    return format!(
        "the clone `{clone}` answers the pool with GUID `{guid}` and Git no longer lists the worktree it was made for, so nothing was settled. Nothing was changed. What stands: the clone, its origin snapshot `{origin}`, which holds room, and the slot's records. This command destroys no clone, because what is in it may exist nowhere else, and `git worktree remove` cannot take a worktree Git does not list. First: look at what the clone holds.{the_plan_first} After confirming the clone and everything in it may be lost, run `zfs destroy -r -- {}`, then run this command again, which removes the records and ends the origin snapshot.{folder_first}",
        shell_quote(clone.as_bytes())
    );
}

impl SettlingStop {
    /// The sentence a person reads,
    /// naming what stopped the run and the way forward.
    pub fn sentence(&self) -> String {
        return match self {
            SettlingStop::Usage {
                said,
            } => format!(
                "the settling command reads `{}`, and {said}. Nothing was changed.",
                the_usage_line()
            ),
            SettlingStop::PlaceholderLeft {
                flag,
                value,
            } => format!(
                "the value `{value}` given to `{flag}` is the placeholder a printed line carries, not a value read from this slot's record, so nothing was settled. Nothing was changed. Ways forward: read the record's `slot=` and `cloneGuid=` lines and type the two values, or run the add again at the slot and read what it prints."
            ),
            SettlingStop::TheSlotIsNamedTwice {
                asked,
                confirmed,
            } => format!(
                "the argument names the slot `{asked}` and `{CONFIRM_REMOVAL_FLAG}` names `{confirmed}`, and the two must be the same slot, so nothing was settled. Nothing was changed. Ways forward: run the command again with one slot in both places."
            ),
            SettlingStop::TheSlotIsNotThisRecord {
                asked,
                recorded,
            } => format!(
                "the record filed under `{asked}` derives the slot name `{recorded}` from its own `slot=` line, so this is not `{asked}`'s record and nothing was settled. Nothing was changed. Ways forward: run the command with the slot the record names, or inspect the file if the two disagree."
            ),
            SettlingStop::TheCloneGuidDiffers {
                typed,
                wanted,
            } => format!(
                "`{CONFIRM_GUID_FLAG} {typed}` is not the last four decimal digits of this record's own `cloneGuid=`, which are `{wanted}`, so the confirmation names another clone and nothing was settled. Nothing was changed. Ways forward: read the record's `cloneGuid=` line, and type its last four digits if this is the slot you mean."
            ),
            SettlingStop::NoRecord {
                path,
            } => format!(
                "{} does not exist, so no record stands at this slot and nothing was settled. Nothing was changed. Ways forward: run the add again at the slot when this worktree should be made, or run `git worktree remove` of the slot when it is an ordinary worktree.",
                path.display()
            ),
            SettlingStop::RecordUnreadable {
                path,
                said,
            } => format!(
                "{} cannot be read as this wrapper's binding record, so nothing was settled. Nothing was changed. Ways forward: {said}",
                path.display()
            ),
            SettlingStop::NoCloneRecorded {
                slot,
                phase,
            } => format!(
                "the record at `{slot}` is at `phase={phase}` and holds no `cloneGuid=`, so it names no clone whose absence could be unproved, and nothing was settled. Nothing was changed. Ways forward: run the add again at `{slot}`, which continues from this phase and needs no clone's identity."
            ),
            SettlingStop::TheRecordIsIncomplete {
                said,
            } => format!(
                "the binding record stands and lacks a field this command compares: {said} Nothing was settled and nothing was changed. Ways forward: run the add again at the slot, or inspect the record when the add is not the command that should finish this state."
            ),
            SettlingStop::TheSlotCouldNotBeRead {
                path,
                said,
            } => format!(
                "{} could not be read ({said}), so nothing proves what the slot holds and nothing was settled. Nothing was changed. Ways forward: inspect the slot and the record folder, then run the command again.",
                path.display()
            ),
            SettlingStop::TheClaimIsHeld {
                slot,
                pid,
            } => format!(
                "another command holds the claim on `{slot}` (process {pid}), so nothing was settled and nothing was changed. Ways forward: wait for that command to end, or stop it if it is not running, and run this command again."
            ),
            SettlingStop::TheClaimCannotBeTaken {
                slot,
                said,
            } => format!(
                "the claim on `{slot}` cannot be taken ({said}), so nothing was settled and nothing was changed. Ways forward: inspect the record folder and the process table, then run the command again."
            ),
            SettlingStop::TheCloneStillStands {
                clone,
                guid,
                plan: None,
            } => format!(
                "the clone `{clone}` answers the pool with GUID `{guid}`, so its absence is not proved and nothing was settled. Nothing was changed. Ways forward: remove the clone with `git worktree remove`, or run the add again at the slot, which continues at the step its record names."
            ),
            SettlingStop::TheCloneStillStands {
                clone,
                guid,
                plan: Some(plan),
            } => format!(
                "the clone `{clone}` answers the pool with GUID `{guid}`, so its absence is not proved and nothing was settled; {}, which is the plan a refusal sent you here about, and this run stopped at the clone before its sixth read, the one that decides whether the records may be settled, reached that plan. Nothing was changed. Ways forward: `git worktree remove --force {}` goes past the plan: it proves the clone by the record's GUID against the pool, destroys the clone and its snapshots from the pool's own list, and deletes the plan's file with the slot's records; the same command without force meets the plan's own refusal, and this command settles nothing while the clone stands.",
                the_plan_nobody_could_read(plan),
                plan.slot
            ),
            SettlingStop::TheCloneStandsAndTheWorktreeIsGone {
                clone,
                guid,
                origin,
                folder,
                plan,
            } => the_standing_clone_of_a_gone_worktree(
                clone,
                guid,
                origin,
                folder.as_deref(),
                plan.as_deref(),
            ),
            SettlingStop::TheOriginSnapshotStays {
                snapshot,
                said,
            } => format!(
                "the origin snapshot `{snapshot}` was not destroyed ({said}), so every record stays and nothing else was changed. Ways forward: `zfs holds -- {quoted}` and `zfs get -H -o value clones -- {quoted}` show what keeps it; release that, then run this command again, which finishes from here.",
                quoted = shell_quote(snapshot.as_bytes())
            ),
            SettlingStop::TheNameHoldsAnother {
                name,
                guid,
                plan,
            } => {
                // The clause a plan nobody can read adds, which names the file a refusal sent the person about.
                let beside: String = match plan {
                    Some(nobody) => format!(
                        "; {}, which is the plan a refusal sent you here about",
                        the_plan_nobody_could_read(nobody)
                    ),
                    None => String::from("."),
                };
                format!(
                    "the recorded name `{name}` answers the pool with GUID `{guid}`, which is not the clone this record names, so the name was reused and the recorded clone's absence is unproved{beside}. Nothing was settled and nothing was changed. Ways forward: inspect `{name}`; a reused name is a refusal by design, because a live dataset holds the name the recorded clone had, and no command of this wrapper settles from a plan it cannot read."
                )
            }
            SettlingStop::TheCloneAnswersElsewhere {
                found,
                plan,
            } => {
                // The same clause, for the clone that answers the pool under another name.
                let beside: String = match plan {
                    Some(nobody) => format!(
                        "; {}, which is the plan a refusal sent you here about",
                        the_plan_nobody_could_read(nobody)
                    ),
                    None => String::from("."),
                };
                format!(
                    "the clone's recorded GUID answers the pool at `{found}` rather than at its recorded name, so the clone stands under another name and nothing proves it gone{beside}. Nothing was settled and nothing was changed. Ways forward: inspect `{found}`; a clone renamed under the pinned parent is the same clone, no command of this wrapper settles a slot whose clone still stands, and none settles from a plan it cannot read."
                )
            }
            SettlingStop::AMountAtTheSlot {
                described,
            } => format!(
                "a mount stands at the slot: {described}. Nothing was settled and nothing was changed. Ways forward: take the mount down through the wrapper's own unmount route, then run this command again."
            ),
            SettlingStop::TheMountTableCouldNotBeRead {
                said,
            } => format!(
                "this process's mount table could not be read ({said}), so nothing proves the slot is unmounted and nothing was settled. Nothing was changed. Ways forward: inspect the mount table, then run the command again."
            ),
            SettlingStop::ThePointerNamesAnother {
                found,
            } => format!(
                "the slot's `.git` holds `{found}`, which names another registration, so this is not this add's abandoned slot and nothing was settled. Nothing was changed. Ways forward: inspect the registration it names, and remove the entry by hand if it is not a worktree."
            ),
            SettlingStop::TheRegistrationIsAnother {
                recorded,
                live,
            } => format!(
                "the registration the record names answers the identity `{live}` where the record holds `{recorded}`, so it is another folder's and nothing was settled. Nothing was changed. Ways forward: inspect the registration and the record; a registration removed and made again is another identity and no command of this wrapper settles across that."
            ),
            SettlingStop::TheRegistrationDoesNotAnswer {
                path,
                said,
            } => format!(
                "the registration {} the record names cannot be read ({said}), so nothing was settled. Nothing was changed. Ways forward: inspect the folder, then run the command again.",
                path.display()
            ),
            SettlingStop::TheLockIsNotThisAdds {
                path,
            } => format!(
                "{} holds words that are not this add's lock sentence, so it is a person's lock and nothing was settled. Nothing was changed. Ways forward: run `git worktree unlock` of the slot, which removes a lock a person set, then run this command again.",
                path.display()
            ),
            SettlingStop::TheOriginCleanupDisagrees {
                field,
                recorded,
                standing,
            } => format!(
                "a standing origin cleanup record holds `{field}={standing}` where the binding holds `{recorded}`, so the two records name different objects and nothing was settled. Nothing was changed. Ways forward: inspect both records; the origin's cleanup stays the origin look's business, and no command of this wrapper removes a record another one disagrees with."
            ),
            SettlingStop::TheOriginCleanupCouldNotBeRead {
                path,
                said,
            } => format!(
                "the origin cleanup record {} cannot be read ({said}), so nothing was settled. Nothing was changed. Ways forward: inspect the file, then run the command again.",
                path.display()
            ),
            SettlingStop::ThePlanCouldNotBeRead {
                path,
                said,
                absence,
            } => the_plan_nobody_could_read_stop_sentence(path.as_path(), said.as_str(), *absence),
            SettlingStop::ThePlanIsTheFinishPasss {
                path,
            } => format!(
                "the destruction plan {} records its head as `gone`, which is the finish pass's case, so the settling command refuses it and nothing was changed. Ways forward: the finish pass removes that plan once the pool answers; nothing at this slot is the settling command's to do.",
                path.display()
            ),
            SettlingStop::ThePlanDisagrees {
                field,
                binding,
                plan,
            } => format!(
                "the destruction plan holds `{field}={plan}` where the binding holds `{binding}`, so the two records name different objects and nothing was settled. Nothing was changed. Ways forward: inspect both records and the clone's own identities in the pool."
            ),
            SettlingStop::TheRecordCouldNotGo {
                path,
                said,
            } => format!(
                "{} could not be removed ({said}), so the run stopped there. Ways forward: inspect the file and its folder's permissions, then run the command again; every removal this command makes is one a rerun repeats.",
                path.display()
            ),
            SettlingStop::TheRecipeStopped {
                said,
            } => format!(
                "the recipe that clears the registration stopped: {said} Nothing else was changed, and a rerun repeats the recipe."
            ),
            SettlingStop::TheClaimCannotBeReleased {
                slot,
                said,
            } => format!(
                "the records went and the claim on `{slot}` could not be released ({said}). The claim's own liveness rule lets the next command take the next generation, so nothing is blocked. Ways forward: inspect the record folder when the next command reports it."
            ),
        };
    }
}
