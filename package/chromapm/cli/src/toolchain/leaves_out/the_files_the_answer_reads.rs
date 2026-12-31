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
/// Imports the lock record built by the parser.
use super::PackageLock;
/// Imports the path helpers.
use super::shared::{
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
/// Parses one `Cargo.toml` text for its `[package] name`.
/// Why:
/// Cargo names a local package's build folder by that name,
/// and not by the folder's name.
fn package_name_of(
    text: &str,
    path: &Path,
) -> Result<Option<String>, String> {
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
    return Ok(name);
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
            let package: Option<String> = package_name_of(text.as_str(), full.as_path())?;
            state.manifests.insert(folder, package.unwrap_or_default());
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
