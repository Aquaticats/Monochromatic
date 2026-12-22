//! Shared fixture readers and materializers for the Git container campaign replay.
//!
//! What:
//!  Loads the committed workflow fixture,
//!  materializes case directories and normalizes paths and error details for comparison.
//! Why:
//!  Every case reads one durable TypeScript capture and never touches the repository tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(await readFile(join(fixtureFolder, 'workflow.json'), 'utf8'))
//! ```

/// Import the shared unit state record.
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import the planted control record.
use git_policy_cli_mutation::planted_evidence_record::PlantedControl;
/// Import JSON values and maps.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem and path calls for fixture materialization.
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory builder.
use tempfile::{
    Builder,
    TempDir,
};

/// Node filesystem error codes whose runtime detail the capture normalized.
const ERROR_CODES: &[&str] = &["ENOENT", "ENOTDIR", "EISDIR", "EEXIST", "EACCES", "EPERM"];

/// Load the committed workflow fixture document.
pub fn load_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/run-git-container-campaign/workflow.json"
    ))
    .expect("the workflow fixture is JSON");
}

/// Read a required text field from a fixture object.
pub fn text<'text>(
    object: &'text Value,
    key: &str,
) -> &'text str {
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

/// Read an array of strings from a fixture value.
pub fn strings(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("fixture string array exists")
        .iter()
        .map(|entry| return String::from(entry.as_str().expect("fixture entry is text")))
        .collect();
}

/// Read a fixture environment map into a sorted map.
pub fn environment_of(value: &Value) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let Some(object) = value.as_object() else {
        return environment;
    };
    for (name, entry) in object {
        environment.insert(
            name.clone(),
            String::from(entry.as_str().expect("environment value is text")),
        );
    }
    return environment;
}

/// Read the fixture controls table.
pub fn fixture_controls(fixture: &Value) -> Vec<PlantedControl> {
    let entries = fixture["fixture"]["controls"]
        .as_array()
        .expect("fixture controls are an array");
    let mut controls: Vec<PlantedControl> = Vec::new();
    for entry in entries {
        controls.push(PlantedControl {
            name: String::from(text(entry, "name")),
            file: String::from(text(entry, "file")),
            from: String::from(text(entry, "from")),
            to: String::from(text(entry, "to")),
            failing: String::from(text(entry, "failing")),
        });
    }
    return controls;
}

/// Read the fixture harness identity.
pub fn fixture_harness(fixture: &Value) -> String {
    return String::from(text(&fixture["fixture"], "harness"));
}

/// Read one inspect map into unit states.
pub fn inspect_of(value: &Value) -> BTreeMap<String, UnitState> {
    let mut inspect: BTreeMap<String, UnitState> = BTreeMap::new();
    let Some(object) = value.as_object() else {
        return inspect;
    };
    for (unit, entry) in object {
        inspect.insert(
            unit.clone(),
            UnitState {
                state: String::from(text(entry, "state")),
                invocation: String::from(text(entry, "invocation")),
            },
        );
    }
    return inspect;
}

/// Replace every literal root placeholder in text.
pub fn replace_root(
    value: &str,
    root: &str,
) -> String {
    return String::from(value).replace("<root>", root);
}

/// Write one fixture file below a case root.
pub fn write_case_file(
    root: &Path,
    relative: &str,
    content: &str,
) {
    let expanded: String = replace_root(relative, root.to_string_lossy().as_ref());
    let path: PathBuf = root.join(expanded);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent folder is created");
    }
    fs::write(path, replace_root(content, root.to_string_lossy().as_ref()).as_bytes())
        .expect("fixture file is written");
}

/// Copy the committed sample crate into a case folder stripping the `.fixture` suffix.
fn copy_fixture_crate(target: &Path) {
    let source: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("git-mutation-options")
        .join("fixture-crate");
    let mut pending: Vec<(PathBuf, PathBuf)> = vec![(source, target.to_path_buf())];
    while let Some((from, to)) = pending.pop() {
        fs::create_dir_all(to.as_path()).expect("fixture crate folder is created");
        for entry in fs::read_dir(from.as_path())
            .expect("fixture crate folder is read")
        {
            let found = entry.expect("fixture crate entry is read");
            let path: PathBuf = found.path();
            let name: String = found.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                pending.push((path, to.join(name)));
                continue;
            }
            let stripped: String = match name.strip_suffix(".fixture") {
                Some(plain) => String::from(plain),
                None => name,
            };
            fs::copy(path.as_path(), to.join(stripped)).expect("fixture crate file is copied");
        }
    }
}

