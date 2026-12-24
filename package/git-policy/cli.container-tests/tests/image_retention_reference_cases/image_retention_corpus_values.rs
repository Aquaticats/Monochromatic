//! What:
//!  Loads the committed image-retention corpus and builds JSON values for comparisons.
//! Why:
//!  Every replay test shares one reader and one typed comparison shape without `serde_json::json!`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cases = JSON.parse(await readFile(fixturePath, 'utf8')).cases;
//! ```

/// Import the parsed JSON value type.
///
/// What:
///     `Value` is serde_json's tree for objects,
///     arrays,
///     strings,
///     numbers,
///     booleans and null.
/// Why:
///     the committed corpus is JSON and every expected value is compared as this tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// Import filesystem and path helpers for the fixture path and build-folder scratch roots.
///
/// What:
///     `std::fs` reads the fixture and creates the scratch parent;
///     `Path` and `PathBuf` address both.
/// Why:
///     tests never use `/tmp` and locate fixtures from the crate manifest directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, mkdirSync } from 'node:fs';
/// import { join } from 'node:path';
/// ```
use std::fs;
/// Import the path types named in the comments above.
///
/// What:
///     `Path` borrows a filesystem path;
///     `PathBuf` owns one.
/// Why:
///     the fixture reader returns an owned path and accepts borrowed joins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Read the committed case list once for a replay test.
///
/// What:
///     reads `fixtures/image-retention/cases.json`,
///     checks the schema version and returns every case value.
/// Why:
///     the committed corpus is the durable oracle captured before the Rust port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadCases(): Value[] {
///   const document = JSON.parse(readFileSync(fixturePath, 'utf8'));
///   if (document.schemaVersion !== 1) throw new Error('schema');
///   return document.cases;
/// }
/// ```
pub fn load_cases() -> Vec<Value> {
    // What: `fixture_path` is the committed JSON document path below the crate.
    // Why:  the test reads the repository copy rather than a generated file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixturePath = join(manifestDir, 'fixtures/image-retention/cases.json');
    // ```
    let fixture_path: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/image-retention/cases.json");
    // What: `bytes` is the fixture file content.
    // Why:  serde_json parses bytes directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(fixturePath, 'utf8');
    // ```
    let bytes: Vec<u8> =
        fs::read(fixture_path.as_path()).expect("the committed corpus is readable");
    // What: `document` is the parsed root JSON value.
    // Why:  the schema check and cases array sit at named fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(text);
    // ```
    let document: Value =
        serde_json::from_slice(bytes.as_slice()).expect("the committed corpus is valid JSON");
    assert_eq!(
        field(&document, "schemaVersion").as_u64(),
        Some(1),
        "the committed corpus schema version"
    );
    // What: `cases` borrows the case array before it is cloned into an owned list.
    // Why:  each test iterates independently and does not keep the document alive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return document.cases.map((item) => structuredClone(item));
    // ```
    let cases: &Vec<Value> = field(&document, "cases")
        .as_array()
        .expect("the corpus holds a cases array");
    assert!(!cases.is_empty(), "the corpus holds cases");
    return cases.clone();
}

/// Borrow one named field of a JSON object.
///
/// What:
///     returns the member or panics naming the missing field.
/// Why:
///     a malformed fixture must fail at the field name rather than a generic unwrap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(value: Value, name: string): Value {
///   if (!(value as any)[name]) throw new Error(`missing ${name}`);
///   return (value as any)[name];
/// }
/// ```
pub fn field<'a>(
    value: &'a Value,
    name: &str,
) -> &'a Value {
    return match value.get(name) {
        Some(member) => member,
        None => panic!("fixture field {name} exists in {value}"),
    };
}

/// Read one JSON string.
///
/// What:
///     returns the borrowed text or panics with the value.
/// Why:
///     fixture case names,
///     IDs and messages are strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function text(value: Value): string {
///   if (typeof value !== 'string') throw new Error('not a string');
///   return value;
/// }
/// ```
pub fn text(value: &Value) -> &str {
    return match value.as_str() {
        Some(text) => text,
        None => panic!("fixture value {value} is a string"),
    };
}

/// Read one JSON whole number.
///
/// What:
///     returns the unsigned value or panics with the value.
/// Why:
///     deadlines and waited milliseconds are whole numbers in the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function integer(value: Value): number {
///   if (typeof value !== 'number') throw new Error('not a number');
///   return value;
/// }
/// ```
pub fn integer(value: &Value) -> u64 {
    return match value.as_u64() {
        Some(number) => number,
        None => panic!("fixture value {value} is an unsigned integer"),
    };
}

/// Read every case of one fixture group.
///
/// What:
///     loads the corpus and keeps cases whose `group` field equals the requested word.
/// Why:
///     each replay module handles one or two groups and can assert it saw every case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cases.filter((item) => item.group === group);
/// ```
pub fn group_cases(group: &str) -> Vec<Value> {
    // What: `selected` collects the matching owned case records.
    // Why:  callers iterate and count cases without reloading the corpus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selected: Value[] = [];
    // ```
    let mut selected: Vec<Value> = Vec::new();
    for case in load_cases() {
        if text(field(&case, "group")) == group {
            selected.push(case);
        }
    }
    assert!(!selected.is_empty(), "group {group} holds cases");
    return selected;
}

