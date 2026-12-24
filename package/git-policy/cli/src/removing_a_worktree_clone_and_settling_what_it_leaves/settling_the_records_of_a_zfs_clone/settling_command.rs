//! What:
//!  The settling command's one entry:
//!  the reads the design orders,
//!  the two modes and the refusal,
//!  and the removals it makes once the person's flags confirm the record.
//! Why:
//!  A binding whose recorded clone is gone and whose absence cannot be proved keeps its slot refusing the next add,
//!  and the project chose a command that removes the record after a person confirms it
//!  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`,
//!  "A slot whose recorded clone is gone and cannot be proved gone";
//!  `doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The settling command",
//!  and its veto entry V23).
//!  The reads are the design's six and they run in its order:
//!  the claim,
//!  the binding,
//!  the pinned parent,
//!  the slot,
//!  the origin cleanup record,
//!  and the plan folder.
//!  A pool's answer about the clone stops the run before the sixth,
//!  and a refusal about a destruction plan is what sends a person to this command,
//!  so that stop reads the plan folder for its words and names the plan's file,
//!  its reader's reason and the slot the forced removal takes
//!  (issue 6675).
//!  This release's management grammar admits the command.
//!  Where the clone is proved gone and the slot folder and registration are both absent,
//!  the run also ends the add's origin snapshot;
//!  a clone that stands where the registration is gone is refused with the first step,
//!  and no run destroys a clone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const done = settleTheRecordsOfASlot(commonDir, request, reads);
//! console.log(done.lines.join('\n'));
//! ```

