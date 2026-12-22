//! What:
//!  Shared readers and disposable case builders for the removal-lineage
//!  reference fixtures and CLI tests.
//! Why:
//!  Both the library replay and the real binary tests need the same temporary
//!  environment,
//!  stand-in links,
//!  config materialization and path normalization.

use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Read one committed fixture through compile-time inclusion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(new URL(`../fixtures/guest-removal-lineage/${name}`, import.meta.url), 'utf8'));
/// ```
pub fn fixture(name: &str) -> Value {
    // Bind each fixture name to its committed JSON text at compile time.
    // Why: A self-contained test binary need not copy the fixture files at run time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // import arms from '../fixtures/guest-removal-lineage/arms.json' with { type: 'json' };
    // ```
    let text: &str = match name {
        "arms.json" => include_str!("../../fixtures/guest-removal-lineage/arms.json"),
        "arm-scripts.json" => {
            include_str!("../../fixtures/guest-removal-lineage/arm-scripts.json")
        }
        "driver.json" => include_str!("../../fixtures/guest-removal-lineage/driver.json"),
        other => panic!("unknown fixture {other}"),
    };
    return serde_json::from_str(text).expect("fixture text is valid JSON");
}

/// Build one JSON object with the given member order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries);
/// ```
pub fn object_of(entries: Vec<(&str, Value)>) -> Value {
    // Insert each pair into a JSON map.
    // Why: Fixture records are assembled without a JSON macro that hides failures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...Object.fromEntries(entries) };
    // ```
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// Read a JSON string array as owned words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((word) => String(word));
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    // Copy every string element in order.
    // Why: CLI argv and argument arrays are owned Strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value.map(String);
    // ```
    let mut words: Vec<String> = Vec::new();
    for item in value.as_array().expect("value is a list") {
        words.push(item.as_str().expect("list item is a string").to_owned());
    }
    return words;
}

/// Replace every substring in every JSON string.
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
    // Walk strings, arrays and objects, replacing text in each string.
    // Why: Disposable case folders and the repository root are stored as tokens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof value === 'string') return value.replaceAll(from, to);
    // ```
    return match value {
        Value::String(text) => Value::String(text.replace(from, to)),
        Value::Array(items) => {
            let mut replaced: Vec<Value> = Vec::new();
            for item in items {
                replaced.push(replace_text(item, from, to));
            }
            Value::Array(replaced)
        }
        Value::Object(members) => {
            let mut replaced: Map<String, Value> = Map::new();
            for (key, item) in members {
                replaced.insert(key.clone(), replace_text(item, from, to));
            }
            Value::Object(replaced)
        }
        _ => value.clone(),
    };
}

/// The repository root above this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../../..');
/// ```
pub fn repo_root() -> PathBuf {
    // Walk from the crate manifest to the checkout root.
    // Why: Captured recipe paths use the `<repo>` token for this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolve(import.meta.dirname, '../../../..');
    // ```
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return manifest
        .ancestors()
        .nth(3)
        .expect("repository root above the sidecar")
        .to_path_buf();
}

/// Materialize one fixture input value with the case folder token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// materialize(input, caseDir);
/// ```
pub fn materialize(
    value: &Value,
    case_dir: &Path,
) -> Value {
    // Substitute the disposable case folder for the `<case>` token.
    // Why: Fixture inputs name paths relative to the disposable case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return replaceText(value, '<case>', caseDir);
    // ```
    return replace_text(value, "<case>", case_dir.to_string_lossy().as_ref());
}

/// Replace the case folder and repository root with fixture tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalize(actual, caseDir);
/// ```
pub fn normalize(
    value: &Value,
    case_dir: &Path,
) -> Value {
    // Replace the actual case folder and repository root with their tokens.
    // Why: Only those documented path normalizations differ between machines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return replaceText(replaceText(value, caseDir, '<case>'), repoRoot, '<repo>');
    // ```
    let with_case: Value = replace_text(value, case_dir.to_string_lossy().as_ref(), "<case>");
    return replace_text(
        &with_case,
        repo_root().to_string_lossy().as_ref(),
        "<repo>",
    );
}

/// Create one disposable case folder under this crate's build target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageTarget, 'check-guest-removal-lineage-'));
/// ```
pub fn fresh_case(prefix: &str) -> tempfile::TempDir {
    // Make a unique scratch folder below the build target and its home/runtime/tmp folders.
    // Why: Tests never use real user state or the system temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = join(packageTarget, 'check-guest-removal-lineage-cases');
    // return mkdtemp(join(parent, prefix));
    // ```
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("check-guest-removal-lineage-cases");
    fs::create_dir_all(parent.as_path()).expect("scratch parent folder");
    let scratch: tempfile::TempDir = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(parent.as_path())
        .expect("scratch folder");
    for folder in ["home", "runtime", "tmp"] {
        fs::create_dir_all(scratch.path().join(folder)).expect("case folder");
    }
    return scratch;
}

mod check_guest_removal_lineage_case_helpers;
pub use check_guest_removal_lineage_case_helpers::*;

/// Build the isolated child environment for one case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ PATH: join(caseDir, 'bin'), HOME: join(caseDir, 'home'), ... CHECK_GUEST_REMOVAL_LINEAGE_STANDIN_DIR: caseDir });
/// ```
pub fn environment_for(case_dir: &Path) -> Vec<(String, String)> {
    // Set only the case's fixed stand-in PATH, disposable home folders and config variable.
    // Why: No host path or session place reaches a child started by a case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { PATH: ..., HOME: ..., XDG_RUNTIME_DIR: ..., TMPDIR: ..., CHECK_GUEST_REMOVAL_LINEAGE_STANDIN_DIR: ... };
    // ```
    return vec![
        (
            String::from("PATH"),
            case_dir.join("bin").to_string_lossy().into_owned(),
        ),
        (
            String::from("HOME"),
            case_dir.join("home").to_string_lossy().into_owned(),
        ),
        (
            String::from("TMPDIR"),
            case_dir.join("tmp").to_string_lossy().into_owned(),
        ),
        (
            String::from("TMP"),
            case_dir.join("tmp").to_string_lossy().into_owned(),
        ),
        (
            String::from("XDG_RUNTIME_DIR"),
            case_dir.join("runtime").to_string_lossy().into_owned(),
        ),
        (
            String::from("XDG_CACHE_HOME"),
            case_dir.join("cache").to_string_lossy().into_owned(),
        ),
        (
            String::from("XDG_CONFIG_HOME"),
            case_dir.join("config").to_string_lossy().into_owned(),
        ),
        (
            String::from("XDG_DATA_HOME"),
            case_dir.join("data").to_string_lossy().into_owned(),
        ),
        (
            String::from("XDG_STATE_HOME"),
            case_dir.join("state").to_string_lossy().into_owned(),
        ),
        (
            String::from("CHECK_GUEST_REMOVAL_LINEAGE_STANDIN_DIR"),
            case_dir.to_string_lossy().into_owned(),
        ),
    ];
}

/// Read the ordered stand-in calls recorded in one case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(join(caseDir, 'standin-calls.jsonl'), 'utf8').trim().split('\n').map(JSON.parse);
/// ```
pub fn read_calls(case_dir: &Path) -> Value {
    // Parse each JSON line into a call record array.
    // Why: Command order and complete argument arrays are compared by the fixtures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = readFileSync(callsPath, 'utf8').split('\n').filter(Boolean);
    // return lines.map(JSON.parse);
    // ```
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
        calls.push(serde_json::from_str(line).expect("call line is JSON"));
    }
    return Value::Array(calls);
}
