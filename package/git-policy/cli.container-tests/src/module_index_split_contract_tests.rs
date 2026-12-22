//! What:
//!  Contract tests that keep the captured TypeScript test names and their main assertions for splitting an index.
//! Why:
//!  Each named test replaces one TypeScript control and pins the same visible split behavior,
//!  while the reference corpus test pins every full answer byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe(oneIndexPerTargetFolder.name, { children: [ ...it(...) ] });
//! ```

/// Import fixture case running for exact corpus equality.
use super::reference_corpus_tests::run_case;
/// Import the fixture case loader.
use super::test_cases::{
    case_named,
    split_input_of,
};
/// Import the split entry point.
use crate::module_index_one_index_per_target_folder::one_index_per_target_folder;
/// Import the answer and reported-reason records.
use crate::module_index_parts::{
    OneIndexPerTargetFolderAnswer,
    ReportedBecause,
    TargetFolderIndex,
};
/// Import ordered maps for line counting.
use std::collections::BTreeMap;

/// Split one captured corpus case into its typed answer.
fn answer_of(case_name: &str) -> OneIndexPerTargetFolderAnswer {
    let fixture_case = case_named(case_name);
    let owned = split_input_of(&fixture_case);
    return one_index_per_target_folder(&owned.options());
}

/// Find the index of one target folder in an answer.
fn index_for(
    answer: &OneIndexPerTargetFolderAnswer,
    target_folder: &str,
) -> TargetFolderIndex {
    for index in &answer.indexes {
        if index.target_folder == target_folder {
            return index.clone();
        }
    }
    panic!("answer lacks an index for '{target_folder}'");
}

/// The content lines of one text,
/// dropping blank lines and `//!` separators.
fn counted_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if !line.is_empty() && line != "//!" {
            lines.push(line.to_string());
        }
    }
    return lines;
}

/// Add one line occurrence to a count map.
fn count_line(
    counts: &mut BTreeMap<String, usize>,
    line: &str,
) {
    let current: usize = counts.get(line).copied().unwrap_or(0);
    counts.insert(line.to_string(), current + 1);
}

/// Keep only lines with a positive count in ordered map order.
fn standing_counts(counts: &BTreeMap<String, usize>) -> Vec<(String, usize)> {
    let mut standing: Vec<(String, usize)> = Vec::new();
    for (line, count) in counts {
        if *count > 0 {
            standing.push((line.clone(), *count));
        }
    }
    return standing;
}

#[test]
fn answers_one_index_per_target_folder_and_keeps_the_old_order_in_each() {
    let fixture_case = case_named("ts-two-targets");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-two-targets");
    let folders: Vec<String> = answer
        .indexes
        .iter()
        .map(|index| return index.target_folder.clone())
        .collect();
    assert_eq!(
        folders,
        vec!["a_folder".to_string(), "b_folder".to_string()]
    );
    let a_index: TargetFolderIndex = index_for(&answer, "a_folder");
    assert!(a_index.text.contains("pub mod first;"));
    assert!(a_index.text.contains("pub mod third;"));
    assert!(!a_index.text.contains("pub mod second;"));
    let first_at: usize = a_index
        .text
        .find("pub mod first;")
        .expect("first mod is present");
    let third_at: usize = a_index
        .text
        .find("pub mod third;")
        .expect("third mod is present");
    assert!(first_at < third_at);
    assert_eq!(a_index.entries, 2);
    let b_index: TargetFolderIndex = index_for(&answer, "b_folder");
    let second_at: usize = b_index
        .text
        .find("pub mod second;")
        .expect("second mod is present");
    let fourth_at: usize = b_index
        .text
        .find("pub mod fourth;")
        .expect("fourth mod is present");
    assert!(second_at < fourth_at);
    assert!(answer.unsplit.is_empty());
}

#[test]
fn keeps_a_mod_lines_visibility_attribute_lines_and_docs_renaming_the_module_and_path_with_it() {
    let fixture_case = case_named("ts-renamed-module");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-renamed-module");
    assert_eq!(answer.indexes.len(), 1);
    let index: TargetFolderIndex = index_for(&answer, "the_new_folder");
    let expected_block: String = [
        "/// The fixture's own words about the module.",
        "#[cfg(test)]",
        "#[path = \"the_new_name.rs\"]",
        "pub(crate) mod the_old_name;",
    ]
    .join("\n");
    assert!(index.text.contains(&expected_block), "{}", index.text);
}

#[test]
fn rewrites_a_whole_path_that_names_the_indexs_own_folder_to_the_folder_its_first_placed_module_lands_in()
 {
    let fixture_case = case_named("ts-absolute-use");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-absolute-use");
    assert_eq!(answer.indexes.len(), 1);
    let index: TargetFolderIndex = index_for(&answer, "the_target");
    assert!(
        index
            .text
            .contains("pub use crate::a_shelf::the_target::the_module::TheItem;")
    );
    assert!(!index.text.contains("crate::the_outer::the_nested::"));
}

#[test]
fn leaves_out_a_list_entry_that_names_a_folder_of_the_indexs_own_folder_and_refuses_nothing() {
    let fixture_case = case_named("ts-folder-entry");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-folder-entry");
    assert!(answer.unsplit.is_empty());
    let index: TargetFolderIndex = index_for(&answer, "the_folder");
    assert!(index.text.contains("pub mod a_file;"));
    assert!(!index.text.contains("a_child_folder/"));
}

