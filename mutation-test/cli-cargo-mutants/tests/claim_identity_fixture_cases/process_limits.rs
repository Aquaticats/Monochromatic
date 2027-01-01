//! What:
//!  Replay the committed process limit corpus.
//! Why:
//!  Cgroup walks,
//!  case widths,
//!  environment forms and diagnostics must match captured behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Import shared replay helpers.
use crate::comparison::{
    json_f64,
    json_object,
    json_string,
    json_u64,
    replay_fixture,
};
/// Import the prepared case helper.
use crate::support::PreparedCase;
/// Import the shared failure type.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_errors::ClaimIdentityError;
/// Import the process limit functions under test.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_process_limits::{
    CasesWithinParameters,
    PidsLimit,
    cases_within,
    cases_within_run,
    mentions_process_limit,
    nearest_pids_limit_with,
    own_pids_limit_with,
    process_limit_message_with,
};
/// Import JSON values.
use serde_json::Value;
/// Import ordered environment maps.
use std::collections::BTreeMap;

/// Renders one process limit as the fixture JSON shape.
fn limit_value(limit: &PidsLimit) -> Value {
    return json_object(vec![
        ("directory", json_string(limit.directory.as_str())),
        ("limit", json_u64(limit.limit)),
    ]);
}

/// Renders a list of limits as a JSON array.
fn limits_value(limits: Vec<PidsLimit>) -> Value {
    return Value::Array(limits.iter().map(limit_value).collect());
}

/// Reads one numeric input field as a JavaScript number.
fn number_field(
    input: &Value,
    name: &str,
) -> f64 {
    return input[name].as_f64().expect("fixture number is finite");
}

/// Reads the environment map of a `casesWithinRun` case.
fn environment_map(input: &Value) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    if let Some(entries) = input.get("environment").and_then(Value::as_object) {
        for (key, value) in entries {
            environment.insert(
                key.clone(),
                value
                    .as_str()
                    .expect("environment value is text")
                    .to_string(),
            );
        }
    }
    return environment;
}

/// Runs one process limit fixture operation.
fn evaluate(
    prepared: &PreparedCase,
    operation: &str,
    input: &Value,
) -> Result<Value, ClaimIdentityError> {
    if operation == "nearestPidsLimit" {
        let directory: &str = input["directory"].as_str().expect("directory is text");
        let cgroup_root: String = prepared.system_cgroup_text();
        return Ok(limits_value(nearest_pids_limit_with(
            prepared.files(),
            cgroup_root.as_str(),
            directory,
        )));
    }
    if operation == "ownPidsLimit" {
        let cgroup_root: String = prepared.system_cgroup_text();
        return Ok(limits_value(own_pids_limit_with(
            prepared.files(),
            prepared.system_proc(),
            cgroup_root.as_str(),
        )));
    }
    if operation == "casesWithin" {
        let parameters: CasesWithinParameters = CasesWithinParameters {
            budget: input.get("budget").and_then(Value::as_f64),
            workers: number_field(input, "workers"),
            file_tasks: number_field(input, "fileTasks"),
            case_tasks: number_field(input, "caseTasks"),
            wanted: number_field(input, "wanted"),
        };
        return Ok(json_f64(cases_within(&parameters)));
    }
    if operation == "casesWithinRun" {
        let environment: BTreeMap<String, String> = environment_map(input);
        let wanted: f64 = number_field(input, "wanted");
        return Ok(json_f64(cases_within_run(&environment, wanted)));
    }
    if operation == "processLimitMessage" {
        let program: &str = input["program"].as_str().expect("program is text");
        let cgroup_root: String = prepared.system_cgroup_text();
        let message: String = process_limit_message_with(
            prepared.files(),
            program,
            prepared.system_proc(),
            cgroup_root.as_str(),
        );
        return Ok(json_string(message.as_str()));
    }
    if operation == "mentionsProcessLimit" {
        let text: &str = input["text"].as_str().expect("text is text");
        return Ok(Value::Bool(mentions_process_limit(text)));
    }
    panic!("unknown process-limits fixture operation {operation}");
}

/// Every captured process limit case matches the Rust port.
#[test]
fn replays_process_limits_fixture() {
    replay_fixture("process-limits.json", evaluate);
}
