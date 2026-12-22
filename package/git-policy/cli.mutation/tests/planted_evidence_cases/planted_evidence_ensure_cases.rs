//! Replay the captured planted-controls decision cases.
//!
//! What:
//!  Checks skip,
//!  defer,
//!  prove,
//!  run and publication decisions,
//!  rejected runs and two campaigns starting together.
//! Why:
//!  A deferral is not proof and a failed run writes no record.

use std::path::Path;
use crate::planted_evidence_support::{
    assert_json_matches,
    bool_field,
    controls_of_value,
    error_value,
    fixture_cases,
    listing_or_absent,
    load_fixture,
    materialize,
    obligation_value,
    scratch,
    string_field,
    string_list,
};
use serde_json::{
    Map,
    Value,
};
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
use git_policy_cli_mutation::planted_evidence_ensure::{
    EnsurePlantedControlsCall,
    PlantedControlSetting,
    PlantedDecision,
    PlantedUnit,
    ensure_planted_controls,
};
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;

/// Build the fixture JSON shape of one decision.
///
/// What:
///  Converts each typed decision variant into the captured object.
/// Why:
///  Ensure fixture cases compare the whole decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// PlantedDecision as object
/// ```
pub(crate) fn decision_value(decision: &PlantedDecision) -> Value {
    let mut object: Map<String, Value> = Map::new();
    match decision {
        PlantedDecision::Requested => {
            object.insert("kind".to_string(), Value::String("requested".to_string()));
        }
        PlantedDecision::Proved { record } => {
            object.insert("kind".to_string(), Value::String("proved".to_string()));
            object.insert("record".to_string(), Value::String(record.clone()));
        }
        PlantedDecision::Deferred { obligation } => {
            object.insert("kind".to_string(), Value::String("deferred".to_string()));
            object.insert(
                "obligation".to_string(),
                obligation_value(obligation),
            );
        }
        PlantedDecision::Ran { record } => {
            object.insert("kind".to_string(), Value::String("ran".to_string()));
            if let Some(path) = record {
                object.insert("record".to_string(), Value::String(path.clone()));
            }
        }
    }
    return Value::Object(object);
}

/// Build the fixture JSON shape of a string list.
///
/// What:
///  Converts logged lines to JSON strings.
/// Why:
///  Ensure cases compare injected log and error lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.map(String)
/// ```
fn lines_value(lines: &[String]) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for line in lines.iter() {
        values.push(Value::String(line.clone()));
    }
    return Value::Array(values);
}

/// Build the fixture files object of an ensure case.
///
/// What:
///  Lists existing campaign directories in the fixed fixture order.
/// Why:
///  A successful run leaves its record and a rejected run leaves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { 'native-mutation-one': [...], 'native-mutation-other': [...] }
/// ```
fn files_value(root: &Path) -> Value {
    let mut files: Map<String, Value> = Map::new();
    for directory in ["native-mutation-one", "native-mutation-other"] {
        if let Some(entries) = listing_or_absent(root, directory) {
            let mut items: Vec<Value> = Vec::new();
            for entry in entries.iter() {
                items.push(Value::String(entry.clone()));
            }
            files.insert(directory.to_string(), Value::Array(items));
        }
    }
    return Value::Object(files);
}

/// Read one optional beside unit from a fixture value.
///
/// What:
///  Parses the four text fields when present.
/// Why:
///  Some cases defer to a unit and others have no beside unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as PlantedUnit | null
/// ```
fn beside_of(value: &Value) -> Option<PlantedUnit> {
    if value.is_null() {
        return None;
    }
    return Some(PlantedUnit {
        image: string_field(value, "image"),
        unit: string_field(value, "unit"),
        log: string_field(value, "log"),
        invocation: string_field(value, "invocation"),
    });
}

