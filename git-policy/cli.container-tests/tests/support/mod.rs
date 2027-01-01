use std::fs;
use std::path::Path;
use std::path::PathBuf;

use serde_json::Value;
use tempfile::TempDir;

pub const VERDICT_FIXTURE_DIR: &str = "fixtures/gate-verdicts/verdict";

pub fn fixture_path(file_name: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(VERDICT_FIXTURE_DIR)
        .join(file_name);
}

pub fn read_fixture(file_name: &str) -> Value {
    let path: PathBuf = fixture_path(file_name);
    let text: String = fs::read_to_string(&path).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

pub fn fixture_cases(fixture: &Value) -> &Vec<Value> {
    return fixture["cases"]
        .as_array()
        .expect("fixture has a cases array");
}

pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("gate-verdict-fixture-tests");
    fs::create_dir_all(&base).expect("fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base)
        .expect("fixture scratch directory is made under the package target");
}

pub fn materialize_input(
    root: &Path,
    input: &Value,
) {
    if let Some(directories) = input["directories"].as_array() {
        for directory in directories {
            let relative: &str = directory.as_str().expect("directory is text");
            fs::create_dir_all(root.join(relative)).expect("input directory is made");
        }
    }
    if let Some(files) = input["files"].as_object() {
        for (relative, text_value) in files {
            let text: &str = text_value.as_str().expect("input file text is text");
            let path: PathBuf = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("input file parent exists");
            }
            fs::write(&path, text).expect("input file is written");
        }
    }
}

pub fn absolute_path(
    root: &Path,
    relative: &str,
) -> String {
    return root.join(relative).to_string_lossy().into_owned();
}

pub fn normalize_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}

pub fn assert_refusal_message(
    actual: &str,
    expected: &str,
    root: &Path,
) {
    let normalized: String = normalize_root(actual, root);
    match expected.split_once("<runtime-error>") {
        Some((prefix, suffix)) => {
            assert!(
                normalized.starts_with(prefix),
                "message {normalized:?} must start with {prefix:?}"
            );
            let rest: &str = &normalized[prefix.len()..];
            let without_newline: &str = rest.trim_end_matches('\n');
            assert!(
                !without_newline.is_empty(),
                "message {normalized:?} must carry runtime error text after {prefix:?}"
            );
            if !suffix.is_empty() {
                assert!(
                    rest.ends_with(suffix),
                    "message {normalized:?} must end with {suffix:?}"
                );
            }
        }
        None => {
            assert_eq!(normalized, expected);
        }
    }
}

pub fn strings(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("expected array");
    return entries
        .iter()
        .map(|entry| {
            return entry.as_str().expect("expected string").to_string();
        })
        .collect();
}
