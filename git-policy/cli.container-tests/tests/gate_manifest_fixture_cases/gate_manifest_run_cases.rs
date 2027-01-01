use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::thread;

use crate::gate_manifest_fixture_support::apply_setup;
use crate::gate_manifest_fixture_support::cases;
use crate::gate_manifest_fixture_support::manifest_to_value;
use crate::gate_manifest_fixture_support::normalize_root_value;
use crate::gate_manifest_fixture_support::object_value;
use crate::gate_manifest_fixture_support::read_fixture;
use crate::gate_manifest_fixture_support::role_of;
use crate::gate_manifest_fixture_support::scratch;
use crate::gate_manifest_fixture_support::string_field;
use crate::gate_manifest_fixture_support::string_list;
use crate::gate_manifest_fixture_support::token_path;
use git_policy_cli_container_tests::gate_manifest::GateContainerRole;
use git_policy_cli_container_tests::gate_manifest::GateFixtureRoot;
use git_policy_cli_container_tests::gate_manifest::GateManifestError;
use git_policy_cli_container_tests::gate_manifest_run_containers::GateRunContainers;
use git_policy_cli_container_tests::gate_manifest_run_containers::gate_run_containers_of;
use git_policy_cli_container_tests::gate_manifest_run_manifest::GateRunManifestFields;
use git_policy_cli_container_tests::gate_manifest_run_manifest::gate_run_manifest_of;
use serde_json::Value;

fn records_value(
    records: &[git_policy_cli_container_tests::gate_manifest::GateContainerRecord]
) -> Value {
    let items: Vec<Value> = records
        .iter()
        .map(|record| return serde_json::to_value(record).expect("record serializes"))
        .collect();
    return Value::Array(items);
}

fn observation_value(run: &GateRunContainers) -> Value {
    return object_value(vec![
        ("label", Value::String(run.label.clone())),
        ("records", records_value(run.records().as_slice())),
        ("runId", Value::String(run.run_id.clone())),
        (
            "suite",
            object_value(vec![
                ("cidFile", Value::String(run.suite.cid_file.clone())),
                (
                    "identity",
                    serde_json::to_value(&run.suite.identity).expect("identity serializes"),
                ),
            ]),
        ),
        (
            "clippy",
            object_value(vec![
                ("cidFile", Value::String(run.clippy.cid_file.clone())),
                (
                    "identity",
                    serde_json::to_value(&run.clippy.identity).expect("identity serializes"),
                ),
            ]),
        ),
    ]);
}

fn fields_from_value(
    value: &Value,
    base: &Path,
) -> GateRunManifestFields {
    let evidence_directory: String = token_path(
        base,
        value["evidenceDirectory"]
            .as_str()
            .expect("fields evidenceDirectory is text"),
    );
    let fixture_value = &value["fixtureRoot"];
    return GateRunManifestFields {
        evidence_directory: evidence_directory.clone(),
        base: string_field(value, "base"),
        base_tag: string_field(value, "baseTag"),
        cachyos_image: string_field(value, "cachyosImage"),
        cachyos_image_id: string_field(value, "cachyosImageId"),
        image: string_field(value, "image"),
        fixture_root: GateFixtureRoot {
            path: string_field(fixture_value, "path"),
            mount: string_field(fixture_value, "mount"),
        },
        limits: string_list(&value["limits"]),
        clippy_limits: string_list(&value["clippyLimits"]),
        run: gate_run_containers_of(evidence_directory.as_str()),
        user: string_field(value, "user"),
    };
}

fn error_outcome(error: &GateManifestError) -> Value {
    let mut error_object = serde_json::Map::new();
    error_object.insert("name".to_string(), Value::String(error.name().to_string()));
    if let Some(code) = error.code() {
        error_object.insert("code".to_string(), Value::String(code.to_string()));
    }
    return object_value(vec![
        ("ok", Value::Bool(false)),
        ("error", Value::Object(error_object)),
    ]);
}

#[test]
fn gate_manifest_run_container_cases_match_captured_records() {
    let fixture: Value = read_fixture("run-containers.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let directory = scratch(name);
        let base = directory.path();
        let evidence = token_path(
            base,
            case["input"]["evidenceDirectory"]
                .as_str()
                .expect("evidenceDirectory is text"),
        );
        let run: GateRunContainers = gate_run_containers_of(evidence.as_str());
        let observations = Value::Array(vec![observation_value(&run)]);
        let mut records: Vec<Value> = Vec::new();
        if let Some(actions) = case["input"]["actions"].as_array() {
            for entry in actions {
                let role: GateContainerRole = role_of(string_field(entry, "role").as_str());
                let id: String = string_field(entry, "id");
                run.record(role, id.as_str());
                records.push(records_value(run.records().as_slice()));
            }
        }
        let actual = normalize_root_value(
            &object_value(vec![
                ("observations", observations),
                ("records", Value::Array(records)),
            ]),
            base,
        );
        assert_eq!(
            actual, case["expected"]["observationsAndRecords"],
            "case {name}"
        );
    }
}

