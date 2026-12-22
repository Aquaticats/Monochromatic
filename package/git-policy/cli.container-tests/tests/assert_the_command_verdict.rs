//! What:
//!  Controls for the command verdict of the Git wrapper's gate checks and gate proof.
//! Why:
//!  Four captured TypeScript cases need a Rust control of their own:
//!  a check that stops itself
//!  after its deadline,
//!  disk-weight records built by the shared runner on hosts with and without
//!  io.weight,
//!  a verdict command asked for no tail lines,
//!  and the configured default tail of a
//!  long log.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-checks.unit.test.ts:210
//! // package/git-policy/cli/bin/native-gate-proof.unit.test.ts:465
//! // package/git-policy/cli/bin/native-gate-verdict.unit.test.ts:500 and:575
//! ```

/// Import JSON values for fixture records and container limit lists.
use serde_json::Value;
/// Import ordered maps for the injected empty disk-weight environment.
use std::collections::BTreeMap;
/// Import borrowed paths for writing the generated default-tail log.
use std::path::Path;

/// Import the lowest disk weight so the other-weight case derives from the shared constant.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::LOWEST_DISK_WEIGHT;
/// Import the shared disk-weight argument builder with its injected host options.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::{
    DiskWeightOptions,
    disk_weight_arguments,
};
/// Import the shared container limit record and started-container argument builder.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    run_limit_arguments,
};

/// Import the gate's own container limits for the generated records.
use git_policy_cli_container_tests::container_image_gate_limits::gate_container_limits;
/// Import the wall clock check options and result types the delayed rejection uses.
use git_policy_cli_container_tests::gate_checks_pair::{
    GateChecksOptions,
    run_gate_checks,
};
/// Import the proof operations the disk-weight records are replayed through.
use git_policy_cli_container_tests::gate_proof::{
    ExecutionLimits,
    container_limits_of,
    passing_gate_evidence,
};
/// Import the configured no-verdict tail length the long-log case derives from.
use git_policy_cli_container_tests::gate_verdict_constants::NO_VERDICT_TAIL_LINES;

/// Share fixture,
/// scratch and process helpers with this suite only.
#[path = "assert_the_command_verdict_support/mod.rs"]
mod support;

/// Read the timing and expected message of the captured delayed-rejection case.
fn delayed_rejection_fixture() -> Value {
    return support::read_fixture("gate-checks-delayed-rejection.json");
}

/// Prove a check rejecting after its deadline but before the grace is quoted as its own error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runGateChecks({ deadlineMilliseconds: 300, stopGraceMilliseconds: 200, clippyRun: async () => { await wait(400); throw new Error(message); } });
/// ```
#[tokio::test]
async fn delayed_rejection_past_the_deadline_quotes_its_own_error_without_boundary_refusal() {
    let fixture: Value = delayed_rejection_fixture();
    let timing: &Value = &fixture["timing"];
    let deadline_milliseconds: u64 = timing["deadlineMilliseconds"]
        .as_u64()
        .expect("deadline is a whole number");
    let stop_grace_milliseconds: u64 = timing["stopGraceMilliseconds"]
        .as_u64()
        .expect("stop grace is a whole number");
    let reject_after_milliseconds: u64 = timing["rejectAtMilliseconds"]
        .as_u64()
        .expect("rejection delay is a whole number");
    let check_message: &str = fixture["checkMessage"]
        .as_str()
        .expect("check message is text");
    let layers = support::DelayedRejectionLayers {
        reject_after_milliseconds,
        message: check_message.to_string(),
    };
    let options = GateChecksOptions {
        deadline_milliseconds,
        stop_grace_milliseconds,
    };
    let mut printed: Vec<String> = Vec::new();
    let mut print = |line: &str| {
        printed.push(line.to_string());
    };
    let result = run_gate_checks(&layers, options, &mut print).await;
    let error = match result {
        Ok(()) => panic!("the delayed rejection must fail the gate checks"),
        Err(refusal) => refusal,
    };
    let captured: &Value = &fixture["capturedResult"];
    assert_eq!(
        error.name(),
        captured["errorName"].as_str().expect("captured error name"),
        "the refusal carries the verification error class name"
    );
    assert_eq!(
        error.message(),
        captured["message"].as_str().expect("captured message"),
        "the refusal quotes the check's own message"
    );
    assert!(
        error.message().contains(check_message),
        "the check's own message appears in the refusal: {}",
        error.message()
    );
    let boundary_fragment: &str = captured["boundaryRefusalFragment"]
        .as_str()
        .expect("boundary refusal fragment is text");
    assert!(
        !error.message().contains(boundary_fragment),
        "the gate's boundary refusal must not replace the check's own message: {}",
        error.message()
    );
    assert!(
        printed.is_empty(),
        "no Clippy pass line is printed on failure"
    );
}

