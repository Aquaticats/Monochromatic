//! What:
//!  Replays the captured run-containers fixture through the naming hook.
//! Why:
//!  The manifest-facing container records and their role order are frozen in the reference corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const run = gateRunContainersOf({ evidenceDirectory });
//! run.recorded('clippy')(id); expect(run.records()).toEqual(case.expected);
//! ```

use super::gate_child_fixture_support::FixtureNaming;
use super::gate_child_fixture_support::materialize_root;
use super::gate_child_fixture_support::naming_from_fixture;
use super::gate_child_fixture_support::normalize_root;
use super::gate_child_fixture_support::object_value;
use super::gate_child_fixture_support::read_fixture;
use super::gate_child_fixture_support::scratch_dir;
use git_policy_cli_container_tests::gate_child_run_containers::gate_run_containers_of;
use git_policy_cli_container_tests::gate_child_types::GateChildContainerRole;
use serde_json::Value;

/// Read one role word from a captured action.
fn role_of(value: &Value) -> GateChildContainerRole {
    return match value.as_str().expect("role string") {
        "suite" => GateChildContainerRole::Suite,
        "clippy" => GateChildContainerRole::Clippy,
        other => panic!("unknown role {other}"),
    };
}

#[test]
fn run_containers_fixture_cases_match() {
    let fixture: Value = read_fixture("run-containers.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("run container cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let tree = scratch_dir("run-containers-");
        let evidence: String = materialize_root(
            input["evidenceDirectory"]
                .as_str()
                .expect("evidence directory"),
            tree.path(),
        );
        let naming: FixtureNaming = naming_from_fixture(&input["naming"]);
        let run = gate_run_containers_of(evidence.as_str(), &naming);
        let observation: Value = object_value(vec![
            ("runId", Value::String(run.run_id.clone())),
            ("label", Value::String(run.label.clone())),
            (
                "suite",
                object_value(vec![
                    (
                        "identity",
                        serde_json::to_value(&run.suite.identity).expect("identity serializes"),
                    ),
                    (
                        "cidFile",
                        Value::String(normalize_root(run.suite.cid_file.as_str(), tree.path())),
                    ),
                ]),
            ),
            (
                "clippy",
                object_value(vec![
                    (
                        "identity",
                        serde_json::to_value(&run.clippy.identity).expect("identity serializes"),
                    ),
                    (
                        "cidFile",
                        Value::String(normalize_root(run.clippy.cid_file.as_str(), tree.path())),
                    ),
                ]),
            ),
        ]);
        let mut records_after: Vec<Value> = Vec::new();
        records_after.push(serialize_records(&run.records(), tree.path()));
        for action in input["actions"].as_array().expect("actions array") {
            let role: GateChildContainerRole = role_of(&action["role"]);
            let id: String = action["id"].as_str().expect("action id").to_owned();
            run.recorded(role)(id.as_str());
            records_after.push(serialize_records(&run.records(), tree.path()));
        }
        let actual: Value = object_value(vec![
            ("observations", Value::Array(vec![observation])),
            ("recordsAfterEachAction", Value::Array(records_after)),
        ]);
        assert_eq!(actual, *expected, "run containers case {name}");
    }
}

/// Serialize one record list and normalize its ID file paths.
fn serialize_records(
    records: &[git_policy_cli_container_tests::gate_child_types::GateChildContainerRecord],
    root: &std::path::Path,
) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for record in records {
        let mut value: Value = serde_json::to_value(record).expect("record serializes");
        if let Some(object) = value.as_object_mut()
            && let Some(cid) = object.get_mut("cidFile")
            && let Some(text) = cid.as_str()
        {
            *cid = Value::String(normalize_root(text, root));
        }
        values.push(value);
    }
    return Value::Array(values);
}
