//! What:
//!  Lexical path resolution and source file reads matching the Node path helpers the scanner uses.
//! Why:
//!  Module files resolve against the crate directory and inline module directories without requiring
//!  the intermediate directories to exist,
//!  so paths are normalized as text rather than asked of the filesystem.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { basename, dirname, join, resolve } from 'node:path';
//! import { readFile } from 'node:fs/promises';
//! ```

/// Import the error type for unreadable manifests and sources.
use crate::rust_module_error::CargoMutantsToolingError;
/// Import filesystem reads for source text and existence probes.
use std::fs;
/// Import path component types for lexical normalization.
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Collapse repeated separators,
/// `.` components and `..` components in a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeLexically(path: string): string { return path.posix.normalize(path); }
/// ```
fn normalize_lexically(path: &Path) -> PathBuf {
    // Resulting path built one normalized component at a time.
    let mut result: PathBuf = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(_) => {}
            Component::RootDir => {
                result.push("/");
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if !result.pop() && !result.has_root() {
                    result.push("..");
                }
            }
            Component::Normal(part) => {
                result.push(part);
            }
        }
    }
    return result;
}

/// Resolve a child path against a base directory,
/// matching `path.resolve(base, child)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvePath(base: string, child: string): string { return resolve(base, child); }
/// ```
pub fn resolve_path(
    base: &Path,
    child: &str,
) -> PathBuf {
    // Child path converted once so absolute children replace the base.
    let child_path: &Path = Path::new(child);
    if child_path.is_absolute() {
        return normalize_lexically(child_path);
    }
    // Absolute base, taking this process's directory when the caller gave a relative one.
    let base_path: PathBuf = if base.is_absolute() {
        base.to_path_buf()
    } else {
        match std::env::current_dir() {
            Ok(current) => current.join(base),
            Err(_) => PathBuf::from("/").join(base),
        }
    };
    // Base joined with the child before lexical normalization.
    let combined: PathBuf = base_path.join(child_path);
    return normalize_lexically(&combined);
}

/// Join path parts below a base,
/// matching `path.join(base, ...parts)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinPaths(base: string, parts: string[]): string { return join(base, ...parts); }
/// ```
pub fn join_paths(
    base: &Path,
    parts: &[&str],
) -> PathBuf {
    // Joined path before lexical normalization.
    let mut combined: PathBuf = base.to_path_buf();
    for part in parts {
        combined.push(part);
    }
    return normalize_lexically(&combined);
}

/// The directory part of a path,
/// matching `path.dirname`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dirnameOf(path: string): string { return dirname(path); }
/// ```
pub fn dirname(path: &str) -> String {
    if path.is_empty() {
        return String::from(".");
    }
    match Path::new(path).parent() {
        Some(parent) => {
            if parent.as_os_str().is_empty() {
                return String::from(".");
            }
            return parent.to_string_lossy().into_owned();
        }
        None => {
            if path.starts_with('/') {
                return String::from("/");
            }
            return String::from(".");
        }
    }
}

/// The final path segment,
/// matching `path.basename(path)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileNameOf(path: string): string { return basename(path); }
/// ```
pub fn file_name_of(path: &str) -> String {
    match Path::new(path).file_name() {
        Some(name) => return name.to_string_lossy().into_owned(),
        None => return String::new(),
    }
}

/// The final path segment without one matching suffix,
/// matching `path.basename(path, suffix)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function basenameWithoutSuffix(path: string, suffix: string): string { return basename(path, suffix); }
/// ```
pub fn basename_without_suffix(
    path: &str,
    suffix: &str,
) -> String {
    // Final segment before removing the suffix.
    let name: String = file_name_of(path);
    match name.strip_suffix(suffix) {
        Some(stripped) => return stripped.to_string(),
        None => return name,
    }
}

/// Whether a path exists,
/// matching `access(path)` without its error log on failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function exists(path: string): Promise<boolean> { try { await access(path); return true; } catch { return false; } }
/// ```
pub fn path_exists(path: &Path) -> bool {
    return fs::metadata(path).is_ok();
}

/// Read a Rust source file as text for the module scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readSource(file: string): Promise<string> {
///   try { return await readFile(file, 'utf8'); }
///   catch (error) { throw new CargoMutantsToolingError(`Cannot read the Rust source ${file} for the module scan: ${String(error)}`); }
/// }
/// ```
pub fn read_source(path: &str) -> Result<String, CargoMutantsToolingError> {
    // Raw bytes decoded lossily so invalid UTF-8 matches Node's replacement characters.
    let bytes: Vec<u8> = match fs::read(path) {
        Ok(read) => read,
        Err(error) => {
            return Err(CargoMutantsToolingError::UnreadableSource {
                path: String::from(path),
                cause: error.to_string(),
            });
        }
    };
    return Ok(String::from_utf8_lossy(&bytes).into_owned());
}

/// Read a crate manifest as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readManifest(path: string): Promise<string> { return await readFile(path, 'utf8'); }
/// ```
pub fn read_manifest(path: &str) -> Result<String, CargoMutantsToolingError> {
    // Raw manifest bytes decoded lossily like the source reader.
    let bytes: Vec<u8> = match fs::read(path) {
        Ok(read) => read,
        Err(error) => {
            return Err(CargoMutantsToolingError::UnreadableManifest {
                path: String::from(path),
                cause: error.to_string(),
            });
        }
    };
    return Ok(String::from_utf8_lossy(&bytes).into_owned());
}
