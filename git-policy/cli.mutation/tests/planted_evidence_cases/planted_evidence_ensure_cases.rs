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
use git_policy_cli_container_tests::gate_proof::ExecutionLimits;
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
use git_policy_cli_mutation::planted_evidence_ensure::{
    EnsurePlantedControlsCall,
    PlantedControlSetting,
    PlantedDecision,
    PlantedUnit,
    ensure_planted_controls,
};
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
use git_policy_cli_mutation::planted_evidence_proof::passing_planted_controls_into;
use git_policy_cli_mutation::planted_evidence_record::{
    PLANTED_CONTROLS_RECORD_NAME,
    PlantedControl,
    controls_key_of,
};
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::path::Path;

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
        PlantedDecision::Proved {
            record,
        } => {
            object.insert("kind".to_string(), Value::String("proved".to_string()));
            object.insert("record".to_string(), Value::String(record.clone()));
        }
        PlantedDecision::Deferred {
            obligation,
        } => {
            object.insert("kind".to_string(), Value::String("deferred".to_string()));
            object.insert("obligation".to_string(), obligation_value(obligation));
        }
        PlantedDecision::Ran {
            record,
        } => {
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
fn run_ensure_case(
    name: &str,
    input: &Value,
    expected: &Value,
) {
    let root = scratch("ensure-");
    materialize(root.path(), input);
    let controls = controls_of_value(&input["controls"]);
    let setting_input: &Value = &input["setting"];
    let context_relative: String = string_field(setting_input, "context");
    let evidence_relative: String = string_field(setting_input, "evidence");
    let setting = PlantedControlSetting {
        base: string_field(setting_input, "base"),
        limits: string_list(&setting_input["limits"]),
        context: root
            .path()
            .join(context_relative.as_str())
            .to_string_lossy()
            .into_owned(),
        evidence: root
            .path()
            .join(evidence_relative.as_str())
            .to_string_lossy()
            .into_owned(),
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
            actual.insert("stderr".to_string(), lines_value(error_lines.as_slice()));
            actual.insert("files".to_string(), files_value(root.path()));
        }
        Err(error) => {
            actual.insert("error".to_string(), error_value(&error));
            actual.insert(
                "ran".to_string(),
                Value::Number(serde_json::Number::from(ran as u64)),
            );
            actual.insert("lines".to_string(), lines_value(lines.as_slice()));
            actual.insert("stderr".to_string(), lines_value(error_lines.as_slice()));
            actual.insert("files".to_string(), Value::Object(Map::new()));
        }
    }
    assert_json_matches(name, root.path(), &Value::Object(actual), expected);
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

/// Image all chained ensure steps ask about.
const CHAINED_IMAGE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// Runner and judge identity all chained ensure steps name.
const CHAINED_HARNESS: &str = "harness-a";
/// Campaign evidence directory prefix for chained ensure steps.
const CHAINED_PREFIX: &str = "native-mutation-";
/// Failure sentence a control runner returns when a removal was not noticed.
const CHAINED_NOTICE_FAILURE: &str = "Planted guard removals were not noticed";

/// Build the small two-control table the ensure fixture uses.
///
/// What:
///  Returns two controls with distinct names and files.
/// Why:
///  Chained campaigns compare against one small table without the real table's size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// controls = [{ name: 'first guard', ... }, { name: 'second guard', ... }]
/// ```
fn chained_controls() -> Vec<PlantedControl> {
    // What: Own each control's text field in the record type.
    // Why: The ensure API takes a borrowed slice of owned controls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls: PlantedControl[] = [...]
    // ```
    return vec![
        PlantedControl {
            name: String::from("first guard"),
            file: String::from("src/native/a.rs"),
            from: String::from("if guard {"),
            to: String::from("if false {"),
            failing: String::from("a::tests::first"),
        },
        PlantedControl {
            name: String::from("second guard"),
            file: String::from("src/native/b.rs"),
            from: String::from("if other {"),
            to: String::from("if false {"),
            failing: String::from("b::tests::second"),
        },
    ];
}

/// Build the fixture's container arguments at one memory limit.
///
/// What:
///  Returns the argument list with the stated memory flag and the fixture process bound.
/// Why:
///  Ensure reads the memory and process limits from this list before choosing proof or a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['--rm', '--init', '--network=none', `--memory=${memory}`, '--cpus=2', '--pids-limit=512', '--blkio-weight=10', '--cgroup-conf=io.weight=10']
/// ```
fn chained_limits(memory: &str) -> Vec<String> {
    return vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
        format!("--memory={memory}"),
        String::from("--cpus=2"),
        String::from("--pids-limit=512"),
        String::from("--blkio-weight=10"),
        String::from("--cgroup-conf=io.weight=10"),
    ];
}

