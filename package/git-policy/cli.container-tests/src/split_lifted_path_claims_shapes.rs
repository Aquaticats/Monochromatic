//! What:
//!  The target path,
//!  empty expected files,
//!  unplaced-file sentence and missing-file list of a lifted file claim.
//! Why:
//!  These pure shapes answer where one row puts a file inside a library's
//!  package and how its line speaks about missing files.
//!  Captured from
//!  `the-crate-split-rounds-left-the-path-a-lifted-file-stands-at-shapes-and-paths.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // noExpectedFiles, libraryTargetPathOf, unplacedFilesSentenceOf, pathsNoFileStandsAtOf
//! ```

/// Import the shared file placement and target path helpers.
use crate::split_file_placement::{
    PlacementRow,
    target_path_of,
};
/// Import the shared source path names.
use crate::split_rust_source_paths::module_of;
/// Import the source folder constant and regular-file probe.
use crate::split_placement_inputs::{
    SOURCE_FOLDER,
    exists,
};
/// Import the shared few-name formatter.
use crate::split_syntax_in_code_lines::first_few;
/// Import this group's path records.
use crate::split_lifted_path_claims_types::{
    ExpectedFiles,
    PlacedPath,
};
/// Import the tree-relative path namer.
use crate::split_lifted_path_claims_conversions::tree_name_of;
/// Import the target folder standing record.
use crate::split_rust_source_paths::WhereEachTargetFolderStands;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  An empty expected-file set for a tree whose shelf file could not be read.
/// Why:
///  No place is known,
///  so a line asks for no path and blames no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noExpectedFiles(): ExpectedFiles {
///   return { paths: [], count: 0, missingShelves: [] };
/// }
/// ```
pub fn no_expected_files() -> ExpectedFiles {
    return ExpectedFiles {
        paths: Vec::new(),
        count: 0,
        missing_shelves: Vec::new(),
    };
}

/// What:
///  The path one row gives a file inside a library's package.
/// Why:
///  The shelf names the folder and the row names the file,
///  while a row naming no file keeps its key's module name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libraryTargetPathOf({ row, key, stands, level }): PlacedPath
/// ```
pub fn library_target_path_of(
    row: &PlacementRow,
    key: &str,
    stands: &WhereEachTargetFolderStands,
    level: &str,
) -> PlacedPath {
    // Where the row's target folder stands and its file name.
    let target = target_path_of(row, &stands.stands);
    if let Some(missing) = target.missing {
        return PlacedPath {
            path: None,
            missing: Some(missing),
        };
    }
    // The file name the row keeps,
    // its own when named and its key's module name otherwise.
    let file: String = if target.file.is_empty() {
        file_name_of_key(key, level, stands)
    } else {
        target.file
    };
    // The path segments with empty pieces left out.
    let mut segments: Vec<String> = Vec::new();
    if !SOURCE_FOLDER.is_empty() {
        segments.push(SOURCE_FOLDER.to_string());
    }
    if !target.folder.is_empty() {
        segments.push(target.folder);
    }
    if !file.is_empty() {
        segments.push(file);
    }
    return PlacedPath {
        path: Some(segments.join("/")),
        missing: None,
    };
}

// The file name a row naming no file keeps from its key's last module.
fn file_name_of_key(
    key: &str,
    level: &str,
    stands: &WhereEachTargetFolderStands,
) -> String {
    // The key with the level's own segment taken off when it carries it.
    let prefix: String = format!("{level}/");
    let under: &str = if level.is_empty() || !key.starts_with(prefix.as_str()) {
        key
    } else {
        match key.get(prefix.len()..) {
            Some(rest) => rest,
            None => key,
        }
    };
    // The module the key's last segment names.
    let module: String = module_of(under);
    // Ask the placement rule for the Rust ending so it stays defined once.
    let target = target_path_of(
        &PlacementRow {
            crate_name: String::new(),
            folder: String::new(),
            file: module,
        },
        &stands.stands,
    );
    return target.file;
}

/// What:
///  The borrowed inputs of one unplaced-files sentence.
/// Why:
///  The caller supplies the expected set and missing paths without copying.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnplacedFilesSentenceInput = {
///   library: string; expected: ExpectedFiles;
///   pathsNoFileStandsAt: readonly string[];
///   shelfReadable: boolean; shelfProblem?: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct UnplacedFilesSentenceInput<'a> {
    /// The library's job name.
    pub library: &'a str,
    /// The expected paths and the shelves no row names.
    pub expected: &'a ExpectedFiles,
    /// The paths no regular file stands at.
    pub paths_no_file_stands_at: &'a [String],
    /// Whether the shelf file could be read.
    pub shelf_readable: bool,
    /// Why the shelf file could not be read,
    /// when it could not.
    pub shelf_problem: Option<&'a str>,
}

/// What:
///  The sentence a library's line owes for missing files,
///  and none when every file stands.
/// Why:
///  An unreadable shelf comes first,
///  then a shelf holding no row for a folder,
///  then the count of missing paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unplacedFilesSentenceOf(input): { sentence?: string }
/// ```
pub fn unplaced_files_sentence_of(
    input: UnplacedFilesSentenceInput<'_>
) -> Option<String> {
    if !input.shelf_readable {
        let problem: &str = input.shelf_problem.unwrap_or("no file names it");
        return Some(format!(
            "the file that names each target folder's shelf could not be read, so no path inside its package is known: {problem}"
        ));
    }
    if !input.expected.missing_shelves.is_empty() {
        return Some(format!(
            "the file that names each target folder's shelf holds no row for {}, so the place of that folder inside its package is unknown",
            first_few(input.expected.missing_shelves.as_slice())
        ));
    }
    if input.paths_no_file_stands_at.is_empty() {
        return None;
    }
    return Some(format!(
        "no file stands at {} of the {} paths the placing names for {} inside its package, first {}",
        input.paths_no_file_stands_at.len(),
        input.expected.count,
        input.library,
        first_few(input.paths_no_file_stands_at)
    ));
}

/// What:
///  The expected paths that no regular file stands at.
/// Why:
///  A missing file and a directory in its place are both absent for the lift,
///  and the answer names each from the repository root in asked order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsNoFileStandsAtOf({ root, paths }): readonly string[]
/// ```
pub fn paths_no_file_stands_at_of(
    root: &Path,
    paths: &[PathBuf],
) -> Vec<String> {
    // The paths no regular file stands at, in asked order.
    let mut missing: Vec<String> = Vec::new();
    for path in paths {
        if exists(path.as_path()) {
            continue;
        }
        missing.push(tree_name_of(root, path.as_path()));
    }
    return missing;
}
