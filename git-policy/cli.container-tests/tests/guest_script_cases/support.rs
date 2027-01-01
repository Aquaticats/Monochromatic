//! Shared readers for the guest script captured fixtures.

use git_policy_cli_container_tests::guest_script_backend_words::GuestHostnameRule;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

/// The workspace fixture directory.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/guest-control-words");
}

/// Read one fixture file as JSON.
pub fn load_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_root().join(name);
    let bytes: Vec<u8> = fs::read(&path).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

/// The case list of one fixture.
pub fn cases(fixture: &Value) -> &Vec<Value> {
    return fixture["cases"]
        .as_array()
        .expect("fixture cases are a list");
}

/// Read one string field of an object.
pub fn field<'a>(
    value: &'a Value,
    key: &str,
) -> &'a str {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Read an integer field of an object.
pub fn integer(
    value: &Value,
    key: &str,
) -> i64 {
    return value[key]
        .as_i64()
        .unwrap_or_else(|| panic!("field {key} is an integer"));
}

/// Read a string array.
pub fn string_list(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    for item in value.as_array().expect("value is a list") {
        strings.push(item.as_str().expect("list item is a string").to_owned());
    }
    return strings;
}

/// Read an optional string array where JSON null means absent.
pub fn optional_string_list(value: &Value) -> Option<Vec<String>> {
    if value.is_null() {
        return None;
    }
    return Some(string_list(value));
}

/// Replace one substring throughout a JSON value.
pub fn replace_text(
    value: &Value,
    from: &str,
    to: &str,
) -> Value {
    match value {
        Value::String(text) => return Value::String(text.replace(from, to)),
        Value::Array(items) => {
            let mut replaced: Vec<Value> = Vec::new();
            for item in items {
                replaced.push(replace_text(item, from, to));
            }
            return Value::Array(replaced);
        }
        Value::Object(members) => {
            let mut replaced: Map<String, Value> = Map::new();
            for (key, item) in members {
                replaced.insert(key.clone(), replace_text(item, from, to));
            }
            return Value::Object(replaced);
        }
        _ => return value.clone(),
    }
}

/// Replace the `<case>` placeholder in fixture inputs with a disposable folder.
pub fn materialize(
    value: &Value,
    case_dir: &Path,
) -> Value {
    let case_text: &str = case_dir.to_str().expect("case path is UTF-8");
    return replace_text(value, "<case>", case_text);
}

/// Replace a disposable folder in an actual value with the `<case>` placeholder.
pub fn normalize(
    value: &Value,
    case_dir: &Path,
) -> Value {
    let case_text: &str = case_dir.to_str().expect("case path is UTF-8");
    return replace_text(value, case_text, "<case>");
}

/// Build the backend words record from fixture input.
pub fn backend_from_value(value: &Value) -> GuestScriptBackendWords {
    let rule_text: &str = field(value, "hostnameRule");
    let rule: GuestHostnameRule = match rule_text {
        "the-name-itself" => GuestHostnameRule::TheNameItself,
        "prefixed-with-mvm" => GuestHostnameRule::PrefixedWithMvm,
        "from-provider" => {
            let provider: String = value["recordedProvider"].as_str().unwrap_or("").to_owned();
            GuestHostnameRule::FromProvider(provider)
        }
        other => panic!("unknown hostname rule {other}"),
    };
    return GuestScriptBackendWords {
        mvm_argument_words: string_list(&value["mvmArgumentWords"]),
        root_words: string_list(&value["rootWords"]),
        action_words: optional_string_list(&value["actionWords"]),
        guest_shared_folder: field(value, "guestSharedFolder").to_owned(),
        push_destination_prefix: field(value, "pushDestinationPrefix").to_owned(),
        makes_the_shared_folder: optional_string_list(&value["makesTheSharedFolder"]),
        hostname_rule: rule,
    };
}

/// Build the chosen guest record from fixture input.
pub fn chosen_from_value(value: &Value) -> GuestChosen {
    return GuestChosen {
        name: field(value, "name").to_owned(),
        log_dir: field(value, "logDir").to_owned(),
    };
}

/// Check that an expected outcome is a success.
pub fn assert_ok(expected: &Value) {
    assert_eq!(expected["ok"].as_bool(), Some(true), "expected success");
}

/// Compare a refusal with an expected rejected outcome.
pub fn assert_error(
    expected: &Value,
    refusal: &GuestScriptRefusal,
) {
    assert_eq!(expected["ok"].as_bool(), Some(false), "expected refusal");
    assert_eq!(
        expected["error"]["name"].as_str(),
        Some(refusal.name()),
        "error class name"
    );
    assert_eq!(
        expected["error"]["message"].as_str(),
        Some(refusal.message()),
        "error message"
    );
}

