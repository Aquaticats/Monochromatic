//! Replays the Clippy toolchain fixture cases.

use std::collections::BTreeMap;
use std::fs;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::Path;
use std::path::PathBuf;

use git_policy_cli_container_tests::gate_arguments_clippy_toolchain::{
    CLIPPY_TOOLCHAIN_PROGRAMS,
    GateClippyToolchainError,
    gate_clippy_toolchain,
    missing_clippy_toolchain_programs,
    rustup_toolchain_sysroot,
};
use git_policy_cli_container_tests::gate_arguments_error::NativeVerificationError;
use serde_json::Value;

use super::gate_arguments_fixture_support::{
    object_of,
    string_array,
    text_at,
};
use super::gate_arguments_replay_clippy_support::{
    clippy_refusal_of,
    environment_of,
    materialize_sysroot,
    normalize_message,
    ok_value,
    optional_inside,
    outcome_with_calls,
    prepare_stand_in,
    read_calls,
    refusal_of,
    scratch_root,
};

/// Replay one Clippy toolchain case.
pub fn actual_of(
    operation: &str,
    input: &Value,
    id: &str,
) -> Option<Value> {
    match operation {
        "constants" => {
            let mut programs: Vec<String> = Vec::new();
            for program in CLIPPY_TOOLCHAIN_PROGRAMS {
                programs.push(program.to_string());
            }
            return Some(object_of(vec![(
                "clippyToolchainPrograms",
                string_array(programs.as_slice()),
            )]));
        }
        "missingClippyToolchainPrograms" => {
            let scratch = scratch_root(id);
            let root: &Path = scratch.path();
            materialize_sysroot(root, input.get("entries"));
            let sysroot: String = root.join("sysroot").to_string_lossy().into_owned();
            let missing: Vec<String> =
                match missing_clippy_toolchain_programs(sysroot.as_str()) {
                    Ok(found) => found,
                    Err(error) => panic!("case {id}: unreadable sysroot: {error}"),
                };
            return Some(string_array(missing.as_slice()));
        }
        "rustupToolchainSysroot" => {
            let scratch = scratch_root(id);
            let root: &Path = scratch.path();
            materialize_sysroot(root, input.get("entries"));
            prepare_stand_in(root);
            let log_file: PathBuf = root.join("calls.jsonl");
            fs::write(&log_file, "").expect("the stand-in log starts empty");
            let root_text: String = root.to_string_lossy().into_owned();
            let rustc_path: String = match input.get("rustupRustc") {
                Some(value) => value
                    .as_str()
                    .expect("the fixture rustc is a string")
                    .replace("<root>", root_text.as_str()),
                None => root
                    .join("sysroot")
                    .join("bin")
                    .join("rustc")
                    .to_string_lossy()
                    .into_owned(),
            };
            let environment: BTreeMap<String, String> =
                environment_of(input, root, rustc_path.as_str(), &log_file);
            let toolchain: &str = text_at(input, "toolchain");
            let result: Result<String, NativeVerificationError> =
                rustup_toolchain_sysroot(toolchain, Some(&environment));
            let calls: Value = read_calls(&log_file);
            let outcome: Value = match result {
                Ok(sysroot) => ok_value(Value::String(normalize_message(
                    sysroot.as_str(),
                    root,
                    None,
                ))),
                Err(error) => refusal_of(&error, root),
            };
            return Some(outcome_with_calls(outcome, calls));
        }
        "gateClippyToolchain" => {
            let scratch = scratch_root(id);
            let root: &Path = scratch.path();
            let lock_dir: PathBuf = match input.get("lockAt") {
                Some(value) => root.join(value.as_str().expect("the lock folder is a string")),
                None => root.to_path_buf(),
            };
            fs::create_dir_all(&lock_dir).expect("the lock folder exists");
            let no_lock: bool = input
                .get("noLock")
                .and_then(|value| return value.as_bool())
                .unwrap_or(false);
            if !no_lock {
                let lock_text: &str = text_at(input, "lockText");
                fs::write(lock_dir.join("chromapm.lock.json"), lock_text)
                    .expect("the fixture lock is written");
            }
            materialize_sysroot(root, input.get("entries"));
            prepare_stand_in(root);
            let log_file: PathBuf = root.join("calls.jsonl");
            fs::write(&log_file, "").expect("the stand-in log starts empty");
            let rustc_path: String = root
                .join("sysroot")
                .join("bin")
                .join("rustc")
                .to_string_lossy()
                .into_owned();
            let environment: BTreeMap<String, String> =
                environment_of(input, root, rustc_path.as_str(), &log_file);
            let inside_words: Vec<String> = optional_inside(input);
            let mut inside_path: PathBuf = root.to_path_buf();
            for segment in &inside_words {
                inside_path.push(segment);
            }
            fs::create_dir_all(&inside_path).expect("the start directory exists");
            let root_handle: Option<File> = if no_lock {
                Some(File::open(root).expect("the fixture root opens"))
            } else {
                None
            };
            let start_directory: String = match root_handle.as_ref() {
                Some(handle) => {
                    let joined: String = inside_words.join("/");
                    format!("/proc/self/fd/{}/{}", handle.as_raw_fd(), joined)
                }
                None => inside_path.to_string_lossy().into_owned(),
            };
            let fd_prefix: Option<String> = root_handle
                .as_ref()
                .map(|handle| return format!("/proc/self/fd/{}", handle.as_raw_fd()));
            let result: Result<
                git_policy_cli_container_tests::gate_arguments_clippy_toolchain::ClippyToolchain,
                GateClippyToolchainError,
            > = gate_clippy_toolchain(start_directory.as_str(), Some(&environment));
            let calls: Value = read_calls(&log_file);
            let outcome: Value = match result {
                Ok(resolved) => {
                    let sysroot: String =
                        normalize_message(resolved.sysroot.as_str(), root, None);
                    ok_value(object_of(vec![
                        ("toolchain", Value::String(resolved.toolchain)),
                        ("sysroot", Value::String(sysroot)),
                    ]))
                }
                Err(error) => clippy_refusal_of(&error, root, fd_prefix.as_deref()),
            };
            drop(root_handle);
            return Some(outcome_with_calls(outcome, calls));
        }
        _ => return None,
    }
}
