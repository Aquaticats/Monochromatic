//! What:
//!  Reading one source folder's files,
//!  the crate's `#[path]` declarations and its manifest roots.
//! Why:
//!  A sidecar's subject is found from a `#[path]` line,
//!  an index `mod` line or a name,
//!  and the walk enters each folder once and never descends a link.
//!  The crate root and folder are injected so fixtures name their own tree.
//!  Captured from `native-source-folder-placement-reading-the-source-tree.ts` and `source-tree-files.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { pathDeclarationsIn, readPathDeclarations, readSourceFiles, theLastDeclarerOfEachName } from './native-source-folder-placement-reading-the-source-tree.ts';
//! ```

/// Import the data refusal,
/// source file record and answer type.
use crate::source_placement::{
    PlacementDataError,
    ReadSourceFilesAnswer,
    SourceFile,
};
/// Import the manifest test-target roots.
use crate::source_placement_reading_the_crates_manifest::test_target_roots_of;
/// Import the two file-name predicates used here.
use crate::source_placement_the_names_of_a_file::{
    is_sidecar,
    module_of_file,
};
/// Import sorted maps for declarations and the test target set.
use std::collections::BTreeMap;
/// Import the sorted set that holds the manifest's test target root paths.
///
/// What:
///     `BTreeSet<String>` is a sorted set of owned strings in one balanced tree;
///     its siblings `HashSet` keep no order and `Vec` keeps duplicates.
/// Why:
///     `test_target_roots_of` answers a set the walk looks a file's path up in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const testTargets = new Set<string>();
/// ```
use std::collections::BTreeSet;
/// Import filesystem entry types for the no-link walk.
use std::fs;
/// Import paths for injected roots and relative source paths.
use std::path::Path;
/// Import the owned path buffer the walk collects its files in.
///
/// What:
///     `PathBuf` is an owned,
///     growable filesystem path,
///     and `Path` is its borrowed sibling;
///     `Vec<PathBuf>` holds one per file the walk found.
/// Why:
///     the walk returns its files after its frames end,
///     so each path must own its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files: string[] = [];
/// ```
use std::path::PathBuf;

/// Every regular file below one folder,
/// in sorted path text order,
/// never descending a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sourceTreeFiles({ root }: { root: string }): Promise<string[]>
/// ```
pub fn source_tree_files(root: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    // Files found in the walk before sorting.
    let mut files: Vec<PathBuf> = Vec::new();
    files_under(root, &mut files)?;
    files.sort_by(|left, right| return left.to_string_lossy().cmp(&right.to_string_lossy()));
    return Ok(files);
}

/// Every regular file below one folder,
/// in the order folders were read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function filesUnder({ folder }: { folder: string }): Promise<string[]>
/// ```
fn files_under(
    folder: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), std::io::Error> {
    // Names and file types the folder holds.
    let entries = fs::read_dir(folder)?;
    // Real folders below this one, never links.
    let mut deeper: Vec<PathBuf> = Vec::new();
    for entry_result in entries {
        let found_entry = entry_result?;
        // The entry's path.
        let path: PathBuf = found_entry.path();
        // The entry's type without following a link.
        let file_type = found_entry.file_type()?;
        if file_type.is_dir() {
            deeper.push(path);
        } else if file_type.is_file() {
            files.push(path);
        }
    }
    for child_folder in deeper {
        files_under(&child_folder, files)?;
    }
    return Ok(());
}

/// Every `#[path = "..."]` name of one source text,
/// in the order it writes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathNamesIn({ text }: { text: string }): string[]
/// ```
fn path_names_in(text: &str) -> Vec<String> {
    // The words the attribute opens with.
    let opens: &str = "#[path = \"";
    // The names found so far.
    let mut names: Vec<String> = Vec::new();
    // Where the next search begins.
    let mut from_search: usize = 0;
    loop {
        // Where the attribute opens next, when it opens.
        let at: Option<usize> = text[from_search..].find(opens);
        let start: usize = match at {
            Some(offset) => from_search + offset,
            None => break,
        };
        // Where the name begins.
        let from: usize = start + opens.len();
        // Where the name's closing quote stands, when the attribute has one.
        if let Some(offset) = text[from..].find('"') {
            let close: usize = from + offset;
            if close > from
                && text.as_bytes().get(close + 1).copied() == Some(b']')
            {
                names.push(text[from..close].to_string());
            }
        }
        from_search = from;
    }
    return names;
}

/// The declaring files' paths for each declared name,
/// in the walk's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathDeclarationsIn({ files }: { files: { path: string; text: string }[] }): Map<string, string[]>
/// ```
pub fn path_declarations_in(
    files: &[(String, String)]
) -> BTreeMap<String, Vec<String>> {
    // Declaring files per name.
    let mut declarers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (path, text) in files {
        for name in path_names_in(text) {
            let entry = declarers.entry(name).or_default();
            entry.push(path.clone());
        }
    }
    return declarers;
}

