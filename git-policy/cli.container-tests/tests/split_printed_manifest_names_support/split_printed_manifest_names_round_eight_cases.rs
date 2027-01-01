//! What:
//!  Round eight's named TypeScript tests and its extra fixture cases.
//! Why:
//!  Every named test of the round eight unit test has a Rust test of its own,
//!  and the extra cases pin the shared-file and lifted-libraries refusals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-eight.unit.test.ts
//! ```

/// Import the reference case runner.
use super::split_printed_manifest_names_runner::run_case;

/// TypeScript test:
/// the plan's end state reads done,
/// and the line names every declaration it excuses.
#[test]
fn the_plans_end_state_reads_done_and_the_line_names_every_declaration_it_excuses() {
    run_case("end-state");
}

/// TypeScript test:
/// a published name whose body is its own comparison counts against done.
#[test]
fn a_published_name_whose_body_is_its_own_comparison_counts_against_done() {
    run_case("published-body");
}

/// TypeScript test:
/// a one-line call of a function the release does not publish counts against done.
#[test]
fn a_one_line_call_of_a_function_the_release_does_not_publish_counts_against_done() {
    run_case("unpublished-call");
}

/// TypeScript test:
/// a copy in a file the placement gives the program counts against done.
#[test]
fn a_copy_in_a_file_the_placement_gives_the_program_counts_against_done() {
    run_case("program-copy");
}

/// TypeScript test:
/// a copy in a file of a crate the data folds into the program counts against done.
#[test]
fn a_copy_in_a_file_of_a_crate_the_data_folds_into_the_program_counts_against_done() {
    run_case("folded-copy");
}

/// TypeScript test:
/// a function of one of the names inside a comment and inside a text literal is a declaration,
/// as it is today.
#[test]
fn a_function_of_one_of_the_names_inside_a_comment_and_inside_a_text_literal_is_a_declaration_as_it_is_today()
 {
    run_case("text-declaration");
}

/// TypeScript test:
/// two files that each declare the four bodies leave no one shared file,
/// so the round is not done.
#[test]
fn two_files_that_each_declare_the_four_bodies_leave_no_one_shared_file_so_the_round_is_not_done() {
    run_case("two-shared-files");
}

/// TypeScript test:
/// a missing list of published names is not done,
/// and the line carries the list's refusal.
#[test]
fn a_missing_list_of_published_names_is_not_done_and_the_line_carries_the_lists_refusal() {
    run_case("list-missing");
}

/// TypeScript test:
/// an unreadable list of published names is not done,
/// and the line carries the list's refusal.
#[test]
fn an_unreadable_list_of_published_names_is_not_done_and_the_line_carries_the_lists_refusal() {
    run_case("list-unreadable");
}

/// Captured case:
/// a missing lifted libraries list is not done and the line carries the placement refusal.
#[test]
fn a_missing_lifted_libraries_list_is_not_done_and_the_line_carries_the_placement_refusal() {
    run_case("lifts-missing");
}

/// Captured case:
/// a missing shared file is not done and names no shared home.
#[test]
fn a_missing_shared_file_is_not_done_and_names_no_shared_home() {
    run_case("shared-file-missing");
}

/// Captured case:
/// a list with comments and blank lines still reads done.
#[test]
fn a_list_with_comments_and_blank_lines_still_reads_done() {
    run_case("list-comments-and-blanks");
}
