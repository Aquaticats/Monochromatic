//! Shared fixture runner and normalization for the split lifted crate names corpus.

mod operations;

use operations::outcome_of;
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The refusal prefix before a parser or file-reading detail.
const INVALID_JSON_MARKER: &str = "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json is not valid JSON: ";

/// Build a JSON object from key and value pairs without an unwrapping macro.
pub(super) fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// The captured success outcome object.
pub(super) fn success_outcome(value: Value) -> Value {
    return object_of(vec![("ok", Value::Bool(true)), ("value", value)]);
}

/// The captured error outcome object.
pub(super) fn error_outcome(
    name: &str,
    message: &str,
) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            object_of(vec![
                ("name", Value::String(name.to_string())),
                ("message", Value::String(message.to_string())),
            ]),
        ),
    ]);
}

/// The root holding the committed split lifted crate names fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-lifted-crate-names");
}

/// The disposable fixture parent under the package build directory.
fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-lifted-crate-names-fixtures");
    fs::create_dir_all(&parent).expect("fixture scratch parent is created");
    return parent;
}

// Copy one directory tree into a disposable folder, stripping `.fixture`.
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let path: PathBuf = entry.path();
        let target: PathBuf = if path.extension().is_some_and(|ext| return ext == "fixture") {
            to.join(path.file_stem().expect("fixture stem exists"))
        } else {
            to.join(entry.file_name())
        };
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            fs::create_dir_all(&target).expect("fixture subdirectory is created");
            copy_tree(path.as_path(), target.as_path());
        } else if file_type.is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("fixture parent is created");
            }
            let bytes = fs::read(path.as_path()).expect("fixture file is readable");
            fs::write(target.as_path(), bytes).expect("fixture file is written");
        }
    }
}

// Remove a fixture path, doing nothing when it already stands nowhere.
fn remove_path(path: &Path) {
    let metadata = match fs::metadata(path) {
        Ok(found) => found,
        Err(_) => return,
    };
    if metadata.is_dir() {
        fs::remove_dir_all(path).expect("fixture directory is removed");
    } else {
        fs::remove_file(path).expect("fixture file is removed");
    }
}

// Set one fixture file to a mode no read may pass.
fn make_unreadable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let permissions = fs::Permissions::from_mode(0o000);
    fs::set_permissions(path, permissions).expect("fixture mode is set");
}

// Restore a fixture file so its disposable folder can be removed.
fn make_readable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let permissions = fs::Permissions::from_mode(0o600);
    fs::set_permissions(path, permissions).expect("fixture mode is restored");
}

// Apply the request's removals, directories and unreadable paths to one tree.
fn apply_request(
    request: &Value,
    root: &Path,
) {
    for path in string_list(&request["remove"]) {
        remove_path(root.join(path.as_str()).as_path());
    }
    for path in string_list(&request["directories"]) {
        fs::create_dir_all(root.join(path.as_str())).expect("fixture directory is made");
    }
    for path in string_list(&request["unreadable"]) {
        make_unreadable(root.join(path.as_str()).as_path());
    }
}

/// The strings of one JSON array field.
pub(super) fn string_list(value: &Value) -> Vec<String> {
    // The strings found so far.
    let mut out: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            if let Some(text) = item.as_str() {
                out.push(text.to_string());
            }
        }
    }
    return out;
}

// Whether a text carries an operating-system read error detail.
fn has_os_error(text: &str) -> bool {
    return text.contains("(os error ")
        || text.contains("EACCES:")
        || text.contains("ENOENT:")
        || text.contains("EISDIR:")
        || text.contains("Permission denied");
}

// Normalize one sentence the corpus capture documented.
fn normalize_string(
    text: &str,
    root: &str,
) -> String {
    // The sentence with its disposable root replaced.
    let mut out: String = if root.is_empty() {
        text.to_string()
    } else {
        text.replace(root, "<root>")
    };
    if let Some(at) = out.find(INVALID_JSON_MARKER) {
        let head_end: usize = at + INVALID_JSON_MARKER.len();
        let head: String = out[..head_end].to_string();
        let tail: String = out[head_end..].to_string();
        let kept: &str = if has_os_error(tail.as_str()) {
            "<os-error>"
        } else {
            "<json-error>"
        };
        out = format!("{head}{kept}");
    }
    if has_os_error(out.as_str()) {
        out = "<os-error>".to_string();
    }
    return out;
}

// Normalize every string inside one outcome record.
fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_string(text.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(members) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, inner) in members {
                let _ = out.insert(key.clone(), normalize_value(inner, root));
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// Run one captured case from the committed corpus.
pub fn run_case(case_name: &str) {
    let case_root: PathBuf = fixture_root().join("cases").join(case_name);
    let case_text: String =
        fs::read_to_string(case_root.join("case.json")).expect("case file is readable");
    let case: Value = serde_json::from_str(case_text.as_str()).expect("case file is valid JSON");
    let request: &Value = &case["request"];
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    let temp = tempfile::Builder::new()
        .prefix("split-lifted-crate-names-")
        .tempdir_in(scratch_parent())
        .expect("disposable fixture folder is created");
    if let Some(base) = request.get("base").and_then(Value::as_str) {
        let base_path: PathBuf = fixture_root().join("bases").join(base);
        if base_path.is_dir() {
            copy_tree(base_path.as_path(), temp.path());
        }
    }
    let overlay: PathBuf = case_root.join("files");
    if overlay.is_dir() {
        copy_tree(overlay.as_path(), temp.path());
    }
    apply_request(request, temp.path());
    let root_text: String = temp.path().to_string_lossy().into_owned();
    let outcome: Value = outcome_of(operation, request, temp.path());
    for path in string_list(&request["unreadable"]) {
        let target: PathBuf = temp.path().join(path.as_str());
        if target.is_file() {
            make_readable(target.as_path());
        }
    }
    let actual: Value = normalize_value(&outcome, root_text.as_str());
    let expected: &Value = &case["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
