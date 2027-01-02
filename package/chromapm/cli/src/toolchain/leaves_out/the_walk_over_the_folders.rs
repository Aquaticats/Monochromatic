//! What:
//! Reads only the folders a tracked package or configuration file says output may stand in.
//! Why:
//! Every tracked package names its output folders without opening source folders,
//! and the return value must stay the same as the full walk's for those folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const candidates = candidatesOf(state.tracked);
//! for (const candidate of candidates) process(candidate);
//! ```

/// Imports `BTreeMap` and `BTreeSet` for candidate and package sets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports `OsStrExt` for turning candidate bytes into a path.
use std::os::unix::ffi::OsStrExt as _;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the run state.
use super::LeavesOut;
/// Imports the protection check.
use super::is_protected;
/// Imports the file and path helpers the walk uses.
use super::shared::{
    ListedEntry,
    file_name_bytes,
    holds_git_marker,
    join_relative,
    listed_entries,
    matches_cache_rule,
    parent_bytes,
    path_of,
};
/// Imports the file resolver for configuration targets.
use super::the_files_the_answer_reads::resolve_relative_folder;
/// Imports the Cargo profile names and scans.
use super::the_cargo_leave_outs::{
    PROFILE_LOCKS,
    is_profile,
    nearest_manifest_folder,
    scan_profile,
    scan_target,
};

/// What:
/// How one candidate path is read.
/// Why:
/// A cache is emitted whole,
/// a target keeps its filtered parts,
/// and an output folder is scanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kind = 'cache' | 'target' | 'output';
/// ```
#[derive(Clone, Copy)]
enum CandidateKind {
    /// A cache or store folder,
    /// named whole unless it is a Cargo profile.
    Cache,
    /// A Cargo target folder,
    /// named whole or through its smoke scan.
    Target,
    /// An output folder whose subfolders may hold caches or targets.
    Output,
}

/// What:
/// The output slots beside a package or tool configuration file.
/// Why:
/// One marker folder probes these names without opening the folder itself.
const CACHE_PROBES: [&[u8]; 5] = [b".pnpm-store", b".gradle", b".kotlin", b".zig-cache", b".cache"];

/// What:
/// Whether a tracked file name marks a package or build configuration folder.
/// Why:
/// Those folders are where a package manager puts its output.
fn is_output_marker(name: &[u8]) -> bool {
    if matches!(
        name,
        b"package.json"
            | b"Cargo.toml"
            | b"Cargo.lock"
            | b"build.gradle"
            | b"build.gradle.kts"
            | b"settings.gradle"
            | b"settings.gradle.kts"
            | b"gradle.properties"
            | b"build.zig"
            | b"build.zig.zon"
            | b"pnpm-workspace.yaml"
            | b".npmrc"
            | b"yarn.lock"
            | b"pnpm-lock.yaml"
            | b"package-lock.json"
            | b"bun.lock"
    ) {
        return true;
    }
    return name.starts_with(b"tsconfig") && name.ends_with(b".json");
}

/// What:
/// Whether a folder exists as a real folder,
/// not a symbolic link.
/// Why:
/// The old walk never entered a linked folder.
fn is_real_folder(path: &Path) -> bool {
    return std::fs::symlink_metadata(path)
        .is_ok_and(|facts| return facts.is_dir());
}

/// What:
/// Whether a folder holds a `.git` marker.
/// Why:
/// A nested checkout belongs to the wrapper and is never named.
fn git_marker_present(folder: &Path) -> bool {
    return std::fs::symlink_metadata(folder.join(".git")).is_ok();
}

/// What:
/// Whether a folder holds a regular Cargo profile lock file.
/// Why:
/// A cache holding a profile lock is filtered through its profile entries.
fn profile_lock_present(folder: &Path) -> bool {
    for name in PROFILE_LOCKS {
        let path: PathBuf = folder.join(std::ffi::OsStr::from_bytes(name));
        if std::fs::symlink_metadata(path.as_path())
            .is_ok_and(|facts| return facts.is_file())
        {
            return true;
        }
    }
    return false;
}

/// What:
/// Adds one candidate unless another rule already named the path.
/// Why:
/// Each path is read once with the strongest kind.
fn add_candidate(
    candidates: &mut BTreeMap<Vec<u8>, CandidateKind>,
    relative: &[u8],
    kind: CandidateKind,
) {
    if is_protected_empty(relative) {
        return;
    }
    candidates.entry(relative.to_vec()).or_insert(kind);
}

