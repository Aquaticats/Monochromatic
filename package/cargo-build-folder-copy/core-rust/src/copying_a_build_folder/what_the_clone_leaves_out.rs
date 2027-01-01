//! What:
//!  Which folders of a source build directory the clone of a filling leaves out before it clones them:
//!  every `incremental` folder of a profile,
//!  and every package folder (`<profile>/build/<package>`) of a local package,
//!  which is a member of the workspace or a package it uses by path.
//! Why:
//!  A new worktree has another path,
//!  and a unit of a local package carries the path in its hash (or is older than the fresh checkout's files),
//!  so no build there uses a copy of it.
//!  Every file cloned costs the pool one entry and every one the clean removes another,
//!  and on 2026-12-24 the largest workspace cloned 1,821,483 blocks of which 20,807 were registry libraries
//!  (`doc/decision/cargo-build-dir-host-cache.md`,
//!  "Amendment:
//!  a filling leaves out what a new worktree cannot use").
//!
//!  Cargo's own clean stays the last word.
//!  The filter only leaves out what it surely knows by name:
//!  a folder is judged only inside a folder that holds Cargo's lock of a profile,
//!  and `cargo clean --package` still runs on the copy.
//!  When Cargo lays the directory out another way,
//!  nothing matches,
//!  more is cloned,
//!  and the published copy is still right.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const leftOut = await whatTheCloneLeavesOut(cargo, root, members, limits);
//! if (leftOut.leavesOut(source, relativeDirectory)) continue;
//! ```

/// Import the choice of the newest usable unit folder for every profile and package.
use crate::copying_a_build_folder::newest_unit_folders::stale_unit_folders_within_the_budget;
/// Import the reading of the worktree's lock and the names and versions it lists.
use crate::copying_a_build_folder::packages_in_the_lock::{
    LockPackages,
    packages_in_lock,
};
/// Import the log tag the filling's lines carry.
use crate::copying_a_build_folder::the_names_a_filling_works_in::TAG;
/// Import the command,
/// the bounds of one tool and the runner the caller hands in.
use crate::copying_a_build_folder::tool_command_and_its_end::{
    RunTool,
    ToolCommand,
    ToolLimits,
};
/// Import the end of a run and the run itself.
use crate::copying_a_build_folder::tool_command_and_its_end::{
    ToolEnd,
    ToolRun,
};
/// What:
///  `BTreeSet` is a sorted set from the standard library,
///  the sibling of `HashSet`,
///  which is unordered.
/// Why:
///  The names are only asked "is this one of them",
///  and a sorted set prints the same way every time in a log line and a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names: Set<string> = new Set();
/// ```
use std::collections::BTreeSet;
/// Import the owned argument a command is started with.
use std::ffi::OsString;
/// Import native paths.
use std::path::{
    Path,
    PathBuf,
};

/// The folder of a profile that holds the compiler's incremental state,
/// which is tied to the path of the sources it was made from.
const INCREMENTAL: &str = "incremental";

/// The folder of a profile that holds one folder for each package.
const UNITS_BY_PACKAGE: &str = "build";

/// The files by which Cargo marks a profile folder:
/// the lock it takes while it builds there,
/// under its current name and under the one older releases used.
const PROFILE_LOCKS: [&str; 2] = [".cargo-build-lock", ".cargo-lock"];

/// What:
///  The names and unit folders the clone leaves out beside every `incremental` folder.
/// Why:
///  A value,
///  because the walk runs as a job of the blocking pool,
///  which owns what it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheCloneLeavesOut = { localPackages: Set<string>; packagesInTheLock: Set<string>; hasALock: boolean; staleUnitFolders: Set<string> };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WhatTheCloneLeavesOut {
    /// The names of the local packages,
    /// whose package folders are not cloned.
    pub local_packages: BTreeSet<String>,
    /// The package names the worktree's lock lists,
    /// whose package folders alone the clone may keep.
    pub packages_in_the_lock: BTreeSet<String>,
    /// Whether a lock was read;
    /// without one no package folder is left out by its name.
    pub has_a_lock: bool,
    /// The unit folders that stand beside a newer result of the same unit,
    /// or whose package version the current lock no longer names.
    pub stale_unit_folders: BTreeSet<PathBuf>,
}

