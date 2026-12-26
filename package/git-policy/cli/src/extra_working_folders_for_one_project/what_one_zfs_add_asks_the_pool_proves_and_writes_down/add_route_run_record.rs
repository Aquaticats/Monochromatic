//! What:
//!  The add's durable record:
//!  the generation its claim took,
//!  a standing record proved to be this add's continuation,
//!  the record's first version,
//!  and the slot identity every later step relies on.
//! Why:
//!  A failed or killed add keeps the claim,
//!  the slot and the locked registration,
//!  and the next add at the slot reads the record's phase and continues from it
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  A0 to A12 and W5 and W6 of the fourth check),
//!  so the record is written before any mutation beyond the claim and every
//!  field a resume depends on is proved here rather than read again later.
//!  `add_route_run.rs` runs the phases and would go over the file-size limit
//!  carrying the record's own writes and checks,
//!  and `add_route_run_end.rs` holds the end one add reaches after them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record = resumed ?? freshTheRecord(...); // both proved against this add
//! verifyTheSlotIdentity(steps, record); // the slot is the folder the record names
//! ```

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::clear_other_adds_records;
use super::add_plan_stop::refuse_while_a_plan_stands;
use super::add_preflight::Preflight;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::RouteFacts;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::{
    AddNames,
    name_the_add,
    request_of,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::Request;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::RequestForm;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_generation_of,
    home_folder,
};
use super::add_route_report::{
    end_step_with,
    the_refusal_of_a_slot_left_settling,
};
use super::add_route_steps_slot_and_registration::step_git;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
/// Import the question whether a dataset is a clone an add gave up.
/// What:
///  `is_a_given_up_clone` asks the records the commit service works from.
/// Why:
///  A clone set aside keeps its dataset name until the service removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAGivenUpClone } from './given_up_clone_records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::is_a_given_up_clone;
use std::ffi::OsString;

/// The generation the claim this process holds took.
pub(crate) fn the_claims_generation(
    home: &std::path::Path,
    slot: &str,
) -> Result<u64, StepRefusal> {
    let listing: std::fs::ReadDir = match std::fs::read_dir(home) {
        Ok(listing) => listing,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the record home {} cannot be listed ({error})",
                home.display()
            )));
        }
    };
    let mut newest: u64 = 0;
    for listed in listing {
        let entry: std::fs::DirEntry = match listed {
            Ok(entry) => entry,
            Err(error) => {
                return Err(StepRefusal::refused(format!(
                    "the record home {} cannot be listed ({error})",
                    home.display()
                )));
            }
        };
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        if let Some(generation) = claim_generation_of(name.as_str(), slot) {
            newest = newest.max(generation);
        }
    }
    if newest == 0 {
        return Err(StepRefusal::refused(format!(
            "no claim generation for {slot} stands after this command took one"
        )));
    }
    return Ok(newest);
}

/// What:
///  Whether the current add asks for the same worktree as the record it found.
/// Why:
///  A first add that asked for a new branch made that branch before it stopped,
///  and the add sent after it names the branch it made instead of passing `-b` again;
///  the branch's argument is the same,
///  so the second add continues the record.
///  Any other pair of requests,
///  or the same form with another argument,
///  is another add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const same = a.equals(b) || (a.form === 'branch' && b.form === 'commit' && bytesEqual(a.argument, b.argument));
/// ```
fn the_same_request(
    recorded: &Request,
    current: &Request,
) -> bool {
    if recorded == current {
        return true;
    }
    return recorded.form() == RequestForm::Branch
        && current.form() == RequestForm::Commit
        && recorded.argument() == current.argument();
}

