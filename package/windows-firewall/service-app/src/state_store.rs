//! What:
//!     Reading and atomically writing the service's one versioned JSON state file.
//! Why:
//!     A newer or damaged file must never be overwritten,
//!     and a save replaces the file through a new file beside it so a killed service leaves a whole file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readServiceState(path: string): ServiceData
//! export function writeServiceState(path: string, data: ServiceData): void
//! ```

/// What:
///     `crate::data::ServiceData` is the whole stored state value.
/// Why:
///     The store reads and writes this one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from './data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `serde_json::Value` is JSON parsed into a tree so the version can be checked first.
/// Why:
///     A newer file is refused before unknown fields could confuse the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value: unknown = JSON.parse(text);
/// ```
use serde_json::Value;
/// What:
///     `std::ffi::OsString` is an owned operating-system file name that need not be UTF-8.
/// Why:
///     The temporary file beside the state file keeps the original name with `.new` appended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::ffi::OsString;
/// What:
///     `std::fmt::{ Display, Formatter }` write one store refusal as a plain sentence.
/// Why:
///     The service event log reports why it refused to start or save.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class extends Error overrides toString().
/// ```
use std::fmt::{
    Display,
    Formatter,
};
/// What:
///     `std::fs::OpenOptions` opens the temporary file for writing.
/// Why:
///     The temporary file is written,
///     flushed,
///     synced and renamed over the old file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;
/// What:
///     `std::io::Write` gives the file `write_all`,
///     `flush` and `sync_all`.
/// Why:
///     The whole new state reaches disk before the rename makes it visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::io::Write;
/// What:
///     `std::path::{ Path, PathBuf }` are a borrowed and an owned filesystem path.
/// Why:
///     Callers choose the state file's path and its temporary file sits beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `StateStoreError` is every way reading or writing the state file can fail.
///     Its sibling is a plain `String`,
///     which would not keep the refusal kind.
/// Why:
///     A newer or damaged state file is reported plainly and left unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StateStoreError =
///   | { kind: 'newer_version'; found: number; supported: number }
///   | { kind: 'invalid_json'; message: string }
///   | { kind: 'unreadable_existing'; path: string; message: string }
///   | { kind: 'io'; path: string; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StateStoreError {
    /// The file was written by a newer build.
    NewerVersion {
        /// The version found;
        /// `u32` holds a small version without a sign.
        found: u32,
        /// The version this build reads.
        supported: u32,
    },
    /// The file is not valid state JSON.
    InvalidJson(
        /// What failed to parse.
        String,
    ),
    /// An existing file that cannot be read or parsed was left unchanged.
    UnreadableExisting {
        /// The path left unchanged.
        path: String,
        /// What was wrong with it.
        message: String,
    },
    /// The operating system refused a read or write.
    Io {
        /// The path that failed.
        path: String,
        /// The system's message.
        message: String,
    },
}

/// What:
///     `impl Display for StateStoreError` writes one plain sentence.
/// Why:
///     The service reports the refusal without printing anything itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl Display for StateStoreError {
    /// What:
    ///     `fmt` picks the sentence for one refusal.
    /// Why:
    ///     Each failure names what happened and the affected path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fmt(f: Formatter): Result
    /// ```
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            StateStoreError::NewerVersion {
                found,
                supported,
            } => {
                return write!(
                    output,
                    "the state file was written by a newer wfwc (version {found}); this build reads version {supported}"
                );
            }
            StateStoreError::InvalidJson(message) => {
                return write!(output, "the state file is not valid state JSON: {message}");
            }
            StateStoreError::UnreadableExisting {
                path,
                message,
            } => {
                return write!(
                    output,
                    "the existing state file {path} cannot be read or parsed, so it was left unchanged: {message}"
                );
            }
            StateStoreError::Io {
                path,
                message,
            } => {
                return write!(output, "cannot use the state file {path}: {message}");
            }
        }
    }
}

/// Marks `StateStoreError` as a standard error for `?` propagation.
impl std::error::Error for StateStoreError {}

/// What:
///     `read_service_state` reads and parses the versioned state file.
/// Why:
///     The service loads its answers,
///     undo and stopped list at every start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readServiceState(path: string): ServiceData
/// ```
pub fn read_service_state(path: &Path) -> Result<ServiceData, StateStoreError> {
    let text: String = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            return Err(StateStoreError::Io {
                path: path.display().to_string(),
                message: error.to_string(),
            });
        }
    };
    return parse_state(text.as_str());
}

