//! Shared corpus reader for the captured Rust path token cases.

use git_policy_cli_container_tests::split_rust_path_tokens_characters::{
    NamesFrom,
    names_from,
};
use git_policy_cli_container_tests::split_rust_path_tokens_entries::{
    BraceRead,
    brace_list_from,
};
use git_policy_cli_container_tests::split_rust_path_tokens_paths_in_text::{
    PathBeginning,
    PathInText,
    beginning_text,
    name_touches,
    path_text,
    paths_in,
    written_beginning_of,
};
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Build a JSON object from key and value pairs without an unwrapping macro.
fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// The root holding the committed Rust path token fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-rust-path-tokens");
}

/// Read one non-negative integer field from a fixture request.
fn usize_of(
    request: &Value,
    field: &str,
) -> usize {
    let number: u64 = request[field]
        .as_u64()
        .expect("request field is a non-negative integer");
    return usize::try_from(number).expect("request field fits in usize");
}

/// Parse one captured path beginning name.
fn beginning_of(name: &str) -> PathBeginning {
    return match name {
        "crate" => PathBeginning::Crate,
        "self" => PathBeginning::ThisModule,
        "super" => PathBeginning::Super,
        other => panic!("unknown path beginning {other}"),
    };
}

/// Spell every path the way the TypeScript test helper spells it.
fn spelled_paths(paths: &[PathInText]) -> Vec<String> {
    let mut spelled: Vec<String> = Vec::new();
    for path in paths {
        // The path's beginning and names.
        let written: String = path_text(path);
        if path.in_brace_list {
            spelled.push(format!("{written} in a brace list"));
        } else {
            spelled.push(written);
        }
    }
    return spelled;
}

/// Run one operation from a fixture request and return its captured shape.
fn outcome_of(request: &Value) -> Value {
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    match operation {
        "pathsIn" => {
            let text: &str = request["text"].as_str().expect("text is a string");
            let found: Vec<PathInText> = paths_in(text);
            let paths_value: Value = serde_json::to_value(&found).expect("paths serialize");
            let spelled_value: Value =
                serde_json::to_value(spelled_paths(&found)).expect("spelled paths serialize");
            return object_of(vec![("paths", paths_value), ("spelled", spelled_value)]);
        }
        "braceListFrom" => {
            let text: &str = request["text"].as_str().expect("text is a string");
            let at: usize = usize_of(request, "at");
            let read: BraceRead = brace_list_from(text, at);
            return serde_json::to_value(&read).expect("brace read serializes");
        }
        "namesFrom" => {
            let text: &str = request["text"].as_str().expect("text is a string");
            let from: usize = usize_of(request, "from");
            let read: NamesFrom = names_from(text, from);
            return serde_json::to_value(&read).expect("names read serializes");
        }
        "writtenBeginningOf" => {
            let beginning: PathBeginning = beginning_of(
                request["beginning"]
                    .as_str()
                    .expect("beginning is a string"),
            );
            let up_steps: usize = usize_of(request, "upSteps");
            return Value::String(written_beginning_of(beginning, up_steps));
        }
        "pathText" => {
            let path: PathInText =
                serde_json::from_value(request["path"].clone()).expect("path record is valid");
            return Value::String(path_text(&path));
        }
        "beginningText" => {
            let beginning: PathBeginning = beginning_of(
                request["beginning"]
                    .as_str()
                    .expect("beginning is a string"),
            );
            return Value::String(beginning_text(beginning));
        }
        "nameTouches" => {
            let text: &str = request["text"].as_str().expect("text is a string");
            let at: usize = usize_of(request, "at");
            return Value::Bool(name_touches(text, at));
        }
        other => panic!("unknown path token operation {other}"),
    }
}

/// Run one captured case from the committed Rust path token corpus.
pub fn run_case(case_name: &str) {
    let case_path: PathBuf = fixture_root()
        .join("cases")
        .join(format!("{case_name}.json"));
    let case_text: String = fs::read_to_string(&case_path).expect("case file is readable");
    let case: Value = serde_json::from_str(&case_text).expect("case file is valid JSON");
    let request: &Value = &case["request"];
    let actual: Value = outcome_of(request);
    let expected: &Value = &case["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
