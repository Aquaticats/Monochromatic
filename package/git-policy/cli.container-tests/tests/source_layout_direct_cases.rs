//! Direct Rust controls for layout branches the captured cases do not reach.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::source_layout_crate_names::program_crate;
use git_policy_cli_container_tests::source_layout_layout_block::LAYOUT_BLOCK_PREFIX;
use git_policy_cli_container_tests::source_layout_layout_blocks::layout_blocks_reading_of;
use git_policy_cli_container_tests::source_layout_lifted_crates::read_lifted_crates;
use git_policy_cli_container_tests::source_layout_manifest_paths::manifest_paths;
use git_policy_cli_container_tests::source_layout_rust_module::rust_source_file_of_module;
use git_policy_cli_container_tests::source_layout_source_tree::source_tree_files;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

fn scratch() -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("source-layout-direct-cases");
    fs::create_dir_all(&parent).expect("direct-case scratch parent is created");
    return tempfile::Builder::new()
        .prefix("direct-")
        .tempdir_in(parent)
        .expect("direct-case scratch folder is created");
}

#[test]
fn source_layout_manifest_empty_and_malformed_lines_do_not_panic() {
    let empty = manifest_paths("");
    assert!(empty.paths.is_empty());
    assert_eq!(empty.edition, "");
    let malformed = manifest_paths("[lib]\npath = \"\n=\"\n[profile]\nedition = \"\"\n");
    assert!(malformed.paths.is_empty());
    assert_eq!(malformed.edition, "");
}

#[test]
fn source_layout_program_crate_refuses_two_alone_names_from_duplicates() {
    let error = program_crate(&["a".to_string(), "a".to_string()], &[], &[])
        .expect_err("two alone names are refused");
    assert_eq!(error.name(), "SourceLayoutError");
    assert!(error.message().contains("leaves 2 (a, a)"));
}

#[test]
fn source_layout_source_tree_reports_a_missing_root() {
    let folder = scratch();
    let error =
        source_tree_files(&folder.path().join("missing")).expect_err("a missing root is an error");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn source_layout_module_reader_reports_a_missing_manifest() {
    let folder = scratch();
    let error = rust_source_file_of_module(folder.path(), "a_module")
        .expect_err("a missing manifest is an error");
    assert_eq!(error.name(), "Error");
    assert!(error.message().contains("Cargo.toml"));
}

#[test]
fn source_layout_lifted_crates_keeps_invalid_json_as_a_syntax_error() {
    let folder = scratch();
    let path = folder.path().join("lifts.json");
    fs::write(&path, "not json\n").expect("invalid lifts fixture is written");
    let error = read_lifted_crates(&path).expect_err("invalid JSON is refused");
    assert_eq!(error.name(), "SyntaxError");
}

#[test]
fn source_layout_layout_blocks_reports_a_shape_fault_and_a_missing_covered_block() {
    let folder = scratch();
    let block = format!(
        "[{{\"name\":\"{LAYOUT_BLOCK_PREFIX}disposable-test-folders\",\"files\":[\"package/disposable-test-folders/core-rust/**/*.rs\",\"package/other/core-rust/**/*.rs\"],\"rules\":{{}}}}]"
    );
    fs::write(folder.path().join("monochromatic-lint.config.jsonc"), block)
        .expect("configuration fixture is written");
    let reading = layout_blocks_reading_of(folder.path(), &["disposable-test-folders"]);
    assert!(reading.covered.is_empty());
    assert_eq!(reading.faults.len(), 2);
    assert!(
        reading.faults[0]
            .message
            .contains("names 2 package folders")
    );
    assert!(reading.faults[1].message.contains("no block of"));
}
