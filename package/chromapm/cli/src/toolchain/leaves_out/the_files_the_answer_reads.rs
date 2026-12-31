//! What:
//! The files `chromapm leaves-out` reads before it walks:
//! the caller's NUL-separated tracked paths,
//! every tracked `Cargo.toml` with its package name,
//! and every tracked or sibling `Cargo.lock`.
//! Why:
//! The tracked list protects every tracked path,
//! the manifests name local packages,
//! and the locks name the packages and versions a build may keep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! state.tracked = readTrackedPaths(file);
//! readCargoFiles(state); // throws naming a manifest or lock it could not read
//! ```

/// Imports `BTreeSet` for the package and version sets one lock names.
use std::collections::BTreeSet;
/// Imports `Path` and `PathBuf` for the files read.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the shared state the reads fill.
use super::LeavesOut;
/// Imports the lock record built by the parser and the path helpers.
use super::shared::{
    PackageLock,
    file_name_bytes,
    parent_bytes,
    path_of,
};
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Reads the NUL-separated tracked paths file.
/// Why:
/// The tracked list keeps every tracked path and its ancestors out of the answer.
pub(super) fn read_tracked_paths(path: &Path) -> Result<Vec<Vec<u8>>, String> {
    let bytes: Vec<u8> = std::fs::read(path).map_err(|error| {
        return format!(
            "cannot read the tracked paths file {}: {error}",
            shown_in_a_sentence(path)
        );
    })?;
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for part in bytes.split(|byte| return *byte == 0) {
        if !part.is_empty() {
            paths.push(part.to_vec());
        }
    }
    paths.sort();
    paths.dedup();
    return Ok(paths);
}

/// What:
/// The folder part of a tracked manifest or lock path.
/// Why:
/// The manifest's package name belongs to the folder the file stands in.
fn folder_of(relative: &[u8]) -> Vec<u8> {
    return parent_bytes(relative).to_vec();
}

/// What:
/// One manifest's package name and the path-dependency folders it declares.
/// Why:
/// Cargo names a local package's build folder by the package name,
/// and a path dependency is a local package too.
struct ParsedManifest {
    /// The `[package] name`,
    /// when the manifest declares a package.
    name: Option<String>,
    /// The dependency folders the manifest names by path.
    path_dependencies: Vec<Vec<u8>>,
}

/// What:
/// Resolves one path-dependency folder against its manifest's folder.
/// Why:
/// A path dependency is written relative to the manifest that names it.
fn resolve_relative_folder(
    manifest_folder: &[u8],
    declared: &str,
) -> Option<Vec<u8>> {
    if declared.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&[u8]> = Vec::new();
    for part in manifest_folder.split(|byte| return *byte == b'/') {
        if !part.is_empty() {
            parts.push(part);
        }
    }
    for part in declared.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other.as_bytes()),
        }
    }
    let mut folder: Vec<u8> = Vec::new();
    for part in parts {
        if !folder.is_empty() {
            folder.push(b'/');
        }
        folder.extend_from_slice(part);
    }
    return Some(folder);
}

/// What:
/// Collects the `path` values of every dependency table in one TOML value.
/// Why:
/// Dependencies may stand in several tables,
/// and one work stack finds all of them.
fn collect_path_dependencies(
    document: &toml::Value,
    folder: &[u8],
    found: &mut Vec<Vec<u8>>,
) {
    let mut pending: Vec<&toml::Value> = vec![document];
    while let Some(value) = pending.pop() {
        let Some(table) = value.as_table() else {
            continue;
        };
        for (key, child) in table {
            if key == "dependencies" || key == "dev-dependencies" || key == "build-dependencies" {
                let Some(dependencies) = child.as_table() else {
                    continue;
                };
                for dependency in dependencies.values() {
                    let Some(path) = dependency
                        .as_table()
                        .and_then(|entry| return entry.get("path"))
                        .and_then(toml::Value::as_str)
                    else {
                        continue;
                    };
                    if let Some(resolved) = resolve_relative_folder(folder, path) {
                        found.push(resolved);
                    }
                }
            }
            pending.push(child);
        }
    }
}

