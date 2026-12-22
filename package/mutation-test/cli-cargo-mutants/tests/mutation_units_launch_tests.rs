//! What:
//!  Replay and unit controls for launching every planned unit concurrently.
//! Why:
//!  The captured rows pin started and failed lists,
//!  summary lines and the wait command order.

use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/string_reader.rs"]
mod string_reader;
#[path = "mutation_units_support/plan_reader.rs"]
mod plan_reader;

use fixture_basics::{
    load_fixture,
    text_field,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_launch::{
    UnitStartCall,
    UnitStarter,
    launch_units,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_start::StartedUnit;
use plan_reader::plans_of;
use serde_json::Value;
use string_reader::string_list;

/// Read an optional string array from a fixture object.
fn optional_string_list(
    object: &Value,
    key: &str,
) -> Vec<String> {
    return match object.get(key) {
        Some(value) => string_list(value),
        None => Vec::<String>::new(),
    };
}

/// Inert starter that refuses scripted units and records the asked units in order.
struct RecordingUnitStarter {
    /// Unit names the starter refuses.
    refused: Vec<String>,
    /// Units asked for in call order.
    asked: Mutex<Vec<String>>,
}

impl UnitStarter for RecordingUnitStarter {
    fn start(
        &self,
        call: UnitStartCall,
    ) -> Pin<Box<dyn Future<Output = Result<StartedUnit, MutationUnitsError>> + Send>> {
        // What: Record the asked unit synchronously at call time.
        // Why: The TypeScript stand-in recorded calls in plan order before awaiting.
        let mut asked = self.asked.lock().expect("starter record lock");
        asked.push(call.unit.clone());
        // What: Decide the scripted outcome from the refused list.
        // Why: The captured corpus used the same fake refusal sentence.
        let outcome = if self.refused.contains(&call.unit) {
            StartedUnit {
                unit: call.unit.clone(),
                started: false,
                line: format!(
                    "{}: Failed to start transient service unit: fake failure",
                    call.unit
                ),
            }
        } else {
            StartedUnit {
                unit: call.unit.clone(),
                started: true,
                line: format!("{}: started", call.unit),
            }
        };
        return Box::pin(async move {
            return Ok(outcome);
        });
    }
}

/// Every captured launch case matches the Rust launcher.
#[tokio::test]
async fn captured_launch_cases_match_the_fixture() {
    // What: Load the committed launch corpus.
    // Why: Every row records one plan set and expected outcome.
    let root: Value = load_fixture("launch-units.json");
    // What: Read every case row.
    // Why: Each row supplies refused units and optional also-wait names.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("launch fixture cases");
    for row in cases {
        // What: Read the row identity and inputs.
        // Why: The expected object and call order are compared by id.
        let id: &str = text_field(row, "id");
        let input: &Value = row.get("input").expect("launch row input");
        let plans = plans_of(input.get("plans").expect("launch plans"));
        let refused: Vec<String> = string_list(
            input.get("refused").expect("launch refused list"),
        );
        let also_wait_for: Vec<String> = optional_string_list(input, "alsoWaitFor");
        // What: Build a recording starter with the row's refused units.
        // Why: No systemd-run is started and calls are recorded in plan order.
        let starter = RecordingUnitStarter {
            refused,
            asked: Mutex::new(Vec::new()),
        };
        // What: Launch all plans and compare the typed outcome.
        // Why: Lines,
        //  started and failed lists plus exitCode are exact oracle fields.
        let outcome = launch_units(plans.as_slice(), &starter, also_wait_for.as_slice())
            .await
            .expect("captured launch case succeeds");
        let actual: Value = serde_json::to_value(&outcome)
            .expect("launch outcome serializes");
        assert_eq!(
            actual,
            row["expected"]["value"]["outcome"],
            "{id}: launch outcome differs"
        );
        // What: Read the recorded starter calls and compare them with the oracle.
        // Why: Starting every unit in plan order is part of the contract.
        let asked: Vec<String> = starter
            .asked
            .lock()
            .expect("starter record lock")
            .clone();
        let asked_value: Value = Value::Array(
            asked.into_iter().map(Value::String).collect::<Vec<Value>>(),
        );
        assert_eq!(
            asked_value,
            row["expected"]["value"]["asked"],
            "{id}: asked units differ"
        );
    }
}

/// A starter failure rejects the launch as TypeScript's Promise.all did.
#[tokio::test]
async fn launch_propagates_a_starter_failure() {
    // What: Build a starter that always returns an unexpected error.
    // Why: A start failure must reject the whole launch instead of reporting success.
    struct FailingStarter;
    impl UnitStarter for FailingStarter {
        fn start(
            &self,
            _call: UnitStartCall,
        ) -> Pin<Box<dyn Future<Output = Result<StartedUnit, MutationUnitsError>> + Send>> {
            return Box::pin(async move {
                return Err(MutationUnitsError::unexpected("Error", "starter failed"));
            });
        }
    }
    // What: Use the one-row plan from the captured corpus.
    // Why: Only the start error path is under test.
    let root: Value = load_fixture("launch-units.json");
    let plans = plans_of(&root["cases"][0]["input"]["plans"]);
    let failure = launch_units(plans.as_slice(), &FailingStarter, &[])
        .await
        .expect_err("starter failure rejects launch");
    assert_eq!(failure.message(), "starter failed");
}
