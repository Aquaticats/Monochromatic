//! What:
//!  Shared reading and materialization helpers for the Git mutation fixtures.
//! Why:
//!  Every fixture test reads the same JSON shapes and the pass-one cases share one sample crate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const fixture = JSON.parse(readFileSync(path, 'utf8'));
//! ```

/// Import the parsed JSON value type.
use serde_json::Value;
/// Import the sorted environment map the option parsers accept.
use std::collections::BTreeMap;
/// Import the filesystem writes used to materialize the sample crate.
use std::fs;
/// Import the path types for the sample crate location.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory builder.
use tempfile::{
    Builder,
    TempDir,
};

/// One file of the sample crate with its `.fixture` suffix removed.
struct FixtureCrateFile {
    /// Path below the crate root after stripping the suffix.
    target: &'static str,
    /// Exact captured bytes.
    bytes: &'static str,
}

/// Every source of the sample crate.
const FIXTURE_CRATE_FILES: &[FixtureCrateFile] = &[
    FixtureCrateFile {
        target: "Cargo.toml",
        bytes: include_str!("../../fixtures/git-mutation-options/fixture-crate/Cargo.toml.fixture"),
    },
    FixtureCrateFile {
        target: "src/lib.rs",
        bytes: include_str!("../../fixtures/git-mutation-options/fixture-crate/src/lib.rs.fixture"),
    },
    FixtureCrateFile {
        target: "src/alpha.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/src/alpha.rs.fixture"
        ),
    },
    FixtureCrateFile {
        target: "src/beta.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/src/beta.rs.fixture"
        ),
    },
    FixtureCrateFile {
        target: "src/gamma.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/src/gamma.rs.fixture"
        ),
    },
    FixtureCrateFile {
        target: "src/delta.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/src/delta.rs.fixture"
        ),
    },
    FixtureCrateFile {
        target: "src/nested.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/src/nested.rs.fixture"
        ),
    },
    FixtureCrateFile {
        target: "src/nested/thing.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/src/nested/thing.rs.fixture"
        ),
    },
    FixtureCrateFile {
        target: "src/island.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/src/island.rs.fixture"
        ),
    },
    FixtureCrateFile {
        target: "tests/native_binary.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/tests/native_binary.rs.fixture"
        ),
    },
    FixtureCrateFile {
        target: "tests/other_target.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/tests/other_target.rs.fixture"
        ),
    },
    FixtureCrateFile {
        target: "tests/unrelated_target.rs",
        bytes: include_str!(
            "../../fixtures/git-mutation-options/fixture-crate/tests/unrelated_target.rs.fixture"
        ),
    },
];

/// Read a required string field from a JSON object.
pub fn text<'text>(
    object: &'text Value,
    key: &str,
) -> &'text str {
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

/// Read an array of strings from a JSON value.
pub fn strings(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("fixture string array exists")
        .iter()
        .map(|item| return String::from(item.as_str().expect("fixture array item is text")))
        .collect();
}

/// Read an environment object into a sorted map.
pub fn environment_of(value: &Value) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let entries = value.as_object().expect("fixture environment is an object");
    for (name, entry) in entries {
        environment.insert(
            String::from(name.as_str()),
            String::from(entry.as_str().expect("fixture environment value is text")),
        );
    }
    return environment;
}

/// Normalize a JSON value so whole numbers compare by numeric value.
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
            let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in entries {
                object.insert(key.clone(), canonical(item));
            }
            return Value::Object(object);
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

/// Compare a tooling rejection against its captured name and message.
pub fn assert_tooling_rejection(
    id: &str,
    name: &str,
    message: &str,
    expected: &Value,
) {
    assert_eq!(name, text(expected, "name"), "{id}: error name differs");
    assert_eq!(
        message,
        text(expected, "message"),
        "{id}: error message differs"
    );
}

/// Copy the committed sample crate under one disposable wrapper folder.
pub fn materialize_fixture_crate() -> TempDir {
    let package_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let parent: PathBuf = package_root
        .join("target")
        .join("git-mutation-options-test-fixtures");
    fs::create_dir_all(parent.as_path()).expect("the fixture parent folder is created");
    let folder: TempDir = Builder::new()
        .prefix("git-mutation-options-work-")
        .tempdir_in(parent.as_path())
        .expect("the disposable wrapper folder is created");
    let crate_root: PathBuf = folder.path().join("fixture-crate");
    for entry in FIXTURE_CRATE_FILES {
        let file: PathBuf = crate_root.join(entry.target);
        let parent_of_file: &Path = file
            .parent()
            .expect("every fixture file has a parent folder");
        fs::create_dir_all(parent_of_file).expect("the fixture subfolder is created");
        fs::write(&file, entry.bytes.as_bytes()).expect("the fixture source is written");
    }
    return folder;
}
