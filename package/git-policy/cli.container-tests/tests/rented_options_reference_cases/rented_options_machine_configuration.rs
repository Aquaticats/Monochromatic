//! What:
//!  Replays the machine sizing,
//!  flavor and machine image fixture cases.
//! Why:
//!  These cases lock sizing floors,
//!  flavor inheritance and refusals,
//!  image words and printed lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // native-rented-gate-machine-size.ts and native-rented-gate-machine-image.ts terms;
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
/// // import { assert_number, assert_strings, assert_text, input_text } from './support.rs';
/// ```
use super::support::{
    assert_number,
    assert_strings,
    assert_text,
    input_text,
};

/// What:
///  `GuestBackendKind` is the typed backend kind for sizing and image calls.
/// Why:
///  the fixture records backend kinds as words and the port functions take the enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GuestBackendKind } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_guest_backend_kind::GuestBackendKind;

/// What:
///  the machine sizing functions and flavor verdict type.
/// Why:
///  the machine-size operations compare floors,
///  flavor choice and flavor refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GateFlavorVerdict, gateFlavorVerdict, ... } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_machine_size::{
    GateFlavorVerdict,
    gate_flavor_verdict,
    gate_machine_size_line_of,
    gate_machine_size_words,
    gate_machine_vcpus_of,
    ovh_flavor_in_effect,
};

/// What:
///  the machine image create-word and line functions.
/// Why:
///  the machine-image operations compare image words and printed lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gateMachineCreateWords, gateMachineImageLineOf, gateMachineKernelLineOf } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_machine_image::{
    gate_machine_create_words,
    gate_machine_image_line_of,
    gate_machine_kernel_line_of,
};

/// What:
///  `backend_from_input` reads the backend kind word from a case input.
/// Why:
///  every sizing and image input names its backend kind as a string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = GUEST_BACKENDS[input.kind];
/// ```
fn backend_from_input(input: &Value) -> GuestBackendKind {
    let name: &str = input_text(input, "kind");
    return GuestBackendKind::from_name(name)
        .unwrap_or_else(|| panic!("unknown backend kind {name}"));
}

/// What:
///  `replay_flavor_verdict` compares a flavor verdict with its fixture outcome.
/// Why:
///  refused carries the exact command a person types instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(verdict).toEqual(expected);
/// ```
fn replay_flavor_verdict(
    verdict: GateFlavorVerdict,
    expected: &Value,
    id: &str,
) {
    match verdict {
        GateFlavorVerdict::Allowed => {
            assert_eq!(
                expected["kind"].as_str(),
                Some("allowed"),
                "case {id}"
            );
        }
        GateFlavorVerdict::Refused {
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
                    .expect("refused flavor problem"),
                "case {id}"
            );
        }
    }
}

/// What:
///  `replay` handles one case from the machine-size and machine-image groups.
/// Why:
///  the main replay loop delegates by operation name and learns whether this module handled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (operation === 'gateMachineVcpusOf') { ... return true; }
/// ```
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "gateMachineVcpusOf" => {
            assert_number(
                f64::from(gate_machine_vcpus_of(backend_from_input(input))),
                &expected["value"],
                id,
            );
            return true;
        }
        "gateMachineSizeWords" => {
            assert_strings(
                &gate_machine_size_words(backend_from_input(input)),
                expected,
                id,
            );
            return true;
        }
        "gateMachineSizeLineOf" => {
            assert_text(
                &gate_machine_size_line_of(
                    backend_from_input(input),
                    input_text(input, "ovhFlavor"),
                ),
                expected,
                id,
            );
            return true;
        }
        "ovhFlavorInEffect" => {
            let flavor: Option<&str> = input.get("flavor").and_then(Value::as_str);
            let environment: Option<&str> = input
                .get("environmentFlavor")
                .and_then(Value::as_str);
            assert_text(
                &ovh_flavor_in_effect(flavor, environment),
                expected,
                id,
            );
            return true;
        }
        "gateFlavorVerdict" => {
            let flavor: Option<&str> = input.get("flavor").and_then(Value::as_str);
            replay_flavor_verdict(
                gate_flavor_verdict(backend_from_input(input), flavor),
                expected,
                id,
            );
            return true;
        }
        "gateMachineCreateWords" => {
            assert_strings(
                &gate_machine_create_words(backend_from_input(input)),
                expected,
                id,
            );
            return true;
        }
        "gateMachineImageLineOf" => {
            assert_text(
                &gate_machine_image_line_of(
                    backend_from_input(input),
                    input_text(input, "name"),
                ),
                expected,
                id,
            );
            return true;
        }
        "gateMachineKernelLineOf" => {
            assert_text(
                &gate_machine_kernel_line_of(input_text(input, "release")),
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

#[test]
fn google_cloud_asks_for_eight_processors_and_beam_four() {
    assert_eq!(gate_machine_vcpus_of(GuestBackendKind::Gcloud), 8);
    assert_eq!(gate_machine_vcpus_of(GuestBackendKind::Beam), 4);
    assert_eq!(
        gate_machine_size_words(GuestBackendKind::Gcloud),
        vec![
            String::from("--vcpus"),
            String::from("8"),
            String::from("--memory"),
            String::from("16"),
        ]
    );
    assert_eq!(
        gate_machine_size_words(GuestBackendKind::Beam),
        vec![
            String::from("--vcpus"),
            String::from("4"),
            String::from("--memory"),
            String::from("16"),
        ]
    );
}
