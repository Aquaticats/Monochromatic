//! Placement report controls ported from the TypeScript suites of issue 6360.
//!
//! Each control keeps its guard separate from the cases that call it,
//! so the live checkout and a disposable copy with one planted defect are
//! both read by the same production readers.

mod assert_the_placement_reports_support;

use assert_the_placement_reports_support::companion_deadline_guard::{
    COST_PAGE_PATH,
    DEADLINE_SOURCE_PATH,
    DENOMINATOR_SENTENCE,
    GUEST_ARM_HEADING,
    GUEST_CITATION,
    GUEST_RATIO_LINE,
    deadline_citation_findings,
    guest_arm_heading_findings,
    guest_ratio_and_denominator_findings,
};
use assert_the_placement_reports_support::decided_row_suggestion::{
    TargetFolderRow,
    decided_row_suggestion_of,
    suggestion_findings,
};
use assert_the_placement_reports_support::fixture_trees::{
    copy_relative_file_without,
    disposable_folder,
    fixture_copy,
    plant_conflicting_decided_row,
    plant_extra_file_in_target_folder,
    plant_item_row_that_places_nothing,
    plant_outer_index_same_target,
    plant_target_collision,
    plant_unvisited_folder,
};
use assert_the_placement_reports_support::live_repository_readings::{
    disagreements_on_root,
    movers_reading_on_root,
    outer_index_reading_on_root,
    three_placings_on_root,
};
use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
use std::collections::BTreeMap;

/// The words the sidecar sentinel answers for a file that has no decided row.
const NO_DECIDED_ROW: Option<&str> = None;

/// The exact decided-row sentence the writer prints for `lock/unknown.rs`.
const LOCK_UNKNOWN_ROW_SENTENCE: &str = r#"add to layout-placement/decided/native__lock.json the row {"native/lock/unknown.rs":{"crate":"cli","folder":"lock","file":"unknown","why":"It is one of the files the folder holds: The lock facts."}}"#;

//region The companion deadline's guest timing

#[test]
fn the_page_states_the_guest_arms_figures_under_its_own_heading() {
    let findings = guest_arm_heading_findings(&repository_root());
    assert!(findings.is_empty(), "findings: {findings:?}");
}

#[test]
fn the_page_carries_the_guest_ratio_range_the_arm_printed_and_its_idle_denominator() {
    let findings = guest_ratio_and_denominator_findings(&repository_root());
    assert!(findings.is_empty(), "findings: {findings:?}");
}

#[test]
fn the_constants_own_doc_cites_the_guest_timing_beside_the_hosts() {
    let findings = deadline_citation_findings(&repository_root());
    assert!(findings.is_empty(), "findings: {findings:?}");
}

#[test]
fn a_copy_without_the_guest_arm_heading_is_refused() {
    let repository = repository_root();
    let temporary = disposable_folder("companion-heading-");
    assert!(
        copy_relative_file_without(
            &repository,
            temporary.path(),
            COST_PAGE_PATH,
            GUEST_ARM_HEADING,
        ),
        "the copied page held the guest arm heading"
    );
    let findings = guest_arm_heading_findings(temporary.path());
    assert!(!findings.is_empty(), "the missing heading was not refused");
    assert!(
        findings
            .iter()
            .any(|finding| return finding.contains(GUEST_ARM_HEADING)),
        "findings: {findings:?}"
    );
}

#[test]
fn a_copy_without_the_guest_ratio_range_line_is_refused() {
    let repository = repository_root();
    let temporary = disposable_folder("companion-ratio-");
    assert!(
        copy_relative_file_without(
            &repository,
            temporary.path(),
            COST_PAGE_PATH,
            GUEST_RATIO_LINE,
        ),
        "the copied page held the ratio line"
    );
    let findings = guest_ratio_and_denominator_findings(temporary.path());
    assert!(
        !findings.is_empty(),
        "the missing ratio line was not refused"
    );
    assert!(
        findings
            .iter()
            .any(|finding| return finding.contains(GUEST_RATIO_LINE)),
        "findings: {findings:?}"
    );
}

