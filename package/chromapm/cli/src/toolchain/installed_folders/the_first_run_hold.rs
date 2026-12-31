//! What:
//! The version directories,
//! manager installs and old copies that stood when the folder record was first made
//! and that no seeded folder named.
//! Why:
//! The first cleanup that makes the folder record seeds it from the allowed lists and the machine-wide folder only,
//! and a checkout outside those seeds is unknown until its next install.
//! Deleting what only such a folder uses would take a working tool on the first run,
//! so those items stay until a person asks with `chromapm store prune --yes`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // installed-folders/the-first-run-hold.ts
//! export function writeIfRecordAbsent(scope: Scope): void
//! export function heldVersionPaths(scope: Scope): string[]
//! export function versionIsHeld(scope: Scope, path: string): boolean
//! export function managerInstallIsHeld(scope: Scope, id: string): boolean
//! export function oldCopyIsHeld(scope: Scope, path: string): boolean
//! export function clear(scope: Scope): void
//! ```

/// Imports the failure type.
use super::super::error::ToolchainError;
/// Imports the scope the record belongs to.
use super::super::scope::Scope;
/// Imports the atomic writer.
use super::super::util::write_atomically;
/// Imports the folder record root and the seed folders.
use super::installed_folders_root;
/// Imports the path rule for printed lines.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Imports the JSON value types.
use serde_json::{
    Map,
    Value,
};
/// Imports the ordered set the snapshots are kept in.
use std::collections::BTreeSet;
/// Imports `fs` from `std`.
use std::fs;
/// Imports the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the clock reading.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// The hold file's name under this tool's state directory.
const HOLD_FILE_NAME: &str = "first-run-hold.json";

/// The keys of the hold document.
const MADE_AT_KEY: &str = "madeAt";
/// The key of the version path list.
const VERSIONS_KEY: &str = "versions";
/// The key of the manager install id list.
const MANAGERS_KEY: &str = "managerInstalls";
/// The key of the old copy path list.
const OLD_COPIES_KEY: &str = "oldCopies";

/// The hold file's path.
fn hold_file(scope: &Scope) -> PathBuf {
    return scope.state_dir.join(HOLD_FILE_NAME);
}

/// Whether the folder record has not been made yet.
fn record_absent(scope: &Scope) -> bool {
    return fs::symlink_metadata(installed_folders_root(&scope.state_dir)).is_err();
}

/// One string from a JSON array field.
fn string_set(
    object: &Map<String, Value>,
    key: &str,
) -> BTreeSet<String> {
    let mut found: BTreeSet<String> = BTreeSet::new();
    if let Some(items) = object.get(key).and_then(Value::as_array) {
        for item in items {
            if let Some(text) = item.as_str() {
                found.insert(text.to_string());
            }
        }
    }
    return found;
}

/// The path text stored for a path.
fn path_text(path: &Path) -> String {
    return path.to_str().unwrap_or_default().to_string();
}

/// Adds every version directory under one toolchain root to `versions`.
fn add_version_paths(
    root: &Path,
    versions: &mut BTreeSet<String>,
) {
    let Ok(tool_folders) = fs::read_dir(root) else {
        return;
    };
    for tool in tool_folders.flatten() {
        let Ok(kind) = tool.file_type() else {
            continue;
        };
        if !kind.is_dir() || tool.file_name() == "downloads" {
            continue;
        }
        let nested: bool = tool.file_name() == "cargo";
        let Ok(children) = fs::read_dir(tool.path()) else {
            continue;
        };
        for child in children.flatten() {
            let Ok(child_kind) = child.file_type() else {
                continue;
            };
            if !child_kind.is_dir() {
                continue;
            }
            if nested {
                let Ok(version_folders) = fs::read_dir(child.path()) else {
                    continue;
                };
                for version in version_folders.flatten() {
                    let Ok(version_kind) = version.file_type() else {
                        continue;
                    };
                    if version_kind.is_dir() {
                        versions.insert(path_text(&version.path()));
                    }
                }
            } else {
                versions.insert(path_text(&child.path()));
            }
        }
    }
}

