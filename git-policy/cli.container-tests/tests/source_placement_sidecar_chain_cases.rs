//! Sidecar subject chains:
//! follow,
//! refuse a circle,
//! refuse an overlong chain.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::source_placement::{
    OneFilesPlacement,
    PlacementData,
    PlacementInputs,
    PlacementRow,
    PlacementRowAnswer,
    SourceFile,
    TheCallersOrderForASubject,
    TheFolderAFileStandsIn,
    TheSubjectFilesRow,
};
use git_policy_cli_container_tests::source_placement_the_row_of_a_subject_sidecar::{
    the_row_of_a_subject_sidecar,
    the_subject_by_the_callers_order,
};
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// A source file record of the fixture folder.
fn source_file(
    module: &str,
    sidecar: bool,
) -> SourceFile {
    return SourceFile {
        path: format!("folder/{module}.rs"),
        module: module.to_string(),
        text: String::new(),
        sidecar,
        test_target: false,
        declared_by: Vec::new(),
    };
}

/// An empty placement data value for the row rules.
fn empty_data() -> PlacementData {
    return PlacementData {
        placements: BTreeMap::new(),
        folder_placement: BTreeMap::new(),
        new_target_folders: BTreeMap::new(),
        rows_whose_file_is_gone: Vec::new(),
        item_placements: BTreeMap::new(),
    };
}

/// The folder the sidecar stands in.
fn own_folder() -> TheFolderAFileStandsIn {
    return TheFolderAFileStandsIn {
        folder: "folder".to_string(),
        targets: Vec::new(),
    };
}

/// Run the subject-sidecar row reader with one callback.
fn run_subject_case(
    data: &PlacementData,
    followed: &BTreeSet<String>,
    place_the_subject: Option<&TheCallersOrderForASubject<'_>>,
    place_the_file: &TheSubjectFilesRow<'_>,
) -> OneFilesPlacement {
    let inputs = PlacementInputs {
        data,
        decided: &BTreeMap::new(),
        group: None,
        program_crate: "cli",
        source_folder: "native",
    };
    let file: SourceFile = source_file("a_tests", true);
    let subject_file: SourceFile = source_file("b_tests", true);
    let own: TheFolderAFileStandsIn = own_folder();
    let result = the_row_of_a_subject_sidecar(
        inputs,
        "folder",
        &[],
        &file,
        &subject_file,
        &own,
        followed,
        place_the_subject,
        place_the_file,
    )
    .expect("the subject-sidecar reader returns an answer");
    return result;
}

#[test]
fn a_circle_in_the_subject_chain_is_refused() {
    let data: PlacementData = empty_data();
    let mut followed: BTreeSet<String> = BTreeSet::new();
    followed.insert("b_tests".to_string());
    let place_the_file = |_file: &SourceFile,
                          _own: Option<&TheFolderAFileStandsIn>,
                          _chain: Option<&BTreeSet<String>>| {
        return Ok(OneFilesPlacement::ByItsOwnRules);
    };
    let answer: OneFilesPlacement = run_subject_case(&data, &followed, None, &place_the_file);
    assert_eq!(
        answer,
        OneFilesPlacement::Refusal(
            "'folder/a_tests.rs' follows b_tests, whose chain of subjects runs in a circle: its subject cannot be followed to a place".to_string()
        )
    );
}

#[test]
fn a_chain_longer_than_eight_sidecars_is_refused() {
    let data: PlacementData = empty_data();
    let mut followed: BTreeSet<String> = BTreeSet::new();
    followed.insert("one".to_string());
    followed.insert("two".to_string());
    followed.insert("three".to_string());
    followed.insert("four".to_string());
    followed.insert("five".to_string());
    followed.insert("six".to_string());
    followed.insert("seven".to_string());
    followed.insert("eight".to_string());
    let place_the_file = |_file: &SourceFile,
                          _own: Option<&TheFolderAFileStandsIn>,
                          _chain: Option<&BTreeSet<String>>| {
        return Ok(OneFilesPlacement::ByItsOwnRules);
    };
    let answer: OneFilesPlacement = run_subject_case(&data, &followed, None, &place_the_file);
    assert_eq!(
        answer,
        OneFilesPlacement::Refusal(
            "'folder/a_tests.rs' follows a chain of subjects longer than 8 sidecars, so its subject cannot be followed to a place".to_string()
        )
    );
}

