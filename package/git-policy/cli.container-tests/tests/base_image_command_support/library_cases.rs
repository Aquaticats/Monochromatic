//! Replays the captured base image library cases against the Rust functions.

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
use git_policy_cli_container_tests::base_image_command::{
    EnsureBaseInput,
    PulledCachyos,
    ensure_end_to_end_base_writing,
    ensure_test_base_writing,
    local_image_ids,
    pull_cachyos_latest_writing,
};
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;
use serde_json::Value;
use std::path::PathBuf;

fn limits_from_json(value: &Value) -> ContainerLimits {
    return ContainerLimits {
        memory: value["memory"]
            .as_str()
            .expect("memory is a string")
            .to_owned(),
        cpus: value["cpus"].as_f64().expect("cpus is a number"),
        pids_limit: value["pidsLimit"]
            .as_u64()
            .expect("pids limit is a number"),
    };
}

fn source_from_json(value: Option<&Value>) -> Option<PulledCachyos> {
    let source = value?;
    return Some(PulledCachyos {
        cachyos_image: source["cachyosImage"]
            .as_str()
            .expect("source image is a string")
            .to_owned(),
        cachyos_image_id: source["cachyosImageId"]
            .as_str()
            .expect("source ID is a string")
            .to_owned(),
    });
}

fn run_ensure(
    case: &Value,
    environment: &std::collections::BTreeMap<String, String>,
    stderr: &mut Vec<u8>,
    end_to_end: bool,
) -> Value {
    let limits: ContainerLimits = limits_from_json(&case["args"][0]["limits"]);
    let source: Option<PulledCachyos> = source_from_json(case["args"][0].get("source"));
    let input = EnsureBaseInput {
        limits: &limits,
        source: source.as_ref(),
        environment: Some(environment),
    };
    let result = if end_to_end {
        ensure_end_to_end_base_writing(&input, stderr)
    } else {
        ensure_test_base_writing(&input, stderr)
    };
    return match result {
        Ok(base) => {
            let value: Value = serde_json::to_value(&base).expect("TestBase serializes");
            ok_value(value)
        }
        Err(error) => error_value(&error),
    };
}

pub fn captured_base_image_cases_match() {
    let repo: PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repository root")
        .to_path_buf();
    for case in cases_of("cases/base-image.json") {
        let name: String = case_name(&case);
        let standin = Standin::new(&case["config"]);
        let environment = standin.environment();
        let mut stderr: Vec<u8> = Vec::new();
        let function_name: &str = case["fn"].as_str().expect("function name is a string");
        let actual_result: Value = match function_name {
            "ensureTestBase" => {
                run_ensure(&case, &environment, &mut stderr, false)
            }
            "ensureEndToEndBase" => {
                run_ensure(&case, &environment, &mut stderr, true)
            }
            "pullCachyosLatest" => {
                match pull_cachyos_latest_writing(Some(&environment), &mut stderr) {
                    Ok(pulled) => {
                        let value: Value = serde_json::to_value(&pulled)
                            .expect("PulledCachyos serializes");
                        ok_value(value)
                    }
                    Err(error) => error_value(&error),
                }
            }
            "localImageIds" => {
                let image: &str = case["args"][0]
                    .as_str()
                    .expect("image argument is a string");
                match local_image_ids(image, Some(&environment)) {
                    Ok(ids) => {
                        let value: Value = serde_json::to_value(&ids)
                            .expect("ID list serializes");
                        ok_value(value)
                    }
                    Err(error) => error_value(&error),
                }
            }
            other => panic!("unknown fixture function {other}"),
        };
        let normalized_result: Value = normalize_value(
            &actual_result,
            repo.as_path(),
            standin.root.path(),
        );
        assert_eq!(normalized_result, case["result"], "{name} result");
        assert_eq!(
            standin.read_calls(),
            fixture_calls(&case["calls"]),
            "{name} calls"
        );
        let actual_stdout: String = String::new();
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
        let expected_stderr: &str = case["stderr"]
            .as_str()
            .expect("stderr is a string");
        if name == "ensure-test-base-refuses-failed-build" {
            assert_eq!(actual_stderr, "", "{name} captured stderr buffer");
            assert_eq!(
                expected_stderr, "build failed\n",
                "{name} inherited child stderr is checked by the CLI case"
            );
        } else {
            assert_eq!(actual_stderr, expected_stderr, "{name} stderr");
        }
    }
}