/// What:
/// Parses one `Cargo.toml` text for its package name and path dependencies.
/// Why:
/// Cargo names local package build folders from both.
fn parse_manifest(
    text: &str,
    path: &Path,
    folder: &[u8],
) -> Result<ParsedManifest, String> {
    let document: toml::Table = text.parse::<toml::Table>().map_err(|error| {
        return format!(
            "cannot read the Cargo manifest {}: {error}",
            shown_in_a_sentence(path)
        );
    })?;
    let name: Option<String> = document
        .get("package")
        .and_then(toml::Value::as_table)
        .and_then(|table| return table.get("name"))
        .and_then(toml::Value::as_str)
        .map(String::from);
    let mut path_dependencies: Vec<Vec<u8>> = Vec::new();
    collect_path_dependencies(
        &toml::Value::Table(document),
        folder,
        &mut path_dependencies,
    );
    return Ok(ParsedManifest {
        name,
        path_dependencies,
    });
}

/// What:
/// Parses the package names and name-version pairs of one `Cargo.lock` text.
/// Why:
/// A package or version the lock does not name is left out of a copy.
fn parse_lock(text: &str) -> PackageLock {
    let mut lock: PackageLock = PackageLock {
        names: BTreeSet::new(),
        versions: BTreeSet::new(),
    };
    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed == "[[package]]" {
            if let (Some(entry_name), Some(entry_version)) = (name.as_ref(), version.as_ref()) {
                lock.versions
                    .insert(format!("{entry_name}\0{entry_version}"));
            }
            name = None;
            version = None;
            continue;
        }
        if let Some(value) = quoted_value(trimmed, "name") {
            lock.names.insert(value.clone());
            name = Some(value);
        } else if let Some(value) = quoted_value(trimmed, "version") {
            version = Some(value);
        }
    }
    if let (Some(entry_name), Some(entry_version)) = (name.as_ref(), version.as_ref()) {
        lock.versions
            .insert(format!("{entry_name}\0{entry_version}"));
    }
    return lock;
}

/// What:
/// The one quoted value of a `key = "value"` line.
/// Why:
/// `Cargo.lock` writes its package entries in that one line shape.
fn quoted_value(
    line: &str,
    key: &str,
) -> Option<String> {
    let prefix: String = format!("{key} = \"");
    let rest: &str = line.strip_prefix(prefix.as_str())?;
    let end: usize = rest.find('"')?;
    return Some(String::from(&rest[..end]));
}

/// What:
/// Reads each tracked `Cargo.toml` and `Cargo.lock`,
/// and records every lock beside a manifest.
/// Why:
/// A manifest or lock the command needs that cannot be read is a one-line failure.
pub(super) fn read_cargo_files(state: &mut LeavesOut) -> Result<(), String> {
    let tracked: Vec<Vec<u8>> = state.tracked.clone();
    for relative in &tracked {
        let name: &[u8] = file_name_bytes(relative.as_slice());
        if name == b"Cargo.toml" {
            let full: PathBuf = path_of(state.root.as_path(), relative.as_slice());
            let text: String = std::fs::read_to_string(full.as_path()).map_err(|error| {
                return format!(
                    "cannot read the Cargo manifest {}: {error}",
                    shown_in_a_sentence(full.as_path())
                );
            })?;
            let folder: Vec<u8> = folder_of(relative.as_slice());
            let parsed: ParsedManifest =
                parse_manifest(text.as_str(), full.as_path(), folder.as_slice())?;
            state
                .manifests
                .insert(folder.clone(), parsed.name.unwrap_or_default());
            state
                .path_dependencies
                .insert(folder, parsed.path_dependencies);
        } else if name == b"Cargo.lock" {
            let full: PathBuf = path_of(state.root.as_path(), relative.as_slice());
            let text: String = std::fs::read_to_string(full.as_path()).map_err(|error| {
                return format!(
                    "cannot read the Cargo lock {}: {error}",
                    shown_in_a_sentence(full.as_path())
                );
            })?;
            state
                .locks
                .insert(relative.clone(), parse_lock(text.as_str()));
        }
    }
    let manifest_folders: Vec<Vec<u8>> = state.manifests.keys().cloned().collect();
    for folder in manifest_folders {
        let mut lock_relative: Vec<u8> = folder.clone();
        if !lock_relative.is_empty() {
            lock_relative.push(b'/');
        }
        lock_relative.extend_from_slice(b"Cargo.lock");
        if state.locks.contains_key(&lock_relative) {
            continue;
        }
        let full: PathBuf = path_of(state.root.as_path(), lock_relative.as_slice());
        if !full.is_file() {
            continue;
        }
        let text: String = std::fs::read_to_string(full.as_path()).map_err(|error| {
            return format!(
                "cannot read the Cargo lock {}: {error}",
                shown_in_a_sentence(full.as_path())
            );
        })?;
        state.locks.insert(lock_relative, parse_lock(text.as_str()));
    }
    return Ok(());
}
