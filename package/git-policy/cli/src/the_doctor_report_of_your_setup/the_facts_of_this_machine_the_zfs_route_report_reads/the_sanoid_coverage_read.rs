//! What:
//!  Compare the machine's Sanoid file with its measured pool and the filesystem holding the package store folders chromapm names.
//! Why:
//!  A snapshot rule covers a dataset by name.
//!  A different filesystem mounted inside home or a store reached through a link can put the files outside that rule.
//!  Only a complete walk and a matching mount can establish coverage.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const report = theSanoidCoverageRead(places, checkout, mountTable, inventory.tree);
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
/// Where a command starts,
/// so the question runs in that directory rather than reading the process's.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
/// The one chromapm cache-folder question and its answer reader.
use crate::waits_logs_names_and_checksums_used_everywhere::asking_chromapm_for_cache_folders::cache_folder_question::{
    CacheFolder,
    cache_folders,
};
/// `OsStr` is borrowed operating-system text and `OsString` owns it;
/// both keep bytes that are no UTF-8.
use std::ffi::{
    OsStr,
    OsString,
};
/// The borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Read the configuration and compare it with the inventory gathered for this report.
/// Why:
///  An absent file and an unreadable pool need different repairs.
///  Neither warrants a correction based on a guessed dataset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = theSanoidCoverageRead(places, checkout, mounts, tree);
/// ```
pub(crate) fn the_sanoid_coverage_read(
    places: &TheRoutePlaces,
    folder: &Path,
    mounts: &[MountFacts],
    tree: Result<MeasuredTree, String>,
) -> SanoidReport {
    // What:     the start directory the question's program runs in, read once from this process.
    // Why:      The command's entry may have started elsewhere, and no caller moves the process directory.
    let start_directory: Result<PathBuf, String> =
        StartDirectory::read_from_the_process().into_outcome();
    // What:     the search path this process inherited, which names the chromapm program.
    // Why:      The doctor asks the same question a person's shell would ask.
    let search_path: Option<OsString> = std::env::var_os("PATH");
    return the_sanoid_coverage_read_with(
        places,
        folder,
        mounts,
        tree,
        search_path.as_deref(),
        &start_directory,
    );
}

/// What:
///  Read the coverage with an explicit start directory and search path.
/// Why:
///  A control hands in its own stand-in chromapm and fixture directory without changing this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = theSanoidCoverageReadWith(places, checkout, mounts, tree, searchPath, start);
/// ```
fn the_sanoid_coverage_read_with(
    places: &TheRoutePlaces,
    folder: &Path,
    mounts: &[MountFacts],
    tree: Result<MeasuredTree, String>,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> SanoidReport {
    return match the_coverage_facts(places, folder, mounts, tree, search_path, start_directory) {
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
/// const facts = theCoverageFacts(places, checkout, mounts, tree, searchPath, start);
/// ```
///
/// # Errors
/// A missing file,
/// incomplete inventory or unproved placement of the store.
fn the_coverage_facts(
    places: &TheRoutePlaces,
    folder: &Path,
    mounts: &[MountFacts],
    inventory: Result<MeasuredTree, String>,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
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
    let store_path: String =
        the_verified_store(places, folder, mounts, &tree, search_path, start_directory)?;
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
/// const path = theVerifiedStore(places, checkout, mounts, tree, searchPath, start);
/// ```
///
/// # Errors
/// An absent or unreadable store,
/// a path the comparison cannot represent,
/// or a disagreement between the tree and the caller's mount table.
fn the_verified_store(
    places: &TheRoutePlaces,
    folder: &Path,
    mounts: &[MountFacts],
    tree: &MeasuredTree,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> Result<String, String> {
    match places.home.as_deref() {
        Some(home) if home.is_absolute() => {}
        _ => {
            return Err(String::from(
                "the environment names no absolute home, so the package store coverage was not checked",
            ));
        }
    }
    let store: PathBuf = package_store_folder(folder, search_path, start_directory)?;
    let resolved: PathBuf = match store.canonicalize() {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(format!(
                "the package store at {} could not be resolved ({error})",
                store.display()
            ));
        }
    };
    let path: &str = store_path_text(&resolved)?;
    if !resolved.is_dir() {
        return Err(format!(
            "the package store at {path} is not a readable directory"
        ));
    }
    let Some(mount) = mount_holding(mounts, &resolved) else {
        return Err(format!(
            "the caller's mount table names no filesystem holding the package store at {path}"
        ));
    };
    if mount.filesystem_type != ZFS_FILE_SYSTEM_TYPE {
        return Err(format!(
            "the package store at {path} is on {}, so no ZFS dataset holding it was verified",
            mount.filesystem_type
        ));
    }
    if tree.holding_dataset(path) != Some(mount.source.as_str()) {
        return Err(format!(
            "the measured mountpoints do not establish that {} holds the package store at {path} as the caller's mount table reports",
            mount.source
        ));
    }
    return Ok(String::from(path));
}

/// What:
///  The package store folder chromapm names for this folder and environment.
/// Why:
///  Chromapm owns every package manager's store paths,
///  so the doctor spells none itself and one plain reason is returned when chromapm cannot answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const store = packageStoreFolder(folder, searchPath, start);
/// ```
///
/// # Errors
/// Chromapm could not be found,
/// refused the question,
/// answered a shape this reader refuses,
/// or named no single store folder.
fn package_store_folder(
    folder: &Path,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> Result<PathBuf, String> {
    let folders: Vec<CacheFolder> = match cache_folders(folder, search_path, start_directory) {
        Ok(found) => found,
        Err(reason) => {
            return Err(format!(
                "{reason}; the package store coverage was not checked"
            ));
        }
    };
    let mut stores: Vec<PathBuf> = Vec::new();
    for named in folders {
        if named.kind == "store" {
            stores.push(named.path);
        }
    }
    return match stores.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err(String::from(
            "chromapm cache-folders named no package store folder, so the package store coverage was not checked",
        )),
        _ => Err(String::from(
            "chromapm cache-folders named more than one package store folder, so the package store coverage was not checked",
        )),
    };
}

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
            "the resolved package store at {resolved:?} has a path the Sanoid comparison cannot read as UTF-8"
        )),
    };
}

#[cfg(test)]
#[path = "the_sanoid_coverage_read_tests.rs"]
mod tests;
