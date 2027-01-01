//! Replays the captured live gate image build path cases over isolated stand-ins.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use git_policy_cli_container_tests::gate_live_build_error::GateLiveBuildIoStep;
use git_policy_cli_container_tests::gate_live_build_test_image::run_gate_live_build;
use git_policy_cli_container_tests::gate_live_build_types::{
    GateLiveBuildInput,
    GateLiveBuildOutcome,
};
use git_policy_cli_container_tests::remote_prepare_gate_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
    parallel_jobs,
};
use serde_json::Value;

use crate::gate_live_build_context_summary::{
    context_summary,
    materialize_minimal_repository,
};
use crate::gate_live_build_fixture_support::{
    context_path_from_calls,
    error_outcome,
    install_stand_in,
    json_object,
    json_text,
    normalize_paths,
    ok_outcome,
    printed_text,
    read_calls,
    read_fixture_json,
    scratch_case,
    string_list,
    string_map,
    write_responses,
};
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::default_container_limits;

fn parse_limits(value: &Value) -> ContainerLimits {
    return ContainerLimits {
        memory: value["memory"].as_str().expect("memory is text").to_owned(),
        cpus: value["cpus"].as_f64().expect("cpus is a number"),
        pids_limit: value["pidsLimit"].as_u64().expect("pidsLimit is a number"),
    };
}

#[test]
fn fixed_inputs_match_shared_limit_helpers() {
    let fixture: Value = read_fixture_json("live-path.json");
    let fixed: &Value = &fixture["fixedInputs"];
    let container_limits: ContainerLimits = parse_limits(&fixed["containerLimits"]);
    let build_limits: ContainerLimits = parse_limits(&fixed["buildLimits"]);
    assert_eq!(
        parallel_jobs(&container_limits),
        fixed["jobs"].as_u64().expect("jobs")
    );
    let expected_arguments: Vec<Value> = string_list(&fixed["buildLimitArguments"])
        .iter()
        .map(|argument| return json_text(argument.as_str()))
        .collect();
    let actual_arguments: Vec<Value> = build_limit_arguments(&build_limits)
        .iter()
        .map(|argument| return json_text(argument.as_str()))
        .collect();
    assert_eq!(
        actual_arguments, expected_arguments,
        "build limit arguments"
    );
}

#[test]
fn context_creation_refusal_names_its_local_step() {
    let scratch = scratch_case("live-refusal-");
    let case_directory: PathBuf = scratch.path().to_path_buf();
    let blocked_parent: PathBuf = case_directory.join("blocked-parent");
    fs::write(blocked_parent.as_path(), "not a directory\n").expect("blocked parent file writes");
    let _podman: PathBuf = install_stand_in(case_directory.as_path(), "podman");
    let responses: Value = json_object(vec![(
        "podmanImages",
        Value::Array(vec![json_object(vec![
            ("status", Value::from(0)),
            ("stdout", json_text("")),
            ("stderr", json_text("")),
        ])]),
    )]);
    write_responses(case_directory.as_path(), &responses);
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("PATH"),
        case_directory
            .join("fake-bin")
            .to_string_lossy()
            .into_owned(),
    );
    let tag_environment: BTreeMap<String, String> = BTreeMap::new();
    let limits = default_container_limits();
    let cargo_path: PathBuf = case_directory.join("fake-bin/cargo");
    let input: GateLiveBuildInput<'_> = GateLiveBuildInput {
        repository_root: case_directory.as_path(),
        package_root: case_directory.as_path(),
        working_directory: case_directory.as_path(),
        context_parent: blocked_parent.as_path(),
        base_image_id: "base-id",
        container_limits: &limits,
        build_limits: &limits,
        tag_environment: &tag_environment,
        environment: Some(&environment),
        podman_program: "podman",
        cargo_program: cargo_path.as_path(),
        command_deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
    };
    let mut print = |_line: &str| {};
    let mut observer = |_path: &Path| {};
    let error = run_gate_live_build(&input, &mut print, &mut observer)
        .expect_err("context creation refuses a blocked parent");
    assert_eq!(error.name(), "Error", "local refusal name");
    assert_eq!(
        error.io_step(),
        Some(GateLiveBuildIoStep::CreateBuildContext),
        "local refusal step"
    );
    assert!(!error.message().is_empty(), "local refusal has a message");
}

