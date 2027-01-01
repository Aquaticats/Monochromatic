//! Captured TypeScript source move model cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod source_move_model_corpus_support;

use source_move_model_corpus_support::run_case;

/// Captured case:
/// allow-line-answer-shape.
#[test]
fn case_allow_line_answer_shape() {
    run_case("allow-line-answer-shape");
}

/// Captured case:
/// allow-line-context-shape.
#[test]
fn case_allow_line_context_shape() {
    run_case("allow-line-context-shape");
}

/// Captured case:
/// allow-line-options-shape.
#[test]
fn case_allow_line_options_shape() {
    run_case("allow-line-options-shape");
}

/// Captured case:
/// constants.
#[test]
fn case_constants() {
    run_case("constants");
}

/// Captured case:
/// files-a-folder-keeps.
#[test]
fn case_files_a_folder_keeps() {
    run_case("files-a-folder-keeps");
}

/// Captured case:
/// files-leaving-with-named.
#[test]
fn case_files_leaving_with_named() {
    run_case("files-leaving-with-named");
}

/// Captured case:
/// files-of-target-folder.
#[test]
fn case_files_of_target_folder() {
    run_case("files-of-target-folder");
}

/// Captured case:
/// files-standing-beside.
#[test]
fn case_files_standing_beside() {
    run_case("files-standing-beside");
}

/// Captured case:
/// folder-maps-of.
#[test]
fn case_folder_maps_of() {
    run_case("folder-maps-of");
}

/// Captured case:
/// line-of-in-range.
#[test]
fn case_line_of_in_range() {
    run_case("line-of-in-range");
}

/// Captured case:
/// line-of-out-of-range.
#[test]
fn case_line_of_out_of_range() {
    run_case("line-of-out-of-range");
}

/// Captured case:
/// link-target-after-the-move.
#[test]
fn case_link_target_after_the_move() {
    run_case("link-target-after-the-move");
}

/// Captured case:
/// move-report-shape.
#[test]
fn case_move_report_shape() {
    run_case("move-report-shape");
}

/// Captured case:
/// nested-folder-rewrites-of.
#[test]
fn case_nested_folder_rewrites_of() {
    run_case("nested-folder-rewrites-of");
}

/// Captured case:
/// path-of-each-move.
#[test]
fn case_path_of_each_move() {
    run_case("path-of-each-move");
}

/// Captured case:
/// read-files-leaving-missing-file.
#[test]
fn case_read_files_leaving_missing_file() {
    run_case("read-files-leaving-missing-file");
}

/// Captured case:
/// read-files-leaving-named.
#[test]
fn case_read_files_leaving_named() {
    run_case("read-files-leaving-named");
}

/// Captured case:
/// read-files-leaving-split-refusal.
#[test]
fn case_read_files_leaving_split_refusal() {
    run_case("read-files-leaving-split-refusal");
}

/// Captured case:
/// read-files-leaving-whole.
#[test]
fn case_read_files_leaving_whole() {
    run_case("read-files-leaving-whole");
}

/// Captured case:
/// read-group-default.
#[test]
fn case_read_group_default() {
    run_case("read-group-default");
}

/// Captured case:
/// read-layout-default.
#[test]
fn case_read_layout_default() {
    run_case("read-layout-default");
}

/// Captured case:
/// read-layout-explicit.
#[test]
fn case_read_layout_explicit() {
    run_case("read-layout-explicit");
}

/// Captured case:
/// read-placement-refuses-item.
#[test]
fn case_read_placement_refuses_item() {
    run_case("read-placement-refuses-item");
}

/// Captured case:
/// read-placement-whole.
#[test]
fn case_read_placement_whole() {
    run_case("read-placement-whole");
}

/// Captured case:
/// read-placement-with-whole.
#[test]
fn case_read_placement_with_whole() {
    run_case("read-placement-with-whole");
}

/// Captured case:
/// read-target-blocks.
#[test]
fn case_read_target_blocks() {
    run_case("read-target-blocks");
}

/// Captured case:
/// refuse-rows-ok.
#[test]
fn case_refuse_rows_ok() {
    run_case("refuse-rows-ok");
}

/// Captured case:
/// refuse-rows-refuses.
#[test]
fn case_refuse_rows_refuses() {
    run_case("refuse-rows-refuses");
}

/// Captured case:
/// reported-indexes.
#[test]
fn case_reported_indexes() {
    run_case("reported-indexes");
}

/// Captured case:
/// sidecars-that-follow.
#[test]
fn case_sidecars_that_follow() {
    run_case("sidecars-that-follow");
}

/// Captured case:
/// staying-placement.
#[test]
fn case_staying_placement() {
    run_case("staying-placement");
}

/// Captured case:
/// target-folder-block-helpers.
#[test]
fn case_target_folder_block_helpers() {
    run_case("target-folder-block-helpers");
}

/// Captured case:
/// test-only-names-of.
#[test]
fn case_test_only_names_of() {
    run_case("test-only-names-of");
}

/// Captured case:
/// the-paths-of-a-move-leaving.
#[test]
fn case_the_paths_of_a_move_leaving() {
    run_case("the-paths-of-a-move-leaving");
}

/// Captured case:
/// the-paths-of-a-move-level-take.
#[test]
fn case_the_paths_of_a_move_level_take() {
    run_case("the-paths-of-a-move-level-take");
}

/// Captured case:
/// the-paths-of-a-move-nested.
#[test]
fn case_the_paths_of_a_move_nested() {
    run_case("the-paths-of-a-move-nested");
}

/// Captured case:
/// the-paths-of-a-move-whole.
#[test]
fn case_the_paths_of_a_move_whole() {
    run_case("the-paths-of-a-move-whole");
}

/// Captured case:
/// undo-steps-shape.
#[test]
fn case_undo_steps_shape() {
    run_case("undo-steps-shape");
}

/// Captured case:
/// word-of-in-range.
#[test]
fn case_word_of_in_range() {
    run_case("word-of-in-range");
}

/// Captured case:
/// word-of-out-of-range.
#[test]
fn case_word_of_out_of_range() {
    run_case("word-of-out-of-range");
}

/// Captured case:
/// write-plan-shape.
#[test]
fn case_write_plan_shape() {
    run_case("write-plan-shape");
}
