//! What:
//!  Shared fixture loading,
//!  value normalization and scratch helpers
//!  for the branch verification integration tests.
//! Why:
//!  every replay module compares recorded JSON shapes with the same
//!  path and runtime-error normalization rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { fixture, normalize, scratch } from './support.ts';
//! ```

/// The native scripted command stand-in.
pub mod remote_branch_scripted_commands;
/// The main-case real-Git and stand-in command harness.
pub mod remote_branch_main_harness;

/// Import JSON values.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem helpers for scratch directories.
use std::fs;
/// Import path helpers.
use std::path::Path;
use std::path::PathBuf;
/// Import tempfile's directory builder.
use tempfile::TempDir;
/// Import C string and integer types for setting the test timezone.
use std::ffi::{
    CString,
    c_char,
    c_int,
};

// C library functions that set the process local timezone for a replay test.
unsafe extern "C" {
    fn setenv(
        name: *const c_char,
        value: *const c_char,
        overwrite: c_int,
    ) -> c_int;
    fn tzset();
}

/// Set the test process's local timezone to UTC before any local time is formatted.
pub fn use_utc_timezone() {
    // What: `name` and `value` are the C strings `TZ` and `UTC`.
    // Why:  the capture ran with TZ=UTC and nextest runs each test in its own process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.env.TZ = 'UTC';
    // ```
    let name: CString = CString::new("TZ").expect("C string");
    let value: CString = CString::new("UTC").expect("C string");
    // What: `unsafe` sets TZ and refreshes localtime's cached timezone.
    // Why:  timeTextOf prints local hours, minutes and seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tzset();
    // ```
    unsafe {
        setenv(name.as_ptr(), value.as_ptr(), 1);
        tzset();
    }
}

/// The committed branch verification corpus text.
const BRANCH_VERIFICATION_CASES: &str = include_str!(
    "../../fixtures/branch-verification/cases.json"
);

/// Parse the committed branch verification corpus.
pub fn fixture_cases() -> Vec<Value> {
    // What: `document` is the parsed corpus JSON.
    // Why:  every test replays the durable capture rather than regenerating it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // JSON.parse(readFileSync('fixtures/branch-verification/cases.json', 'utf8'));
    // ```
    let document: Value = serde_json::from_str(BRANCH_VERIFICATION_CASES)
        .expect("branch verification corpus is JSON");
    return document["cases"]
        .as_array()
        .expect("cases array")
        .clone();
}

/// Make a disposable scratch directory under the package target folder.
pub fn scratch_root(prefix: &str) -> TempDir {
    // What: `base` is the package's fixture scratch base under target.
    // Why:  rule ATH keeps fixtures out of the system temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // join(CARGO_MANIFEST_DIR, 'target', 'remote-branch-fixture-tests');
    // ```
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("remote-branch-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made under target");
}

/// Replace recorded placeholders with a disposable root path.
pub fn materialize_placeholders(
    text: &str,
    root: &str,
) -> String {
    // What: `<root>` becomes the temp root path for the current case.
    // Why:  fixture inputs and scripted answers use a stable placeholder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.split('<root>').join(root);
    // ```
    return text.replace("<root>", root);
}

/// Replace a temp root and runtime error details with recorded placeholders.
pub fn normalize_string(
    text: &str,
    root: &Path,
) -> String {
    // What: `root_text` is the scratch path replaced by `<root>`.
    // Why:  captured outputs name the disposable folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.split(root).join('<root>');
    // ```
    let root_text: String = root.to_string_lossy().into_owned();
    let mut result: String = text.replace(root_text.as_str(), "<root>");
    // What: `markers` are the two refusals whose parser detail is normalized.
    // Why:  the corpus records `<runtime-error>` after either fixed prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const marker of ['is not JSON: ', 'is not a regular expression: ']) ...
    // ```
    for marker in ["is not JSON: ", "is not a regular expression: "] {
        if let Some(index) = result.find(marker) {
            let cut: usize = index + marker.len();
            result = format!("{}<runtime-error>", &result[..cut]);
        }
    }
    // What: `NODE_PROGRAM` alone becomes `<node>` in landing command words.
    // Why:  the captured Node executable path was normalized to `<node>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result === process.execPath) result = '<node>';
    // ```
    if result == "node" {
        result = String::from("<node>");
    }
    return result;
}

/// Normalize every string inside one JSON value.
pub fn normalize_value(
    value: &Value,
    root: &Path,
) -> Value {
    // What: `normalized` recursively replaces temporary roots in strings.
    // Why:  fixture expectations compare stable text rather than host paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function normalize(value) { ... }
    // ```
    return match value {
        Value::String(text) => Value::String(normalize_string(text.as_str(), root)),
        Value::Array(entries) => Value::Array(
            entries
                .iter()
                .map(|entry| return normalize_value(entry, root))
                .collect(),
        ),
        Value::Object(map) => {
            let mut result: Map<String, Value> = Map::new();
            for (key, entry) in map {
                result.insert(key.clone(), normalize_value(entry, root));
            }
            Value::Object(result)
        }
        other => other.clone(),
    };
}

/// Build a JSON object from named values.
pub fn object_of(
    pairs: Vec<(&str, Value)>,
) -> Value {
    // What: `map` is the JSON object built from each pair.
    // Why:  replay results compare against fixture shapes by key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Object.fromEntries(pairs);
    // ```
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// Read one JSON string array.
pub fn strings_of(value: &Value) -> Vec<String> {
    // What: `entries` is the JSON array borrowed for conversion.
    // Why:  operations read closure inputs and answers from fixture arrays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value.map((entry) => entry as string);
    // ```
    return value
        .as_array()
        .expect("string array")
        .iter()
        .map(|entry| return entry.as_str().expect("string entry").to_owned())
        .collect();
}

/// Convert a string slice into a JSON string array.
pub fn value_of_strings(words: &[String]) -> Value {
    // What: `Value::Array` holds one JSON string per word.
    // Why:  recorded calls and names compare as arrays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // [...words];
    // ```
    return Value::Array(
        words
            .iter()
            .map(|word| return Value::String(word.clone()))
            .collect(),
    );
}

/// Build the `{ok:false,error:{name,message}}` refusal shape or ok value.
pub fn outcome_value(
    result: Result<Value, git_policy_cli_container_tests::remote_branch_error::RemoteBranchError>,
) -> Value {
    // What: `match` wraps success and refusal in the fixture's outcome shape.
    // Why:  both accepted and rejected cases compare one record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return { ok: true, value: await run() }; }
    // catch (error) { return { ok: false, error: { name: error.name, message: error.message } }; }
    // ```
    return match result {
        Ok(value) => object_of(vec![
            ("ok", Value::Bool(true)),
            ("value", value),
        ]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                object_of(vec![
                    ("name", Value::String(error.name().to_owned())),
                    ("message", Value::String(error.message().to_owned())),
                ]),
            ),
        ]),
    };
}

/// The words a recorded landing call holds for this request.
///
/// What:
///  the program's arguments and the settings file after them.
/// Why:
///  the TypeScript named the settings file as the last word,
///  which the landing command has never taken:
///  it reads the settings from its standard input.
///  The recordings stay,
///  and this puts the file where they have it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = [...request.args, request.settingsPath];
/// ```
pub fn recorded_landing_words(
    request: &git_policy_cli_container_tests::remote_branch_commands::LandingCommandRequest,
) -> Vec<String> {
    let mut words: Vec<String> = request.args.clone();
    words.push(request.settings_path.clone());
    return words;
}
