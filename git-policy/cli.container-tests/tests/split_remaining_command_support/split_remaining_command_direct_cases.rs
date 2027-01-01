//! What:
//!  Direct Rust controls for branches the captured cases do not reach.
//! Why:
//!  Round nine's count relation with four written-back lines and a source walk
//!  refusal stay covered without reading the host checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // roundNine({ root: REPOSITORY_ROOT })
//! ```

use git_policy_cli_container_tests::split_file_and_library_readings::round_nine;
use git_policy_cli_container_tests::split_placement_inputs::ReadingContext;
use git_policy_cli_container_tests::split_remaining_command::read_every_round;
use std::fs;

use super::fixture_tree::{
    materialize_case,
    read_fixture_json,
    scratch_parent,
};
use super::normalization::{
    KNOWN_DIFFERENCE_ROUND_THIRTEEN_PROGRAM_FILES,
    adjust_known_round_thirteen_text,
};

const FOUR_DEAD_LINES: [&str; 4] = [
    "link src/checkout_boot_units/uses/testing not-a-source-folder",
    "link src/the_dataset_the_checkout_sits_on/uses/testing not-a-source-folder",
    "link src/worktree_clone_removal_cancel/uses/testing not-a-source-folder",
    "unused-link src/worktree_clone_removal_cancel/uses/lock",
];

/// What:
///  Round nine counts four more findings when the four dead lines are written back into the folder-rule allow list.
/// Why:
///  This is the fixture-based relation the TypeScript current-checkout control asserts.
#[test]
fn split_remaining_command_round_nine_counts_four_more_with_dead_lines() {
    let (temporary, root, _case) = materialize_case("unplanted");
    let before = round_nine(root.as_path()).expect("round nine reads the baseline");
    assert!(before.done, "baseline folder list holds no finding");
    let list_path = root.join("package/git-policy/cli/layout-allow-list/folder-rule.txt");
    let original: String =
        fs::read_to_string(list_path.as_path()).expect("folder-rule list is readable");
    let mut appended: String = original;
    appended.push('\n');
    for line in FOUR_DEAD_LINES {
        appended.push_str(line);
        appended.push('\n');
    }
    fs::write(list_path.as_path(), appended).expect("folder-rule list is written");
    let after = round_nine(root.as_path()).expect("round nine reads the restored list");
    assert!(!after.done, "restored lines read not done");
    assert!(
        after
            .reason
            .starts_with("4 findings are still tolerated in "),
        "round nine counts four findings: {}",
        after.reason
    );
    drop(temporary);
}

/// What:
///  The one known round thirteen difference is named and maps exactly the captured program-file count.
/// Why:
///  The existing round thirteen reader drops the old index file and the test target's sidecar,
///  and this mapping keeps that difference explicit by name.
#[test]
fn split_remaining_command_known_round_thirteen_difference_is_mapped() {
    assert_eq!(
        KNOWN_DIFFERENCE_ROUND_THIRTEEN_PROGRAM_FILES,
        "round-thirteen-program-file-count-drops-old-index-and-test-target-sidecar"
    );
    let case: serde_json::Value = read_fixture_json("cases/unplanted/case.json");
    let reason: &str = case["expected"]["readings"][12]["reason"]
        .as_str()
        .expect("round thirteen reason is text");
    assert!(
        reason.contains("one of the 15 files the placing gives the program names"),
        "captured TypeScript reason names 15 program files"
    );
    let adjusted: String = adjust_known_round_thirteen_text(reason);
    assert!(
        adjusted.contains("one of the 13 files the placing gives the program names"),
        "known Rust difference names 13 program files"
    );
}

/// What:
///  The whole reading refuses a tree with no crate source folder.
/// Why:
///  TypeScript `readEveryRound` throws before any predicate when the crate source walk fails,
///  and the Rust port returns the same missing-path refusal.
#[test]
fn split_remaining_command_reading_refuses_a_tree_with_no_sources() {
    let temporary = tempfile::Builder::new()
        .prefix("split-remaining-command-empty-")
        .tempdir_in(scratch_parent())
        .expect("empty case directory is created");
    let context = ReadingContext::new(temporary.path().to_path_buf());
    let error = read_every_round(&context).expect_err("missing source folder is refused");
    assert_eq!(error.name(), "Error");
    assert_eq!(error.code(), Some("ENOENT"));
    assert!(
        error
            .path()
            .is_some_and(|path| return path.ends_with("package/git-policy/cli/src"))
    );
    drop(temporary);
}
