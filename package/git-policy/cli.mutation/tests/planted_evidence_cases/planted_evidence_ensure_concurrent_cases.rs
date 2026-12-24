//! Replay the captured concurrent ensure case with two campaigns.
//!
//! What:
//!  Runs both decision calls in two threads that meet in the run callback.
//! Why:
//!  Neither campaign may wait for the other over one image.

use crate::planted_evidence_ensure_cases::decision_value;
use crate::planted_evidence_support::{
    assert_json_matches,
    controls_of_value,
    fixture_cases,
    listing_or_absent,
    load_fixture,
    materialize,
    scratch,
    string_field,
    string_list,
};
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
use git_policy_cli_mutation::planted_evidence_ensure::{
    EnsurePlantedControlsCall,
    PlantedControlSetting,
    PlantedDecision,
    ensure_planted_controls,
};
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
use serde_json::{
    Map,
    Value,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::sync::{
    Arc,
    Barrier,
};

/// Run the captured concurrent ensure case with two threads and one barrier.
///
/// What:
///  Both calls enter their run callback before either returns and both write their own record.
/// Why:
///  Neither campaign may wait for the other under one image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all([decide(one), decide(two)])
/// ```
fn run_concurrent_case(
    name: &str,
    input: &Value,
    expected: &Value,
) {
    let root = scratch("ensure-concurrent-");
    materialize(root.path(), input);
    let controls = controls_of_value(&input["controls"]);
    let harness: String = string_field(input, "harness");
    let limits: Vec<String> = string_list(&input["limits"]);
    let image: String = string_field(input, "image");
    let prefix: String = string_field(input, "prefix");
    let started: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let barrier: Arc<Barrier> = Arc::new(Barrier::new(2));
    let mut decisions: Vec<PlantedDecision> = Vec::new();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for directory in ["native-mutation-one", "native-mutation-two"] {
            let started_ref = Arc::clone(&started);
            let barrier_ref = Arc::clone(&barrier);
            let controls_ref = controls.as_slice();
            let harness_ref = harness.as_str();
            let limits_ref = limits.as_slice();
            let image_ref = image.as_str();
            let prefix_ref = prefix.as_str();
            let root_path: &Path = root.path();
            let directory_path: PathBuf = root_path.join(directory);
            let evidence: String = directory_path.to_string_lossy().into_owned();
            handles.push(scope.spawn(move || {
                let setting = PlantedControlSetting {
                    base: image_ref.to_string(),
                    limits: limits_ref.to_vec(),
                    context: evidence.clone(),
                    evidence,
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
                let mut run =
                    |_setting: &PlantedControlSetting| -> Result<(), PlantedEvidenceError> {
                        ran += 1;
                        started_ref.fetch_add(1, Ordering::SeqCst);
                        barrier_ref.wait();
                        return Ok(());
                    };
                let mut inspect = |_unit: &str| -> Result<UnitState, PlantedEvidenceError> {
                    return Ok(UnitState {
                        state: String::new(),
                        invocation: String::new(),
                    });
                };
                let root_text: String = root_path.to_string_lossy().into_owned();
                let mut call = EnsurePlantedControlsCall {
                    setting,
                    evidence_root: root_text.as_str(),
                    evidence_prefix: prefix_ref,
                    skip_requested: false,
                    beside: None,
                    run: &mut run,
                    controls: controls_ref,
                    log: &mut log,
                    proof_stdout: &mut proof_stdout,
                    harness: harness_ref,
                    inspect: &mut inspect,
                    require_published: false,
                    error_log: &mut error_log,
                };
                return ensure_planted_controls(&mut call).expect("concurrent decision succeeds");
            }));
        }
        for handle in handles {
            decisions.push(handle.join().expect("thread returns a decision"));
        }
    });
    let mut actual: Map<String, Value> = Map::new();
    actual.insert(
        "started".to_string(),
        Value::Number(serde_json::Number::from(
            started.load(Ordering::SeqCst) as u64
        )),
    );
    actual.insert("one".to_string(), decision_value(&decisions[0]));
    actual.insert("two".to_string(), decision_value(&decisions[1]));
    actual.insert(
        "oneEntries".to_string(),
        Value::Array(
            listing_or_absent(root.path(), "native-mutation-one")
                .unwrap_or_default()
                .into_iter()
                .map(|entry| return Value::String(entry))
                .collect(),
        ),
    );
    actual.insert(
        "twoEntries".to_string(),
        Value::Array(
            listing_or_absent(root.path(), "native-mutation-two")
                .unwrap_or_default()
                .into_iter()
                .map(|entry| return Value::String(entry))
                .collect(),
        ),
    );
    assert_json_matches(name, root.path(), &Value::Object(actual), expected);
}

#[test]
fn ensure_concurrent_fixture_matches_two_campaigns_starting_together() {
    let fixture: Value = load_fixture("ensure");
    let cases: &Vec<Value> = fixture_cases(&fixture);
    let mut concurrent_cases: usize = 0;
    for case in cases.iter() {
        let operation: String = string_field(case, "operation");
        if operation != "ensure-concurrent" {
            continue;
        }
        concurrent_cases += 1;
        let name: String = string_field(case, "name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        run_concurrent_case(name.as_str(), input, expected);
    }
    assert!(
        concurrent_cases > 0,
        "ensure fixture holds a concurrent case"
    );
}
