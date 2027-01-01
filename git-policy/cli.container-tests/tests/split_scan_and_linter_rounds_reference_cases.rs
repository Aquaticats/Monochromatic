//! What:
//!  Replay tests for the committed split scan and linter reference corpus.
//! Why:
//!  Every named TypeScript case keeps a Rust test through the captured reading,
//!  and the extra captured cases cover the call shapes,
//!  linter findings parser,
//!  lifted folder handoff and rejection paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-two-over-the-lifted-packages.unit.test.ts
//! ```

use monochromatic_empty_home as _;

#[path = "split_scan_and_linter_rounds_support/mod.rs"]
mod support;

/// Import JSON values for assertions on captured readings.
use serde_json::Value;

use support::checks::check_fixture_index;
use support::runner::{
    check_all_tree_cases_of,
    check_pure_cases,
    check_tree_case,
};

// Run one succeeded tree case and return its normalized value.
fn reading_value(case_name: &str) -> Value {
    let outcome: Value = check_tree_case(case_name);
    assert_eq!(
        outcome["ok"],
        Value::Bool(true),
        "case {case_name} succeeds"
    );
    return outcome["value"].clone();
}

/// Named case:
/// does not read done when a lifted package holds a file over the code-line budget,
/// and names that file.
#[test]
fn round_two_does_not_read_done_when_a_lifted_package_holds_a_file_over_the_code_line_budget_and_names_that_file()
 {
    let reading: Value = reading_value("round-two-over-budget");
    assert_eq!(reading["done"], Value::Bool(false));
    assert!(reading.get("toolFailure").is_none(), "no tool failure");
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    assert!(reason.contains("an_oversized_module.rs"), "names the file");
    assert_eq!(reading["read"]["count"], Value::from(3));
}

/// Named case:
/// reads done with a count over both folders when the lifted package holds no file over the budget.
#[test]
fn round_two_reads_done_with_a_count_over_both_folders_when_the_lifted_package_holds_no_file_over_the_budget()
 {
    let reading: Value = reading_value(
        "reads-done-with-a-count-over-both-folders-when-the-lifted-package-holds-no-file-over-the-budget",
    );
    assert_eq!(reading["done"], Value::Bool(true));
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    assert!(reason.contains("reports no file over the budget"));
    assert_eq!(reading["read"]["count"], Value::from(2));
}

/// Named case:
/// reads a package whose manifest declares no package as not there,
/// and counts the crate alone.
#[test]
fn round_two_reads_a_package_whose_manifest_declares_no_package_as_not_there_and_counts_the_crate_alone()
 {
    let reading: Value = reading_value(
        "reads-a-package-whose-manifest-declares-no-package-as-not-there-and-counts-the-crate-alone",
    );
    assert_eq!(reading["done"], Value::Bool(true));
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    assert!(reason.contains("reports no file over the budget"));
    assert_eq!(reading["read"]["count"], Value::from(1));
}

/// Named case:
/// keeps the tool failure of a linter that exited 2 writing nothing,
/// and names the folders it was handed.
#[test]
fn round_two_keeps_the_tool_failure_of_a_linter_that_exited_2_writing_nothing_and_names_the_folders_it_was_handed()
 {
    let reading: Value = reading_value(
        "keeps-the-tool-failure-of-a-linter-that-exited-2-writing-nothing-and-names-the-folders-it-was-handed",
    );
    assert_eq!(reading["done"], Value::Bool(false));
    let failure: &str = reading["toolFailure"]
        .as_str()
        .expect("tool failure is text");
    assert!(failure.contains("ended with status 2 and no processing failure"));
    assert!(failure.contains("the configuration could not be read"));
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    assert!(reason.contains("package/git-policy/cli/src"));
    assert!(reason.contains("package/dependent-version-bump-check/core-rust"));
}

/// Named case:
/// round 2 reads the linter answering with a processing failure,
/// which is the shape this repository has.
#[test]
fn round_2_reads_the_linter_answering_with_a_processing_failure_which_is_the_shape_this_repository_has()
 {
    let reading: Value = reading_value(
        "round-2-reads-the-linter-answering-with-a-processing-failure-which-is-the-shape-this-repository-has",
    );
    assert_eq!(reading["done"], Value::Bool(true));
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    assert!(reason.contains("it exited 2 with 1 finding of every rule"));
}

/// Named case:
/// round 2 does not read done when the linter exits 2 with nothing on its output.
#[test]
fn round_2_does_not_read_done_when_the_linter_exits_2_with_nothing_on_its_output() {
    let reading: Value = reading_value(
        "round-2-does-not-read-done-when-the-linter-exits-2-with-nothing-on-its-output",
    );
    assert_eq!(reading["done"], Value::Bool(false));
    let failure: &str = reading["toolFailure"]
        .as_str()
        .expect("tool failure is text");
    assert!(failure.contains("ended with status 2 and no processing failure"));
}

/// Named case:
/// round 2 says the count is unknown when the linter itself failed,
/// and never that no file is over the budget.
#[test]
fn round_2_says_the_count_is_unknown_when_the_linter_itself_failed_and_never_that_no_file_is_over_the_budget()
 {
    let reading: Value = reading_value(
        "round-2-says-the-count-is-unknown-when-the-linter-itself-failed-and-never-that-no-file-is-over-the-budget",
    );
    assert_eq!(reading["done"], Value::Bool(false));
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    assert!(!reason.contains("reports no file over the budget"));
    assert!(reason.contains("no count of the files over the code-line budget is known"));
}

