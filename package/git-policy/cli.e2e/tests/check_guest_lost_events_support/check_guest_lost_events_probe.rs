//! Trace,
//! artifact,
//! normalization and CLI process helpers for the lost-event tests.

use crate::case_folder::CaseFolder;
use crate::support::{
    RecordedArtifacts,
    RecordedCommand,
    RecordedFile,
    ReferenceCase,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// The repository root above the sidecar package.
pub fn work_root() -> PathBuf {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    return match manifest.ancestors().nth(3) {
        Some(root) => root.to_path_buf(),
        None => manifest.to_path_buf(),
    };
}

/// Replace the random `mkdtemp` folder suffix under `logs/zed-test-`.
fn normalize_temp_folder(text: &str) -> String {
    // The marker is the fixed prefix TS passes to mkdtemp.
    let marker: &str = "/logs/zed-test-";
    let mut output: String = String::new();
    let mut rest: &str = text;
    while let Some(at) = rest.find(marker) {
        // The prefix through the fixed marker is kept unchanged.
        let after: usize = at + marker.len();
        output.push_str(&rest[..after]);
        let tail: &str = &rest[after..];
        // The random suffix ends at the first non-alphanumeric character.
        let end: usize = tail
            .find(|character: char| return !character.is_ascii_alphanumeric())
            .unwrap_or(tail.len());
        output.push_str("<temp>");
        rest = &tail[end..];
    }
    output.push_str(rest);
    return output;
}

/// Replace runs of sixty-four lowercase hexadecimal digits with `<sha256>`.
fn normalize_digest(text: &str) -> String {
    // Characters are walked once with a bounded look-ahead.
    let characters: Vec<char> = text.chars().collect();
    let mut output: String = String::new();
    let mut at: usize = 0;
    while at < characters.len() {
        let enough: bool = at + 64 <= characters.len();
        let hex_run: bool = enough
            && characters[at..at + 64]
                .iter()
                .all(|character| return character.is_ascii_hexdigit()
                    && !character.is_ascii_uppercase());
        if hex_run {
            output.push_str("<sha256>");
            at += 64;
        } else {
            output.push(characters[at]);
            at += 1;
        }
    }
    return output;
}

/// Normalize one case path and the repository path.
pub fn normalize(
    text: &str,
    case_root: &Path,
) -> String {
    let case_text: String = case_root.to_string_lossy().into_owned();
    let work_text: String = work_root().to_string_lossy().into_owned();
    let path_normalized: String = text
        .replace(case_text.as_str(), "<case>")
        .replace(work_text.as_str(), "<work>");
    let temp_normalized: String = normalize_temp_folder(path_normalized.as_str());
    return normalize_digest(temp_normalized.as_str());
}

/// Normalize every string inside one JSON value.
pub fn normalize_value(
    value: &Value,
    case_root: &Path,
) -> Value {
    match value {
        Value::String(text) => {
            return Value::String(normalize(text.as_str(), case_root));
        }
        Value::Array(items) => {
            let mut mapped: Vec<Value> = Vec::new();
            for item in items {
                mapped.push(normalize_value(item, case_root));
            }
            return Value::Array(mapped);
        }
        Value::Object(object) => {
            let mut mapped: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in object {
                mapped.insert(
                    normalize(key.as_str(), case_root),
                    normalize_value(item, case_root),
                );
            }
            return Value::Object(mapped);
        }
        other => return other.clone(),
    }
}

/// Read the JSON-line trace the inert stand-in wrote.
pub fn read_commands(
    trace_path: &Path,
    case_root: &Path,
) -> Vec<RecordedCommand> {
    let Ok(text) = fs::read_to_string(trace_path) else {
        return Vec::new();
    };
    let mut commands: Vec<RecordedCommand> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let words: Vec<String> =
            serde_json::from_str(line).expect("trace line is a JSON string array");
        let Some((program, arguments)) = words.split_first() else {
            continue;
        };
        commands.push(RecordedCommand {
            program: normalize(program.as_str(), case_root),
            arguments: arguments
                .iter()
                .map(|word| return normalize(word.as_str(), case_root))
                .collect(),
        });
    }
    return commands;
}

/// Four octal digits of one path's permissions.
fn mode_text(path: &Path) -> String {
    let mode: u32 = fs::metadata(path)
        .expect("path metadata is read")
        .permissions()
        .mode()
        & 0o777;
    return format!("{mode:04o}");
}

/// Collect the log directory's directories,
/// modes and files.
pub fn collect_artifacts(
    base: &Path,
    case_root: &Path,
) -> RecordedArtifacts {
    let mut directories: BTreeMap<String, String> = BTreeMap::new();
    let mut files: BTreeMap<String, RecordedFile> = BTreeMap::new();
    if !base.exists() {
        return RecordedArtifacts {
            directories,
            files,
        };
    }
    directories.insert(String::from("."), mode_text(base));
    let mut pending: Vec<(PathBuf, String)> = vec![(base.to_path_buf(), String::new())];
    while let Some((directory, relative)) = pending.pop() {
        let mut entries: Vec<_> = fs::read_dir(directory.as_path())
            .expect("log directory is read")
            .map(|entry| return entry.expect("directory entry is read"))
            .collect();
        entries.sort_by_key(|entry| return entry.file_name());
        for entry in entries {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let full: PathBuf = entry.path();
            let rel: String = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            let metadata = fs::symlink_metadata(full.as_path())
                .expect("entry metadata is read");
            if metadata.is_dir() {
                directories.insert(rel.clone(), mode_text(full.as_path()));
                pending.push((full, rel));
            } else if metadata.is_file() {
                let bytes: Vec<u8> = fs::read(full.as_path()).expect("artifact is read");
                let raw: String = String::from_utf8_lossy(&bytes).into_owned();
                files.insert(
                    rel,
                    RecordedFile {
                        mode: mode_text(full.as_path()),
                        content: normalize(raw.as_str(), case_root),
                    },
                );
            }
        }
    }
    return RecordedArtifacts {
        directories,
        files,
    };
}

/// Run the real CLI binary with one case's arguments and fixed environment.
pub fn run_cli(
    case: &ReferenceCase,
    folder: &CaseFolder,
) -> Output {
    let case_text: String = folder.path().to_string_lossy().into_owned();
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_lost_events"));
    for word in &case.argv {
        command.arg(word.replace("<case>", case_text.as_str()));
    }
    command.current_dir(folder.path());
    command.env_clear();
    for (name, value) in &folder.environment {
        command.env(name, value);
    }
    return command.output().expect("lost-event CLI binary starts");
}