#[test]
fn the_next_step_receives_the_chain_with_its_subject() {
    let data: PlacementData = empty_data();
    let followed: BTreeSet<String> = BTreeSet::new();
    let place_the_file = |_file: &SourceFile,
                          _own: Option<&TheFolderAFileStandsIn>,
                          chain: Option<&BTreeSet<String>>| {
        assert!(
            chain.expect("chain is handed").contains("b_tests"),
            "the next subject is in the chain"
        );
        return Ok(OneFilesPlacement::Row(PlacementRowAnswer {
            row: PlacementRow {
                crate_name: "cli".to_string(),
                folder: "target".to_string(),
                file: "placed".to_string(),
            },
            rule: "the callback rule".to_string(),
        }));
    };
    let answer: OneFilesPlacement = run_subject_case(&data, &followed, None, &place_the_file);
    assert_eq!(
        answer,
        OneFilesPlacement::Row(PlacementRowAnswer {
            row: PlacementRow {
                crate_name: "cli".to_string(),
                folder: "target".to_string(),
                file: "placed".to_string(),
            },
            rule: "the callback rule".to_string(),
        })
    );
}

#[test]
fn own_rules_fall_back_to_the_callers_order_then_the_data_row() {
    let data: PlacementData = empty_data();
    let followed: BTreeSet<String> = BTreeSet::new();
    let place_the_file = |_file: &SourceFile,
                          _own: Option<&TheFolderAFileStandsIn>,
                          _chain: Option<&BTreeSet<String>>| {
        return Ok(OneFilesPlacement::ByItsOwnRules);
    };
    let step_row: PlacementRowAnswer = PlacementRowAnswer {
        row: PlacementRow {
            crate_name: "cli".to_string(),
            folder: "order".to_string(),
            file: "ordered".to_string(),
        },
        rule: "the caller's order".to_string(),
    };
    let ask = |_subject: &SourceFile| {
        return Some(step_row.clone());
    };
    let ordered_answer: OneFilesPlacement =
        run_subject_case(&data, &followed, Some(&ask), &place_the_file);
    assert_eq!(ordered_answer, OneFilesPlacement::Row(step_row));
    let mut row_data: PlacementData = empty_data();
    row_data.placements.insert(
        "b_tests".to_string(),
        PlacementRow {
            crate_name: "cli".to_string(),
            folder: "from_data".to_string(),
            file: "b_tests".to_string(),
        },
    );
    let data_answer: OneFilesPlacement =
        run_subject_case(&row_data, &followed, None, &place_the_file);
    assert_eq!(
        data_answer,
        OneFilesPlacement::Row(PlacementRowAnswer {
            row: PlacementRow {
                crate_name: "cli".to_string(),
                folder: "from_data".to_string(),
                file: "b_tests".to_string(),
            },
            rule: "the planning data's row for this module".to_string(),
        })
    );
    assert_eq!(
        the_subject_by_the_callers_order(None, &source_file("x", false)),
        None
    );
}

#[test]
fn a_callback_refusal_is_kept() {
    let data: PlacementData = empty_data();
    let followed: BTreeSet<String> = BTreeSet::new();
    let place_the_file = |_file: &SourceFile,
                          _own: Option<&TheFolderAFileStandsIn>,
                          _chain: Option<&BTreeSet<String>>| {
        return Ok(OneFilesPlacement::Refusal(
            "the callback refused".to_string(),
        ));
    };
    let answer: OneFilesPlacement = run_subject_case(&data, &followed, None, &place_the_file);
    assert_eq!(
        answer,
        OneFilesPlacement::Refusal("the callback refused".to_string())
    );
}
