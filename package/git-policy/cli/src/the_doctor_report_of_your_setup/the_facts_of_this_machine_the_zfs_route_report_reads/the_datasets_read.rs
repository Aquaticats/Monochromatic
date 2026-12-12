//! What:
//!  The datasets the route's checks judge:
//!  the checkout,
//!  the clone container,
//!  and every clone the container lists as its immediate child,
//!  plus every dataset whose mountpoint lies inside the checkout.
//! Why:
//!  Each dataset's facts are one kernel read,
//!  and a report names the dataset a property fails on,
//!  so the role,
//!  the name and the reading travel together
//!  (`crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles`).
//!  A clone is found by listing the container rather than by reading the
//!  store,
//!  because a clone whose record a killed writer never filed is still a
//!  dataset the pool holds and a person must see it.
//!  The listing is the sweep's own walk,
//!  with its own bound,
//!  so a container somebody else filled is reported where it stopped instead
//!  of read for ever.
//!  A listing that failed answers the two checks that read the set of clones an
//!  unknown naming the container,
//!  because an empty list of clones is what a container with no clone holds
//!  and would pass both of them.
//!  The boot checks and Sanoid share one walk over the whole pool,
//!  because such a dataset's parent need not be the checkout's own dataset.
//!  A listing or a reply nobody could read answers the sentence a person sees,
//!  rather than a shorter list that would pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const datasets = theDatasetFacts({ layout, pool, unread }); // [checkout, container, ...clones]
//! ```

/// The pool the datasets are read from.
use super::the_machines_pool_answers::TheMachinesPool;
/// The unknown a read that failed answers.
use super::the_unknown_a_failed_read_answers::the_unknowns_of;
/// The snapshot marker and the measured tree the coverage check consumes.
use crate::the_doctor_report_of_your_setup::what_the_coverage_check_compares_and_the_corrections_it_writes::coverage_words::AUTO_SNAPSHOT_PROPERTY;
/// One entry per filesystem in the same order as the pool walk.
use crate::the_doctor_report_of_your_setup::what_the_coverage_check_compares_and_the_corrections_it_writes::measured_dataset_tree::{
    MeasuredDataset,
    MeasuredTree,
};
/// One dataset under the checkout and its `canmount` value.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::boot_setup_facts::NestedDatasetSetting;
/// One check's stable name,
/// and the report line a failed read answers.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::Check;
/// One report line.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckReport;
/// One dataset's role and its name and reading.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::{
    DatasetFacts,
    DatasetRole,
};
/// The property a dataset's `canmount` value is read from.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_limits::CANMOUNT_PROPERTY;
/// What one dataset's read answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
/// The three names the route's layout holds.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::SweepConfiguration;
/// The property a dataset's mountpoint is read from,
/// and the property reader every reply of this route goes through.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::{
    CloneObjectFacts,
    DMU_OBJECT_SET_FILESYSTEM,
    MOUNTPOINT_PROPERTY,
    PropertyValue,
    value_of,
};
/// The bound one walk takes,
/// which is the sweep's own measure for a listing nobody bounded.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::MAXIMUM_CHILDREN;
/// A queue of dataset names to visit,
/// which keeps the walk's own order.
use std::collections::VecDeque;
/// A borrowed path,
/// which each reply's mountpoint is compared through.
use std::path::Path;

/// What:
///  The two checks a container's listing of its children feeds.
/// Why:
///  A clone's properties and a clone's request are both read per clone the
///  listing names,
///  and a listing that failed leaves both sets empty,
///  so both answer unknown rather than a pass over nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CHECKS_OF_THE_CLONES = ['clone-properties', 'unresolved-requests'];
/// ```
const THE_CHECKS_OF_THE_CLONES: &[Check] = &[Check::CloneProperties, Check::UnresolvedRequests];

