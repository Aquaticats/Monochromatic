//! What:
//!  Loads the committed concurrent image corpus and reads its fields.
//! Why:
//!  Every replay and control test reads the same durable oracle without
//!  `serde_json::json!` implicit unwraps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const corpus = JSON.parse(readFileSync(fixturePath, 'utf8'));
//! ```

/// Import filesystem reads for the committed corpus.
use std::fs;
/// Import path types for the crate-relative fixture path.
use std::path::{
    Path,
    PathBuf,
};
/// Import JSON values for fixture documents and cases.
use serde_json::Value;

/// Read the committed corpus document.
///
/// What:
///  parses `fixtures/concurrent-image/cases.json` and checks its schema version.
/// Why:
///  the corpus captures the TypeScript behavior before any Rust edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = JSON.parse(readFileSync(join(manifestDir, 'fixtures/concurrent-image/cases.json'), 'utf8'));
/// ```
pub fn load_corpus() -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/concurrent-image/cases.json");
    let text: String =
        fs::read_to_string(path.as_path()).expect("concurrent image corpus is readable");
    // Only the program's name in the usage line is translated.
    // The recorded text stays as the TypeScript printed it.
    let named: String = text.replace(
        "Usage: node bin/e2e-native-container.ts ",
        "Usage: run_concurrent_suite ",
    );
    let document: Value =
        serde_json::from_str(named.as_str()).expect("concurrent image corpus is valid JSON");
    assert_eq!(
        document.get("schemaVersion").and_then(Value::as_u64),
        Some(1),
        "corpus schema version is one"
    );
    return document;
}

/// Borrow every case of one group.
///
/// What:
///  returns owned case values whose `group` field equals the requested word.
/// Why:
///  each replay test covers one action or the refusal group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// document.cases.filter((item) => item.group === group);
/// ```
pub fn cases_of_group(
    corpus: &Value,
    group: &str,
) -> Vec<Value> {
    let cases: &Vec<Value> = corpus
        .get("cases")
        .and_then(Value::as_array)
        .expect("corpus holds a cases array");
    let mut selected: Vec<Value> = Vec::<Value>::new();
    for case in cases {
        if case.get("group").and_then(Value::as_str) == Some(group) {
            selected.push(case.clone());
        }
    }
    assert!(!selected.is_empty(), "group {group} holds cases");
    return selected;
}

/// Find one case by its identifier.
///
/// What:
///  scans the corpus cases and returns a clone of the matching case;
///  its sibling indexing by position would break when cases reorder.
/// Why:
///  controls reuse scripted responses and expected tags from named cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// corpus.cases.find((item) => item.id === id)
/// ```
pub fn case_by_id(
    corpus: &Value,
    id: &str,
) -> Value {
    let cases: &Vec<Value> = corpus
        .get("cases")
        .and_then(Value::as_array)
        .expect("corpus holds a cases array");
    for case in cases {
        if case.get("id").and_then(Value::as_str) == Some(id) {
            return case.clone();
        }
    }
    panic!("corpus holds case {id}");
}

/// Read one required string field.
///
/// What:
///  returns the borrowed text or panics naming the field;
///  its sibling `Value::as_str` alone would hide which field was malformed.
/// Why:
///  corpus identifiers and messages are strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key]
/// ```
pub fn text<'value>(
    value: &'value Value,
    name: &str,
) -> &'value str {
    return match value.get(name).and_then(Value::as_str) {
        Some(found) => found,
        None => panic!("field {name} is a string in {value}"),
    };
}

/// Read one required object field.
///
/// What:
///  returns the borrowed object or panics naming the field.
/// Why:
///  case inputs and expectations are objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key]
/// ```
pub fn object<'value>(
    value: &'value Value,
    name: &str,
) -> &'value Value {
    return match value.get(name) {
        Some(found) if found.is_object() => found,
        _ => panic!("field {name} is an object in {value}"),
    };
}
