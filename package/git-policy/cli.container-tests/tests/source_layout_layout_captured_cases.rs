//! Captured TypeScript layout layout cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod source_layout_corpus_support;

use source_layout_corpus_support::run_case;

/// Captured case:
/// allow-list-of.
#[test]
fn source_layout_allow_list_of() {
    run_case("allow-list-of");
}

/// Captured case:
/// block-of-full.
#[test]
fn source_layout_block_of_full() {
    run_case("block-of-full");
}

/// Captured case:
/// block-of-non-array-fields.
#[test]
fn source_layout_block_of_non_array_fields() {
    run_case("block-of-non-array-fields");
}

/// Captured case:
/// block-of-non-record.
#[test]
fn source_layout_block_of_non_record() {
    run_case("block-of-non-record");
}

/// Captured case:
/// block-of-partial.
#[test]
fn source_layout_block_of_partial() {
    run_case("block-of-partial");
}

/// Captured case:
/// crate-glob-of.
#[test]
fn source_layout_crate_glob_of() {
    run_case("crate-glob-of");
}

/// Captured case:
/// data-crate-names-rows-and-targets.
#[test]
fn source_layout_data_crate_names_rows_and_targets() {
    run_case("data-crate-names-rows-and-targets");
}

/// Captured case:
/// faults-of-block-full.
#[test]
fn source_layout_faults_of_block_full() {
    run_case("faults-of-block-full");
}

/// Captured case:
/// faults-of-block-missing-allow.
#[test]
fn source_layout_faults_of_block_missing_allow() {
    run_case("faults-of-block-missing-allow");
}

/// Captured case:
/// faults-of-block-no-globs.
#[test]
fn source_layout_faults_of_block_no_globs() {
    run_case("faults-of-block-no-globs");
}

/// Captured case:
/// faults-of-block-two-globs.
#[test]
fn source_layout_faults_of_block_two_globs() {
    run_case("faults-of-block-two-globs");
}

/// Captured case:
/// jsonc-blocks-comments-trailing-commas.
#[test]
fn source_layout_jsonc_blocks_comments_trailing_commas() {
    run_case("jsonc-blocks-comments-trailing-commas");
}

/// Captured case:
/// jsonc-blocks-invalid.
#[test]
fn source_layout_jsonc_blocks_invalid() {
    run_case("jsonc-blocks-invalid");
}

/// Captured case:
/// jsonc-blocks-not-array.
#[test]
fn source_layout_jsonc_blocks_not_array() {
    run_case("jsonc-blocks-not-array");
}

/// Captured case:
/// jsonc-blocks-string-with-slashes.
#[test]
fn source_layout_jsonc_blocks_string_with_slashes() {
    run_case("jsonc-blocks-string-with-slashes");
}

/// Captured case:
/// layout-blocks-all-covered-fixture.
#[test]
fn source_layout_layout_blocks_all_covered_fixture() {
    run_case("layout-blocks-all-covered-fixture");
}

/// Captured case:
/// layout-blocks-block-before-round.
#[test]
fn source_layout_layout_blocks_block_before_round() {
    run_case("layout-blocks-block-before-round");
}

/// Captured case:
/// layout-blocks-config-not-array.
#[test]
fn source_layout_layout_blocks_config_not_array() {
    run_case("layout-blocks-config-not-array");
}

/// Captured case:
/// layout-blocks-config-not-jsonc.
#[test]
fn source_layout_layout_blocks_config_not_jsonc() {
    run_case("layout-blocks-config-not-jsonc");
}

/// Captured case:
/// layout-blocks-live-configuration.
#[test]
fn source_layout_layout_blocks_live_configuration() {
    run_case("layout-blocks-live-configuration");
}

/// Captured case:
/// layout-blocks-missing-block-dependent-version-bump-check.
#[test]
fn source_layout_layout_blocks_missing_block_dependent_version_bump_check() {
    run_case("layout-blocks-missing-block-dependent-version-bump-check");
}

