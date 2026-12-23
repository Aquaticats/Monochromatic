//! What:
//!  The POSIX path helpers the path rewrites share:
//!  last segment,
//!  dirname,
//!  joined and relative paths,
//!  module path of a folder and level removal.
//! Why:
//!  The TypeScript uses `node:path` on crate-relative and absolute paths,
//!  and the Rust port must keep the same spellings and segment order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dirname, join, relative } from 'node:path';
//! ```

/// Import the shared placement record.
use crate::source_placement::FilePlacement;

/// The last segment of a slash-separated path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastSegment({ path }: { path: string }): string { return path.slice(path.lastIndexOf('/') + 1); }
/// ```
pub fn last_segment(path: &str) -> String {
    return match path.rsplit_once('/') {
        Some((_head, tail)) => tail.to_string(),
        None => path.to_string(),
    };
}

/// The folder part of a slash-separated path,
/// matching JavaScript `node:path` `dirname` for POSIX paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dirname(path);
/// ```
pub fn dirname(path: &str) -> String {
    if path.is_empty() {
        return ".".to_string();
    }
    // The path with trailing slashes removed, as the POSIX dirname reads it.
    let trimmed: &str = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "/".to_string();
    }
    return match trimmed.rfind('/') {
        Some(0) => "/".to_string(),
        Some(position) => trimmed[..position].to_string(),
        None => ".".to_string(),
    };
}

/// What:
///  `normalize_segments` splits one POSIX path into its segments,
///  dropping dot segments and resolving parent segments.
///  Its sibling `join_normalized` writes those segments back as a path.
/// Why:
///  joining two POSIX paths needs the normalized segments to resolve `..` against the left path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.split('/').reduce((segments, segment) => segment === '..' ? [...segments.slice(0, -1)] : segment === '.' || segment === '' ? segments : [...segments, segment], []);
/// ```
fn normalize_segments(path: &str) -> Vec<String> {
    // Whether the path starts at the filesystem root.
    let absolute: bool = path.starts_with('/');
    let mut segments: Vec<String> = Vec::new();
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            if segments.last().is_some_and(|last| return last != "..") {
                segments.pop();
                continue;
            }
            if !absolute {
                segments.push("..".to_string());
            }
            continue;
        }
        segments.push(segment.to_string());
    }
    return segments;
}

/// What:
///  `join_normalized` writes normalized segments back as a path,
///  with a leading slash when the path is absolute.
/// Why:
///  a joined path keeps its absolute form and answers `.` when no segment stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (absolute ? '/' : '') + segments.join('/') || '.';
/// ```
fn join_normalized(
    absolute: bool,
    segments: &[String],
) -> String {
    let joined: String = segments.join("/");
    if absolute {
        return format!("/{joined}");
    }
    if joined.is_empty() {
        return ".".to_string();
    }
    return joined;
}

/// Join two POSIX paths and normalize dot and parent segments,
/// matching JavaScript `node:path` `join` for POSIX paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(left, right);
/// ```
pub fn join_path(
    left: &str,
    right: &str,
) -> String {
    let absolute: bool = left.starts_with('/') || right.starts_with('/');
    let combined: String = format!("{left}/{right}");
    let segments: Vec<String> = normalize_segments(&combined);
    return join_normalized(absolute, &segments);
}

/// The relative path from one POSIX path to another,
/// matching JavaScript `node:path` `relative` for POSIX paths
/// when both paths are relative or both absolute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative(from, to);
/// ```
pub fn relative_path(
    from: &str,
    to: &str,
) -> String {
    let from_segments: Vec<String> = normalize_segments(from);
    let to_segments: Vec<String> = normalize_segments(to);
    let mut common: usize = 0;
    while common < from_segments.len()
        && common < to_segments.len()
        && from_segments[common] == to_segments[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from_segments.len() {
        parts.push("..".to_string());
    }
    for segment in &to_segments[common..] {
        parts.push(segment.clone());
    }
    if parts.is_empty() {
        return String::new();
    }
    return parts.join("/");
}

/// The folder path without the source root's own level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// modulePathOfFolder({ path, sourceRoot });
/// ```
pub fn module_path_of_folder(
    path: &str,
    source_root: &str,
) -> String {
    if source_root.is_empty() {
        return path.to_string();
    }
    let prefix: String = format!("{source_root}/");
    return match path.strip_prefix(&prefix) {
        Some(rest) => rest.to_string(),
        None => path.to_string(),
    };
}

/// One path under `src/` with the source root's level removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withoutLevel({ path, sourceRoot });
/// ```
pub fn without_level(
    path: &str,
    source_root: &str,
) -> String {
    let under_src: String = format!("src/{source_root}/");
    if let Some(rest) = path.strip_prefix(&under_src) {
        return format!("src/{rest}");
    }
    let prefix: String = format!("{source_root}/");
    return match path.strip_prefix(&prefix) {
        Some(rest) => rest.to_string(),
        None => path.to_string(),
    };
}

/// The module path one placed file is named by after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modulePathOf({ placement }): string { return `${placement.modulePath}::${placement.targetModule}`; }
/// ```
pub fn module_path_of(placement: &FilePlacement) -> String {
    return format!("{}::{}", placement.module_path, placement.target_module);
}

/// The folder path one placed file stands in after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderPathOfPlacement({ placement }): string { return placement.modulePath; }
/// ```
pub fn folder_path_of_placement(placement: &FilePlacement) -> String {
    return placement.module_path.clone();
}

/// One path under the crate's `src/`,
/// with the source root's folder in front of it when there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// underSourceRoot({ sourceFolder, path });
/// ```
pub fn under_source_root(
    source_folder: &str,
    path: &str,
) -> String {
    return crate::source_placement_the_path_a_placed_file_takes::under_source_root(
        source_folder,
        path,
    );
}