/// What:
///  Whether `directory` is a profile folder:
///  it holds Cargo's lock of a profile.
/// Why:
///  Cargo makes profile folders at more than one depth (`debug`,
///  a profile of another name,
///  and each of them again below a target triple),
///  so the lock says it where a depth could not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAProfileFolder = (directory: string) => PROFILE_LOCKS.some((name) => isFile(join(directory, name)));
/// ```
fn is_a_profile_folder(directory: &Path) -> bool {
    // What: `for name in PROFILE_LOCKS` walks the two names; `.join` makes the path; `.is_file()` asks the disk.
    // Why:  either name marks the folder.
    for name in PROFILE_LOCKS {
        if directory.join(name).is_file() {
            return true;
        }
    }
    return false;
}

/// What:
///  `impl WhatTheCloneLeavesOut` answers the walk's one question about a directory.
/// Why:
///  The walk holds this filter as one value and asks it before it lists a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// leavesOut(source: string, relative: string): boolean
/// ```
impl WhatTheCloneLeavesOut {
    /// What:
    ///  Whether the directory at `relative` below `source` is left out of the clone,
    ///  with everything in it.
    ///  `&self` lends this value to read.
    /// Why:
    ///  The walk asks before it lists a directory,
    ///  so nothing below a left-out one is read,
    ///  made or cloned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// leavesOut(source: string, relative: string): boolean
    /// ```
    #[must_use]
    pub fn leaves_out(
        &self,
        source: &Path,
        relative: &Path,
    ) -> bool {
        // What: `let Some(..) = .. else` takes the value out of an optional or runs the `else` block, which returns.
        //       `.to_str()` is the name as text, or nothing when it is not UTF-8.
        // Why:  a name that is no text is none of the names this filter knows.
        let Some(name) = relative.file_name().and_then(std::ffi::OsStr::to_str) else {
            return false;
        };
        // What: the folder the directory stands in, relative to the source; the source itself is the empty path.
        // Why:  both rules are about where the directory stands.
        let Some(parent) = relative.parent() else {
            return false;
        };
        if name == INCREMENTAL && is_a_profile_folder(source.join(parent).as_path()) {
            return true;
        }
        if self.stale_unit_folders.contains(relative) {
            return true;
        }
        if parent.file_name().and_then(std::ffi::OsStr::to_str) != Some(UNITS_BY_PACKAGE) {
            return false;
        }
        let Some(profile) = parent.parent() else {
            return false;
        };
        if !is_a_profile_folder(source.join(profile).as_path()) {
            return false;
        }
        if self.local_packages.contains(name) {
            return true;
        }
        return self.has_a_lock && !self.packages_in_the_lock.contains(name);
    }
}

/// What:
///  The names of the packages a `cargo metadata` answer lists without a `source`,
///  which are the members and the path packages,
///  less every name a package with a source bears too.
///  `Result<BTreeSet<String>, String>` is "the names,
///  or the words for why there are none".
/// Why:
///  A package folder is named by the package's name alone,
///  so a local package that shares its name with a registry library keeps the folder,
///  and the library is not compiled again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathPackageNames(metadata: string): Set<string>; // throws
/// ```
///
/// # Errors
///
/// Text that is not JSON,
/// or that lists no packages.
pub fn path_package_names(metadata: &str) -> Result<BTreeSet<String>, String> {
    // What: `serde_json::Value` is any JSON value, the sibling of parsing into a declared struct.
    // Why:  only two fields of each package are read.
    let parsed: serde_json::Value = match serde_json::from_str(metadata) {
        Ok(value) => value,
        Err(error) => {
            return Err(format!(
                "the output of cargo metadata is not JSON ({error})"
            ));
        }
    };
    let Some(packages) = parsed.get("packages").and_then(serde_json::Value::as_array) else {
        return Err(String::from("cargo metadata names no packages"));
    };
    let mut local: BTreeSet<String> = BTreeSet::new();
    let mut sourced: BTreeSet<String> = BTreeSet::new();
    for package in packages {
        let Some(name) = package.get("name").and_then(serde_json::Value::as_str) else {
            continue;
        };
        // What: a path package carries `"source": null`; every other package carries the text of where it came from.
        // Why:  the name goes into one of two sets, so a name in both can be taken out of the first.
        if package
            .get("source")
            .and_then(serde_json::Value::as_str)
            .is_some()
        {
            sourced.insert(String::from(name));
        } else {
            local.insert(String::from(name));
        }
    }
    // What: `.difference` gives the names in `local` that are not in `sourced`; `.cloned().collect()` copies them
    //       into a new set.
    // Why:  see the top of this function.
    return Ok(local.difference(&sourced).cloned().collect());
}

