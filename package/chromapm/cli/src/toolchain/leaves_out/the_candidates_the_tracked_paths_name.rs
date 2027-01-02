//! What:
//! The candidate paths the tracked paths and checkout root name.
//! Why:
//! Every tracked package or configuration file names where output may stand without opening a source folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const candidates = candidatesOf(state.tracked);
//! ```

/// Imports `BTreeMap` and `BTreeSet` for candidate and marker sets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the run state.
use super::LeavesOut;
/// Imports the file and path helpers the candidates use.
use super::shared::{
    file_name_bytes,
    is_named,
    join_relative,
    parent_bytes,
    path_of,
};
/// Imports the file resolver for configuration targets.
use super::the_files_the_answer_reads::resolve_relative_folder;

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
pub(super) enum CandidateKind {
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
const CACHE_PROBES: [&[u8]; 5] = [
    b".pnpm-store",
    b".gradle",
    b".kotlin",
    b".zig-cache",
    b".cache",
];

/// What:
/// The tracked file names that mark a package or build configuration folder.
/// Why:
/// Those folders are where a package manager puts its output,
/// and a folder holding one of them is probed for caches.
const OUTPUT_MARKER_NAMES: [&[u8]; 16] = [
    b"package.json",
    b"Cargo.toml",
    b"Cargo.lock",
    b"build.gradle",
    b"build.gradle.kts",
    b"settings.gradle",
    b"settings.gradle.kts",
    b"gradle.properties",
    b"build.zig",
    b"build.zig.zon",
    b"pnpm-workspace.yaml",
    b".npmrc",
    b"yarn.lock",
    b"pnpm-lock.yaml",
    b"package-lock.json",
    b"bun.lock",
];

/// What:
/// The tracked Gradle file names that put a `build` output folder beside them.
/// Why:
/// Gradle writes its caches below one `build` folder.
const GRADLE_MARKER_NAMES: [&[u8]; 5] = [
    b"build.gradle",
    b"build.gradle.kts",
    b"settings.gradle",
    b"settings.gradle.kts",
    b"gradle.properties",
];

/// What:
/// Whether a tracked file name marks a package or build configuration folder.
/// Why:
/// Those folders are where a package manager puts its output.
fn is_output_marker(name: &[u8]) -> bool {
    return is_named(name, &OUTPUT_MARKER_NAMES)
        || (name.starts_with(b"tsconfig") && name.ends_with(b".json"));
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
    if relative.is_empty() {
        return;
    }
    candidates.entry(relative.to_vec()).or_insert(kind);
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
    let Some(build) = document.get("build").and_then(toml::Value::as_table) else {
        return Vec::new();
    };
    let base: Vec<u8> = parent_bytes(parent_bytes(relative)).to_vec();
    let mut found: Vec<Vec<u8>> = Vec::new();
    for key in ["target-dir", "build-dir"] {
        let Some(value) = build.get(key).and_then(toml::Value::as_str) else {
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
pub(super) fn candidates_of(state: &LeavesOut) -> BTreeMap<Vec<u8>, CandidateKind> {
    let mut candidates: BTreeMap<Vec<u8>, CandidateKind> = BTreeMap::new();
    for name in CACHE_PROBES {
        let kind: CandidateKind = if name == b".cache" {
            CandidateKind::Output
        } else {
            CandidateKind::Cache
        };
        add_candidate(&mut candidates, name, kind);
    }
    add_candidate(&mut candidates, b"node_modules", CandidateKind::Output);
    let mut marker_folders: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut cargo_folders: BTreeSet<Vec<u8>> = BTreeSet::new();
    let mut gradle_folders: BTreeSet<Vec<u8>> = BTreeSet::new();
    for relative in &state.tracked {
        let name: &[u8] = file_name_bytes(relative.as_slice());
        let folder: &[u8] = parent_bytes(relative.as_slice());
        if (name == b"config.toml" || name == b"config") && file_name_bytes(folder) == b".cargo" {
            for configured in configured_cargo_folders(state.root.as_path(), relative.as_slice()) {
                let kind: CandidateKind = if file_name_bytes(configured.as_slice()) == b"target" {
                    CandidateKind::Target
                } else {
                    CandidateKind::Output
                };
                add_candidate(&mut candidates, configured.as_slice(), kind);
            }
        }
        if is_output_marker(name) {
            marker_folders.insert(folder.to_vec());
        }
        if name == b"Cargo.toml" || name == b"Cargo.lock" {
            cargo_folders.insert(folder.to_vec());
        }
        if is_named(name, &GRADLE_MARKER_NAMES) {
            gradle_folders.insert(folder.to_vec());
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
        if cargo_folders.contains(folder) {
            add_candidate(
                &mut candidates,
                join_relative(folder.as_slice(), b"target").as_slice(),
                CandidateKind::Target,
            );
        }
        if gradle_folders.contains(folder) {
            add_candidate(
                &mut candidates,
                join_relative(folder.as_slice(), b"build").as_slice(),
                CandidateKind::Output,
            );
        }
    }
    return candidates;
}