/// Collect every disagreement of one injected disk-weight host state before asserting.
fn disk_weight_state_failures(state: &Value) -> Vec<String> {
    let mut failures: Vec<String> = Vec::new();
    let state_name: &str = state["name"].as_str().expect("state name is text");
    let writes_weight_arguments: bool = state["writesWeightArguments"]
        .as_bool()
        .expect("writesWeightArguments is a boolean");
    let rootful: bool = state["rootful"].as_bool().expect("rootful is a boolean");
    let scratch = support::scratch_dir("disk-weight-state");
    let cgroup_root = scratch.path().join("cgroup");
    support::materialize_files(cgroup_root.as_path(), &state["files"]);
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut note_sink: Vec<u8> = Vec::new();
    let mut options = DiskWeightOptions {
        environment: Some(&environment),
        control_group_root: Some(cgroup_root.as_path()),
        user_id: None,
        rootful: Some(rootful),
        stderr: Some(&mut note_sink),
    };
    let gate_container: ContainerLimits = gate_container_limits();
    let limit_arguments: Vec<String> = run_limit_arguments(&gate_container, true, &mut options);
    let weight_arguments: Vec<String> = disk_weight_arguments(&mut options);
    if weight_arguments.is_empty() == writes_weight_arguments {
        failures.push(format!(
            "state {state_name}: runner wrote {weight_arguments:?}, expected writesWeightArguments {writes_weight_arguments}"
        ));
    }
    let mut full: Vec<String> = vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
    ];
    full.extend(limit_arguments);
    let before_weight: Vec<String> = full
        .iter()
        .filter(|argument| {
            return !weight_arguments.contains(argument);
        })
        .cloned()
        .collect();
    if full.len() - before_weight.len() != weight_arguments.len() {
        failures.push(format!(
            "state {state_name}: full record lost {} weight arguments, runner wrote {}",
            full.len() - before_weight.len(),
            weight_arguments.len()
        ));
    }
    let other_weight_argument: String = format!("--blkio-weight={}", LOWEST_DISK_WEIGHT + 1);
    let other_weight: Vec<String> = before_weight
        .iter()
        .cloned()
        .chain(std::iter::once(other_weight_argument))
        .collect();
    let image: String = "a".repeat(64);
    let campaign = ExecutionLimits {
        memory: gate_container.memory.clone(),
        pids_limit: gate_container.pids_limit,
    };
    let cases: [(&str, &Vec<String>, bool); 3] = [
        ("full", &full, true),
        ("before-weight", &before_weight, true),
        ("other-weight", &other_weight, false),
    ];
    for (case_name, limits, expected_accepted) in cases {
        let limit_values: Vec<Value> = limits
            .iter()
            .map(|argument| {
                return Value::String(argument.clone());
            })
            .collect();
        let limits_value: Value = Value::Array(limit_values);
        let reader_accepted: bool = container_limits_of(&limits_value).is_some();
        if reader_accepted != expected_accepted {
            failures.push(format!(
                "state {state_name} case {case_name}: container_limits_of accepted={reader_accepted}, expected={expected_accepted} for {limits:?}"
            ));
        }
        let evidence_scratch = support::scratch_dir("disk-weight-evidence");
        let evidence_root = evidence_scratch.path();
        support::write_gate_evidence(
            evidence_root,
            "native-run",
            image.as_str(),
            limits.as_slice(),
        );
        let proved = match passing_gate_evidence(evidence_root, image.as_str(), &campaign) {
            Ok(value) => value,
            Err(error) => {
                failures.push(format!(
                    "state {state_name} case {case_name}: passing_gate_evidence refused: {error}"
                ));
                continue;
            }
        };
        if proved.is_some() != expected_accepted {
            failures.push(format!(
                "state {state_name} case {case_name}: passing_gate_evidence proved={}, expected={expected_accepted} for {limits:?}",
                proved.is_some()
            ));
        }
    }
    return failures;
}

/// Run the disk-weight records for the host state named by one fixture entry.
fn assert_disk_weight_host_state(state_name: &str) {
    let fixture: Value = support::read_fixture("disk-weight-hosts.json");
    let states: &Vec<Value> = fixture["states"]
        .as_array()
        .expect("states is a JSON array");
    let state: &Value = states
        .iter()
        .find(|candidate| {
            return candidate["name"].as_str() == Some(state_name);
        })
        .expect("named host state exists");
    let failures: Vec<String> = disk_weight_state_failures(state);
    assert!(
        failures.is_empty(),
        "disk-weight host state {state_name} disagreements:\n{}",
        failures.join("\n")
    );
}

/// Prove records whose disk-weight arguments the shared runner writes are accepted on a host with io.weight.
#[test]
fn runner_disk_weight_arguments_define_accepted_records_on_a_host_with_io_weight() {
    assert_disk_weight_host_state("with-io-weight");
}

/// Prove records whose disk-weight arguments the shared runner writes are accepted on a host without io.weight.
#[test]
fn runner_disk_weight_arguments_define_accepted_records_on_a_host_without_io_weight() {
    assert_disk_weight_host_state("without-io-weight");
}