#[test]
fn a_copy_without_the_idle_guest_denominator_is_refused() {
    let repository = repository_root();
    let temporary = disposable_folder("companion-denominator-");
    assert!(
        copy_relative_file_without(
            &repository,
            temporary.path(),
            COST_PAGE_PATH,
            DENOMINATOR_SENTENCE,
        ),
        "the copied page held the denominator sentence"
    );
    let findings = guest_ratio_and_denominator_findings(temporary.path());
    assert!(
        !findings.is_empty(),
        "the missing denominator sentence was not refused"
    );
    assert!(
        findings
            .iter()
            .any(|finding| return finding.contains(DENOMINATOR_SENTENCE)),
        "findings: {findings:?}"
    );
}

#[test]
fn a_copy_without_the_guest_timing_citation_is_refused() {
    let repository = repository_root();
    let temporary = disposable_folder("companion-citation-");
    assert!(
        copy_relative_file_without(
            &repository,
            temporary.path(),
            DEADLINE_SOURCE_PATH,
            GUEST_CITATION,
        ),
        "the copied source held the guest timing citation"
    );
    let findings = deadline_citation_findings(temporary.path());
    assert!(!findings.is_empty(), "the missing citation was not refused");
    assert!(
        findings
            .iter()
            .any(|finding| return finding.contains(GUEST_CITATION)),
        "findings: {findings:?}"
    );
}

//endregion

//region The mover's checks on the repository's planning data

#[test]
fn the_data_the_group_file_and_the_rows_a_round_decided_read_as_the_shapes_a_move_needs() {
    let reading =
        movers_reading_on_root(&repository_root()).expect("the live mover pre-reading succeeds");
    assert!(reading.item_rows > 0, "the live data holds item rows");
    assert!(reading.decided_rows > 0, "the live data holds decided rows");
    assert!(!reading.queued.is_empty(), "the live order visits folders");
}

#[test]
fn read_placement_refuses_no_folder_of_the_order_no_row_places_nothing_and_no_two_files_end_at_one_target()
 {
    let reading = movers_reading_on_root(&repository_root())
        .expect("the live read_placement sweep refuses no folder");
    assert!(
        reading.placements > 0,
        "the live placement sweep reached files"
    );
}

#[test]
fn the_order_names_every_folder_standing_under_the_source_root_so_no_folder_is_left_unvisited() {
    let reading =
        movers_reading_on_root(&repository_root()).expect("the live mover pre-reading succeeds");
    assert!(!reading.named.is_empty(), "the live order names folders");
    assert!(
        !reading.standing.is_empty(),
        "the live source root holds standing folders"
    );
    assert_eq!(
        reading.unnamed,
        Vec::<String>::new(),
        "no standing folder is left unnamed"
    );
}

#[test]
fn the_movers_fixture_reads_as_the_shape_a_move_needs() {
    let temporary = fixture_copy("movers-base");
    let reading =
        movers_reading_on_root(temporary.path()).expect("the allowed fixture reading succeeds");
    assert_eq!(reading.item_rows, 1);
    assert_eq!(reading.decided_rows, 2);
    assert_eq!(reading.queued, vec!["source_folder".to_string()]);
    assert_eq!(reading.placements, 3);
    assert_eq!(reading.unnamed, Vec::<String>::new());
}

#[test]
fn a_fixture_whose_item_row_places_nothing_is_refused() {
    let temporary = fixture_copy("movers-base");
    plant_item_row_that_places_nothing(temporary.path());
    let error = match movers_reading_on_root(temporary.path()) {
        Ok(_reading) => panic!("the planted item row was not refused"),
        Err(error) => error,
    };
    assert!(
        error.contains("'missing_module::Thing' names the module 'missing_module'"),
        "error: {error}"
    );
    assert!(error.contains("the row places nothing"), "error: {error}");
}

