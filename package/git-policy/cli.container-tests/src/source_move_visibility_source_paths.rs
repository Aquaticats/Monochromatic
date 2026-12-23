//! What:
//!  POSIX-shaped path arithmetic and link-target resolution for the source-move helpers.
//! Why:
//!  The TypeScript tools compare normalized paths and relative link targets,
//!  while Rust's join keeps `..` segments until something normalizes them.
//!  Captured from Node's `path` use in the visibility,
//!  link and refusal modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { relative, resolve } from 'node:path';
//! ```

/// Import component and path types for lexical normalization.
use std::path::Component;
/// What:
///  `Path` is a borrowed filesystem path.
///  Its sibling `PathBuf` is owned and used for the paths these helpers answer.
/// Why:
///  the path helpers take their inputs as borrowed paths and answer owned ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const from: string = '...';
/// ```
use std::path::Path;
/// What:
///  `PathBuf` is an owned growable filesystem path.
///  Its sibling `Path` is borrowed and would not outlive the call that answered it.
/// Why:
///  each normalized or resolved path is handed back as an owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalized = normalize(path);
/// ```
use std::path::PathBuf;

/// Import sorted maps for folder paths.
use std::collections::BTreeMap;

/// Import the shared refusal type.
use crate::source_move_visibility_types::SourceMoveVisibilityError;

/// What stands at one path,
/// as the collision refusal reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathKind = 'missing' | 'folder' | 'other';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    /// Nothing stands at the path.
    Missing,
    /// A directory stands there.
    Folder,
    /// A file,
    /// link target or other entry stands there.
    Other,
}

/// Whether a file-system error reports a path standing nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMissingPathError(error): boolean { return error.code === 'ENOENT' || error.code === 'ENOTDIR'; }
/// ```
pub fn is_missing_error(error: &std::io::Error) -> bool {
    if error.kind() == std::io::ErrorKind::NotFound {
        return true;
    }
    if error.kind() == std::io::ErrorKind::NotADirectory {
        return true;
    }
    return false;
}