/// Spell the passed-record path inside one campaign directory.
///
/// What:
///  Joins the disposable root,
///  campaign name and fixed record file name.
/// Why:
///  Decisions and proof lookups must name the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(root, evidenceName, plantedControlsRecordName)
/// ```
fn chained_record_path(
    root: &Path,
    evidence_name: &str,
) -> String {
    return root
        .join(evidence_name)
        .join(PLANTED_CONTROLS_RECORD_NAME)
        .to_string_lossy()
        .into_owned();
}

/// Run one ensure step over a directory below the test root.
///
/// What:
///  Makes the evidence directory,
///  calls ensure with counting run and capturing log callbacks,
///  and returns the decision,
///  run count and log lines.
/// Why:
///  Chained tests need successive steps over one evidence root and the record they write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensurePlantedControls(call)
/// ```
fn run_chained_ensure(
    root: &Path,
    evidence_name: &str,
    memory: &str,
    notice_failure: bool,
    controls: &[PlantedControl],
) -> (
    Result<PlantedDecision, PlantedEvidenceError>,
    usize,
    Vec<String>,
) {
    // What: Path of the campaign directory this step records into.
    // Why: Ensure writes its record below an existing directory.
    let evidence_path = root.join(evidence_name);
    fs::create_dir_all(evidence_path.as_path()).expect("campaign directory is made");
    let evidence_text: String = evidence_path.to_string_lossy().into_owned();
    let setting = PlantedControlSetting {
        base: String::from(CHAINED_IMAGE),
        limits: chained_limits(memory),
        context: evidence_text.clone(),
        evidence: evidence_text,
    };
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
        if notice_failure {
            // What: Refuse the run with the fixture's unnoticed-control sentence.
            // Why: A failed run must leave no record for later campaigns.
            return Err(PlantedEvidenceError::run(CHAINED_NOTICE_FAILURE));
        }
        return Ok(());
    };
    let mut inspect = |_unit: &str| -> Result<UnitState, PlantedEvidenceError> {
        return Ok(UnitState {
            state: String::new(),
            invocation: String::new(),
        });
    };
    let root_text: String = root.to_string_lossy().into_owned();
    let mut call = EnsurePlantedControlsCall {
        setting,
        evidence_root: root_text.as_str(),
        evidence_prefix: CHAINED_PREFIX,
        skip_requested: false,
        beside: None,
        run: &mut run,
        controls,
        log: &mut log,
        proof_stdout: &mut proof_stdout,
        harness: CHAINED_HARNESS,
        inspect: &mut inspect,
        require_published: false,
        error_log: &mut error_log,
    };
    // What: Run the production decision over the real record writer.
    // Why: A later proof lookup must accept the exact record this step wrote.
    let result = ensure_planted_controls(&mut call);
    return (result, ran, lines);
}

/// Ask proof lookup what records the evidence root holds for one campaign condition.
///
/// What:
///  Calls the production proof reader with the chained image,
///  harness and controls key.
/// Why:
///  It must find the record an earlier ensure step wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passingPlantedControls({ evidenceRoot, evidencePrefix, image, limits, key, harness })
/// ```
fn chained_proof_lookup(
    root: &Path,
    memory: &str,
    controls: &[PlantedControl],
) -> Vec<String> {
    let root_text: String = root.to_string_lossy().into_owned();
    let limits = ExecutionLimits {
        memory: String::from(memory),
        pids_limit: 512,
    };
    let key = controls_key_of(controls);
    let mut stdout: Vec<u8> = Vec::new();
    return passing_planted_controls_into(
        root_text.as_str(),
        CHAINED_PREFIX,
        CHAINED_IMAGE,
        &limits,
        &key,
        CHAINED_HARNESS,
        &mut stdout,
    )
    .expect("proof lookup succeeds");
}

