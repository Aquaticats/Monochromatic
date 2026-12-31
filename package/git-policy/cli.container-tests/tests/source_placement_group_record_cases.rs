//! Group record reading and refusal cases for the placement cycle.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::source_placement_group_record::ShelfKind;
use git_policy_cli_container_tests::source_placement_reading_the_group_record::{
    group_of_record,
    read_group_record,
};
use serde_json::Value;

/// Parse one literal JSON record used by a refusal control.
fn record_of(text: &str) -> Value {
    return serde_json::from_str(text).expect("group record literal is valid JSON");
}

#[test]
fn valid_group_record_reads_shelves_libraries_and_rows() {
    let record: Value = record_of(
        r#"{
            "shelves": {"entry_shelf": {"kind": "entry", "purpose": "One folder.", "children": ["a_folder", 7]}},
            "libraries": {
                "lifted": {"spelled_as": "lifted", "stands": "lifted", "holds_target_folders": true},
                "ignored": {"spelled_as": "ignored"}
            },
            "target_folders": {
                "cli/a_folder": {"crate": "cli", "folder": "a_folder", "stands_under": "entry_shelf", "why": "why", "what_it_holds": "Holds things."},
                "cli/b_folder": {"crate": "cli", "folder": "b_folder", "stands_under": "entry_shelf", "why": "why"}
            }
        }"#,
    );
    let group = group_of_record(&record).expect("valid group record is read");
    let shelf = group.shelves.get("entry_shelf").expect("shelf is present");
    assert_eq!(shelf.kind, ShelfKind::Entry);
    assert_eq!(shelf.children, vec!["a_folder".to_string()]);
    assert!(group.libraries.contains_key("lifted"));
    assert!(!group.libraries.contains_key("ignored"));
    assert_eq!(
        group
            .rows
            .get("cli/a_folder")
            .and_then(|row| return row.what_it_holds.clone()),
        Some("Holds things.".to_string())
    );
    assert_eq!(
        group
            .rows
            .get("cli/b_folder")
            .and_then(|row| return row.what_it_holds.clone()),
        None
    );
}

#[test]
fn malformed_group_records_keep_the_typescript_refusal_sentences() {
    let cases: [(&str, &str); 5] = [
        (r#"{"shelves": {"s": 3}}"#, "the shelf s is no object"),
        (
            r#"{"shelves": {"s": {"kind": "other", "purpose": "p"}}}"#,
            "the shelf s is neither a group nor an entry",
        ),
        (
            r#"{"shelves": {"s": {"kind": "entry", "purpose": ""}}}"#,
            "the shelf s has no purpose sentence",
        ),
        (
            r#"{"target_folders": {"cli/a": []}}"#,
            "the row cli/a is no object",
        ),
        (
            r#"{"target_folders": {"cli/a": {"crate": "cli"}}}"#,
            "the row cli/a does not hold four strings",
        ),
    ];
    for (text, expected) in cases {
        let record: Value = record_of(text);
        let error = group_of_record(&record).expect_err("malformed record is refused");
        assert_eq!(error.name(), "TheGroupOfEachTargetFolderError");
        assert_eq!(error.findings(), &[expected.to_string()]);
        let rendered: String = error.to_string();
        assert!(rendered.contains("does not hold what the placement data"));
        assert!(rendered.contains(&format!("  {expected}")));
    }
}

#[test]
fn missing_group_record_file_is_refused_as_a_group_error() {
    let missing: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("source-placement-absent-group-record.json");
    let error = read_group_record(&missing).expect_err("missing group file is refused");
    assert_eq!(error.name(), "TheGroupOfEachTargetFolderError");
    assert_eq!(error.findings().len(), 1);
    assert!(
        error.findings()[0].contains("holds no object"),
        "finding: {}",
        error.findings()[0]
    );
}
