//! Replays the captured build-test-image and download-control CLI cases.

use crate::base_image_command_support::fixtures::{
    case_name,
    cases_of,
    fixture_calls,
    string_list,
};
use crate::base_image_command_support::normalization::normalize_text;
use crate::base_image_command_support::standin::Standin;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

fn evidence_result_json(cwd: &Path, repo: &Path) -> Option<String> {
    let evidence_root: PathBuf = cwd.join("target/verification");
    let entries = fs::read_dir(evidence_root.as_path()).ok()?;
    let mut directories: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        directories.push(entry.path());
    }
    directories.sort();
    let first: PathBuf = directories.first()?.clone();
    let result_path: PathBuf = first.join("result.json");
    let text: String = fs::read_to_string(result_path.as_path()).ok()?;
    return Some(normalize_text(text.as_str(), repo, cwd));
}

fn run_case(
    file_name: &str,
    program: &str,
) {
    let repo: PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root")
        .to_path_buf();
    for case in cases_of(file_name) {
        let name: String = case_name(&case);
        let standin = Standin::new(&case["config"]);
        let arguments: Vec<String> = string_list(&case["args"]);
        let output = Command::new(program)
            .args(arguments.as_slice())
            .current_dir(standin.cwd.as_path())
            .env_clear()
            .envs(standin.environment())
            .output()
            .expect("base image command binary runs");
        let status: i64 = i64::from(output.status.code().unwrap_or(-1));
        assert_eq!(
            status,
            case["status"].as_i64().expect("expected status is a number"),
            "{name} status"
        );
        let stdout: String = normalize_text(
            String::from_utf8_lossy(output.stdout.as_slice()).as_ref(),
            repo.as_path(),
            standin.root.path(),
        );
        assert_eq!(
            stdout,
            case["stdout"].as_str().expect("expected stdout is a string"),
            "{name} stdout"
        );
        let actual_stderr: String = normalize_text(
            String::from_utf8_lossy(output.stderr.as_slice()).as_ref(),
            repo.as_path(),
            standin.root.path(),
        );
        let expected_inherited: &str = case["stderr"]
            .as_str()
            .expect("expected stderr is a string");
        let expected_stderr: String = match case.get("error") {
            Some(error) => {
                let error_name: &str = error["name"]
                    .as_str()
                    .expect("error name is a string");
                let message: &str = error["message"]
                    .as_str()
                    .expect("error message is a string");
                format!("{expected_inherited}{error_name}: {message}\n")
            }
            None => expected_inherited.to_owned(),
        };
        assert_eq!(actual_stderr, expected_stderr, "{name} stderr");
        assert_eq!(
            standin.read_calls(),
            fixture_calls(&case["calls"]),
            "{name} calls"
        );
        if let Some(expected_json) = case.get("evidenceResultJson") {
            let actual_json: String = evidence_result_json(
                standin.cwd.as_path(),
                repo.as_path(),
            )
            .expect("evidence result.json exists");
            assert_eq!(
                actual_json,
                expected_json
                    .as_str()
                    .expect("evidence JSON is a string"),
                "{name} evidence result.json"
            );
        }
    }
}

pub fn captured_build_test_image_cases_match() {
    return run_case(
        "cases/build-test-image.json",
        env!("CARGO_BIN_EXE_build_test_image"),
    );
}

pub fn captured_download_control_cases_match() {
    return run_case(
        "cases/download-control.json",
        env!("CARGO_BIN_EXE_base_image_command_download_control"),
    );
}
