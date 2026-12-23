//! What:
//!     Reading and writing the stored rules as one versioned JSON file.
//! Why:
//!     A newer version or a damaged file must never be overwritten,
//!     and replacing the file goes through a new file beside it so a failed save cannot lose every rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readRulesFile(path: string): StoredRules
//! export function writeRulesFile(path: string, stored: StoredRules): void
//! ```

/// What:
///     `crate::rule::Rule` is the one stored rule type.
/// Why:
///     The file holds a list of stored rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule } from './rule.ts';
/// ```
use crate::rule::Rule;
/// What:
///     `serde::{ Deserialize, Serialize }` are the traits that turn stored rules into JSON
///     and build them back from JSON.
/// Why:
///     The one stored file is versioned JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `serde_json::Value` is JSON parsed into a tree that can be inspected before the full rules type is built.
/// Why:
///     The version number must be checked first so a newer file is refused before unknown fields
///     could make the message confusing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value: unknown = JSON.parse(text);
/// ```
use serde_json::Value;
/// What:
///     `std::ffi::OsString` is an owned operating-system string that may hold any file name.
///     Its sibling `String` must be valid UTF-8,
///     which a path need not be.
/// Why:
///     The temporary file beside the rules file keeps the original file name with `.new` appended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `string` is the path.
/// ```
use std::ffi::OsString;
/// What:
///     `std::fmt::{ Display, Formatter }` is Rust's trait for writing an error as text
///     and the buffer it writes into.
/// Why:
///     Refusing a newer or unreadable rules file must give a plain sentence to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a class extends `Error`.
/// ```
use std::fmt::{
    Display,
    Formatter,
};
/// What:
///     `std::fs::OpenOptions` opens a file with chosen create and write flags.
///     Its sibling `File::create` always truncates and creates,
///     without showing the choices.
/// Why:
///     The temporary file is opened for writing beside the rules file before the atomic rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;
/// What:
///     `std::io::Write` is the trait that gives a file `write_all` and `flush`.
/// Why:
///     The temporary file is written and flushed before it is synced to disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::io::Write;
/// What:
///     `std::path::{ Path, PathBuf }` are a borrowed filesystem path and an owned one.
///     Its sibling `Path` is what `PathBuf` borrows as.
/// Why:
///     The caller chooses where the rules file lives and the temporary file sits beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `string` is the path.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The format version this build reads and writes.
///
/// `u32` holds a small whole number without a sign;
/// `usize` would vary with the platform.
pub const RULES_FILE_VERSION: u32 = 1;

/// What:
///     `StoredRules` is the whole versioned rules file:
///     its format version and its rules.
/// Why:
///     Reading and writing always carry the version beside the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StoredRules {
///   constructor(readonly version: number, readonly rules: Rule[]) {}
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoredRules {
    /// The JSON format version;
    /// this build writes `RULES_FILE_VERSION`.
    pub version: u32,
    /// Every stored rule in one ordered list.
    pub rules: Vec<Rule>,
}

/// Building a stored rules file value.
impl StoredRules {
    /// What:
    ///     `StoredRules::new` wraps a rule list with the current format version.
    /// Why:
    ///     Callers never type the version when they save their rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(rules: Rule[]): StoredRules
    /// ```
    pub fn new(rules: Vec<Rule>) -> Self {
        return Self {
            version: RULES_FILE_VERSION,
            rules,
        };
    }
}

/// What:
///     `StoreError` is every way reading or writing the rules file can fail.
///     Its sibling is a plain `String` message,
///     which would lose which refusal happened.
/// Why:
///     A newer or unreadable file is refused with a plain message,
///     and callers may tell it apart from an input/output error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoreError =
///   | { kind: 'newer_version'; found: number; supported: number }
///   | { kind: 'unsupported_version'; found: number; supported: number }
///   | { kind: 'invalid_json'; message: string }
///   | { kind: 'unreadable_existing'; path: string; message: string }
///   | { kind: 'io'; path: string; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StoreError {
    /// The file was written by a newer version than this build reads.
    NewerVersion {
        /// The version found in the file.
        found: u32,
        /// The version this build supports.
        supported: u32,
    },
    /// The file is older than this build or carries a version this build does not understand.
    UnsupportedVersion {
        /// The version found in the file.
        found: u32,
        /// The version this build supports.
        supported: u32,
    },
    /// The file is not JSON shaped like the stored rules file.
    InvalidJson(
        /// What was wrong with the JSON text.
        String,
    ),
    /// An existing file at the write path could not be read or parsed,
    /// so the write left it unchanged.
    UnreadableExisting {
        /// The path that was left unchanged.
        path: String,
        /// What was wrong with the existing file.
        message: String,
    },
    /// The operating system refused to read or write the file.
    Io {
        /// The path that failed.
        path: String,
        /// What the operating system said.
        message: String,
    },
}

