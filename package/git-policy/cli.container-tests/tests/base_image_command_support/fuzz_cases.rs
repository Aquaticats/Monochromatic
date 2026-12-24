//! Replays the captured fuzz base image cases against the Rust function.

use crate::base_image_command_support::fixtures::{
    case_name,
    cases_of,
    fixture_calls,
};
use crate::base_image_command_support::normalization::{
    normalize_text,
    normalize_value,
};
use crate::base_image_command_support::results::{
    error_value,
    ok_value,
};
use crate::base_image_command_support::standin::Standin;
use git_policy_cli_container_tests::base_image_command_fuzz::{
    BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS,
    BASE_IMAGE_PULL_DEADLINE_MILLISECONDS,
    FuzzBaseImageDeadlines,
    FuzzBaseImageInput,
    fuzz_base_image_with,
};
use git_policy_cli_container_tests::base_image_command_resolver::{
    BaseImageKind,
    BaseImageResolution,
};
use git_policy_cli_container_tests::container_image_base_image_constants::CACHYOS_IMAGE_V4;
use serde_json::Value;
use std::path::PathBuf;
use std::time::Duration;

fn has_holds(value: &Value) -> bool {
    match value {
        Value::Object(map) => {
            if map.get("holds").and_then(Value::as_bool) == Some(true) {
                return true;
            }
            return map.values().any(has_holds);
        }
        Value::Array(items) => return items.iter().any(has_holds),
        _ => return false,
    }
}

// What: `deadlines_for` gives the short deadline to the step the case holds, and to no other.
// Why:  A step that is meant to answer keeps the real deadline, so a machine that is busy for a tenth of a
//       second does not end it: that failed this case in the gate of 2026-12-23.
//
// In TS you'd write (pseudocode):
// ```ts
// const pull = holds(config.pull) ? 100 : measured.pull;
// ```
fn deadlines_for(config: &Value) -> FuzzBaseImageDeadlines {
    let mut deadlines: FuzzBaseImageDeadlines = FuzzBaseImageDeadlines::measured();
    if has_holds(&config["pull"]) {
        deadlines.pull = Duration::from_millis(100);
    }
    if has_holds(&config["inspect"]) {
        deadlines.inspect = Duration::from_millis(100);
    }
    return deadlines;
}

pub fn captured_fuzz_base_image_cases_match() {
    let repo: PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root")
        .to_path_buf();
    assert_eq!(
        BASE_IMAGE_PULL_DEADLINE_MILLISECONDS,
        120_000,
        "captured pull deadline"
    );
    assert_eq!(
        BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS,
        60_000,
        "captured inspect deadline"
    );
    for case in cases_of("cases/fuzz-base-image.json") {
        let name: String = case_name(&case);
        let standin = Standin::new(&case["config"]);
        let environment = standin.environment();
        let image_name: &str = case["args"][0]["imageName"]
            .as_str()
            .expect("image name is a string");
        let deadlines: FuzzBaseImageDeadlines = deadlines_for(&case["config"]);
        let input = FuzzBaseImageInput {
            image_name,
            environment: Some(&environment),
        };
        let mut resolver = |_name: &str| {
            return Ok(BaseImageResolution {
                image: CACHYOS_IMAGE_V4.to_owned(),
                kind: BaseImageKind::CachyosV4,
                reason: String::from("the loader reports x86-64-v4 (supported, searched)"),
            });
        };
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let result = fuzz_base_image_with(
            &input,
            &deadlines,
            &mut resolver,
            &mut stdout,
            &mut stderr,
        );
        let actual_result: Value = match result {
            Ok(base) => {
                let value: Value = serde_json::to_value(&base)
                    .expect("FuzzBaseImage serializes");
                ok_value(value)
            }
            Err(error) => error_value(&error),
        };
        let normalized_result: Value = normalize_value(
            &actual_result,
            repo.as_path(),
            standin.root.path(),
        );
        assert_eq!(normalized_result, case["result"], "{name} result");
        let actual_stdout: String = normalize_text(
            String::from_utf8_lossy(stdout.as_slice()).as_ref(),
            repo.as_path(),
            standin.root.path(),
        );
        assert_eq!(
            actual_stdout,
            case["stdout"].as_str().expect("stdout is a string"),
            "{name} stdout"
        );
        let actual_stderr: String = normalize_text(
            String::from_utf8_lossy(stderr.as_slice()).as_ref(),
            repo.as_path(),
            standin.root.path(),
        );
        assert_eq!(
            actual_stderr,
            case["stderr"].as_str().expect("stderr is a string"),
            "{name} stderr"
        );
        assert_eq!(
            standin.read_calls(),
            fixture_calls(&case["calls"]),
            "{name} calls"
        );
    }
}
