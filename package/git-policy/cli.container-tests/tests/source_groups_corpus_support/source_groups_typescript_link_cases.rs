//! What:
//!  The captured links cases that mirror the TypeScript unit test's names,
//!  plus the command-line outcomes.
//! Why:
//!  Each test names one behavior the TypeScript test held,
//!  and replays the matching committed case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! it({ name: 'a use inside no loop has its link written and its line deleted', fn: ... });
//! ```

use super::source_groups_tree_corpus_test::run_tree_case;

#[test]
fn a_mutually_using_pair_is_refused_and_its_line_and_tree_stand() {
    run_tree_case("links", "write-mutually-using-pair-refused");
}

#[test]
fn a_target_that_is_an_ancestor_of_its_folder_is_refused() {
    run_tree_case("links", "write-target-ancestor-refused");
}

#[test]
fn a_pair_whose_folders_sit_in_one_loop_is_refused() {
    run_tree_case("links", "write-pair-in-one-loop-refused");
}

#[test]
fn a_summary_line_whose_group_sits_on_one_side_of_a_uses_line_is_refused() {
    run_tree_case("links", "write-summary-on-one-side-refused");
}

#[test]
fn a_use_inside_no_loop_has_its_link_written_and_its_line_deleted() {
    run_tree_case("links", "write-use-no-loop-link-written");
}

#[test]
fn a_group_folder_has_its_summary_link_written() {
    run_tree_case("links", "write-group-summary-link-written");
}

#[test]
fn an_entry_that_already_stands_as_a_link_elsewhere_is_a_fault() {
    run_tree_case("links", "write-existing-link-elsewhere-fault");
}

#[test]
fn a_tree_with_no_group_folder_reads_no_summary_line_and_says_so() {
    run_tree_case("links", "write-no-group-folder-note");
}

#[test]
fn a_line_the_tool_cannot_read_refuses_the_whole_list() {
    run_tree_case("links", "write-unreadable-line-refuses-list");
}

/// The read error writes no link and leaves the fixture tree as it stood.
#[test]
fn a_line_the_tool_cannot_read_writes_no_link_and_the_tree_stands() {
    // What: The captured case record.
    // Why: It names the fixture tree and the request that refuses the list.
    let case = super::source_groups_fixture_tree::read_case(
        "links",
        "write-unreadable-line-refuses-list",
    );
    // What: The disposable fixture tree.
    // Why: The writer must leave every file and link of it unchanged.
    let (_temporary, root) =
        super::source_groups_fixture_tree::materialize_case(
            "links",
            "write-unreadable-line-refuses-list",
            &case,
        );
    // What: The tree before the refused write.
    // Why: The snapshot after the error must equal this one.
    let before = super::source_groups_fixture_tree::snapshot_tree(&root);
    // What: The read error of the unreadable list line.
    // Why: The old case asserted its class name and that no link was written.
    let error = git_policy_cli_container_tests::source_groups_write_uses_links::write_uses_links(
        &root, None, false,
    )
    .expect_err("an unreadable list line refuses the whole list");
    assert_eq!(error.name(), "FolderRuleListError");
    // What: The tree after the refused write.
    // Why: A refusal before any write leaves every file and link as it stood.
    let after = super::source_groups_fixture_tree::snapshot_tree(&root);
    assert_eq!(after, before, "the refused write leaves the tree as it stood");
    assert!(
        std::fs::symlink_metadata(root.join("src/native/alpha/uses")).is_err(),
        "no uses link folder stands for alpha"
    );
}

#[test]
fn an_entry_whose_link_already_stands_has_its_line_closed() {
    run_tree_case("links", "write-desired-link-already-stands");
}

#[test]
fn a_summary_line_naming_a_folder_that_is_no_group_is_refused() {
    run_tree_case("links", "write-summary-folder-not-group-refused");
}

#[test]
fn a_folder_standing_where_a_link_must_go_is_a_fault() {
    run_tree_case("links", "write-folder-where-link-goes-fault");
}

#[test]
fn a_target_inside_a_group_is_written_with_the_whole_list_but_that_line_kept() {
    run_tree_case("links", "write-target-inside-group-written");
}

#[test]
fn a_dry_run_writes_nothing_deletes_nothing_and_exits_zero() {
    run_tree_case("links", "write-dry-run-mixed");
    run_tree_case("links", "cli-dry-run-mixed");
}

#[test]
fn a_dry_run_over_a_tree_with_no_group_folder_writes_nothing() {
    run_tree_case("links", "write-dry-run-no-group-folder");
    run_tree_case("links", "cli-no-group-folder-note");
}

#[test]
fn the_command_writes_allowed_links_and_reports_a_fault_with_exit_one() {
    run_tree_case("links", "cli-write-allowed");
    run_tree_case("links", "cli-write-group-summary");
    run_tree_case("links", "cli-write-fault-exit-one");
    run_tree_case("links", "cli-unreadable-line-error");
    run_tree_case("links", "cli-missing-allow-list");
    run_tree_case("links", "cli-custom-allow-list");
}
