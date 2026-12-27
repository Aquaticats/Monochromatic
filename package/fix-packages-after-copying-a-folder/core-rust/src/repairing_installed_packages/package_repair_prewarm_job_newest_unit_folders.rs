//! What:
//!  The unit folders of a source build directory that a filling keeps:
//!  for every profile and package,
//!  the newest result of each unit the current lock and sources can still use,
//!  and the relative paths of the older ones beside it.
//! Why:
//!  A source build directory accumulates a new folder for every changed
//!  feature set,
//!  dependency graph or package version,
//!  and only the newest folder of a unit can be reused by a new worktree.
//!  Cargo writes each unit as `<profile>/build/<package>/<hash>/` in the new layout,
//!  with its `fingerprint` folder inside;
//!  the filter already reads those names,
//!  and this file decides which of the hash folders under one package and unit kind
//!  is the one to copy.
//!  It leaves out every folder whose package is missing from the worktree's `Cargo.lock`
//!  and every folder whose package version the lock no longer names,
//!  and when several results of one unit remain it keeps the newest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stale = staleUnitFolders(source, localPackages, lock);
//! ```

/// Import the lock's package names and name-version pairs.
use crate::repairing_installed_packages::package_repair_prewarm_job_lock_packages::LockPackages;
/// Import the map the newest result of each unit is remembered in.
use std::collections::BTreeMap;
/// Import the sorted set of names and paths the filter answers with.
use std::collections::BTreeSet;
/// Import `Read` for the bounded read of a dep-info file.
use std::io::Read as _;
/// Import the owned name of a profile and the borrowed paths read here.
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

/// What:
///  Whether `directory` is a profile folder holding Cargo's lock.
/// Why:
///  The filter judges a unit only inside such a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isProfile = (directory) => ['.cargo-build-lock', '.cargo-lock'].some((name) => existsSync(join(directory, name)));
/// ```
fn is_a_profile_folder(directory: &Path) -> bool {
    for name in PROFILE_LOCKS {
        if directory.join(name).is_file() {
            return true;
        }
    }
    return false;
}

/// What:
///  Every profile folder of the source,
///  relative to it,
///  at the top level and below one target triple folder.
/// Why:
///  Cargo writes a profile at `debug` and below a build's target triple as `<triple>/debug`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileFolders(source: string): string[];
/// ```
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

/// What:
///  The role of one unit folder,
///  from the names in its `fingerprint` folder:
///  a library,
///  a build script's compile,
///  or a build script's run.
/// Why:
///  One package has one result per role in a profile at once,
///  so choosing the newest folder by package alone would drop a role a build still uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitRole = (folder) => readdirSync(join(folder, 'fingerprint')).filter((n) => !n.endsWith('.json') && !n.endsWith('.timestamp')).map((n) => n.replace(/^(dep-|output-)/, '')).sort().join('+');
/// ```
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

/// What:
///  The package version a unit folder was built from,
///  read from the source path in a dep-info file of its `out` folder.
/// Why:
///  The lock names both package and version,
///  and a lock may name two versions of one crate;
///  keeping the newest folder of one package alone would drop the other version a build still uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versionOf = (folder, pkg) => { const line = firstLineOfFirstDFile(join(folder, 'out')); return new RegExp(`/${pkg}-([0-9][^/]*)/`).exec(line)?.[1]; };
/// ```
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

/// What:
///  The newest time anything in a unit folder's fingerprint was written.
/// Why:
///  Cargo writes the fingerprint and its timestamp last,
///  so the newest of those file times says which result came last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newestTimeOf = (folder) => max(mtimes([folder, ...readdirSync(join(folder, 'fingerprint'))]));
/// ```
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

/// What:
///  The relative paths of the unit folders that stand beside a newer result of the same unit,
///  or whose package or package version the current lock no longer names.
/// Why:
///  A filling passes this set to its clone filter,
///  so only the newest usable result of each unit reaches the new worktree.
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
    let mut newest: BTreeMap<(PathBuf, String, String, String), (SystemTime, PathBuf)> =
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
                let key: (PathBuf, String, String, String) = (
                    profile.clone(),
                    package.clone(),
                    role,
                    version.unwrap_or_default(),
                );
                let time: SystemTime = newest_time_of_a_unit(hash_path.as_path());
                match newest.get(&key) {
                    Some((old_time, old_relative))
                        if (*old_time, old_relative.as_path()) > (time, relative.as_path()) =>
                    {
                        stale.insert(relative);
                    }
                    Some(_) => {
                        let old_relative = newest
                            .insert(key, (time, relative.clone()))
                            .map(|(_, found)| return found);
                        if let Some(old) = old_relative {
                            stale.insert(old);
                        }
                    }
                    None => {
                        newest.insert(key, (time, relative));
                    }
                }
            }
        }
    }
    return stale;
}

/// The controls of which unit folders are kept.
#[cfg(test)]
#[path = "package_repair_prewarm_job_newest_unit_folders_tests.rs"]
mod tests;
