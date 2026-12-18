//! What:
//!  Compare the machine's Sanoid file with its measured pool and the filesystem holding the pnpm store.
//! Why:
//!  A snapshot rule covers a dataset by name.
//!  A different filesystem mounted inside home or a store reached through a link can put the files outside that rule.
//!  Only a complete walk and a matching mount can establish coverage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const report = theSanoidCoverageRead(places, mountTable, inventory.tree);
//! ```

/// The machine's configuration path and the managed account's home.
use super::the_route_places::TheRoutePlaces;
/// The existing comparison and its concrete corrections.
use crate::the_doctor_report_of_your_setup::checking_the_coverage_and_the_space_guard_and_naming_each_drift::coverage_checks::sanoid_report;
/// A missing measurement leaves an unknown with its cause.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::unknown;
/// The comparison the route prints.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::sanoid_report::SanoidReport;
/// The decided coverage,
/// measured tree and Sanoid parser.
use crate::the_doctor_report_of_your_setup::what_the_coverage_check_compares_and_the_corrections_it_writes::{
    CoverageDecision,
    CoverageFacts,
    MeasuredTree,
    decided_coverage,
    read_sanoid_conf,
};
/// The visible mount,
/// including overmounts and binds.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    mount_holding,
};
/// The filesystem type the checkout's own mount check reads.
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attach_the_clones_words::ZFS_FILE_SYSTEM_TYPE;
/// A bounded read that refuses links and non-files.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// The resolved store path.
use std::path::PathBuf;

/// The store the project keeps under the account's home in `pnpm-workspace.yaml`.
const STORE_FROM_HOME: &str = ".local/share/pnpm/store";

/// What:
///  Read the configuration and compare it with the inventory gathered for this report.
/// Why:
///  An absent file and an unreadable pool need different repairs.
///  Neither warrants a correction based on a guessed dataset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = theSanoidCoverageRead(places, mounts, tree);
/// ```
pub(crate) fn the_sanoid_coverage_read(
    places: &TheRoutePlaces,
    mounts: &[MountFacts],
    tree: Result<MeasuredTree, String>,
) -> SanoidReport {
    return match the_coverage_facts(places, mounts, tree) {
        Ok(facts) => sanoid_report(&facts),
        Err(reason) => SanoidReport::new(unknown(reason), Vec::new()),
    };
}

/// What:
///  Check the configuration path,
///  pool and actual holder of the store
///  before handing the measured facts to the comparison.
/// Why:
///  The decision names one host's datasets.
///  A guest on another pool must never receive this host's corrections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theCoverageFacts(places, mounts, tree);
/// ```
///
/// # Errors
/// A missing file,
/// incomplete inventory or unproved placement of the store.
fn the_coverage_facts(
    places: &TheRoutePlaces,
    mounts: &[MountFacts],
    inventory: Result<MeasuredTree, String>,
) -> Result<CoverageFacts, String> {
    let config_path: String = places.sanoid.display().to_string();
    let text: String = match read_plain_text(&places.sanoid) {
        Ok(text) => text,
        Err(error) => return Err(format!("{config_path} could not be read ({error})")),
    };
    let tree: MeasuredTree = inventory?;
    let decision: CoverageDecision = decided_coverage();
    let root: &str = decision.recursive_root.as_str();
    if tree.dataset(root).is_none() {
        return Err(format!(
            "the measured pool has no {root}, so the Sanoid rules for that dataset cannot be compared here"
        ));
    }
    let store_path: String = the_verified_store(places, mounts, &tree)?;
    return Ok(CoverageFacts {
        decision,
        tree,
        config_path,
        config: read_sanoid_conf(&text),
        store_path,
    });
}

/// What:
///  Resolve the configured store and verify that the longest measured
///  mountpoint and the caller's visible mount name the same filesystem.
/// Why:
///  A symlink,
///  a bind or a mount over another mount can make a path appear covered even when its data lives elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = theVerifiedStore(places, mounts, tree);
/// ```
///
/// # Errors
/// An absent or unreadable store,
/// a path the comparison cannot represent,
/// or a disagreement between the tree and the caller's mount table.
fn the_verified_store(
    places: &TheRoutePlaces,
    mounts: &[MountFacts],
    tree: &MeasuredTree,
) -> Result<String, String> {
    let home = match places.home.as_deref() {
        Some(home) if home.is_absolute() => home,
        _ => {
            return Err(String::from(
                "the environment names no absolute home, so the pnpm store for the Sanoid check cannot be located",
            ));
        }
    };
    let store: PathBuf = home.join(STORE_FROM_HOME);
    let resolved: PathBuf = match store.canonicalize() {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(format!(
                "the pnpm store at {} could not be resolved ({error})",
                store.display()
            ));
        }
    };
    let path: &str = store_path_text(&resolved)?;
    if !resolved.is_dir() {
        return Err(format!(
            "the pnpm store at {path} is not a readable directory"
        ));
    }
    let Some(mount) = mount_holding(mounts, &resolved) else {
        return Err(format!(
            "the caller's mount table names no filesystem holding the pnpm store at {path}"
        ));
    };
    if mount.filesystem_type != ZFS_FILE_SYSTEM_TYPE {
        return Err(format!(
            "the pnpm store at {path} is on {}, so no ZFS dataset holding it was verified",
            mount.filesystem_type
        ));
    }
    if tree.holding_dataset(path) != Some(mount.source.as_str()) {
        return Err(format!(
            "the measured mountpoints do not establish that {} holds the pnpm store at {path} as the caller's mount table reports",
            mount.source
        ));
    }
    return Ok(String::from(path));
}

/// Controls stay out of the release executable.
/// What:
///  Keep the resolved store path intact when matching the measured mountpoints.
/// Why:
///  A substitution for a non-text byte can name a different directory.
///  The reason quotes the path with its original bytes escaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = new TextDecoder('utf-8', { fatal: true }).decode(resolved);
/// ```
fn store_path_text(resolved: &std::path::Path) -> Result<&str, String> {
    return match resolved.to_str() {
        Some(path) => Ok(path),
        None => Err(format!(
            "the resolved pnpm store at {resolved:?} has a path the Sanoid comparison cannot read as UTF-8"
        )),
    };
}

#[cfg(test)]
#[path = "the_sanoid_coverage_read_tests.rs"]
mod tests;
