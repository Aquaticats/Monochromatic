//! What:
//!  Shared readers and comparisons for the committed mutation container option fixtures.
//! Why:
//!  Every replay test compares normalized JSON values and exact rejection messages through one path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function loadFixture(name: string): unknown { return JSON.parse(readFileSync(path, 'utf8')); }
//! ```

/// Import the fixture folder name beside the manifest.
use std::fs;
/// Import owned directory and file paths for fixture materialization.
use std::path::{
    Path,
    PathBuf,
};

/// Import the typed tooling failure for rejected cases.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;
/// Import serde JSON values for fixture comparison.
use serde_json::Value;

/// Creates a disposable directory under the package build directory.
fn disposable_fixture_tree() -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return tempfile::Builder::new()
        .prefix("container-options-fixture-")
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}
/// Import ordered maps for fixture trees and case options.
use std::collections::BTreeMap;
/// Import a disposable directory holder for materialized cgroup trees.
use tempfile::TempDir;

/// What:
///  `load_fixture` reads one committed fixture file by its relative name.
/// Why:
///  Tests name the captured corpus rather than building expected values by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureDir, name), 'utf8'));
/// ```
pub fn load_fixture(name: &str) -> Value {
    let fixture_dir: String = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/mutation-container-options"
    )
    .to_string();
    let path: PathBuf = Path::new(fixture_dir.as_str()).join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("committed fixture is readable");
    return serde_json::from_str(text.as_str()).expect("committed fixture is valid JSON");
}

/// What:
///  `canonical` normalizes a JSON value so numbers compare by their numeric value.
/// Why:
///  TypeScript writes a whole CPU count as `2`,
///  while a Rust floating-point value serializes with a fraction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function canonical(value: unknown): unknown;
/// ```
pub fn canonical(value: &Value) -> Value {
    match value {
        Value::Number(number) => {
            if let Some(whole) = number.as_i64() {
                return Value::Number(serde_json::Number::from(whole));
            }
            if let Some(whole) = number.as_u64() {
                return Value::Number(serde_json::Number::from(whole));
            }
            let float: f64 = number.as_f64().expect("JSON number is finite");
            // Whole floating values render as the same integer TypeScript writes.
            if float.fract() == 0.0 && float >= i64::MIN as f64 && float <= i64::MAX as f64 {
                return Value::Number(serde_json::Number::from(float as i64));
            }
            let normalized: serde_json::Number =
                serde_json::Number::from_f64(float).expect("JSON float is finite");
            return Value::Number(normalized);
        }
        Value::Array(items) => {
            let mut normalized: Vec<Value> = Vec::<Value>::new();
            for item in items {
                normalized.push(canonical(item));
            }
            return Value::Array(normalized);
        }
        Value::Object(entries) => {
            let mut normalized: BTreeMap<String, Value> = BTreeMap::<String, Value>::new();
            for (key, item) in entries {
                normalized.insert(key.clone(), canonical(item));
            }
            let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in normalized {
                object.insert(key, item);
            }
            return Value::Object(object);
        }
        _ => return value.clone(),
    }
}

/// What:
///  `assert_json_equal` compares two values after numeric normalization.
/// Why:
///  Fixture comparisons must ignore 2 versus 2.0 while preserving order,
///  text and exact error sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
pub fn assert_json_equal(
    actual: &Value,
    expected: &Value,
    context: &str,
) {
    assert_eq!(
        canonical(actual),
        canonical(expected),
        "case failed: {context}"
    );
}

/// What:
///  `assert_outcome` compares a Rust result with a captured TypeScript outcome.
/// Why:
///  Accepted cases compare their value and rejected cases compare the error name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = outcomeOf(() => run(input));
/// assert.deepEqual(actual, expected);
/// ```
pub fn assert_outcome(
    actual: Result<Value, CargoMutantsToolingError>,
    expected_outcome: &Value,
    context: &str,
) {
    let ok_entry: Option<&Value> = expected_outcome.get("ok");
    let expected_ok: bool = match ok_entry {
        Some(Value::Bool(value)) => *value,
        _ => panic!("fixture outcome {context} holds a boolean ok"),
    };
    if expected_ok {
        let value: Value = match actual {
            Ok(inner) => inner,
            Err(error) => panic!("case {context} was expected to succeed, got error: {error}"),
        };
        let expected_value: &Value = expected_outcome
            .get("value")
            .expect("successful fixture outcome holds a value");
        assert_json_equal(&value, expected_value, context);
        return;
    }
    let error: CargoMutantsToolingError = match actual {
        Ok(value) => panic!("case {context} was expected to reject, got value: {value}"),
        Err(inner) => inner,
    };
    let expected_error: &Value = expected_outcome
        .get("error")
        .expect("rejected fixture outcome holds an error");
    let expected_name: &str = expected_error
        .get("name")
        .and_then(Value::as_str)
        .expect("rejected fixture outcome names the error");
    let expected_message: &str = expected_error
        .get("message")
        .and_then(Value::as_str)
        .expect("rejected fixture outcome holds the message");
    assert_eq!(error.name(), expected_name, "case failed: {context}");
    assert_eq!(
        error.to_string(),
        expected_message,
        "case failed: {context}"
    );
}

