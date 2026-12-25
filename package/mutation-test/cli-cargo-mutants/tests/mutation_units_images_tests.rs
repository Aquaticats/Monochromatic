//! What:
//!  Replay and unit controls for unit image-tag preparation.
//! Why:
//!  The captured rows pin Podman calls,
//!  environment assignments,
//!  tag moves and the exact refusal sentences.

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/string_reader.rs"]
mod string_reader;
#[path = "mutation_units_support/plan_reader.rs"]
mod plan_reader;
#[path = "mutation_units_support/options_reader.rs"]
mod options_reader;
#[path = "mutation_units_support/mutation_error_assert.rs"]
mod mutation_error_assert;

use fixture_basics::{
    load_fixture,
    text_field,
};
use mutation_error_assert::assert_mutation_error;
use options_reader::options_of;
use plan_reader::plans_of;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::{
    CapturedResult,
    CommandCall,
    CommandRunner,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_images::{
    ensure_unit_images,
    is_content_addressed_id,
};
use serde_json::{
    Map,
    Value,
};

/// Inert Podman stand-in with an image registry and scripted tag failures.
struct ImageFakeRunner {
    /// Image reference to full ID.
    registry: BTreeMap<String, String>,
    /// Whether `podman tag` fails.
    fail_tag: bool,
    /// Optional image ID a tag lands on instead of its source.
    tag_lands_on: Option<String>,
    /// Calls received in order.
    calls: Vec<CommandCall>,
}

impl CommandRunner for ImageFakeRunner {
    fn run<'call>(
        &'call mut self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send + 'call>> {
        return Box::pin(async move {
            // What: Record every call before answering.
            // Why: The test compares call arguments and environments with the corpus.
            self.calls.push(call.clone());
            // What: Answer an image inspect from the fake registry.
            // Why: Missing references return Podman's status 125 and error text.
            if call.args.first().map(String::as_str) == Some("image")
                && call.args.get(1).map(String::as_str) == Some("inspect")
            {
                let reference = call
                    .args
                    .get(2)
                    .expect("inspect has a reference")
                    .clone();
                return match self.registry.get(reference.as_str()) {
                    Some(known) => Ok(CapturedResult {
                        status: 0,
                        signal: String::new(),
                        stdout: format!("{known}\n"),
                        stderr: String::new(),
                    }),
                    None => Ok(CapturedResult {
                        status: 125,
                        signal: String::new(),
                        stdout: String::new(),
                        stderr: format!("Error: {reference}: image not known\n"),
                    }),
                };
            }
            // What: Answer a tag call from the fake registry.
            // Why: A scripted failure or landing image exercises every refusal branch.
            if call.args.first().map(String::as_str) == Some("tag") {
                if self.fail_tag {
                    return Ok(CapturedResult {
                        status: 125,
                        signal: String::new(),
                        stdout: String::new(),
                        stderr: String::from("fake podman failure: tag\n"),
                    });
                }
                let source_operand = call
                    .args
                    .get(1)
                    .expect("tag has a source")
                    .clone();
                let by_reference: Option<String> =
                    self.registry.get(source_operand.as_str()).cloned();
                let source: Option<String> = match by_reference {
                    Some(value) => Some(value),
                    None => {
                        if self
                            .registry
                            .values()
                            .any(|value| return value == &source_operand)
                        {
                            Some(source_operand.clone())
                        } else {
                            None
                        }
                    }
                };
                return match source {
                    Some(value) => {
                        let target = call
                            .args
                            .get(2)
                            .expect("tag has a target")
                            .clone();
                        let landed: String = match self.tag_lands_on.clone() {
                            Some(override_id) => override_id,
                            None => value,
                        };
                        self.registry.insert(target, landed);
                        Ok(CapturedResult {
                            status: 0,
                            signal: String::new(),
                            stdout: String::new(),
                            stderr: String::new(),
                        })
                    }
                    None => Ok(CapturedResult {
                        status: 125,
                        signal: String::new(),
                        stdout: String::new(),
                        stderr: format!("Error: {source_operand}: image not known\n"),
                    }),
                };
            }
            return Err(MutationUnitsError::unexpected(
                "Error",
                format!("unexpected fake call {}", call.args.join(" ")),
            ));
        });
    }
}

/// Render a fake registry as a JSON object for comparison.
fn registry_json(registry: &BTreeMap<String, String>) -> Value {
    let mut object = Map::new();
    for (reference, image) in registry {
        object.insert(reference.clone(), Value::String(image.clone()));
    }
    return Value::Object(object);
}

/// Render one recorded call in the captured call shape.
fn call_json(call: &CommandCall) -> Value {
    // What: Convert the argument list into a JSON string array.
    // Why: Captured calls record args verbatim.
    let arguments: Value = Value::Array(
        call.args
            .iter()
            .cloned()
            .map(Value::String)
            .collect::<Vec<Value>>(),
    );
    // What: Convert the replaced environment into a JSON object.
    // Why: Inspection calls carry the whole environment.
    let mut environment_object = Map::new();
    if let Some(environment) = call.environment.as_ref() {
        for (name, value) in environment {
            environment_object.insert(name.clone(), Value::String(value.clone()));
        }
    }
    // What: Build the captured call object with args and environment.
    // Why: The test compares these fields and checks the program separately.
    let mut object = Map::new();
    object.insert(String::from("args"), arguments);
    object.insert(
        String::from("environment"),
        Value::Object(environment_object),
    );
    return Value::Object(object);
}

/// Every captured image-tag case matches the Rust preparation.
#[tokio::test]
async fn captured_image_cases_match_the_fixture() {
    // What: Load the committed image corpus.
    // Why: Every row pins calls,
    //  registry changes and outcome text.
    let root: Value = load_fixture("unit-images.json");
    // What: Read every case row.
    // Why: Each row has its own registry and scenario.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("image fixture cases");
    for row in cases {
        // What: Read the row identity and inputs.
        // Why: The same fake runner replays one row.
        let id: &str = text_field(row, "id");
        let input: &Value = row.get("input").expect("image row input");
        let options = options_of(
            input
                .get("optionsInput")
                .expect("image options input"),
        );
        let plans = plans_of(input.get("plans").expect("image plans"));
        // What: Copy the starting fake registry from the row.
        // Why: The fake Podman reads and writes this map.
        let mut registry: BTreeMap<String, String> = BTreeMap::new();
        let registry_input = input
            .get("registry")
            .and_then(Value::as_object)
            .expect("image registry object");
        for (reference, image) in registry_input {
            registry.insert(
                reference.clone(),
                String::from(image.as_str().expect("image id is text")),
            );
        }
        // What: Build the fake runner with the row's scenario flags.
        // Why: No real Podman runs.
        let mut runner = ImageFakeRunner {
            registry,
            fail_tag: input
                .get("failTag")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            tag_lands_on: input
                .get("tagLandsOn")
                .and_then(Value::as_str)
                .map(String::from),
            calls: Vec::new(),
        };
        // What: Run image preparation against the fake runner.
        // Why: The outcome or refusal is compared with the captured row.
        let outcome = ensure_unit_images(&options, plans.as_slice(), None, &mut runner).await;
        let expected: &Value = row.get("expected").expect("image expected");
        match outcome {
            Ok(lines) => {
                assert_eq!(
                    serde_json::to_value(&lines).expect("lines serialize"),
                    expected["value"],
                    "{id}: image lines differ"
                );
            }
            Err(error) => {
                assert_eq!(expected["ok"], Value::Bool(false), "{id}: expected success");
                assert_mutation_error(&error, expected, id);
            }
        }
        // What: Compare the recorded calls with the captured calls.
        // Why: Program,
        //  arguments,
        //  capture and environment are all part of the contract.
        let mut actual_calls: Vec<Value> = Vec::<Value>::new();
        for call in &runner.calls {
            assert_eq!(call.program.as_str(), "podman", "{id}: program");
            assert!(call.capture, "{id}: image calls capture streams");
            assert!(call.environment.is_some(), "{id}: environment is replaced");
            actual_calls.push(call_json(call));
        }
        assert_eq!(
            Value::Array(actual_calls),
            expected["calls"],
            "{id}: image calls differ"
        );
        // What: Compare the final fake registry with the captured registry.
        // Why: Only tag calls may change it, and never remove an entry.
        assert_eq!(
            registry_json(&runner.registry),
            expected["registry"],
            "{id}: registry differs"
        );
    }
}

/// A content-addressed ID is exactly 64 lowercase hexadecimal digits.
#[test]
fn content_addressed_ids_need_64_lowercase_hex_digits() {
    let full_id: String = "a".repeat(64);
    assert!(is_content_addressed_id(full_id.as_str()));
    let short_id: String = "a".repeat(63);
    assert!(!is_content_addressed_id(short_id.as_str()));
    let uppercase_id: String = "A".repeat(64);
    assert!(!is_content_addressed_id(uppercase_id.as_str()));
    assert!(!is_content_addressed_id(""));
}
