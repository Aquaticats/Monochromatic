use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::gate_manifest_fixture_support::cases;
use crate::gate_manifest_fixture_support::manifest_from_value;
use crate::gate_manifest_fixture_support::manifest_to_value;
use crate::gate_manifest_fixture_support::normalize_root_text;
use crate::gate_manifest_fixture_support::normalize_root_value;
use crate::gate_manifest_fixture_support::read_fixture;
use crate::gate_manifest_fixture_support::replace_root_token;
use crate::gate_manifest_fixture_support::root_text;
use crate::gate_manifest_fixture_support::scratch;
use crate::gate_manifest_fixture_support::string_field;
use crate::gate_manifest_fixture_support::string_list;
use git_policy_cli_container_tests::gate_manifest::GateContainerRole;
use git_policy_cli_container_tests::gate_manifest::GateFixtureRoot;
use git_policy_cli_container_tests::gate_manifest::GateManifest;
use git_policy_cli_container_tests::gate_manifest::write_gate_manifest;
use git_policy_cli_container_tests::gate_manifest_run_containers::gate_run_containers_of;
use git_policy_cli_container_tests::gate_manifest_run_manifest::GateRunManifestFields;
use git_policy_cli_container_tests::gate_manifest_run_manifest::gate_run_manifest_of;
use git_policy_cli_container_tests::gate_proof::ExecutionLimits;
use git_policy_cli_container_tests::gate_proof::container_limits_of;
use git_policy_cli_container_tests::gate_proof::gate_passed_record;
use git_policy_cli_container_tests::gate_proof::passing_gate_evidence;
use git_policy_cli_container_tests::gate_proof::read_gate_record;
use serde_json::Value;

fn read_proof_fixture(name: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/gate-verdicts/proof")
        .join(name);
    let text: String = fs::read_to_string(path).expect("proof fixture is readable");
    return serde_json::from_str(text.as_str()).expect("proof fixture is JSON");
}

fn with_evidence_directory(
    value: &Value,
    base: &Path,
) -> Value {
    let mut object = value.as_object().expect("manifest is an object").clone();
    object.insert(
        "evidenceDirectory".to_string(),
        Value::String("<root>/evidence".to_string()),
    );
    let resolved = replace_root_token(&Value::Object(object), root_text(base).as_str());
    return resolved;
}

#[test]
fn gate_manifest_output_matches_existing_proof_manifest_record() {
    let fixture: Value = read_proof_fixture("manifest-record.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let directory = scratch(name);
        let base = directory.path();
        let manifest_value = with_evidence_directory(&case["input"]["manifest"], base);
        let manifest: GateManifest = manifest_from_value(&manifest_value, base);
        let evidence = base.join("evidence");
        fs::create_dir_all(evidence.as_path()).expect("evidence directory is made");
        write_gate_manifest(&manifest).expect("manifest write succeeds");
        let manifest_path = evidence.join("manifest.json");
        let text: String =
            fs::read_to_string(manifest_path.as_path()).expect("written manifest is readable");
        assert_eq!(Value::String(text), case["expected"]["text"], "case {name}");
        let record = read_gate_record(manifest_path.as_path())
            .expect("existing gate proof reader reads the manifest");
        let expected_text: String = case["expected"]["text"]
            .as_str()
            .expect("expected text is text")
            .to_string();
        let parsed: Value =
            serde_json::from_str(expected_text.as_str()).expect("expected text is JSON");
        assert_eq!(Some(&record), parsed.as_object(), "case {name} record");
    }
}