/// Showing one store error as a plain sentence.
impl Display for StoreError {
    /// What:
    ///     Writes the error text in words a person can act on.
    /// Why:
    ///     The command shows this sentence when it refuses a file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string
    /// ```
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        // `match self` picks the sentence for each error shape.
        match self {
            StoreError::NewerVersion {
                found,
                supported,
            } => {
                return write!(
                    output,
                    "this rules file was written by a newer version of wfwc (format version {found}); this version reads format version {supported}, so the file was left unchanged"
                );
            }
            StoreError::UnsupportedVersion {
                found,
                supported,
            } => {
                return write!(
                    output,
                    "this rules file uses format version {found}, which this version does not read; it reads format version {supported}, so the file was left unchanged"
                );
            }
            StoreError::InvalidJson(message) => {
                return write!(output, "the rules file is not valid rules JSON: {message}");
            }
            StoreError::UnreadableExisting {
                path,
                message,
            } => {
                return write!(
                    output,
                    "the existing rules file {path} cannot be read or parsed, so it was left unchanged: {message}"
                );
            }
            StoreError::Io {
                path,
                message,
            } => {
                return write!(output, "cannot use the rules file {path}: {message}");
            }
        }
    }
}

/// Marks `StoreError` as a standard error,
/// so callers may return it through `?`.
impl std::error::Error for StoreError {}

/// What:
///     `read_rules_file` reads one versioned JSON rules file from `path`.
/// Why:
///     Every command starts from the stored rules,
///     and a newer file must be refused before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRulesFile(path: string): StoredRules // throws StoreError
/// ```
pub fn read_rules_file(path: &Path) -> Result<StoredRules, StoreError> {
    // `?` returns the error from this function at once when reading failed;
    // `Result` holds either the value or one described error.
    let text: String = read_text_file(path)?;
    return parse_rules(&text);
}

/// What:
///     `write_rules_file` saves `stored` to `path` as versioned JSON through a new file beside it,
///     flushed to disk and renamed over the old one.
/// Why:
///     An existing newer or unreadable file is refused before anything is written,
///     and a failure during the save leaves the old file whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRulesFile(path: string, stored: StoredRules): void // throws StoreError
/// ```
pub fn write_rules_file(
    path: &Path,
    stored: &StoredRules,
) -> Result<(), StoreError> {
    if stored.version != RULES_FILE_VERSION {
        if stored.version > RULES_FILE_VERSION {
            return Err(StoreError::NewerVersion {
                found: stored.version,
                supported: RULES_FILE_VERSION,
            });
        }
        return Err(StoreError::UnsupportedVersion {
            found: stored.version,
            supported: RULES_FILE_VERSION,
        });
    }
    if path.exists() {
        let existing_text: String = read_existing_text(path)?;
        // Every existing file must parse as a rules file this build can read,
        // or it is left unchanged with a plain error.
        match parse_rules(&existing_text) {
            Ok(_) => {}
            Err(
                error @ StoreError::NewerVersion {
                    ..
                },
            ) => return Err(error),
            Err(
                error @ StoreError::UnsupportedVersion {
                    ..
                },
            ) => return Err(error),
            Err(error) => {
                return Err(StoreError::UnreadableExisting {
                    path: path.display().to_string(),
                    message: error.to_string(),
                });
            }
        }
    }
    let text: String = format_rules(stored)?;
    return write_atomically(path, &text);
}

/// What:
///     `read_text_file` reads the whole file as UTF-8 text or wraps the operating system error.
/// Why:
///     Reading shares one error shape with the path and the system message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTextFile(path: string): string // throws StoreError
/// ```
fn read_text_file(path: &Path) -> Result<String, StoreError> {
    match std::fs::read_to_string(path) {
        Ok(text) => return Ok(text),
        Err(error) => {
            return Err(StoreError::Io {
                path: path.display().to_string(),
                message: error.to_string(),
            });
        }
    }
}

/// What:
///     `read_existing_text` reads the existing file before a write,
///     or reports that it cannot be read and will stay unchanged.
/// Why:
///     A write must say plainly that an unreadable existing file was left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readExistingText(path: string): string // throws StoreError
/// ```
fn read_existing_text(path: &Path) -> Result<String, StoreError> {
    match std::fs::read_to_string(path) {
        Ok(text) => return Ok(text),
        Err(error) => {
            return Err(StoreError::UnreadableExisting {
                path: path.display().to_string(),
                message: error.to_string(),
            });
        }
    }
}