#[test]
fn live_path_fixture_cases_match() {
    let fixture: Value = read_fixture_json("live-path.json");
    let fixed: &Value = &fixture["fixedInputs"];
    let container_limits: ContainerLimits = parse_limits(&fixed["containerLimits"]);
    let build_limits: ContainerLimits = parse_limits(&fixed["buildLimits"]);
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("live cases are an array");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let scratch = scratch_case("live-");
        let case_directory: PathBuf = scratch.path().to_path_buf();
        let repository_root: PathBuf = case_directory.join("root");
        materialize_minimal_repository(repository_root.as_path());
        let package_root: PathBuf = repository_root.join("package");
        let working_directory: PathBuf = package_root.join("git-policy/cli");
        let context_parent: PathBuf = case_directory.join("contexts");
        let _podman_path: PathBuf = install_stand_in(case_directory.as_path(), "podman");
        let cargo_path: PathBuf = install_stand_in(case_directory.as_path(), "cargo");
        write_responses(case_directory.as_path(), &input["responses"]);
        let tag_environment = string_map(&input["environment"]);
        let base_image_id: &str = input["baseImageId"].as_str().expect("baseImageId is text");
        let mut command_environment = std::collections::BTreeMap::new();
        command_environment.insert(
            String::from("PATH"),
            case_directory
                .join("fake-bin")
                .to_string_lossy()
                .into_owned(),
        );
        let build_input: GateLiveBuildInput<'_> = GateLiveBuildInput {
            repository_root: repository_root.as_path(),
            package_root: package_root.as_path(),
            working_directory: working_directory.as_path(),
            context_parent: context_parent.as_path(),
            base_image_id,
            container_limits: &container_limits,
            build_limits: &build_limits,
            tag_environment: &tag_environment,
            environment: Some(&command_environment),
            podman_program: "podman",
            cargo_program: cargo_path.as_path(),
            command_deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
        };
        let observed: RefCell<Option<Value>> = RefCell::new(None);
        let mut observer = |context_path: &Path| {
            *observed.borrow_mut() = Some(context_summary(context_path));
        };
        let mut printed: Vec<String> = Vec::new();
        let mut print = |line: &str| {
            printed.push(line.to_owned());
        };
        let result: Result<GateLiveBuildOutcome, _> =
            run_gate_live_build(&build_input, &mut print, &mut observer);
        let actual: Value = match result {
            Ok(outcome) => {
                assert_eq!(
                    outcome.printed_lines, printed,
                    "{name}: printed lines agree"
                );
                ok_outcome(json_object(vec![
                    ("imageTag", json_text(outcome.image_tag.as_str())),
                    ("testImage", json_text(outcome.test_image.as_str())),
                    ("image", json_text(outcome.image.as_str())),
                    (
                        "printed",
                        json_text(printed_text(printed.as_slice()).as_str()),
                    ),
                ]))
            }
            Err(error) => error_outcome(error.name(), error.message().as_str()),
        };
        let raw_calls: Vec<Value> = read_calls(case_directory.as_path());
        let context_path: String = match context_path_from_calls(&raw_calls) {
            Some(found) => found,
            None => panic!("{name}: metadata call names the context"),
        };
        let replacements = vec![
            (context_path.clone(), String::from("<CONTEXT>")),
            (
                case_directory.to_string_lossy().into_owned(),
                String::from("<WORK>"),
            ),
            (
                context_parent.to_string_lossy().into_owned(),
                String::from("<CONTEXT_PARENT>"),
            ),
        ];
        let actual_outcome: Value = normalize_paths(&actual, &replacements);
        assert_eq!(&actual_outcome, &case["outcome"], "{name}: live outcome");
        let calls: Value = normalize_paths(&Value::Array(raw_calls), &replacements);
        assert_eq!(&calls, &case["calls"], "{name}: recorded live calls");
        if case["contextRemoved"].as_bool() == Some(true) {
            assert!(
                !Path::new(context_path.as_str()).exists(),
                "{name}: context is removed"
            );
        }
        if let Some(expected_context) = case.get("context") {
            let summary: Value = observed
                .borrow_mut()
                .take()
                .expect("successful live path observes its context before build");
            let normalized_summary: Value = normalize_paths(&summary, &replacements);
            assert_eq!(
                &normalized_summary, expected_context,
                "{name}: context summary"
            );
        }
    }
}
