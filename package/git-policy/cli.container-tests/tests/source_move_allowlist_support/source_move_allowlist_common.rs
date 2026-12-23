//! What:
//!  Shared outcome,
//!  JSON and disposable-folder helpers for the allow-list fixture replay.
//! Why:
//!  Both dispatch halves build the same outcome wrapper,
//!  serialize records and materialize synthetic fixture folders under the package target directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const ok = (value) => ({ ok: true, value }); const fail = (error) => ({ ok: false, error });
//! ```

/// Import filesystem helpers for disposable fixtures.
use std::fs;
/// Import paths for fixture folders.
use std::path::Path;
/// Import JSON building for outcomes.
use serde_json::Map;
use serde_json::Value;
/// Import the ordered map type for entry encoding.
use git_policy_cli_container_tests::source_move_allow_collections::OrderedStringMap;
/// Import the refusal type for failure outcomes.
use git_policy_cli_container_tests::source_move_allow_refusal::SourceFolderMoveRefusalError;

/// Build a JSON object from key and value pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// The success outcome wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, value };
/// ```
pub fn success_outcome(value: Value) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", value),
    ]);
}

/// The typed refusal outcome wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name, message } };
/// ```
pub fn refusal_outcome(error: &SourceFolderMoveRefusalError) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            object_of(vec![
                ("name", Value::String(error.name().to_string())),
                ("message", Value::String(error.message.clone())),
            ]),
        ),
    ]);
}

/// Convert one serializable record to a JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(value));
/// ```
pub fn json_of<T: serde::Serialize>(value: T) -> Value {
    return serde_json::to_value(value).expect("port record serializes");
}

/// Convert a string list to a JSON array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Value::Array(items.map(Value::String));
/// ```
pub fn string_array(items: &[String]) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for item in items {
        values.push(Value::String(item.clone()));
    }
    return Value::Array(values);
}

/// Convert an ordered string map to `[key, value]` entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...map.entries()];
/// ```
pub fn ordered_entries_json(entries: &OrderedStringMap<String>) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for (key, value) in entries.iter() {
        values.push(Value::Array(vec![
            Value::String(key.clone()),
            Value::String(value.clone()),
        ]));
    }
    return Value::Array(values);
}

/// Create a disposable fixture folder under the package target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(target, 'source-move-allowlist-'));
/// ```
pub fn fixture_folder() -> tempfile::TempDir {
    let parent: std::path::PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return tempfile::tempdir_in(parent)
        .expect("disposable fixture directory is created");
}

/// Materialize the recorded files,
/// links and folders into one disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const file of request.files) { mkdir(dirname(path), { recursive: true }); if (file.symlinkTo) symlink(...) else writeFile(...); }
/// ```
pub fn materialize(
    request: &Value,
    root: &Path,
) {
    if let Some(folders) = request.get("directories").and_then(Value::as_array) {
        for folder in folders {
            let name: &str = folder.as_str().expect("directory is a string");
            fs::create_dir_all(root.join(name))
                .expect("fixture directory is created");
        }
    }
    if let Some(files) = request.get("files").and_then(Value::as_array) {
        for file in files {
            let relative: String = file["path"]
                .as_str()
                .expect("fixture file path is a string")
                .to_string();
            let path = root.join(&relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .expect("fixture parent directory is created");
            }
            if let Some(target) = file.get("symlinkTo").and_then(Value::as_str) {
                std::os::unix::fs::symlink(target, &path)
                    .expect("fixture symlink is created");
            } else {
                let body: String = match file.get("text").and_then(Value::as_str) {
                    Some(found) => found.to_string(),
                    None => String::new(),
                };
                fs::write(&path, body).expect("fixture file is written");
            }
        }
    }
    if let Some(symlinks) = request.get("symlinks").and_then(Value::as_array) {
        for link in symlinks {
            let relative: String = link["path"]
                .as_str()
                .expect("fixture symlink path is a string")
                .to_string();
            let target: String = link["target"]
                .as_str()
                .expect("fixture symlink target is a string")
                .to_string();
            let path = root.join(&relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .expect("fixture parent directory is created");
            }
            std::os::unix::fs::symlink(target, &path)
                .expect("fixture symlink is created");
        }
    }
}
