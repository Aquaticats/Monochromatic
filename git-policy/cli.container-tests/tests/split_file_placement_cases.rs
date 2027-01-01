//! Captured TypeScript cases reaching the split file placement reading.

use monochromatic_empty_home as _;

mod split_file_placement_support;

use split_file_placement_support::{
    check_fixture_index,
    run_case,
};

/// Captured case `level of data paths agreeing keys`.
#[test]
fn level_of_data_paths_agreeing_keys() {
    run_case("level of data paths agreeing keys");
}

/// Captured case `level of data paths disagreeing keys`.
#[test]
fn level_of_data_paths_disagreeing_keys() {
    run_case("level of data paths disagreeing keys");
}

/// Captured case `level of data paths with no path keys`.
#[test]
fn level_of_data_paths_with_no_path_keys() {
    run_case("level of data paths with no path keys");
}

/// Captured case `level of data paths from one decided key`.
#[test]
fn level_of_data_paths_from_one_decided_key() {
    run_case("level of data paths from one decided key");
}

/// Captured case `level of data paths with leading separator`.
#[test]
fn level_of_data_paths_with_leading_separator() {
    run_case("level of data paths with leading separator");
}

/// Captured case `level of data paths short and nested keys agree`.
#[test]
fn level_of_data_paths_short_and_nested_keys_agree() {
    run_case("level of data paths short and nested keys agree");
}

/// Captured case `key of standing path without a level`.
#[test]
fn key_of_standing_path_without_a_level() {
    run_case("key of standing path without a level");
}

/// Captured case `key of standing path already under the level`.
#[test]
fn key_of_standing_path_already_under_the_level() {
    run_case("key of standing path already under the level");
}

/// Captured case `key of standing path adds the level`.
#[test]
fn key_of_standing_path_adds_the_level() {
    run_case("key of standing path adds the level");
}

/// Captured case `key of standing path equal to the level adds the level`.
#[test]
fn key_of_standing_path_equal_to_the_level_adds_the_level() {
    run_case("key of standing path equal to the level adds the level");
}

/// Captured case `key of standing path with an empty path adds the level`.
#[test]
fn key_of_standing_path_with_an_empty_path_adds_the_level() {
    run_case("key of standing path with an empty path adds the level");
}

/// Captured case `standing twice under without a level`.
#[test]
fn standing_twice_under_without_a_level() {
    run_case("standing twice under without a level");
}

/// Captured case `standing twice under already under the level`.
#[test]
fn standing_twice_under_already_under_the_level() {
    run_case("standing twice under already under the level");
}

/// Captured case `standing twice under present under the level`.
#[test]
fn standing_twice_under_present_under_the_level() {
    run_case("standing twice under present under the level");
}

/// Captured case `standing twice under absent under the level`.
#[test]
fn standing_twice_under_absent_under_the_level() {
    run_case("standing twice under absent under the level");
}

