//! Disposable tree materialization and refusal comparison for the check result tests.

use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Materialize the directories and files a case input describes.
pub fn materialize(
    root: &Path,
    input: &Value,
) {
    if let Some(directories) = input["directories"].as_array() {
        for directory in directories {
            let relative: &str = directory.as_str().expect("directory path is a string");
            fs::create_dir_all(root.join(relative)).expect("input directory is created");
        }
    }
    if let Some(files) = input["files"].as_object() {
        for (relative, text_value) in files {
            let text: &str = text_value.as_str().expect("input file text is a string");
            let path: PathBuf = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("input file parent directory is created");
            }
            fs::write(path.as_path(), text).expect("input file is written");
        }
    }
}

/// Join a case root and a fixture-relative path with Node's join rules.
pub fn case_path(
    root: &Path,
    relative: &str,
) -> String {
    return join_posix(&[root.to_string_lossy().into_owned(), relative.to_owned()]);
}

/// Replace the disposable case root with the fixture placeholder.
fn normalize_case(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<case>");
}

/// Compare a refusal text whose runtime portion is normalized in the fixture.
pub fn assert_error_text(
    actual: &str,
    expected: &str,
    root: &Path,
) {
    let normalized: String = normalize_case(actual, root);
    for token in ["<runtime-error>", "<start-error>"] {
        if let Some((prefix, suffix)) = expected.split_once(token) {
            assert!(
                normalized.starts_with(prefix),
                "message {normalized:?} must start with {prefix:?}"
            );
            let rest: &str = &normalized[prefix.len()..];
            if suffix.is_empty() {
                assert!(
                    !rest.trim().is_empty(),
                    "message {normalized:?} must carry text after {prefix:?}"
                );
                return;
            }
            assert!(
                rest.ends_with(suffix),
                "message {normalized:?} must end with {suffix:?}"
            );
            let middle: &str = &rest[..rest.len().saturating_sub(suffix.len())];
            assert!(
                !middle.trim().is_empty(),
                "message {normalized:?} must carry text between {prefix:?} and {suffix:?}"
            );
            return;
        }
    }
    assert_eq!(normalized, expected);
}

/// Build a JSON string value.
pub fn text_value(value: &str) -> Value {
    return Value::String(value.to_owned());
}