#[test]
fn a_fixture_with_two_files_at_one_target_is_refused() {
    let temporary = fixture_copy("movers-base");
    plant_target_collision(temporary.path());
    let error = match movers_reading_on_root(temporary.path()) {
        Ok(_reading) => panic!("the planted target collision was not refused"),
        Err(error) => error,
    };
    assert!(
        error.contains(
            "'source_folder/dup.rs' and 'source_folder/one.rs' would both end at 'first_target/one.rs'"
        ),
        "error: {error}"
    );
}

#[test]
fn a_fixture_with_an_unvisited_folder_is_named() {
    let temporary = fixture_copy("movers-base");
    plant_unvisited_folder(temporary.path());
    let reading = movers_reading_on_root(temporary.path())
        .expect("the planted unvisited folder is named without a refusal");
    assert_eq!(
        reading.unnamed,
        vec!["standing_unvisited".to_string()],
        "the unvisited folder is named"
    );
    assert!(
        reading
            .standing
            .iter()
            .any(|folder| return folder == "standing_unvisited"),
        "standing: {:?}",
        reading.standing
    );
}

//endregion

//region The two readers of the placement data

#[test]
fn places_every_file_in_one_folder_by_the_readme_order_and_by_the_decided_first_order_the_tree_handed_over()
 {
    let reading = disagreements_on_root(&repository_root(), true)
        .expect("the live tree-handed disagreement reading runs");
    assert_eq!(
        reading.where_lines,
        Vec::<String>::new(),
        "the two orders disagree"
    );
}

#[test]
fn places_every_file_in_one_folder_by_the_readme_order_and_by_the_decided_first_order_no_tree_handed_over()
 {
    let reading = disagreements_on_root(&repository_root(), false)
        .expect("the live no-tree disagreement reading runs");
    assert_eq!(
        reading.where_lines,
        Vec::<String>::new(),
        "the two orders disagree"
    );
}

#[test]
fn live_reads_the_sources_and_the_decided_rows_so_a_reading_that_reached_neither_says_so() {
    let reading = disagreements_on_root(&repository_root(), false).expect("the live reading runs");
    assert!(reading.files > 0, "the live reading walked source files");
    assert!(
        reading.decided_rows > 0,
        "the live reading held decided rows"
    );
}

#[test]
fn a_fixture_whose_files_the_data_places_agrees_across_the_three_placings() {
    let temporary = fixture_copy("movers-base");
    let reading = three_placings_on_root(temporary.path())
        .expect("the allowed fixture three-way reading runs");
    assert_eq!(reading.between_the_readings, Vec::<String>::new());
    assert_eq!(reading.the_tree_and_the_mover, Vec::<String>::new());
    assert_eq!(reading.the_no_tree_and_the_mover, Vec::<String>::new());
    assert_eq!(reading.files, 4);
    assert_eq!(reading.queued_folders, 1);
    assert_eq!(reading.target_folders, 2);
    assert_eq!(reading.decided_rows, 2);
    assert_eq!(reading.placed_by_the_mover, 4);
}

#[test]
fn a_conflicting_decided_row_disagrees_in_both_readings() {
    let temporary = fixture_copy("movers-base");
    plant_conflicting_decided_row(temporary.path());
    let with_tree = disagreements_on_root(temporary.path(), true)
        .expect("the fixture tree-handed reading runs");
    let no_tree =
        disagreements_on_root(temporary.path(), false).expect("the fixture no-tree reading runs");
    for reading in [&with_tree, &no_tree] {
        assert!(
            reading
                .where_lines
                .iter()
                .any(|line| return line.contains("source_folder/one.rs")
                    && line.contains("cli/second_target")),
            "lines: {:?}",
            reading.where_lines
        );
    }
}

#[test]
fn names_one_folder_for_every_source_file_of_the_crate_the_reader_handed_the_tree_and_the_mover_alike_and_the_reader_handed_no_tree_and_the_mover_alike_and_the_two_readings_alike()
 {
    let reading = three_placings_on_root(&repository_root())
        .expect("the live three-way placing reading runs");
    assert_eq!(
        reading.between_the_readings,
        Vec::<String>::new(),
        "the two readings disagree"
    );
    assert_eq!(
        reading.the_tree_and_the_mover,
        Vec::<String>::new(),
        "the tree reading and mover disagree"
    );
    assert_eq!(
        reading.the_no_tree_and_the_mover,
        Vec::<String>::new(),
        "the no-tree reading and mover disagree"
    );
}

