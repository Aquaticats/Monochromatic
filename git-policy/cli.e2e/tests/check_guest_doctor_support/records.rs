//! Readers for stand-in calls,
//! log entries and directory trees of one case.

use super::object_of;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// Read the recorded stand-in calls as a JSON array.
pub fn read_calls(case_directory: &Path) -> Value {
    let calls_path: PathBuf = case_directory.join("calls.jsonl");
    let text: String = match fs::read_to_string(calls_path.as_path()) {
        Ok(read) => read,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => panic!("calls file is readable: {error}"),
    };
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        calls.push(serde_json::from_str(line).expect("a call line is valid JSON"));
    }
    return Value::Array(calls);
}

/// Describe one path as existence,
/// directory flag,
/// mode and content.
pub fn file_record(
    full_path: &Path,
    display_path: &str,
) -> Value {
    let metadata = match fs::symlink_metadata(full_path) {
        Ok(found) => found,
        Err(_missing) => {
            return object_of(vec![
                ("path", Value::String(display_path.to_owned())),
                ("exists", Value::Bool(false)),
            ]);
        }
    };
    if metadata.is_dir() {
        return object_of(vec![
            ("path", Value::String(display_path.to_owned())),
            ("exists", Value::Bool(true)),
            ("directory", Value::Bool(true)),
            ("mode", Value::from(metadata.permissions().mode() & 0o777)),
        ]);
    }
    let bytes: Vec<u8> = fs::read(full_path).expect("the recorded file is readable");
    let content: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    return object_of(vec![
        ("path", Value::String(display_path.to_owned())),
        ("exists", Value::Bool(true)),
        ("mode", Value::from(metadata.permissions().mode() & 0o777)),
        ("content", Value::String(content)),
    ]);
}

/// List entries below a log folder,
/// excluding snapshot children.
pub fn list_log_entries(log_root: &Path) -> Value {
    if !log_root.exists() {
        return Value::Array(Vec::new());
    }
    let mut entries: Vec<(String, Value)> = Vec::new();
    let mut pending: Vec<PathBuf> = Vec::new();
    pending.push(log_root.to_path_buf());
    while let Some(folder) = pending.pop() {
        let children = fs::read_dir(folder.as_path()).expect("the log folder is readable");
        for child_result in children {
            let child = child_result.expect("the log entry is readable");
            let full: PathBuf = child.path();
            let relative = full
                .strip_prefix(log_root)
                .expect("the log entry stands below the log folder");
            let relative_text: String = relative.to_string_lossy().replace('\\', "/");
            let metadata = child
                .metadata()
                .expect("the log entry metadata is readable");
            if relative_text == "snapshot" {
                let record: Value = object_of(vec![
                    ("path", Value::String(relative_text.clone())),
                    ("directory", Value::Bool(true)),
                    ("mode", Value::from(metadata.permissions().mode() & 0o777)),
                ]);
                entries.push((relative_text, record));
                continue;
            }
            if metadata.is_dir() {
                let record: Value = object_of(vec![
                    ("path", Value::String(relative_text.clone())),
                    ("directory", Value::Bool(true)),
                    ("mode", Value::from(metadata.permissions().mode() & 0o777)),
                ]);
                entries.push((relative_text, record));
                pending.push(full);
            } else {
                let bytes: Vec<u8> = fs::read(full.as_path()).expect("the log file is readable");
                let record: Value = object_of(vec![
                    ("path", Value::String(relative_text.clone())),
                    ("directory", Value::Bool(false)),
                    ("mode", Value::from(metadata.permissions().mode() & 0o777)),
                    (
                        "content",
                        Value::String(String::from_utf8_lossy(bytes.as_slice()).into_owned()),
                    ),
                ]);
                entries.push((relative_text, record));
            }
        }
    }
    entries.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut records: Vec<Value> = Vec::new();
    for (_path, record) in entries {
        records.push(record);
    }
    return Value::Array(records);
}

/// List one directory tree as sorted path and directory-flag records.
pub fn list_tree(root: &Path) -> Value {
    if !root.exists() {
        return Value::Null;
    }
    let mut entries: Vec<(String, Value)> = Vec::new();
    let mut pending: Vec<PathBuf> = Vec::new();
    pending.push(root.to_path_buf());
    while let Some(folder) = pending.pop() {
        let children = fs::read_dir(folder.as_path()).expect("the tree folder is readable");
        for child_result in children {
            let child = child_result.expect("the tree entry is readable");
            let full: PathBuf = child.path();
            let relative = full
                .strip_prefix(root)
                .expect("the tree entry stands below the tree root");
            let relative_text: String = relative.to_string_lossy().replace('\\', "/");
            let metadata = child
                .metadata()
                .expect("the tree entry metadata is readable");
            let record: Value = object_of(vec![
                ("path", Value::String(relative_text.clone())),
                ("directory", Value::Bool(metadata.is_dir())),
            ]);
            entries.push((relative_text, record));
            if metadata.is_dir() {
                pending.push(full);
            }
        }
    }
    entries.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut records: Vec<Value> = Vec::new();
    for (_path, record) in entries {
        records.push(record);
    }
    return Value::Array(records);
}