/// Every `#[path]` line of the crate's sources,
/// read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readPathDeclarations({ crateRoot }: { crateRoot: string }): Promise<Map<string, string[]>>
/// ```
pub fn read_path_declarations(
    crate_root: &Path
) -> Result<BTreeMap<String, Vec<String>>, std::io::Error> {
    // The source root the walk enters.
    let source_root: PathBuf = crate_root.join("src");
    // Every file of the crate's source tree.
    let all_paths: Vec<PathBuf> = source_tree_files(&source_root)?;
    // The sources asked for a `#[path]` line, with their relative paths and text.
    let mut sources: Vec<(String, String)> = Vec::new();
    for path in all_paths {
        if path.to_string_lossy().ends_with(".rs") {
            let text: String = fs::read_to_string(&path)?;
            let relative: String = path
                .strip_prefix(&source_root)
                .unwrap_or(path.as_path())
                .to_string_lossy()
                .replace('\\', "/");
            sources.push((relative, text));
        }
    }
    return Ok(path_declarations_in(&sources));
}

/// The one declaring file of each `#[path]` name,
/// keeping the last in walk order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLastDeclarerOfEachName({ declarers }: { declarers: Map<string, string[]> }): Map<string, string>
/// ```
pub fn the_last_declarer_of_each_name(
    declarers: &BTreeMap<String, Vec<String>>
) -> BTreeMap<String, String> {
    // The declaring file of each name.
    let mut declarations: BTreeMap<String, String> = BTreeMap::new();
    for (name, declaring) in declarers {
        let last: String = declaring.last().cloned().unwrap_or_default();
        declarations.insert(name.clone(), last);
    }
    return declarations;
}

/// Read the files of one source folder with their text and path declarations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readSourceFiles({ crateRoot, folder }: { crateRoot: string; folder: string }): Promise<ReadSourceFilesAnswer>
/// ```
pub fn read_source_files(
    crate_root: &Path,
    folder: &str,
) -> Result<ReadSourceFilesAnswer, PlacementDataError> {
    let folder_path: PathBuf = crate_root.join("src").join(folder);
    // The folder's files, refused with a sentence when the folder is missing.
    let paths: Vec<PathBuf> = match source_tree_files(&folder_path) {
        Ok(found) => found,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Err(PlacementDataError::new(format!(
                    "the source folder '{folder}' is not in this crate: '{}' holds nothing",
                    folder_path.to_string_lossy()
                )));
            }
            return Err(PlacementDataError::new(format!(
                "the source folder '{folder}' could not be read: {error}"
            )));
        }
    };
    // The test target roots the manifest names.
    let test_targets: BTreeSet<String> = match test_target_roots_of(crate_root) {
        Ok(found) => found,
        Err(message) => return Err(PlacementDataError::new(message)),
    };
    // Every file whose `#[path]` line names each name.
    let declarers: BTreeMap<String, Vec<String>> = match read_path_declarations(crate_root) {
        Ok(found) => found,
        Err(error) => {
            return Err(PlacementDataError::new(format!(
                "the `#[path]` declarations of '{folder}' could not be read: {error}"
            )));
        }
    };
    // The folder's Rust files in the walk's order.
    let mut files: Vec<SourceFile> = Vec::new();
    for path in paths {
        let path_text: String = path.to_string_lossy().into_owned();
        if !path_text.ends_with(".rs") {
            continue;
        }
        // The file's path below the walked source folder.
        let below: String = path
            .strip_prefix(&folder_path)
            .unwrap_or(path.as_path())
            .to_string_lossy()
            .replace('\\', "/");
        // The file's path under `src/`.
        let under_source: String = format!("{folder}/{below}");
        // The file's whole text.
        let text: String = match fs::read_to_string(&path) {
            Ok(read) => read,
            Err(error) => {
                return Err(PlacementDataError::new(format!(
                    "the source file '{under_source}' could not be read: {error}"
                )));
            }
        };
        // The module name the file name gives.
        let module: String = module_of_file(&path_text);
        // The declarers of this module's `#[path]` name, if any.
        let declared_by: Vec<String> = match declarers.get(&format!("{module}.rs")) {
            Some(found) => found.clone(),
            None => Vec::new(),
        };
        files.push(SourceFile {
            path: under_source.clone(),
            module,
            text,
            sidecar: is_sidecar(&path_text),
            test_target: test_targets.contains(&under_source),
            declared_by,
        });
    }
    return Ok(ReadSourceFilesAnswer {
        files,
        declarations: the_last_declarer_of_each_name(&declarers),
    });
}
