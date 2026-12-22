//! What:
//!  The published-name list of the crate and the module path a source file publishes from.
//! Why:
//!  Round eight matches a published byte test against a whole entry line,
//!  which is made of the file's module path,
//!  the kind and the function's name.
//!  The list is found beside the control of the crate's published surface.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { moduleNamesOf, modulePathOf, moduleRootOf, publishedKeyOf, publishedNamesOf } from './the-crate-split-rounds-left-published-names.ts';
//! ```

/// Import the shared crate-source record.
use crate::source_layout_repair_placement::RepairCrateSources;
/// Import the last path segment helper.
use crate::source_move_index_files_and_paths::last_segment;
/// Import the Node directory name helper.
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import the line,
/// path and text folding helpers.
use crate::split_printed_manifest_names_text_and_paths::{
    entry_lines,
    name_in_tree,
    one_line,
};
/// Import the ordered set of trimmed entry lines.
use std::collections::BTreeSet;
/// Import path types for the roots and the files.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The file name the crate's published names list carries.
/// Why:
///  The reading finds the list by this name beside the guard folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUBLISHED_NAMES_FILE = 'items_nameable_from_outside_release.txt';
/// ```
pub const PUBLISHED_NAMES_FILE: &str = "items_nameable_from_outside_release.txt";

/// What:
///  The folder the published-surface control and its list stand in.
/// Why:
///  A file with the list's name outside this folder is no list of the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUARD_FOLDER = 'source_guard';
/// ```
const GUARD_FOLDER: &str = "source_guard";

/// What:
///  The module path the list writes for the library root itself.
/// Why:
///  A name the library root publishes has no module name before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ROOT = 'crate';
/// ```
pub const THE_ROOT: &str = "crate";

/// What:
///  The kind word a byte test takes in the published list.
/// Why:
///  Round eight only excuses a published function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FUNCTION_KIND = 'fn';
/// ```
pub const FUNCTION_KIND: &str = "fn";

/// What:
///  The separator between the module names of one module path.
/// Why:
///  Both the published key and the module path join names with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MODULE_SEPARATOR = '::';
/// ```
const MODULE_SEPARATOR: &str = "::";

/// What:
///  The file names a module folder's index carries.
/// Why:
///  An index file publishes its folder's module and no module of its own file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INDEX_FILE_NAMES = ['mod.rs', 'lib.rs', 'main.rs'];
/// ```
const INDEX_FILE_NAMES: &[&str] = &["mod.rs", "lib.rs", "main.rs"];

/// What:
///  Every entry line of the published list and why no list could be read.
/// Why:
///  A missing or unreadable list is a refusal a reading prints rather than an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PublishedNames = { entries: ReadonlySet<string>; problem?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedNames {
    /// Every entry line,
    /// trimmed as the list writes it.
    pub entries: BTreeSet<String>,
    /// Why no list could be read,
    /// absent when one was read.
    pub problem: Option<String>,
}

/// What:
///  The folder one crate's module paths are read from:
///  the folder of the shallowest `lib.rs` under the crate's sources.
/// Why:
///  A crate keeping the `native` level reads its module paths from it,
///  and a tree holding no `lib.rs` reads its source root as the module root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleRootOf({ sources, sourceRoot }: { sources: CrateSources; sourceRoot: string }): string
/// ```
pub fn module_root_of(
    sources: &RepairCrateSources,
    source_root: &Path,
) -> PathBuf {
    // The library root folder found so far.
    let mut root_folder: String = source_root.to_string_lossy().into_owned();
    // How many folders deep the shallowest library root stands.
    let mut root_depth: usize = usize::MAX;
    for file in &sources.files {
        if last_segment(file.as_str()) != "lib.rs" {
            continue;
        }
        // The folder the file stands in.
        let folder: String = dirname_of(file.as_str());
        // The folder's path below the source root.
        let under: String = name_in_tree(source_root, Path::new(folder.as_str()));
        // How many folders deep that is, the source root itself being none.
        let depth: usize = if under.is_empty() {
            0
        } else {
            under.split('/').count()
        };
        if depth >= root_depth {
            continue;
        }
        root_folder = folder;
        root_depth = depth;
    }
    return PathBuf::from(root_folder);
}