/// What:
///     `write_service_state` saves the state through a new file beside it,
///     synced and renamed over the old file.
/// Why:
///     A killed service leaves either the old whole state file or the new whole one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeServiceState(path: string, data: ServiceData): void
/// ```
pub fn write_service_state(
    path: &Path,
    data: &ServiceData,
) -> Result<(), StateStoreError> {
    if data.version > crate::data::STATE_FILE_VERSION {
        return Err(StateStoreError::NewerVersion {
            found: data.version,
            supported: crate::data::STATE_FILE_VERSION,
        });
    }
    if data.version != crate::data::STATE_FILE_VERSION {
        return Err(StateStoreError::InvalidJson(format!(
            "unsupported state version {}",
            data.version
        )));
    }
    if path.exists() {
        let existing: String = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => {
                return Err(StateStoreError::UnreadableExisting {
                    path: path.display().to_string(),
                    message: error.to_string(),
                });
            }
        };
        if let Err(error) = parse_state(existing.as_str()) {
            return Err(StateStoreError::UnreadableExisting {
                path: path.display().to_string(),
                message: error.to_string(),
            });
        }
    }
    let text: String = match serde_json::to_string_pretty(data) {
        Ok(text) => text,
        Err(error) => return Err(StateStoreError::InvalidJson(error.to_string())),
    };
    let mut with_newline: String = text;
    with_newline.push('\n');
    return write_atomically(path, with_newline.as_str());
}

/// What:
///     `parse_state` checks the version before building `ServiceData`.
/// Why:
///     A newer state file gets its own message even if its fields are unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseState(text: string): ServiceData
/// ```
fn parse_state(text: &str) -> Result<ServiceData, StateStoreError> {
    let value: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => return Err(StateStoreError::InvalidJson(error.to_string())),
    };
    let raw_version = value.get("version");
    let version: u64 = match raw_version {
        Some(raw) => match raw.as_u64() {
            Some(number) => number,
            None => {
                return Err(StateStoreError::InvalidJson(
                    "version is not a non-negative whole number".to_string(),
                ));
            }
        },
        None => {
            return Err(StateStoreError::InvalidJson(
                "the JSON has no version field".to_string(),
            ));
        }
    };
    let found: u32 = match u32::try_from(version) {
        Ok(found) => found,
        Err(_) => {
            return Err(StateStoreError::InvalidJson(
                "version is too large".to_string(),
            ));
        }
    };
    if found > crate::data::STATE_FILE_VERSION {
        return Err(StateStoreError::NewerVersion {
            found,
            supported: crate::data::STATE_FILE_VERSION,
        });
    }
    if found < crate::data::STATE_FILE_VERSION {
        return Err(StateStoreError::InvalidJson(format!(
            "unsupported state version {found}"
        )));
    }
    return match serde_json::from_value(value) {
        Ok(data) => Ok(data),
        Err(error) => Err(StateStoreError::InvalidJson(error.to_string())),
    };
}

/// What:
///     `temporary_path_beside` names the new state file beside the old one.
/// Why:
///     Renaming within one folder replaces the old file in one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function temporaryPathBeside(path: string): string { return path + '.new'; }
/// ```
fn temporary_path_beside(path: &Path) -> PathBuf {
    let mut name: OsString = match path.file_name() {
        Some(name) => name.to_os_string(),
        None => OsString::from("service-state.json"),
    };
    name.push(".new");
    return match path.parent() {
        Some(parent) => parent.join(&name),
        None => PathBuf::from(&name),
    };
}

/// What:
///     `remove_temporary` deletes a failed save's temporary file.
/// Why:
///     A failed save leaves no stray new file beside the old one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTemporary(path: string): void { /* best effort */ }
/// ```
fn remove_temporary(path: &Path) {
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
}

/// What:
///     `write_atomically` writes,
///     flushes and syncs the new state,
///     then renames it over the old one.
/// Why:
///     The old state file stays whole until the new one is complete on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAtomically(path: string, text: string): void
/// ```
fn write_atomically(
    path: &Path,
    text: &str,
) -> Result<(), StateStoreError> {
    let temporary: PathBuf = temporary_path_beside(path);
    let mut file = match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&temporary)
    {
        Ok(opened) => opened,
        Err(error) => {
            return Err(StateStoreError::Io {
                path: path.display().to_string(),
                message: error.to_string(),
            });
        }
    };
    if let Err(error) = file.write_all(text.as_bytes()) {
        remove_temporary(&temporary);
        return Err(StateStoreError::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        });
    }
    if let Err(error) = file.flush() {
        remove_temporary(&temporary);
        return Err(StateStoreError::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        });
    }
    if let Err(error) = file.sync_all() {
        remove_temporary(&temporary);
        return Err(StateStoreError::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        });
    }
    drop(file);
    if let Err(error) = std::fs::rename(&temporary, path) {
        remove_temporary(&temporary);
        return Err(StateStoreError::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        });
    }
    return Ok(());
}

/// What:
///     `mod tests` declares the sidecar test file `state_store_tests.rs` beside `state_store.rs`,
///     where the state store controls live.
/// Why:
///     The state store checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `state_store_tests.rs` beside `state_store.rs`.
/// ```
#[cfg(test)]
#[path = "state_store_tests.rs"]
mod tests;