use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    take_claim,
};
// The commit service's own answer to "is this worktree gone": slot folder and registration absent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { theWorktreeIsGone } from './whether-the-recorded-worktree-is-gone';
// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::the_worktree_is_gone;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_absence::{
    TheClonesPresence,
    the_clones_presence,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_lines::{
    TheEvidence,
    done_lines,
    the_snapshot_left_line,
    TheDoneFacts,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_record::{
    TheRecord,
    confirm_the_record,
    read_the_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_refusal::{
    SettlingStop,
    TheAbsenceBesideThePlan,
    ThePlanNobodyCouldRead,
};
// The trait is defined where the step that uses it runs; this path is the one callers name.
//
// In TS you'd write (pseudocode):
// ```ts
// export type { TheAddsOriginSnapshot } from './settling-removals';
// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_removals::{
    TheAddsOriginSnapshot,
    RemovalsGone,
    RemovalsToMake,
    make_the_removals,
    the_claim_prefix,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_request::SettlingRequest;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_slot::{
    ThePointer,
    TheRegistration,
    TheSlot,
    read_the_slot,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_standing_records::{
    a_standing_origin_cleanup,
    a_standing_plan,
    an_unreadable_plan_beside_the_clone,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_steps::{
    SettlingStep,
    TheOrderFacts,
    the_steps,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The two live sources one run reads besides the files:
///  the pool and this process's mount table.
/// Why:
///  A control answers both without a pool and without the host's mount table,
///  and the release path supplies the binding's own device and this process's table,
///  so no control on a person's machine opens `/dev/zfs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reads = { probe: DatasetReader; mounts: MountedDatasets };
/// ```
pub struct SettlingReads<'a> {
    /// The pool's children and identities.
    pub probe: &'a dyn DatasetReader,
    /// This process's mount table.
    pub mounts: &'a dyn MountedDatasets,
    /// The one act this command makes on the pool:
    /// ending the add's origin snapshot.
    /// `pub(crate)` (not `pub`) because the trait it names is the crate's own.
    pub(crate) origin: &'a dyn TheAddsOriginSnapshot,
}

/// What:
///  What a completed settling run did,
///  and the lines it prints.
/// Why:
///  The wiring round prints these lines and exits zero,
///  and a test asserts the steps and the names that went rather than reading three folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Done = { lines: string[]; steps: SettlingStep[]; files: string[]; checkoutBegun: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SettlingDone {
    /// The report,
    /// in the order it prints.
    pub lines: Vec<String>,
    /// The steps the run made,
    /// in order.
    pub steps: Vec<SettlingStep>,
    /// The files that went,
    /// in order.
    pub files: Vec<String>,
    /// Whether a checkout had begun,
    /// which is what left the registration and the slot standing.
    pub checkout_begun: bool,
    /// Whether the lost lock was written again.
    pub lock_written: bool,
}

/// What:
///  The slot's claim,
///  or the stop a slot another command holds reads.
/// Why:
///  Two settling commands on one slot would remove each other's evidence,
///  so the claim is the design's first read and comes before the record.
///
/// # Throws
/// A live owner,
/// a claim that cannot be taken,
/// or a record home that is not there,
/// which is no record rather than a busy slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = takeTheSlotsClaim(commonDir, 'topic');
/// ```
fn take_the_slots_claim(
    common_dir: &Path,
    slot: &str,
) -> Result<OwnerClaim, SettlingStop> {
    let home: PathBuf = home_folder(common_dir);
    if !home.is_dir() {
        return Err(SettlingStop::NoRecord {
            path: home.join(binding_name(slot)),
        });
    }
    return match take_claim(home.as_path(), the_claim_prefix(slot).as_os_str()) {
        Ok(ClaimOutcome::Held(claim)) => Ok(claim),
        Ok(ClaimOutcome::Busy(owner)) => Err(SettlingStop::TheClaimIsHeld {
            slot: String::from(slot),
            pid: owner.pid,
        }),
        Err(error) => Err(SettlingStop::TheClaimCannotBeTaken {
            slot: String::from(slot),
            said: format!("{error:?}"),
        }),
    };
}

/// What:
///  The slot's own pointer and registration,
///  refused when either names a folder this record did not make.
/// Why:
///  The recipe removes only a pointer whose bytes name this registration,
///  and a registration of another identity is another folder's,
///  so both stop the run before the plan,
///  the inventories,
///  or the binding are touched
///  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
///  "The settling command",
///  "What it refuses,
/// changing nothing").
///
/// # Throws
/// A pointer naming another registration,
/// or a registration of another identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseASlotOfAnotherRegistration(slot, record);
/// ```
fn refuse_a_slot_of_another_registration(
    slot: &TheSlot,
    record: &TheRecord,
) -> Result<(), SettlingStop> {
    if let ThePointer::NamesAnother {
        found,
    } = &slot.pointer
    {
        return Err(SettlingStop::ThePointerNamesAnother {
            found: found.clone(),
        });
    }
    return match &slot.registration {
        TheRegistration::Differs {
            live,
        } => Err(SettlingStop::TheRegistrationIsAnother {
            recorded: record.recorded.registration_identity.encode(),
            live: live.encode(),
        }),
        TheRegistration::Gone
        | TheRegistration::Stands {
            ..
        } => Ok(()),
    };
}

/// What:
///  Settle one slot's records,
///  after the two flags confirm the record this slot holds.
/// Why:
///  This is the whole command,
///  and its six reads run in the design's order so a refusal always names the first thing it could not prove.
///
/// # Throws
/// The first read that refused,
/// with the sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = settleTheRecordsOfASlot(commonDir, request, reads);
/// ```
pub fn settle_the_records_of_a_slot(
    common_dir: &Path,
    request: &SettlingRequest,
    reads: &SettlingReads<'_>,
) -> Result<SettlingDone, SettlingStop> {
    let mut claim: OwnerClaim = take_the_slots_claim(common_dir, request.slot.as_str())?;
    let record: TheRecord = read_the_record(common_dir, request.slot.as_str())?;
    confirm_the_record(&record.recorded, request)?;
    let presence: TheClonesPresence = the_clones_presence(
        reads.probe,
        record.recorded.clone_dataset.as_str(),
        record.recorded.clone_guid,
    );
    let registration: PathBuf = registration_path(common_dir, &record);
    if presence.stops() {
        // What the plan folder holds for this clone, which a stop at the pool's answer must name, because a refusal
        // about that plan is what sends a person to this command.
        let beside: Option<ThePlanNobodyCouldRead> = an_unreadable_plan_beside_the_clone(
            common_dir,
            &record.recorded,
            request.slot.as_str(),
        );
        // A clone that stands where Git lists no worktree takes other steps than one whose
        // worktree stands: `if let` runs when the value is that one variant.
        if let TheClonesPresence::Stands {
            name,
            guid,
        } = &presence
            && registration_is_gone(registration.as_path())
        {
            return Err(SettlingStop::TheCloneStandsAndTheWorktreeIsGone {
                clone: name.clone(),
                guid: guid.file_name(),
                origin: record.recorded.origin_snapshot.clone(),
                folder: if record.recorded.slot_path.exists() {
                    Some(record.recorded.slot_path.clone())
                } else {
                    None
                },
                plan: beside.map(Box::new),
            });
        }
        return Err(presence
            .stop_sentence(beside)
            .expect("a stopping presence says why it stopped"));
    }
    // What the pool proved about the clone, which the sentence about a plan nobody can read needs.
    let absence: TheAbsenceBesideThePlan = presence
        .absence_beside_a_plan()
        .expect("a presence that does not stop proved or could not prove the absence");
    let slot: TheSlot = read_the_slot(
        record.recorded.slot_path.as_path(),
        registration.as_path(),
        record.recorded.registration_identity,
        reads.mounts,
    )?;
    refuse_a_slot_of_another_registration(&slot, &record)?;
    let cleanup: Option<OriginCleanupRecord> =
        a_standing_origin_cleanup(common_dir, &record.recorded)?;
    let plan: Option<DestructionPlan> = a_standing_plan(common_dir, &record.recorded, absence)?;
    let facts: TheOrderFacts = TheOrderFacts {
        checkout_begun: slot.a_checkout_has_begun(),
        plan_stands: plan.is_some(),
        registration_gone: slot.registration == TheRegistration::Gone,
        pointer_stands: slot.pointer == ThePointer::NamesThis,
        // The commit service's own checks for this snapshot: the clone gone and the worktree gone
        // (slot folder and registration both absent). A registration still standing with no slot
        // folder is one the recipe ends before the snapshot's turn, where the check is made again.
        // A standing cleanup record keeps the snapshot for the look that reads it.
        origin_snapshot_goes: presence == TheClonesPresence::ProvedGone
            && (the_worktree_is_gone(&record.binding)
                || (slot.registration != TheRegistration::Gone
                    && !record.recorded.slot_path.exists()))
            && cleanup.is_none(),
    };
    let steps: Vec<SettlingStep> = the_steps(facts);
    let to: RemovalsToMake<'_> = RemovalsToMake {
        common_dir,
        slot: request.slot.as_str(),
        slot_path: record.recorded.slot_path.as_path(),
        registration: registration.as_path(),
        nonce: &record.nonce,
        clone_guid: record.recorded.clone_guid,
        binding: &record.binding,
        origin: reads.origin,
    };
    let gone: RemovalsGone = make_the_removals(&to, steps.as_slice(), &mut claim)?;
    let evidence: TheEvidence<'_> = TheEvidence {
        record: &record,
        presence: &presence,
        slot: &slot,
        cleanup: cleanup.as_ref(),
        plan: plan.as_ref(),
    };
    let lines: Vec<String> = done_lines(
        TheDoneFacts {
            evidence: &evidence,
            gone: &gone,
            checkout_begun: facts.checkout_begun,
            lock_written: gone.lock_written,
            registration_gone: facts.registration_gone,
            snapshot_left: the_snapshot_left_line(
                record.recorded.origin_snapshot.as_str(),
                &presence,
                facts,
                cleanup.is_some(),
            ),
            slot_path: record.recorded.slot_path.as_path(),
        },
        steps.as_slice(),
        request.slot.as_str(),
    );
    return Ok(SettlingDone {
        lines,
        steps: gone.steps,
        files: gone.files,
        checkout_begun: facts.checkout_begun,
        lock_written: gone.lock_written,
    });
}

/// What:
///  The registration the record names,
///  built from Git's `worktrees` folder and the name the record holds.
/// Why:
///  The record holds the registration's last component and its identity,
///  and the recipe removes names below Git's own folder,
///  so one path serves the slot's pointer check and the recipe's parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = join(commonDir, 'worktrees', registrationName);
/// ```
fn registration_path(
    common_dir: &Path,
    record: &TheRecord,
) -> PathBuf {
    let name: std::ffi::OsString = std::ffi::OsString::from(
        String::from_utf8_lossy(record.recorded.registration_id.as_slice()).into_owned(),
    );
    return common_dir.join("worktrees").join(name);
}

/// Whether nothing answers at the registration's path.
/// Any other error leaves it standing.
fn registration_is_gone(registration: &Path) -> bool {
    return match std::fs::symlink_metadata(registration) {
        Ok(_found) => false,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_command_tests.rs"]
mod tests;