/// What:
///  The module names one source file publishes from the crate's library root.
/// Why:
///  A published key names every module between the root and the file's own item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleNamesOf({ sources, sourceRoot, source }: { sources: CrateSources; sourceRoot: string; source: string }): readonly string[]
/// ```
pub fn module_names_of(
    sources: &RepairCrateSources,
    source_root: &Path,
    source: &Path,
) -> Vec<String> {
    // The file's path under the folder the module paths are read from.
    let under: String = name_in_tree(&module_root_of(sources, source_root), source);
    // The names of the modules the file stands inside, its own name last.
    let names: Vec<String> = under
        .split('/')
        .map(|part| return part.to_string())
        .collect();
    // The file's own name, which is kept only where it names a module of its own.
    let own: String = names.last().cloned().unwrap_or_default();
    // Whether the file is its folder's index file.
    let is_index: bool = own.ends_with(".rs") && INDEX_FILE_NAMES.contains(&own.as_str());
    // The names kept before the extension is taken off.
    let kept: Vec<String> = if is_index {
        names[..names.len() - 1].to_vec()
    } else {
        names
    };
    return kept
        .iter()
        .map(|name| {
            return name
                .strip_suffix(".rs")
                .unwrap_or(name.as_str())
                .to_string();
        })
        .collect();
}

/// What:
///  The module path one source file publishes from the crate's library root.
/// Why:
///  The published list writes the path with `::` between names and `crate` for the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modulePathOf({ sources, sourceRoot, source }: { sources: CrateSources; sourceRoot: string; source: string }): string
/// ```
pub fn module_path_of(
    sources: &RepairCrateSources,
    source_root: &Path,
    source: &Path,
) -> String {
    // The names of the modules between the root and the file's own item.
    let names: Vec<String> = module_names_of(sources, source_root, source);
    if names.is_empty() {
        return THE_ROOT.to_string();
    }
    return names.join(MODULE_SEPARATOR);
}

/// What:
///  The entry line a function of one file would take in the published list.
/// Why:
///  The list compares whole entry lines,
///  so the line matches both module path and name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishedKeyOf({ sources, sourceRoot, source, name }: ...): string
/// ```
pub fn published_key_of(
    sources: &RepairCrateSources,
    source_root: &Path,
    source: &Path,
    name: &str,
) -> String {
    // The module path the file publishes from.
    let path: String = module_path_of(sources, source_root, source);
    return format!("{path} {FUNCTION_KIND} {name}");
}

/// What:
///  Read the published names out of the list beside the crate's published-surface control.
/// Why:
///  Round eight asks whether a declaration is published,
///  and a missing or unreadable list is answered as a refusal the printed line carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishedNamesOf({ root, sources }: { root: string; sources: CrateSources }): PublishedNames
/// ```
pub fn published_names_of(
    root: &Path,
    sources: &RepairCrateSources,
) -> PublishedNames {
    // The list the walk reached, when one stands in the guard's own folder.
    let mut listed: Option<&String> = None;
    for file in &sources.files {
        if last_segment(file.as_str()) != PUBLISHED_NAMES_FILE {
            continue;
        }
        if last_segment(dirname_of(file.as_str()).as_str()) != GUARD_FOLDER {
            continue;
        }
        listed = Some(file);
        break;
    }
    let list_file: &String = match listed {
        Some(found) => found,
        None => {
            return PublishedNames {
                entries: BTreeSet::new(),
                problem: Some(format!(
                    "no list of published names stands in the crate's {GUARD_FOLDER} folder ({PUBLISHED_NAMES_FILE})"
                )),
            };
        }
    };
    let list_path: &Path = Path::new(list_file.as_str());
    return match std::fs::read_to_string(list_path) {
        Ok(text) => PublishedNames {
            entries: entry_lines(text.as_str()).into_iter().collect(),
            problem: None,
        },
        Err(error) => {
            // The list's path as the refusal names it.
            let named: String = name_in_tree(root, list_path);
            // The operating system's sentence folded onto one line.
            let detail: String = one_line(error.to_string().as_str());
            PublishedNames {
                entries: BTreeSet::new(),
                problem: Some(format!("{named} could not be read: {detail}")),
            }
        }
    };
}