/// What:
///  The checkout,
///  the container and every clone below it,
///  each with what its own read answered.
/// Why:
///  One list is what every dataset check walks,
///  so a report cannot judge one dataset against another's facts,
///  and a listing that stopped answers the clones' two checks an unknown
///  instead of an empty set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theDatasetFacts({ layout, pool, unread });
/// ```
pub(crate) fn the_dataset_facts(
    layout: &SweepConfiguration,
    pool: &dyn TheMachinesPool,
    unread: &mut Vec<CheckReport>,
) -> Vec<DatasetFacts> {
    let checkout_dataset: &str = layout.checkout_dataset.as_str();
    let container: &str = layout.parent_dataset.as_str();
    let mut datasets: Vec<DatasetFacts> = vec![
        DatasetFacts {
            role: DatasetRole::Checkout {
                mount_point: layout.checkout.clone(),
            },
            name: String::from(checkout_dataset),
            reading: pool.one_datasets_facts(checkout_dataset),
        },
        DatasetFacts {
            role: DatasetRole::Container,
            name: String::from(container),
            reading: pool.one_datasets_facts(container),
        },
    ];
    match pool.the_containers_children(container) {
        Ok(children) => {
            for child in children {
                datasets.push(DatasetFacts {
                    role: DatasetRole::Clone,
                    name: String::from(child.as_str()),
                    reading: pool.one_datasets_facts(child.as_str()),
                });
            }
        }
        Err(why) => {
            // What:     `extend` appends one unknown per check the failed listing feeds, so neither check passes
            //           over the empty set the failure left.
            // Why:      A container that could not be listed proves no clone's properties and no clone's request.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // unread.push(...theUnknownsOf(THE_CHECKS_OF_THE_CLONES, why));
            // ```
            unread.extend(the_unknowns_of(THE_CHECKS_OF_THE_CLONES, why.as_str()));
        }
    }
    return datasets;
}

/// What:
///  The datasets that boot may mount under the checkout,
///  and the filesystems Sanoid can snapshot.
/// Why:
///  Both checks need the same walk.
///  Only Sanoid needs the snapshot marker,
///  so an unreadable marker cannot erase a boot finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePoolInventory = { nested: NestedDatasetSetting[]; tree: Result<MeasuredTree, string> };
/// ```
pub(crate) struct ThePoolInventory {
    /// The boot check's settings under the checkout.
    pub nested: Vec<NestedDatasetSetting>,
    /// The coverage check's measured filesystems or its own refusal.
    pub tree: Result<MeasuredTree, String>,
}

