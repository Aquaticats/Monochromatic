//! Captured TypeScript repair layout cases replayed against the Rust port.
//!
//! The layout fields `names` and `testFiles` are compared;
//! the captured `programPaths` field waits on the crate-split library use counter,
//! which is reported as a missing caller dependency.

use monochromatic_empty_home as _;

mod source_layout_corpus_support;

use git_policy_cli_container_tests::source_layout_repair_library_tests::library_test_files_of;
use source_layout_corpus_support::run_case;
use std::path::{
    Path,
    PathBuf,
};

/// Captured case:
/// repair-lifted-up.
#[test]
fn source_layout_repair_lifted_up() {
    run_case("repair-lifted-up");
}

/// Every test file that stands in the repair library's source folder now is found,
/// under its own name.
/// Why no captured list:
///  a list of the names turned red with every test file somebody added,
///  while a file the reader passes over is what this control is for,
///  so the names are read from the folder at the run.
#[test]
fn source_layout_repair_live_library_tests() {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut standing: Vec<String> = Vec::new();
    let mut folders: Vec<PathBuf> =
        vec![root.join("package/fix-packages-after-copying-a-folder/core-rust/src")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder.as_path()).expect("a source folder can be listed") {
            let path: PathBuf = entry.expect("an entry of a source folder").path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let name: String = path
                .file_name()
                .expect("a file has a name")
                .to_string_lossy()
                .into_owned();
            if let Some(module) = name.strip_suffix(".rs")
                && module.ends_with("_tests")
            {
                standing.push(module.to_owned());
            }
        }
    }
    standing.sort();
    assert!(
        !standing.is_empty(),
        "the repair library has test files to compare"
    );
    let found = library_test_files_of(root.as_path(), "fix-packages-after-copying-a-folder")
        .expect("the layout of the repair library is read");
    let mut names: Vec<String> = found.names.clone();
    names.sort();
    assert_eq!(
        names, standing,
        "each test file in the folder is found once"
    );
    assert_eq!(
        found.test_files,
        standing.len(),
        "the count is that of the names"
    );
}

/// Captured case:
/// repair-live-toolchain-file-placing.
#[test]
fn source_layout_repair_live_toolchain_file_placing() {
    run_case("repair-live-toolchain-file-placing");
}

/// Captured case:
/// repair-no-program-level.
#[test]
fn source_layout_repair_no_program_level() {
    run_case("repair-no-program-level");
}

/// Captured case:
/// repair-no-program-up.
#[test]
fn source_layout_repair_no_program_up() {
    run_case("repair-no-program-up");
}

/// Captured case:
/// repair-none-up.
#[test]
fn source_layout_repair_none_up() {
    run_case("repair-none-up");
}

/// Captured case:
/// repair-program-paths-level.
#[test]
fn source_layout_repair_program_paths_level() {
    run_case("repair-program-paths-level");
}

/// Captured case:
/// repair-program-paths-up.
#[test]
fn source_layout_repair_program_paths_up() {
    run_case("repair-program-paths-up");
}