/// Named case:
/// round 4 reads done when only the trait is renamed and the parameter the action is handed by stands.
#[test]
fn round_4_reads_done_when_only_the_trait_is_renamed_and_the_parameter_the_action_is_handed_by_stands()
 {
    let reading: Value = reading_value("round-four-trait-renamed");
    assert_eq!(reading["done"], Value::Bool(true));
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    assert!(reason.contains("5 call shapes are declared"));
}

/// Named case:
/// round 4 reads done when only the parameter is renamed and the trait the action is built as stands.
#[test]
fn round_4_reads_done_when_only_the_parameter_is_renamed_and_the_trait_the_action_is_built_as_stands()
 {
    let reading: Value = reading_value("round-four-parameter-renamed");
    assert_eq!(reading["done"], Value::Bool(true));
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    assert!(reason.contains("5 call shapes are declared"));
}

/// Named case:
/// the after-stop action the caller builds is renamed.
#[test]
fn the_after_stop_action_the_caller_builds_is_renamed_reads_round_four_not_done() {
    let reading: Value = reading_value("round-four-after-stop-renamed");
    assert_eq!(reading["done"], Value::Bool(false));
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    assert!(reason.contains("1 of 5 call shapes are absent"));
    assert!(reason.contains("the after-stop action the caller builds"));
}

/// Named case:
/// every line whose reading leaves a part of its round unread ends with that part named.
#[test]
fn every_round_four_line_whose_reading_leaves_a_part_of_its_round_unread_ends_with_that_part_named()
{
    let reading: Value = reading_value("round-four-baseline");
    let reason: &str = reading["reason"].as_str().expect("reason is text");
    let ending: &str = "it reads the after-stop action as either the trait or the parameter, and does not read that the watcher's signature lost its lock ledger or that its caller sweeps after the stop";
    assert!(reason.ends_with(ending));
}

/// Captured pure cases:
/// every call-shape predicate case and missing-shape list.
#[test]
fn round_four_pure_cases_match_the_capture() {
    let _seen: usize = check_pure_cases();
}

/// Captured tree cases:
/// every round four baseline and renamed-spelling tree.
#[test]
fn round_four_tree_cases_match_the_capture() {
    let _seen: usize = check_all_tree_cases_of("roundFour");
}

/// Captured folders cases:
/// standing packages,
/// lift order,
/// missing and unreadable manifests.
#[test]
fn folders_handed_to_the_linter_cases_match_the_capture() {
    let _seen: usize = check_all_tree_cases_of("foldersHandedToTheLinter");
}

/// Captured round two cases:
/// every linter reply shape and rejection path.
#[test]
fn round_two_cases_match_the_capture() {
    let _seen: usize = check_all_tree_cases_of("roundTwo");
}

/// Rejected folder read:
/// an unreadable lifted manifest names its path and code.
#[test]
fn folders_handed_to_the_linter_refuses_an_unreadable_manifest() {
    let outcome: Value = check_tree_case("folders-unreadable-manifest");
    assert_eq!(outcome["ok"], Value::Bool(false));
    assert_eq!(outcome["error"]["name"], Value::from("Error"));
    assert_eq!(outcome["error"]["code"], Value::from("EACCES"));
    assert_eq!(outcome["error"]["message"], Value::from("<os-error>"));
    let path: &str = outcome["error"]["path"].as_str().expect("path is text");
    assert!(path.ends_with("package/lib/core-rust/Cargo.toml"));
}

/// Rejected round two read:
/// an unreadable lifted manifest propagates before the linter starts.
#[test]
fn round_two_refuses_an_unreadable_manifest() {
    let outcome: Value = check_tree_case("round-two-manifest-unreadable");
    assert_eq!(outcome["ok"], Value::Bool(false));
    assert_eq!(outcome["error"]["name"], Value::from("Error"));
    assert_eq!(outcome["error"]["code"], Value::from("EACCES"));
}

/// Rejected command:
/// a missing linter program surfaces the shared start refusal.
#[test]
fn round_two_missing_program_is_a_native_verification_error() {
    let outcome: Value = check_tree_case("round-two-linter-start-failure");
    assert_eq!(outcome["ok"], Value::Bool(false));
    assert_eq!(
        outcome["error"]["name"],
        Value::from("NativeVerificationError")
    );
    let message: &str = outcome["error"]["message"]
        .as_str()
        .expect("message is text");
    assert!(message.contains("could not start or its output could not be read"));
}

/// Rejected command:
/// a signalled linter keeps the signal name in its tool failure.
#[test]
fn round_two_signalled_linter_is_ended_by_its_signal() {
    let reading: Value = reading_value("round-two-signalled");
    let failure: &str = reading["toolFailure"]
        .as_str()
        .expect("tool failure is text");
    assert!(failure.contains("was ended by SIGTERM"));
}

/// Fixture index:
/// digests,
/// counts and source revision match the committed corpus.
#[test]
fn fixture_index_digests_and_counts_match_the_committed_files() {
    check_fixture_index();
}