/// Captured case `standing twice under with empty paths`.
#[test]
fn standing_twice_under_with_empty_paths() {
    run_case("standing twice under with empty paths");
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

/// Captured case `a sidecar follows a subject that a decided row places and no planning row does`.
#[test]
fn a_sidecar_follows_a_subject_that_a_decided_row_places_and_no_planning_row_does() {
    run_case("a sidecar follows a subject that a decided row places and no planning row does");
}

/// Captured case `a sidecar follows a subject that stands where its own row sends it`.
#[test]
fn a_sidecar_follows_a_subject_that_stands_where_its_own_row_sends_it() {
    run_case("a sidecar follows a subject that stands where its own row sends it");
}

/// Captured case `a sidecar whose subject no file of its folder names has no placement`.
#[test]
fn a_sidecar_whose_subject_no_file_of_its_folder_names_has_no_placement() {
    run_case("a sidecar whose subject no file of its folder names has no placement");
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

/// Captured case `an old index file the tree does not hold has no placement`.
#[test]
fn an_old_index_file_the_tree_does_not_hold_has_no_placement() {
    run_case("an old index file the tree does not hold has no placement");
}

/// Captured case `a caller without a tree uses the data tree and reads the standing-here lookup without a standing`.
#[test]
fn a_caller_without_a_tree_uses_the_data_tree_and_reads_the_standing_here_lookup_without_a_standing()
 {
    run_case(
        "a caller without a tree uses the data tree and reads the standing-here lookup without a standing",
    );
}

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

/// Captured case `a sidecar standing one level up follows a subject a decided row places by its path under the level`.
#[test]
fn a_sidecar_standing_one_level_up_follows_a_subject_a_decided_row_places_by_its_path_under_the_level()
 {
    run_case(
        "a sidecar standing one level up follows a subject a decided row places by its path under the level",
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

/// Captured case `one path standing both under the level and one level up is refused by name, and nothing is placed`.
#[test]
fn one_path_standing_both_under_the_level_and_one_level_up_is_refused_by_name_and_nothing_is_placed()
 {
    run_case(
        "one path standing both under the level and one level up is refused by name, and nothing is placed",
    );
}

/// Captured case `an old index standing where a tree holds it goes to its one target`.
#[test]
fn an_old_index_standing_where_a_tree_holds_it_goes_to_its_one_target() {
    run_case("an old index standing where a tree holds it goes to its one target");
}

/// Captured case `an old index whose files land in several folders has no placement`.
#[test]
fn an_old_index_whose_files_land_in_several_folders_has_no_placement() {
    run_case("an old index whose files land in several folders has no placement");
}

/// Captured case `an old index refusal in a folder the move already wrote takes that folder`.
#[test]
fn an_old_index_refusal_in_a_folder_the_move_already_wrote_takes_that_folder() {
    run_case("an old index refusal in a folder the move already wrote takes that folder");
}

/// Captured case `an old index refusal without a target folder falls to the whole folder target`.
#[test]
fn an_old_index_refusal_without_a_target_folder_falls_to_the_whole_folder_target() {
    run_case("an old index refusal without a target folder falls to the whole folder target");
}

/// Captured case `a test target root named by the manifest takes its decided row directly`.
#[test]
fn a_test_target_root_named_by_the_manifest_takes_its_decided_row_directly() {
    run_case("a test target root named by the manifest takes its decided row directly");
}

/// Captured case `an old index whose declared subfolder files land elsewhere has no placement`.
#[test]
fn an_old_index_whose_declared_subfolder_files_land_elsewhere_has_no_placement() {
    run_case("an old index whose declared subfolder files land elsewhere has no placement");
}

/// Captured case `an old index of a folder with no target and no standings has no placement`.
#[test]
fn an_old_index_of_a_folder_with_no_target_and_no_standings_has_no_placement() {
    run_case("an old index of a folder with no target and no standings has no placement");
}

/// Captured case `placements read placement rules directly when no facts are present`.
#[test]
fn placements_read_placement_rules_directly_when_no_facts_are_present() {
    run_case("placements read placement rules directly when no facts are present");
}

/// Captured case `placements without a mover fall back to placement rules for an old index and a sidecar`.
#[test]
fn placements_without_a_mover_fall_back_to_placement_rules_for_an_old_index_and_a_sidecar() {
    run_case(
        "placements without a mover fall back to placement rules for an old index and a sidecar",
    );
}

/// Captured case `placement answer omits stands when the data has none`.
#[test]
fn placement_answer_omits_stands_when_the_data_has_none() {
    run_case("placement answer omits stands when the data has none");
}

/// Captured case `placement answer keeps the target folder standings of the data`.
#[test]
fn placement_answer_keeps_the_target_folder_standings_of_the_data() {
    run_case("placement answer keeps the target folder standings of the data");
}

/// The committed index names every captured case and its byte count.
#[test]
fn fixture_index_names_every_case() {
    check_fixture_index();
}