/// Read a standing record and prove it is this add's continuation.
pub(crate) fn resume_the_record(
    route: &RouteFacts,
    plan: &crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan,
    arguments: &[OsString],
    mut record: BindingRecord,
    generation: u64,
) -> Result<BindingRecord, StepRefusal> {
    if record.repository_path().as_deref() != Some(route.common_dir.as_path())
        || record.slot_path().as_deref() != Some(route.destination.as_path())
    {
        let shown: String = match record.repository_path() {
            Some(path) => path.display().to_string(),
            None => String::from("none"),
        };
        return Err(StepRefusal::refused(format!(
            "the record at the slot names repository {shown} and another slot's path, so it is not this repository's record for {}. Ways forward: inspect it and remove it if it is not the add's",
            route.destination.display()
        )));
    }
    if record.checkout_dataset != route.checkout_dataset {
        return Err(StepRefusal::refused(format!(
            "the record names the checkout dataset {} and this checkout is {}, so nothing in it can be trusted; Ways forward: inspect the record and remove it, then run the add again",
            record.checkout_dataset, route.checkout_dataset
        )));
    }
    let request = request_of(plan, arguments).map_err(StepRefusal::refused)?;
    if !the_same_request(&record.request, &request) {
        return Err(StepRefusal::refused(format!(
            "the record was written by an add given `{}` and this add was given `{}`; Ways forward: run the same add again, which continues that record, or remove the worktree with `git worktree remove {}`, which takes the clone, its snapshots and its records",
            record.request.encode(),
            request.encode(),
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(route.slot.as_bytes())
        )));
    }
    record.claim = generation;
    return Ok(record);
}

/// What:
///  The clone dataset name a new add takes:
///  the usual `<container>/<slot>`,
///  or a name carrying the add nonce's first 12 hex digits when an earlier
///  clone of the same slot is still owed at the usual name,
///  or stands there set aside for the commit service.
/// Why:
///  The old dataset cannot be renamed,
///  nor destroyed while a program holds its copy or before the service looked through it,
///  and a new worktree of the same name must be a clone again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dataset = theCloneDatasetForANewAdd(route, proposed, nonce);
/// ```
pub(crate) fn the_clone_dataset_for_a_new_add(
    route: &RouteFacts,
    proposed: String,
    nonce: &str,
) -> String {
    let old_plan = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::the_plan_naming_the_clone(
        route.common_dir.as_path(),
        None,
        proposed.as_str(),
    );
    // `matches!` answers whether the value has that shape.
    let owed: bool = matches!(
        old_plan,
        Ok(Some(found))
            if found.head == crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::PlanHeadWord::Owed
    );
    if owed || is_a_given_up_clone(route.common_dir.as_path(), proposed.as_str()) {
        return format!(
            "{}/{}-{}",
            route.container_dataset,
            route.slot,
            &nonce[..12.min(nonce.len())]
        );
    }
    return proposed;
}

/// Write the record's first version before any mutation beyond the claim.
pub(crate) fn fresh_the_record(
    route: &RouteFacts,
    plan: &crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan,
    arguments: &[OsString],
    preflight: &Preflight,
    home: &std::fs::File,
    generation: u64,
) -> Result<BindingRecord, StepRefusal> {
    // A plan that names the clone comes from a removal's record design, and the
    // plan's head word and the clone the pool can find decide the one command the
    // person reads beside it (plan step 10's choice 2C). The same call stands in the
    // preflight, so one state prints one sentence.
    refuse_while_a_plan_stands(route, &preflight.device)?;
    let mut names: AddNames = name_the_add(route, plan, arguments).map_err(StepRefusal::refused)?;
    names.clone_dataset =
        the_clone_dataset_for_a_new_add(route, names.clone_dataset, names.nonce.as_str());
    clear_other_adds_records(
        home_folder(route.common_dir.as_path()).as_path(),
        route.slot.as_str(),
        &names.nonce,
    )
    .map_err(StepRefusal::refused)?;
    let repository_identity: FolderIdentity =
        match FolderIdentity::of_folder(route.common_dir.as_path()) {
            Ok(identity) => identity,
            Err(error) => {
                return Err(StepRefusal::refused(format!(
                    "the common Git directory cannot be identified ({error})"
                )));
            }
        };
    let record: BindingRecord = BindingRecord {
        claim: generation,
        nonce: names.nonce,
        request: names.request,
        phase: Phase::Claimed,
        settle_reason: None,
        checkout_dataset: route.checkout_dataset.clone(),
        checkout_dataset_guid: preflight.checkout_guid,
        repository: route.common_dir.as_os_str().as_encoded_bytes().to_vec(),
        repository_identity,
        slot: route.destination.as_os_str().as_encoded_bytes().to_vec(),
        slot_identity: None,
        registration: None,
        registration_identity: None,
        pool: route.pool.clone(),
        pool_guid: preflight.pool_guid,
        origin_snapshot: names.origin_snapshot,
        origin_snapshot_guid: None,
        origin_snapshot_createtxg: None,
        origin_dataset: None,
        origin_dataset_guid: None,
        clone_dataset: names.clone_dataset,
        clone_guid: None,
        clone_createtxg: None,
        pointer: None,
    };
    if let Err(error) = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding(home, route.slot.as_str(), &record) {
        return Err(StepRefusal::refused(format!(
            "the add's first record write was refused ({error}), so nothing beyond the claim was changed"
        )));
    }
    return Ok(record);
}