/// Adds the manager install ids of every seeded folder's record.
fn add_manager_ids(
    scope: &Scope,
    ids: &mut BTreeSet<String>,
) {
    for folder in super::the_entries_it_reads::seed_folders_of(scope) {
        let file: PathBuf = folder
            .join(".cache")
            .join("chromapm-launchers")
            .join(".manager-installs.json");
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if let Some(installs) = value.get("installs").and_then(Value::as_object) {
            for id in installs.keys() {
                ids.insert(id.clone());
            }
        }
    }
}

/// Adds every entry of the default cargo bin directory to `copies`.
fn add_old_copy_paths(
    scope: &Scope,
    copies: &mut BTreeSet<String>,
) {
    let bin: PathBuf = scope.home.join(".cargo").join("bin");
    let Ok(entries) = fs::read_dir(&bin) else {
        return;
    };
    for entry in entries.flatten() {
        copies.insert(path_text(&entry.path()));
    }
}

/// What:
/// Writes the hold snapshot when the folder record does not exist yet.
/// Why:
/// The first cleanup that makes the record must not delete what it did not seed,
/// and a later run has to know which versions,
/// manager installs and old copies stood then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeIfRecordAbsent(scope: Scope): void
/// ```
pub fn write_if_record_absent(scope: &Scope) -> Result<(), ToolchainError> {
    if !record_absent(scope) || hold_file(scope).exists() {
        return Ok(());
    }
    let mut versions: BTreeSet<String> = BTreeSet::new();
    add_version_paths(&scope.toolchain_root, &mut versions);
    add_version_paths(&scope.other_toolchain_root, &mut versions);
    let mut manager_installs: BTreeSet<String> = BTreeSet::new();
    add_manager_ids(scope, &mut manager_installs);
    let mut old_copies: BTreeSet<String> = BTreeSet::new();
    add_old_copy_paths(scope, &mut old_copies);
    let made_at: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|span| return span.as_nanos() as u64)
        .unwrap_or(0);
    let mut document: Map<String, Value> = Map::new();
    document.insert(MADE_AT_KEY.to_string(), Value::Number(made_at.into()));
    document.insert(
        VERSIONS_KEY.to_string(),
        Value::Array(versions.into_iter().map(Value::String).collect()),
    );
    document.insert(
        MANAGERS_KEY.to_string(),
        Value::Array(manager_installs.into_iter().map(Value::String).collect()),
    );
    document.insert(
        OLD_COPIES_KEY.to_string(),
        Value::Array(old_copies.into_iter().map(Value::String).collect()),
    );
    let text: String = match serde_json::to_string(&Value::Object(document)) {
        Ok(text) => text,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot encode the first-run hold: {error}"
            )));
        }
    };
    if let Err(error) = fs::create_dir_all(&scope.state_dir) {
        return Err(ToolchainError::failure(format!(
            "cannot create {} for the first-run hold: {error}",
            shown_in_a_sentence(&scope.state_dir)
        )));
    }
    return write_atomically(&hold_file(scope), text.as_bytes());
}

/// The parsed hold document,
/// when it exists and is readable.
fn read_hold(scope: &Scope) -> Option<Map<String, Value>> {
    let text: String = fs::read_to_string(hold_file(scope)).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    return Some(value.as_object()?.clone());
}

/// What:
/// The version paths the first-run hold protects.
/// Why:
/// The prune keeps every one of them out of its deletion plans and names each in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldVersionPaths(scope: Scope): string[]
/// ```
pub fn held_version_paths(scope: &Scope) -> Vec<PathBuf> {
    if record_absent(scope) {
        let mut versions: BTreeSet<String> = BTreeSet::new();
        add_version_paths(&scope.toolchain_root, &mut versions);
        add_version_paths(&scope.other_toolchain_root, &mut versions);
        return versions.into_iter().map(PathBuf::from).collect();
    }
    let Some(hold) = read_hold(scope) else {
        return Vec::new();
    };
    return string_set(&hold, VERSIONS_KEY)
        .into_iter()
        .map(PathBuf::from)
        .collect();
}