/// One absolute path with its `.` and `..` segments resolved lexically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalize(path: string): string { return resolve('/', path); }
/// ```
pub fn normalize_path(path: &Path) -> PathBuf {
    // The normalized path built so far.
    let mut result: PathBuf = PathBuf::new();
    // Each component of the path in order.
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => {
                result.push(prefix.as_os_str());
            }
            Component::RootDir => {
                result.push(component.as_os_str());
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

/// Resolve one path against a base folder and normalize it lexically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvePath(base: string, path: string): string { return resolve(base, path); }
/// ```
pub fn resolve_path(
    base: &Path,
    path: &Path,
) -> PathBuf {
    if path.is_absolute() {
        return normalize_path(path);
    }
    return normalize_path(&base.join(path));
}

/// The relative path from one absolute folder to another,
/// with `/` separators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relativePath(from: string, to: string): string { return relative(from, to).split(sep).join('/'); }
/// ```
pub fn relative_path(
    from: &Path,
    to: &Path,
) -> String {
    // Both normalized paths, so only normal components remain.
    let from_normal: PathBuf = normalize_path(from);
    let to_normal: PathBuf = normalize_path(to);
    // The normal components of each path.
    let mut from_parts: Vec<&std::ffi::OsStr> = Vec::new();
    for component in from_normal.components() {
        if let Component::Normal(part) = component {
            from_parts.push(part);
        }
    }
    let mut to_parts: Vec<&std::ffi::OsStr> = Vec::new();
    for component in to_normal.components() {
        if let Component::Normal(part) = component {
            to_parts.push(part);
        }
    }
    // How many leading segments both paths share.
    let mut common: usize = 0;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    // The relative segments, with parents first.
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from_parts.len() {
        parts.push("..".to_string());
    }
    for part in &to_parts[common..] {
        parts.push(part.to_string_lossy().into_owned());
    }
    return parts.join("/");
}

/// The last slash-separated segment of a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastSegment(path: string): string { return path.slice(path.lastIndexOf('/') + 1); }
/// ```
pub fn last_segment(path: &str) -> String {
    return match path.rsplit_once('/') {
        Some((_, tail)) => tail.to_string(),
        None => path.to_string(),
    };
}

/// One path under `src/` with the source root's level taken off its front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutLevel({ path, sourceRoot }): string
/// ```
pub fn without_level(
    path: &str,
    source_root: &str,
) -> String {
    // The path of a file the crate's own reading names.
    let under_src: String = format!("src/{source_root}/");
    if let Some(rest) = path.strip_prefix(&under_src) {
        return format!("src/{rest}");
    }
    // The source root's own folder.
    let prefix: String = format!("{source_root}/");
    if let Some(rest) = path.strip_prefix(&prefix) {
        return rest.to_string();
    }
    return path.to_string();
}

/// One path under the crate's `src/`,
/// with the source root in front when it is not empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function underSourceRoot({ sourceFolder, path }): string { return sourceFolder === '' ? path : `${sourceFolder}/${path}`; }
/// ```
pub fn under_source_root(
    source_folder: &str,
    path: &str,
) -> String {
    if source_folder.is_empty() {
        return path.to_string();
    }
    return format!("{source_folder}/{path}");
}

/// Whether anything stands at a path,
/// following a link as `stat` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isThere({ path }): Promise<boolean>
/// ```
pub fn is_there(path: &Path) -> Result<bool, std::io::Error> {
    return match std::fs::metadata(path) {
        Ok(_) => Ok(true),
        Err(error) => {
            if is_missing_error(&error) {
                Ok(false)
            } else {
                Err(error)
            }
        }
    };
}

/// What stands at one path as the collision refusal reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pathKindOf({ path }): Promise<PathKind>
/// ```
pub fn path_kind_of(path: &Path) -> Result<PathKind, SourceMoveVisibilityError> {
    return match std::fs::metadata(path) {
        Ok(metadata) => {
            if metadata.is_dir() {
                Ok(PathKind::Folder)
            } else {
                Ok(PathKind::Other)
            }
        }
        Err(error) => {
            if is_missing_error(&error) {
                Ok(PathKind::Missing)
            } else {
                Err(SourceMoveVisibilityError::gate(format!(
                    "the path {} could not be looked at, so what it is stays unknown: {error}",
                    path.to_string_lossy()
                )))
            }
        }
    };
}

/// The target one renamed link holds after the move,
/// relative to the folder the link stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkTargetAfterTheMove({ oldTarget, newLink, crateRoot, sourceFolder, sourceRoot, levelTake, folderPaths }): string
/// ```
pub fn link_target_after_the_move(
    old_target: &Path,
    new_link: &Path,
    crate_root: &Path,
    source_folder: &str,
    source_root: &str,
    level_take: bool,
    folder_paths: &BTreeMap<String, String>,
) -> String {
    // The folder the link pointed at, under the crate's root.
    let under_the_crate: String = relative_path(crate_root, old_target);
    // The moved folder's own path under the crate's root.
    let moved_folder: String = format!("src/{source_folder}");
    // Whether the link pointed at the moved folder or inside it.
    let inside_the_move: bool = under_the_crate == moved_folder
        || under_the_crate.starts_with(&format!("{moved_folder}/"));
    // The target folder the link's new name spells.
    let spelled: String = last_segment(&relative_path(crate_root, new_link));
    // The folder the link points at after the move.
    let folder: PathBuf = if inside_the_move {
        // The mapped target folder path, or the spelled name itself.
        let mapped: String = match folder_paths.get(&spelled) {
            Some(found) => found.clone(),
            None => spelled,
        };
        normalize_path(&crate_root.join("src").join(mapped))
    } else {
        // The same folder with the source root's level taken off when it moves.
        let adjusted: String = if level_take {
            without_level(&under_the_crate, source_root)
        } else {
            under_the_crate
        };
        normalize_path(&crate_root.join(adjusted))
    };
    // The folder the link's own path stands in.
    let base: &Path = match new_link.parent() {
        Some(found) => found,
        None => Path::new("/"),
    };
    return relative_path(base, &folder);
}
