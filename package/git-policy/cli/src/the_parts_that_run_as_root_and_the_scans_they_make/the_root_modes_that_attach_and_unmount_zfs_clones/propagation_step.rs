//! What:
//!  What the step does,
//!  in the accepted design's order:
//!  resolve,
//!  open,
//!  read,
//!  check,
//!  read the table and what stands beneath,
//!  set,
//!  prove,
//!  and file the answer.
//! Why:
//!  The order is the design's,
//!  the same descriptor carries the read,
//!  the set and the read after it so the act names one instance,
//!  and each refusal files the fields the run reached,
//!  so nothing is changed and nothing is left unexplained
//!  (`doc/planning/cli-git-zfs-private-propagation-after-replacement-mount-design.md`,
//!  "Where it runs,
//!  as whom,
//!  and in what order").
//!  This file is reached by the two modes that decide about attaches:
//!  `boot-reconcile` and the default sweep call it at their head,
//!  after each reads the configuration and before either reads a clone's intent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = runTheStep(places, resolution, calls); // ok: { outcome, line } | refusal: { step, errno, message }
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::checkout_mount_checks::{
    check_the_facts,
    check_the_row,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::mount_descriptor_read::DescriptorMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_calls::PropagationCalls;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_record::PropagationRecord;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_step_names::{
    CheckoutResolution,
    PropagationDone,
    PropagationPlaces,
    PropagationRefusal,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_step_records::a_refusal_with_facts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_step_records::{
    a_refusal,
    an_answer,
    filed,
    finished,
    refused_call,
    refused_check,
    refused_with_facts,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_words::{
    PropagationOutcome,
    PropagationStep,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::shared_mounts_beneath::{
    SharedMountsBeneath,
    shared_mounts_beneath,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Run the step:
///  resolve,
///  open,
///  read,
///  check,
///  read the table and what stands beneath,
///  set,
///  prove,
///  and file the answer.
/// Why:
///  The order is the design's,
///  the same descriptor carries the read,
///  the set and the read after it so the act names one instance,
///  and each refusal files the fields the run reached,
///  so nothing is changed and nothing is left unexplained
///  (`doc/planning/cli-git-zfs-private-propagation-after-replacement-mount-design.md`,
///  "Where it runs,
///  as whom,
///  and in what order").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = runTheStep(places, resolution, calls);
/// ```
///
/// # Errors
/// The checkout was not resolved,
/// a kernel act refused,
/// the mount was not the checkout's own instance,
/// the table held no row for it,
/// the read after the set did not prove it,
/// or the answer could not be filed.
pub fn run_the_step(
    places: &PropagationPlaces,
    resolution: &CheckoutResolution,
    calls: &dyn PropagationCalls,
) -> Result<PropagationDone, PropagationRefusal> {
    let (checkout, dataset): (PathBuf, String) = match resolution {
        CheckoutResolution::At {
            checkout,
            dataset,
        } => (checkout.clone(), dataset.clone()),
        CheckoutResolution::Refused {
            why,
        } => {
            let record: PropagationRecord = a_refusal(
                places,
                PropagationStep::Resolve,
                None,
                SharedMountsBeneath::Unread,
            );
            return Err(filed(places, record, why.clone()));
        }
    };
    let opened: std::fs::File = match calls.open_the_checkout(checkout.as_path()) {
        Ok(opened) => opened,
        Err(failure) => return Err(refused_call(places, PropagationStep::Open, &failure)),
    };
    let before: DescriptorMount = match calls.mount_of(&opened) {
        Ok(before) => before,
        Err(failure) => return Err(refused_call(places, PropagationStep::Statmount, &failure)),
    };
    let checked: Result<(), PropagationRefusal> =
        match check_the_facts(&before, checkout.as_path(), dataset.as_str()) {
            Some(refusal) => Err(refused_check(places, checkout.as_path(), &before, &refusal)),
            None => Ok(()),
        };
    checked?;
    let table: Vec<MountFacts> = match calls.read_the_table() {
        Ok(table) => table,
        Err(failure) => return Err(refused_call(places, PropagationStep::BeforeTable, &failure)),
    };
    let row: &MountFacts = match check_the_row(&before, table.as_slice(), dataset.as_str()) {
        Ok(row) => row,
        Err(refusal) => {
            let record: PropagationRecord = a_refusal_with_facts(
                places,
                &before,
                checkout.as_path(),
                refusal.word,
                None,
                SharedMountsBeneath::Unread,
            );
            return Err(filed(places, record, refusal.why));
        }
    };
    let beneath: SharedMountsBeneath = shared_mounts_beneath(table.as_slice(), row.mount_id);
    if before.propagation.carries_shared() {
        let record: PropagationRecord = an_answer(
            places,
            checkout.as_path(),
            &before,
            beneath,
            PropagationOutcome::AlreadyShared,
        );
        return finished(places, &record);
    }
    if !before.propagation.is_private() {
        let record: PropagationRecord = an_answer(
            places,
            checkout.as_path(),
            &before,
            beneath,
            PropagationOutcome::Left,
        );
        return finished(places, &record);
    }
    return set_then_prove(places, checkout.as_path(), &before, beneath, &opened, calls);
}

/// What:
///  Set the mount shared through the descriptor the read verified,
///  prove the set on the same instance,
///  and file the answer.
/// Why:
///  The set is the one act that changes a mount,
///  and the read after it is what tells a set that worked from one that answered success and left the set in place,
///  so both are one function and no caller reports a set it never proved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = setThenProve(places, checkout, before, beneath, opened, calls);
/// ```
fn set_then_prove(
    places: &PropagationPlaces,
    checkout: &Path,
    before: &DescriptorMount,
    beneath: SharedMountsBeneath,
    opened: &std::fs::File,
    calls: &dyn PropagationCalls,
) -> Result<PropagationDone, PropagationRefusal> {
    if let Err(failure) = calls.make_shared(opened) {
        return Err(refused_with_facts(
            places,
            checkout,
            before,
            beneath.clone(),
            PropagationStep::Set,
            &failure,
        ));
    }
    let after: DescriptorMount = match calls.mount_of(opened) {
        Ok(after) => after,
        Err(failure) => {
            return Err(refused_with_facts(
                places,
                checkout,
                before,
                beneath.clone(),
                PropagationStep::VerifyAfter,
                &failure,
            ));
        }
    };
    let proved: bool = after.mount_id == before.mount_id
        && after.propagation.carries_shared()
        && after.peer_group.is_some();
    if !proved {
        let record: PropagationRecord = PropagationRecord {
            after: Some(after.propagation),
            step: PropagationStep::VerifyAfter,
            ..an_answer(
                places,
                checkout,
                before,
                beneath,
                PropagationOutcome::Refused,
            )
        };
        return Err(filed(
            places,
            record,
            format!(
                "the set answered success and the mount reads {} with peer group {} and master {}, so the change was not proved",
                after.propagation.word(),
                match after.peer_group {
                    Some(number) => number.to_string(),
                    None => String::from("none"),
                },
                match after.master {
                    Some(number) => number.to_string(),
                    None => String::from("none"),
                }
            ),
        ));
    }
    let record: PropagationRecord = PropagationRecord {
        after: Some(after.propagation),
        ..an_answer(
            places,
            checkout,
            before,
            beneath,
            PropagationOutcome::Applied,
        )
    };
    return finished(places, &record);
}
/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "propagation_step_tests.rs"]
mod tests;