/// Verify the unmounted slot's identity before a step that relies on it.
pub(crate) fn verify_the_slot_identity(
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<(), StepRefusal> {
    let Some(recorded) = record.slot_identity else {
        return Err(StepRefusal::refused(String::from(
            "the record names no slot identity, so nothing proves the slot Git registered is this add's",
        )));
    };
    let live: FolderIdentity = match FolderIdentity::of_folder(steps.route.destination.as_path()) {
        Ok(identity) => identity,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the slot {} cannot be identified ({error})",
                steps.route.destination.display()
            )));
        }
    };
    if live != recorded {
        return Err(StepRefusal::refused(format!(
            "the slot {} is another folder than the one the registration was made in ({} instead of {}); Ways forward: inspect the slot, then remove the worktree and run the add again",
            steps.route.destination.display(),
            live.encode(),
            recorded.encode()
        )));
    }
    return Ok(());
}

/// Continue or refuse the phase a resumed add meets after its proof settle.
/// Why:
///  The phase checks and the filled and settling refusals are the record's own reading,
///  and moving them here keeps the runner under the file-size limit.
pub(crate) fn continue_the_phase(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    let route = steps.route;
    if record.phase == Phase::Filled {
        let slot = crate::extra_working_folders_for_one_project::reading_the_state_and_link_of_a_worktree_clone::the_slot_at(
            route.common_dir.as_path(),
            route.slot.as_str(),
            route.destination.as_path(),
        );
        let mut message: String = format!(
            "the worktree {} is already a whole ZFS clone, and Git refuses a second worktree at a slot that holds one. Nothing was added; the slot's state follows.",
            route.destination.display()
        );
        for line in slot.lines() {
            message.push('\n');
            message.push_str(line.as_str());
        }
        return Err(StepRefusal::refused(message));
    }
    if record.phase == Phase::Settling {
        return Err(StepRefusal::refused(the_refusal_of_a_slot_left_settling(
            route.destination.as_path(),
            route.slot.as_str(),
            record,
        )));
    }
    let phase_before: Phase = record.phase;
    match phase_before {
        Phase::Claimed | Phase::Slot => {}
        Phase::Cloned => {
            let mounted: Option<
                crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attached_mount_identity::MountIdentity,
            > = crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at(
                route.destination.as_path(),
                record.clone_dataset.as_str(),
            )
            .map_err(StepRefusal::refused)?;
            if mounted.is_none() {
                verify_the_slot_identity(steps, record)?;
            }
        }
        Phase::Registered | Phase::Snapshotted => verify_the_slot_identity(steps, record)?,
        _mounted => {}
    }
    if phase_before == Phase::Claimed || phase_before == Phase::Slot {
        end_step_with(begin_step("zfsRegistration"), step_git(steps, record))?;
    }
    return Ok(());
}
