//! What:
//!  Contract tests that keep the captured TypeScript test names for refused old index lines.
//! Why:
//!  Every refusal path names the item's line,
//!  whole text,
//!  block and one of three reasons,
//!  and each test pins the same refusal wording and carried-neighbor behavior as its TypeScript twin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // it({ name: 'refuses a function by its line and still answers the lines around it', ... });
//! ```

/// Import exact corpus equality running.
use super::reference_corpus_tests::run_case;
/// Import the fixture case loader and split input builder.
use super::test_cases::{
    case_named,
    split_input_of,
};
/// Import the split entry point.
use crate::module_index_one_index_per_target_folder::one_index_per_target_folder;
/// Import the answer,
/// unsplit-line and reason records.
use crate::module_index_parts::{
    OneIndexPerTargetFolderAnswer,
    UnsplitLine,
    UnsplitReason,
};

/// Split one captured corpus case into its typed answer.
fn answer_of(case_name: &str) -> OneIndexPerTargetFolderAnswer {
    let fixture_case = case_named(case_name);
    let owned = split_input_of(&fixture_case);
    return one_index_per_target_folder(&owned.options());
}

/// Find the first unsplit line whose text equals one expected text.
fn finding_with_text(
    answer: &OneIndexPerTargetFolderAnswer,
    text: &str,
) -> UnsplitLine {
    for finding in &answer.unsplit {
        if finding.text == text {
            return finding.clone();
        }
    }
    panic!("answer lacks a finding for '{text}'");
}

#[test]
fn refuses_a_function_by_its_line_and_still_answers_the_lines_around_it() {
    let fixture_case = case_named("ts-holds-a-function");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-holds-a-function");
    let finding: UnsplitLine = finding_with_text(&answer, "pub fn helper() {}");
    assert_eq!(finding.line, 3);
    assert_eq!(finding.reason, UnsplitReason::CodeInTheIndex);
    assert!(finding.message.contains("'holds-a-function'"));
    assert!(finding.message.contains("line 3"));
    assert_eq!(answer.indexes.len(), 1);
    assert!(answer.indexes[0].text.contains("pub mod placed;"));
}

#[test]
fn refuses_a_mod_line_the_placement_does_not_hold_by_its_line_and_carries_it_nowhere() {
    let fixture_case = case_named("ts-unplaced-module");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-unplaced-module");
    assert_eq!(answer.unsplit.len(), 1);
    let finding: UnsplitLine = finding_with_text(&answer, "pub mod unplaced;");
    assert_eq!(finding.line, 2);
    assert_eq!(finding.reason, UnsplitReason::NamesNoPlacedModule);
    let mut all_text: String = String::new();
    for index in &answer.indexes {
        all_text.push_str(&index.text);
        all_text.push('\n');
    }
    assert!(!all_text.contains("unplaced"));
}

#[test]
fn refuses_a_mod_line_whose_file_is_a_sidecar_nothing_places_with_its_attribute_and_doc_lines_kept()
{
    let fixture_case = case_named("ts-unplaced-sidecar");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-unplaced-sidecar");
    assert!(answer.indexes.is_empty());
    assert_eq!(answer.unsplit.len(), 1);
    let finding: UnsplitLine = finding_with_text(&answer, "mod fixture_sidecar_tests;");
    assert_eq!(finding.line, 4);
    assert_eq!(finding.reason, UnsplitReason::NamesNoPlacedModule);
    assert_eq!(
        finding.block,
        vec![
            "/// The fixture's sidecar.".to_string(),
            "#[cfg(test)]".to_string(),
            "#[path = \"fixture_sidecar_tests.rs\"]".to_string(),
        ]
    );
}

#[test]
fn refuses_a_use_item_whose_braces_never_close_as_a_line_it_cannot_read() {
    let fixture_case = case_named("ts-unclosed-use");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-unclosed-use");
    let expected_text: String = ["pub use unclosed::{", "    A,"].join("\n");
    let finding: UnsplitLine = finding_with_text(&answer, &expected_text);
    assert_eq!(finding.line, 1);
    assert_eq!(finding.reason, UnsplitReason::CannotBeRead);
}

#[test]
fn keeps_every_line_of_a_use_item_it_refuses_not_only_the_line_the_item_starts_on() {
    let fixture_case = case_named("ts-refused-use-item");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-refused-use-item");
    assert_eq!(answer.unsplit.len(), 1);
    let expected_text: String = [
        "use private_module::{",
        "    FirstName,",
        "    SecondName,",
        "};",
    ]
    .join("\n");
    let finding: UnsplitLine = finding_with_text(&answer, &expected_text);
    assert_eq!(finding.line, 1);
    assert_eq!(finding.reason, UnsplitReason::CodeInTheIndex);
}

#[test]
fn keeps_every_line_of_a_list_entry_it_refuses_continuation_lines_included() {
    let fixture_case = case_named("ts-refused-list-entry");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-refused-list-entry");
    assert_eq!(answer.unsplit.len(), 1);
    let expected_text: String = [
        "//! - `unplaced_entry.rs`:",
        "//!   the entry's first continuation line,",
        "//!   and its second continuation line.",
    ]
    .join("\n");
    let finding: UnsplitLine = finding_with_text(&answer, &expected_text);
    assert_eq!(finding.line, 4);
    assert_eq!(finding.reason, UnsplitReason::NamesNoPlacedModule);
}
