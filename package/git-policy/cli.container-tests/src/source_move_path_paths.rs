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

/// Import the shared Node POSIX path rule.
/// What:
///  `join` and `relative` are Node's `path.posix` functions for `.`,
/// `..`,
/// and separators.
/// Why:
///  The path rewrites reproduce TypeScript path answers from one shared definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, relative } from 'monochromatic-fs-path';
/// ```
use monochromatic_fs_path::{
    join,
    relative,
};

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
    // What: `join(&[left, right])` delegates the Node join rule to the shared crate.
    // Why:  One definition keeps Node's trailing slash and absolute-right-part answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(left, right);
    // ```
    return join(&[left, right]);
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
    // What: `relative(from, to)` delegates the Node relative rule to the shared crate.
    // Why:  One definition folds both paths before comparing their segments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return relative(from, to);
    // ```
    return relative(from, to);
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