#[test]
fn a_row_outside_the_data_makes_the_mover_disagree_with_the_readers() {
    let temporary = fixture_copy("movers-base");
    plant_extra_file_in_target_folder(temporary.path());
    let reading = three_placings_on_root(temporary.path())
        .expect("the fixture three-way placing reading runs");
    assert!(
        reading.between_the_readings.is_empty(),
        "between: {:?}",
        reading.between_the_readings
    );
    for lines in [
        &reading.the_tree_and_the_mover,
        &reading.the_no_tree_and_the_mover,
    ] {
        assert!(
            lines
                .iter()
                .any(|line| return line.contains("second_target/extra.rs")
                    && line.contains("mover second_target")),
            "lines: {lines:?}"
        );
    }
}

#[test]
fn agrees_that_an_outer_index_whose_held_files_all_land_in_another_target_folder_is_no_file_of_one_folder_the_tree_reader_and_the_mover_alike()
 {
    let repository = repository_root();
    let old_index = "safe_file_saving/mod.rs";
    let live_index = "waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/mod.rs";
    let live_folder = "waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file";
    let reading = outer_index_reading_on_root(&repository, &[old_index, live_index], live_folder)
        .expect("the live outer index reading runs");
    assert_eq!(
        reading.tree_rows.get(old_index),
        Some(&None),
        "the old outer index is no file of one folder"
    );
    let live_row = reading
        .tree_rows
        .get(live_index)
        .and_then(|found| return found.as_ref())
        .expect("the live moved index is placed by the tree reader");
    assert_eq!(live_row.crate_name, "safe-file-saving");
    assert_eq!(
        live_row.folder,
        "saving_files_so_a_crash_leaves_no_half_file"
    );
    let placed = reading
        .mover_answer
        .placements
        .iter()
        .find(|placement| return placement.source == live_index)
        .expect("the mover placement reader places the live moved index");
    assert_eq!(placed.target, live_index);
    assert_eq!(placed.crate_name, "safe-file-saving");
    assert_eq!(
        placed.target_folder,
        "saving_files_so_a_crash_leaves_no_half_file"
    );
    assert!(
        !reading
            .mover_answer
            .placements
            .iter()
            .any(|placement| return placement.source == old_index),
        "the mover placement reader places no file at the old index path"
    );
}

#[test]
fn a_fixture_copy_of_the_outer_index_names_no_folder_by_the_tree_reader_and_the_mover() {
    let temporary = fixture_copy("outer-index-base");
    let index = "a_folder_with_a_declared_subfolder/mod.rs";
    let folder = "a_folder_with_a_declared_subfolder";
    let reading = outer_index_reading_on_root(temporary.path(), &[index], folder)
        .expect("the fixture outer index reading runs");
    assert_eq!(reading.tree_rows.get(index), Some(&None));
    assert_eq!(reading.no_tree_rows.get(index), Some(&None));
    assert!(
        !reading
            .mover_answer
            .placements
            .iter()
            .any(|placement| return placement.source == index),
        "the mover places no row for the retired index"
    );
    assert!(
        reading
            .mover_answer
            .removed_indexes
            .iter()
            .any(|removed| return removed == index),
        "the mover retires the outer index: {:?}",
        reading.mover_answer.removed_indexes
    );
}

#[test]
fn a_fixture_copy_whose_subfolder_file_lands_in_the_folder_target_is_placed_by_the_tree_reader() {
    let temporary = fixture_copy("outer-index-base");
    plant_outer_index_same_target(temporary.path());
    let index = "a_folder_with_a_declared_subfolder/mod.rs";
    let folder = "a_folder_with_a_declared_subfolder";
    let reading = outer_index_reading_on_root(temporary.path(), &[index], folder)
        .expect("the planted outer index reading runs");
    let row = reading
        .tree_rows
        .get(index)
        .and_then(|found| return found.as_ref())
        .expect("the tree reader places the index when all its files land in one target");
    assert_eq!(row.folder, "target_one");
}