/// Build one JSON object from ordered named values.
///
/// What:
///     inserts each pair into a new serde_json map and wraps it as `Value::Object`.
/// Why:
///     expected records are compared without `serde_json::json!` implicit unwraps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries);
/// ```
pub fn object(entries: Vec<(&str, Value)>) -> Value {
    // What: `members` is the owned JSON map being filled.
    // Why:  serde_json compares objects independent of key insertion order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const members: Record<string, Value> = {};
    // ```
    let mut members = serde_json::Map::new();
    for (name, value) in entries {
        members.insert(String::from(name), value);
    }
    return Value::Object(members);
}

/// Build a JSON array from owned string values.
///
/// What:
///     turns each Rust string into `Value::String` in order.
/// Why:
///     IDs,
///     argument arrays and lines are compared as JSON string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// values.map((item) => item);
/// ```
pub fn strings_value(values: &[String]) -> Value {
    // What: `items` collects one JSON string per Rust string.
    // Why:  serde_json owns cloned strings inside the value tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items: Value[] = [];
    // ```
    let mut items: Vec<Value> = Vec::new();
    for value in values {
        items.push(Value::String(value.clone()));
    }
    return Value::Array(items);
}

/// Build a JSON array from whole numbers.
///
/// What:
///     turns each `u64` into a JSON number in order.
/// Why:
///     recorded wait intervals are compared as a number list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// values.map((number) => number);
/// ```
pub fn numbers_value(values: &[u64]) -> Value {
    // What: `items` collects one JSON number per Rust number.
    // Why:  serde_json::Value::from builds a number without a macro.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items: Value[] = [];
    // ```
    let mut items: Vec<Value> = Vec::new();
    for value in values {
        items.push(Value::from(*value));
    }
    return Value::Array(items);
}

/// Assert that a replayed case produced its captured success value.
///
/// What:
///     checks `expected.kind == "ok"` and compares the actual JSON tree with `expected.value`.
/// Why:
///     every group uses one exact comparison with the case id in the failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(expected.kind, 'ok'); assert.deepEqual(actual, expected.value);
/// ```
pub fn assert_ok(
    case_id: &str,
    expected: &Value,
    actual: Value,
) {
    assert_eq!(
        field(expected, "kind").as_str(),
        Some("ok"),
        "case {case_id} expects success"
    );
    assert_eq!(&actual, field(expected, "value"), "case {case_id}");
}

/// Assert that a replayed case produced its captured refusal.
///
/// What:
///     checks `expected.kind == "error"`,
///     the error class name and the exact sentence.
/// Why:
///     rejected inputs are part of the durable oracle and must match both name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(expected.kind, 'error');
/// assert.equal(name, expected.name);
/// assert.equal(message, expected.message);
/// ```
pub fn assert_error(
    case_id: &str,
    expected: &Value,
    actual_name: &str,
    actual_message: &str,
) {
    assert_eq!(
        field(expected, "kind").as_str(),
        Some("error"),
        "case {case_id} expects a refusal"
    );
    assert_eq!(
        actual_name,
        text(field(expected, "name")),
        "case {case_id} refusal class"
    );
    assert_eq!(
        actual_message,
        text(field(expected, "message")),
        "case {case_id} refusal message"
    );
}

/// The package build folder used as the parent of disposable test trees.
///
/// What:
///     returns the crate's `target` directory and creates it when missing.
/// Why:
///     tests keep every temporary tree under the build folder and never under `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(manifestDir, 'target'), { recursive: true });
/// return join(manifestDir, 'target');
/// ```
pub fn disposable_parent() -> PathBuf {
    // What: `target` is the crate's build directory.
    // Why:  tempfile creates case directories below this existing parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = join(manifestDir, 'target');
    // ```
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    if let Err(error) = fs::create_dir_all(target.as_path()) {
        panic!(
            "disposable test parent {} is created: {error}",
            target.display()
        );
    }
    return target;
}

/// One synthetic container ID taken from the committed corpus.
///
/// What:
///     finds the written-before-look case and returns its captured ID.
/// Why:
///     additional controls reuse the fixture's inert ID instead of writing a hash-like literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cases.find((item) => item.id === 'container-id-file/written-before-look').expected.value.id;
/// ```
pub fn sample_container_id() -> String {
    // What: `cases` owns the loaded corpus cases.
    // Why:  one case holds the inert container ID other tests use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = loadCases();
    // ```
    let cases: Vec<Value> = load_cases();
    for case in cases {
        if text(field(&case, "id")) == "container-id-file/written-before-look" {
            return text(field(field(field(&case, "expected"), "value"), "id")).to_owned();
        }
    }
    panic!("the corpus holds the written-before-look container ID");
}
