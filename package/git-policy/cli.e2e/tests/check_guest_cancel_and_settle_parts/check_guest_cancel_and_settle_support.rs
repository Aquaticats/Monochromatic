//! What:
//!  Shared fixture readers and path helpers for the guest cancel-and-settle tests.
//! Why:
//!  The committed corpus stores logical `<case>` and `<repo>` paths and expects exact records.
//!  This module owns fixture loading,
//!  placeholder materialization and normalization.
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The calls file a native stand-in appends to.
pub const CALLS_FILE: &str = "calls.jsonl";

/// The answers file the native stand-in reads.
pub const ANSWERS_FILE: &str = "answers.json";

/// Read the committed reference corpus as a list of case objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/guest-cancel-and-settle/cases.json', 'utf8')).cases;
/// ```
pub fn fixture_cases() -> Vec<Value> {
    // Locate the fixture beside this crate's manifest.
    let path: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/guest-cancel-and-settle/cases.json");
    let text: String = fs::read_to_string(path.as_path()).expect("fixture cases are readable");
    let document: Value =
        serde_json::from_str(text.as_str()).expect("fixture cases are valid JSON");
    return document["cases"]
        .as_array()
        .expect("fixture cases is a list")
        .clone();
}

/// Read one required string field from a JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key];
/// ```
pub fn text_field<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    // Borrow one required string member.
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Build one JSON object from ordered entries without the `json!` macro.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries);
/// ```
pub fn object_of(entries: Vec<(&str, Value)>) -> Value {
    // Insert each named value into an ordered JSON map.
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// Replace one substring throughout every JSON string value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(value).replaceAll(from, to));
/// ```
pub fn replace_text(
    value: &Value,
    from: &str,
    to: &str,
) -> Value {
    // Walk strings, arrays and objects and replace the literal substring.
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

/// Materialize `<case>` and `<repo>` placeholders in one input JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// materialize(value, caseDir, repoRoot);
/// ```
pub fn materialize(
    value: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> Value {
    // Substitute the disposable case folder and repository root.
    let with_case: Value = replace_text(value, "<case>", case_dir.to_string_lossy().as_ref());
    return replace_text(&with_case, "<repo>", repo_root.to_string_lossy().as_ref());
}

/// Normalize actual paths back to fixture placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalize(value, caseDir, repoRoot);
/// ```
pub fn normalize(
    value: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> Value {
    // Replace the repository root first because it can sit under the case folder.
    let with_repo: Value = replace_text(value, repo_root.to_string_lossy().as_ref(), "<repo>");
    return replace_text(&with_repo, case_dir.to_string_lossy().as_ref(), "<case>");
}

/// Create one disposable scratch root under the package's build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join('target', 'guest-cancel-and-settle-'));
/// ```
pub fn disposable_scratch() -> tempfile::TempDir {
    // Create a unique scratch folder under this package's target directory.
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(target.as_path()).expect("target folder exists");
    return tempfile::tempdir_in(target.as_path()).expect("scratch folder is created");
}

/// Install the native stand-ins under the role names `node`,
/// `mvm` and `tar`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(standInBinary, join(bin, role));
/// ```
pub fn install_stand_ins(bin_dir: &Path) {
    // Link the native stand-in binary under each role name.
    fs::create_dir_all(bin_dir).expect("stand-in bin folder is created");
    let stand_in: &str = env!("CARGO_BIN_EXE_check_guest_cancel_and_settle_stand_in");
    for role in ["node", "mvm", "tar"] {
        let link: PathBuf = bin_dir.join(role);
        if !link.exists() {
            std::os::unix::fs::symlink(stand_in, link.as_path()).expect("stand-in link is made");
        }
    }
}

/// Write one case's scripted stand-in answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(caseDir, 'answers.json'), JSON.stringify(answers));
/// ```
pub fn write_answers(
    case_dir: &Path,
    answers: &Value,
) {
    // Serialize the answers into the case folder.
    let path: PathBuf = case_dir.join(ANSWERS_FILE);
    fs::write(
        path.as_path(),
        serde_json::to_string(answers).expect("answers serialize"),
    )
    .expect("answers file is written");
}

/// Read the stand-in call lines as JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(callsPath, 'utf8').split('\n').filter(Boolean).map(JSON.parse);
/// ```
pub fn read_calls(case_dir: &Path) -> Vec<Value> {
    // Parse each non-empty JSON line from the stand-in calls file.
    let path: PathBuf = case_dir.join(CALLS_FILE);
    let Ok(text) = fs::read_to_string(path.as_path()) else {
        return Vec::new();
    };
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        calls.push(serde_json::from_str::<Value>(line).expect("call line is JSON"));
    }
    return calls;
}