/// What:
///  `string_array` reads a JSON array of strings in order.
/// Why:
///  Captured argument arrays and option values are string lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const list = value as string[];
/// ```
pub fn string_array(
    value: &Value,
    context: &str,
) -> Vec<String> {
    let items: &Vec<Value> = match value.as_array() {
        Some(array) => array,
        None => panic!("{context} must be an array"),
    };
    let mut result: Vec<String> = Vec::<String>::new();
    for item in items {
        let text: &str = match item.as_str() {
            Some(inner) => inner,
            None => panic!("{context} must hold strings"),
        };
        result.push(text.to_string());
    }
    return result;
}

/// Renders one unsigned integer as a fixture JSON number.
pub fn json_u64(value: u64) -> Value {
    return Value::Number(serde_json::Number::from(value));
}

/// Renders one text as a fixture JSON string.
pub fn json_string(value: &str) -> Value {
    return Value::String(value.to_string());
}

/// Renders a vector of strings as a fixture JSON array.
pub fn json_string_list(values: &[String]) -> Value {
    let mut items: Vec<Value> = Vec::<Value>::new();
    for value in values {
        items.push(Value::String(value.clone()));
    }
    return Value::Array(items);
}

/// Renders an ordered list of key and value pairs as a fixture JSON object.
pub fn json_object(entries: Vec<(&str, Value)>) -> Value {
    let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
    for (key, value) in entries {
        object.insert(key.to_string(), value);
    }
    return Value::Object(object);
}

/// What:
///  Materialized cgroup fixture trees keyed by their recorded names.
/// Why:
///  Disk-weight cases name a tree or null for a missing root,
///  and the temporary directory must outlive the paths it owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CgroupFixtures = { temp: TempDir; roots: Map<string, string>; missing: string };
/// ```
pub struct CgroupFixtures {
    /// What:
    ///  `_temp: TempDir` keeps the materialized trees alive until the test drops it.
    ///  Its sibling `PathBuf` would leave the directory behind or drop its owner early.
    /// Why:
    ///  The probes read real files and the fixture map does not own them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const disposable = await mkdtempDisposable(...);
    /// ```
    _temp: TempDir,
    /// What:
    ///  `roots: BTreeMap<String, PathBuf>` maps each fixture tree name to its materialized root.
    ///  Its sibling `HashMap` would hide the deterministic case iteration order.
    /// Why:
    ///  Each case refers to its tree by the recorded name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Map<string, string>;
    /// ```
    roots: BTreeMap<String, PathBuf>,
    /// What:
    ///  `missing: PathBuf` names a path that does not exist.
    ///  Its sibling `String` would be lossy for filesystem paths.
    /// Why:
    ///  A null fixture root must exercise the missing-root path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// join(temp, 'missing-cgroup-root-does-not-exist');
    /// ```
    missing: PathBuf,
}

/// What:
///  `materialize_cgroup_fixtures` writes every recorded cgroup tree under one disposable directory.
/// Why:
///  Tests must not read or write the host cgroup hierarchy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function materializeCgroupFixtures(fixtures: Record<string, Record<string, string>>): CgroupFixtures;
/// ```
pub fn materialize_cgroup_fixtures(fixtures: &Value) -> CgroupFixtures {
    let temp: TempDir = disposable_fixture_tree();
    let mut roots: BTreeMap<String, PathBuf> = BTreeMap::<String, PathBuf>::new();
    let entries: &serde_json::Map<String, Value> = match fixtures.as_object() {
        Some(map) => map,
        None => panic!("disk_weight fixture holds a fixture tree map"),
    };
    for (tree_name, files_value) in entries {
        let tree_root: PathBuf = temp.path().join(format!("tree-{tree_name}"));
        fs::create_dir_all(tree_root.as_path()).expect("fixture tree directory");
        let files: &serde_json::Map<String, Value> = match files_value.as_object() {
            Some(map) => map,
            None => panic!("fixture tree {tree_name} holds a file map"),
        };
        for (relative, content_value) in files {
            let content: &str = match content_value.as_str() {
                Some(text) => text,
                None => panic!("fixture file {tree_name}/{relative} holds text"),
            };
            let destination: PathBuf = tree_root.join(relative);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).expect("fixture parent directory");
            }
            fs::write(destination.as_path(), content.as_bytes()).expect("fixture file write");
        }
        roots.insert(tree_name.clone(), tree_root);
    }
    let missing: PathBuf = temp.path().join("missing-cgroup-root-does-not-exist");
    return CgroupFixtures {
        _temp: temp,
        roots,
        missing,
    };
}

/// What:
///  `root_for` resolves a recorded fixture name or null to a path.
/// Why:
///  Cases carry null for a root that does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = name === null ? missing : roots.get(name);
/// ```
impl CgroupFixtures {
    /// What:
    ///  Returns the materialized root for a fixture name or the missing path for null.
    /// Why:
    ///  The support and argument cases both resolve roots the same way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rootFor(options.cgroupFixture);
    /// ```
    pub fn root_for(
        &self,
        name: Option<&str>,
    ) -> &Path {
        match name {
            Some(tree_name) => match self.roots.get(tree_name) {
                Some(path) => return path.as_path(),
                None => panic!("unknown cgroup fixture tree {tree_name}"),
            },
            None => return self.missing.as_path(),
        }
    }
}
