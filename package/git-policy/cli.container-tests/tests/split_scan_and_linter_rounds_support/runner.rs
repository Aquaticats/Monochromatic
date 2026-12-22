//! What:
//!  Case replay helpers for the split scan and linter reference corpus.
//! Why:
//!  Every tree case materializes its own disposable tree,
//!  runs the same public contract the TypeScript capture ran,
//!  and compares the normalized outcome.
//!  Round two's injected runner lives in `linter_replay.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runTreeCase(caseName)
//! ```

/// Import the shared crate source reader.
use git_policy_cli_container_tests::split_placement_inputs::read_crate_sources;
/// Import the split scan and linter public contracts.
use git_policy_cli_container_tests::split_scan_and_linter_rounds::{
    CrateSources,
    ReadingContext,
    SplitScanAndLinterRoundsError,
    folders_handed_to_the_linter,
    round_four,
};
/// Import JSON values for case records.
use serde_json::Value;
/// Import the ordered text map for pure CrateSources inputs.
use std::collections::BTreeMap;
/// Import path types for roots and pure source keys.
use std::path::{
    Path,
    PathBuf,
};

use super::fixture_tree::{
    fixture_root,
    materialize_case,
    read_fixture_json,
    restore_unreadable,
    string_list,
};
use super::linter_replay::evaluate_round_two;
use super::outcome::{
    compare_outcome,
    failure_outcome,
    normalize_root_value,
    success_outcome,
};

// Run one roundFour tree case.
fn evaluate_round_four(
    root: &Path,
    root_text: &str,
) -> Value {
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    return match read_crate_sources(&context) {
        Ok(sources) => {
            let reading = round_four(&sources);
            let value: Value = serde_json::to_value(&reading).expect("round reading serializes");
            success_outcome(value, root_text)
        }
        Err(error) => {
            let refusal: SplitScanAndLinterRoundsError =
                SplitScanAndLinterRoundsError::from(error);
            failure_outcome(&refusal, root_text)
        }
    };
}

// Run one foldersHandedToTheLinter tree case.
fn evaluate_folders(
    root: &Path,
    root_text: &str,
) -> Value {
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    return match folders_handed_to_the_linter(&context) {
        Ok(handed) => {
            let value: Value =
                serde_json::to_value(&handed).expect("folders handed serializes");
            success_outcome(value, root_text)
        }
        Err(error) => failure_outcome(&error, root_text),
    };
}

/// What:
///  Run one committed tree case and compare its normalized outcome.
/// Why:
///  Every case has its own request,
///  tree operations and expected envelope in the durable corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTreeCase(caseName: string): Value
/// ```
pub fn check_tree_case(case_name: &str) -> Value {
    let case_dir: PathBuf = fixture_root().join("cases").join(case_name);
    let record: Value = read_fixture_json(&format!("cases/{case_name}/case.json"));
    let (temporary, root) = materialize_case(case_dir.as_path(), &record);
    let root_text: String = root.to_string_lossy().into_owned();
    let operation: &str = record["request"]["operation"]
        .as_str()
        .expect("operation is a string");
    let raw_outcome: Value = match operation {
        "roundFour" => evaluate_round_four(root.as_path(), root_text.as_str()),
        "foldersHandedToTheLinter" => evaluate_folders(root.as_path(), root_text.as_str()),
        "roundTwo" => evaluate_round_two(&record, root.as_path(), root_text.as_str()),
        other => panic!("unknown operation {other}"),
    };
    restore_unreadable(root.as_path(), &record);
    let normalized: Value = normalize_root_value(&raw_outcome, root_text.as_str());
    compare_outcome(&normalized, &record["expected"], case_name);
    drop(temporary);
    return normalized;
}

/// What:
///  Run every committed tree case of one operation.
/// Why:
///  A loop over the corpus keeps every captured case covered even when a named
///  test only points at one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const caseName of treeCaseNames(operation)) runTreeCase(caseName);
/// ```
pub fn check_all_tree_cases_of(operation: &str) -> usize {
    let cases_root: PathBuf = fixture_root().join("cases");
    let mut names: Vec<String> = Vec::new();
    let entries = std::fs::read_dir(cases_root.as_path()).expect("case folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("case entry is readable");
        if entry
            .file_type()
            .expect("case entry type is readable")
            .is_dir()
        {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    let mut seen: usize = 0;
    for name in names {
        let record: Value = read_fixture_json(&format!("cases/{name}/case.json"));
        if record["request"]["operation"].as_str() != Some(operation) {
            continue;
        }
        let _outcome: Value = check_tree_case(name.as_str());
        seen += 1;
    }
    assert!(seen > 0, "cases for {operation} are present");
    return seen;
}

/// What:
///  Run every committed pure round four case.
/// Why:
///  The pure cases cover the call-shape predicates without a tree walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const one of pureCases.cases) assert.deepEqual(roundFour(one.input), one.expected.value);
/// ```
pub fn check_pure_cases() -> usize {
    let document: Value = read_fixture_json("pure-cases.json");
    let cases = document["cases"].as_array().expect("pure cases are a list");
    let mut seen: usize = 0;
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name is a string");
        let files: Vec<PathBuf> = string_list(case["input"].get("files"))
            .into_iter()
            .map(|text| return PathBuf::from(text))
            .collect();
        let sources_paths: Vec<PathBuf> = string_list(case["input"].get("sources"))
            .into_iter()
            .map(|text| return PathBuf::from(text))
            .collect();
        let mut texts: BTreeMap<PathBuf, String> = BTreeMap::new();
        for pair in case["input"]["texts"]
            .as_array()
            .expect("texts are a list")
        {
            let path: &str = pair[0].as_str().expect("text path is a string");
            let text: &str = pair[1].as_str().expect("source text is a string");
            let _previous = texts.insert(PathBuf::from(path), text.to_owned());
        }
        let sources = CrateSources {
            files,
            sources: sources_paths,
            texts,
        };
        let reading = round_four(&sources);
        let actual: Value = serde_json::to_value(&reading).expect("round reading serializes");
        compare_outcome(&actual, &case["expected"]["value"], name);
        seen += 1;
    }
    assert!(seen > 0, "pure round four cases are present");
    return seen;
}