#[test]
fn carries_a_use_item_whose_whole_path_names_another_folder_unchanged_in_each_index_and_refuses_nothing()
 {
    let fixture_case = case_named("ts-foreign-use");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-foreign-use");
    assert!(answer.unsplit.is_empty());
    assert_eq!(answer.indexes.len(), 2);
    for index in &answer.indexes {
        assert!(
            index
                .text
                .contains("pub use crate::another_folder::some_module::Item;")
        );
    }
}

#[test]
fn carries_a_use_item_whose_path_names_the_crate_and_the_folder_before_its_module_and_refuses_nothing()
 {
    let fixture_case = case_named("ts-crate-path-use");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-crate-path-use");
    assert!(answer.unsplit.is_empty());
    let index: TargetFolderIndex = index_for(&answer, "the_folder");
    assert!(index.text.contains("module_placed::Item"));
}

#[test]
fn carries_a_use_item_across_lines_to_its_modules_folder_renamed_with_its_alias_and_its_names() {
    let fixture_case = case_named("ts-reexports");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-reexports");
    assert_eq!(answer.indexes.len(), 1);
    let index: TargetFolderIndex = index_for(&answer, "the_reexports");
    assert!(index.text.contains("pub use module_renamed::{"));
    assert!(index.text.contains("    C as See,"));
    assert_eq!(
        index.reexported_names,
        vec!["A".to_string(), "B".to_string(), "See".to_string()]
    );
}

#[test]
fn carries_a_list_entry_and_its_continuation_lines_renamed_under_the_marker() {
    let fixture_case = case_named("ts-list-entry");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-list-entry");
    let index: TargetFolderIndex = index_for(&answer, "the_target");
    let expected: String = [
        "//! Files in this folder,",
        "//! each using only files listed before it:",
        "//!",
        "//! - `the_new_file.rs`:",
        "//!   the first module's own facts,",
        "//!   and the words it carries.",
    ]
    .join("\n");
    assert!(index.text.contains(&expected), "{}", index.text);
    assert_eq!(index.entries, 1);
}

#[test]
fn reports_a_target_folder_it_was_handed_no_sentence_for_and_opens_its_index_with_the_marker() {
    let fixture_case = case_named("ts-no-sentence");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-no-sentence");
    assert_eq!(answer.reported_target_folders.len(), 1);
    let report = &answer.reported_target_folders[0];
    assert_eq!(report.target_folder, "the_target");
    assert_eq!(report.because, ReportedBecause::NoPreamble);
    let index: TargetFolderIndex = index_for(&answer, "the_target");
    assert!(index.text.starts_with("//! Files in this folder,"));
    assert!(!index.text.contains("What:"));
    assert!(index.text.contains("//! - `first.rs`:"));
}

#[test]
fn answers_no_index_for_a_target_folder_that_receives_no_declared_module_and_reports_it() {
    let fixture_case = case_named("ts-receives-nothing");
    run_case(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-receives-nothing");
    let folders: Vec<String> = answer
        .indexes
        .iter()
        .map(|index| return index.target_folder.clone())
        .collect();
    assert_eq!(folders, vec!["the_receiving_folder".to_string()]);
    assert_eq!(answer.reported_target_folders.len(), 1);
    let report = &answer.reported_target_folders[0];
    assert_eq!(report.target_folder, "the_empty_folder");
    assert_eq!(report.because, ReportedBecause::ReceivesNoDeclaredModule);
}

#[test]
fn answers_every_line_of_the_old_index_exactly_once_in_an_index_a_finding_or_what_it_gives_back() {
    let fixture_case = case_named("ts-whole");
    run_case(&fixture_case);
    let owned = split_input_of(&fixture_case);
    let answer: OneIndexPerTargetFolderAnswer = answer_of("ts-whole");
    assert_eq!(answer.indexes.len(), 2);
    assert!(answer.reported_target_folders.is_empty());
    let mut expected: BTreeMap<String, usize> = BTreeMap::new();
    for line in counted_lines(&owned.text) {
        count_line(&mut expected, &line);
    }
    expected.insert("pub mod renamed_module;".to_string(), 0);
    count_line(&mut expected, "pub mod renamed_module_new;");
    let whole_fence_tail: &str = "/index.ts: one `export * from './file'` per module below.";
    let old_fence_line: String = format!("//! // whole{whole_fence_tail}");
    expected.insert(old_fence_line, 0);
    for target_folder in ["first_target", "second_target"] {
        let fence_line: String = format!("//! // {target_folder}{whole_fence_tail}");
        count_line(&mut expected, &fence_line);
        let sentence: String = format!("//! Holds what {target_folder} holds.");
        count_line(&mut expected, &sentence);
    }
    for shared in [
        "//! Files in this folder,",
        "//! each using only files listed before it:",
        "//! In TS you'd write (pseudocode):",
        "//! ```ts",
        "//! ```",
    ] {
        expected.insert(shared.to_string(), answer.indexes.len());
    }
    let mut answered: BTreeMap<String, usize> = BTreeMap::new();
    for index in &answer.indexes {
        for line in counted_lines(&index.text) {
            count_line(&mut answered, &line);
        }
    }
    for finding in &answer.unsplit {
        for line in counted_lines(&finding.text) {
            count_line(&mut answered, &line);
        }
        for line in &finding.block {
            count_line(&mut answered, line);
        }
    }
    for line in counted_lines(&answer.old_paragraph) {
        count_line(&mut answered, &line);
    }
    for line in counted_lines(&answer.old_note_after_the_list) {
        count_line(&mut answered, &line);
    }
    assert_eq!(standing_counts(&answered), standing_counts(&expected));
}
