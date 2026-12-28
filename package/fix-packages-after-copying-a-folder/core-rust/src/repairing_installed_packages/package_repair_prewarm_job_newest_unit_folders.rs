//! What:
//!  The unit folders of a source build directory that a filling leaves out:
//!  the older results of the same unit that stand beside its newest one,
//!  and the folders whose package or package version the current lock no longer names.
//! Why:
//!  A unit's key is its profile folder,
//!  package,
//!  version,
//!  role and the fingerprint fields
//!  target,
//!  profile (which holds the compile mode),
//!  features,
//!  declared_features,
//!  compile_kind and path.
//!  Two folders of one key are the same unit;
//!  an older one is left out only when rustc,
//!  deps,
//!  config or rustflags
//!  differs from the newest one.
//!  Folders whose fingerprint JSON is missing,
//!  unreadable or lacks a field are copied.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stale = staleUnitFolders(source, localPackages, lock);
//! const offRuntime = await staleUnitFoldersWithinTheBudget(source, localPackages, lock);
//! ```

/// Import the lock's package names and name-version pairs.
use crate::repairing_installed_packages::package_repair_prewarm_job_lock_packages::LockPackages;
/// Import the log tag the filling's lines carry.
use crate::repairing_installed_packages::package_repair_prewarm_job_names::TAG;
/// Import the fingerprint reader and the comparison that makes an older result unusable.
use crate::repairing_installed_packages::package_repair_prewarm_job_unit_fingerprint::{
    UnitFingerprint,
    read_unit_fingerprint,
    unusable_beside_newest,
};
/// Import the count of open files that every clone and scan of this process shares.
use crate::repairing_installed_packages::package_repair_tree_clone_open_files::hold_open_file_room;
/// Import the runner that puts long file work off the runtime.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn;
/// Import the map each unit's candidate folders are remembered in.
use std::collections::BTreeMap;
/// Import the sorted set of paths the filter answers with.
use std::collections::BTreeSet;
/// Import `Read` for the bounded read of a dep-info file.
use std::io::Read as _;
/// Import the borrowed and owned paths read here.
use std::path::{
    Path,
    PathBuf,
};
/// Import the modified time of a unit and the epoch fallback.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// The folder of a profile that holds one folder for each package.
const UNITS_BY_PACKAGE: &str = "build";

/// The folder inside a unit that holds Cargo's fingerprint and the dep-info names.
const FINGERPRINT: &str = "fingerprint";

/// The folder inside a unit that holds its outputs and dep-info files.
const OUTPUTS: &str = "out";

/// The files by which Cargo marks a profile folder.
const PROFILE_LOCKS: [&str; 2] = [".cargo-build-lock", ".cargo-lock"];

/// How much of a dep-info file is read to find the package version in its first path.
const DEP_INFO_HEAD: u64 = 4096;

/// Whether `directory` is a profile folder holding Cargo's lock.
fn is_a_profile_folder(directory: &Path) -> bool {
    for name in PROFILE_LOCKS {
        if directory.join(name).is_file() {
            return true;
        }
    }
    return false;
}

/// Every profile folder of the source,
/// relative to it,
/// at the top level and below one target triple.
fn profile_folders(source: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let Ok(top) = std::fs::read_dir(source) else {
        return found;
    };
    for item in top.flatten() {
        let path: PathBuf = item.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = item.file_name().into_string().ok() else {
            continue;
        };
        if is_a_profile_folder(path.as_path()) {
            found.push(PathBuf::from(name));
            continue;
        }
        let Ok(inner) = std::fs::read_dir(path.as_path()) else {
            continue;
        };
        for child in inner.flatten() {
            let child_path: PathBuf = child.path();
            if !child_path.is_dir() || !is_a_profile_folder(child_path.as_path()) {
                continue;
            }
            let Some(child_name) = child.file_name().into_string().ok() else {
                continue;
            };
            found.push(PathBuf::from(name.as_str()).join(child_name));
        }
    }
    found.sort();
    return found;
}

