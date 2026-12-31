//! What:
//!  Path resolution,
//!  sibling sidecar discovery and manifest presence checks.
//! Why:
//!  A sidecar is a sibling directory whose name starts with the subject's name and a dot,
//!  holds a `Cargo.toml` file,
//!  and sorts by JavaScript's default code-unit order.
//!  Captured from `package/git-policy/cli/bin/native-sidecar-lock-check-the-lock-reading.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { sidecarDirectories } from './native-sidecar-lock-check.ts';
//! // import { join, basename, dirname, resolve } from 'node:path';
//! ```

/// Import the shared refusal type.
use crate::sidecar_locks_types::SidecarLockError;
/// What:
///  `basename` takes the last component of a path as Node's `path.posix.basename` does.
/// Why:
///  `pantsTaskCommandOf` falls back to the directory's last component as Node spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.basename(directory);
/// ```
use monochromatic_fs_path::basename;
/// Import the code-unit comparator used for sidecar path ordering.
use monochromatic_javascript_text::javascript_order as compare_code_units;
/// Import path component types for lexical resolution.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  Resolve a path the way Node's `path.resolve` does on Unix.
/// Why:
///  The TypeScript calls `resolve` before taking the package basename and parent,
///  so trailing slashes,
///  `.` and `..` disappear without following symlinks or requiring existence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvePath(path: string): string { return path.resolve(path); }
/// ```
pub(crate) fn resolve_path(path: &Path) -> Result<PathBuf, SidecarLockError> {
    let joined: PathBuf = if path.is_absolute() {
        path.to_path_buf()
    } else {
        let current: PathBuf = std::env::current_dir().map_err(|source| -> SidecarLockError {
            return SidecarLockError::Io {
                source,
            };
        })?;
        current.join(path)
    };
    let mut parts: Vec<String> = Vec::new();
    let mut absolute: bool = false;
    for component in joined.components() {
        match component {
            Component::RootDir => {
                absolute = true;
            }
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop();
            }
            Component::Normal(part) => {
                parts.push(part.to_string_lossy().into_owned());
            }
            Component::Prefix(_) => {}
        }
    }
    let mut resolved: PathBuf = PathBuf::new();
    if absolute {
        resolved.push(Path::new("/"));
    }
    for part in parts {
        resolved.push(part);
    }
    if resolved.as_os_str().is_empty() {
        resolved.push(Path::new("."));
    }
    return Ok(resolved);
}

/// What:
///  Node's `path.basename` text for one directory string.
/// Why:
///  `pantsTaskCommandOf` falls back to the basename without resolving the caller's directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function basenameText(directory: string): string { return path.basename(directory); }
/// ```
pub(crate) fn basename_text(directory: &str) -> String {
    return basename(directory).to_owned();
}

/// What:
///  Whether one sidecar directory holds a regular `Cargo.toml` file.
/// Why:
///  `stat` follows a symlinked manifest and ignores a directory named `Cargo.toml`,
///  while only a missing file counts as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function holdsManifestAt(directory: string): Promise<boolean> { ... }
/// ```
fn holds_manifest_at(directory: &Path) -> Result<bool, SidecarLockError> {
    match std::fs::metadata(directory.join("Cargo.toml")) {
        Ok(metadata) => {
            return Ok(metadata.is_file());
        }
        Err(error) => {
            if error.raw_os_error() == Some(2) {
                return Ok(false);
            }
            return Err(SidecarLockError::Io {
                source: error,
            });
        }
    }
}

/// What:
///  Directories beside a package that hold a crate and start with its name and a dot.
/// Why:
///  Repository rule `SBS` places sidecars as siblings such as `cli.fuzz` and `cli.bench`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sidecarDirectories({ packageDirectory }): Promise<string[]> { ... }
/// ```
pub fn sidecar_directories(package_directory: &Path) -> Result<Vec<PathBuf>, SidecarLockError> {
    let subject: PathBuf = resolve_path(package_directory)?;
    let Some(parent) = subject.parent() else {
        return Err(SidecarLockError::Io {
            source: std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "the package directory has no parent",
            ),
        });
    };
    let subject_name: String = match subject.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => String::new(),
    };
    let prefix: String = format!("{subject_name}.");
    let entries = std::fs::read_dir(parent).map_err(|source| -> SidecarLockError {
        return SidecarLockError::Io {
            source,
        };
    })?;
    let mut candidates: Vec<PathBuf> = Vec::new();
    for entry_result in entries {
        let entry = entry_result.map_err(|source| -> SidecarLockError {
            return SidecarLockError::Io {
                source,
            };
        })?;
        let file_type = entry.file_type().map_err(|source| -> SidecarLockError {
            return SidecarLockError::Io {
                source,
            };
        })?;
        if !file_type.is_dir() {
            continue;
        }
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(prefix.as_str()) {
            continue;
        }
        candidates.push(parent.join(entry.file_name()));
    }
    let mut crates: Vec<PathBuf> = Vec::new();
    for candidate in candidates {
        if holds_manifest_at(candidate.as_path())? {
            crates.push(candidate);
        }
    }
    crates.sort_by(|left, right| -> std::cmp::Ordering {
        return compare_code_units(
            left.to_string_lossy().as_ref(),
            right.to_string_lossy().as_ref(),
        );
    });
    return Ok(crates);
}

/// Sidecar tests for the captured sibling traversal and manifest cases.
#[cfg(test)]
#[path = "sidecar_locks_traversal_tests.rs"]
mod tests;
