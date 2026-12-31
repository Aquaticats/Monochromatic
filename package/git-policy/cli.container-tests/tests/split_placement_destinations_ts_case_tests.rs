//! Captured TypeScript unit cases reaching the split placement destination rules.

use monochromatic_empty_home as _;

mod split_placement_destinations_support;

use split_placement_destinations_support::run_case;

/// Captured case `a decided row keyed under the level places the file standing one level up at that key`.
#[test]
fn a_decided_row_keyed_under_the_level_places_the_file_standing_one_level_up_at_that_key() {
    run_case(
        "a decided row keyed under the level places the file standing one level up at that key",
    );
}

/// Captured case `the one target a folder is keyed with under the level places the file standing one level up`.
#[test]
fn the_one_target_a_folder_is_keyed_with_under_the_level_places_the_file_standing_one_level_up() {
    run_case(
        "the one target a folder is keyed with under the level places the file standing one level up",
    );
}

/// Captured case `the split rule joins a placed module standing one level up in the file's own source folder`.
#[test]
fn the_split_rule_joins_a_placed_module_standing_one_level_up_in_the_file_s_own_source_folder() {
    run_case(
        "the split rule joins a placed module standing one level up in the file's own source folder",
    );
}

/// Captured case `the subject of a sidecar standing one level up is placed by its decided row under the level`.
#[test]
fn the_subject_of_a_sidecar_standing_one_level_up_is_placed_by_its_decided_row_under_the_level() {
    run_case(
        "the subject of a sidecar standing one level up is placed by its decided row under the level",
    );
}

/// Captured case `a file standing one level up at the whole path its row sends it to is placed by that row`.
#[test]
fn a_file_standing_one_level_up_at_the_whole_path_its_row_sends_it_to_is_placed_by_that_row() {
    run_case(
        "a file standing one level up at the whole path its row sends it to is placed by that row",
    );
}

/// Captured case `a file standing under the level itself is placed by its own row as it was before the level left`.
#[test]
fn a_file_standing_under_the_level_itself_is_placed_by_its_own_row_as_it_was_before_the_level_left()
{
    run_case(
        "a file standing under the level itself is placed by its own row as it was before the level left",
    );
}

/// Captured case `a file standing where a planning row sends it is placed by that row`.
#[test]
fn a_file_standing_where_a_planning_row_sends_it_is_placed_by_that_row() {
    run_case("a file standing where a planning row sends it is placed by that row");
}

/// Captured case `a file standing where a decided row sends it is placed by that row`.
#[test]
fn a_file_standing_where_a_decided_row_sends_it_is_placed_by_that_row() {
    run_case("a file standing where a decided row sends it is placed by that row");
}

/// Captured case `the split rule joins a placed module standing in the file's own source folder`.
#[test]
fn the_split_rule_joins_a_placed_module_standing_in_the_file_s_own_source_folder() {
    run_case("the split rule joins a placed module standing in the file's own source folder");
}

/// Captured case `the split rule does not join a placed module standing in another source folder, so the file's decided row places it`.
#[test]
fn the_split_rule_does_not_join_a_placed_module_standing_in_another_source_folder_so_the_file_s_decided_row_places_it()
 {
    run_case(
        "the split rule does not join a placed module standing in another source folder, so the file's decided row places it",
    );
}

/// Captured case `the subject of a sidecar that a decided row places is placed at its decided row`.
#[test]
fn the_subject_of_a_sidecar_that_a_decided_row_places_is_placed_at_its_decided_row() {
    run_case("the subject of a sidecar that a decided row places is placed at its decided row");
}

/// Captured case `the subject of a sidecar that stands where its own row sends it is placed at its decided row`.
#[test]
fn the_subject_of_a_sidecar_that_stands_where_its_own_row_sends_it_is_placed_at_its_decided_row() {
    run_case(
        "the subject of a sidecar that stands where its own row sends it is placed at its decided row",
    );
}

/// Captured case `a file its own module's row places keeps that row`.
#[test]
fn a_file_its_own_module_s_row_places_keeps_that_row() {
    run_case("a file its own module's row places keeps that row");
}

/// Captured case `two rows that send two files to one place leave the file unplaced and are named as a fault of the data`.
#[test]
fn two_rows_that_send_two_files_to_one_place_leave_the_file_unplaced_and_are_named_as_a_fault_of_the_data()
 {
    run_case(
        "two rows that send two files to one place leave the file unplaced and are named as a fault of the data",
    );
}

/// Captured case `a row whose file stands at neither end is named apart from the rows that place a file`.
#[test]
fn a_row_whose_file_stands_at_neither_end_is_named_apart_from_the_rows_that_place_a_file() {
    run_case(
        "a row whose file stands at neither end is named apart from the rows that place a file",
    );
}