/// The role of one unit folder,
/// from the names in its `fingerprint` folder.
fn unit_role(hash_directory: &Path) -> String {
    let mut roles: BTreeSet<String> = BTreeSet::new();
    let Ok(listing) = std::fs::read_dir(hash_directory.join(FINGERPRINT)) else {
        return String::from("unit");
    };
    for item in listing.flatten() {
        let Some(name) = item.file_name().into_string().ok() else {
            continue;
        };
        if name.ends_with(".json") || name.ends_with(".timestamp") {
            continue;
        }
        let without_dep: &str = name.strip_prefix("dep-").unwrap_or(name.as_str());
        let without_output: &str = without_dep.strip_prefix("output-").unwrap_or(without_dep);
        roles.insert(String::from(without_output));
    }
    if roles.is_empty() {
        return String::from("unit");
    }
    return roles.into_iter().collect::<Vec<String>>().join("+");
}

/// The package version a unit folder was built from,
/// from a dep-info file's source path.
fn version_of_a_unit(
    hash_directory: &Path,
    package: &str,
) -> Option<String> {
    let listing = std::fs::read_dir(hash_directory.join(OUTPUTS)).ok()?;
    let prefix: String = format!("{package}-");
    for item in listing.flatten() {
        let path: PathBuf = item.path();
        if path.extension().and_then(std::ffi::OsStr::to_str) != Some("d") {
            continue;
        }
        let Ok(file) = std::fs::File::open(path.as_path()) else {
            continue;
        };
        let mut head: String = String::new();
        let mut bounded = file.take(DEP_INFO_HEAD);
        if bounded.read_to_string(&mut head).is_err() {
            continue;
        }
        let first_line: &str = head.lines().next().unwrap_or("");
        let Some((_, sources)) = first_line.split_once(':') else {
            continue;
        };
        for token in sources.split_whitespace() {
            for component in token.split('/') {
                let Some(rest) = component.strip_prefix(prefix.as_str()) else {
                    continue;
                };
                let starts_numeric: bool = rest
                    .chars()
                    .next()
                    .is_some_and(|c| return c.is_ascii_digit());
                if starts_numeric {
                    return Some(String::from(rest));
                }
            }
        }
    }
    return None;
}

/// The newest time anything in a unit folder's fingerprint was written.
fn newest_time_of_a_unit(hash_directory: &Path) -> SystemTime {
    let mut newest: SystemTime = std::fs::metadata(hash_directory)
        .and_then(|meta| return meta.modified())
        .unwrap_or(UNIX_EPOCH);
    let Ok(listing) = std::fs::read_dir(hash_directory.join(FINGERPRINT)) else {
        return newest;
    };
    for item in listing.flatten() {
        if let Ok(time) = item.metadata().and_then(|meta| return meta.modified())
            && time > newest
        {
            newest = time;
        }
    }
    return newest;
}

/// One candidate folder of a unit under one identity key.
struct Candidate {
    /// The path relative to the source build directory.
    relative: PathBuf,
    /// When its fingerprint was last written.
    time: SystemTime,
    /// Its fingerprint fields.
    fingerprint: UnitFingerprint,
}

