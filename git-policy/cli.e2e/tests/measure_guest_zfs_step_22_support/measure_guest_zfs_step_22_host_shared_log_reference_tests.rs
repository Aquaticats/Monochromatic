//! What:
//!  Replay the captured host shared log reader cases.
//! Why:
//!  The mounted backend reads and removes its guest logs through these helpers.

use super::fixture_support::{
    fixture,
    fresh_case,
};
use git_policy_cli_e2e::measure_guest_zfs_step_22_host_shared_log::{
    discard_shared_log,
    last_line_with_text,
    pull_shared_log,
    shared_file,
};
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

#[test]
pub fn captured_host_shared_log_cases_match() {
    let document: Value = fixture("host_shared_log.json");
    let results: &Vec<Value> = document[0]["results"].as_array().expect("results list");
    let scratch: tempfile::TempDir = fresh_case("host-shared-log");
    let work: PathBuf = scratch.path().to_path_buf();
    for entry in results {
        let name: &str = entry["name"].as_str().expect("result name");
        match name {
            "sharedFile" => {
                assert_eq!(
                    entry["value"],
                    Value::String(shared_file("/a/home", "guest-a", "arm.log"))
                );
            }
            "sharedFile-trailing-slash" => {
                assert_eq!(
                    entry["value"],
                    Value::String(shared_file("/a/home/", "guest-a", "arm.log"))
                );
            }
            "sharedFile-dot-segments" => {
                assert_eq!(
                    entry["value"],
                    Value::String(shared_file("/a/./home/../home", "guest-a", "./arm.log"))
                );
            }
            "lastLineWithText-missing" => {
                let path: PathBuf = work.join("missing.log");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-empty" => {
                let path: PathBuf = work.join("empty.log");
                fs::write(path.as_path(), b"").expect("empty file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-newlines-only" => {
                let path: PathBuf = work.join("newlines.log");
                fs::write(path.as_path(), b"\n\n").expect("newlines file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-trailing-newline" => {
                let path: PathBuf = work.join("trailing.log");
                fs::write(path.as_path(), b"one\ntwo\n").expect("trailing file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-no-trailing-newline" => {
                let path: PathBuf = work.join("no-trailing.log");
                fs::write(path.as_path(), b"one\ntwo").expect("no trailing file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "lastLineWithText-trimmed-lines" => {
                let path: PathBuf = work.join("trimmed.log");
                fs::write(path.as_path(), b"  first  \r\n\n  second \t\n  \n")
                    .expect("trimmed file");
                assert_eq!(
                    entry["value"],
                    Value::String(last_line_with_text(path.to_string_lossy().as_ref()))
                );
            }
            "pullSharedLog-existing" | "pullSharedLog-missing" => {
                let existing: bool = name == "pullSharedLog-existing";
                let home: PathBuf = work.join(format!("{name}-home"));
                let guest: &str = if existing {
                    "guest-pull"
                } else {
                    "guest-missing"
                };
                let file_name: &str = if existing {
                    "pulled.log"
                } else {
                    "missing.log"
                };
                if existing {
                    let shared_dir: PathBuf =
                        home.join(".local/share/mvm/vms").join(guest).join("shared");
                    fs::create_dir_all(shared_dir.as_path()).expect("shared dir");
                    fs::write(shared_dir.join(file_name), b"line one\nDONE=0\n")
                        .expect("shared log");
                }
                let log_dir: PathBuf = work.join(format!("{name}-logs"));
                fs::create_dir_all(log_dir.as_path()).expect("log dir");
                let pulled: String = pull_shared_log(
                    home.to_string_lossy().as_ref(),
                    guest,
                    file_name,
                    log_dir.to_string_lossy().as_ref(),
                )
                .expect("pull succeeds");
                assert_eq!(Value::String(pulled), entry["value"], "{name} value");
                let copied: PathBuf = log_dir.join(file_name);
                let written: String = fs::read_to_string(copied.as_path()).expect("pulled file");
                assert_eq!(Value::String(written), entry["written"], "{name} written");
                let mode: u32 = fs::metadata(copied.as_path())
                    .expect("pulled metadata")
                    .permissions()
                    .mode()
                    & 0o777;
                assert_eq!(
                    mode,
                    entry["mode"].as_u64().expect("mode") as u32,
                    "{name} mode"
                );
            }
            "discardSharedLog-existing" | "discardSharedLog-missing" => {
                let home: PathBuf = work.join(format!("{name}-home"));
                let guest: &str = "guest-discard";
                let file_name: &str = "old.log";
                let shared_dir: PathBuf =
                    home.join(".local/share/mvm/vms").join(guest).join("shared");
                fs::create_dir_all(shared_dir.as_path()).expect("shared dir");
                if name == "discardSharedLog-existing" {
                    fs::write(shared_dir.join(file_name), b"old\n").expect("old log");
                }
                discard_shared_log(home.to_string_lossy().as_ref(), guest, file_name)
                    .expect("discard succeeds");
                assert_eq!(
                    Value::Bool(shared_dir.join(file_name).exists()),
                    entry["exists"],
                    "{name} exists"
                );
            }
            other => panic!("unknown host shared log result {other}"),
        }
    }
}
