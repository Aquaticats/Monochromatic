//! What:
//!  The path helpers of one source file:
//!  its module name,
//!  whether it is an old index or a sidecar,
//!  its folder,
//!  the modules it stands inside and the crate it belongs to.
//! Why:
//!  Every split reading names a file by its path under `src`,
//!  and the chain of modules a file stands inside decides what its `super::` path means.
//!  The basic name helpers already exist in the crate-loop placement helpers,
//!  so they are re-exported rather than written twice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-source-paths.ts
//! ```

/// Import the shared source program crate name.
use crate::split_rust_source_paths_sources::PROGRAM_CRATE;
/// Import ordered maps for subjects and spelled folders.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
///  The file name an old folder index carries.
/// Why:
///  The plan replaces an old index rather than moving it,
///  and callers name this file when they test for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OLD_INDEX_FILE = 'mod.rs';
/// ```
pub const OLD_INDEX_FILE: &str = "mod.rs";

/// What:
///  The ending a sidecar's name carries.
/// Why:
///  A sidecar follows its subject,
///  and the chain fallback strips this ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIDECAR_ENDING = '_tests.rs';
/// ```
pub const SIDECAR_ENDING: &str = "_tests.rs";

/// Re-export the folder helper already ported for crate-split placement.
pub use crate::crate_loop_placement_rows_helpers::folder_of;
/// Re-export the old-index predicate already ported for crate-split placement.
pub use crate::crate_loop_placement_rows_helpers::is_old_index;
/// Re-export the old-index predicate under the TypeScript spelling's name.
pub use crate::crate_loop_placement_rows_helpers::is_old_index as is_old_index_file;
/// Re-export the sidecar predicate already ported for crate-split placement.
pub use crate::crate_loop_placement_rows_helpers::is_sidecar;
/// Re-export the module-name helper already ported for crate-split placement.
pub use crate::crate_loop_placement_rows_helpers::module_of;

/// What:
///  The file a module of the crate is declared in,
///  and the module's own name when a `mod` line supplies one.
/// Why:
///  A `#[path]` line makes the named file a module of the declaring file,
///  so the chain and the mover need the declaring file and the alias name.
///  Its fields are `String` rather than `&str` because declarations cross calls
///  that borrow different text buffers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Declaration = { declaringFile: string; module?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Declaration {
    /// What:
    ///  The absolute path of the file whose line declares this module.
    /// Why:
    ///  `moduleChainOf` follows the declaration back to that file's own chain.
    pub declaring_file: String,
    /// What:
    ///  The module name its `mod` line spells,
    ///  or absent when the file's own name is the module name.
    /// Why:
    ///  A `#[path]` line and a `mod` line can spell two different words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
}

/// What:
///  A path's crate and its path inside that crate.
/// Why:
///  A lifted library's files stand under its spelled folder,
///  and callers compare the remaining path with a row's target.
///  The crate field is renamed because `crate` is a Rust keyword.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateAndPath = { crate: string; path: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CrateAndPath {
    /// What:
    ///  The crate the file stands in.
    /// Why:
    ///  A lifted library's files take its crate name and program files take `cli`.
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// What:
    ///  The file's path below that crate's `src`.
    /// Why:
    ///  A target folder is compared inside the crate the row names.
    pub path: String,
}

/// What:
///  Whether a file is one the plan places by a row of its own.
/// Why:
///  An old index is replaced and a sidecar follows its subject,
///  so neither takes a row of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// !isOldIndexFile({ pathUnderSource }) && !isSidecar({ pathUnderSource });
/// ```
pub fn is_placed_by_its_own_row(path_under_source: &str) -> bool {
    // What: true only when the path is neither an old index nor a sidecar.
    return (!is_old_index(path_under_source)) && (!is_sidecar(path_under_source));
}

/// What:
///  The segments before the file's own name.
/// Why:
///  A module's chain begins with the folders it sits in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathUnderSource.split('/').slice(0, -1);
/// ```
fn folders_of(path_under_source: &str) -> Vec<String> {
    // What: every path segment, including the last file name.
    let segments: Vec<&str> = path_under_source.split('/').collect();
    // What: the segments before the last one, each owned for the answer.
    let mut folders: Vec<String> = Vec::new();
    for segment in &segments[..segments.len() - 1] {
        folders.push((*segment).to_string());
    }
    return folders;
}