/// What:
///  The relative paths of unit folders that stand beside a newer result of the same unit with changed
///  rustc,
///  deps,
///  config or rustflags,
///  or whose package or version the current lock no longer names.
/// Why:
///  A filling passes this set to its clone filter,
///  so a build in the new worktree still finds every unit it can use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function staleUnitFolders(source, localPackages, lock): Set<string>;
/// ```
pub fn stale_unit_folders(
    source: &Path,
    local_packages: &BTreeSet<String>,
    lock: &LockPackages,
) -> BTreeSet<PathBuf> {
    let mut stale: BTreeSet<PathBuf> = BTreeSet::new();
    let mut units: BTreeMap<(PathBuf, String, String, String, String), Vec<Candidate>> =
        BTreeMap::new();
    for profile in profile_folders(source) {
        let build_relative: PathBuf = profile.join(UNITS_BY_PACKAGE);
        let Ok(packages) = std::fs::read_dir(source.join(&build_relative)) else {
            continue;
        };
        for package_item in packages.flatten() {
            let package_path: PathBuf = package_item.path();
            if !package_path.is_dir() {
                continue;
            }
            let Some(package) = package_item.file_name().into_string().ok() else {
                continue;
            };
            if local_packages.contains(&package) {
                continue;
            }
            if lock.has_lock && !lock.names.contains(&package) {
                continue;
            }
            let Ok(hashes) = std::fs::read_dir(package_path.as_path()) else {
                continue;
            };
            for hash_item in hashes.flatten() {
                let hash_path: PathBuf = hash_item.path();
                if !hash_path.is_dir() {
                    continue;
                }
                let Some(hash) = hash_item.file_name().into_string().ok() else {
                    continue;
                };
                let relative: PathBuf = build_relative.join(&package).join(&hash);
                let version: Option<String> = version_of_a_unit(hash_path.as_path(), &package);
                if lock.has_lock
                    && let Some(found) = version.as_ref()
                {
                    let pair: String = format!("{package}\0{found}");
                    if !lock.versions.contains(&pair) {
                        stale.insert(relative);
                        continue;
                    }
                }
                let role: String = unit_role(hash_path.as_path());
                let Some(fingerprint) = read_unit_fingerprint(hash_path.as_path(), role.as_str())
                else {
                    // A missing, unreadable or incomplete fingerprint copies the folder rather than guessing.
                    continue;
                };
                let key: (PathBuf, String, String, String, String) = (
                    profile.clone(),
                    package.clone(),
                    version.unwrap_or_default(),
                    role,
                    fingerprint.identity.clone(),
                );
                units.entry(key).or_default().push(Candidate {
                    relative,
                    time: newest_time_of_a_unit(hash_path.as_path()),
                    fingerprint,
                });
            }
        }
    }
    for candidates in units.into_values() {
        if candidates.len() < 2 {
            continue;
        }
        let mut newest_index: usize = 0;
        for index in 1..candidates.len() {
            let newer: bool = (candidates[index].time, candidates[index].relative.as_path())
                > (
                    candidates[newest_index].time,
                    candidates[newest_index].relative.as_path(),
                );
            if newer {
                newest_index = index;
            }
        }
        for (index, candidate) in candidates.iter().enumerate() {
            if index == newest_index {
                continue;
            }
            if unusable_beside_newest(
                &candidate.fingerprint,
                &candidates[newest_index].fingerprint,
            ) {
                stale.insert(candidate.relative.clone());
            }
        }
    }
    return stale;
}

/// The state one stale-unit scan owns when it runs as a job of the blocking pool.
type StaleUnitScan = (PathBuf, BTreeSet<String>, LockPackages);

/// The most descriptors one scan holds at once:
/// the listing of the packages,
/// the listing of one package's units,
/// and the listing or the file read inside one unit.
const DESCRIPTORS_OF_A_SCAN: usize = 3;

/// The job of the blocking pool that scans one source build directory's unit folders.
fn scan_stale_units_in_a_job(state: StaleUnitScan) -> BTreeSet<PathBuf> {
    let (source, local_packages, lock) = state;
    // What: the scan takes its share of the process's open files first, and waits while others hold them all.
    // Why:  several worktrees are filled at once, and a service out of open files loses other work.
    // In TS: `await using _room = await holdOpenFileRoom(3)`
    let _room = hold_open_file_room(DESCRIPTORS_OF_A_SCAN);
    return stale_unit_folders(source.as_path(), &local_packages, &lock);
}

/// What:
///  `stale_unit_folders` awaited off the runtime as a job of the process's blocking pool.
/// Why:
///  It opens Cargo's fingerprint files for every unit folder,
///  and that long file work must not run on the task that polls the repair's waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stale = await staleUnitFoldersWithinTheBudget(source, localPackages, lock);
/// ```
pub async fn stale_unit_folders_within_the_budget(
    source: &Path,
    local_packages: &BTreeSet<String>,
    lock: &LockPackages,
) -> BTreeSet<PathBuf> {
    let state: StaleUnitScan = (source.to_path_buf(), local_packages.clone(), lock.clone());
    return match run_a_job_or_in_turn(state, scan_stale_units_in_a_job).await {
        Ok(found) => found,
        Err(refused) => {
            tracing::debug!(
                tag = TAG,
                message = format!(
                    "{}: the unit folders could not be scanned off the runtime ({refused}), so more is copied",
                    source.display()
                )
                .as_str(),
            );
            BTreeSet::new()
        }
    };
}

/// The controls of which unit folders are kept.
#[cfg(test)]
#[path = "package_repair_prewarm_job_newest_unit_folders_tests.rs"]
mod tests;
