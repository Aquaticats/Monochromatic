//! Captured split placement destination folder and index cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_placement_destinations_support;

use split_placement_destinations_support::run_case;

/// Captured case `folder_name_of_nested_path`.
#[test]
fn folder_name_of_nested_path() {
    run_case("folder_name_of_nested_path");
}

/// Captured case `folder_name_of_single_segment`.
#[test]
fn folder_name_of_single_segment() {
    run_case("folder_name_of_single_segment");
}

/// Captured case `folder_name_of_empty_text`.
#[test]
fn folder_name_of_empty_text() {
    run_case("folder_name_of_empty_text");
}

/// Captured case `folder_name_of_trailing_separator`.
#[test]
fn folder_name_of_trailing_separator() {
    run_case("folder_name_of_trailing_separator");
}

/// Captured case `standing_key_of_nested_folder`.
#[test]
fn standing_key_of_nested_folder() {
    run_case("standing_key_of_nested_folder");
}

/// Captured case `standing_key_of_group_folder`.
#[test]
fn standing_key_of_group_folder() {
    run_case("standing_key_of_group_folder");
}

/// Captured case `standing_key_of_empty_folder`.
#[test]
fn standing_key_of_empty_folder() {
    run_case("standing_key_of_empty_folder");
}

/// Captured case `spelled_folder_of_lifted_crate`.
#[test]
fn spelled_folder_of_lifted_crate() {
    run_case("spelled_folder_of_lifted_crate");
}

/// Captured case `spelled_folder_of_second_lifted_crate`.
#[test]
fn spelled_folder_of_second_lifted_crate() {
    run_case("spelled_folder_of_second_lifted_crate");
}

/// Captured case `spelled_folder_of_program_crate`.
#[test]
fn spelled_folder_of_program_crate() {
    run_case("spelled_folder_of_program_crate");
}

/// Captured case `spelled_folder_of_unknown_crate`.
#[test]
fn spelled_folder_of_unknown_crate() {
    run_case("spelled_folder_of_unknown_crate");
}

/// Captured case `target_folder_under_source_grouped`.
#[test]
fn target_folder_under_source_grouped() {
    run_case("target_folder_under_source_grouped");
}

/// Captured case `target_folder_under_source_entry`.
#[test]
fn target_folder_under_source_entry() {
    run_case("target_folder_under_source_entry");
}

/// Captured case `target_folder_under_source_lifted`.
#[test]
fn target_folder_under_source_lifted() {
    run_case("target_folder_under_source_lifted");
}

/// Captured case `target_folder_under_source_lifted_with_spelled`.
#[test]
fn target_folder_under_source_lifted_with_spelled() {
    run_case("target_folder_under_source_lifted_with_spelled");
}

/// Captured case `target_folder_under_source_missing_shelf`.
#[test]
fn target_folder_under_source_missing_shelf() {
    run_case("target_folder_under_source_missing_shelf");
}

/// Captured case `target_folder_under_source_empty_folder`.
#[test]
fn target_folder_under_source_empty_folder() {
    run_case("target_folder_under_source_empty_folder");
}

/// Captured case `target_folder_under_source_unknown_shelf_name`.
#[test]
fn target_folder_under_source_unknown_shelf_name() {
    run_case("target_folder_under_source_unknown_shelf_name");
}

/// Captured case `whole_folder_at_of_mixed_data`.
#[test]
fn whole_folder_at_of_mixed_data() {
    run_case("whole_folder_at_of_mixed_data");
}

/// Captured case `whole_folder_at_of_without_stands`.
#[test]
fn whole_folder_at_of_without_stands() {
    run_case("whole_folder_at_of_without_stands");
}

/// Captured case `placement_index_in_rich_data`.
#[test]
fn placement_index_in_rich_data() {
    run_case("placement_index_in_rich_data");
}

/// Captured case `placement_index_in_empty_data`.
#[test]
fn placement_index_in_empty_data() {
    run_case("placement_index_in_empty_data");
}

/// Captured case `split_from_longest_placed_module_with_standing`.
#[test]
fn split_from_longest_placed_module_with_standing() {
    run_case("split_from_longest_placed_module_with_standing");
}

/// Captured case `split_from_standing_absent_reads_every_placed_module`.
#[test]
fn split_from_standing_absent_reads_every_placed_module() {
    run_case("split_from_standing_absent_reads_every_placed_module");
}

/// Captured case `split_from_planned_in_folder_helps`.
#[test]
fn split_from_planned_in_folder_helps() {
    run_case("split_from_planned_in_folder_helps");
}

/// Captured case `split_from_joins_shorter_prefix_when_longer_lacks_underscore`.
#[test]
fn split_from_joins_shorter_prefix_when_longer_lacks_underscore() {
    run_case("split_from_joins_shorter_prefix_when_longer_lacks_underscore");
}

/// Captured case `split_from_ignores_module_without_underscore`.
#[test]
fn split_from_ignores_module_without_underscore() {
    run_case("split_from_ignores_module_without_underscore");
}

/// Captured case `split_from_ignores_equal_length_name`.
#[test]
fn split_from_ignores_equal_length_name() {
    run_case("split_from_ignores_equal_length_name");
}

/// Captured case `split_from_ignores_unplaced_standing_name`.
#[test]
fn split_from_ignores_unplaced_standing_name() {
    run_case("split_from_ignores_unplaced_standing_name");
}

/// Captured case `split_from_no_match`.
#[test]
fn split_from_no_match() {
    run_case("split_from_no_match");
}

/// Captured case `one_target_of_folder_single_target`.
#[test]
fn one_target_of_folder_single_target() {
    run_case("one_target_of_folder_single_target");
}

/// Captured case `one_target_of_folder_matching_targets`.
#[test]
fn one_target_of_folder_matching_targets() {
    run_case("one_target_of_folder_matching_targets");
}

/// Captured case `one_target_of_folder_two_folders`.
#[test]
fn one_target_of_folder_two_folders() {
    run_case("one_target_of_folder_two_folders");
}

/// Captured case `one_target_of_folder_two_crates`.
#[test]
fn one_target_of_folder_two_crates() {
    run_case("one_target_of_folder_two_crates");
}

/// Captured case `one_target_of_folder_missing`.
#[test]
fn one_target_of_folder_missing() {
    run_case("one_target_of_folder_missing");
}

/// Captured case `one_target_of_folder_without_level`.
#[test]
fn one_target_of_folder_without_level() {
    run_case("one_target_of_folder_without_level");
}

/// Captured case `one_target_of_folder_no_slash_target`.
#[test]
fn one_target_of_folder_no_slash_target() {
    run_case("one_target_of_folder_no_slash_target");
}

/// Captured case `one_target_of_folder_empty_target`.
#[test]
fn one_target_of_folder_empty_target() {
    run_case("one_target_of_folder_empty_target");
}

/// Captured case `one_target_of_folder_three_segments`.
#[test]
fn one_target_of_folder_three_segments() {
    run_case("one_target_of_folder_three_segments");
}
