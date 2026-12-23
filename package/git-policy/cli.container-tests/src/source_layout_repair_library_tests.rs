//! What:
//!  The repair library's test files,
//!  wherever the placement data and its lift have put them,
//!  with the module name each file holds.
//! Why:
//!  The repair library's control is about those files naming no program module,
//!  and this layout step is the part that reaches them and their names.
//!  The program-use counter is a separate dependency,
//!  reported unported.
//!  Captured from `package/git-policy/cli/bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // programPathsOfTheLibrarysTestFiles({ root, library }) layout half
//! ```

/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the repair placement reader.
use crate::source_layout_repair_placement::repair_placement_of;
/// Import the repair layout failure.
use crate::source_layout_repair_error::RepairLayoutError;
/// Import lifted library sources.
use crate::source_layout_lifted_library_sources::{
    lifted_library_files_of,
    read_lifted_library_sources,
};
/// Import the module name helper for paths under a source root.
use crate::crate_loop_placement_rows_helpers::module_of;
/// Import Node's relative path calculation.
use crate::source_layout_node_paths::relative_posix;
/// Import the sidecar predicate.
use crate::source_placement_the_names_of_a_file::is_sidecar;

/// What:
///  One test file of a library,
///  with the facts a use counter needs.
/// Why:
///  A caller that counts program uses gets the file text and module name without walking the tree again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LibraryTestFile = { library: string; file: string; under: string; module: string; text: string; lifted: boolean };
/// ```
#[derive(Debug, Clone)]
pub struct LibraryTestFile {
    // The library the file belongs to.
    pub library: String,
    // The file's absolute path.
    pub file: String,
    // The file's path as the reading names it.
    pub under: String,
    // The module name the file holds.
    pub module: String,
    // The file's whole text.
    pub text: String,
    // Whether the file stands in the library's lifted package.
    pub lifted: bool,
}

/// What:
///  The library's test files and their module names.
/// Why:
///  The layout reader answers the count and names a control asserts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LibraryTestFiles = { testFiles: number; names: string[]; files: LibraryTestFile[] };
/// ```
#[derive(Debug, Clone, Default)]
pub struct LibraryTestFiles {
    // How many test files the library holds.
    pub test_files: usize,
    // Their module names, in the order the reads found them.
    pub names: Vec<String>,
    // Each test file with the facts a use counter needs.
    pub files: Vec<LibraryTestFile>,
}

/// What:
///  Read the repair library's test files from the crate and its lifted package.
/// Why:
///  Names and count are read from the layout alone,
///  while program uses wait on the unported library use counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// programPathsOfTheLibrarysTestFiles({ root, library }).names;
/// ```
pub fn library_test_files_of(
    root: &Path,
    library: &str,
) -> Result<LibraryTestFiles, RepairLayoutError> {
    let placement = repair_placement_of(root)?;
    let mut files: Vec<LibraryTestFile> = Vec::new();
    // Test files the placement data places in this library.
    for file in &placement.files {
        if !file.sidecar {
            continue;
        }
        let row = match placement.row_of(file)? {
            Some(found) => found,
            None => continue,
        };
        if row.crate_name != library {
            continue;
        }
        let absolute: PathBuf = placement.source_root.join(file.path.as_str());
        files.push(LibraryTestFile {
            library: library.to_string(),
            file: absolute.to_string_lossy().into_owned(),
            under: file.path.clone(),
            module: module_of(file.path.as_str()),
            text: file.text.clone(),
            lifted: false,
        });
    }
    // Test files of the library's lifted package.
    let libraries = read_lifted_library_sources(root)?;
    let root_text: String = root.to_string_lossy().into_owned();
    for lifted in lifted_library_files_of(&libraries) {
        if lifted.library != library {
            continue;
        }
        let under: String = relative_posix(root_text.as_str(), lifted.file.as_str());
        if !is_sidecar(under.as_str()) {
            continue;
        }
        files.push(LibraryTestFile {
            library: library.to_string(),
            file: lifted.file,
            module: module_of(under.as_str()),
            under,
            text: lifted.text,
            lifted: true,
        });
    }
    // The module names in the same order.
    let names: Vec<String> = files
        .iter()
        .map(|one| return one.module.clone())
        .collect();
    let test_files: usize = files.len();
    return Ok(LibraryTestFiles {
        test_files,
        names,
        files,
    });
}