/// What:
///     `parse_rules` checks the version before building `StoredRules`.
/// Why:
///     A newer file must be refused with its own plain message,
///     even if its rules carry fields this build does not know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRules(text: string): StoredRules // throws StoreError
/// ```
fn parse_rules(text: &str) -> Result<StoredRules, StoreError> {
    // `serde_json::from_str` returns `Result`; the match unwraps the success arm or turns the error into ours.
    let value: Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(StoreError::InvalidJson(error.to_string())),
    };
    let version: u32 = version_of_value(&value)?;
    if version > RULES_FILE_VERSION {
        return Err(StoreError::NewerVersion {
            found: version,
            supported: RULES_FILE_VERSION,
        });
    }
    if version < RULES_FILE_VERSION {
        return Err(StoreError::UnsupportedVersion {
            found: version,
            supported: RULES_FILE_VERSION,
        });
    }
    let stored: StoredRules = match serde_json::from_value(value) {
        Ok(parsed) => parsed,
        Err(error) => return Err(StoreError::InvalidJson(error.to_string())),
    };
    return Ok(stored);
}

/// What:
///     `version_of_value` reads the format version out of parsed JSON.
/// Why:
///     The version check needs one number before the rest of the file is trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionOfValue(value: unknown): number // throws StoreError
/// ```
fn version_of_value(value: &Value) -> Result<u32, StoreError> {
    let raw_version: &Value = match value.get("version") {
        Some(found) => found,
        None => {
            return Err(StoreError::InvalidJson(
                "the JSON has no version field".to_string(),
            ));
        }
    };
    let number: u64 = match raw_version.as_u64() {
        Some(found) => found,
        None => {
            return Err(StoreError::InvalidJson(
                "version is not a non-negative whole number".to_string(),
            ));
        }
    };
    // `u32::try_from` converts only when the number fits, returning `Result` instead of wrapping.
    return match u32::try_from(number) {
        Ok(converted) => Ok(converted),
        Err(_) => Err(StoreError::InvalidJson("version is too large".to_string())),
    };
}

/// What:
///     `format_rules` writes `StoredRules` as pretty JSON text with a final newline.
/// Why:
///     The saved file is readable and ends like every text file in the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatRules(stored: StoredRules): string // throws StoreError
/// ```
fn format_rules(stored: &StoredRules) -> Result<String, StoreError> {
    let mut text: String = match serde_json::to_string_pretty(stored) {
        Ok(serialized) => serialized,
        Err(error) => return Err(StoreError::InvalidJson(error.to_string())),
    };
    // `push('\n')` appends one newline character to the owned text.
    text.push('\n');
    return Ok(text);
}

/// What:
///     `temporary_path_beside` names the new file beside the rules file.
/// Why:
///     Renaming a file in the same folder replaces the old one in one step,
///     while a file on another device could not be renamed over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function temporaryPathBeside(path: string): string { return path + '.new'; }
/// ```
fn temporary_path_beside(path: &Path) -> PathBuf {
    // `file_name()` gives the last part; `OsString` keeps any non-UTF-8 spelling.
    let mut temporary_name: OsString = match path.file_name() {
        Some(name) => name.to_os_string(),
        None => OsString::from("rules.json"),
    };
    temporary_name.push(".new");
    // `parent()` is the folder beside which the new file is made.
    return match path.parent() {
        Some(parent) => parent.join(&temporary_name),
        None => PathBuf::from(&temporary_name),
    };
}

/// What:
///     `remove_temporary` deletes a failed save's new file beside the old one.
/// Why:
///     A failed save leaves the old rules file whole and does not leave a stray file beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTemporary(path: string): void { /* best effort */ }
/// ```
fn remove_temporary(temporary_path: &Path) {
    if temporary_path.exists() {
        match std::fs::remove_file(temporary_path) {
            Ok(()) => {}
            Err(_) => {
                // The caller receives the original save error; a leftover new file stays beside the old rules.
            }
        }
    }
}

/// What:
///     `write_atomically` writes a new file beside `path`,
///     flushes and syncs it to disk,
///     then renames it over `path`.
/// Why:
///     If writing or syncing fails,
///     the old rules file is still the old complete file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAtomically(path: string, text: string): void // throws StoreError
/// ```
fn write_atomically(
    path: &Path,
    text: &str,
) -> Result<(), StoreError> {
    let temporary_path: PathBuf = temporary_path_beside(path);
    // `OpenOptions` opens the new file for writing, creating or replacing it.
    let mut file = match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&temporary_path)
    {
        Ok(opened) => opened,
        Err(error) => {
            return Err(StoreError::Io {
                path: path.display().to_string(),
                message: error.to_string(),
            });
        }
    };
    if let Err(error) = file.write_all(text.as_bytes()) {
        remove_temporary(&temporary_path);
        return Err(StoreError::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        });
    }
    if let Err(error) = file.flush() {
        remove_temporary(&temporary_path);
        return Err(StoreError::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        });
    }
    if let Err(error) = file.sync_all() {
        remove_temporary(&temporary_path);
        return Err(StoreError::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        });
    }
    // `drop(file)` closes the handle before the rename, which Windows requires.
    drop(file);
    if let Err(error) = std::fs::rename(&temporary_path, path) {
        remove_temporary(&temporary_path);
        return Err(StoreError::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        });
    }
    return Ok(());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