/// What:
/// Whether a candidate path is empty.
/// Why:
/// The checkout root itself is never a leave-out candidate.
fn is_protected_empty(relative: &[u8]) -> bool {
    return relative.is_empty();
}

/// What:
/// The config-named Cargo target folders from one tracked config file.
/// Why:
/// Cargo lets `.cargo/config.toml` name a target or build folder elsewhere.
fn configured_cargo_folders(
    root: &Path,
    relative: &[u8],
) -> Vec<Vec<u8>> {
    let full: PathBuf = path_of(root, relative);
    let Ok(text) = std::fs::read_to_string(full.as_path()) else {
        return Vec::new();
    };
    let Ok(document) = text.parse::<toml::Table>() else {
        return Vec::new();
    };
    let base: Vec<u8> = parent_bytes(parent_bytes(relative)).to_vec();
    let mut found: Vec<Vec<u8>> = Vec::new();
    for key in ["target-dir", "build-dir"] {
        let Some(value) = document
            .get("build")
            .and_then(toml::Value::as_table)
            .and_then(|table| return table.get(key))
            .and_then(toml::Value::as_str)
        else {
            continue;
        };
        let declared: &str = value.strip_prefix("{workspace-root}/").unwrap_or(value);
        if let Some(resolved) = resolve_relative_folder(base.as_slice(), declared) {
            found.push(resolved);
        }
    }
    return found;
}

/// What:
/// Collects every candidate path from the tracked paths and checkout root.
/// Why:
/// The tracked list names every package and configuration without opening a source folder.
fn candidates_of(state: &LeavesOut) -> BTreeMap<Vec<u8>, CandidateKind> {
    let mut candidates: BTreeMap<Vec<u8>, CandidateKind> = BTreeMap::new();
    for name in CACHE_PROBES {
        if name == b".cache" {
            add_candidate(&mut candidates, b".cache", CandidateKind::Output);
        } else {
            add_candidate(&mut candidates, name, CandidateKind::Cache);
        }
    }
    add_candidate(&mut candidates, b"node_modules", CandidateKind::Output);
    let mut marker_folders: BTreeSet<Vec<u8>> = BTreeSet::new();
    for relative in &state.tracked {
        let name: &[u8] = file_name_bytes(relative.as_slice());
        let folder: &[u8] = parent_bytes(relative.as_slice());
        if name == b"config.toml" || name == b"config" {
            if file_name_bytes(folder) == b".cargo" {
                for configured in configured_cargo_folders(state.root.as_path(), relative.as_slice())
                {
                    let kind: CandidateKind = if file_name_bytes(configured.as_slice()) == b"target"
                    {
                        CandidateKind::Target
                    } else {
                        CandidateKind::Output
                    };
                    add_candidate(&mut candidates, configured.as_slice(), kind);
                }
            }
        }
        if is_output_marker(name) {
            marker_folders.insert(folder.to_vec());
        }
    }
    for folder in &marker_folders {
        for name in CACHE_PROBES {
            if name == b".cache" && folder.is_empty() {
                continue;
            }
            add_candidate(
                &mut candidates,
                join_relative(folder.as_slice(), name).as_slice(),
                CandidateKind::Cache,
            );
        }
        add_candidate(
            &mut candidates,
            join_relative(folder.as_slice(), b"node_modules").as_slice(),
            CandidateKind::Output,
        );
        let mut has_cargo: bool = false;
        let mut has_gradle: bool = false;
        for relative in &state.tracked {
            if parent_bytes(relative.as_slice()) != folder.as_slice() {
                continue;
            }
            let name: &[u8] = file_name_bytes(relative.as_slice());
            if name == b"Cargo.toml" || name == b"Cargo.lock" {
                has_cargo = true;
            }
            if name == b"build.gradle"
                || name == b"build.gradle.kts"
                || name == b"settings.gradle"
                || name == b"settings.gradle.kts"
                || name == b"gradle.properties"
            {
                has_gradle = true;
            }
        }
        if has_cargo {
            add_candidate(
                &mut candidates,
                join_relative(folder.as_slice(), b"target").as_slice(),
                CandidateKind::Target,
            );
        }
        if has_gradle {
            add_candidate(
                &mut candidates,
                join_relative(folder.as_slice(), b"build").as_slice(),
                CandidateKind::Output,
            );
        }
    }
    return candidates;
}