/// Create a disposable case folder with its fixture inputs.
pub fn materialize_case(input: &Value) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("run-git-container-campaign-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch parent exists");
    let folder: TempDir = Builder::new()
        .prefix("run-git-container-campaign-")
        .tempdir_in(base.as_path())
        .expect("case folder is created");
    let root: &Path = folder.path();
    if input["copyFixtureCrate"].as_bool() == Some(true) {
        copy_fixture_crate(&root.join("fixture-crate"));
    }
    if let Some(files) = input["files"].as_object() {
        for (relative, content) in files {
            write_case_file(
                root,
                relative.as_str(),
                content.as_str().expect("fixture file content is text"),
            );
        }
    }
    return folder;
}

/// Normalize only the strings named by the capture's normalization limits.
fn normalize_string(
    value: &str,
    root: &str,
    repo_root: &str,
) -> String {
    let with_root: String = value.replace(root, "<root>").replace(repo_root, "<repo>");
    for code in ERROR_CODES {
        let marker: String = format!("{code}: ");
        if let Some(index) = with_root.find(marker.as_str()) {
            let keep_end: usize = index + marker.len();
            return format!("{}<runtime-error>", &with_root[..keep_end]);
        }
    }
    return with_root;
}

/// Recursively normalize strings in a JSON value.
pub fn normalize_value(
    value: &Value,
    root: &str,
    repo_root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_string(text.as_str(), root, repo_root)),
        Value::Array(items) => {
            return Value::Array(
                items
                    .iter()
                    .map(|item| return normalize_value(item, root, repo_root))
                    .collect(),
            );
        }
        Value::Object(entries) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, item) in entries {
                out.insert(key.clone(), normalize_value(item, root, repo_root));
            }
            return Value::Object(out);
        }
        _ => value.clone(),
    };
}

/// Normalize whole JSON numbers so 2 and 2.0 compare alike.
fn canonical(value: &Value) -> Value {
    return match value {
        Value::Number(number) => {
            if let Some(whole) = number.as_i64() {
                return Value::from(whole);
            }
            if let Some(whole) = number.as_u64() {
                return Value::from(whole);
            }
            let float: f64 = number.as_f64().expect("JSON number is finite");
            if float.fract() == 0.0 && float >= i64::MIN as f64 && float <= i64::MAX as f64 {
                return Value::from(float as i64);
            }
            return Value::Number(
                serde_json::Number::from_f64(float).expect("JSON float is finite"),
            );
        }
        Value::Array(items) => {
            return Value::Array(items.iter().map(|item| return canonical(item)).collect());
        }
        Value::Object(entries) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, item) in entries {
                out.insert(key.clone(), canonical(item));
            }
            return Value::Object(out);
        }
        _ => value.clone(),
    };
}

/// Compare two JSON values after whole-number normalization.
pub fn assert_json_equal(
    actual: &Value,
    expected: &Value,
    id: &str,
) {
    assert_eq!(
        canonical(actual),
        canonical(expected),
        "{id}: JSON value differs"
    );
}

/// Read every file below a folder as relative path to normalized text.
pub fn read_tree(
    root: &Path,
    normalize_root: &str,
    repo_root: &str,
) -> Value {
    let mut folders: Vec<PathBuf> = vec![root.to_path_buf()];
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    while let Some(folder) = folders.pop() {
        let entries = match fs::read_dir(folder.as_path()) {
            Ok(found) => found,
            Err(_error) => continue,
        };
        for entry in entries {
            let found = entry.expect("tree entry is read");
            let path: PathBuf = found.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let relative: PathBuf = path
                .strip_prefix(root)
                .expect("tree file is below root")
                .to_path_buf();
            let relative_text: String = relative
                .to_string_lossy()
                .replace('\\', "/");
            files.push((relative_text, path));
        }
    }
    files.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut out: Map<String, Value> = Map::new();
    for (relative, path) in files {
        let bytes: Vec<u8> = fs::read(path.as_path()).expect("tree file is readable");
        let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
        out.insert(
            relative,
            Value::String(normalize_string(text.as_str(), normalize_root, repo_root)),
        );
    }
    return Value::Object(out);
}

/// Answer the repository root for path normalization.
pub fn repository_root_text() -> String {
    return git_policy_cli_container_tests::container_image_base_image_constants::repository_root()
        .to_string_lossy()
        .into_owned();
}