/// What:
/// Whether the first-run hold is active for this scope.
/// Why:
/// A cleanup that has not made the folder record yet and a scope holding the first-run snapshot both hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdActive(scope: Scope): boolean
/// ```
pub fn hold_active(scope: &Scope) -> bool {
    return record_absent(scope) || hold_file(scope).exists();
}

/// What:
/// The manager install ids the first-run hold protects.
/// Why:
/// On the first cleanup every recorded install stands;
/// later only the snapshot's ids stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldManagerInstallIds(scope: Scope): string[]
/// ```
pub fn held_manager_install_ids(scope: &Scope) -> BTreeSet<String> {
    if record_absent(scope) {
        let mut ids: BTreeSet<String> = BTreeSet::new();
        add_manager_ids(scope, &mut ids);
        return ids;
    }
    let Some(hold) = read_hold(scope) else {
        return BTreeSet::new();
    };
    return string_set(&hold, MANAGERS_KEY);
}

/// What:
/// Whether the first-run hold keeps this version directory.
/// Why:
/// A version that stood when the record was made and no seeded folder named stays until `--yes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionIsHeld(scope: Scope, path: string): boolean
/// ```
pub fn version_is_held(
    scope: &Scope,
    path: &Path,
) -> bool {
    if record_absent(scope) {
        return true;
    }
    let Some(hold) = read_hold(scope) else {
        return false;
    };
    return string_set(&hold, VERSIONS_KEY).contains(path_text(path).as_str());
}

/// What:
/// Whether the first-run hold keeps this manager install id.
/// Why:
/// A manager install recorded when the folder record was made stays until `--yes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function managerInstallIsHeld(scope: Scope, id: string): boolean
/// ```
pub fn manager_install_is_held(
    scope: &Scope,
    id: &str,
) -> bool {
    if record_absent(scope) {
        return true;
    }
    let Some(hold) = read_hold(scope) else {
        return false;
    };
    return string_set(&hold, MANAGERS_KEY).contains(id);
}

/// What:
/// Whether the first-run hold keeps this old copy.
/// Why:
/// An old copy that stood when the folder record was made stays until `--yes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldCopyIsHeld(scope: Scope, path: string): boolean
/// ```
pub fn old_copy_is_held(
    scope: &Scope,
    path: &Path,
) -> bool {
    if record_absent(scope) {
        return true;
    }
    let Some(hold) = read_hold(scope) else {
        return false;
    };
    if string_set(&hold, OLD_COPIES_KEY).contains(path_text(path).as_str()) {
        return true;
    }
    let Some(made_at) = hold.get(MADE_AT_KEY).and_then(Value::as_u64) else {
        return false;
    };
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let modified_nanos: u64 = modified
        .duration_since(UNIX_EPOCH)
        .map(|span| return span.as_nanos() as u64)
        .unwrap_or(0);
    return modified_nanos <= made_at;
}

/// What:
/// One line naming an item the first-run hold kept and the command that releases it.
/// Why:
/// A held item kept in silence leaves a person no way to know how to let it go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdLine(subject: string): string
/// ```
pub fn hold_line(subject: &str) -> String {
    return format!(
        "kept {subject} from the first cleanup: it stood when the folder record was made; run `chromapm store prune --yes` once no checkout needs it"
    );
}

/// What:
/// The printed subject of one held version path.
/// Why:
/// Each held version is named in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldPathSubject(path: string): string
/// ```
pub fn held_path_subject(path: &Path) -> String {
    return shown_in_a_sentence(path);
}

/// What:
/// Drops the first-run hold,
/// which a person asking with `--yes` does.
/// Why:
/// After that request the held versions,
/// manager installs and old copies are judged as usual.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clear(scope: Scope): void
/// ```
pub fn clear(scope: &Scope) {
    let file: PathBuf = hold_file(scope);
    if let Err(error) = fs::remove_file(&file)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        crate::notices::say(&format!(
            "could not drop the first-run hold {}: {error}",
            shown_in_a_sentence(&file)
        ));
    }
}