/// What:
///  Ask Cargo which packages of the new worktree's workspace are local,
///  and answer what the clone leaves out:
///  the members the record names,
///  and the path packages this answer adds.
/// Why:
///  The add records only the members and may not wait longer,
///  so the service asks.
///  `--locked` and `--offline` keep the question from writing the person's lock or reaching a network,
///  so it fails where the lock is stale or a manifest is not on the disk;
///  then only the members are left out,
///  and the filling goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function whatTheCloneLeavesOut(cargo, root, members, limits, source): Promise<WhatTheCloneLeavesOut>;
/// ```
pub(super) fn what_the_clone_leaves_out(
    cargo: &Path,
    root: &Path,
    members: &[String],
    limits: ToolLimits,
    run_tool: RunTool,
    source: &Path,
) -> WhatTheCloneLeavesOut {
    let arguments: Vec<OsString> = ["metadata", "--offline", "--locked", "--format-version", "1"]
        .iter()
        .map(OsString::from)
        .collect();
    let command: ToolCommand = ToolCommand {
        arguments,
        directory: PathBuf::from(root),
        set: Vec::new(),
    };
    let run: ToolRun = (run_tool)(cargo, &command, limits);
    // What: `match` over how the run ended, with a guard: output is used only when it was taken whole.
    // Why:  a cut answer would name some path packages and not others, and is not worth telling apart.
    let asked: Result<BTreeSet<String>, String> = match run.end {
        ToolEnd::Succeeded if run.notes.is_empty() => {
            path_package_names(String::from_utf8_lossy(run.stdout.as_slice()).as_ref())
        }
        ToolEnd::Succeeded => Err(run.notes.join("; ")),
        ToolEnd::Failed(reason) => Err(reason),
        ToolEnd::TimedOut => Err(String::from("it showed no sign of work and was stopped")),
        ToolEnd::CeilingReached(_) => Err(String::from("it ran too long and was stopped")),
    };
    // What: `.iter().cloned().collect()` copies the record's member names into a set.
    // Why:  the members are left out whatever the question answered, because the clean removes them anyway.
    let mut local_packages: BTreeSet<String> = members.iter().cloned().collect();
    match asked {
        Ok(found) => local_packages.extend(found),
        Err(reason) => tracing::debug!(
            tag = TAG,
            message = format!(
                "{}: cargo did not say which packages are used by path ({reason}), so only the members are left out of the clone",
                root.display()
            )
            .as_str(),
        ),
    }
    let lock: LockPackages = std::fs::read_to_string(root.join("Cargo.lock")).map_or_else(
        |_| return LockPackages::default(),
        |text| return packages_in_lock(text.as_str()),
    );
    let stale: BTreeSet<PathBuf> =
        stale_unit_folders_within_the_budget(source, &local_packages, &lock);
    return WhatTheCloneLeavesOut {
        local_packages,
        packages_in_the_lock: lock.names,
        has_a_lock: lock.has_lock,
        stale_unit_folders: stale,
    };
}

/// The controls of which folders and which packages these are.
#[cfg(test)]
#[path = "what_the_clone_leaves_out_tests.rs"]
mod tests;
