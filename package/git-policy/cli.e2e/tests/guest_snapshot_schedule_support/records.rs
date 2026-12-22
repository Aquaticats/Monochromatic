//! What:
//!  JSON record readers,
//!  normalizers and log-folder listings for the guest snapshot schedule
//!  tests.
//! Why:
//!  Corpus cases compare stand-in calls and log files with the captured
//!  TypeScript record shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! readFileSync(callsPath, 'utf8').split('\n').filter(Boolean).map(JSON.parse);
//! ```

/// Import the JSON value type.
/// What:
///     `Value` holds parsed fixture data;
///     the sibling typed structs would duplicate every fixture field.
/// Why:
///     Call and log records are compared as JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
use serde_json::Value;
/// Import filesystem and path types.
/// What:
///     `fs` reads calls and log files,
///     `Path` borrows the case folder and `PathBuf` owns joined paths;
///     the sibling `String` would lose path joining.
/// Why:
///     Calls and logs live below one disposable case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync } from 'node:fs';
/// import { join } from 'node:path';
/// ```
use std::fs;
/// Import the permission mode extension for log file and folder records.
/// What:
///     `PermissionsExt` gives `mode()` on Unix permissions;
///     the sibling `Metadata::len` reports size instead of permission bits.
/// Why:
///     The corpus records `stat.mode & 0o777` for files and folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stats.mode & 0o777;
/// ```
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

use super::{
    normalize_value,
    object_of,
};

/// What:
///  Read the recorded stand-in calls as JSON values normalized to placeholders.
///  `case_directory` is borrowed and the result owns the parsed array.
/// Why:
///  The corpus compares program names and complete argument arrays in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(callsPath, 'utf8').split('\n').filter(Boolean).map(JSON.parse);
/// ```
pub fn read_calls(
    case_directory: &Path,
    default_log_directory: &str,
) -> Value {
    // What: `calls_path` is the stand-in calls file inside the case folder.
    // Why: Missing file means no program ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callsPath = join(caseDir, 'standin-calls.jsonl');
    // ```
    let calls_path: PathBuf = case_directory.join("standin-calls.jsonl");
    // What: Read the file or use empty text when no call was recorded.
    // Why: A refusal before any command has an empty call list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = existsSync(callsPath) ? readFileSync(callsPath, 'utf8') : '';
    // ```
    let text: String = match fs::read_to_string(calls_path.as_path()) {
        Ok(read) => read,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => panic!("calls file is readable: {error}"),
    };
    // What: `calls` parses each non-empty line as one call record.
    // Why: The fixture stores calls as a JSON array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls = lines.map((line) => JSON.parse(line));
    // ```
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).expect("a call line is valid JSON");
        let normalized: Value = normalize_value(&parsed, case_directory, default_log_directory);
        calls.push(normalized);
    }
    return Value::Array(calls);
}

/// What:
///  Describe one log folder or log file as a JSON record.
///  `full_path` is borrowed and `display_path` is the placeholder spelling.
/// Why:
///  The corpus records existence,
///  directory flag,
///  permission bits and file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: displayPath, exists, directory, mode, content };
/// ```
pub fn file_record(
    full_path: &Path,
    display_path: &str,
) -> Value {
    // What: `metadata` reads the path without following a final symlink.
    // Why: An absent path is recorded as `{ path, exists: false }`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stats = statSync(fullPath);
    // ```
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
        // What: Record a directory's existence and permission bits.
        // Why: Log folders are compared as directories with `0700`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { path, exists: true, directory: true, mode: stats.mode & 0o777 };
        // ```
        return object_of(vec![
            ("path", Value::String(display_path.to_owned())),
            ("exists", Value::Bool(true)),
            ("directory", Value::Bool(true)),
            (
                "mode",
                Value::from(metadata.permissions().mode() & 0o777),
            ),
        ]);
    }
    // What: Read the file's bytes and record its mode and text.
    // Why: Step logs and kept failed logs are compared by content and mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { path, exists: true, mode: stats.mode & 0o777, content: readFileSync(fullPath, 'utf8') };
    // ```
    let bytes: Vec<u8> = fs::read(full_path).expect("the recorded file is readable");
    let content: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    return object_of(vec![
        ("path", Value::String(display_path.to_owned())),
        ("exists", Value::Bool(true)),
        (
            "mode",
            Value::from(metadata.permissions().mode() & 0o777),
        ),
        ("content", Value::String(content)),
    ]);
}

