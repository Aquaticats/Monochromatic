//! Captured TypeScript source-placement cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod source_placement_corpus_support;

use source_placement_corpus_support::run_case;

/// Captured case:
/// data-bad-folder-targets.
#[test]
fn data_bad_folder_targets() {
    run_case("data-bad-folder-targets");
}

/// Captured case:
/// data-bad-item-target.
#[test]
fn data_bad_item_target() {
    run_case("data-bad-item-target");
}

/// Captured case:
/// data-bad-row-shape.
#[test]
fn data_bad_row_shape() {
    run_case("data-bad-row-shape");
}

/// Captured case:
/// data-folder-row-not-list.
#[test]
fn data_folder_row_not_list() {
    run_case("data-folder-row-not-list");
}

/// Captured case:
/// data-items-and-filtered-fields.
#[test]
fn data_items_and_filtered_fields() {
    run_case("data-items-and-filtered-fields");
}

/// Captured case:
/// data-missing-after-section.
#[test]
fn data_missing_after_section() {
    run_case("data-missing-after-section");
}

/// Captured case:
/// data-missing-placements.
#[test]
fn data_missing_placements() {
    run_case("data-missing-placements");
}

/// Captured case:
/// data-valid-summary.
#[test]
fn data_valid_summary() {
    run_case("data-valid-summary");
}

/// Captured case:
/// decided-all-missing-folder-empty.
#[test]
fn decided_all_missing_folder_empty() {
    run_case("decided-all-missing-folder-empty");
}

/// Captured case:
/// decided-all-reads-every-file.
#[test]
fn decided_all_reads_every_file() {
    run_case("decided-all-reads-every-file");
}

/// Captured case:
/// decided-bad-row.
#[test]
fn decided_bad_row() {
    run_case("decided-bad-row");
}

/// Captured case:
/// decided-missing-file-empty.
#[test]
fn decided_missing_file_empty() {
    run_case("decided-missing-file-empty");
}

/// Captured case:
/// decided-not-object.
#[test]
fn decided_not_object() {
    run_case("decided-not-object");
}

/// Captured case:
/// decided-row.
#[test]
fn decided_row() {
    run_case("decided-row");
}

/// Captured case:
/// drops-nested-folder-mod-line.
#[test]
fn drops_nested_folder_mod_line() {
    run_case("drops-nested-folder-mod-line");
}

/// Captured case:
/// entry-folder-no-shelf.
#[test]
fn entry_folder_no_shelf() {
    run_case("entry-folder-no-shelf");
}

/// Captured case:
/// group-missing-shelf-refusal.
#[test]
fn group_missing_shelf_refusal() {
    run_case("group-missing-shelf-refusal");
}

/// Captured case:
/// group-shelf-and-library-paths.
#[test]
fn group_shelf_and_library_paths() {
    run_case("group-shelf-and-library-paths");
}

/// Captured case:
/// index-mod-line-sidecar.
#[test]
fn index_mod_line_sidecar() {
    run_case("index-mod-line-sidecar");
}

/// Captured case:
/// index-target-from-decided-rows.
#[test]
fn index_target_from_decided_rows() {
    run_case("index-target-from-decided-rows");
}

/// Captured case:
/// index-target-from-own-rows.
#[test]
fn index_target_from_own_rows() {
    run_case("index-target-from-own-rows");
}

/// Captured case:
/// level-decided-folder.
#[test]
fn level_decided_folder() {
    run_case("level-decided-folder");
}

/// Captured case:
/// level-one-target-folder.
#[test]
fn level_one_target_folder() {
    run_case("level-one-target-folder");
}

/// Captured case:
/// mod-lines-block-literal-body.
#[test]
fn mod_lines_block_literal_body() {
    run_case("mod-lines-block-literal-body");
}

/// Captured case:
/// names-and-path-helpers.
#[test]
fn names_and_path_helpers() {
    run_case("names-and-path-helpers");
}

/// Captured case:
/// nested-folder-one-target.
#[test]
fn nested_folder_one_target() {
    run_case("nested-folder-one-target");
}

/// Captured case:
/// nested-folder-several-targets.
#[test]
fn nested_folder_several_targets() {
    run_case("nested-folder-several-targets");
}

/// Captured case:
/// one-entry-split-folder.
#[test]
fn one_entry_split_folder() {
    run_case("one-entry-split-folder");
}

/// Captured case:
/// one-target-of-folder.
#[test]
fn one_target_of_folder() {
    run_case("one-target-of-folder");
}

/// Captured case:
/// parent-index-reads-no-nested-row.
#[test]
fn parent_index_reads_no_nested_row() {
    run_case("parent-index-reads-no-nested-row");
}

/// Captured case:
/// path-declarations-in.
#[test]
fn path_declarations_in() {
    run_case("path-declarations-in");
}

/// Captured case:
/// path-line-wins-over-index.
#[test]
fn path_line_wins_over_index() {
    run_case("path-line-wins-over-index");
}

/// Captured case:
/// refuses-block-comment-sidecar.
#[test]
fn refuses_block_comment_sidecar() {
    run_case("refuses-block-comment-sidecar");
}

