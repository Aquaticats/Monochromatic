//! What:
//!  The reporter and directory inspection helpers of the step 22 reference tests.
//! Why:
//!  CLI cases compare printed lines,
//!  log folders,
//!  shared files and check homes.

use super::fixture_support::{
    normalize_text,
    object_of,
};
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The reporter that records the lines the terminal reporter prints.
pub struct RecordingReporter {
    pub stdout_lines: Vec<String>,
    pub stderr_lines: Vec<String>,
}

impl GuestRunReporter for RecordingReporter {
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stdout_lines.push(format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        ));
    }

    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.stderr_lines.push(format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        ));
    }

    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        self.stderr_lines.push(format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}

/// The text of one directory listing with the captured fields.
pub fn directory_value(
    directory: &Path,
    case_root: &Path,
    include_text: bool,
    include_mode: bool,
    include_path: bool,
) -> Value {
    if !directory.exists() {
        let mut fields: Vec<(&str, Value)> = vec![("exists", Value::Bool(false))];
        if include_path {
            fields.push((
                "path",
                Value::String(normalize_text(
                    directory.to_string_lossy().as_ref(),
                    case_root,
                )),
            ));
        }
        fields.push(("entries", Value::Array(Vec::new())));
        return object_of(fields);
    }
    let mut names: Vec<String> = Vec::new();
    for item in fs::read_dir(directory).expect("directory listing") {
        let entry = item.expect("directory entry");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    let mut entries: Vec<Value> = Vec::new();
    for name in names {
        let full: PathBuf = directory.join(name.as_str());
        let metadata = fs::symlink_metadata(full.as_path()).expect("entry metadata");
        let mode_text: String = format!("{:04o}", metadata.permissions().mode() & 0o777);
        let kind: &str = if metadata.is_dir() {
            "dir"
        } else if metadata.is_file() {
            "file"
        } else {
            "other"
        };
        let mut fields: Vec<(&str, Value)> = vec![
            ("name", Value::String(name.clone())),
            ("kind", Value::String(kind.to_owned())),
        ];
        if include_mode {
            fields.push(("mode", Value::String(mode_text)));
        }
        if include_text && kind == "file" {
            let bytes: Vec<u8> = fs::read(full.as_path()).expect("entry text reads");
            fields.push((
                "text",
                Value::String(normalize_text(
                    String::from_utf8_lossy(bytes.as_slice()).as_ref(),
                    case_root,
                )),
            ));
        }
        entries.push(object_of(fields));
    }
    let mut fields: Vec<(&str, Value)> = vec![("exists", Value::Bool(true))];
    if include_mode {
        fields.push((
            "mode",
            Value::String(format!(
                "{:04o}",
                fs::metadata(directory)
                    .expect("directory metadata")
                    .permissions()
                    .mode()
                    & 0o777
            )),
        ));
    }
    if include_path {
        fields.push((
            "path",
            Value::String(normalize_text(
                directory.to_string_lossy().as_ref(),
                case_root,
            )),
        ));
    }
    fields.push(("entries", Value::Array(entries)));
    return object_of(fields);
}

/// Walk one check-home tree and report folder names and runtime mode.
pub fn check_home_value(folder: &Path) -> Value {
    if !folder.exists() {
        return object_of(vec![
            ("exists", Value::Bool(false)),
            ("folders", Value::Array(Vec::new())),
        ]);
    }
    let mut folders: Vec<Value> = Vec::new();
    collect_check_home(folder, folder, &mut folders);
    return object_of(vec![
        ("exists", Value::Bool(true)),
        ("folders", Value::Array(folders)),
    ]);
}

/// Append one folder's children in sorted order to the check-home record.
pub fn collect_check_home(
    root: &Path,
    current: &Path,
    folders: &mut Vec<Value>,
) {
    let mut names: Vec<String> = Vec::new();
    for item in fs::read_dir(current).expect("check home listing") {
        let entry = item.expect("check home entry");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    for name in names {
        let full: PathBuf = current.join(name.as_str());
        let metadata = fs::symlink_metadata(full.as_path()).expect("check home metadata");
        let relative: String = full
            .strip_prefix(root)
            .expect("relative path")
            .to_string_lossy()
            .into_owned();
        if metadata.is_dir() {
            let mut fields: Vec<(&str, Value)> = vec![("path", Value::String(relative.clone()))];
            if relative == "runtime" {
                fields.push((
                    "mode",
                    Value::String(format!("{:04o}", metadata.permissions().mode() & 0o777)),
                ));
            }
            folders.push(object_of(fields));
            collect_check_home(root, full.as_path(), folders);
        } else {
            folders.push(object_of(vec![
                ("path", Value::String(relative)),
                ("kind", Value::String(String::from("file"))),
            ]));
        }
    }
}
