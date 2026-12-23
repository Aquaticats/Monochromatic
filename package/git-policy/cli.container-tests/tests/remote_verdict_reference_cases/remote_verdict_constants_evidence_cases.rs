//! Replay of the constants and evidence fixture groups.

use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
use git_policy_cli_container_tests::guest_options_bounds::{
    FOLDER_MODE,
    HOST_COMMAND_TIMEOUT_MS,
};
use git_policy_cli_container_tests::remote_verdict_evidence::{
    FLAVOR_VARIABLE,
    FAILED_GATE_TAIL_LINES,
    GateEvidenceTexts,
    evidence_lines_of,
    worktree_root,
};
use git_policy_cli_container_tests::remote_verdict_program::{
    GATE_SCRATCH_ROOT,
    crate_directory,
    default_log_dir_of,
};
use git_policy_cli_container_tests::remote_verdict_script_constants::{
    CHECK_END_MARK,
    CHECK_TASK_PACKAGE_PREFIX,
    CHECKS_ACTION_TIMEOUT_MS,
    DEFAULT_GATE_IMAGE_TAG,
    GATE_ACTION_TIMEOUT_MS,
    GATE_IMAGE_TAG_VARIABLE,
    GATE_SNAPSHOT_ARCHIVE,
    NATIVE_TEST_IMAGE_REPOSITORY,
    RENTED_GATE_CHECKS_LOG,
    RENTED_GATE_CHECK_TASKS,
    RENTED_GATE_LOG,
    RENTED_GATE_SAMPLES_FILE,
    RENTED_GATE_TIMELINE,
    RENTED_MACHINE_ROOT,
};
use git_policy_cli_container_tests::remote_verdict_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS;
use serde_json::Value;

use crate::remote_verdict_support::strings;

fn text(value: &Value, key: &str) -> String {
    return value[key].as_str().expect("string field").to_string();
}

fn replay_constants(expected: &Value) {
    assert_eq!(expected["flavorVariable"].as_str(), Some(FLAVOR_VARIABLE));
    assert_eq!(
        expected["failedGateTailLines"].as_i64(),
        Some(FAILED_GATE_TAIL_LINES)
    );
    let root: std::path::PathBuf = repository_root();
    let root_text: String = root.to_string_lossy().into_owned();
    let worktree: String = worktree_root()
        .to_string_lossy()
        .replace(root_text.as_str(), "<root>");
    assert_eq!(expected["worktreeRoot"].as_str(), Some(worktree.as_str()));
    let log_dir: String = default_log_dir_of(crate_directory().as_path())
        .replace(root_text.as_str(), "<root>");
    assert_eq!(expected["defaultLogDir"].as_str(), Some(log_dir.as_str()));
    assert_eq!(
        expected["rentedMachineRoot"].as_str(),
        Some(RENTED_MACHINE_ROOT)
    );
    assert_eq!(
        expected["gateScratchRoot"].as_str(),
        Some(GATE_SCRATCH_ROOT)
    );
    assert_eq!(expected["gateLog"].as_str(), Some(RENTED_GATE_LOG));
    assert_eq!(
        expected["gateChecksLog"].as_str(),
        Some(RENTED_GATE_CHECKS_LOG)
    );
    assert_eq!(
        expected["gateTimeline"].as_str(),
        Some(RENTED_GATE_TIMELINE)
    );
    assert_eq!(
        expected["gateSamplesFile"].as_str(),
        Some(RENTED_GATE_SAMPLES_FILE)
    );
    assert_eq!(
        expected["gateSnapshotArchive"].as_str(),
        Some(GATE_SNAPSHOT_ARCHIVE)
    );
    assert_eq!(
        expected["checkEndMark"].as_str(),
        Some(CHECK_END_MARK)
    );
    assert_eq!(
        strings(&expected["rentedGateCheckTasks"]),
        RENTED_GATE_CHECK_TASKS
    );
    assert_eq!(
        expected["checkTaskPackagePrefix"].as_str(),
        Some(CHECK_TASK_PACKAGE_PREFIX)
    );
    assert_eq!(
        expected["gateActionTimeoutMs"].as_i64(),
        Some(GATE_ACTION_TIMEOUT_MS)
    );
    assert_eq!(
        expected["checksActionTimeoutMs"].as_i64(),
        Some(CHECKS_ACTION_TIMEOUT_MS)
    );
    assert_eq!(
        expected["stepDeadlineMilliseconds"].as_i64(),
        Some(RENTED_GATE_STEP_DEADLINE_MILLISECONDS)
    );
    assert_eq!(
        expected["gateImageTagVariable"].as_str(),
        Some(GATE_IMAGE_TAG_VARIABLE)
    );
    assert_eq!(
        expected["defaultGateImageTag"].as_str(),
        Some(DEFAULT_GATE_IMAGE_TAG)
    );
    assert_eq!(
        expected["nativeTestImageRepository"].as_str(),
        Some(NATIVE_TEST_IMAGE_REPOSITORY)
    );
    assert_eq!(
        expected["hostCommandTimeoutMs"].as_i64(),
        Some(HOST_COMMAND_TIMEOUT_MS)
    );
    assert_eq!(
        expected["folderMode"].as_u64(),
        Some(u64::from(FOLDER_MODE))
    );
}

fn replay_evidence(input: &Value, expected: &Value) {
    let checks_text: String = text(input, "checksText");
    let gate_value: Option<&Value> = input.get("gate");
    let gate: Option<GateEvidenceTexts> = gate_value.map(|value| {
        return GateEvidenceTexts {
            log: text(value, "log"),
            samples: text(value, "samples"),
            timeline: text(value, "timeline"),
        };
    });
    let actual: Vec<String> = evidence_lines_of(checks_text.as_str(), gate.as_ref());
    assert_eq!(actual, strings(&expected["value"]));
}

/// Replay one constants or evidence case,
/// answering whether it was handled.
pub fn replay(
    group: &str,
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    match group {
        "constants" => {
            assert_eq!(operation, "constants");
            replay_constants(expected);
            return true;
        }
        "evidence" => {
            assert_eq!(operation, "evidenceLinesOf");
            replay_evidence(input, expected);
            return true;
        }
        _other => return false,
    }
}