/// Captured case:
/// layout-blocks-missing-block-fix-packages-after-copying-a-folder.
#[test]
fn source_layout_layout_blocks_missing_block_fix_packages_after_copying_a_folder() {
    run_case("layout-blocks-missing-block-fix-packages-after-copying-a-folder");
}

/// Captured case:
/// layout-blocks-missing-block-parallel-work-within-a-budget.
#[test]
fn source_layout_layout_blocks_missing_block_parallel_work_within_a_budget() {
    run_case("layout-blocks-missing-block-parallel-work-within-a-budget");
}

/// Captured case:
/// layout-blocks-missing-block-starting-and-watching-programs.
#[test]
fn source_layout_layout_blocks_missing_block_starting_and_watching_programs() {
    run_case("layout-blocks-missing-block-starting-and-watching-programs");
}

/// Captured case:
/// layout-blocks-missing-list.
#[test]
fn source_layout_layout_blocks_missing_list() {
    run_case("layout-blocks-missing-list");
}

/// Captured case:
/// layout-blocks-missing-test-folders-block-in-repo-config.
#[test]
fn source_layout_layout_blocks_missing_test_folders_block_in_repo_config() {
    run_case("layout-blocks-missing-test-folders-block-in-repo-config");
}

/// Captured case:
/// layout-blocks-no-config.
#[test]
fn source_layout_layout_blocks_no_config() {
    run_case("layout-blocks-no-config");
}

/// Captured case:
/// layout-blocks-no-severity.
#[test]
fn source_layout_layout_blocks_no_severity() {
    run_case("layout-blocks-no-severity");
}

/// Captured case:
/// layout-blocks-other-glob.
#[test]
fn source_layout_layout_blocks_other_glob() {
    run_case("layout-blocks-other-glob");
}

/// Captured case:
/// layout-blocks-other-package-list.
#[test]
fn source_layout_layout_blocks_other_package_list() {
    run_case("layout-blocks-other-package-list");
}

/// Captured case:
/// layout-blocks-repeated-covered.
#[test]
fn source_layout_layout_blocks_repeated_covered() {
    run_case("layout-blocks-repeated-covered");
}

/// Captured case:
/// layout-blocks-severity-warn.
#[test]
fn source_layout_layout_blocks_severity_warn() {
    run_case("layout-blocks-severity-warn");
}

/// Captured case:
/// layout-blocks-two-packages.
#[test]
fn source_layout_layout_blocks_two_packages() {
    run_case("layout-blocks-two-packages");
}

/// Captured case:
/// layout-crate-ambiguous-program.
#[test]
fn source_layout_layout_crate_ambiguous_program() {
    run_case("layout-crate-ambiguous-program");
}

/// Captured case:
/// layout-crate-good.
#[test]
fn source_layout_layout_crate_good() {
    run_case("layout-crate-good");
}

/// Captured case:
/// layout-crate-no-manifest-paths.
#[test]
fn source_layout_layout_crate_no_manifest_paths() {
    run_case("layout-crate-no-manifest-paths");
}

/// Captured case:
/// lifts-good.
#[test]
fn source_layout_lifts_good() {
    run_case("lifts-good");
}

/// Captured case:
/// lifts-missing-file.
#[test]
fn source_layout_lifts_missing_file() {
    run_case("lifts-missing-file");
}

/// Captured case:
/// lifts-missing-list.
#[test]
fn source_layout_lifts_missing_list() {
    run_case("lifts-missing-list");
}

/// Captured case:
/// lifts-not-name-list.
#[test]
fn source_layout_lifts_not_name_list() {
    run_case("lifts-not-name-list");
}

/// Captured case:
/// lifts-not-object.
#[test]
fn source_layout_lifts_not_object() {
    run_case("lifts-not-object");
}

/// Captured case:
/// list-stands-directory.
#[test]
fn source_layout_list_stands_directory() {
    run_case("list-stands-directory");
}

/// Captured case:
/// list-stands-file.
#[test]
fn source_layout_list_stands_file() {
    run_case("list-stands-file");
}

/// Captured case:
/// list-stands-missing.
#[test]
fn source_layout_list_stands_missing() {
    run_case("list-stands-missing");
}

