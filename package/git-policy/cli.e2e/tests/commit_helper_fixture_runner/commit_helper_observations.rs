//! Observed marker,
//! log and normalization helpers for the commit helper
//! fixture tests.

use super::ProgramOutcome;
use serde_json::Value;
use std::fs;
use std::io;
use std::path::Path;

pub fn read_text_optional(path: &Path) -> Option<String> {
    return match fs::read(path) {
        Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    };
}

pub fn read_markers(directory: &Path) -> Value {
    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries {
            let marker_entry = entry.expect("a marker entry reads");
            names.push(marker_entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    let mut map = serde_json::Map::new();
    for name in names {
        let text: String = fs::read_to_string(directory.join(&name))
            .expect("a marker file is readable text");
        map.insert(name, Value::String(text));
    }
    return Value::Object(map);
}

pub fn log_file_names(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries {
            let log_entry = entry.expect("a log entry reads");
            names.push(normalize_patch_name(
                &log_entry.file_name().to_string_lossy(),
            ));
        }
    }
    names.sort();
    return names;
}

pub fn normalize_patch_name(name: &str) -> String {
    let Some(rest) = name.strip_prefix("lint-staged-") else {
        return name.to_owned();
    };
    let Some(digits) = rest.strip_suffix(".patch") else {
        return name.to_owned();
    };
    if !digits.is_empty() && digits.bytes().all(|byte| return byte.is_ascii_digit()) {
        return "lint-staged-<pid>.patch".to_owned();
    }
    return name.to_owned();
}

pub fn normalize_text(
    text: &str,
    root: &Path,
) -> String {
    let raw: String = root.to_string_lossy().into_owned();
    let canonical: String = fs::canonicalize(root)
        .map(|path| return path.to_string_lossy().into_owned())
        .unwrap_or_else(|_| return raw.clone());
    let mut normalized: String = text.replace(&canonical, "<root>");
    if canonical != raw {
        normalized = normalized.replace(&raw, "<root>");
    }
    return normalized;
}

fn normalize_pid_field(line: &str) -> String {
    let Some(start) = line.find("\"pid\":") else {
        return line.to_owned();
    };
    let value_start: usize = start + "\"pid\":".len();
    let bytes = line.as_bytes();
    let mut value_end: usize = value_start;
    while value_end < bytes.len() && bytes[value_end].is_ascii_digit() {
        value_end += 1;
    }
    if value_end == value_start {
        return line.to_owned();
    }
    return format!(
        "{}\"pid\":\"<pid>\"{}",
        &line[..start],
        &line[value_end..]
    );
}

pub fn hook_log_lines(
    logs: &Path,
    root: &Path,
) -> Vec<String> {
    let Some(text) = read_text_optional(&logs.join("hooks.jsonl")) else {
        return Vec::new();
    };
    return text
        .lines()
        .map(|line| return normalize_pid_field(&normalize_text(line, root)))
        .collect();
}

pub fn string_list(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("a captured string list is an array")
        .iter()
        .map(|entry| return entry.as_str().expect("a list entry is string").to_owned())
        .collect();
}

pub fn assert_result_matches(
    expected: &Value,
    outcome: &ProgramOutcome,
    root: &Path,
) {
    let expected_exit: i64 = expected["exitCode"]
        .as_i64()
        .expect("a captured run has an exit code");
    assert_eq!(i64::from(outcome.exit_code), expected_exit, "exit code");
    let expected_stdout: String = normalize_text(
        expected["stdout"].as_str().expect("captured stdout is text"),
        root,
    );
    assert_eq!(
        normalize_text(&outcome.stdout, root),
        expected_stdout,
        "stdout"
    );
    match &expected["stderr"] {
        Value::String(text) => {
            assert_eq!(
                normalize_text(&outcome.stderr, root),
                normalize_text(text, root),
                "stderr"
            );
        }
        Value::Object(_) => {
            assert!(
                !outcome.stderr.trim().is_empty(),
                "a rejected run prints a diagnostic"
            );
        }
        other => panic!("unexpected captured stderr shape: {other}"),
    }
}

pub fn assert_common_fields(
    expected: &Value,
    outcome: &ProgramOutcome,
    root: &Path,
    markers_directory: &Path,
    logs_directory: &Path,
) {
    assert_result_matches(&expected["result"], outcome, root);
    assert_eq!(
        read_markers(markers_directory),
        expected["markers"],
        "marker files"
    );
    assert_eq!(
        hook_log_lines(logs_directory, root),
        string_list(&expected["hookLog"]),
        "hook log lines"
    );
    assert_eq!(
        log_file_names(logs_directory),
        string_list(&expected["logFiles"]),
        "log file names"
    );
}
