//! What:
//!  The lexical absolute-path resolution the release smoke checks and archive
//!  extraction share.
//! Why:
//!  Both modules must resolve a caller's path against the current directory
//!  without following symlinks,
//!  as Node's `path.resolve` does,
//!  so a relative
//!  input names the same file in link targets,
//!  tar arguments and messages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { resolve } from 'node:path';
//! ```

/// What:
///  Imports path pieces for lexical normalization.
///  `Component` names the path's pieces;
///  the siblings `Path` and `PathBuf`
///  borrow and own the whole path.
/// Why:
///  Resolving `..` without touching the filesystem needs each component kind
///  distinguished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: path.resolve normalizes `.` and `..` lexically.
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  `resolve_path` makes a path absolute against the current directory and
///  removes `.` and resolvable `..` components lexically.
///  `PathBuf` owns the resolved path;
///  the input is borrowed as `&Path`.
/// Why:
///  `std::fs::canonicalize` would also require the path to exist and would
///  follow symlinks,
///  while Node's `path.resolve` does neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function resolvePath(path: string): string {
///   const absolute = path.startsWith('/') ? path : `${process.cwd()}/${path}`;
///   const parts: string[] = [];
///   for (const part of absolute.split('/')) {
///     if (part === '' || part === '.') continue;
///     if (part === '..') parts.pop();
///     else parts.push(part);
///   }
///   return `/${parts.join('/')}`;
/// }
/// ```
pub fn resolve_path(path: &Path) -> std::io::Result<PathBuf> {
    // An absolute input is used as it stands; a relative one is joined to the
    // process's current directory.
    let absolute: PathBuf = if path.is_absolute() {
        // `to_path_buf` owns a copy for the same normalization both cases share.
        path.to_path_buf()
    } else {
        // `current_dir` can fail when the directory is gone; the caller sees that host error.
        let current: PathBuf = std::env::current_dir()?;
        // `join` attaches the relative path to that directory.
        current.join(path)
    };
    // `PathBuf::new` starts the normalized output empty.
    let mut normalized: PathBuf = PathBuf::new();
    for component in absolute.components() {
        // `match` keeps normal pieces, drops `.` and pops on `..`.
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                // `pop` removes the previous component as Node's `normalize` does.
                let _ = normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    if normalized.as_os_str().is_empty() {
        // `PathBuf::from` returns the root when the input normalized to nothing.
        return Ok(PathBuf::from("/"));
    }
    // `Ok` returns the normalized absolute path.
    return Ok(normalized);
}

/// What:
///  Declares the sibling tests for path resolution.
/// Why:
///  Relative,
///  parent-component and absolute paths are compared against the
///  captured Node behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './release-smoke-paths.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "release_smoke_paths_tests.rs"]
mod release_smoke_paths_tests;