/// Captured case:
/// manifest-paths-empty-assignment.
#[test]
fn source_layout_manifest_paths_empty_assignment() {
    run_case("manifest-paths-empty-assignment");
}

/// Captured case:
/// manifest-paths-fixture.
#[test]
fn source_layout_manifest_paths_fixture() {
    run_case("manifest-paths-fixture");
}

/// Captured case:
/// manifest-paths-last-edition.
#[test]
fn source_layout_manifest_paths_last_edition() {
    run_case("manifest-paths-last-edition");
}

/// Captured case:
/// manifest-paths-no-edition.
#[test]
fn source_layout_manifest_paths_no_edition() {
    run_case("manifest-paths-no-edition");
}

/// Captured case:
/// manifest-paths-no-paths.
#[test]
fn source_layout_manifest_paths_no_paths() {
    run_case("manifest-paths-no-paths");
}

/// Captured case:
/// manifest-paths-tabs-and-spaces.
#[test]
fn source_layout_manifest_paths_tabs_and_spaces() {
    run_case("manifest-paths-tabs-and-spaces");
}

/// Captured case:
/// manifest-paths-unquoted-path.
#[test]
fn source_layout_manifest_paths_unquoted_path() {
    run_case("manifest-paths-unquoted-path");
}

/// Captured case:
/// packages-of-globs.
#[test]
fn source_layout_packages_of_globs() {
    run_case("packages-of-globs");
}

/// Captured case:
/// program-crate-none-alone.
#[test]
fn source_layout_program_crate_none_alone() {
    run_case("program-crate-none-alone");
}

/// Captured case:
/// program-crate-one.
#[test]
fn source_layout_program_crate_one() {
    run_case("program-crate-one");
}

/// Captured case:
/// program-crate-two-alone.
#[test]
fn source_layout_program_crate_two_alone() {
    run_case("program-crate-two-alone");
}

/// Captured case:
/// rule-of-missing.
#[test]
fn source_layout_rule_of_missing() {
    run_case("rule-of-missing");
}

/// Captured case:
/// rule-of-non-record-settings.
#[test]
fn source_layout_rule_of_non_record_settings() {
    run_case("rule-of-non-record-settings");
}

/// Captured case:
/// rule-of-present.
#[test]
fn source_layout_rule_of_present() {
    run_case("rule-of-present");
}

/// Captured case:
/// source-folder-empty.
#[test]
fn source_layout_source_folder_empty() {
    run_case("source-folder-empty");
}

/// Captured case:
/// source-folder-native.
#[test]
fn source_layout_source_folder_native() {
    run_case("source-folder-native");
}

/// Captured case:
/// source-folder-outside.
#[test]
fn source_layout_source_folder_outside() {
    run_case("source-folder-outside");
}

/// Captured case:
/// source-folder-root.
#[test]
fn source_layout_source_folder_root() {
    run_case("source-folder-root");
}

/// Captured case:
/// source-folder-two.
#[test]
fn source_layout_source_folder_two() {
    run_case("source-folder-two");
}

/// Captured case:
/// tree-file-link-left-out.
#[test]
fn source_layout_tree_file_link_left_out() {
    run_case("tree-file-link-left-out");
}

/// Captured case:
/// tree-links-not-descended.
#[test]
fn source_layout_tree_links_not_descended() {
    run_case("tree-links-not-descended");
}

/// Captured case:
/// tree-self-loop-link.
#[test]
fn source_layout_tree_self_loop_link() {
    run_case("tree-self-loop-link");
}

/// Captured case:
/// tree-utf16-code-unit-order.
#[test]
fn source_layout_tree_utf16_code_unit_order() {
    run_case("tree-utf16-code-unit-order");
}

/// Captured case:
/// under-source-root.
#[test]
fn source_layout_under_source_root() {
    run_case("under-source-root");
}

/// Captured case:
/// under-source-root-empty.
#[test]
fn source_layout_under_source_root_empty() {
    run_case("under-source-root-empty");
}
