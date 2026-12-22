//! Replay of the captured campaign pass commands and two-pass fixture scenarios.

use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_ledger::campaign_key;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::default_container_limits;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::{
    CampaignDefinition,
    PassOneDefinition,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_pass_commands::{
    select_tests_arguments,
    skip_baseline_arguments,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_passes::run_two_passes;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use super::fixture_campaign_simulation::{
    RequestSnapshot,
    ScenarioIntegration,
    ScenarioState,
};
use super::replay_support::{
    assert_error,
    cases_of,
    disposable_root,
    normalize_text,
    string_map,
    strings,
    text,
};

const IMAGE_ID_HEX_DIGITS: usize = 64;

fn assert_string_array_result(
    id: &str,
    outcome: Result<Vec<String>, monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError>,
    expected: &Value,
) {
    match outcome {
        Ok(values) => {
            let value: Value = Value::Array(values.into_iter().map(Value::String).collect());
            assert_eq!(value, expected["value"], "value differs in {id}");
        }
        Err(error) => {
            assert_error(id, error.name(), None, error.message(), expected, None);
        }
    }
}

fn check_pure_case(case: &Value) {
    let id: &str = text(case, "id");
    let operation: &str = text(case, "operation");
    let input: &Value = &case["input"];
    let command: Vec<String> = strings(&input["command"]);
    let expected: &Value = &case["expected"];
    if operation == "selectTestsArguments" {
        let outcome = select_tests_arguments(&command, text(input, "filterset"));
        assert_string_array_result(id, outcome, expected);
        return;
    }
    let outcome = skip_baseline_arguments(&command);
    assert_string_array_result(id, outcome, expected);
}

fn compare_container(
    id: &str,
    expected_args: &[Value],
    snapshot: &RequestSnapshot,
    root: &Path,
) {
    let args: Vec<String> = expected_args
        .iter()
        .map(|item| return String::from(item.as_str().expect("container arg text")))
        .collect();
    let name_at: usize = args
        .iter()
        .position(|arg| return arg == "--name")
        .expect("container name flag");
    assert_eq!(
        snapshot.container_name,
        args[name_at + 1],
        "container name in {id}"
    );
    let volume_at: usize = args
        .iter()
        .position(|arg| return arg == "--volume")
        .expect("container volume flag");
    let expected_host: &str = args[volume_at + 1]
        .split(':')
        .next()
        .expect("volume host path");
    let actual_host: String = normalize_text(&snapshot.report_directory, root);
    assert_eq!(actual_host, expected_host, "report directory in {id}");
    let image_at: usize = args
        .iter()
        .position(|arg| {
            return arg.len() == IMAGE_ID_HEX_DIGITS
                && arg
                    .chars()
                    .all(|character| return character.is_ascii_hexdigit());
        })
        .expect("campaign image id argument");
    let expected_command: Vec<String> = args[image_at + 1..].to_vec();
    assert_eq!(
        snapshot.command, expected_command,
        "container command in {id}"
    );
}

async fn replay_scenario(case: &Value) {
    let id: &str = text(case, "id");
    let input: &Value = &case["input"];
    let expected_value: &Value = &case["expected"]["value"];
    let expected_files = expected_value["files"]
        .as_object()
        .expect("expected files object");
    let identity_text: &str = expected_files["campaign.json"]
        .as_str()
        .expect("expected campaign.json text");
    let identity: Value = serde_json::from_str(identity_text).expect("campaign.json is JSON");
    let command: Vec<String> = strings(&identity["command"]);
    let directory = disposable_root();
    let root: &Path = directory.path();
    let work: String = format!("{}/work", root.to_string_lossy());
    fs::create_dir_all(&work).expect("work directory exists");
    let evidence_root: String = format!("{work}/target/verification");
    let pass_one_command: Vec<String> =
        select_tests_arguments(&command, "kind(lib)").expect("fixture pass one command");
    let definition = CampaignDefinition {
        test_image: String::from("localhost/fixture-test:1"),
        mutation_image: String::from("localhost/fixture-mutation:1"),
        test_image_hint: String::new(),
        scratch_base: format!("{work}/scratch"),
        context_prefix: String::from("fixture-context-"),
        evidence_root: evidence_root.clone(),
        evidence_prefix: String::from("fixture-"),
        limits: default_container_limits(),
        container_report: String::from("/report"),
        command: command.clone(),
        pass_one: Some(PassOneDefinition {
            command: pass_one_command,
        }),
        key_parts: Vec::new(),
        hooks: None,
    };
    let base_image: String = "a".repeat(IMAGE_ID_HEX_DIGITS);
    let state: Rc<RefCell<ScenarioState>> = Rc::new(RefCell::new(ScenarioState::default()));
    let environments = input["environments"]
        .as_array()
        .expect("scenario environments");
    let mut final_result: Result<
        (),
        monochromatic_mutation_test_cli_cargo_mutants::campaign_record_error::CampaignRecordError,
    > = Ok(());
    for environment_value in environments {
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        for (name, value) in string_map(environment_value) {
            environment.insert(name, value);
        }
        state.borrow_mut().requests_by_run.push(Vec::new());
        let baseline_proof: Option<String> = environment.get("FIXTURE_BASELINE_PROOF").cloned();
        let mut integration = ScenarioIntegration {
            state: Rc::clone(&state),
            environment,
        };
        final_result = run_two_passes(
            &definition,
            "/context",
            &base_image,
            baseline_proof.as_deref(),
            &mut integration,
        )
        .await;
    }
    let expected_status: i64 = expected_files["exit.json"]
        .as_str()
        .and_then(|exit_text| return serde_json::from_str::<Value>(exit_text).ok())
        .and_then(|parsed| return parsed["status"].as_i64())
        .expect("expected exit status");
    assert_eq!(
        final_result.is_ok(),
        expected_status == 0,
        "campaign outcome in {id}: {:?}",
        final_result.err().map(|error| return error.to_string())
    );
    let key: String = campaign_key(&base_image, &command, &[]);
    let evidence: String = format!("{evidence_root}/fixture-{key}");
    for (relative, expected_text) in expected_files {
        let path: String = format!("{evidence}/{relative}");
        let actual = match fs::read_to_string(&path) {
            Ok(text_value) => text_value,
            Err(error) => panic!("{id}: read {relative}: {error}"),
        };
        assert_eq!(
            Value::String(normalize_text(&actual, root)),
            *expected_text,
            "file {relative} differs in {id}"
        );
    }
    let state_ref = state.borrow();
    let mut scored_values: Vec<Value> = Vec::new();
    for line in &state_ref.scored_log {
        scored_values.push(Value::String(line.clone()));
    }
    assert_eq!(
        Value::Array(scored_values),
        expected_value["scoredLog"],
        "scored log differs in {id}"
    );
    let expected_runs = expected_value["containersByRun"]
        .as_array()
        .expect("expected containersByRun");
    assert_eq!(
        state_ref.requests_by_run.len(),
        expected_runs.len(),
        "run count in {id}"
    );
    let mut run_index: usize = 0;
    while run_index < expected_runs.len() {
        let expected_containers = expected_runs[run_index]
            .as_array()
            .expect("expected container list");
        let requests = &state_ref.requests_by_run[run_index];
        assert_eq!(
            requests.len(),
            expected_containers.len(),
            "container count in {id} run {run_index}"
        );
        let mut container_index: usize = 0;
        while container_index < expected_containers.len() {
            let expected_args = expected_containers[container_index]
                .as_array()
                .expect("expected container args");
            compare_container(id, expected_args, &requests[container_index], root);
            container_index += 1;
        }
        run_index += 1;
    }
    return;
}

pub async fn replay() {
    let cases: Vec<Value> = cases_of(include_str!(
        "../../fixtures/mutation-plan/campaign-passes.json"
    ));
    for case in &cases {
        let operation: &str = text(case, "operation");
        if operation == "fixtureCampaignScenarios" {
            replay_scenario(case).await;
        } else {
            check_pure_case(case);
        }
    }
    return;
}
