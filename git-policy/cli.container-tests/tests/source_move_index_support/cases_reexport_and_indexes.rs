//! Published-name,
//! re-export,
//! replaced-top-docs and per-folder index cases.
//!
//! What:
//!  The captured TypeScript cases for this operation family replayed against the Rust port.
//! Why:
//!  Each test names one case in the committed corpus and compares the typed answer or refusal exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.deepStrictEqual(actualOf(testCase), testCase.expected, testCase.name);
//! ```

/// Import the corpus case runner.
use super::run_case;

/// Captured case:
/// plan-item-list-renames-keys-and-takes-level (planItemList).
#[test]
fn plan_item_list_renames_keys_and_takes_level() {
    run_case("plan-item-list-renames-keys-and-takes-level");
}

/// Captured case:
/// plan-item-list-renames-keys-under-old-module-path (planItemList).
#[test]
fn plan_item_list_renames_keys_under_old_module_path() {
    run_case("plan-item-list-renames-keys-under-old-module-path");
}

/// Captured case:
/// rewritten-item-rows-renames-matching-keys (rewrittenItemRows).
#[test]
fn rewritten_item_rows_renames_matching_keys() {
    run_case("rewritten-item-rows-renames-matching-keys");
}

/// Captured case:
/// rewritten-item-rows-answers-sentinel-when-no-key-changes (rewrittenItemRows).
#[test]
fn rewritten_item_rows_answers_sentinel_when_no_key_changes() {
    run_case("rewritten-item-rows-answers-sentinel-when-no-key-changes");
}

/// Captured case:
/// reexports-for-whole-moved-folder-reads-indexes-and-splits (reexportsForTheMovedIndexes).
#[test]
fn reexports_for_whole_moved_folder_reads_indexes_and_splits() {
    run_case("reexports-for-whole-moved-folder-reads-indexes-and-splits");
}

/// Captured case:
/// reexports-for-standing-folder-keeps-old-index-reexports (reexportsForTheMovedIndexes).
#[test]
fn reexports_for_standing_folder_keeps_old_index_reexports() {
    run_case("reexports-for-standing-folder-keeps-old-index-reexports");
}

/// Captured case:
/// plan-old-top-docs-appends-records-under-source-and-commit (planOldTopDocs).
#[test]
fn plan_old_top_docs_appends_records_under_source_and_commit() {
    run_case("plan-old-top-docs-appends-records-under-source-and-commit");
}

/// Captured case:
/// plan-old-top-docs-answers-sentinel-without-records (planOldTopDocs).
#[test]
fn plan_old_top_docs_answers_sentinel_without_records() {
    run_case("plan-old-top-docs-answers-sentinel-without-records");
}

/// Captured case:
/// plan-old-top-docs-refuses-when-the-page-is-missing (planOldTopDocs).
#[test]
fn plan_old_top_docs_refuses_when_the_page_is_missing() {
    run_case("plan-old-top-docs-refuses-when-the-page-is-missing");
}

/// Captured case:
/// the-index-of-one-target-folder-writes-wrong-list (theIndexOfOneTargetFolder).
#[test]
fn the_index_of_one_target_folder_writes_wrong_list() {
    run_case("the-index-of-one-target-folder-writes-wrong-list");
}

/// Captured case:
/// the-index-of-one-target-folder-keeps-correct-list (theIndexOfOneTargetFolder).
#[test]
fn the_index_of_one_target_folder_keeps_correct_list() {
    run_case("the-index-of-one-target-folder-keeps-correct-list");
}

/// Captured case:
/// the-index-of-one-target-folder-answers-no-index-for-another-target (theIndexOfOneTargetFolder).
#[test]
fn the_index_of_one_target_folder_answers_no_index_for_another_target() {
    run_case("the-index-of-one-target-folder-answers-no-index-for-another-target");
}

/// Captured case:
/// the-index-of-one-target-folder-merges-standing-and-other-index (theIndexOfOneTargetFolder).
#[test]
fn the_index_of_one_target_folder_merges_standing_and_other_index() {
    run_case("the-index-of-one-target-folder-merges-standing-and-other-index");
}

/// Captured case:
/// the-index-of-one-target-folder-refuses-unsplit-line-on-merge (theIndexOfOneTargetFolder).
#[test]
fn the_index_of_one_target_folder_refuses_unsplit_line_on_merge() {
    run_case("the-index-of-one-target-folder-refuses-unsplit-line-on-merge");
}

/// Captured case:
/// the-indexes-of-files-leaving-splits-new-indexes-and-rewrites-old (theIndexesOfTheFilesLeaving).
#[test]
fn the_indexes_of_files_leaving_splits_new_indexes_and_rewrites_old() {
    run_case("the-indexes-of-files-leaving-splits-new-indexes-and-rewrites-old");
}

/// Captured case:
/// the-indexes-of-files-leaving-merges-a-standing-target-index (theIndexesOfTheFilesLeaving).
#[test]
fn the_indexes_of_files_leaving_merges_a_standing_target_index() {
    run_case("the-indexes-of-files-leaving-merges-a-standing-target-index");
}

/// Captured case:
/// the-indexes-of-files-leaving-without-old-index-answers-nothing (theIndexesOfTheFilesLeaving).
#[test]
fn the_indexes_of_files_leaving_without_old_index_answers_nothing() {
    run_case("the-indexes-of-files-leaving-without-old-index-answers-nothing");
}

/// Captured case:
/// the-indexes-of-files-leaving-refuses-target-without-a-sentence (theIndexesOfTheFilesLeaving).
#[test]
fn the_indexes_of_files_leaving_refuses_target_without_a_sentence() {
    run_case("the-indexes-of-files-leaving-refuses-target-without-a-sentence");
}

/// Captured case:
/// the-indexes-of-files-leaving-refuses-target-with-no-placed-line (theIndexesOfTheFilesLeaving).
#[test]
fn the_indexes_of_files_leaving_refuses_target_with_no_placed_line() {
    run_case("the-indexes-of-files-leaving-refuses-target-with-no-placed-line");
}

/// Captured case:
/// plan-indexes-writes-a-wrong-list (planIndexes).
#[test]
fn plan_indexes_writes_a_wrong_list() {
    run_case("plan-indexes-writes-a-wrong-list");
}

/// Captured case:
/// plan-indexes-keeps-a-correct-list (planIndexes).
#[test]
fn plan_indexes_keeps_a_correct_list() {
    run_case("plan-indexes-keeps-a-correct-list");
}

/// Captured case:
/// plan-indexes-answers-nothing-without-an-index (planIndexes).
#[test]
fn plan_indexes_answers_nothing_without_an_index() {
    run_case("plan-indexes-answers-nothing-without-an-index");
}

/// Captured case:
/// plan-indexes-delegates-when-files-are-leaving (planIndexes).
#[test]
fn plan_indexes_delegates_when_files_are_leaving() {
    run_case("plan-indexes-delegates-when-files-are-leaving");
}

/// Captured case:
/// plan-indexes-merges-a-split-into-standing-index-and-declares-child-folders (planIndexes).
#[test]
fn plan_indexes_merges_a_split_into_standing_index_and_declares_child_folders() {
    run_case("plan-indexes-merges-a-split-into-standing-index-and-declares-child-folders");
}