#[test]
fn gate_manifest_run_manifest_cases_match_captured_writes() {
    let fixture: Value = read_fixture("run-manifest.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let operation: &str = case["operation"].as_str().expect("operation is text");
        let directory = scratch(name);
        let base = directory.path();
        if let Some(setup) = case["input"]["setup"].as_array() {
            apply_setup(base, setup.as_slice());
        }
        let fields = fields_from_value(&case["input"]["fields"], base);
        let evidence_directory = fields.evidence_directory.clone();
        let manifest = gate_run_manifest_of(fields);
        let clippy_id: String = string_field(&case["input"], "clippyId");
        if operation == "gate-run-manifest-missing-directory" {
            let write_outcome = match manifest.write_manifest() {
                Ok(()) => object_value(vec![("ok", Value::Bool(true))]),
                Err(error) => error_outcome(&error),
            };
            let record_outcome =
                match (manifest.recorded(GateContainerRole::Clippy))(clippy_id.as_str()) {
                    Ok(()) => object_value(vec![("ok", Value::Bool(true))]),
                    Err(error) => error_outcome(&error),
                };
            let actual = normalize_root_value(
                &object_value(vec![
                    ("writeError", write_outcome),
                    ("recordError", record_outcome),
                    (
                        "manifestAfterFailure",
                        manifest_to_value(&manifest.manifest_of()),
                    ),
                ]),
                base,
            );
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        if operation == "gate-run-manifest-concurrent-recording" {
            let suite_id: String = string_field(&case["input"], "suiteId");
            let statuses: Vec<Value> = thread::scope(|scope| {
                let first_id = suite_id.as_str();
                let second_id = clippy_id.as_str();
                let suite_handle = scope.spawn(|| {
                    let callback = manifest.recorded(GateContainerRole::Suite);
                    return callback(first_id).is_ok();
                });
                let clippy_handle = scope.spawn(|| {
                    let callback = manifest.recorded(GateContainerRole::Clippy);
                    return callback(second_id).is_ok();
                });
                let mut collected: Vec<Value> = Vec::new();
                for ok in [
                    suite_handle.join().expect("suite recorder joined"),
                    clippy_handle.join().expect("clippy recorder joined"),
                ] {
                    if ok {
                        collected.push(Value::String("fulfilled".to_string()));
                    } else {
                        collected.push(Value::String("rejected".to_string()));
                    }
                }
                return collected;
            });
            let text: String = fs::read_to_string(
                PathBuf::from(evidence_directory.as_str()).join("manifest.json"),
            )
            .expect("written manifest is readable");
            let actual = normalize_root_value(
                &object_value(vec![
                    ("statuses", Value::Array(statuses)),
                    ("finalManifest", manifest_to_value(&manifest.manifest_of())),
                    ("finalText", Value::String(text)),
                ]),
                base,
            );
            assert_eq!(actual, case["expected"], "case {name}");
            continue;
        }
        let before_manifest = manifest.manifest_of();
        manifest
            .write_manifest()
            .expect("initial manifest write succeeds");
        let before_text: String =
            fs::read_to_string(PathBuf::from(evidence_directory.as_str()).join("manifest.json"))
                .expect("initial manifest is readable");
        (manifest.recorded(GateContainerRole::Clippy))(clippy_id.as_str())
            .expect("clippy ID write succeeds");
        let after_clippy_manifest = manifest.manifest_of();
        let after_clippy_text: String =
            fs::read_to_string(PathBuf::from(evidence_directory.as_str()).join("manifest.json"))
                .expect("clippy manifest is readable");
        let suite_id: String = string_field(&case["input"], "suiteId");
        (manifest.recorded(GateContainerRole::Suite))(suite_id.as_str())
            .expect("suite ID write succeeds");
        let after_suite_manifest = manifest.manifest_of();
        let after_suite_text: String =
            fs::read_to_string(PathBuf::from(evidence_directory.as_str()).join("manifest.json"))
                .expect("suite manifest is readable");
        let actual = normalize_root_value(
            &object_value(vec![
                ("beforeManifest", manifest_to_value(&before_manifest)),
                ("beforeText", Value::String(before_text)),
                (
                    "afterClippyManifest",
                    manifest_to_value(&after_clippy_manifest),
                ),
                ("afterClippyText", Value::String(after_clippy_text)),
                (
                    "afterSuiteManifest",
                    manifest_to_value(&after_suite_manifest),
                ),
                ("afterSuiteText", Value::String(after_suite_text)),
            ]),
            base,
        );
        assert_eq!(actual, case["expected"], "case {name}");
    }
}
