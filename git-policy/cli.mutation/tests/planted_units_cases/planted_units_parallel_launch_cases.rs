//! Replay the captured planted controls launch decision cases.
//!
//! What:
//!  Runs the decision with inert image,
//!  start and unit state stand-ins over captured records and options.
//! Why:
//!  Proved,
//!  skipped,
//!  refused,
//!  running,
//!  gone,
//!  unproved and rejected launches must match the TypeScript answers.

use crate::planted_units_fixture_io::{
    assert_json_matches,
    expand_value,
    fixture_cases,
    load_fixture,
    materialize,
    replace_token,
    scratch,
    string_field,
};
use crate::planted_units_launch_runner::{
    LaunchRun,
    run_launch,
    token_is_lowercase_hex,
};
use crate::planted_units_options_and_records::{
    controls_of_value,
    optional_text,
    options_of,
    plans_of_value,
};
use git_policy_cli_mutation::planted_evidence_record::PlantedControl;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_unit_plan::UnitPlan;
use serde_json::{
    Map,
    Value,
};

#[test]
fn planted_units_parallel_launch_cases_match_the_captured_answers() {
    let fixture: Value = load_fixture("parallel-launch");
    let controls: Vec<PlantedControl> = controls_of_value(&fixture["controls"]);
    let harness: String = string_field(&fixture, "harness");
    let cases = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "parallel-launch fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let operation: String = string_field(case, "operation");
        let input = &case["input"];
        let root = scratch("launch-");
        let root_text: String = root.path().to_string_lossy().into_owned();
        let expanded_files: Value = expand_value(&input["files"], root_text.as_str());
        materialize(root.path(), &expanded_files);
        let options: LauncherOptions = options_of(&input["options"], root_text.as_str());
        let plans: Vec<UnitPlan> = plans_of_value(&input["plans"], root_text.as_str());
        let token: Option<String> = optional_text(input, "launchToken");
        let repeat: usize = input.get("repeat").and_then(Value::as_u64).unwrap_or(1) as usize;
        match operation.as_str() {
            "start-planned-controls" => {
                let run: LaunchRun = run_launch(
                    &options,
                    plans.as_slice(),
                    controls.as_slice(),
                    harness.as_str(),
                    token.as_deref(),
                    input,
                );
                let mut actual: Map<String, Value> = Map::new();
                actual.insert("result".to_string(), run.result);
                actual.insert("calls".to_string(), run.calls);
                actual.insert("stdout".to_string(), Value::String(run.stdout));
                actual.insert("stderr".to_string(), Value::String(run.stderr));
                assert_json_matches(
                    name.as_str(),
                    root_text.as_str(),
                    &Value::Object(actual),
                    &case["expected"],
                );
            }
            "start-planned-controls-default-tokens" => {
                let mut runs: Vec<LaunchRun> = Vec::new();
                for _index in 0..repeat {
                    runs.push(run_launch(
                        &options,
                        plans.as_slice(),
                        controls.as_slice(),
                        harness.as_str(),
                        None,
                        input,
                    ));
                }
                let mut tokens: Vec<String> = Vec::new();
                for run in runs.iter() {
                    tokens.push(run.token.clone().expect("a started unit carries a token"));
                }
                let mut all_hex: bool = true;
                let mut distinct: bool = true;
                for (index, token_text) in tokens.iter().enumerate() {
                    if token_text.len() != 32 || !token_is_lowercase_hex(token_text.as_str()) {
                        all_hex = false;
                    }
                    if tokens[..index].contains(token_text) {
                        distinct = false;
                    }
                }
                let mut results: Vec<Value> = Vec::new();
                let mut calls: Vec<Value> = Vec::new();
                let mut stdout: String = String::new();
                let mut stderr: String = String::new();
                for (index, run) in runs.iter().enumerate() {
                    let token_text: &str = tokens[index].as_str();
                    let placeholder: String = format!("<launch-token-{}>", index + 1);
                    results.push(replace_token(&run.result, token_text, placeholder.as_str()));
                    calls.push(replace_token(&run.calls, token_text, placeholder.as_str()));
                    stdout.push_str(
                        run.stdout
                            .replace(token_text, placeholder.as_str())
                            .as_str(),
                    );
                    stderr.push_str(
                        run.stderr
                            .replace(token_text, placeholder.as_str())
                            .as_str(),
                    );
                }
                let mut token_summary: Map<String, Value> = Map::new();
                token_summary.insert(
                    "count".to_string(),
                    Value::Number(serde_json::Number::from(tokens.len() as u64)),
                );
                let token_length: u64 = tokens
                    .first()
                    .map(|entry| return entry.len() as u64)
                    .unwrap_or(0);
                token_summary.insert(
                    "length".to_string(),
                    Value::Number(serde_json::Number::from(token_length)),
                );
                token_summary.insert("lowercaseHex".to_string(), Value::Bool(all_hex));
                token_summary.insert("distinct".to_string(), Value::Bool(distinct));
                let mut actual: Map<String, Value> = Map::new();
                actual.insert("results".to_string(), Value::Array(results));
                actual.insert("calls".to_string(), Value::Array(calls));
                actual.insert("stdout".to_string(), Value::String(stdout));
                actual.insert("stderr".to_string(), Value::String(stderr));
                actual.insert("tokens".to_string(), Value::Object(token_summary));
                assert_json_matches(
                    name.as_str(),
                    root_text.as_str(),
                    &Value::Object(actual),
                    &case["expected"],
                );
            }
            other => panic!("case {name}: unknown operation {other}"),
        }
    }
}
