//! What:
//!  Exact-equality tests of the Rust module index port against every captured TypeScript case.
//! Why:
//!  The captured corpus is the durable oracle for parsing,
//!  carrying,
//!  renaming,
//!  writing and refusals,
//!  including rejection paths and unicode fence text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of corpus.cases) assert.deepStrictEqual(actualOf(testCase), testCase.expected);
//! ```

/// Import the helper-operation case runner.
use super::reference_helper_cases::run_helper_case;
/// Import the fixture helpers.
use super::test_cases::{
    FixtureCase,
    FixtureCorpus,
    assert_same,
    load_corpus,
    number_field,
    split_input_of,
    string_list_field,
    text_field,
};
/// Import the body reader and its answer.
use crate::module_index_body_reading::read_body;
/// Import the old index reader and retired-doc helper.
use crate::module_index_old_index_reading::{
    lines_of,
    paragraphs_of,
    parse_old_index,
    the_top_doc_without_the_list,
};
/// Import the split entry point.
use crate::module_index_one_index_per_target_folder::one_index_per_target_folder;
/// Import the marker constants and answer records.
use crate::module_index_parts::{
    FENCE_OPENING,
    FENCE_OPENING_TYPOGRAPHIC,
    MARKER_LINES,
    MARKER_WORDS,
    OneIndexPerTargetFolderAnswer,
    Paragraph,
    ParsedOldIndex,
};
use crate::module_index_reading_parts::{
    ReadBodyAnswer,
    ReexportedItem,
};
/// Import the re-exported item reader.
use crate::module_index_reexports::reexported_items_of;

/// Run one captured main-level operation on its input and compare the typed answer.
fn run_main_case(fixture_case: &FixtureCase) {
    let input = &fixture_case.input;
    match fixture_case.operation.as_str() {
        "theTopDocWithoutTheList" => {
            let text: String = text_field(input, "text");
            assert_same(the_top_doc_without_the_list(&text), fixture_case);
        }
        "oneIndexPerTargetFolder" => {
            let owned = split_input_of(fixture_case);
            let answer: OneIndexPerTargetFolderAnswer =
                one_index_per_target_folder(&owned.options());
            assert_same(answer, fixture_case);
        }
        "reexportedItemsOf" => {
            let text: String = text_field(input, "text");
            let items: Vec<ReexportedItem> = reexported_items_of(&text);
            assert_same(items, fixture_case);
        }
        "parseOldIndex" => {
            let text: String = text_field(input, "text");
            let parsed: ParsedOldIndex = parse_old_index(&text);
            assert_same(parsed, fixture_case);
        }
        "linesOf" => {
            let text: String = text_field(input, "text");
            assert_same(lines_of(&text), fixture_case);
        }
        "paragraphsOf" => {
            let lines: Vec<String> = string_list_field(input, "lines");
            let from: usize = number_field(input, "from");
            let to: usize = number_field(input, "to");
            let paragraphs: Vec<Paragraph> = paragraphs_of(&lines, from, to);
            assert_same(paragraphs, fixture_case);
        }
        "readBody" => {
            let lines: Vec<String> = string_list_field(input, "lines");
            let from: usize = number_field(input, "from");
            let answer: ReadBodyAnswer = read_body(&lines, from);
            assert_same(answer, fixture_case);
        }
        other => panic!("main corpus runner does not handle operation '{other}'"),
    }
}

/// Run one captured case through the main or helper operation runner.
pub(super) fn run_case(fixture_case: &FixtureCase) {
    match fixture_case.operation.as_str() {
        "theTopDocWithoutTheList"
        | "oneIndexPerTargetFolder"
        | "reexportedItemsOf"
        | "parseOldIndex"
        | "linesOf"
        | "paragraphsOf"
        | "readBody" => run_main_case(fixture_case),
        _ => run_helper_case(fixture_case),
    }
}

#[test]
fn corpus_constants_match_the_captured_marker_and_fence_values() {
    let corpus: FixtureCorpus = load_corpus();
    assert_eq!(MARKER_WORDS, corpus.marker_words);
    assert_eq!(MARKER_LINES.to_vec(), corpus.marker_lines);
    assert_eq!(FENCE_OPENING, corpus.fence_opening);
    assert_eq!(FENCE_OPENING_TYPOGRAPHIC, corpus.fence_opening_typographic);
}

#[test]
fn every_captured_case_matches_the_rust_answer() {
    let corpus: FixtureCorpus = load_corpus();
    assert!(!corpus.cases.is_empty(), "corpus holds cases");
    for fixture_case in &corpus.cases {
        run_case(fixture_case);
    }
}
