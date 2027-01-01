//! What:
//!  The three names the route's facts are about,
//!  read from the handler's configuration file:
//!  the checkout's path,
//!  the checkout dataset,
//!  and the clone container below the same pool.
//! Why:
//!  Every other machine fact is named through these three:
//!  the pool is the checkout dataset's first component,
//!  the mount table's checkout row is found at the path,
//!  a clone is a child of the container,
//!  and the delegation is read at the two datasets.
//!  A file that names none of them is not a refusal here:
//!  the design's datasets are found from the mount table this call is handed,
//!  and the release entry hands this process's own table.
//!  Its record is `doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
//!  section "With no configuration file".
//!  So a machine set up by the design's own names needs no file at all,
//!  and a control hands a table it wrote.
//!  A read that names none and finds none stops the whole gather:
//!  without a checkout path and two dataset names no route fact can be named,
//!  and the report says which file and which cause rather than inventing
//!  placeholders a check would print as the machine's own names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const layout = theRoutesLayout(places, mounts); // { parentDataset, checkout, checkoutDataset } | { why }
//! ```

/// The places the configuration file is named by.
use super::the_route_places::TheRoutePlaces;
/// The three names the sweep acts on,
/// read from the handler's configuration.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::SweepConfiguration;
/// The reader of that file,
/// whose refusals say which entry or which discovery failed.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::read_configuration_owned_by;
/// Where the rows of a mount table come from,
/// which is what a file naming no dataset is read against.
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets;

/// What:
///  The checkout's path,
///  the checkout dataset and the clone container,
///  as the handler's configuration names them,
///  or as the table this call is handed proves them.
/// Why:
///  A report that cannot name these three has no dataset to judge,
///  no pool to read and no path to look at,
///  so the answer is the refusal's own words and the gather stops there.
///  The table is a parameter for the same reason the pool is:
///  a control hands a text it wrote,
///  so no control of this folder reads this machine's mounts.
///  `mounts` is one borrowed value behind the `MountedDatasets` interface,
///  which is a reference to any reader of a mount table.
///  `dyn` says the compiler keeps a table of that reader's methods,
///  and picks one at run time,
///  where a generic parameter would copy this whole function once for each reader type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = theRoutesLayout(places, mounts); // Ok({ checkout, checkoutDataset, parentDataset }) | Err('the file…')
/// ```
pub(crate) fn the_routes_layout(
    places: &TheRoutePlaces,
    mounts: &dyn MountedDatasets,
) -> Result<SweepConfiguration, String> {
    return match read_configuration_owned_by(
        places.configuration.as_path(),
        mounts,
        places.route_file_owner,
    ) {
        Ok(layout) => Ok(layout),
        Err(refusal) => Err(format!(
            "the route's own layout could not be named from {}, so no pool, dataset, mount or delegation fact could be read: {}",
            places.configuration.display(),
            refusal.message()
        )),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_route_layout_tests.rs"]
mod tests;
