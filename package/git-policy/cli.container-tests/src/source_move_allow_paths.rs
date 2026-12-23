//! What:
//!  Path spelling,
//!  ordering and collection helpers shared by the allow-list port.
//! Why:
//!  Allow-list lines spell paths relative to the crate,
//!  while module paths strip the source root,
//!  and JavaScript sorts strings by UTF-16 code unit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dirname, lastSegment, withoutLevel } from './native-source-folder-move-the-path-of-each-move.ts';
//! ```

/// Import the ordered map for target paths.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import the placement record for target listing.
use crate::source_move_allow_model::AllowFilePlacement;

/// The crate's `src/` prefix that allow-list lines write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_PREFIX = 'src/';
/// ```
pub const SOURCE_PREFIX: &str = "src/";

/// Remove the allow list's `src/` prefix,
/// when present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTheSrcPrefix(path: string): string { return path.startsWith('src/') ? path.slice(4) : path; }
/// ```
pub fn without_the_src_prefix(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(SOURCE_PREFIX) {
        return rest.to_string();
    }
    return path.to_string();
}

/// The last segment of a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.slice(path.lastIndexOf('/') + 1);
/// ```
pub fn last_segment(path: &str) -> String {
    let at: usize = match path.rfind('/') {
        Some(found) => found + 1,
        None => 0,
    };
    return path[at..].to_string();
}

/// The parent folder of a path,
/// as Node's `dirname` gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// dirname(path);
/// ```
pub fn dirname(path: &str) -> String {
    let at: usize = match path.rfind('/') {
        Some(found) => found,
        None => return ".".to_string(),
    };
    if at == 0 {
        return "/".to_string();
    }
    return path[..at].to_string();
}

/// One path under `src/` with the source root's level taken off it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutLevel({ path, sourceRoot }) { const underSrc = `src/${sourceRoot}/`; if (path.startsWith(underSrc)) return `src/${path.slice(underSrc.length)}`; const prefix = `${sourceRoot}/`; return path.startsWith(prefix) ? path.slice(prefix.length) : path; }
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
    if let Some(rest) = path.strip_prefix(&prefix) {
        return rest.to_string();
    }
    return path.to_string();
}

/// One folder's path under `src/` after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderAfterTheMove({ path, levelTake, sourceRoot }) { const underSrc = path.startsWith('src/') ? path : `src/${path}`; return levelTake ? withoutLevel({ path: underSrc, sourceRoot }) : underSrc; }
/// ```
pub fn folder_after_the_move(
    path: &str,
    level_take: bool,
    source_root: &str,
) -> String {
    let under_src: String = if path.starts_with(SOURCE_PREFIX) {
        path.to_string()
    } else {
        format!("{SOURCE_PREFIX}{path}")
    };
    if !level_take {
        return under_src;
    }
    return without_level(&under_src, source_root);
}

/// Every target folder of one placements list,
/// each once,
/// sorted by code unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...new Set(placements.map((p) => p.targetFolder))].toSorted();
/// ```
pub fn targets_of(placements: &[AllowFilePlacement]) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for placement in placements {
        if seen.insert(placement.target_folder.clone()) {
            values.push(placement.target_folder.clone());
        }
    }
    values.sort_by(|left, right| return compare_code_units(left, right));
    return values;
}

/// Compare two strings by UTF-16 code units,
/// as JavaScript's sort does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// left < right ? -1 : left > right ? 1 : 0;
/// ```
pub fn compare_code_units(
    left: &str,
    right: &str,
) -> std::cmp::Ordering {
    return left.encode_utf16().cmp(right.encode_utf16());
}

/// Sort strings by code unit,
/// as JavaScript's `toSorted()` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// values.toSorted();
/// ```
pub fn sort_code_units(values: &mut [String]) {
    values.sort_by(|left, right| return compare_code_units(left, right));
}

/// A folder's path as a module path writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modulePathOfFolder({ path, sourceRoot }) { if (sourceRoot === '') return path; const prefix = `${sourceRoot}/`; return path.startsWith(prefix) ? path.slice(prefix.length) : path; }
/// ```
pub fn module_path_of_folder(
    path: &str,
    source_root: &str,
) -> String {
    if source_root.is_empty() {
        return path.to_string();
    }
    let prefix: String = format!("{source_root}/");
    if let Some(rest) = path.strip_prefix(&prefix) {
        return rest.to_string();
    }
    return path.to_string();
}

/// One path under the crate's source root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// underSourceRoot({ sourceFolder: sourceRoot, path });
/// ```
pub fn under_source_root_path(
    source_root: &str,
    path: &str,
) -> String {
    if source_root.is_empty() {
        return path.to_string();
    }
    return format!("{source_root}/{path}");
}

/// Whether a string list contains a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// values.includes(value);
/// ```
pub fn includes(
    values: &[String],
    value: &str,
) -> bool {
    return values.iter().any(|entry| return entry == value);
}

/// One copy of a string list with each value kept once,
/// in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// firstOfEach({ values });
/// ```
pub fn first_of_each(values: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for value in values {
        if seen.insert(value.clone()) {
            kept.push(value.clone());
        }
    }
    return kept;
}

/// The target path of one placement,
/// including the target folder's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `src/${folderPaths.get(target) ?? target}`;
/// ```
pub fn target_path_under_src(
    folder_paths: &OrderedStringMap<String>,
    target: &str,
) -> String {
    let named: String = match folder_paths.get(target) {
        Some(found) => found.clone(),
        None => target.to_string(),
    };
    return format!("{SOURCE_PREFIX}{named}");
}
