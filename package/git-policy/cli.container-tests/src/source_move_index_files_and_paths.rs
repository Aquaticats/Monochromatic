//! What:
//!  Narrow file reads,
//!  path helpers and target-folder helpers the source-move index group needs.
//! Why:
//!  The index planners read crate files and path-kind facts that other move groups own,
//!  so this file keeps the small typed boundary the caller can later replace with the shared move model.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { stat, readFile } from 'node:fs/promises';
//! // import { dirname, join, relative } from 'node:path';
//! ```

/// Import the order in which JavaScript sorts strings.
use monochromatic_javascript_text::javascript_order as compare_utf16;

/// Import the shared refusal type.
use crate::source_move_index_types::SourceMoveIndexError;
/// Import the shared file placement record.
use crate::source_placement::FilePlacement;
/// Import the directory helper the source-placement port already verified.
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import path types for materialized fixture files.
use std::path::Path;

/// What one path is,
/// matching TypeScript's `pathKindOf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    /// The path does not exist.
    Missing,
    /// The path is a directory.
    Folder,
    /// The path is something that is not a directory.
    Other,
}

/// Read one file's text,
/// answering nothing only when the kernel says the path is missing.
pub fn read_text_or_missing(path: &Path) -> Result<Option<String>, SourceMoveIndexError> {
    match std::fs::read_to_string(path) {
        Ok(text) => return Ok(Some(text)),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(None);
        }
        Err(error) => return Err(SourceMoveIndexError::Io(error)),
    }
}

/// Read one file's text,
/// turning a missing or unreadable file into the shared error.
pub fn read_text(path: &Path) -> Result<String, SourceMoveIndexError> {
    // The operating-system result for the file.
    let result = std::fs::read_to_string(path);
    return match result {
        Ok(text) => Ok(text),
        Err(error) => Err(SourceMoveIndexError::Io(error)),
    };
}

/// What one path is,
/// without failing when it is not there.
pub fn path_kind_of(path: &Path) -> Result<PathKind, SourceMoveIndexError> {
    // The metadata the operating system answered for the path.
    let metadata = match std::fs::metadata(path) {
        Ok(found) => found,
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(PathKind::Missing);
        }
        Err(error) => {
            return Err(SourceMoveIndexError::Gate(format!(
                "the path {} could not be looked at, so what it is stays unknown: {error}",
                path.to_string_lossy()
            )));
        }
    };
    if metadata.is_dir() {
        return Ok(PathKind::Folder);
    }
    return Ok(PathKind::Other);
}

/// The last segment of one forward-slash path.
pub fn last_segment(path: &str) -> String {
    return match path.rfind('/') {
        Some(at) => path[at + 1..].to_string(),
        None => path.to_string(),
    };
}

/// One path under `src/` with the source root's own level taken off it.
pub fn without_level(
    path: &str,
    source_root: &str,
) -> String {
    // The path with the crate's `src/` in front of the source root.
    let under_src: String = format!("src/{source_root}/");
    if path.starts_with(&under_src) {
        return format!("src/{}", &path[under_src.len()..]);
    }
    // The source root's own folder prefix.
    let prefix: String = format!("{source_root}/");
    if path.starts_with(&prefix) {
        return path[prefix.len()..].to_string();
    }
    return path.to_string();
}

/// One folder's path with the source root's own level taken off it,
/// as a `crate::` path names it.
pub fn module_path_of_folder(
    path: &str,
    source_root: &str,
) -> String {
    if source_root.is_empty() {
        return path.to_string();
    }
    // The source root's own path prefix.
    let prefix: String = format!("{source_root}/");
    if path.starts_with(&prefix) {
        return path[prefix.len()..].to_string();
    }
    return path.to_string();
}

/// The module path one placed file is named by after the move.
pub fn module_path_of(placement: &FilePlacement) -> String {
    return format!("{}::{}", placement.module_path, placement.target_module);
}

