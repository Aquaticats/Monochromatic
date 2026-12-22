//! What:
//!  Fixture JSON reading,
//!  disposable placeholder replacement and case output collection.
//! Why:
//!  The captured corpus stores `<case>` and `<repo>` placeholders,
//!  and normalizing only those fields keeps the Rust comparisons byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! replaceStrings(value, caseDir, '<case>'); replaceStrings(value, repoRoot, '<repo>');
//! ```

use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The captured driver fixture text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/guest-slot-state/slot-state-driver.json', 'utf8');
/// ```
const DRIVER_FIXTURE: &str = include_str!("../../fixtures/guest-slot-state/slot-state-driver.json");

/// The captured build fixture text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/guest-slot-state/slot-state-build.json', 'utf8');
/// ```
const BUILD_FIXTURE: &str = include_str!("../../fixtures/guest-slot-state/slot-state-build.json");

/// The repository root above this sidecar crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
pub fn repo_root() -> PathBuf {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return match manifest.ancestors().nth(3) {
        Some(found) => found.to_path_buf(),
        None => PathBuf::new(),
    };
}

/// Read one fixture JSON document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path, 'utf8'));
/// ```
pub fn fixture_driver() -> Value {
    return serde_json::from_str(DRIVER_FIXTURE).expect("driver fixture is JSON");
}

/// Read the build fixture JSON document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path, 'utf8'));
/// ```
pub fn fixture_build() -> Value {
    return serde_json::from_str(BUILD_FIXTURE).expect("build fixture is JSON");
}

/// Build a JSON object from field pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// Borrow one required string field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key];
/// ```
pub fn field<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Read a string array as owned words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...value];
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in value.as_array().expect("value is a list") {
        words.push(item.as_str().expect("list item is a string").to_owned());
    }
    return words;
}

/// Replace one substring throughout a JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceAllInJson(value, search, replacement);
/// ```
fn replace_strings(
    value: &Value,
    search: &str,
    replacement: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(text.replace(search, replacement)),
        Value::Array(items) => {
            let mut replaced: Vec<Value> = Vec::new();
            for item in items {
                replaced.push(replace_strings(item, search, replacement));
            }
            Value::Array(replaced)
        }
        Value::Object(members) => {
            let mut replaced: Map<String, Value> = Map::new();
            for (key, item) in members {
                replaced.insert(key.clone(), replace_strings(item, search, replacement));
            }
            Value::Object(replaced)
        }
        _ => value.clone(),
    };
}

/// Replace the captured placeholders with real disposable paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceStrings(replaceStrings(value, '<case>', caseDir), '<repo>', repoRoot);
/// ```
pub fn materialize(
    value: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> Value {
    let with_case: Value = replace_strings(
        value,
        "<case>",
        case_dir.to_string_lossy().as_ref(),
    );
    return replace_strings(
        &with_case,
        "<repo>",
        repo_root.to_string_lossy().as_ref(),
    );
}

/// Replace real disposable paths with the captured placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceStrings(replaceStrings(value, caseDir, '<case>'), repoRoot, '<repo>');
/// ```
pub fn normalize(
    value: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> Value {
    let with_case: Value = replace_strings(
        value,
        case_dir.to_string_lossy().as_ref(),
        "<case>",
    );
    return replace_strings(
        &with_case,
        repo_root.to_string_lossy().as_ref(),
        "<repo>",
    );
}

/// Describe the log folder's existence as the capture did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path, exists, directory: true };
/// ```
fn log_folder_record(case_dir: &Path) -> Value {
    let logs: PathBuf = case_dir.join("logs");
    let exists: bool = logs.is_dir();
    let mut record: Vec<(&str, Value)> = Vec::new();
    record.push((
        "path",
        Value::String(logs.to_string_lossy().into_owned()),
    ));
    record.push(("exists", Value::Bool(exists)));
    if exists {
        record.push(("directory", Value::Bool(true)));
    }
    return object_of(record);
}

/// Collect every directory and file under the run's logs,
/// omitting the snapshot folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of readdirSync(folder)) { ... if (relative === 'snapshot') continue; }
/// ```
fn collect_log_entries(
    logs_root: &Path,
    current: &Path,
    out: &mut Vec<Value>,
) {
    if !current.is_dir() {
        return;
    }
    let entries = match fs::read_dir(current) {
        Ok(found) => found,
        Err(_missing) => return,
    };
    for entry in entries {
        let child = match entry {
            Ok(child) => child,
            Err(_error) => continue,
        };
        let full: PathBuf = child.path();
        let relative: String = match full.strip_prefix(logs_root) {
            Ok(rest) => rest.to_string_lossy().into_owned(),
            Err(_outside) => continue,
        };
        if relative == "snapshot" {
            continue;
        }
        let metadata = match fs::symlink_metadata(full.as_path()) {
            Ok(found) => found,
            Err(_error) => continue,
        };
        if metadata.is_dir() {
            out.push(object_of(vec![
                ("path", Value::String(full.to_string_lossy().into_owned())),
                ("directory", Value::Bool(true)),
            ]));
            collect_log_entries(logs_root, full.as_path(), out);
            continue;
        }
        let mode: u32 = metadata.permissions().mode() & 0o777;
        let content: String = fs::read_to_string(full.as_path()).unwrap_or_default();
        out.push(object_of(vec![
            ("path", Value::String(full.to_string_lossy().into_owned())),
            ("mode", Value::from(mode)),
            ("content", Value::String(content)),
        ]));
    }
}

/// Collect the logs section of one captured case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { directory, entries, snapshotMarkers };
/// ```
pub fn logs_value(case_dir: &Path) -> Value {
    let logs_root: PathBuf = case_dir.join("logs");
    let mut entries: Vec<Value> = Vec::new();
    collect_log_entries(logs_root.as_path(), logs_root.as_path(), &mut entries);
    entries.sort_by(|left, right| {
        let left_path = left["path"].as_str().unwrap_or("");
        let right_path = right["path"].as_str().unwrap_or("");
        return left_path.cmp(right_path);
    });
    let snapshot_paths: [&str; 2] = [
        "logs/snapshot/package/git-policy/cli/Cargo.toml",
        "logs/snapshot/package/git-policy/cli/src/lib.rs",
    ];
    let mut markers: Vec<Value> = Vec::new();
    for relative in snapshot_paths {
        let full: PathBuf = case_dir.join(relative);
        markers.push(object_of(vec![
            ("path", Value::String(full.to_string_lossy().into_owned())),
            ("exists", Value::Bool(full.exists())),
        ]));
    }
    return object_of(vec![
        ("directory", log_folder_record(case_dir)),
        ("entries", Value::Array(entries)),
        ("snapshotMarkers", Value::Array(markers)),
    ]);
}

/// Read the recorded stand-in calls in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// callsPath.split('\n').filter(Boolean).map(JSON.parse);
/// ```
pub fn read_calls(case_dir: &Path) -> Value {
    let calls_path: PathBuf = case_dir.join("standin-calls.jsonl");
    let text: String = match fs::read_to_string(calls_path.as_path()) {
        Ok(read) => read,
        Err(_missing) => return Value::Array(Vec::new()),
    };
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).expect("call line is JSON");
        calls.push(parsed);
    }
    return Value::Array(calls);
}