#[test]
fn gate_manifest_run_output_matches_existing_proof_run_manifest_record() {
    let fixture: Value = read_proof_fixture("run-manifest-record.json");
    for case in cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name is text");
        let directory = scratch(name);
        let base = directory.path();
        let input = &case["input"];
        let evidence_path: PathBuf = base.join("target/verification/native-HZPg8O");
        fs::create_dir_all(evidence_path.as_path()).expect("evidence directory is made");
        let evidence_text: String = evidence_path.to_string_lossy().into_owned();
        let fixture_value = &input["fixtureRoot"];
        let fields = GateRunManifestFields {
            evidence_directory: evidence_text.clone(),
            base: string_field(input, "base"),
            base_tag: string_field(input, "baseTag"),
            cachyos_image: string_field(input, "cachyosImage"),
            cachyos_image_id: string_field(input, "cachyosImageId"),
            image: string_field(input, "image"),
            fixture_root: GateFixtureRoot {
                path: string_field(fixture_value, "path"),
                mount: string_field(fixture_value, "mount"),
            },
            limits: string_list(&input["limits"]),
            clippy_limits: string_list(&input["clippyLimits"]),
            run: gate_run_containers_of(evidence_text.as_str()),
            user: string_field(input, "user"),
        };
        let manifest = gate_run_manifest_of(fields);
        let before_ids = normalize_root_value(&manifest_to_value(&manifest.manifest_of()), base);
        manifest.write_manifest().expect("initial write succeeds");
        let clippy_id: String = string_field(input, "clippyId");
        (manifest.recorded(GateContainerRole::Clippy))(clippy_id.as_str())
            .expect("clippy write succeeds");
        let after_ids = normalize_root_value(&manifest_to_value(&manifest.manifest_of()), base);
        let written_path: PathBuf = evidence_path.join("manifest.json");
        let written_text: String =
            fs::read_to_string(written_path.as_path()).expect("written manifest is readable");
        assert_eq!(before_ids, case["expected"]["beforeIds"], "case {name}");
        assert_eq!(after_ids, case["expected"]["afterIds"], "case {name}");
        assert_eq!(
            Value::String(normalize_root_text(written_text.as_str(), base)),
            case["expected"]["text"],
            "case {name} text"
        );
        let record = read_gate_record(written_path.as_path())
            .expect("existing gate proof reader reads the run manifest");
        let expected_text_value: Value =
            replace_root_token(&case["expected"]["text"], root_text(base).as_str());
        let expected_text: String = expected_text_value
            .as_str()
            .expect("expected text is text")
            .to_string();
        let parsed: Value =
            serde_json::from_str(expected_text.as_str()).expect("expected text is JSON");
        assert_eq!(Some(&record), parsed.as_object(), "case {name} record");
    }
}

#[test]
fn gate_manifest_written_record_and_passed_record_are_accepted_by_gate_proof() {
    let fixture: Value = read_fixture("manifest-writes.json");
    let case = &cases(&fixture)[0];
    let directory = scratch("accepted-by-gate-proof");
    let base = directory.path();
    let evidence_root: PathBuf = base.join("evidence-root");
    let evidence_directory: PathBuf = evidence_root.join("native-written");
    fs::create_dir_all(evidence_directory.as_path()).expect("evidence directory is made");
    let mut manifest = manifest_from_value(&case["input"]["manifest"], base);
    manifest.evidence_directory = evidence_directory.to_string_lossy().into_owned();
    manifest.limits = vec![
        "--rm".to_string(),
        "--init".to_string(),
        "--network=none".to_string(),
        "--memory=4g".to_string(),
        "--cpus=4".to_string(),
        "--pids-limit=1024".to_string(),
    ];
    manifest.clippy_limits = manifest.limits.clone();
    manifest.run.containers.clear();
    write_gate_manifest(&manifest).expect("manifest write succeeds");
    let manifest_path = evidence_directory.join("manifest.json");
    let manifest_text: String =
        fs::read_to_string(manifest_path.as_path()).expect("written manifest is readable");
    let manifest_value: Value =
        serde_json::from_str(manifest_text.as_str()).expect("written manifest is JSON");
    let limits = container_limits_of(&manifest_value["limits"])
        .expect("existing reader reads written limits");
    assert_eq!(
        limits,
        ExecutionLimits {
            memory: "4g".to_string(),
            pids_limit: 1024,
        }
    );
    let passed = gate_passed_record(string_field(&manifest_value, "image").as_str());
    let mut passed_text: String = serde_json::to_string(&passed).expect("passed record serializes");
    passed_text.push('\n');
    fs::write(
        evidence_directory.join("passed.json"),
        passed_text.as_bytes(),
    )
    .expect("passed record is written");
    let campaign = ExecutionLimits {
        memory: "4g".to_string(),
        pids_limit: 1024,
    };
    let proved = passing_gate_evidence(
        evidence_root.as_path(),
        string_field(&manifest_value, "image").as_str(),
        &campaign,
    )
    .expect("proof reader searches the evidence root");
    let proved_path: PathBuf = proved.expect("written directory proves the gate");
    assert_eq!(
        proved_path.file_name(),
        Some(std::ffi::OsStr::new("native-written"))
    );
    let record =
        read_gate_record(manifest_path.as_path()).expect("existing reader reads written manifest");
    assert_eq!(
        record.get("image"),
        Some(&Value::String(string_field(&manifest_value, "image")))
    );
}
