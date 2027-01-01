//! What:
//!  Captured fixture cases replayed against the split remaining-rounds command.
//! Why:
//!  Every TypeScript `it` case has a named Rust test over its durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(runEveryRound(caseName)).toEqual(expected);
//! ```

use super::runner::check_case;

/// Captured TypeScript case:
/// round 10 does not read done when the list of lifted libraries names no lifted library
#[test]
fn split_remaining_command_01_round_10_does_not_read_done_when_the_list_of_lifted_libraries_names_no_l()
 {
    check_case("closed-gap-round-10-the-list-of-lifted-libraries-names-no-lifted");
}

/// Captured TypeScript case:
/// round 11 does not read done when the list of lifted libraries is not JSON
#[test]
fn split_remaining_command_02_round_11_does_not_read_done_when_the_list_of_lifted_libraries_is_not_jso()
 {
    check_case("closed-gap-round-11-the-list-of-lifted-libraries-is-not-json");
}

/// Captured TypeScript case:
/// the command prints all thirteen lines and exits nonzero when the list of lifted libraries is not JSON
#[test]
fn split_remaining_command_03_the_command_prints_all_thirteen_lines_and_exits_nonzero_when_the_list_of()
 {
    check_case("closed-gap-round-11-the-list-of-lifted-libraries-is-not-json");
}

/// Captured TypeScript case:
/// round 13 does not read done when the list of lifted libraries is missing
#[test]
fn split_remaining_command_04_round_13_does_not_read_done_when_the_list_of_lifted_libraries_is_missing()
 {
    check_case("closed-gap-round-13-the-list-of-lifted-libraries-is-missing");
}

/// Captured TypeScript case:
/// round 7 does not read done when a program file stands under a folder of the right name in the wrong group
#[test]
fn split_remaining_command_05_round_7_does_not_read_done_when_a_program_file_stands_under_a_folder_of()
 {
    check_case("closed-gap-round-7-a-program-file-stands-under-a-folder-of");
}

/// Captured TypeScript case:
/// round 7 does not read done when a sidecar stands beside a test target that no line of its folder names
#[test]
fn split_remaining_command_06_round_7_does_not_read_done_when_a_sidecar_stands_beside_a_test_target_th()
 {
    check_case("closed-gap-round-7-a-sidecar-stands-beside-a-test-target-that");
}

/// Captured TypeScript case:
/// round 7 does not read done when a sidecar stands where no file of its folder names a subject for it
#[test]
fn split_remaining_command_07_round_7_does_not_read_done_when_a_sidecar_stands_where_no_file_of_its_fo()
 {
    check_case("closed-gap-round-7-a-sidecar-stands-where-no-file-of-its");
}

/// Captured TypeScript case:
/// round 7 does not read done when an old index file stands in a folder the move has emptied
#[test]
fn split_remaining_command_08_round_7_does_not_read_done_when_an_old_index_file_stands_in_a_folder_the()
 {
    check_case("closed-gap-round-7-an-old-index-file-stands-in-a-folder");
}

/// Captured TypeScript case:
/// round 1 does not read done when one of step 2's names stands only in a comment,
/// so no line of the code declares it
#[test]
fn split_remaining_command_09_round_1_does_not_read_done_when_one_of_step_2_s_names_stands_only_in_a_c()
 {
    check_case("planted-round-1-one-of-step-2-s-names-stands-only");
}

/// Captured TypeScript case:
/// round 1 does not read done when the copy-file change is renamed,
/// so one of step 2's named changes is absent
#[test]
fn split_remaining_command_10_round_1_does_not_read_done_when_the_copy_file_change_is_renamed_so_one_o()
 {
    check_case("planted-round-1-the-copy-file-change-is-renamed-so-one");
}

/// Captured TypeScript case:
/// round 10 does not read done when the test-folders library holds a file that declares no package
#[test]
fn split_remaining_command_11_round_10_does_not_read_done_when_the_test_folders_library_holds_a_file_t()
 {
    check_case("planted-round-10-the-test-folders-library-holds-a-file-that");
}

