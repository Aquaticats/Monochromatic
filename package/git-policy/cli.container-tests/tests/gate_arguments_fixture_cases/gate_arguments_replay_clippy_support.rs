//! Filesystem,
//! environment and outcome helpers for the Clippy replay.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::path::PathBuf;

use git_policy_cli_container_tests::gate_arguments_clippy_toolchain::{
    CLIPPY_TOOLCHAIN_PROGRAMS,
    GateClippyToolchainError,
};
use git_policy_cli_container_tests::gate_arguments_error::NativeVerificationError;
use serde_json::Value;

use super::gate_arguments_fixture_support::{
    object_of,
    string_array,
    text_at,
};

/// Create one disposable fixture root under the package target.
pub fn scratch_root(id: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("gate-arguments-fixture-tests");
    fs::create_dir_all(&base).expect("the fixture scratch base exists");
    let prefix: String = id.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(prefix.as_str())
        .tempdir_in(base)
        .expect("the fixture scratch directory is made");
}

/// Write one file with an optional mode.
fn write_program(
    path: &Path,
    content: &str,
    mode: Option<u32>,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("the program parent exists");
    }
    fs::write(path, content).expect("the fixture program is written");
    if let Some(bits) = mode {
        fs::set_permissions(path, fs::Permissions::from_mode(bits))
            .expect("the fixture program mode is set");
    }
}

/// Materialize the fixture entries or the full default program set.
pub fn materialize_sysroot(
    root: &Path,
    entries: Option<&Value>,
) {
    let bin_dir: PathBuf = root.join("sysroot").join("bin");
    fs::create_dir_all(&bin_dir).expect("the sysroot bin directory exists");
    match entries {
        None => {
            for program in CLIPPY_TOOLCHAIN_PROGRAMS {
                write_program(&bin_dir.join(program), "", Some(0o700));
            }
        }
        Some(list) => {
            for entry in list.as_array().expect("the fixture entries are an array") {
                let name: &str = text_at(entry, "name");
                let kind: &str = entry
                    .get("kind")
                    .and_then(|value| return value.as_str())
                    .unwrap_or("file");
                let target: PathBuf = bin_dir.join(name);
                if kind == "directory" {
                    fs::create_dir_all(&target).expect("the fixture entry directory is made");
                    continue;
                }
                let content: &str = entry
                    .get("content")
                    .and_then(|value| return value.as_str())
                    .unwrap_or("");
                let mode: Option<u32> = entry
                    .get("mode")
                    .and_then(|value| return value.as_u64())
                    .map(|value| return value as u32);
                write_program(&target, content, mode);
            }
        }
    }
}

/// Set up the stand-in `rustup` and its empty search path.
pub fn prepare_stand_in(root: &Path) {
    let path_dir: PathBuf = root.join("path");
    fs::create_dir_all(&path_dir).expect("the stand-in path directory exists");
    let helper: &str = env!("CARGO_BIN_EXE_gate_arguments_rustup_stand_in");
    symlink(helper, path_dir.join("rustup")).expect("the stand-in rustup link is made");
    fs::create_dir_all(root.join("empty-path")).expect("the empty path directory exists");
}

