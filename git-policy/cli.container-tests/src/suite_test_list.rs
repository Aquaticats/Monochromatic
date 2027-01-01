//! What:
//!  The list of tests a wrapper gate's suite runs,
//!  read from nextest's JSON list and kept in a file.
//! Why:
//!  Each GitHub share writes the list its image answered,
//!  so the last job compares the union of the shares with names,
//!  never with a count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const names = suiteTestNamesFromNextestListJson(listJson);
//! ```

/// Import JSON values to walk the nextest list document.
use serde_json::Value;
/// Import the ordered set that keeps the list sorted and without repeats.
use std::collections::BTreeSet;

/// Read every test name whose filter match is `matches` from a nextest list JSON document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function suiteTestNamesFromNextestListJson(jsonText: string): string[] | Error
/// ```
pub fn suite_test_names_from_nextest_list_json(json_text: &str) -> Result<Vec<String>, String> {
    let document: Value = serde_json::from_str(json_text)
        .map_err(|error| return format!("the nextest list is not JSON: {error}"))?;
    let Some(suites) = document.get("rust-suites").and_then(Value::as_object) else {
        return Err(String::from("the nextest list holds no rust-suites object"));
    };
    let mut names: BTreeSet<String> = BTreeSet::new();
    for suite in suites.values() {
        let Some(testcases) = suite.get("testcases").and_then(Value::as_object) else {
            continue;
        };
        for (name, testcase) in testcases {
            let matched: bool = testcase
                .get("filter-match")
                .and_then(|filter_match| return filter_match.get("status"))
                .and_then(Value::as_str)
                == Some("matches");
            let ignored: bool = testcase
                .get("ignored")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if matched && !ignored {
                names.insert(name.clone());
            }
        }
    }
    if names.is_empty() {
        return Err(String::from("the nextest list names no test that runs"));
    }
    return Ok(names.into_iter().collect());
}

/// Write one test name per line to a list file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeSuiteTestList(path: string, names: readonly string[]): void | Error
/// ```
pub fn write_suite_test_list(
    path: &str,
    names: &[String],
) -> Result<(), String> {
    let mut body: String = String::new();
    for name in names {
        body.push_str(name.as_str());
        body.push('\n');
    }
    return std::fs::write(path, body)
        .map_err(|error| return format!("the test list {path} could not be written: {error}"));
}

/// Read back a test list file,
/// refusing one that names no test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSuiteTestList(path: string): string[] | Error
/// ```
pub fn read_suite_test_list(path: &str) -> Result<Vec<String>, String> {
    let text: String = std::fs::read_to_string(path)
        .map_err(|error| return format!("the test list {path} could not be read: {error}"))?;
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let name: &str = line.trim();
        if !name.is_empty() {
            names.push(name.to_string());
        }
    }
    if names.is_empty() {
        return Err(format!("the test list {path} names no test"));
    }
    return Ok(names);
}

/// The command words an image runs to list its tests without changing its build selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUITE_LIST_COMMAND = ['cargo', 'nextest', 'list', '--offline', '--locked', '--features', 'test-only-switches', '--all-targets', '--message-format', 'json'];
/// ```
pub fn suite_list_command_words() -> Vec<String> {
    return vec![
        String::from("cargo"),
        String::from("nextest"),
        String::from("list"),
        String::from("--offline"),
        String::from("--locked"),
        String::from("--features"),
        String::from("test-only-switches"),
        String::from("--all-targets"),
        String::from("--message-format"),
        String::from("json"),
    ];
}