/// Prove the verdict command prints no log tail when the caller asks for zero tail lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const printed = await verdict({ args: ['--tail-lines', '0', logPath, '0'] });
/// expect(printed.status).toBe(1); expect(printed.stdout).not.toContain('third line');
/// ```
#[test]
fn verdict_cli_prints_no_tail_when_tail_lines_is_zero() {
    let fixture: Value = support::read_fixture("verdict-cli-tail-zero.json");
    let input: &Value = &fixture["input"];
    let scratch = support::scratch_dir("verdict-tail-zero");
    support::materialize_files(scratch.path(), &input["files"]);
    let log_path: String = support::absolute_path(
        scratch.path(),
        input["logPath"].as_str().expect("logPath is text"),
    );
    let arguments: Vec<String> = support::expand_log_argument(&input["args"], log_path.as_str());
    let output = support::run_verdict_cli(scratch.path(), arguments.as_slice());
    let expected: &Value = &fixture["expected"];
    let expected_status: i64 = expected["status"].as_i64().expect("status is a number");
    assert_eq!(
        output.status.code().map(i64::from),
        Some(expected_status),
        "tail-lines zero exits with the refusal status"
    );
    let stdout: String = support::normalize_root(
        String::from_utf8_lossy(output.stdout.as_slice()).as_ref(),
        scratch.path(),
    );
    assert_eq!(
        stdout,
        expected["stdout"]
            .as_str()
            .expect("expected stdout is text"),
        "stdout carries the refusal and checks lines with no tail"
    );
    assert!(
        !stdout.contains("third line"),
        "no log line is printed when zero tail lines are requested: {stdout}"
    );
    let stderr: String = support::normalize_root(
        String::from_utf8_lossy(output.stderr.as_slice()).as_ref(),
        scratch.path(),
    );
    assert_eq!(
        stderr,
        expected["stderr"]
            .as_str()
            .expect("expected stderr is text"),
        "stderr stays empty"
    );
}

/// Prove the verdict command prints the configured default tail,
/// cutting earlier lines off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = Array.from({ length: noVerdictTailLines + 5 }, (_, i) => `line ${i + 1}`).join('\n');
/// const printed = await verdict({ args: [logPath, '0'] });
/// expect(printed.stdout).toContain(`line ${noVerdictTailLines + 5}`);
/// expect(printed.stdout).not.toContain('line 1\n');
/// ```
#[test]
fn verdict_cli_prints_the_configured_default_tail_when_the_log_is_longer() {
    let fixture: Value = support::read_fixture("verdict-cli-default-tail.json");
    let lines_beyond_default: usize = fixture["linesBeyondDefaultTail"]
        .as_u64()
        .expect("linesBeyondDefaultTail is a whole number")
        as usize;
    let line_label_prefix: &str = fixture["lineLabelPrefix"]
        .as_str()
        .expect("lineLabelPrefix is text");
    let total_lines: usize = NO_VERDICT_TAIL_LINES + lines_beyond_default;
    let mut log_lines: Vec<String> = Vec::new();
    for index in 1..=total_lines {
        log_lines.push(format!("{line_label_prefix}{index}"));
    }
    let log_text: String = format!("{}\n", log_lines.join("\n"));
    let scratch = support::scratch_dir("verdict-default-tail");
    let log_path: String = support::absolute_path(
        scratch.path(),
        fixture["logPath"].as_str().expect("logPath is text"),
    );
    support::write_file(Path::new(log_path.as_str()), log_text.as_str());
    let arguments: Vec<String> = support::expand_log_argument(&fixture["args"], log_path.as_str());
    let output = support::run_verdict_cli(scratch.path(), arguments.as_slice());
    let expected_status: i64 = fixture["expectedStatus"]
        .as_i64()
        .expect("expected status is a number");
    assert_eq!(
        output.status.code().map(i64::from),
        Some(expected_status),
        "a no-verdict wait exits with the refusal status"
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        stderr,
        fixture["expectedStderr"]
            .as_str()
            .expect("expected stderr is text"),
        "stderr stays empty"
    );
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let printed_lines: Vec<&str> = stdout.lines().collect();
    let last_line: String = format!("{line_label_prefix}{total_lines}");
    let first_line: String = format!("{line_label_prefix}1");
    assert!(
        printed_lines.contains(&last_line.as_str()),
        "the last log line is printed: {stdout}"
    );
    assert!(
        !printed_lines.contains(&first_line.as_str()),
        "the first log line is cut off by the configured tail: {stdout}"
    );
    let mut expected_tail: Vec<String> = Vec::new();
    for index in (lines_beyond_default + 1)..=total_lines {
        expected_tail.push(format!("{line_label_prefix}{index}"));
    }
    let printed_tail: Vec<&str> = printed_lines
        .iter()
        .copied()
        .filter(|line| return line.starts_with(line_label_prefix))
        .collect();
    assert_eq!(
        printed_tail,
        expected_tail
            .iter()
            .map(String::as_str)
            .collect::<Vec<&str>>(),
        "exactly the configured last lines are printed"
    );
}