/// Check that ensure writes a record proof finds and that a later campaign skips or runs by its limits.
#[test]
fn ensure_record_proves_a_later_campaign_and_a_smaller_memory_runs() {
    let root = scratch("ensure-chained-");
    let controls = chained_controls();
    let (first, first_ran, _first_lines) = run_chained_ensure(
        root.path(),
        "native-mutation-one",
        "2g",
        false,
        controls.as_slice(),
    );
    let first_record = chained_record_path(root.path(), "native-mutation-one");
    assert_eq!(first_ran, 1, "first campaign runs the controls");
    assert_eq!(
        first.expect("first ensure succeeds"),
        PlantedDecision::Ran {
            record: Some(first_record.clone()),
        }
    );
    assert_eq!(
        chained_proof_lookup(root.path(), "2g", controls.as_slice()),
        vec![first_record.clone()],
        "proof lookup finds the record ensure just wrote"
    );
    let (second, second_ran, _second_lines) = run_chained_ensure(
        root.path(),
        "native-mutation-two",
        "2g",
        false,
        controls.as_slice(),
    );
    assert_eq!(
        second_ran, 0,
        "a later campaign over the same image skips the controls"
    );
    assert_eq!(
        second.expect("second ensure succeeds"),
        PlantedDecision::Proved {
            record: first_record,
        }
    );
    let (third, third_ran, _third_lines) = run_chained_ensure(
        root.path(),
        "native-mutation-three",
        "1g",
        false,
        controls.as_slice(),
    );
    let third_record = chained_record_path(root.path(), "native-mutation-three");
    assert_eq!(
        third_ran, 1,
        "a campaign with less memory runs the controls"
    );
    assert_eq!(
        third.expect("third ensure succeeds"),
        PlantedDecision::Ran {
            record: Some(third_record),
        }
    );
}

/// Check that a failed control run leaves no record and a later campaign still runs the controls.
#[test]
fn ensure_failed_run_leaves_no_record_and_a_later_campaign_runs() {
    let root = scratch("ensure-failed-");
    let controls = chained_controls();
    let (failed, failed_ran, _failed_lines) = run_chained_ensure(
        root.path(),
        "native-mutation-one",
        "2g",
        true,
        controls.as_slice(),
    );
    assert_eq!(failed_ran, 1, "the first campaign runs the controls");
    let error = failed.expect_err("a control that was not noticed fails ensure");
    assert_eq!(error.name(), "Error");
    assert_eq!(error.message(), CHAINED_NOTICE_FAILURE);
    let entries: Vec<String> =
        listing_or_absent(root.path(), "native-mutation-one").unwrap_or_default();
    assert!(
        entries.is_empty(),
        "a failed run leaves no record: {entries:?}"
    );
    let (later, later_ran, _later_lines) = run_chained_ensure(
        root.path(),
        "native-mutation-two",
        "2g",
        false,
        controls.as_slice(),
    );
    let later_record = chained_record_path(root.path(), "native-mutation-two");
    assert_eq!(
        later_ran, 1,
        "a later campaign is not skipped by a failed run"
    );
    assert_eq!(
        later.expect("later ensure succeeds"),
        PlantedDecision::Ran {
            record: Some(later_record),
        }
    );
}

/// Check that a resumed campaign writes a record proof finds and skips on the next decision.
#[test]
fn ensure_resumed_campaign_record_is_found_and_a_second_decision_skips() {
    let root = scratch("ensure-resumed-");
    let controls = chained_controls();
    let evidence_directory = root.path().join("native-mutation-resumed");
    fs::create_dir_all(evidence_directory.as_path()).expect("resumed campaign directory is made");
    fs::write(evidence_directory.join("scored.txt"), b"caught\n")
        .expect("the resumed campaign already scored mutants");
    let (first, first_ran, _first_lines) = run_chained_ensure(
        root.path(),
        "native-mutation-resumed",
        "2g",
        false,
        controls.as_slice(),
    );
    let record = chained_record_path(root.path(), "native-mutation-resumed");
    assert_eq!(
        first_ran, 1,
        "resumed campaign runs controls when no record matches"
    );
    assert_eq!(
        first.expect("resumed ensure succeeds"),
        PlantedDecision::Ran {
            record: Some(record.clone()),
        }
    );
    assert_eq!(
        chained_proof_lookup(root.path(), "2g", controls.as_slice()),
        vec![record.clone()],
        "proof lookup finds the resumed campaign's record"
    );
    let (second, second_ran, _second_lines) = run_chained_ensure(
        root.path(),
        "native-mutation-resumed",
        "2g",
        false,
        controls.as_slice(),
    );
    assert_eq!(
        second_ran, 0,
        "the resumed campaign skips once its record exists"
    );
    assert_eq!(
        second.expect("second resumed ensure succeeds"),
        PlantedDecision::Proved {
            record,
        }
    );
}