/// What:
///  The last segment of a path.
/// Why:
///  The module's stem is that segment without `.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathUnderSource.split('/').at(-1) ?? '';
/// ```
fn file_name_of(path_under_source: &str) -> &str {
    // What: the last slash-separated segment, or empty text for no segment.
    return path_under_source.split('/').next_back().unwrap_or("");
}

/// What:
///  The module stem of the file's own name.
/// Why:
///  A file's module name in a chain drops only its `.rs` ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = path.split('/').at(-1) ?? '';
/// name.endsWith('.rs') ? name.slice(0, -3) : name;
/// ```
fn stem_of(path_under_source: &str) -> String {
    // What: the file's own name.
    let name: &str = file_name_of(path_under_source);
    // What: that name without the Rust ending when it carries one.
    let stem: &str = name.strip_suffix(".rs").unwrap_or(name);
    return stem.to_string();
}

/// What:
///  The modules a file stands inside,
///  outermost first,
///  its own module last.
/// Why:
///  A `super::` or `self::` path is read from the file's chain,
///  and a declared file's chain continues the declaring file's chain.
///  The loop follows declarations without recursion,
///  while a followed set stops a self declaration or a circle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moduleChainOf({ pathUnderSource, subjects });
/// ```
pub fn module_chain_of(
    path_under_source: &str,
    subjects: &BTreeMap<String, Declaration>,
) -> Vec<String> {
    // What: the suffixes collected while following declarations outermost first.
    let mut suffixes: Vec<String> = Vec::new();
    // What: files whose declaration edge this chain has already followed.
    let mut followed: BTreeSet<String> = BTreeSet::new();
    // What: the file whose chain segment is read now.
    let mut current: &str = path_under_source;
    // What: the base chain of the first file that stands on its own.
    let base: Vec<String>;
    loop {
        if is_old_index(current) {
            // What: an old index is its folder's own module, with no file suffix.
            base = folders_of(current);
            break;
        }
        // What: the declaration of the current file when one exists.
        let declaration: Option<&Declaration> = subjects.get(current);
        if let Some(found) = declaration
            && !followed.contains(&found.declaring_file)
        {
            // What: the module word this edge adds to the chain.
            let suffix: String = if is_sidecar(current) {
                stem_of(current)
            } else {
                match &found.module {
                    Some(module) => module.clone(),
                    None => stem_of(current),
                }
            };
            suffixes.push(suffix);
            let _ = followed.insert(current.to_string());
            current = found.declaring_file.as_str();
            continue;
        }
        // What: the chain of a file with no followable declaration.
        let mut fallback: Vec<String> = folders_of(current);
        // What: the file's own name, for the sidecar subject word when needed.
        let name: &str = file_name_of(current);
        if is_sidecar(current) {
            // What: a sidecar adds its subject's name before its own module.
            fallback.push(name[..name.len() - SIDECAR_ENDING.len()].to_string());
        }
        fallback.push(stem_of(current));
        base = fallback;
        break;
    }
    // What: the base chain followed by the suffixes from the declaring file down.
    let mut chain: Vec<String> = base;
    for suffix in suffixes.into_iter().rev() {
        chain.push(suffix);
    }
    return chain;
}

/// What:
///  The crate a file stands in and its path inside that crate.
/// Why:
///  A file under a lifted library's spelled folder belongs to that library,
///  and every other file belongs to the program crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crateAndPathOf({ pathUnderSource, crateOfSpelledFolder });
/// ```
pub fn crate_and_path_of(
    path_under_source: &str,
    crate_of_spelled_folder: &BTreeMap<String, String>,
) -> CrateAndPath {
    // What: the first segment, and everything after it when present.
    let mut pieces = path_under_source.splitn(2, '/');
    // What: the folder a lifted library is spelled as.
    let first: &str = pieces.next().unwrap_or("");
    // What: the remaining text inside that folder, empty when none remains.
    let rest: &str = pieces.next().unwrap_or("");
    if let Some(crate_name) = crate_of_spelled_folder.get(first) {
        return CrateAndPath {
            crate_name: crate_name.clone(),
            path: rest.to_string(),
        };
    }
    return CrateAndPath {
        crate_name: PROGRAM_CRATE.to_string(),
        path: path_under_source.to_string(),
    };
}