/// What:
///  Collect the boot settings and snapshot facts in the same bounded walk.
/// Why:
///  such a dataset is mounted by `zfs mount -a` before the gate proved the checkout,
///  unless it is `noauto`.
///  Its parent in the pool need not be the checkout's own dataset.
///  The walk starts at the pool and keeps every dataset it finds.
///  A listing or a reply nobody could read answers the sentence a person sees,
///  rather than a shorter list that would pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const {nested, tree} = thePoolInventory(pool, checkout, checkoutDataset);
/// ```
///
/// # Errors
/// A pool name that is no dataset name,
/// a listing the pool refused,
/// and a reply that named no mountpoint.
pub(crate) fn the_pool_inventory(
    pool: &dyn TheMachinesPool,
    checkout: &Path,
    checkout_dataset: &str,
) -> Result<ThePoolInventory, String> {
    // What:     the pool the checkout dataset sits in, which is the first of its name's components.
    // Why:      A dataset whose mountpoint lies inside the checkout may hang under any parent in that pool.
    let pool_name: &str = checkout_dataset
        .split('/')
        .next()
        .unwrap_or(checkout_dataset);
    if pool_name.is_empty() {
        return Err(format!(
            "the checkout dataset's name `{checkout_dataset}` names no pool, so the datasets under the checkout were not read"
        ));
    }
    // What:     the datasets still to visit, in the order their parents listed them.
    // Why:      A queue visits one level before the next, so the findings read in the pool's own order.
    let mut to_visit: VecDeque<String> = VecDeque::new();
    to_visit.push_back(String::from(pool_name));
    let mut visited: usize = 0;
    let mut nested: Vec<NestedDatasetSetting> = Vec::new();
    let mut tree: Result<MeasuredTree, String> = Ok(MeasuredTree {
        datasets: Vec::new(),
    });
    while let Some(dataset) = to_visit.pop_front() {
        visited += 1;
        if visited > MAXIMUM_CHILDREN {
            return Err(format!(
                "the pool {pool_name} holds more than {MAXIMUM_CHILDREN} dataset(s), so the datasets under the checkout were not all read"
            ));
        }
        let facts: CloneObjectFacts = the_reply_for(pool, dataset.as_str())?;
        if !facts.is_snapshot && facts.object_type == DMU_OBJECT_SET_FILESYSTEM {
            let Some(mountpoint) = facts.mountpoint.text() else {
                return Err(format!(
                    "`{dataset}` answered no mountpoint ({}), so whether it lies inside the checkout is unproved",
                    facts.mountpoint.describe(MOUNTPOINT_PROPERTY)
                ));
            };
            let mounted_at: &Path = Path::new(mountpoint);
            if mounted_at.starts_with(checkout) && mounted_at != checkout {
                nested.push(NestedDatasetSetting {
                    dataset: dataset.clone(),
                    canmount: value_of(&facts.properties, CANMOUNT_PROPERTY),
                });
            }
            if let Ok(measured) = &mut tree {
                match the_measurement_of(&facts, mountpoint) {
                    Ok(row) => measured.datasets.push(row),
                    Err(why) => tree = Err(why),
                }
            }
        }
        match pool.the_containers_children(dataset.as_str()) {
            Ok(children) => {
                for child in children {
                    to_visit.push_back(child);
                }
            }
            Err(why) => {
                return Err(why);
            }
        }
    }
    return Ok(ThePoolInventory {
        nested,
        tree,
    });
}

/// What:
///  Read the properties of a name the walk listed.
/// Why:
///  A name lost between listing and reading leaves the tree unproved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theReplyFor(pool, dataset);
/// ```
///
/// # Errors
/// A missing or unreadable dataset.
fn the_reply_for(
    pool: &dyn TheMachinesPool,
    dataset: &str,
) -> Result<CloneObjectFacts, String> {
    return match pool.one_datasets_facts(dataset) {
        Reading::Read(held) => Ok(held),
        Reading::Missing {
            why,
        } => Err(format!(
            "`{dataset}` was listed in the pool and its own reply is missing ({why}), so whether it lies inside the checkout is unproved"
        )),
        Reading::Unreadable {
            why,
        } => Err(format!(
            "`{dataset}` could not be read ({why}), so whether its mountpoint lies inside the checkout is unproved"
        )),
    };
}

/// What:
///  Read a filesystem's snapshot marker without losing the difference
///  between a missing marker and a reply of the wrong type.
/// Why:
///  Only a known value or a proved absence justifies a correction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const measured = theMeasurementOf(facts, mountpoint);
/// ```
///
/// # Errors
/// A snapshot marker that is present but unreadable as text.
fn the_measurement_of(
    facts: &CloneObjectFacts,
    mountpoint: &str,
) -> Result<MeasuredDataset, String> {
    let marker: PropertyValue = value_of(&facts.properties, AUTO_SNAPSHOT_PROPERTY);
    let auto_snapshot: Option<String> = match marker {
        PropertyValue::Absent => None,
        PropertyValue::Text(value) => Some(value),
        PropertyValue::Number(_)
        | PropertyValue::Unreadable {
            ..
        } => {
            return Err(format!(
                "the snapshot marker on {} could not be read as text ({})",
                facts.name,
                marker.describe(AUTO_SNAPSHOT_PROPERTY)
            ));
        }
    };
    return Ok(MeasuredDataset {
        name: facts.name.clone(),
        mountpoint: Some(String::from(mountpoint)),
        auto_snapshot,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_datasets_read_tests.rs"]
mod tests;
