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
//!  The datasets under the checkout are found by walking the whole pool,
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
    MOUNTPOINT_PROPERTY,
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
///  Every dataset whose mountpoint lies inside the checkout,
///  each with the `canmount` value its own reply answered.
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
/// const under = theDatasetsUnderTheCheckout(pool, checkout, checkoutDataset); // [{ dataset, canmount }]
/// ```
///
/// # Errors
/// A pool name that is no dataset name,
/// a listing the pool refused,
/// and a reply that named no mountpoint.
pub(crate) fn the_datasets_under_the_checkout(
    pool: &dyn TheMachinesPool,
    checkout: &Path,
    checkout_dataset: &str,
) -> Result<Vec<NestedDatasetSetting>, String> {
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
    let mut settings: Vec<NestedDatasetSetting> = Vec::new();
    while let Some(dataset) = to_visit.pop_front() {
        visited += 1;
        if visited > MAXIMUM_CHILDREN {
            return Err(format!(
                "the pool {pool_name} holds more than {MAXIMUM_CHILDREN} dataset(s), so the datasets under the checkout were not all read"
            ));
        }
        if let Some(setting) = the_setting_of(pool, dataset.as_str(), checkout)? {
            settings.push(setting);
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
    return Ok(settings);
}

/// What:
///  One dataset as a dataset under the checkout,
///  or nothing when its mountpoint lies elsewhere,
///  or the reason its placement is unproved.
/// Why:
///  the `canmount` value alone decides the finding,
///  and the placement is what puts a dataset in this inventory at all,
///  so a reply that answers neither is unproved rather than absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setting = theSettingOf(pool, dataset, checkout); // { ok: { dataset, canmount } } | { ok: null }
/// ```
///
/// # Errors
/// A reply the pool could not give,
/// and a reply that names no mountpoint.
fn the_setting_of(
    pool: &dyn TheMachinesPool,
    dataset: &str,
    checkout: &Path,
) -> Result<Option<NestedDatasetSetting>, String> {
    // What:     what the dataset's own read answered, taken apart without naming the reply's type.
    // Why:      The mountpoint and the canmount value come from one reply, so the two cannot describe two states.
    let facts = match pool.one_datasets_facts(dataset) {
        Reading::Read(held) => held,
        Reading::Missing {
            why,
        } => {
            return Err(format!(
                "`{dataset}` was listed in the pool and its own reply is missing ({why}), so whether it lies inside the checkout is unproved"
            ));
        }
        Reading::Unreadable {
            why,
        } => {
            return Err(format!(
                "`{dataset}` could not be read ({why}), so whether its mountpoint lies inside the checkout is unproved"
            ));
        }
    };
    // What:     the path the dataset mounts at, which the reply gives as text.
    // Why:      A dataset's `mountpoint` is `legacy` or `none` as often as it is a path, and only a path can lie inside the checkout.
    let Some(mountpoint) = facts.mountpoint.text() else {
        return Err(format!(
            "`{dataset}` answered no mountpoint ({}), so whether it lies inside the checkout is unproved",
            facts.mountpoint.describe(MOUNTPOINT_PROPERTY)
        ));
    };
    let mounted_at: &Path = Path::new(mountpoint);
    if !mounted_at.starts_with(checkout) || mounted_at == checkout {
        return Ok(None);
    }
    return Ok(Some(NestedDatasetSetting {
        dataset: String::from(dataset),
        canmount: value_of(&facts.properties, CANMOUNT_PROPERTY),
    }));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_datasets_read_tests.rs"]
mod tests;