/// Captured TypeScript case:
/// round 10 does not read done when the test-folders library holds no README.md beside its manifest
#[test]
fn split_remaining_command_12_round_10_does_not_read_done_when_the_test_folders_library_holds_no_readm()
 {
    check_case("planted-round-10-the-test-folders-library-holds-no-readme-md");
}

/// Captured TypeScript case:
/// round 11 does not read done when a file of a lifted package writes the program crate's name
#[test]
fn split_remaining_command_13_round_11_does_not_read_done_when_a_file_of_a_lifted_package_writes_the_p()
 {
    check_case("planted-round-11-a-file-of-a-lifted-package-writes-the");
}

/// Captured TypeScript case:
/// round 11 does not read done when a library's manifest depends on the program
#[test]
fn split_remaining_command_14_round_11_does_not_read_done_when_a_library_s_manifest_depends_on_the_pro()
 {
    check_case("planted-round-11-a-library-s-manifest-depends-on-the-program");
}

/// Captured TypeScript case:
/// round 11 does not read done when a library's manifest holds no path dependency pinned to one version for a crate its files name
#[test]
fn split_remaining_command_15_round_11_does_not_read_done_when_a_library_s_manifest_holds_no_path_depe()
 {
    check_case("planted-round-11-a-library-s-manifest-holds-no-path-dependency");
}

/// Captured TypeScript case:
/// round 11 does not read done when the library the plan lifts declares no package,
/// which leaves round 13 empty of proof
#[test]
fn split_remaining_command_16_round_11_does_not_read_done_when_the_library_the_plan_lifts_declares_no()
 {
    check_case("planted-round-11-the-library-the-plan-lifts-declares-no-package");
}

/// Captured TypeScript case:
/// round 12 does not read done when a lift wrote a ledger folder of its own into its package
#[test]
fn split_remaining_command_17_round_12_does_not_read_done_when_a_lift_wrote_a_ledger_folder_of_its_own()
 {
    check_case("planted-round-12-a-lift-wrote-a-ledger-folder-of-its");
}

/// Captured TypeScript case:
/// round 12 does not read done when a wait is given no bound again
#[test]
fn split_remaining_command_18_round_12_does_not_read_done_when_a_wait_is_given_no_bound_again() {
    check_case("planted-round-12-a-wait-is-given-no-bound-again");
}

/// Captured TypeScript case:
/// round 13 does not read done when the program's manifest lost the binstall metadata step 11 keeps
#[test]
fn split_remaining_command_19_round_13_does_not_read_done_when_the_program_s_manifest_lost_the_binstal()
 {
    check_case("planted-round-13-the-program-s-manifest-lost-the-binstall-metadata");
}

/// Captured TypeScript case:
/// round 13 does not read done when the program still depends on a crate the libraries took
#[test]
fn split_remaining_command_20_round_13_does_not_read_done_when_the_program_still_depends_on_a_crate_th()
 {
    check_case("planted-round-13-the-program-still-depends-on-a-crate-the");
}

/// Captured TypeScript case:
/// round 2 does not read done when one file holds 301 code lines
#[test]
fn split_remaining_command_21_round_2_does_not_read_done_when_one_file_holds_301_code_lines() {
    check_case("planted-round-2-one-file-holds-301-code-lines");
}

/// Captured TypeScript case:
/// round 3 does not read done when a file loop is tolerated again
#[test]
fn split_remaining_command_22_round_3_does_not_read_done_when_a_file_loop_is_tolerated_again() {
    check_case("planted-round-3-a-file-loop-is-tolerated-again");
}

/// Captured TypeScript case:
/// round 4 does not read done when the after-stop action the caller builds is renamed
#[test]
fn split_remaining_command_23_round_4_does_not_read_done_when_the_after_stop_action_the_caller_builds()
 {
    check_case("planted-round-4-the-after-stop-action-the-caller-builds-is");
}

