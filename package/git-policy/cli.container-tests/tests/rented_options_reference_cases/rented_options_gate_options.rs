//! What:
//!  Replays the exported configuration constants and gate command-line fixture cases.
//! Why:
//!  These cases lock option acceptance,
//!  every refusal sentence and the shared configuration values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // native-rented-gate-options.unit.test.ts plus the configuration constants check;
//! ```

/// What:
///  `serde_json::Value` holds one parsed fixture case's input and expected outcome.
/// Why:
///  the corpus is JSON and comparisons read named fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Value } from 'serde_json';
/// ```
use serde_json::Value;

/// What:
///  the shared fixture readers and assertion helpers.
/// Why:
///  this module compares strings,
///  lists and numbers through one set of rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { assert_number, assert_text, input_string_list, input_text } from './support.rs';
/// ```
use super::support::{
    assert_number,
    input_string_list,
    input_text,
};

/// What:
///  the option parser,
///  step type and verdict type.
/// Why:
///  the gate-options operation group runs these functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { RentedGateStep, WordVerdict, gateNameVerdict, gatePrefixVerdict, rentedGateOptionsOf } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_command_line::{
    DEFAULT_CHECKS_DEADLINE_SECONDS,
    RentedGateStep,
    WordVerdict,
    gate_name_verdict,
    gate_prefix_verdict,
    rented_gate_options_of,
};

/// What:
///  the machine sizing and image constants the configuration case reads.
/// Why:
///  the configuration case checks all exported configuration values together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { RENTED_GATE_DEFAULT_OVH_FLAVOR, ... } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_machine_image::{
    RENTED_GATE_GCLOUD_GUEST_IMAGE,
    RENTED_GATE_GUEST_IMAGE,
};
use git_policy_cli_container_tests::rented_options_machine_size::{
    RENTED_GATE_BEAM_VCPUS,
    RENTED_GATE_DEFAULT_OVH_FLAVOR,
    RENTED_GATE_GCLOUD_MEMORY_GIB,
    RENTED_GATE_GCLOUD_VCPUS,
    RENTED_GATE_MEMORY_GIB,
    RENTED_GATE_VCPUS,
};

/// What:
///  the exported summary and control constants the configuration case reads.
/// Why:
///  the configuration case checks all exported configuration values together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { REPORTED_STAGE_NAMES, CONTROL_NOT_RUN_MARK, PID_NAMESPACE_CONTROL_COUNT } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_summary::{
    CONTROL_NOT_RUN_MARK,
    PID_NAMESPACE_CONTROL_COUNT,
    REPORTED_STAGE_NAMES,
};

/// What:
///  `assert_word_verdict` compares a name or prefix verdict with its fixture outcome.
/// Why:
///  allowed is a kind value and refused carries the exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(verdict).toEqual(expected);
/// ```
fn assert_word_verdict(
    verdict: WordVerdict,
    expected: &Value,
    id: &str,
) {
    match verdict {
        WordVerdict::Allowed => {
            assert_eq!(
                expected["kind"].as_str(),
                Some("allowed"),
                "case {id}"
            );
        }
        WordVerdict::Refused {
            problem,
        } => {
            assert_eq!(
                expected["kind"].as_str(),
                Some("refused"),
                "case {id}"
            );
            assert_eq!(
                problem,
                expected["problem"]
                    .as_str()
                    .expect("refused verdict problem"),
                "case {id}"
            );
        }
    }
}

