//! What:
//!  Node path spelling helpers the move family needs:
//!  lexical resolution,
//!  relative paths and the folder name of a path.
//! Why:
//!  The move compares and prints paths as Node's `path.resolve`,
//!  `path.relative` and `path.dirname` do,
//!  without following links.
//!  The resolution helper already exists in this sidecar and is reused here.
//!  Captured from the Node path calls in the move family.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dirname, relative, resolve } from 'node:path';
//! ```

/// Import the shared lexical path resolution.
use crate::release_smoke_paths::resolve_path;
/// Import the move failure type for the fallible path operations.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import path types for borrowed and owned paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `resolve_from` resolves a target spelling against a base folder lexically.
///  Its sibling `std::fs::canonicalize` requires the path to exist and follows links.
/// Why:
///  A link target is resolved from the link's own folder before it is re-aimed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.resolve(base, target);
/// ```
pub fn resolve_from(
    base: &Path,
    target: &str,
) -> Result<PathBuf, SourceMoveApplyError> {
    // What: `joined` places the target spelling below the base folder.
    // Why: `resolve_path` normalizes the joined absolute path without filesystem calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolve(base, target);
    // ```
    let joined: PathBuf = base.join(target);
    return resolve_path(joined.as_path()).map_err(SourceMoveApplyError::from_io);
}

/// What:
///  `relative_path_spelling` renders `to` relative to `from` with forward slashes.
///  Its sibling `Path::strip_prefix` only answers descendants.
/// Why:
///  A symlink target and a repository path may climb above the starting folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.relative(from, to);
/// ```
pub fn relative_path_spelling(
    from: &Path,
    to: &Path,
) -> Result<String, SourceMoveApplyError> {
    // What: Both paths resolved lexically so `.` and `..` segments compare as pieces.
    // Why: Node's `path.relative` resolves both inputs before comparing them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromParts = resolve(from).split('/');
    // const toParts = resolve(to).split('/');
    // ```
    let from_resolved: PathBuf = resolve_path(from).map_err(SourceMoveApplyError::from_io)?;
    let to_resolved: PathBuf = resolve_path(to).map_err(SourceMoveApplyError::from_io)?;
    // What: The ordinary path pieces of each side.
    // Why: The root separator is common to both and never becomes a relative piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = path.split('/').filter(Boolean);
    // ```
    let from_parts: Vec<String> = path_pieces(from_resolved.as_path());
    let to_parts: Vec<String> = path_pieces(to_resolved.as_path());
    // What: How many leading pieces both paths share.
    // Why: The relative path starts after that common prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let common = 0; while (common < ... && a[common] === b[common]) common++;
    // ```
    let mut common: usize = 0;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    // What: The relative spelling built from parent hops and the remaining target pieces.
    // Why: Node joins `..` for each leftover source piece and then the target pieces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...Array(fromParts.length - common).fill('..'), ...toParts.slice(common)].join('/');
    // ```
    let mut pieces: Vec<String> = Vec::new();
    for _ in common..from_parts.len() {
        pieces.push("..".to_string());
    }
    for piece in to_parts.into_iter().skip(common) {
        pieces.push(piece);
    }
    return Ok(pieces.join("/"));
}

/// What:
///  `path_pieces` lists the ordinary components of one resolved path.
/// Why:
///  Comparing two paths piece by piece is how the relative spelling finds their shared prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.split('/').filter((part) => part !== '');
/// ```
fn path_pieces(path: &Path) -> Vec<String> {
    let mut pieces: Vec<String> = Vec::new();
    for component in path.components() {
        if let std::path::Component::Normal(part) = component {
            pieces.push(part.to_string_lossy().into_owned());
        }
    }
    return pieces;
}

/// What:
///  `dirname_text` answers Node's `path.dirname` for a relative path spelling.
/// Why:
///  Emptied folders and renamed links are grouped by the folder each path stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.dirname(path);
/// ```
pub fn dirname_text(path: &str) -> String {
    // What: The parent folder of the path, when the path has one.
    // Why: A bare file name's parent is the current folder spelled `.`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // path.dirname;
    // ```
    match Path::new(path).parent() {
        Some(parent) => {
            let text: String = parent.to_string_lossy().into_owned();
            if text.is_empty() {
                return ".".to_string();
            }
            return text;
        }
        None => return ".".to_string(),
    }
}