/// Captured TypeScript case:
/// round 4 does not read done when the command a step runs next is gone
#[test]
fn split_remaining_command_24_round_4_does_not_read_done_when_the_command_a_step_runs_next_is_gone()
{
    check_case("planted-round-4-the-command-a-step-runs-next-is-gone");
}

/// Captured TypeScript case:
/// round 5 does not read done when a file the placing gives a lifted library names the program
#[test]
fn split_remaining_command_25_round_5_does_not_read_done_when_a_file_the_placing_gives_a_lifted_librar()
 {
    check_case("planted-round-5-a-file-the-placing-gives-a-lifted-library");
}

/// Captured TypeScript case:
/// round 5 does not read done when a file the placing gives a lifted library names a library the order puts below its own
#[test]
fn split_remaining_command_26_round_5_does_not_read_done_when_a_file_the_placing_gives_a_lifted_librar()
 {
    check_case("planted-round-5-a-file-the-placing-gives-a-lifted-library-2");
}

/// Captured TypeScript case:
/// round 5 does not read done when a lifted file names a module of the program through its own crate root
#[test]
fn split_remaining_command_27_round_5_does_not_read_done_when_a_lifted_file_names_a_module_of_the_prog()
 {
    check_case("planted-round-5-a-lifted-file-names-a-module-of-the");
}

/// Captured TypeScript case:
/// round 6 does not read done when a file that is no mod.rs re-exports a name
#[test]
fn split_remaining_command_28_round_6_does_not_read_done_when_a_file_that_is_no_mod_rs_re_exports_a_na()
 {
    check_case("planted-round-6-a-file-that-is-no-mod-rs-re");
}

/// Captured TypeScript case:
/// round 6 does not read done when a lifted library's lib.rs re-exports a name,
/// which the plan says no library lib.rs does
#[test]
fn split_remaining_command_29_round_6_does_not_read_done_when_a_lifted_library_s_lib_rs_re_exports_a_n()
 {
    check_case("planted-round-6-a-lifted-library-s-lib-rs-re-exports");
}

/// Captured TypeScript case:
/// round 7 does not read done when a release file stands in a folder no source of the placement data knows
#[test]
fn split_remaining_command_30_round_7_does_not_read_done_when_a_release_file_stands_in_a_folder_no_sou()
 {
    check_case("planted-round-7-a-release-file-stands-in-a-folder-no");
}

/// Captured TypeScript case:
/// round 8 does not read done when a published name keeps a body of its own instead of one line that calls the shared test
#[test]
fn split_remaining_command_31_round_8_does_not_read_done_when_a_published_name_keeps_a_body_of_its_own()
 {
    check_case("planted-round-8-a-published-name-keeps-a-body-of-its");
}

/// Captured TypeScript case:
/// round 8 does not read done when one more copy of a byte test stands in a second file
#[test]
fn split_remaining_command_32_round_8_does_not_read_done_when_one_more_copy_of_a_byte_test_stands_in_a()
 {
    check_case("planted-round-8-one-more-copy-of-a-byte-test-stands");
}

/// Captured TypeScript case:
/// round 9 does not read done when a folder finding is tolerated again
#[test]
fn split_remaining_command_33_round_9_does_not_read_done_when_a_folder_finding_is_tolerated_again()
{
    check_case("planted-round-9-a-folder-finding-is-tolerated-again");
}

/// Captured TypeScript case:
/// the command exits nonzero and prints the round not done when a fault is planted
#[test]
fn split_remaining_command_34_the_command_exits_nonzero_and_prints_the_round_not_done_when_a_fault_is()
 {
    check_case("planted-round-9-a-folder-finding-is-tolerated-again");
}

/// Captured TypeScript case:
/// round 12 counts the entries of every file of the ledger folder and names each file that holds one
#[test]
fn split_remaining_command_35_round_12_counts_the_entries_of_every_file_of_the_ledger_folder_and_names()
 {
    check_case("round-12-two-ledgers");
}