/// Build the fixture environment for one rustup call.
pub fn environment_of(
    input: &Value,
    root: &Path,
    rustc_path: &str,
    log_file: &Path,
) -> BTreeMap<String, String> {
    let root_text: String = root.to_string_lossy().into_owned();
    let without_rustup: bool = input
        .get("withoutRustup")
        .and_then(|value| return value.as_bool())
        .unwrap_or(false);
    let path_dir: PathBuf = if without_rustup {
        root.join("empty-path")
    } else {
        root.join("path")
    };
    let stdout_template: String = match input.get("rustupStdout") {
        Some(value) => value
            .as_str()
            .expect("the fixture stdout is a string")
            .to_string(),
        None => format!("{rustc_path}\n"),
    };
    let standard_output: String = stdout_template
        .replace("<rustc>", rustc_path)
        .replace("<root>", root_text.as_str());
    let stderr_template: String = match input.get("rustupStderr") {
        Some(value) => value
            .as_str()
            .expect("the fixture stderr is a string")
            .to_string(),
        None => String::new(),
    };
    let standard_error: String = stderr_template.replace("<root>", root_text.as_str());
    let exit_code: i64 = input
        .get("rustupExit")
        .and_then(|value| return value.as_i64())
        .unwrap_or(0);
    let environment_toolchain: String = match input.get("environmentToolchain") {
        Some(value) => value
            .as_str()
            .expect("the fixture toolchain is a string")
            .to_string(),
        None => String::from("nightly"),
    };
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("PATH"),
        path_dir.to_string_lossy().into_owned(),
    );
    environment.insert(String::from("CASE_RUSTUP_STDOUT"), standard_output);
    environment.insert(String::from("CASE_RUSTUP_STDERR"), standard_error);
    environment.insert(String::from("CASE_RUSTUP_EXIT"), exit_code.to_string());
    environment.insert(
        String::from("CASE_RUSTUP_LOG"),
        log_file.to_string_lossy().into_owned(),
    );
    environment.insert(String::from("RUSTUP_TOOLCHAIN"), environment_toolchain);
    return environment;
}

/// Read the recorded stand-in argument arrays.
pub fn read_calls(log_file: &Path) -> Value {
    let text: String = fs::read_to_string(log_file).expect("the stand-in log is readable");
    let mut calls: Vec<Value> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let call: Vec<String> =
            serde_json::from_str(line).expect("the stand-in wrote one argument array");
        calls.push(string_array(call.as_slice()));
    }
    return Value::Array(calls);
}

/// Normalize fixture paths and the invalid-JSON parser detail.
pub fn normalize_message(
    message: &str,
    root: &Path,
    fd_prefix: Option<&str>,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let mut normalized: String = message.replace(root_text.as_str(), "<root>");
    if let Some(prefix) = fd_prefix {
        normalized = normalized.replace(prefix, "<root>");
    }
    if let Some(start) = normalized.find("is not JSON: ") {
        let detail_start: usize = start + "is not JSON: ".len();
        if let Some(relative_end) = normalized[detail_start..].find(". Run the gate") {
            let detail_end: usize = detail_start + relative_end;
            let mut rebuilt: String = String::new();
            rebuilt.push_str(&normalized[..detail_start]);
            rebuilt.push_str("<JSON.parse error>");
            rebuilt.push_str(&normalized[detail_end..]);
            normalized = rebuilt;
        }
    }
    return normalized;
}

/// Build an outcome with its recorded stand-in calls.
pub fn outcome_with_calls(
    outcome: Value,
    calls: Value,
) -> Value {
    let mut map = match outcome {
        Value::Object(found) => found,
        _ => panic!("the outcome is an object"),
    };
    map.insert(String::from("calls"), calls);
    return Value::Object(map);
}

/// Build a success outcome.
pub fn ok_value(value: Value) -> Value {
    return object_of(vec![
        ("kind", Value::String(String::from("ok"))),
        ("value", value),
    ]);
}

/// Build a verification refusal outcome.
pub fn refusal_of(
    error: &NativeVerificationError,
    root: &Path,
) -> Value {
    return object_of(vec![
        ("kind", Value::String(String::from("error"))),
        ("name", Value::String(error.name().to_string())),
        (
            "message",
            Value::String(normalize_message(error.message(), root, None)),
        ),
    ]);
}

/// Build a Clippy refusal outcome.
pub fn clippy_refusal_of(
    error: &GateClippyToolchainError,
    root: &Path,
    fd_prefix: Option<&str>,
) -> Value {
    return object_of(vec![
        ("kind", Value::String(String::from("error"))),
        ("name", Value::String(error.name().to_string())),
        (
            "message",
            Value::String(normalize_message(&error.message(), root, fd_prefix)),
        ),
    ]);
}

/// Read the fixture's start directory segments.
pub fn optional_inside(input: &Value) -> Vec<String> {
    return match input.get("inside") {
        Some(value) => super::gate_arguments_fixture_support::string_list(value),
        None => vec![
            String::from("package"),
            String::from("git-policy"),
            String::from("cli"),
        ],
    };
}
