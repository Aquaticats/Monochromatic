//! Replay of the Clippy toolchain reference cases.

use std::fs;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_program_operations::ClippyToolchain;
use git_policy_cli_container_tests::remote_verdict_program_operations::RemoteGateProgramOperations;
use serde_json::Value;

use crate::fixture_support::{
    normalize_string,
    normalize_value,
    normalized_calls,
    object_value,
    scratch_dir,
};
use crate::layers_support::build_layers;
use crate::runner_support::{
    environment_map,
    environment_pairs,
    link_stand_in,
    write_scenario,
};

/// Replay one Clippy toolchain case.
fn replay_clippy_toolchain(
    input: &Value,
    expected: &Value,
) {
    let scratch = scratch_dir("clippy-toolchain");
    let case_root: &Path = scratch.path();
    let bin_dir: PathBuf = case_root.join("bin");
    fs::create_dir_all(bin_dir.as_path()).expect("bin folder is made");
    let repo: PathBuf = case_root.join("repository");
    let start: PathBuf = repo.join("package/git-policy/cli");
    fs::create_dir_all(start.as_path()).expect("start folder is made");
    if let Some(lock_text) = input["lockText"].as_str() {
        fs::write(repo.join("chromapm.lock.json"), lock_text).expect("lock is written");
    }
    let locked_toolchain: String = String::from("nightly-2026-11-16");
    let sysroot: PathBuf = case_root
        .join("rustup/toolchains")
        .join(format!("{locked_toolchain}-x86_64-unknown-linux-gnu"));
    let sysroot_bin: PathBuf = sysroot.join("bin");
    fs::create_dir_all(sysroot_bin.as_path()).expect("sysroot bin is made");
    for entry in input["entries"].as_array().expect("entries") {
        let program: PathBuf = sysroot_bin.join(entry.as_str().expect("entry name"));
        fs::write(program.as_path(), "").expect("program file is written");
        fs::set_permissions(program.as_path(), fs::Permissions::from_mode(0o700))
            .expect("program is executable");
    }
    let rustup_kind: &str = input["rustup"]["kind"].as_str().expect("rustup kind");
    let scenario: Value = if rustup_kind == "prints-rustc" {
        let rustc: String = sysroot_bin.join("rustc").to_string_lossy().into_owned();
        object_value(vec![(
            "rustup",
            Value::Array(vec![object_value(vec![
                ("kind", Value::String(String::from("rustup-which"))),
                ("rustc", Value::String(rustc)),
            ])]),
        )])
    } else if rustup_kind == "absent" {
        object_value(vec![("rustup", Value::Array(Vec::new()))])
    } else {
        object_value(vec![(
            "rustup",
            Value::Array(vec![object_value(vec![
                ("kind", Value::String(String::from("static"))),
                (
                    "status",
                    Value::from(input["rustup"]["status"].as_i64().unwrap_or(0)),
                ),
                (
                    "stdout",
                    Value::String(
                        input["rustup"]["stdout"]
                            .as_str()
                            .unwrap_or("")
                            .to_string(),
                    ),
                ),
                (
                    "stderr",
                    Value::String(
                        input["rustup"]["stderr"]
                            .as_str()
                            .unwrap_or("")
                            .to_string(),
                    ),
                ),
            ])]),
        )])
    };
    let rustup_path: String = if rustup_kind == "absent" {
        let empty: PathBuf = case_root.join("empty-path");
        fs::create_dir_all(empty.as_path()).expect("empty path folder is made");
        empty.to_string_lossy().into_owned()
    } else {
        link_stand_in(bin_dir.as_path(), "rustup");
        bin_dir.to_string_lossy().into_owned()
    };
    write_scenario(&case_root.join("scenario.json"), &scenario);
    fs::write(case_root.join("calls.jsonl"), "").expect("call log starts empty");
    let pairs = environment_pairs(case_root, bin_dir.as_path(), false);
    let mut rustup_map = environment_map(pairs.as_slice());
    rustup_map.insert(String::from("PATH"), rustup_path);
    let root_handle: File = File::open(case_root).expect("case root opens for the lock walk");
    let fd_root: String = format!("/proc/self/fd/{}", root_handle.as_raw_fd());
    let start_from_fd: PathBuf =
        PathBuf::from(format!("{fd_root}/repository/package/git-policy/cli"));
    let fixture = build_layers(
        bin_dir.as_path(),
        case_root,
        start.as_path(),
        pairs.as_slice(),
        Some(rustup_map),
        false,
    );
    let roots = vec![
        (PathBuf::from(fd_root.as_str()), "<root>"),
        (case_root.to_path_buf(), "<root>"),
    ];
    let result: Result<ClippyToolchain, RemoteVerdictError> =
        fixture.operations.gate_clippy_toolchain(start_from_fd.as_path());
    let actual_result: Value = match result {
        Ok(resolved) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            (
                "value",
                normalize_value(
                    &object_value(vec![
                        ("toolchain", Value::String(resolved.toolchain)),
                        ("sysroot", Value::String(resolved.sysroot)),
                    ]),
                    roots.as_slice(),
                ),
            ),
        ]),
        Err(error) => object_value(vec![
            ("kind", Value::String(String::from("error"))),
            ("name", Value::String(String::from(error.name()))),
            (
                "message",
                Value::String(normalize_string(error.message(), roots.as_slice())),
            ),
        ]),
    };
    assert_eq!(actual_result, expected["result"]);
    let calls: Value =
        normalized_calls(&case_root.join("calls.jsonl"), roots.as_slice(), false);
    assert_eq!(calls, expected["calls"]);
    assert_eq!(expected["stdout"], "");
    assert_eq!(expected["stderr"], "");
    assert!(fixture.lines.borrow().is_empty());
    assert!(fixture.warnings.borrow().is_empty());
    drop(root_handle);
}

/// Replay one Clippy toolchain case,
/// answering whether it was handled.
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    if operation != "clippyToolchain" {
        return false;
    }
    replay_clippy_toolchain(input, expected);
    return true;
}