/// Captured TypeScript case:
/// round 2 reads the linter answering with a processing failure,
/// which is the shape this repository has
#[test]
fn split_remaining_command_36_round_2_reads_the_linter_answering_with_a_processing_failure_which_is_th()
 {
    check_case("round-2-linter-answers-processing-failure");
}

/// Captured TypeScript case:
/// round 2 does not read done when the linter exits 2 with nothing on its output
#[test]
fn split_remaining_command_37_round_2_does_not_read_done_when_the_linter_exits_2_with_nothing_on_its_o()
 {
    check_case("round-2-linter-silent");
}

/// Captured TypeScript case:
/// round 2 says the count is unknown when the linter itself failed,
/// and never that no file is over the budget
#[test]
fn split_remaining_command_38_round_2_says_the_count_is_unknown_when_the_linter_itself_failed_and_neve()
 {
    check_case("round-2-linter-silent");
}

/// Captured TypeScript case:
/// round 3 reads done on a file-rule allow list that tolerates an index item,
/// which is no file loop
#[test]
fn split_remaining_command_39_round_3_reads_done_on_a_file_rule_allow_list_that_tolerates_an_index_ite()
 {
    check_case("round-3-index-item-file-rule");
}

/// Captured TypeScript case:
/// round 4 reads done when only the parameter is renamed and the trait the action is built as stands
#[test]
fn split_remaining_command_40_round_4_reads_done_when_only_the_parameter_is_renamed_and_the_trait_the()
 {
    check_case("round-4-parameter-renamed");
}

/// Captured TypeScript case:
/// round 4 reads done when only the trait is renamed and the parameter the action is handed by stands
#[test]
fn split_remaining_command_41_round_4_reads_done_when_only_the_trait_is_renamed_and_the_parameter_the()
 {
    check_case("round-4-trait-renamed");
}

/// Captured TypeScript case:
/// round 8 reads done on a declaration that stands in a file the placing gives a lifted library,
/// and names the excuse
#[test]
fn split_remaining_command_42_round_8_reads_done_on_a_declaration_that_stands_in_a_file_the_placing_gi()
 {
    check_case("round-8-library-site");
}

/// Captured TypeScript case:
/// every one of the thirteen rounds reads done on the fixture with no fault planted
#[test]
fn split_remaining_command_43_every_one_of_the_thirteen_rounds_reads_done_on_the_fixture_with_no_fault()
 {
    check_case("unplanted");
}

/// Captured TypeScript case:
/// round 12 reads done when every file of the ledger folder holds no entry
#[test]
fn split_remaining_command_44_round_12_reads_done_when_every_file_of_the_ledger_folder_holds_no_entry()
 {
    check_case("unplanted");
}

/// Captured TypeScript case:
/// every line whose reading leaves a part of its round unread ends with that part named
#[test]
fn split_remaining_command_45_every_line_whose_reading_leaves_a_part_of_its_round_unread_ends_with_tha()
 {
    check_case("unplanted");
}

/// Captured TypeScript case:
/// round 7 counts the sidecars it read,
/// those standing elsewhere and the old index files it found
#[test]
fn split_remaining_command_46_round_7_counts_the_sidecars_it_read_those_standing_elsewhere_and_the_old()
 {
    check_case("unplanted");
}

/// Captured TypeScript case:
/// round 7 reads the whole path of every file from the file that names each target folder's shelf,
/// and how many files still stand under the level the plan's data spells its paths with
#[test]
fn split_remaining_command_47_round_7_reads_the_whole_path_of_every_file_from_the_file_that_names_each()
 {
    check_case("unplanted");
}

/// Captured TypeScript case:
/// the command prints one line per round,
/// counts them,
/// and exits zero on the fixture
#[test]
fn split_remaining_command_48_the_command_prints_one_line_per_round_counts_them_and_exits_zero_on_the()
 {
    check_case("unplanted");
}
