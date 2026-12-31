//! Captured split placement destination lookup,
//! reporting and fault cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_placement_destinations_support;

use split_placement_destinations_support::run_case;

/// Captured case `place_of_rust_file`.
#[test]
fn place_of_rust_file() {
    run_case("place_of_rust_file");
}

/// Captured case `place_of_file_without_rust_ending`.
#[test]
fn place_of_file_without_rust_ending() {
    run_case("place_of_file_without_rust_ending");
}

/// Captured case `place_of_old_index_file`.
#[test]
fn place_of_old_index_file() {
    run_case("place_of_old_index_file");
}

/// Captured case `place_of_file_at_source_root`.
#[test]
fn place_of_file_at_source_root() {
    run_case("place_of_file_at_source_root");
}

/// Captured case `placement_in_planning_row_of_its_module`.
#[test]
fn placement_in_planning_row_of_its_module() {
    run_case("placement_in_planning_row_of_its_module");
}

/// Captured case `placement_in_planning_row_whose_file_stands_here`.
#[test]
fn placement_in_planning_row_whose_file_stands_here() {
    run_case("placement_in_planning_row_whose_file_stands_here");
}

/// Captured case `placement_in_split_rule_in_own_folder`.
#[test]
fn placement_in_split_rule_in_own_folder() {
    run_case("placement_in_split_rule_in_own_folder");
}

/// Captured case `placement_in_split_rule_ignores_other_folder`.
#[test]
fn placement_in_split_rule_ignores_other_folder() {
    run_case("placement_in_split_rule_ignores_other_folder");
}

/// Captured case `placement_in_one_target_of_source_folder`.
#[test]
fn placement_in_one_target_of_source_folder() {
    run_case("placement_in_one_target_of_source_folder");
}

/// Captured case `placement_in_duplicated_planning_place_is_unplaced`.
#[test]
fn placement_in_duplicated_planning_place_is_unplaced() {
    run_case("placement_in_duplicated_planning_place_is_unplaced");
}

/// Captured case `placement_in_decided_row_at_level_path`.
#[test]
fn placement_in_decided_row_at_level_path() {
    run_case("placement_in_decided_row_at_level_path");
}

/// Captured case `placement_in_decided_row_at_exact_level_path`.
#[test]
fn placement_in_decided_row_at_exact_level_path() {
    run_case("placement_in_decided_row_at_exact_level_path");
}

/// Captured case `placement_in_decided_row_whose_file_stands_here`.
#[test]
fn placement_in_decided_row_whose_file_stands_here() {
    run_case("placement_in_decided_row_whose_file_stands_here");
}

/// Captured case `placement_in_whole_folder_target_of_already_written_folder`.
#[test]
fn placement_in_whole_folder_target_of_already_written_folder() {
    run_case("placement_in_whole_folder_target_of_already_written_folder");
}

/// Captured case `placement_in_whole_folder_target_after_group_path`.
#[test]
fn placement_in_whole_folder_target_after_group_path() {
    run_case("placement_in_whole_folder_target_after_group_path");
}

/// Captured case `placement_in_no_rule_places_file`.
#[test]
fn placement_in_no_rule_places_file() {
    run_case("placement_in_no_rule_places_file");
}

/// Captured case `placement_in_level_applies_to_decided_lookup`.
#[test]
fn placement_in_level_applies_to_decided_lookup() {
    run_case("placement_in_level_applies_to_decided_lookup");
}

/// Captured case `target_path_of_grouped_row`.
#[test]
fn target_path_of_grouped_row() {
    run_case("target_path_of_grouped_row");
}

/// Captured case `target_path_of_entry_row`.
#[test]
fn target_path_of_entry_row() {
    run_case("target_path_of_entry_row");
}

/// Captured case `target_path_of_lifted_row`.
#[test]
fn target_path_of_lifted_row() {
    run_case("target_path_of_lifted_row");
}

/// Captured case `target_path_of_missing_shelf_row`.
#[test]
fn target_path_of_missing_shelf_row() {
    run_case("target_path_of_missing_shelf_row");
}

/// Captured case `target_path_of_row_without_file_name`.
#[test]
fn target_path_of_row_without_file_name() {
    run_case("target_path_of_row_without_file_name");
}

/// Captured case `target_path_of_row_at_crate_root`.
#[test]
fn target_path_of_row_at_crate_root() {
    run_case("target_path_of_row_at_crate_root");
}

/// Captured case `crate_of_row_program_crate`.
#[test]
fn crate_of_row_program_crate() {
    run_case("crate_of_row_program_crate");
}

/// Captured case `crate_of_row_folded_library`.
#[test]
fn crate_of_row_folded_library() {
    run_case("crate_of_row_folded_library");
}

/// Captured case `crate_of_row_lifted_library`.
#[test]
fn crate_of_row_lifted_library() {
    run_case("crate_of_row_lifted_library");
}

/// Captured case `crate_of_row_program_crate_even_when_named_folded`.
#[test]
fn crate_of_row_program_crate_even_when_named_folded() {
    run_case("crate_of_row_program_crate_even_when_named_folded");
}

/// Captured case `last_name_of_nested_path`.
#[test]
fn last_name_of_nested_path() {
    run_case("last_name_of_nested_path");
}

/// Captured case `last_name_of_relative_path`.
#[test]
fn last_name_of_relative_path() {
    run_case("last_name_of_relative_path");
}

/// Captured case `last_name_of_single_name`.
#[test]
fn last_name_of_single_name() {
    run_case("last_name_of_single_name");
}

/// Captured case `last_name_of_trailing_separator`.
#[test]
fn last_name_of_trailing_separator() {
    run_case("last_name_of_trailing_separator");
}

/// Captured case `last_name_of_root`.
#[test]
fn last_name_of_root() {
    run_case("last_name_of_root");
}

/// Captured case `last_name_of_empty_path`.
#[test]
fn last_name_of_empty_path() {
    run_case("last_name_of_empty_path");
}

/// Captured case `faults_of_mixed_data`.
#[test]
fn faults_of_mixed_data() {
    run_case("faults_of_mixed_data");
}

/// Captured case `faults_of_no_paths`.
#[test]
fn faults_of_no_paths() {
    run_case("faults_of_no_paths");
}

/// Captured case `faults_of_no_rows`.
#[test]
fn faults_of_no_rows() {
    run_case("faults_of_no_rows");
}
