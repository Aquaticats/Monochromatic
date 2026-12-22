//! Shared fixture reading,
//! disposable scratch folders and stand-ins for the assertion,
//! scope and live-result controls.

use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::TempDir;

/// The crate manifest folder.
pub fn manifest_directory() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

/// The committed fixture folder of this control group.
pub fn fixture_directory() -> PathBuf {
    return manifest_directory().join("fixtures/assert-scope-and-live-result-handling");
}

/// Read and parse one JSON fixture of this control group.
pub fn read_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_directory().join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

/// Make one disposable scratch folder under the package build directory.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = manifest_directory().join("target/assert-scope-and-live-result-handling-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch folder is made");
}

/// Convert one JSON string array into owned strings.
pub fn strings(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("value is an array");
    let mut result: Vec<String> = Vec::new();
    for entry in entries {
        result.push(entry.as_str().expect("array item is text").to_owned());
    }
    return result;
}

/// Convert one JSON array of numbers and nulls into optional whole statuses.
pub fn optional_statuses(value: &Value) -> Vec<Option<i64>> {
    let entries: &Vec<Value> = value.as_array().expect("statuses are an array");
    let mut result: Vec<Option<i64>> = Vec::new();
    for entry in entries {
        result.push(entry.as_i64());
    }
    return result;
}

/// Build the checks' log text from optional per-check statuses.
pub fn checks_log_of_statuses(
    statuses: &[Option<i64>],
    tasks: &[String],
    stamp_seconds: i64,
) -> String {
    let mut text: String = String::new();
    for (index, task) in tasks.iter().enumerate() {
        if let Some(status) = statuses.get(index).copied().flatten() {
            text.push_str(
                format!("{stamp_seconds} CHECKS-END: {task} {status}\n").as_str(),
            );
        }
    }
    text.push('\n');
    return text;
}

/// Write one fixture control group's entries under a scratch path.
pub fn write_cgroup_entries(
    cgroup_path: &Path,
    entries: &Vec<Value>,
) {
    fs::create_dir_all(cgroup_path).expect("cgroup folder is made");
    for entry in entries {
        let relative: &str = entry["path"].as_str().expect("entry path is text");
        let path: PathBuf = cgroup_path.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("entry parent is made");
        }
        let text: &str = entry["text"].as_str().unwrap_or_default();
        fs::write(path.as_path(), text).expect("entry file is written");
    }
}

/// Quote one text as a shell single-quoted word.
pub fn shell_single_quoted(text: &str) -> String {
    return format!("'{}'", text.replace('\'', "'\\''"));
}

/// Write one executable shell fixture program.
pub fn write_executable_script(
    path: &Path,
    text: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("script parent is made");
    }
    fs::write(path, text).expect("script is written");
    let mut mode = fs::metadata(path)
        .expect("script metadata reads")
        .permissions();
    mode.set_mode(0o755);
    fs::set_permissions(path, mode).expect("script is executable");
}

/// One Git call the recording stand-in wrote.
pub struct RecordedGitCall {
    /// Whether `DBUS_SESSION_BUS_ADDRESS` reached the child.
    pub bus_present: bool,
    /// The `XDG_RUNTIME_DIR` the child was given.
    pub runtime_directory: String,
    /// The `PATH` the child was given.
    pub search_path: String,
}

/// Write a recording Git stand-in that forwards to the standing Git.
pub fn write_recording_git(
    directory: &Path,
    log_path: &Path,
) -> PathBuf {
    let program_path: PathBuf = directory.join("bin/git");
    let script: String = format!(
        "#!/bin/sh\nif [ \"${{DBUS_SESSION_BUS_ADDRESS+x}}\" = \"x\" ]; then bus=present; else bus=absent; fi\nprintf '%s\\t%s\\t%s\\n' \"$bus\" \"${{XDG_RUNTIME_DIR-}}\" \"${{PATH-}}\" >> {}\nexec /usr/bin/git \"$@\"\n",
        shell_single_quoted(log_path.to_string_lossy().as_ref())
    );
    write_executable_script(program_path.as_path(), script.as_str());
    return program_path;
}

/// Read every call one recording Git stand-in wrote.
pub fn read_recorded_git_calls(log_path: &Path) -> Vec<RecordedGitCall> {
    let text: String = fs::read_to_string(log_path).unwrap_or_default();
    let mut calls: Vec<RecordedGitCall> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 3, "recording git line has three fields: {line}");
        calls.push(RecordedGitCall {
            bus_present: fields[0] == "present",
            runtime_directory: fields[1].to_owned(),
            search_path: fields[2].to_owned(),
        });
    }
    return calls;
}