/// What:
///  List every log file below one case's logs folder,
///  skipping the snapshot folder and its copied tree.
///  `logs_directory` is borrowed and the result owns the JSON array.
/// Why:
///  The corpus compares log names,
///  modes and contents without copying the whole snapshot tree into JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// walk(logsDirectory) skipping 'snapshot'; sort by path;
/// ```
pub fn list_log_files(logs_directory: &Path) -> Value {
    // What: `pending` is a work stack of folders yet to inspect.
    // Why: A stack walks the folder tree without recursion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = [logsDirectory];
    // ```
    let mut pending: Vec<PathBuf> = Vec::new();
    if logs_directory.exists() {
        pending.push(logs_directory.to_path_buf());
    }
    // What: `found` collects each file's relative path and path on disk.
    // Why: Files are sorted by relative path before record building.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = [];
    // ```
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    while let Some(folder) = pending.pop() {
        // What: `entries` lists the folder's immediate children.
        // Why: Each child is either a file or a folder to visit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = readdirSync(folder, { withFileTypes: true });
        // ```
        let entries = fs::read_dir(folder.as_path()).expect("the log folder is readable");
        for entry_result in entries {
            let entry = entry_result.expect("the log entry is readable");
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if name == "snapshot" {
                continue;
            }
            let path: PathBuf = entry.path();
            let metadata = entry.metadata().expect("the log entry metadata is readable");
            if metadata.is_dir() {
                pending.push(path);
                continue;
            }
            let relative = path
                .strip_prefix(logs_directory)
                .expect("the log file stands below the logs folder");
            let relative_text: String = relative.to_string_lossy().replace('\\', "/");
            found.push((relative_text, path));
        }
    }
    found.sort_by(|left, right| return left.0.cmp(&right.0));
    // What: `records` builds one file record per found log file.
    // Why: The corpus compares path, mode and content of each log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = found.map(([relative, full]) => ({ path: `logs/${relative}`, mode, content }));
    // ```
    let mut records: Vec<Value> = Vec::new();
    for (relative, full_path) in found {
        // What: `display_path` spells the log path relative to the case.
        // Why: The corpus keeps `logs/<name>` paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const displayPath = `logs/${relative}`;
        // ```
        let display_path: String = format!("logs/{relative}");
        // What: `metadata` and `bytes` read this log file's mode and text.
        // Why: The capture files list holds path, mode and content alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stats = statSync(fullPath); const content = readFileSync(fullPath, 'utf8');
        // ```
        let metadata = fs::metadata(full_path.as_path()).expect("the log file metadata is readable");
        let bytes: Vec<u8> = fs::read(full_path.as_path()).expect("the log file is readable");
        // What: `record` holds the captured path, mode and content fields.
        // Why: The corpus records those three fields for each log file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = { path: displayPath, mode: stats.mode & 0o777, content };
        // ```
        let record: Value = object_of(vec![
            ("path", Value::String(display_path)),
            (
                "mode",
                Value::from(metadata.permissions().mode() & 0o777),
            ),
            (
                "content",
                Value::String(String::from_utf8_lossy(bytes.as_slice()).into_owned()),
            ),
        ]);
        // What: Add this log file's record to the result list.
        // Why: The caller compares the complete sorted list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // records.push(record);
        // ```
        records.push(record);
    }
    return Value::Array(records);
}