/// Run one ensure fixture case.
///
/// What:
///  Materializes files,
///  calls the decision with counting run and capturing callbacks and compares the outcome.
/// Why:
///  Rejections,
///  retries and deferrals must match the captured decision and artifacts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ensurePlantedControls(call)
/// ```
fn run_ensure_case(name: &str, input: &Value, expected: &Value) {
    let root = scratch("ensure-");
    materialize(root.path(), input);
    let controls = controls_of_value(&input["controls"]);
    let setting_input: &Value = &input["setting"];
    let context_relative: String = string_field(setting_input, "context");
    let evidence_relative: String = string_field(setting_input, "evidence");
    let setting = PlantedControlSetting {
        base: string_field(setting_input, "base"),
        limits: string_list(&setting_input["limits"]),
        context: root.path().join(context_relative.as_str()).to_string_lossy().into_owned(),
        evidence: root.path().join(evidence_relative.as_str()).to_string_lossy().into_owned(),
    };
    let beside = beside_of(&input["beside"]);
    let inspect_state: UnitState = match input.get("inspect") {
        Some(value) if !value.is_null() => UnitState {
            state: value["state"].as_str().unwrap_or("").to_string(),
            invocation: value["invocation"].as_str().unwrap_or("").to_string(),
        },
        _other => UnitState {
            state: String::new(),
            invocation: String::new(),
        },
    };
    let evidence_prefix: String = string_field(input, "evidencePrefix");
    let harness: String = string_field(input, "harness");
    let skip_requested: bool = bool_field(input, "skipRequested");
    let require_published: bool = bool_field(input, "requirePublished");
    let run_mode: String = string_field(input, "run");
    let mut ran: usize = 0;
    let mut lines: Vec<String> = Vec::new();
    let mut error_lines: Vec<String> = Vec::new();
    let mut proof_stdout: Vec<u8> = Vec::new();
    let mut log = |message: &str| {
        lines.push(message.to_string());
    };
    let mut error_log = |message: &str| {
        error_lines.push(message.to_string());
    };
    let mut run = |_setting: &PlantedControlSetting| -> Result<(), PlantedEvidenceError> {
        ran += 1;
        if run_mode == "error" {
            return Err(PlantedEvidenceError::run(
                "Planted guard removals were not noticed",
            ));
        }
        return Ok(());
    };
    let mut inspect = |_unit: &str| -> Result<UnitState, PlantedEvidenceError> {
        return Ok(UnitState {
            state: inspect_state.state.clone(),
            invocation: inspect_state.invocation.clone(),
        });
    };
    let root_text: String = root.path().to_string_lossy().into_owned();
    let mut call = EnsurePlantedControlsCall {
        setting,
        evidence_root: root_text.as_str(),
        evidence_prefix: evidence_prefix.as_str(),
        skip_requested,
        beside: beside.as_ref(),
        run: &mut run,
        controls: controls.as_slice(),
        log: &mut log,
        proof_stdout: &mut proof_stdout,
        harness: harness.as_str(),
        inspect: &mut inspect,
        require_published,
        error_log: &mut error_log,
    };
    let result = ensure_planted_controls(&mut call);
    let mut actual: Map<String, Value> = Map::new();
    match result {
        Ok(decision) => {
            let mut result_object: Map<String, Value> = Map::new();
            result_object.insert("decision".to_string(), decision_value(&decision));
            result_object.insert(
                "ran".to_string(),
                Value::Number(serde_json::Number::from(ran as u64)),
            );
            actual.insert("result".to_string(), Value::Object(result_object));
            actual.insert("lines".to_string(), lines_value(lines.as_slice()));
            actual.insert(
                "stderr".to_string(),
                lines_value(error_lines.as_slice()),
            );
            actual.insert("files".to_string(), files_value(root.path()));
        }
        Err(error) => {
            actual.insert("error".to_string(), error_value(&error));
            actual.insert(
                "ran".to_string(),
                Value::Number(serde_json::Number::from(ran as u64)),
            );
            actual.insert("lines".to_string(), lines_value(lines.as_slice()));
            actual.insert(
                "stderr".to_string(),
                lines_value(error_lines.as_slice()),
            );
            actual.insert("files".to_string(), Value::Object(Map::new()));
        }
    }
    assert_json_matches(
        name,
        root.path(),
        &Value::Object(actual),
        expected,
    );
}

#[test]
fn ensure_fixture_matches_decisions_artifacts_and_rejections() {
    let fixture: Value = load_fixture("ensure");
    let cases: &Vec<Value> = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "ensure fixture holds cases");
    let mut normal_cases: usize = 0;
    for case in cases.iter() {
        let operation: String = string_field(case, "operation");
        if operation != "ensure-planted-controls" {
            continue;
        }
        normal_cases += 1;
        let name: String = string_field(case, "name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        run_ensure_case(name.as_str(), input, expected);
    }
    assert!(normal_cases > 0, "ensure fixture holds decision cases");
}
