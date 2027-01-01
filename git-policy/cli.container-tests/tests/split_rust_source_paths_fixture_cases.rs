//! Captured TypeScript split source path cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_rust_source_paths_support;

use split_rust_source_paths_support::run_case;

/// Captured case:
/// crate-and-path-of-lifted-and-program.
#[test]
fn crate_and_path_of_lifted_and_program() {
    run_case("crate-and-path-of-lifted-and-program");
}

/// Captured case:
/// declared-files-path-and-index-lines.
#[test]
fn declared_files_path_and_index_lines() {
    run_case("declared-files-path-and-index-lines");
}

/// Captured case:
/// module-chain-cycles-and-self-declarations.
#[test]
fn module_chain_cycles_and_self_declarations() {
    run_case("module-chain-cycles-and-self-declarations");
}

/// Captured case:
/// module-chain-path-declared-child-and-sidecars.
#[test]
fn module_chain_path_declared_child_and_sidecars() {
    run_case("module-chain-path-declared-child-and-sidecars");
}

/// Captured case:
/// module-chain-plain-old-index-and-sidecar.
#[test]
fn module_chain_plain_old_index_and_sidecar() {
    run_case("module-chain-plain-old-index-and-sidecar");
}

/// Captured case:
/// modules-standing-exclude-index-and-sidecar.
#[test]
fn modules_standing_exclude_index_and_sidecar() {
    run_case("modules-standing-exclude-index-and-sidecar");
}

/// Captured case:
/// movers-reading-data-bad-row.
#[test]
fn movers_reading_data_bad_row() {
    run_case("movers-reading-data-bad-row");
}

/// Captured case:
/// movers-reading-data-invalid-json.
#[test]
fn movers_reading_data_invalid_json() {
    run_case("movers-reading-data-invalid-json");
}

/// Captured case:
/// movers-reading-data-missing.
#[test]
fn movers_reading_data_missing() {
    run_case("movers-reading-data-missing");
}

/// Captured case:
/// movers-reading-decided-bad-row.
#[test]
fn movers_reading_decided_bad_row() {
    run_case("movers-reading-decided-bad-row");
}

/// Captured case:
/// movers-reading-group-bad-shelf.
#[test]
fn movers_reading_group_bad_shelf() {
    run_case("movers-reading-group-bad-shelf");
}

/// Captured case:
/// movers-reading-group-invalid-json.
#[test]
fn movers_reading_group_invalid_json() {
    run_case("movers-reading-group-invalid-json");
}

/// Captured case:
/// movers-reading-with-group-and-manifest.
#[test]
fn movers_reading_with_group_and_manifest() {
    run_case("movers-reading-with-group-and-manifest");
}

/// Captured case:
/// movers-reading-without-group-or-manifest.
#[test]
fn movers_reading_without_group_or_manifest() {
    run_case("movers-reading-without-group-or-manifest");
}

/// Captured case:
/// source-path-names.
#[test]
fn source_path_names() {
    run_case("source-path-names");
}

/// Captured case:
/// subjects-sidecar-path-line-wins-over-index.
#[test]
fn subjects_sidecar_path_line_wins_over_index() {
    run_case("subjects-sidecar-path-line-wins-over-index");
}

/// Captured case:
/// test-targets-manifest.
#[test]
fn test_targets_manifest() {
    run_case("test-targets-manifest");
}

/// Captured case:
/// test-targets-missing-manifest.
#[test]
fn test_targets_missing_manifest() {
    run_case("test-targets-missing-manifest");
}

/// Captured case:
/// where-each-target-folder-library-without-fields.
#[test]
fn where_each_target_folder_library_without_fields() {
    run_case("where-each-target-folder-library-without-fields");
}

/// Captured case:
/// where-each-target-folder-missing-file.
#[test]
fn where_each_target_folder_missing_file() {
    run_case("where-each-target-folder-missing-file");
}

/// Captured case:
/// where-each-target-folder-no-libraries.
#[test]
fn where_each_target_folder_no_libraries() {
    run_case("where-each-target-folder-no-libraries");
}

/// Captured case:
/// where-each-target-folder-no-target-folders.
#[test]
fn where_each_target_folder_no_target_folders() {
    run_case("where-each-target-folder-no-target-folders");
}

/// Captured case:
/// where-each-target-folder-not-json.
#[test]
fn where_each_target_folder_not_json() {
    run_case("where-each-target-folder-not-json");
}

/// Captured case:
/// where-each-target-folder-not-object.
#[test]
fn where_each_target_folder_not_object() {
    run_case("where-each-target-folder-not-object");
}

/// Captured case:
/// where-each-target-folder-row-shelf-not-text.
#[test]
fn where_each_target_folder_row_shelf_not_text() {
    run_case("where-each-target-folder-row-shelf-not-text");
}

/// Captured case:
/// where-each-target-folder-row-without-shelf.
#[test]
fn where_each_target_folder_row_without_shelf() {
    run_case("where-each-target-folder-row-without-shelf");
}

/// Captured case:
/// where-each-target-folder-scalar.
#[test]
fn where_each_target_folder_scalar() {
    run_case("where-each-target-folder-scalar");
}

/// Captured case:
/// where-each-target-folder-stands.
#[test]
fn where_each_target_folder_stands() {
    run_case("where-each-target-folder-stands");
}