/// Captured case:
/// refuses-body-sidecar.
#[test]
fn refuses_body_sidecar() {
    run_case("refuses-body-sidecar");
}

/// Captured case:
/// refuses-literal-sidecars.
#[test]
fn refuses_literal_sidecars() {
    run_case("refuses-literal-sidecars");
}

/// Captured case:
/// refuses-lonely-sidecar.
#[test]
fn refuses_lonely_sidecar() {
    run_case("refuses-lonely-sidecar");
}

/// Captured case:
/// refuses-missing-source-folder.
#[test]
fn refuses_missing_source_folder() {
    run_case("refuses-missing-source-folder");
}

/// Captured case:
/// refuses-mystery-module.
#[test]
fn refuses_mystery_module() {
    run_case("refuses-mystery-module");
}

/// Captured case:
/// refuses-sidecar-of-split-index.
#[test]
fn refuses_sidecar_of_split_index() {
    run_case("refuses-sidecar-of-split-index");
}

/// Captured case:
/// refuses-two-declarers.
#[test]
fn refuses_two_declarers() {
    run_case("refuses-two-declarers");
}

/// Captured case:
/// refuses-unheld-target-folder.
#[test]
fn refuses_unheld_target_folder() {
    run_case("refuses-unheld-target-folder");
}

/// Captured case:
/// refuses-unnamed-crate.
#[test]
fn refuses_unnamed_crate() {
    run_case("refuses-unnamed-crate");
}

/// Captured case:
/// retired-index-top-doc.
#[test]
fn retired_index_top_doc() {
    run_case("retired-index-top-doc");
}

/// Captured case:
/// row-before-any-rule.
#[test]
fn row_before_any_rule() {
    run_case("row-before-any-rule");
}

/// Captured case:
/// sidecar-by-name.
#[test]
fn sidecar_by_name() {
    run_case("sidecar-by-name");
}

/// Captured case:
/// sidecar-by-path-line.
#[test]
fn sidecar_by_path_line() {
    run_case("sidecar-by-path-line");
}

/// Captured case:
/// sidecar-of-split-index-by-own-row.
#[test]
fn sidecar_of_split_index_by_own_row() {
    run_case("sidecar-of-split-index-by-own-row");
}

/// Captured case:
/// source-files-summary.
#[test]
fn source_files_summary() {
    run_case("source-files-summary");
}

/// Captured case:
/// split-absolute-use.
#[test]
fn split_absolute_use() {
    run_case("split-absolute-use");
}

/// Captured case:
/// split-crate-path-use.
#[test]
fn split_crate_path_use() {
    run_case("split-crate-path-use");
}

/// Captured case:
/// split-folder-entry.
#[test]
fn split_folder_entry() {
    run_case("split-folder-entry");
}

/// Captured case:
/// split-foreign-use.
#[test]
fn split_foreign_use() {
    run_case("split-foreign-use");
}

/// Captured case:
/// split-function-refusal.
#[test]
fn split_function_refusal() {
    run_case("split-function-refusal");
}

/// Captured case:
/// split-index-folder.
#[test]
fn split_index_folder() {
    run_case("split-index-folder");
}

/// Captured case:
/// split-list-entry-continuation.
#[test]
fn split_list_entry_continuation() {
    run_case("split-list-entry-continuation");
}

/// Captured case:
/// split-multiline-use-reexports.
#[test]
fn split_multiline_use_reexports() {
    run_case("split-multiline-use-reexports");
}

/// Captured case:
/// split-no-preamble-report.
#[test]
fn split_no_preamble_report() {
    run_case("split-no-preamble-report");
}

/// Captured case:
/// split-receives-nothing-report.
#[test]
fn split_receives_nothing_report() {
    run_case("split-receives-nothing-report");
}

/// Captured case:
/// split-refused-list-entry.
#[test]
fn split_refused_list_entry() {
    run_case("split-refused-list-entry");
}

/// Captured case:
/// split-refused-private-use.
#[test]
fn split_refused_private_use() {
    run_case("split-refused-private-use");
}

/// Captured case:
/// split-renamed-module-attributes.
#[test]
fn split_renamed_module_attributes() {
    run_case("split-renamed-module-attributes");
}

/// Captured case:
/// split-rule.
#[test]
fn split_rule() {
    run_case("split-rule");
}

/// Captured case:
/// split-two-targets-order.
#[test]
fn split_two_targets_order() {
    run_case("split-two-targets-order");
}

/// Captured case:
/// split-unclosed-use-refusal.
#[test]
fn split_unclosed_use_refusal() {
    run_case("split-unclosed-use-refusal");
}

/// Captured case:
/// split-unplaced-module-refusal.
#[test]
fn split_unplaced_module_refusal() {
    run_case("split-unplaced-module-refusal");
}

/// Captured case:
/// split-unplaced-sidecar-refusal.
#[test]
fn split_unplaced_sidecar_refusal() {
    run_case("split-unplaced-sidecar-refusal");
}

/// Captured case:
/// split-whole-index.
#[test]
fn split_whole_index() {
    run_case("split-whole-index");
}

/// Captured case:
/// test-target-root.
#[test]
fn test_target_root() {
    run_case("test-target-root");
}