/// Join forward-slash path parts the way Node's `path.join` does for relative fixture paths.
pub fn join_posix(
    base: &str,
    rest: &[&str],
) -> String {
    // Every part joined with one separator before normalization.
    let mut joined: String = base.to_string();
    for part in rest {
        if joined.is_empty() {
            joined = (*part).to_string();
        } else if part.is_empty() {
            continue;
        } else {
            joined.push('/');
            joined.push_str(part);
        }
    }
    return normalize_posix(&joined);
}

/// Normalize `.` and `..` segments and repeated separators of one forward-slash path.
pub fn normalize_posix(path: &str) -> String {
    // Whether the path starts at the filesystem root.
    let absolute: bool = path.starts_with('/');
    // The segments the walk keeps.
    let mut segments: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            if let Some(last) = segments.last()
                && *last != ".."
            {
                segments.pop();
                continue;
            }
            if !absolute {
                segments.push(segment);
            }
            continue;
        }
        segments.push(segment);
    }
    // The normalized path text.
    let body: String = segments.join("/");
    if absolute {
        return format!("/{body}");
    }
    if body.is_empty() {
        return ".".to_string();
    }
    return body;
}

/// One path relative to a base folder,
/// matching Node's `path.relative` for the fixture paths this group reads.
pub fn relative_posix(
    from: &str,
    to: &str,
) -> String {
    // The two normalized paths.
    let base: String = normalize_posix(from);
    let target: String = normalize_posix(to);
    let base_parts: Vec<&str> = base
        .split('/')
        .filter(|part| return !part.is_empty())
        .collect();
    let target_parts: Vec<&str> = target
        .split('/')
        .filter(|part| return !part.is_empty())
        .collect();
    // The count of leading segments the two paths share.
    let mut common: usize = 0;
    while common < base_parts.len()
        && common < target_parts.len()
        && base_parts[common] == target_parts[common]
    {
        common += 1;
    }
    // The parent steps from the base to their meeting point.
    let mut parts: Vec<String> = Vec::new();
    for _ in common..base_parts.len() {
        parts.push("..".to_string());
    }
    for part in &target_parts[common..] {
        parts.push((*part).to_string());
    }
    return parts.join("/");
}

/// The unique target folder names of one placement list,
/// in UTF-16 code unit order.
pub fn targets_of(placements: &[FilePlacement]) -> Vec<String> {
    // Each target folder name once.
    let mut targets: Vec<String> = Vec::new();
    for placement in placements {
        if !targets.contains(&placement.target_folder) {
            targets.push(placement.target_folder.clone());
        }
    }
    targets.sort_by(|left, right| {
        return compare_utf16(left, right);
    });
    return targets;
}

/// Sort strings in JavaScript's UTF-16 code unit order.
pub fn sort_utf16(values: &mut [String]) {
    values.sort_by(|left, right| {
        return compare_utf16(left, right);
    });
}

/// Whether a path names a file only tests compile.
pub fn is_a_test_file(path: &str) -> bool {
    // The path's own segments.
    let segments: Vec<&str> = path.split('/').collect();
    // The file's own name.
    let name: &str = match segments.last() {
        Some(found) => *found,
        None => "",
    };
    if name.ends_with("_tests.rs") || name.ends_with("_test.rs") || name == "tests.rs" {
        return true;
    }
    if segments.len() > 1 && segments[..segments.len() - 1].contains(&"tests") {
        return true;
    }
    return false;
}

/// Set one text entry,
/// keeping its first insertion position when the path already stands in the list.
pub fn set_text_entry(
    entries: &mut Vec<(String, String)>,
    path: &str,
    text: String,
) {
    for entry in entries.iter_mut() {
        if entry.0 == path {
            entry.1 = text;
            return;
        }
    }
    entries.push((path.to_string(), text));
}

/// The directory part of a forwarding path,
/// as the source-placement port already spells it.
pub fn dirname(path: &str) -> String {
    return dirname_of(path);
}