/// Compare a rejection with an expected refused outcome,
/// normalizing the case folder.
pub fn assert_error_normalized(
    expected: &Value,
    refusal: &GuestScriptRefusal,
    case_dir: &Path,
) {
    assert_eq!(expected["ok"].as_bool(), Some(false), "expected refusal");
    assert_eq!(
        expected["error"]["name"].as_str(),
        Some(refusal.name()),
        "error class name"
    );
    let case_text: &str = case_dir.to_str().expect("case path is UTF-8");
    let actual_message: String = refusal.message().replace(case_text, "<case>");
    assert_eq!(
        expected["error"]["message"].as_str(),
        Some(actual_message.as_str()),
        "error message"
    );
}

/// Compare a void result with its expected outcome after replacing the case folder.
pub fn assert_void_result_normalized(
    result: Result<(), GuestScriptRefusal>,
    expected: &Value,
    case_dir: &Path,
) {
    match result {
        Ok(()) => assert_ok(expected),
        Err(refusal) => assert_error_normalized(expected, &refusal, case_dir),
    }
}

/// Compare a string-returning result with its expected outcome after replacing the case folder.
pub fn assert_string_result_normalized(
    result: Result<String, GuestScriptRefusal>,
    expected: &Value,
    case_dir: &Path,
) {
    match result {
        Ok(value) => {
            assert_ok(expected);
            assert_eq!(expected["value"].as_str(), Some(value.as_str()));
        }
        Err(refusal) => assert_error_normalized(expected, &refusal, case_dir),
    }
}

/// Compare a void result with its expected outcome.
pub fn assert_void_result(
    result: Result<(), GuestScriptRefusal>,
    expected: &Value,
) {
    match result {
        Ok(()) => assert_ok(expected),
        Err(refusal) => assert_error(expected, &refusal),
    }
}

/// Convert recorded argument arrays into a JSON value.
pub fn calls_value(calls: &[Vec<String>]) -> Value {
    let mut arrays: Vec<Value> = Vec::new();
    for call in calls {
        let mut words: Vec<Value> = Vec::new();
        for word in call {
            words.push(Value::String(word.clone()));
        }
        arrays.push(Value::Array(words));
    }
    return Value::Array(arrays);
}

/// Build a file record for one actual file and a logical `<case>/...` path.
pub fn file_record(
    case_dir: &Path,
    relative: &str,
) -> Value {
    let actual: PathBuf = case_dir.join(relative);
    let mut record: Map<String, Value> = Map::new();
    record.insert(
        String::from("path"),
        Value::String(format!("<case>/{relative}")),
    );
    if !actual.exists() {
        record.insert(String::from("exists"), Value::Bool(false));
        return Value::Object(record);
    }
    record.insert(String::from("exists"), Value::Bool(true));
    let stats = fs::metadata(&actual).expect("file metadata is readable");
    if stats.is_dir() {
        record.insert(String::from("directory"), Value::Bool(true));
        return Value::Object(record);
    }
    record.insert(
        String::from("mode"),
        Value::Number(((stats.permissions().mode() & 0o777) as u64).into()),
    );
    let content: String = fs::read_to_string(&actual).expect("file is UTF-8");
    record.insert(String::from("content"), Value::String(content));
    return Value::Object(record);
}

/// Build the expected list of `.step.sh` and `.launch.sh` files under a case.
pub fn list_script_files(case_dir: &Path) -> Value {
    let mut found: Vec<(String, Value)> = Vec::new();
    collect_script_files(case_dir, case_dir, &mut found);
    found.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut values: Vec<Value> = Vec::new();
    for (_name, value) in found {
        values.push(value);
    }
    return Value::Array(values);
}

/// Walk a directory for detached script files.
fn collect_script_files(
    root: &Path,
    folder: &Path,
    found: &mut Vec<(String, Value)>,
) {
    let entries = fs::read_dir(folder).expect("case directory is readable");
    for entry in entries {
        let child = entry.expect("directory entry is readable");
        let path: PathBuf = child.path();
        if path.is_dir() {
            collect_script_files(root, &path, found);
            continue;
        }
        let name: String = path
            .file_name()
            .expect("file name exists")
            .to_string_lossy()
            .into_owned();
        if !name.ends_with(".step.sh") && !name.ends_with(".launch.sh") {
            continue;
        }
        let relative: String = path
            .strip_prefix(root)
            .expect("file is below case directory")
            .to_string_lossy()
            .into_owned();
        let stats = fs::metadata(&path).expect("script metadata is readable");
        let mut record: Map<String, Value> = Map::new();
        record.insert(
            String::from("path"),
            Value::String(format!("<case>/{relative}")),
        );
        record.insert(
            String::from("mode"),
            Value::Number(((stats.permissions().mode() & 0o777) as u64).into()),
        );
        record.insert(
            String::from("content"),
            Value::String(fs::read_to_string(&path).expect("script is UTF-8")),
        );
        found.push((format!("<case>/{relative}"), Value::Object(record)));
    }
}
