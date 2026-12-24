//! Inert stand-in runner for one planted controls decision.
//!
//! What:
//!  Implements the image,
//!  unit start and unit state callbacks from fixture stand-in data and records every call.
//! Why:
//!  Every launch fixture case runs the real decision without systemd,
//!  Podman or a campaign.

use crate::planted_units_fixture_io::bool_field;
use crate::planted_units_options_and_records::{
    error_value,
    unit_state_of_value,
};
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
use git_policy_cli_mutation::planted_evidence_record::PlantedControl;
use git_policy_cli_mutation::planted_units_parallel_start::{
    PlantedImageResolution,
    PlantedLaunch,
    PlantedUnitStart,
    StartPlantedControlsCall,
    start_planted_controls,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_unit_plan::UnitPlan;
use serde_json::{
    Map,
    Value,
};

/// What one inert launch run produced and which calls it observed.
pub struct LaunchRun {
    pub result: Value,
    pub calls: Value,
    pub stdout: String,
    pub stderr: String,
    pub token: Option<String>,
}

/// Render the decision outcome as its fixture JSON result object.
fn launch_result_value(outcome: Result<PlantedLaunch, PlantedEvidenceError>) -> Value {
    match outcome {
        Ok(launch) => {
            let mut object: Map<String, Value> = Map::new();
            object.insert("kind".to_string(), Value::String("ok".to_string()));
            let mut lines: Vec<Value> = Vec::new();
            for line in launch.lines.iter() {
                lines.push(Value::String(line.clone()));
            }
            object.insert("lines".to_string(), Value::Array(lines));
            let mut units: Vec<Value> = Vec::new();
            for unit in launch.units.iter() {
                units.push(Value::String(unit.clone()));
            }
            object.insert("units".to_string(), Value::Array(units));
            let mut environment: Vec<Value> = Vec::new();
            for entry in launch.environment.iter() {
                environment.push(Value::String(entry.clone()));
            }
            object.insert("environment".to_string(), Value::Array(environment));
            return Value::Object(object);
        }
        Err(error) => {
            let mut object: Map<String, Value> = match error_value(&error) {
                Value::Object(found) => found,
                _other => Map::new(),
            };
            object.insert("kind".to_string(), Value::String("error".to_string()));
            return Value::Object(object);
        }
    }
}

/// Extract the generated token suffix from a started unit name.
fn token_of_unit(unit: &str) -> Option<String> {
    return unit.rsplit('-').next().map(String::from);
}

/// Run one decision with inert stand-ins read from the fixture input.
pub fn run_launch(
    options: &LauncherOptions,
    plans: &[UnitPlan],
    controls: &[PlantedControl],
    harness: &str,
    launch_token: Option<&str>,
    input: &Value,
) -> LaunchRun {
    let stand_ins = &input["standIns"];
    let images = &stand_ins["images"];
    let start_accepted: bool = bool_field(stand_ins, "startAccepted");
    let default_state: UnitState = unit_state_of_value(&stand_ins["unitState"]);
    let unit_states = stand_ins.get("unitStates");
    let outcome: Result<PlantedLaunch, PlantedEvidenceError>;
    let inspected_tags: Vec<String>;
    let starts: Vec<Value>;
    let inspected_units: Vec<String>;
    let stdout_text: String;
    {
        let mut tags_inner: Vec<String> = Vec::new();
        let mut starts_inner: Vec<Value> = Vec::new();
        let mut units_inner: Vec<String> = Vec::new();
        let mut stdout_bytes: Vec<u8> = Vec::new();
        {
            let mut inspect_image =
                |tag: &str| -> Result<PlantedImageResolution, PlantedEvidenceError> {
                    tags_inner.push(tag.to_string());
                    let answer = images.get(tag);
                    match answer {
                        Some(Value::String(image)) => {
                            return Ok(PlantedImageResolution::Image(image.clone()));
                        }
                        Some(Value::Object(object)) => {
                            let failure: String = match object.get("failure") {
                                Some(Value::String(text)) => text.clone(),
                                _other => panic!("failure answer is text"),
                            };
                            return Ok(PlantedImageResolution::Failure(failure));
                        }
                        _other => {
                            return Ok(PlantedImageResolution::Failure(format!(
                                "no such image {tag}"
                            )));
                        }
                    }
                };
            let mut start_unit =
                |unit: &str, args: &[String]| -> Result<PlantedUnitStart, PlantedEvidenceError> {
                    let mut call: Map<String, Value> = Map::new();
                    call.insert("unit".to_string(), Value::String(unit.to_string()));
                    let mut arguments: Vec<Value> = Vec::new();
                    for argument in args.iter() {
                        arguments.push(Value::String(argument.clone()));
                    }
                    call.insert("systemdRunArguments".to_string(), Value::Array(arguments));
                    starts_inner.push(Value::Object(call));
                    let line: String = if start_accepted {
                        format!("{unit}: started")
                    } else {
                        format!("{unit}: Failed to start transient service unit")
                    };
                    return Ok(PlantedUnitStart {
                        started: start_accepted,
                        line,
                    });
                };
            let mut inspect_unit = |unit: &str| -> Result<UnitState, PlantedEvidenceError> {
                units_inner.push(unit.to_string());
                if let Some(map) = unit_states.and_then(Value::as_object)
                    && let Some(entry) = map.get(unit)
                {
                    return Ok(unit_state_of_value(entry));
                }
                return Ok(UnitState {
                    state: default_state.state.clone(),
                    invocation: default_state.invocation.clone(),
                });
            };
            {
                let mut call = StartPlantedControlsCall {
                    options,
                    plans,
                    controls,
                    harness,
                    launch_token,
                    inspect_image: &mut inspect_image,
                    start_unit: &mut start_unit,
                    inspect_unit: &mut inspect_unit,
                    stdout: &mut stdout_bytes,
                };
                outcome = start_planted_controls(&mut call);
            }
        }
        inspected_tags = tags_inner;
        starts = starts_inner;
        inspected_units = units_inner;
        stdout_text = String::from_utf8(stdout_bytes).expect("stdout capture is UTF-8");
    }
    let result: Value = launch_result_value(outcome);
    let mut calls_map: Map<String, Value> = Map::new();
    let mut tag_values: Vec<Value> = Vec::new();
    for tag in inspected_tags.iter() {
        tag_values.push(Value::String(tag.clone()));
    }
    calls_map.insert("inspectImage".to_string(), Value::Array(tag_values));
    calls_map.insert("start".to_string(), Value::Array(starts));
    let mut unit_values: Vec<Value> = Vec::new();
    for unit in inspected_units.iter() {
        unit_values.push(Value::String(unit.clone()));
    }
    calls_map.insert("inspectUnit".to_string(), Value::Array(unit_values));
    let token: Option<String> = if launch_token.is_none() && result["kind"] == "ok" {
        let units = result["units"].as_array().expect("ok result has units");
        match units.first().and_then(Value::as_str) {
            Some(unit) => token_of_unit(unit),
            None => None,
        }
    } else {
        None
    };
    return LaunchRun {
        result,
        calls: Value::Object(calls_map),
        stdout: stdout_text,
        stderr: String::new(),
        token,
    };
}

/// Tell whether one generated token is lowercase hexadecimal text.
pub fn token_is_lowercase_hex(token: &str) -> bool {
    return token
        .chars()
        .all(|character| return character.is_ascii_digit() || ('a'..='f').contains(&character));
}
