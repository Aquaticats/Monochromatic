//! What:
//!  Captured split sidecar positions cases reaching the sidecar,
//!  old-index,
//!  target-folder and round-seven readings.
//! Why:
//!  The corpus holds the deterministic TypeScript oracle,
//!  and each test preserves one TypeScript case name or one direct branch.
//!  The first seven cases of the one-level-up unit test already run in `split_file_placement_cases`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli/bin/the-crate-split-rounds-left-round-seven-reads-the-whole-path-from-the-group-file.unit.test.ts
//! ```

use monochromatic_empty_home as _;

mod split_sidecar_positions_support;

use split_sidecar_positions_support::{
    fixture_index_digests_and_counts_match_the_committed_files,
    run_case,
};

/// Captured TypeScript case
/// `a program file under the shelf the group file gives its folder reads in place, and under another shelf or directly under the crate's src it reads out of place`.
#[test]
fn a_program_file_under_the_shelf_the_group_file_gives_its_folder_reads_in_place_and_under_another_shelf_or_directly_under_the_crate_s_src_it_reads_out_of_place()
 {
    run_case("whole-path-baseline");
    run_case("whole-path-program-file-another-shelf");
    run_case("whole-path-program-file-directly-under-src");
}

/// Captured TypeScript case
/// `a lifted library's file under the folder the group file spells reads as that library's, and the same file under a folder named for its target reads out of place`.
#[test]
fn a_lifted_library_s_file_under_the_folder_the_group_file_spells_reads_as_that_library_s_and_the_same_file_under_a_folder_named_for_its_target_reads_out_of_place()
 {
    run_case("whole-path-baseline");
    run_case("whole-path-lifted-library-without-spelled-folder");
}

/// Captured TypeScript case
/// `a folded library's folder under the shelf the group file gives it reads in place, and under a folder named for the library it reads out of place`.
#[test]
fn a_folded_library_s_folder_under_the_shelf_the_group_file_gives_it_reads_in_place_and_under_a_folder_named_for_the_library_it_reads_out_of_place()
 {
    run_case("whole-path-baseline");
    run_case("whole-path-folded-library-under-its-name");
}

/// Captured TypeScript case
/// `a target folder the group file holds no row for keeps the line not done, by the folder's name`.
#[test]
fn a_target_folder_the_group_file_holds_no_row_for_keeps_the_line_not_done_by_the_folder_s_name() {
    run_case("whole-path-unheld-folder");
}

/// Captured TypeScript case
/// `a group file that is missing, and one that is not valid JSON, each make the line read not done with the reason`.
#[test]
fn a_group_file_that_is_missing_and_one_that_is_not_valid_json_each_make_the_line_read_not_done_with_the_reason()
 {
    run_case("whole-path-group-file-missing");
    run_case("whole-path-group-file-broken");
}

/// Captured TypeScript case
/// `a test target's file that a decided row places, left at the path it stood at before the move, reads out of place`.
#[test]
fn a_test_target_s_file_that_a_decided_row_places_left_at_the_path_it_stood_at_before_the_move_reads_out_of_place()
 {
    run_case("whole-path-baseline");
    run_case("whole-path-test-target-at-its-old-place");
}

/// Captured TypeScript case
/// `a fixture tree in which every file stands where its row and the group file say reads done, and one file moved back makes it not done`.
#[test]
fn a_fixture_tree_in_which_every_file_stands_where_its_row_and_the_group_file_say_reads_done_and_one_file_moved_back_makes_it_not_done()
 {
    run_case("whole-path-baseline");
    run_case("whole-path-one-file-moved-back");
}

/// Captured TypeScript case
/// `a row that spells the level native/ above the crate's root files keeps the line not done while one of them stands there, and the line says how many files stand under that level`.
#[test]
fn a_row_that_spells_the_level_native_above_the_crate_s_root_files_keeps_the_line_not_done_while_one_of_them_stands_there_and_the_line_says_how_many_files_stand_under_that_level()
 {
    run_case("whole-path-root-file-under-the-level");
}

/// Captured TypeScript case `round 7 reads not done on a tree where one path stands twice, and names that path`.
#[test]
fn round_7_reads_not_done_on_a_tree_where_one_path_stands_twice_and_names_that_path() {
    run_case("one-level-up-round-seven-twice");
}

/// Captured case:
/// a stale old index file in a folder the move has emptied is named left behind.
#[test]
fn stale_old_index_file_is_reported_left_behind() {
    run_case("leftovers-stale-old-index-left-behind");
}

/// Captured case:
/// an old index file in a shelf parent of a target folder is not left behind.
#[test]
fn old_index_file_in_a_shelf_parent_is_not_left_behind() {
    run_case("leftovers-old-index-in-shelf-parent");
}

/// Captured case:
/// a sidecar no file of its folder names is counted apart.
#[test]
fn sidecar_without_a_subject_is_counted_apart() {
    run_case("leftovers-sidecar-without-subject");
}

/// Captured case:
/// a sidecar following an old index in a target folder reads in place.
#[test]
fn sidecar_following_an_old_index_in_a_target_folder_reads_in_place() {
    run_case("leftovers-sidecar-follows-old-index-in-target-folder");
}

/// Captured case:
/// a sidecar following an old index in an emptied folder reads elsewhere.
#[test]
fn sidecar_following_an_old_index_in_an_emptied_folder_reads_elsewhere() {
    run_case("leftovers-sidecar-follows-old-index-left-behind-folder");
}

/// Captured case:
/// a sidecar following a test target root the manifest names reads in place.
#[test]
fn sidecar_following_a_placed_test_target_root_reads_in_place() {
    run_case("leftovers-sidecar-follows-test-target-root");
}

/// Captured case:
/// a sidecar whose subject no source places is counted unfollowed.
#[test]
fn sidecar_whose_subject_no_source_places_is_unfollowed() {
    run_case("leftovers-sidecar-subject-unplaced");
}

/// Captured case:
/// a sidecar chain whose end has no subject is counted unfollowed.
#[test]
fn sidecar_chain_with_no_subject_at_its_end_is_unfollowed() {
    run_case("leftovers-sidecar-chain-without-subject");
}

/// Captured case:
/// a sidecar chain that runs in a circle is counted unfollowed.
#[test]
fn sidecar_chain_in_a_circle_is_unfollowed() {
    run_case("leftovers-sidecar-chain-circle");
}

/// Captured case:
/// a sidecar chain longer than the reading follows is counted unfollowed.
#[test]
fn sidecar_chain_longer_than_the_reading_follows_is_unfollowed() {
    run_case("leftovers-sidecar-chain-too-long");
}

/// Captured case:
/// a sidecar chain longer than the reading follows stays unfollowed even when its end names a placed subject.
#[test]
fn sidecar_chain_longer_than_the_reading_follows_stays_unfollowed_even_when_its_end_names_a_placed_subject()
 {
    run_case("leftovers-sidecar-chain-too-long-to-a-placed-subject");
}

/// Captured case:
/// leftover target folders include folder placement targets and skip malformed ones.
#[test]
fn leftover_target_folders_include_folder_targets_and_skip_malformed_targets() {
    run_case("target-folders-folder-targets-and-malformed");
}

/// The committed index names every captured case and its byte count.
#[test]
fn fixture_index_digests_and_counts_match_the_committed_files_test() {
    fixture_index_digests_and_counts_match_the_committed_files();
}