/// What:
///  `replay_configuration` checks the exported configuration constants against the captured values.
/// Why:
///  the configuration case locks steps,
///  defaults,
///  sizing floors,
///  image names and stage order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(configuration).toEqual(expected);
/// ```
fn replay_configuration(expected: &Value) {
    let id: &str = "configuration/exported-constants";
    let steps: Vec<String> = [
        RentedGateStep::Gate,
        RentedGateStep::Checks,
        RentedGateStep::Destroy,
    ]
    .into_iter()
    .map(|step| return step.as_str().to_string())
    .collect();
    assert_eq!(
        steps,
        super::support::value_strings(&expected["steps"]),
        "case {id}"
    );
    assert_eq!(
        RentedGateStep::Gate.as_str(),
        expected["defaultStep"].as_str().expect("default step"),
        "case {id}"
    );
    assert_number(
        DEFAULT_CHECKS_DEADLINE_SECONDS as f64,
        &expected["defaultChecksDeadlineSeconds"],
        id,
    );
    assert_eq!(
        RENTED_GATE_DEFAULT_OVH_FLAVOR,
        expected["defaultOvhFlavor"].as_str().expect("default flavor"),
        "case {id}"
    );
    assert_number(f64::from(RENTED_GATE_VCPUS), &expected["vcpus"], id);
    assert_number(f64::from(RENTED_GATE_BEAM_VCPUS), &expected["beamVcpus"], id);
    assert_number(
        f64::from(RENTED_GATE_GCLOUD_VCPUS),
        &expected["gcloudVcpus"],
        id,
    );
    assert_number(
        f64::from(RENTED_GATE_MEMORY_GIB),
        &expected["memoryGib"],
        id,
    );
    assert_number(
        f64::from(RENTED_GATE_GCLOUD_MEMORY_GIB),
        &expected["gcloudMemoryGib"],
        id,
    );
    assert_eq!(
        RENTED_GATE_GUEST_IMAGE,
        expected["guestImage"].as_str().expect("guest image"),
        "case {id}"
    );
    assert_eq!(
        RENTED_GATE_GCLOUD_GUEST_IMAGE,
        expected["gcloudGuestImage"].as_str().expect("gcloud image"),
        "case {id}"
    );
    let stage_names: Vec<String> = REPORTED_STAGE_NAMES
        .iter()
        .map(|name| return (*name).to_string())
        .collect();
    assert_eq!(
        stage_names,
        super::support::value_strings(&expected["reportedStageNames"]),
        "case {id}"
    );
    assert_eq!(
        CONTROL_NOT_RUN_MARK,
        expected["controlNotRunMark"].as_str().expect("control mark"),
        "case {id}"
    );
    assert_number(
        PID_NAMESPACE_CONTROL_COUNT as f64,
        &expected["pidNamespaceControlCount"],
        id,
    );
}

/// What:
///  `replay_options` runs one `rentedGateOptionsOf` case and compares success or error.
/// Why:
///  accepted lines compare every option field and rejected lines compare class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { const value = rentedGateOptionsOf({ argv }); expect(value).toEqual(expected.value); } catch (error) { expect(error.name).toBe(expected.name); expect(error.message).toBe(expected.message); }
/// ```
fn replay_options(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let argv: Vec<String> = input_string_list(input, "argv");
    match rented_gate_options_of(&argv) {
        Ok(options) => {
            assert_eq!(expected["kind"].as_str(), Some("ok"), "case {id}");
            let value: &Value = &expected["value"];
            assert_eq!(
                options.step.as_str(),
                input_text(value, "step"),
                "case {id}"
            );
            assert_eq!(options.name, input_text(value, "name"), "case {id}");
            match (&options.flavor, value.get("flavor")) {
                (Some(actual), Some(wanted)) => {
                    assert_eq!(
                        actual,
                        wanted.as_str().expect("flavor string"),
                        "case {id}"
                    );
                }
                (None, None) => {}
                (actual, wanted) => {
                    panic!("case {id}: flavor was {actual:?}, expected {wanted:?}");
                }
            }
            assert_number(
                options.checks_deadline_seconds,
                &value["checksDeadlineSeconds"],
                id,
            );
        }
        Err(error) => {
            assert_eq!(expected["kind"].as_str(), Some("error"), "case {id}");
            assert_eq!(error.name(), input_text(expected, "name"), "case {id}");
            assert_eq!(
                error.message(),
                input_text(expected, "message"),
                "case {id}"
            );
            assert_eq!(
                error.to_string(),
                input_text(expected, "message"),
                "case {id}"
            );
        }
    }
}

/// What:
///  `replay` handles one case from the configuration and gate-options groups.
/// Why:
///  the main replay loop delegates by operation name and learns whether this module handled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (operation === 'configuration') { replayConfiguration(expected); return true; }
/// ```
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "configuration" => {
            replay_configuration(expected);
            return true;
        }
        "rentedGateOptionsOf" => {
            replay_options(input, expected, id);
            return true;
        }
        "gateNameVerdict" => {
            assert_word_verdict(
                gate_name_verdict(input_text(input, "name"), input_text(input, "prefix")),
                expected,
                id,
            );
            return true;
        }
        "gatePrefixVerdict" => {
            assert_word_verdict(
                gate_prefix_verdict(input_text(input, "prefix")),
                expected,
                id,
            );
            return true;
        }
        _other => {
            return false;
        }
    }
}