/// What:
/// Names one cache folder under its rules.
/// Why:
/// A profile lock inside a cache is filtered,
/// while a plain cache is named whole.
fn process_cache(
    state: &LeavesOut,
    relative: &[u8],
    found: &mut BTreeSet<Vec<u8>>,
) {
    let full: PathBuf = path_of(state.root.as_path(), relative);
    if git_marker_present(full.as_path()) {
        return;
    }
    if profile_lock_present(full.as_path()) {
        if state.whole_build_folders
            && nearest_manifest_folder(state, relative).is_some()
            && !is_protected(state, relative)
        {
            super::emit(state, found, relative);
            return;
        }
        let Ok(entries) = listed_entries(full.as_path()) else {
            return;
        };
        if holds_git_marker(entries.as_slice()) {
            return;
        }
        for candidate in scan_profile(state, relative, entries.as_slice()) {
            super::emit(state, found, candidate.as_slice());
        }
        return;
    }
    super::emit(state, found, relative);
}

/// What:
/// Names one Cargo target folder under its rules.
/// Why:
/// The whole-folder flag can name the target itself,
/// otherwise its filtered parts are named.
fn process_target(
    state: &LeavesOut,
    relative: &[u8],
    found: &mut BTreeSet<Vec<u8>>,
) {
    let full: PathBuf = path_of(state.root.as_path(), relative);
    if git_marker_present(full.as_path()) {
        return;
    }
    if state.whole_build_folders
        && nearest_manifest_folder(state, relative).is_some()
        && !is_protected(state, relative)
    {
        super::emit(state, found, relative);
        return;
    }
    let Ok(entries) = listed_entries(full.as_path()) else {
        return;
    };
    if holds_git_marker(entries.as_slice()) {
        return;
    }
    for candidate in scan_target(state, relative, entries.as_slice()) {
        super::emit(state, found, candidate.as_slice());
    }
}

/// What:
/// Names one folder that holds a Cargo profile lock.
/// Why:
/// The whole-folder flag names the profile folder,
/// otherwise its filtered parts are named.
fn process_profile(
    state: &LeavesOut,
    relative: &[u8],
    entries: &[ListedEntry],
    found: &mut BTreeSet<Vec<u8>>,
) {
    if state.whole_build_folders
        && nearest_manifest_folder(state, relative).is_some()
        && !is_protected(state, relative)
    {
        super::emit(state, found, relative);
        return;
    }
    for candidate in scan_profile(state, relative, entries) {
        super::emit(state, found, candidate.as_slice());
    }
}

/// What:
/// Scans one output folder and everything inside it for caches,
/// targets and profiles.
/// Why:
/// Everything inside an output folder is a place a package manager may write.
fn process_output(
    state: &LeavesOut,
    relative: &[u8],
    found: &mut BTreeSet<Vec<u8>>,
) {
    let mut pending: Vec<Vec<u8>> = vec![relative.to_vec()];
    while let Some(current) = pending.pop() {
        let full: PathBuf = path_of(state.root.as_path(), current.as_slice());
        let Ok(entries) = listed_entries(full.as_path()) else {
            continue;
        };
        if holds_git_marker(entries.as_slice()) {
            continue;
        }
        if is_profile(entries.as_slice()) {
            process_profile(state, current.as_slice(), entries.as_slice(), found);
            continue;
        }
        for entry in entries {
            if !entry.is_dir {
                continue;
            }
            let child: Vec<u8> =
                join_relative(current.as_slice(), entry.name.as_slice());
            if matches_cache_rule(child.as_slice()) {
                process_cache(state, child.as_slice(), found);
            } else if entry.name == b"target" {
                process_target(state, child.as_slice(), found);
            } else {
                pending.push(child);
            }
        }
    }
}

/// What:
/// Runs every candidate read and fills the leave-out paths.
/// Why:
/// The command looks only where the tracked packages and configuration files stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walk(state: LeavesOut, found: Set<Uint8Array>): void
/// ```
pub(super) fn walk(
    state: &LeavesOut,
    found: &mut BTreeSet<Vec<u8>>,
) -> Result<(), String> {
    let candidates: BTreeMap<Vec<u8>, CandidateKind> = candidates_of(state);
    for (relative, kind) in candidates {
        let full: PathBuf = path_of(state.root.as_path(), relative.as_slice());
        if !is_real_folder(full.as_path()) {
            continue;
        }
        match kind {
            CandidateKind::Cache => process_cache(state, relative.as_slice(), found),
            CandidateKind::Target => process_target(state, relative.as_slice(), found),
            CandidateKind::Output => process_output(state, relative.as_slice(), found),
        }
    }
    return Ok(());
}