#[test]
fn live_reads_every_source_file_every_queued_folder_and_the_mover_s_own_placements_so_a_reading_that_reached_nothing_says_so()
 {
    let reading = three_placings_on_root(&repository_root())
        .expect("the live three-way placing reading runs");
    assert!(reading.files > 0, "source files reached");
    assert!(reading.queued_folders > 0, "queued folders reached");
    assert!(reading.target_folders > 0, "target folders reached");
    assert!(reading.decided_rows > 0, "decided rows reached");
    assert!(reading.placed_by_the_mover > 0, "the mover placed files");
}

#[test]
fn prints_the_decided_row_a_writer_adds_for_a_file_the_mover_placed_in_a_target_folder_word_for_word()
 {
    let mut target_rows: BTreeMap<String, TargetFolderRow> = BTreeMap::new();
    let _ = target_rows.insert(
        "lock".to_string(),
        TargetFolderRow {
            crate_name: "cli".to_string(),
            folder: "lock".to_string(),
            sentence: "The lock facts.".to_string(),
        },
    );
    let actual = decided_row_suggestion_of("lock/unknown.rs", "lock", &target_rows, "native");
    let findings: Vec<String> =
        suggestion_findings(actual.as_deref(), Some(LOCK_UNKNOWN_ROW_SENTENCE));
    assert!(findings.is_empty(), "findings: {findings:?}");
    assert_eq!(actual.as_deref(), Some(LOCK_UNKNOWN_ROW_SENTENCE));
}

#[test]
fn names_no_row_for_a_sidecar_or_an_index_and_none_when_the_mover_placed_the_file_in_no_target_folder_the_group_file_names()
 {
    let mut target_rows: BTreeMap<String, TargetFolderRow> = BTreeMap::new();
    let _ = target_rows.insert(
        "lock".to_string(),
        TargetFolderRow {
            crate_name: "cli".to_string(),
            folder: "lock".to_string(),
            sentence: "The lock facts.".to_string(),
        },
    );
    let sidecar =
        decided_row_suggestion_of("lock/unknown_tests.rs", "lock", &target_rows, "native");
    let index = decided_row_suggestion_of("lock/mod.rs", "lock", &target_rows, "native");
    let elsewhere =
        decided_row_suggestion_of("lock/unknown.rs", "elsewhere", &target_rows, "native");
    assert_eq!(sidecar.as_deref(), NO_DECIDED_ROW);
    assert_eq!(index.as_deref(), NO_DECIDED_ROW);
    assert_eq!(elsewhere.as_deref(), NO_DECIDED_ROW);
}

#[test]
fn a_planted_decided_row_format_is_refused() {
    let mut target_rows: BTreeMap<String, TargetFolderRow> = BTreeMap::new();
    let _ = target_rows.insert(
        "lock".to_string(),
        TargetFolderRow {
            crate_name: "cli".to_string(),
            folder: "lock".to_string(),
            sentence: "The lock facts.".to_string(),
        },
    );
    let actual = decided_row_suggestion_of("lock/unknown.rs", "lock", &target_rows, "native")
        .expect("the formatter names a row");
    assert_eq!(
        suggestion_findings(Some(actual.as_str()), Some(LOCK_UNKNOWN_ROW_SENTENCE)),
        Vec::<String>::new(),
        "the allowed format matches"
    );
    let planted = LOCK_UNKNOWN_ROW_SENTENCE.replacen("\"crate\":\"cli\"", "\"crate\": \"cli\"", 1);
    assert_ne!(planted, LOCK_UNKNOWN_ROW_SENTENCE);
    let findings = suggestion_findings(Some(planted.as_str()), Some(LOCK_UNKNOWN_ROW_SENTENCE));
    assert!(!findings.is_empty(), "the planted format was not refused");
}

//endregion
