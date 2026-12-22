//! File setup,
//! tree listing and manifest record helpers for gate manifest tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture file setup and manifest conversion helpers
//! ```

use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use serde_json::Value;

use git_policy_cli_container_tests::gate_manifest::GateContainerRecord;
use git_policy_cli_container_tests::gate_manifest::GateFixtureRoot;
use git_policy_cli_container_tests::gate_manifest::GateManifest;
use git_policy_cli_container_tests::gate_manifest::GateRun;

use crate::gate_manifest_fixture_support::object_value;
use crate::gate_manifest_fixture_support::optional_string;
use crate::gate_manifest_fixture_support::role_of;
use crate::gate_manifest_fixture_support::string_field;
use crate::gate_manifest_fixture_support::string_list;
use crate::gate_manifest_fixture_support::token_path;

/// Writes one fixture file action into a disposable case directory.
fn write_content(
    path: &Path,
    entry: &Value,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent directory exists");
    }
    if let Some(bytes_value) = entry.get("bytes") {
        let numbers = bytes_value.as_array().expect("bytes is a number list");
        let mut bytes: Vec<u8> = Vec::new();
        for number in numbers {
            let value: u64 = number.as_u64().expect("byte is a whole number");
            bytes.push(u8::try_from(value).expect("byte fits in one octet"));
        }
        fs::write(path, bytes.as_slice()).expect("fixture byte file is written");
    } else {
        let text: &str = entry["text"].as_str().expect("file text is text");
        fs::write(path, text.as_bytes()).expect("fixture text file is written");
    }
}

/// Replays the setup actions of one fixture case below a case directory.
pub fn apply_setup(
    base: &Path,
    setup: &[Value],
) {
    for entry in setup {
        let action: &str = entry["action"].as_str().expect("setup action is text");
        let raw_path: &str = entry["path"].as_str().expect("setup path is text");
        let path = PathBuf::from(token_path(base, raw_path));
        if action == "mkdir" {
            fs::create_dir_all(path.as_path()).expect("fixture directory is made");
        } else if action == "writeFile" {
            write_content(path.as_path(), entry);
        } else if action == "appendFile" {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("fixture append parent exists");
            }
            let mut options = OpenOptions::new();
            options.create(true).append(true);
            let mut file = options
                .open(path.as_path())
                .expect("fixture append file is open");
            if let Some(bytes_value) = entry.get("bytes") {
                let numbers = bytes_value.as_array().expect("bytes is a number list");
                let mut bytes: Vec<u8> = Vec::new();
                for number in numbers {
                    let value: u64 = number.as_u64().expect("byte is a whole number");
                    bytes.push(u8::try_from(value).expect("byte fits in one octet"));
                }
                file.write_all(bytes.as_slice())
                    .expect("fixture appended bytes are written");
            } else {
                let text: &str = entry["text"].as_str().expect("file text is text");
                file.write_all(text.as_bytes())
                    .expect("fixture appended text is written");
            }
        } else if action == "truncateFile" {
            write_content(path.as_path(), entry);
        } else if action == "symlink" {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("fixture symlink parent exists");
            }
            let target: &str = entry["target"].as_str().expect("symlink target is text");
            std::os::unix::fs::symlink(target, path.as_path())
                .expect("fixture symbolic link is made");
        } else {
            panic!("unknown setup action {action}");
        }
    }
}

/// Lists one directory tree in the same sorted depth-first order as the probe.
pub fn tree_rows(
    root: &Path,
    directory: &Path,
) -> Value {
    let mut rows: Vec<Value> = Vec::new();
    visit_tree(root, directory, &mut rows);
    return Value::Array(rows);
}

/// Adds one directory's sorted entries to the tree rows.
fn visit_tree(
    root: &Path,
    directory: &Path,
    rows: &mut Vec<Value>,
) {
    let entries = fs::read_dir(directory).expect("fixture tree directory is readable");
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let entry_value = entry.expect("fixture tree entry is readable");
        paths.push(entry_value.path());
    }
    paths.sort();
    for path in paths {
        let metadata = fs::metadata(path.as_path()).expect("fixture tree entry is statted");
        let relative: PathBuf = path
            .strip_prefix(root)
            .expect("entry is below the case directory")
            .to_path_buf();
        let relative_text: String = relative.to_string_lossy().into_owned();
        if metadata.is_dir() {
            rows.push(object_value(vec![
                ("path", Value::String(relative_text)),
                ("kind", Value::String("directory".to_string())),
            ]));
            visit_tree(root, path.as_path(), rows);
        } else if metadata.is_file() {
            let bytes: Vec<u8> = fs::read(path.as_path()).expect("fixture tree file is read");
            match String::from_utf8(bytes.clone()) {
                Ok(text) => {
                    rows.push(object_value(vec![
                        ("path", Value::String(relative_text)),
                        ("kind", Value::String("file".to_string())),
                        ("text", Value::String(text)),
                    ]));
                }
                Err(_) => {
                    let numbers: Vec<Value> = bytes
                        .iter()
                        .map(|byte| return Value::Number(serde_json::Number::from(*byte)))
                        .collect();
                    rows.push(object_value(vec![
                        ("path", Value::String(relative_text)),
                        ("kind", Value::String("file".to_string())),
                        ("bytes", Value::Array(numbers)),
                    ]));
                }
            }
        } else {
            rows.push(object_value(vec![
                ("path", Value::String(relative_text)),
                ("kind", Value::String("other".to_string())),
            ]));
        }
    }
}

/// Builds a typed manifest from one fixture manifest object.
pub fn manifest_from_value(
    value: &Value,
    base: &Path,
) -> GateManifest {
    let evidence_directory: String = token_path(
        base,
        value["evidenceDirectory"]
            .as_str()
            .expect("manifest evidenceDirectory is text"),
    );
    let fixture_value = &value["fixtureRoot"];
    let fixture_root = GateFixtureRoot {
        path: string_field(fixture_value, "path"),
        mount: string_field(fixture_value, "mount"),
    };
    let run_value = &value["run"];
    let containers_value = run_value["containers"]
        .as_array()
        .expect("manifest containers is a list");
    let mut containers: Vec<GateContainerRecord> = Vec::new();
    for item in containers_value {
        containers.push(GateContainerRecord {
            role: role_of(string_field(item, "role").as_str()),
            name: string_field(item, "name"),
            label: string_field(item, "label"),
            cid_file: string_field(item, "cidFile"),
            id: optional_string(item, "id"),
        });
    }
    return GateManifest {
        evidence_directory,
        base: string_field(value, "base"),
        base_tag: string_field(value, "baseTag"),
        cachyos_image: string_field(value, "cachyosImage"),
        cachyos_image_id: string_field(value, "cachyosImageId"),
        image: string_field(value, "image"),
        fixture_root,
        limits: string_list(&value["limits"]),
        clippy_limits: string_list(&value["clippyLimits"]),
        run: GateRun {
            id: string_field(run_value, "id"),
            label: string_field(run_value, "label"),
            containers,
        },
        user: string_field(value, "user"),
    };
}

/// Renders a typed manifest as the full JSON object including evidenceDirectory.
pub fn manifest_to_value(manifest: &GateManifest) -> Value {
    let mut value: Value =
        serde_json::to_value(manifest).expect("the manifest serializes as JSON values");
    if let Value::Object(object) = &mut value {
        object.insert(
            "evidenceDirectory".to_string(),
            Value::String(manifest.evidence_directory.clone()),
        );
    }
    return value;
}
