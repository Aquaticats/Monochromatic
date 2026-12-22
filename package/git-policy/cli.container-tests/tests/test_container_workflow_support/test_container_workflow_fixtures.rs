//! What:
//!  Readers for the committed test-container workflow reference corpus.
//! Why:
//!  The replay tests take every case input and expected result from the
//!  committed JSON and its digest index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(readFileSync(join(fixtureDirectory, 'cases.json'), 'utf8'))
//! ```

/// Import filesystem reads for the committed fixture bytes.
use std::fs;
/// Import path types for fixture locations.
use std::path::PathBuf;

/// Import JSON value types.
use serde_json::Value;

/// Absolute path of the committed workflow fixture directory.
pub fn fixture_directory() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/test-container-workflow");
}

/// Read one committed fixture JSON document.
pub fn read_fixture_json(name: &str) -> Value {
    let path: PathBuf = fixture_directory().join(name);
    let text: String = fs::read_to_string(path).expect("fixture JSON is readable");
    return serde_json::from_str(text.as_str()).expect("fixture JSON is valid");
}

/// Read one fixture file's exact bytes.
pub fn read_fixture_bytes(path: &str) -> Vec<u8> {
    return fs::read(fixture_directory().join(path)).expect("fixture file is readable");
}

/// Read a JSON string array as owned Rust strings.
pub fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("value is an array");
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        strings.push(
            item.as_str()
                .expect("array item is a string")
                .to_string(),
        );
    }
    return strings;
}

/// Find one case by exact name in the corpus.
pub fn case_named<'corpus>(
    corpus: &'corpus Value,
    name: &str,
) -> &'corpus Value {
    let cases: &Vec<Value> = corpus["cases"].as_array().expect("cases array");
    for case in cases {
        if case["name"].as_str() == Some(name) {
            return case;
        }
    }
    panic!("fixture case {name} is present");
}

/// Find every case whose name begins with the requested prefix.
pub fn cases_with_prefix<'corpus>(
    corpus: &'corpus Value,
    prefix: &str,
) -> Vec<&'corpus Value> {
    let cases: &Vec<Value> = corpus["cases"].as_array().expect("cases array");
    let mut selected: Vec<&Value> = Vec::new();
    for case in cases {
        if case["name"]
            .as_str()
            .expect("case name")
            .starts_with(prefix)
        {
            selected.push(case);
        }
    }
    return selected;
}
